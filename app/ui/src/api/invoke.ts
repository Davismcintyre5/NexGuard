import { invoke } from "@tauri-apps/api/core";

// Generic helper to call the engine
async function callEngine<T>(command: string, payload?: any): Promise<T> {
  try {
    const response = await invoke<string>("send_ipc_request", {
      command,
      payload: payload ? JSON.stringify(payload) : null,
    });

    const parsed = JSON.parse(response);
    
    if (parsed.status === "error") {
      throw new Error(parsed.error);
    }
    
    return parsed.data as T;
  } catch (error) {
    console.error(`Engine IPC Error [${command}]:`, error);
    throw error;
  }
}

// ---------------------------------------------------------
// Engine API Wrappers
// ---------------------------------------------------------

export const EngineAPI = {
  // Health
  ping: () => callEngine<{ message: string; version: string }>("ping"),
  
  getStatus: () => callEngine<{
    engine_running: boolean;
    av_active: boolean;
    firewall_active: boolean;
    vpn_active: boolean;
  }>("get_status"),

  // Antivirus
  startScan: (scanType: "quick" | "full" | "custom", paths?: string[]) => 
    callEngine<{ status: string }>("start_scan", { 
      scan_type: scanType, 
      target_paths: paths || null 
    }),

  getScanStatus: () => callEngine<{
    scanning: boolean;
    finished: boolean;
    current_file: string;
    files_scanned: number;
    threats_found: number;
    percent_complete: number;
    last_threats: number;
  }>("get_scan_status"),
  
  toggleAV: (enabled: boolean) =>
    callEngine<{ av_enabled: boolean }>("toggle_av", { enabled }),

  getQuarantine: () => 
    callEngine<{ items: any[] }>("get_quarantine"),

  // Firewall
  toggleFirewall: (enabled: boolean) =>
    callEngine<{ firewall_enabled: boolean }>("toggle_firewall", { enabled }),

  setFirewallProfile: (profile: "home" | "public" | "custom") => 
    callEngine<{ profile: string }>("set_firewall_profile", { profile }),

  getConnections: () => 
    callEngine<{ connections: any[] }>("get_active_connections"),

  // VPN
  connectVPN: (serverId: string) => 
    callEngine<{ connected: boolean }>("vpn_connect", { server_id: serverId }),

  disconnectVPN: () => 
    callEngine<{ connected: boolean }>("vpn_disconnect"),

  getVPNStatus: () => 
    callEngine<{ connected: boolean; ip: string | null }>("vpn_get_status"),
};