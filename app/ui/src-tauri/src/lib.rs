pub mod ipc_proxy;
pub mod config;
pub mod tray;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct PingResponse {
    status: String,
    engine_connected: bool,
}

#[tauri::command]
async fn send_ipc_request(command: String, payload: Option<String>) -> Result<String, String> {
    match crate::ipc_proxy::forward_to_engine(&command, payload).await {
        Ok(response) => Ok(response),
        Err(e) => Err(format!("Engine connection failed: {}", e)),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_http::init())
        .invoke_handler(tauri::generate_handler![send_ipc_request])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}