use std::process::ExitCode;
use std::sync::Arc;

use anyhow::Context;
use guard_app::server::ServerApp;
use guard_core::APP;
use guard_server::env::{listening_address, ServerEnv};
use guard_server::events::Events;
use guard_server::routes::AppState;
use guard_server::serve::{healthy, hide_panic_messages, serve, stop_signal};
use steam_kit::logging;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;

const HEALTHCHECK: &str = "healthcheck";

fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some(HEALTHCHECK) {
        let healthy = listening_address().is_ok_and(healthy);

        return if healthy {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }

    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{} did not start: {error:#}", APP.name);

            ExitCode::FAILURE
        }
    }
}

fn run() -> anyhow::Result<()> {
    hide_panic_messages();

    let env = ServerEnv::read()?;
    let folder = env.data_dir.display();

    let runtime = Runtime::new().context("cannot start the server")?;
    let listener = runtime
        .block_on(TcpListener::bind(env.address))
        .with_context(|| format!("cannot listen on {}", env.address))?;
    let events = Events::default();
    let app = ServerApp::open(&env.data_dir, events.clone()).map_err(|error| {
        anyhow::anyhow!(
            "cannot open the data in {folder}: {error} {}",
            error.detail()
        )
    })?;

    logging::write(&format!(
        "server: {} {} listens on http://{}",
        APP.name,
        env!("CARGO_PKG_VERSION"),
        env.address
    ));
    runtime.block_on(serve(
        listener,
        Arc::new(AppState {
            host: app,
            events,
            access: env.access,
            password: env.password,
            installation: env.installation,
            sessions: Default::default(),
            attempts: Default::default(),
            vault_failures: Default::default(),
        }),
        stop_signal(),
    ));

    // ! Without waiting for the worker threads: a sign-in Steam never answers would hold the
    // process past the time a container has to stop.
    runtime.shutdown_background();

    Ok(())
}
