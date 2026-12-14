import { useState } from "react";
import { EngineAPI } from "../api/invoke";

export function useVpn() {
  const [connected, setConnected] = useState(false);
  const [loading, setLoading] = useState(false);

  const connect = async (serverId: string) => {
    setLoading(true);
    try {
      await EngineAPI.connectVPN(serverId);
      setConnected(true);
    } catch (err) {
      console.error(err);
    } finally {
      setLoading(false);
    }
  };

  const disconnect = async () => {
    setLoading(true);
    try {
      await EngineAPI.disconnectVPN();
      setConnected(false);
    } catch (err) {
      console.error(err);
    } finally {
      setLoading(false);
    }
  };

  return { connected, loading, connect, disconnect };
}