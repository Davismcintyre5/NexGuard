use tracing::{info, error};
use serde_json::json;
use crate::ipc::{IpcRequest, IpcResponse};
use crate::state::{EngineState, ScanState};
use crate::av::scan::{ScanRequest, ScanType, quick, full, custom};
use crate::av::engine::signature::SignatureEngine;

pub async fn handle_request(req: IpcRequest, state: &mut EngineState) -> IpcResponse {
    let id = req.id.clone();

    if !crate::ipc::auth::validate_token(state, &req.token) {
        return IpcResponse::error(id, "Unauthorized".into());
    }

    info!("IPC Command received: {}", req.command);

    match req.command.as_str() {
        "ping" => IpcResponse::success(id, json!({"message": "pong"})),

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
            // If already scanning, reject
            if state.scan_state.read().await.scanning {
                return IpcResponse::error(id, "A scan is already in progress".into());
            }

            let payload = req.payload.clone().unwrap_or(json!({}));
            let scan_req: ScanRequest = match serde_json::from_value(payload) {
                Ok(r) => r,
                Err(e) => return IpcResponse::error(id, format!("Invalid payload: {}", e)),
            };

            // Reset scan state
            {
                let mut ss = state.scan_state.write().await;
                *ss = ScanState {
                    scanning: true,
                    finished: false,
                    ..Default::default()
                };
            }

            let scan_state = state.scan_state.clone();
            let scan_type = scan_req.scan_type.clone();
            let target_paths = scan_req.target_paths.clone();

            tokio::spawn(async move {
                let engine = SignatureEngine::new();
                let scanner = scan_state.clone();

                let result = match scan_type {
                    ScanType::Quick => quick::run(&engine, |p| {
                        // Update progress via a blocking lock (fast)
                        let scanner = scanner.clone();
                        tokio::task::block_in_place(|| {
                            tokio::runtime::Handle::current().block_on(async {
                                let mut ss = scanner.write().await;
                                ss.current_file = p.current_file;
                                ss.files_scanned = p.files_scanned;
                                ss.threats_found = p.threats_found;
                                ss.percent_complete = p.percent_complete;
                            });
                        });
                    }).await,
                    ScanType::Full => full::run(&engine, |p| {
                        let scanner = scanner.clone();
                        tokio::task::block_in_place(|| {
                            tokio::runtime::Handle::current().block_on(async {
                                let mut ss = scanner.write().await;
                                ss.current_file = p.current_file;
                                ss.files_scanned = p.files_scanned;
                                ss.threats_found = p.threats_found;
                                ss.percent_complete = p.percent_complete;
                            });
                        });
                    }).await,
                    ScanType::Custom => {
                        let paths = target_paths.unwrap_or_default();
                        custom::run(paths, &engine, |_| {}).await
                    }
                };

                let mut ss = scan_state.write().await;
                ss.scanning = false;
                ss.finished = true;
                ss.percent_complete = 100.0;
                ss.last_threats = result;
                tracing::info!("Scan finished. Threats: {}", result);
            });

            IpcResponse::success(id, json!({"status": "scan_started"}))
        }

        "get_scan_status" => {
            let ss = state.scan_state.read().await;
            IpcResponse::success(id, json!({
                "scanning": ss.scanning,
                "finished": ss.finished,
                "current_file": ss.current_file,
                "files_scanned": ss.files_scanned,
                "threats_found": ss.threats_found,
                "percent_complete": ss.percent_complete,
                "last_threats": ss.last_threats,
            }))
        }

        "toggle_av" => {
            state.av_enabled = !state.av_enabled;
            IpcResponse::success(id, json!({"av_enabled": state.av_enabled}))
        }

        "toggle_firewall" => {
            let payload = req.payload.clone().unwrap_or(json!({}));
            let enabled = payload["enabled"].as_bool().unwrap_or(!state.firewall_enabled);

            let result = if enabled {
                crate::firewall::apply_profile(&state.firewall_profile)
            } else {
                crate::firewall::os::reset_os_rules()
            };

            if let Err(e) = result {
                return IpcResponse::error(id, format!("Failed to update firewall: {}", e));
            }

            state.firewall_enabled = enabled;
            IpcResponse::success(id, json!({"firewall_enabled": state.firewall_enabled}))
        }

        "get_quarantine" => {
            match crate::state::store::get_quarantine_items(&state.db).await {
                Ok(items) => IpcResponse::success(id, json!({"items": items})),
                Err(e) => IpcResponse::error(id, format!("Failed to fetch quarantine: {}", e)),
            }
        }

        "vpn_connect" => {
            let payload = req.payload.clone().unwrap_or(json!({}));
            let server_id = payload["server_id"].as_str().unwrap_or("default");
            state.vpn_connected = true;
            IpcResponse::success(id, json!({"connected": true, "server_id": server_id}))
        }

        "vpn_disconnect" => {
            state.vpn_connected = false;
            IpcResponse::success(id, json!({"connected": false}))
        }

        "vpn_get_status" => {
            IpcResponse::success(id, json!({
                "connected": state.vpn_connected,
                "ip": if state.vpn_connected { Some("10.0.0.2") } else { None }
            }))
        }

        "set_firewall_profile" => {
            let payload = req.payload.clone().unwrap_or(json!({}));
            let profile = payload["profile"].as_str().unwrap_or("home");

            if let Err(e) = crate::firewall::apply_profile(profile) {
                return IpcResponse::error(id, format!("Failed to apply firewall profile: {}", e));
            }

            state.firewall_profile = profile.to_string();
            state.firewall_enabled = true;
            IpcResponse::success(id, json!({"profile": profile, "firewall_enabled": true}))
        }

        "get_active_connections" => {
            let connections = crate::firewall::engine::connection_track::get_active_connections();
            IpcResponse::success(id, json!({"connections": connections}))
        }

        _ => {
            error!("Unknown IPC command: {}", req.command);
            IpcResponse::error(id, format!("Unknown command: {}", req.command))
        }
    }
}