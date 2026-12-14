use tokio::net::UnixListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, error};
use crate::state::EngineState;
use crate::ipc::{IpcRequest, IpcResponse, handlers};

#[cfg(target_os = "windows")]
use tokio::net::windows::named_pipe::ServerOptions;

pub async fn run(state: Arc<RwLock<EngineState>>) -> Result<(), String> {
    #[cfg(target_os = "unix")]
    return run_unix(state).await;
    
    #[cfg(target_os = "windows")]
    return run_windows(state).await;
}

// ---------------------------------------------------------
// UNIX DOMAIN SOCKET (macOS / Linux)
// ---------------------------------------------------------
#[cfg(target_os = "unix")]
async fn run_unix(state: Arc<RwLock<EngineState>>) -> Result<(), String> {
    let socket_path = {
        let st = state.read().await;
        st.config.socket_path.clone()
    };

    // Remove stale socket if it exists
    if std::path::Path::new(&socket_path).exists() {
        let _ = std::fs::remove_file(&socket_path);
    }

    let listener = UnixListener::bind(&socket_path).map_err(|e| e.to_string())?;
    info!("Listening on Unix Socket: {}", socket_path);

    loop {
        match listener.accept().await {
            Ok((mut socket, _)) => {
                let state_clone = state.clone();
                tokio::spawn(async move {
                    let mut buf = vec![0u8; 8192];
                    match socket.read(&mut buf).await {
                        Ok(n) if n > 0 => {
                            let request_str = String::from_utf8_lossy(&buf[..n]);
                            if let Ok(req) = serde_json::from_str::<IpcRequest>(&request_str) {
                                let mut st = state_clone.write().await;
                                let res = handlers::handle_request(req, &mut st).await;
                                let res_str = serde_json::to_string(&res).unwrap_or_default();
                                let _ = socket.write_all(res_str.as_bytes()).await;
                            }
                        }
                        _ => {}
                    }
                });
            }
            Err(e) => error!("Socket accept error: {}", e),
        }
    }
}

// ---------------------------------------------------------
// NAMED PIPE (Windows)
// ---------------------------------------------------------
#[cfg(target_os = "windows")]
async fn run_windows(state: Arc<RwLock<EngineState>>) -> Result<(), String> {
    let pipe_name = {
        let st = state.read().await;
        st.config.socket_path.clone()
    };

    info!("Listening on Named Pipe: {}", pipe_name);

    loop {
        let server = ServerOptions::new()
            .first_pipe_instance(false)
            .create(&pipe_name)
            .map_err(|e| e.to_string())?;

        server.connect().await.map_err(|e| e.to_string())?;

        let state_clone = state.clone();
        tokio::spawn(async move {
            let mut buf = vec![0u8; 8192];
            let mut server = server;
            match server.read(&mut buf).await {
                Ok(n) if n > 0 => {
                    let request_str = String::from_utf8_lossy(&buf[..n]);
                    if let Ok(req) = serde_json::from_str::<IpcRequest>(&request_str) {
                        let mut st = state_clone.write().await;
                        let res = handlers::handle_request(req, &mut st).await;
                        let res_str = serde_json::to_string(&res).unwrap_or_default();
                        let _ = server.write_all(res_str.as_bytes()).await;
                    }
                }
                _ => {}
            }
        });
    }
}