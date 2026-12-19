pub mod ipc_proxy;
pub mod config;
pub mod tray;

use tauri::Manager;
use tauri_plugin_shell::ShellExt;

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
        .setup(|app| {
            // Resolve the sidecar path from Tauri's resource directory
            let sidecar_path = app
                .path()
                .resource_dir()
                .unwrap()
                .join("nexguard-engine.exe");

            let mut cmd = std::process::Command::new(&sidecar_path);

            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x08000000); // CREATE_NO_WINDOW
            }

            match cmd.spawn() {
                Ok(_) => println!("✅ NexGuard engine spawned"),
                Err(e) => eprintln!("❌ Failed to spawn engine: {}", e),
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![send_ipc_request])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}