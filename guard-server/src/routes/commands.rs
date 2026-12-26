use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::multipart::{Field, MultipartError, MultipartRejection};
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{Multipart, Path, Query, State};
use axum::http::{header, HeaderName, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use guard_app::server::CommandError;
use guard_app::PickKind;
use guard_core::error_code::ErrorCode;
use serde::Deserialize;
use serde_json::{Map, Value};
use steam_kit::logging;

use super::{AppState, Failure, ServerErrorCode};
use crate::access::Visitor;
use crate::host::CommandHost;
use crate::sessions::Lease;

const X_EXPORTED_ACCOUNTS: HeaderName = HeaderName::from_static("x-exported-accounts");
const FILE_FIELD: &str = "file";
const MANIFEST_FIELD: &str = "manifest";
const FILE_NAME_MAX_LEN: usize = 255;

type ArgumentsBody = Result<Json<Map<String, Value>>, JsonRejection>;

fn arguments(body: ArgumentsBody) -> Result<Value, Failure> {
    // ! The rejection's own text may quote the value it stopped at, a password for example.
    let Json(arguments) = body.map_err(|_| ServerErrorCode::InvalidRequest)?;

    Ok(Value::Object(arguments))
}

// ! On a worker thread, which finishes even when the browser leaves:
// a step on Steam cut in the middle could lose an authenticator.
async fn blocking<H: CommandHost, T: Send + 'static, E: Into<Failure> + Send + 'static>(
    state: Arc<AppState<H>>,
    call: impl FnOnce(&H) -> Result<T, E> + Send + 'static,
) -> Result<T, Failure> {
    tokio::task::spawn_blocking(move || call(&state.host))
        .await
        .map_err(|_| Failure::from(ErrorCode::WorkerFailed))?
        .map_err(Into::into)
}

pub async fn command<H: CommandHost>(
    State(state): State<Arc<AppState<H>>>,
    Extension(visitor): Extension<Visitor>,
    Extension(lease): Extension<Lease>,
    name: Result<Path<String>, PathRejection>,
    body: ArgumentsBody,
) -> Result<Response, Failure> {
    let Path(name) = name.map_err(|_| ServerErrorCode::InvalidRequest)?;
    let arguments = arguments(body)?;
    let failures = state.clone();
    let answer = blocking(state, move |host| {
        host.command(lease.session(), &name, arguments)
            .inspect_err(|error| {
                if *error == CommandError::Failed(ErrorCode::WrongVaultPassword)
                    && failures.vault_failures.starts_burst(visitor.address)
                {
                    logging::write(&format!(
                        "server: wrong vault password from {}",
                        visitor.address.to_canonical()
                    ));
                }
            })
    })
    .await?;

    Ok(match answer {
        Value::Null => StatusCode::NO_CONTENT.into_response(),
        answer => Json(answer).into_response(),
    })
}

pub async fn export<H: CommandHost>(
    State(state): State<Arc<AppState<H>>>,
    body: ArgumentsBody,
) -> Result<Response, Failure> {
    let arguments = arguments(body)?;
    let backup = blocking(state, move |host| host.export_backup(arguments)).await?;
    let disposition =
        HeaderValue::try_from(format!("attachment; filename=\"{}\"", backup.file_name))
            .map_err(|_| Failure::from(ErrorCode::BackupExportFailed))?;

    Ok((
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/octet-stream"),
            ),
            (header::CONTENT_DISPOSITION, disposition),
            (X_EXPORTED_ACCOUNTS, HeaderValue::from(backup.accounts)),
        ],
        // ! Its owner erases the secrets from memory once they are sent.
        Bytes::from_owner(backup.content),
    )
        .into_response())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UploadQuery {
    kind: PickKind,
}

pub async fn upload<H: CommandHost>(
    State(state): State<Arc<AppState<H>>>,
    Extension(lease): Extension<Lease>,
    query: Result<Query<UploadQuery>, QueryRejection>,
    form: Result<Multipart, MultipartRejection>,
) -> Result<StatusCode, Failure> {
    let Query(UploadQuery { kind }) = query.map_err(|_| ServerErrorCode::InvalidRequest)?;
    let form = form.map_err(|_| ServerErrorCode::InvalidRequest)?;
    let Upload {
        name,
        content,
        manifest,
    } = read_upload(kind, form, H::upload_limit(kind)).await?;

    blocking(state, move |host| -> Result<(), Failure> {
        host.upload(lease.session(), kind, name, content, manifest)?;

        // ! The session ended while its file was on its way: nobody can import it any more.
        if lease.is_revoked() {
            host.forget_session(lease.session());

            return Err(ServerErrorCode::Unauthorized.into());
        }

        Ok(())
    })
    .await?;

    Ok(StatusCode::NO_CONTENT)
}

struct Upload {
    name: String,
    content: Vec<u8>,
    manifest: Option<Vec<u8>>,
}

async fn read_upload(kind: PickKind, mut form: Multipart, limit: usize) -> Result<Upload, Failure> {
    let mut file = None;
    let mut manifest = None;

    while let Some(field) = form.next_field().await.map_err(unreadable)? {
        match field.name() {
            Some(FILE_FIELD) if file.is_none() => {
                let name = field
                    .file_name()
                    .filter(|name| is_file_name(name))
                    .ok_or(ServerErrorCode::InvalidRequest)?
                    .to_owned();

                file = Some((name, read_file(field, limit).await?));
            }
            Some(MANIFEST_FIELD) if manifest.is_none() && kind == PickKind::Mafile => {
                manifest = Some(read_file(field, limit).await?);
            }
            _ => return Err(ServerErrorCode::InvalidRequest.into()),
        }
    }

    let (name, content) = file.ok_or(ServerErrorCode::InvalidRequest)?;

    // ! Refused only once everything is read, so that the browser gets the answer.
    Ok(Upload {
        name,
        content: within_limit(content)?,
        manifest: manifest.map(within_limit).transpose()?,
    })
}

fn within_limit(content: Option<Vec<u8>>) -> Result<Vec<u8>, Failure> {
    content.ok_or_else(|| ErrorCode::InvalidBackup.into())
}

async fn read_file(mut field: Field<'_>, limit: usize) -> Result<Option<Vec<u8>>, Failure> {
    let mut content = Some(Vec::new());

    while let Some(chunk) = field.chunk().await.map_err(unreadable)? {
        if let Some(kept) = content
            .as_mut()
            .filter(|kept| kept.len() + chunk.len() <= limit)
        {
            kept.extend_from_slice(&chunk);
        } else {
            content = None;
        }
    }

    Ok(content)
}

fn unreadable(error: MultipartError) -> Failure {
    if error.status() == StatusCode::PAYLOAD_TOO_LARGE {
        ErrorCode::InvalidBackup.into()
    } else {
        ServerErrorCode::InvalidRequest.into()
    }
}

// ! A name that stays inside the folder it is written to, on every system.
fn is_file_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= FILE_NAME_MAX_LEN
        && !matches!(name, "." | "..")
        && !name.contains(['/', '\\', ':'])
        && !name.contains(char::is_control)
}
