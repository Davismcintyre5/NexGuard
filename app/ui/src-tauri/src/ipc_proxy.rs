use tokio::io::{AsyncReadExt, AsyncWriteExt};
use serde_json::json;
use crate::config::TauriConfig;

pub async fn forward_to_engine(command: &str, payload: Option<String>) -> Result<String, String> {
    let config = TauriConfig::load();

    // Parse the string payload into a JSON value so the engine gets an object, not a string
    let payload_value: serde_json::Value = match payload {
        Some(p) if !p.is_empty() => serde_json::from_str(&p).unwrap_or(serde_json::Value::Null),
        _ => serde_json::Value::Null,
    };

    let request = json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "command": command,
        "payload": payload_value,
        "token": get_ipc_token()
    });

    let request_str = request.to_string();

    #[cfg(target_os = "windows")]
    {
        use tokio::net::windows::named_pipe::ClientOptions;
        let mut client = ClientOptions::new()
            .open(&config.engine_socket_path)
            .map_err(|e| format!("Failed to open named pipe: {}", e))?;
            
        client.write_all(request_str.as_bytes()).await.map_err(|e| e.to_string())?;
        
        let mut buf = vec![0u8; 16384];
        let read_result = tokio::time::timeout(
            std::time::Duration::from_secs(300),
            client.read(&mut buf)
        ).await;

        match read_result {
            Ok(Ok(n)) => Ok(String::from_utf8_lossy(&buf[..n]).to_string()),
            Ok(Err(e)) => Err(format!("Read error: {}", e)),
            Err(_) => Err("Timeout: engine took too long to respond".into()),
        }
    }

    #[cfg(unix)]
    {
        use tokio::net::UnixStream;
        let mut stream = UnixStream::connect(&config.engine_socket_path)
            .await
            .map_err(|e| format!("Failed to connect to socket: {}", e))?;
            
        stream.write_all(request_str.as_bytes()).await.map_err(|e| e.to_string())?;
        
        let mut buf = vec![0u8; 16384];
        let read_result = tokio::time::timeout(
            std::time::Duration::from_secs(300),
            stream.read(&mut buf)
        ).await;

        match read_result {
            Ok(Ok(n)) => Ok(String::from_utf8_lossy(&buf[..n]).to_string()),
            Ok(Err(e)) => Err(format!("Read error: {}", e)),
            Err(_) => Err("Timeout: engine took too long to respond".into()),
        }
    }
}

fn get_ipc_token() -> String {
    const SERVICE_NAME: &str = "NexGuardEngine";
    const USER_NAME: &str = "IpcAuthToken";
    
    let entry = keyring::Entry::new(SERVICE_NAME, USER_NAME).ok();
    match entry {
        Some(e) => e.get_password().unwrap_or_else(|_| "dev-token-12345".to_string()),
        None => "dev-token-12345".to_string(),
    }
}