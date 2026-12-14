use tokio::io::{AsyncReadExt, AsyncWriteExt};
use serde_json::json;
use crate::config::TauriConfig;

pub async fn forward_to_engine(command: &str, payload: Option<String>) -> Result<String, String> {
    let config = TauriConfig::load();

    let request = json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "command": command,
        "payload": payload,
        "token": config.ipc_token
    });

    let request_str = request.to_string();

    #[cfg(target_os = "windows")]
    {
        use tokio::net::windows::named_pipe::ClientOptions;
        let mut client = ClientOptions::new()
            .open(&config.engine_socket_path)
            .map_err(|e| format!("Failed to open named pipe: {}", e))?;
            
        client.write_all(request_str.as_bytes()).await.map_err(|e| e.to_string())?;
        
        let mut buf = vec![0u8; 8192];
        let n = client.read(&mut buf).await.map_err(|e| e.to_string())?;
        
        Ok(String::from_utf8_lossy(&buf[..n]).to_string())
    }

    #[cfg(unix)]
    {
        use tokio::net::UnixStream;
        let mut stream = UnixStream::connect(&config.engine_socket_path)
            .await
            .map_err(|e| format!("Failed to connect to socket: {}", e))?;
            
        stream.write_all(request_str.as_bytes()).await.map_err(|e| e.to_string())?;
        
        let mut buf = vec![0u8; 8192];
        let n = stream.read(&mut buf).await.map_err(|e| e.to_string())?;
        
        Ok(String::from_utf8_lossy(&buf[..n]).to_string())
    }
}