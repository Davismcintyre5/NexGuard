use tracing::{info, error};
use serde_json::json;
use crate::ipc::{IpcRequest, IpcResponse};
use crate::state::EngineState;
use crate::av::scan::{ScanRequest, quick, full, custom};
use crate::av::engine::signature::SignatureEngine;

pub async fn handle_request(req: IpcRequest, state: &mut EngineState) -> IpcResponse {
    let id = req.id.clone();

    // 1. Authenticate the request
    if !crate::ipc::auth::validate_token(state, &req.token) {
        return IpcResponse::error(id, "Unauthorized".into());
    }

    info!("IPC Command received: {}", req.command);

    // 2. Route the command
    match req.command.as_str() {
        "ping" => {
            IpcResponse::success(id, json!({"message": "pong", "version": "1.0.0"}))
        }
        
        "get_status" => {
            let status = json!({
                "engine_running": true,
                "av_active": state.av_enabled,
                "firewall_active": state.firewall_enabled,
                "vpn_active": state.vpn_connected,
            });
            IpcResponse::success(id, status)
        }

        "start_scan" => {
            let payload = req.payload.unwrap_or(json!({}));
            let scan_req: ScanRequest = match serde_json::from_value(payload) {
                Ok(r) => r,
                Err(e) => return IpcResponse::error(id, format!("Invalid payload: {}", e)),
            };

            let engine = SignatureEngine::new();
            let threats = match scan_req.scan_type {
                crate::av::scan::ScanType::Quick => quick::run(&engine, |_| {}).await,
                crate::av::scan::ScanType::Full => full::run(&engine, |_| {}).await,
                crate::av::scan::ScanType::Custom => {
                    let paths = scan_req.target_paths.unwrap_or_default();
                    custom::run(paths, &engine, |_| {}).await
                }
            };

            IpcResponse::success(id, json!({"threats_found": threats}))
        }

        "toggle_av" => {
            state.av_enabled = !state.av_enabled;
            IpcResponse::success(id, json!({"av_enabled": state.av_enabled}))
        }

        "toggle_firewall" => {
            state.firewall_enabled = !state.firewall_enabled;
            IpcResponse::success(id, json!({"firewall_enabled": state.firewall_enabled}))
        }

        "get_quarantine" => {
            // In a real app, query the SQLite DB for quarantined files
            IpcResponse::success(id, json!({"items": []}))
        }

        _ => {
            error!("Unknown IPC command: {}", req.command);
            IpcResponse::error(id, format!("Unknown command: {}", req.command))
        }
    }
}