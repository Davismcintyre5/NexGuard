mod config;
mod error;
mod verifier;
mod ipc;
mod state;
mod av;
mod firewall;
mod vpn;
mod feed;
mod telemetry;
mod service;

use config::EngineConfig;
use state::EngineState;
use tracing::{info, error};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use std::sync::Arc;
use tokio::sync::RwLock;

#[tokio::main]
async fn main() {
    // 1. Initialize Tracing (Console + File in %LOCALAPPDATA%\NexGuard\logs)
    let log_dir = dirs::data_local_dir()
        .unwrap_or_else(|| std::path::PathBuf::from("."))
        .join("NexGuard")
        .join("logs");

    let _ = std::fs::create_dir_all(&log_dir);

    let file_appender = tracing_appender::rolling::daily(&log_dir, "nexguard-engine.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer()) // Console layer
        .with(tracing_subscriber::fmt::layer().with_writer(non_blocking)) // File layer
        .init();

    // 2. Handle CLI Flags for OS Service
    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        match args[1].as_str() {
            "--install" => {
                info!("Installing NexGuard Engine as an OS Service...");
                if let Err(e) = service::install_service() {
                    eprintln!("❌ Failed to install service: {}", e);
                } else {
                    println!("✅ Service installed successfully.");
                }
                drop(guard);
                return;
            }
            "--uninstall" => {
                info!("Uninstalling NexGuard Engine OS Service...");
                if let Err(e) = service::uninstall_service() {
                    eprintln!("❌ Failed to uninstall service: {}", e);
                } else {
                    println!("✅ Service uninstalled successfully.");
                }
                drop(guard);
                return;
            }
            _ => {}
        }
    }

    info!("Starting NexGuard Engine Daemon...");

    // 3. Load Config
    let config = EngineConfig::default();

    // 4. Initialize State (Database, Keychain Token, Dirs)
    let state = match EngineState::new(&config).await {
        Ok(s) => Arc::new(RwLock::new(s)),
        Err(e) => {
            error!("Failed to initialize engine state: {}", e);
            std::process::exit(1);
        }
    };

    {
        let mut state = state.write().await;
        match crate::firewall::apply_profile(&state.firewall_profile) {
            Ok(_) => {
                state.firewall_enabled = true;
                info!("Windows firewall profile '{}' applied.", state.firewall_profile);
            }
            Err(e) => {
                state.firewall_enabled = false;
                error!("Failed to apply initial firewall profile: {}", e);
            }
        }
    }

    // 5. Spawn Background Tasks
    let state_clone_telemetry = Arc::clone(&state);
    tokio::spawn(async move {
        telemetry::queue::run(state_clone_telemetry).await;
    });

    let state_clone_feed = Arc::clone(&state);
    tokio::spawn(async move {
        // Fetch feeds every 6 hours
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(6 * 3600));
        loop {
            interval.tick().await;
            let api_url = {
                let st = state_clone_feed.read().await;
                st.config.api_url.clone()
            };
            if let Ok(Some(manifest)) = feed::manifest::fetch_and_verify_manifest(&api_url).await {
                let mut st = state_clone_feed.write().await;
                if let Ok(_) = feed::apply::apply_feed_update(&manifest, &mut st).await {
                    let _ = feed::ack::send_ack(&api_url, manifest.version, "success").await;
                }
            }
        }
    });

    // 6. Start the IPC Server (Blocks forever)
    info!("Starting IPC Server on {}", config.socket_path);
    if let Err(e) = ipc::server::run(state).await {
        error!("IPC Server crashed: {}", e);
        std::process::exit(1);
    }

    // Keep the file logging guard alive for the duration of the process
    drop(guard);
}