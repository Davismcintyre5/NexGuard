import { useState, useEffect } from "react";
import { EngineAPI } from "../api/invoke";

export function useVpn() {
  const [connected, setConnected] = useState(false);
  const [loading, setLoading] = useState(false);

  const refresh = async () => {
    try {
      const status = await EngineAPI.getVPNStatus();
      setConnected(status.connected);
    } catch {}
  };

  useEffect(() => {
    refresh();
    const interval = setInterval(refresh, 5000);
    return () => clearInterval(interval);
  }, []);

  const connect = async (serverId: string) => {
    setLoading(true);
    try {
      await EngineAPI.connectVPN(serverId);
      setConnected(true);
    } finally {
      setLoading(false);
    }
  };

  const disconnect = async () => {
    setLoading(true);
    try {
      await EngineAPI.disconnectVPN();
      setConnected(false);
    } finally {
      setLoading(false);
    }
  };

  return { connected, loading, connect, disconnect };
}