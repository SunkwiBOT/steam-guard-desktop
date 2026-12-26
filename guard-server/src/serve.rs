use std::future::Future;
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use steam_kit::logging;
use tokio::net::TcpListener;
use tokio_util::sync::CancellationToken;

use crate::connections;
use crate::host::CommandHost;
use crate::routes::{router, AppState, HEALTH};

// ! For a request still running once every session has ended, such as a sign-in Steam has not
// answered yet.
const CONNECTIONS_GRACE: Duration = Duration::from_secs(2);
const HEALTH_TIMEOUT: Duration = Duration::from_secs(4);
const HEALTHY: &[u8] = b"HTTP/1.1 204";

pub async fn serve<H: CommandHost>(
    listener: TcpListener,
    state: Arc<AppState<H>>,
    stop: impl Future<Output = ()>,
) {
    let app = router(state.clone());
    let stopping = CancellationToken::new();
    let stopped = stopping.clone();
    let mut server = tokio::spawn(connections::serve(listener, app, stopped));

    stop.await;
    logging::write("server: stopping");
    stopping.cancel();
    state.sessions.end_all();

    if tokio::time::timeout(CONNECTIONS_GRACE, &mut server)
        .await
        .is_err()
    {
        server.abort();
    }

    let finished = tokio::task::spawn_blocking(move || state.host.shutdown()).await;

    if finished.is_err() {
        logging::write("server: the application could not finish cleanly");
    }
}

// ! `docker stop` sends SIGTERM, which process 1 of a container ignores unless it asks for it.
pub async fn stop_signal() {
    let interrupt = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};

        if let Ok(mut terminate) = signal(SignalKind::terminate()) {
            tokio::select! {
                () = interrupt => {}
                _ = terminate.recv() => {}
            }

            return;
        }
    }

    interrupt.await;
}

pub fn healthy(address: SocketAddr) -> bool {
    let ip = match address.ip() {
        IpAddr::V4(ip) if ip.is_unspecified() => IpAddr::V4(Ipv4Addr::LOCALHOST),
        IpAddr::V6(ip) if ip.is_unspecified() => IpAddr::V6(Ipv6Addr::LOCALHOST),
        ip => ip,
    };

    answers(SocketAddr::new(ip, address.port())).unwrap_or(false)
}

fn answers(address: SocketAddr) -> std::io::Result<bool> {
    let mut stream = TcpStream::connect_timeout(&address, HEALTH_TIMEOUT)?;

    stream.set_read_timeout(Some(HEALTH_TIMEOUT))?;
    write!(
        stream,
        "GET {HEALTH} HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n"
    )?;

    let mut status = [0u8; HEALTHY.len()];
    stream.read_exact(&mut status)?;

    Ok(status == HEALTHY)
}

// ! A panic's message can quote the value it failed on: only where it happened is written.
pub fn hide_panic_messages() {
    std::panic::set_hook(Box::new(|info| {
        let location = info
            .location()
            .map_or_else(|| "unknown".to_owned(), ToString::to_string);

        logging::write(&format!("runtime: panic location={location}"));
    }));
}
