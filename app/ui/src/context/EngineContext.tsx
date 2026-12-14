import React, { createContext, useContext, useState, useEffect } from "react";
import { EngineAPI } from "../api/invoke";

interface EngineStatus {
  engine_running: boolean;
  av_active: boolean;
  firewall_active: boolean;
  vpn_active: boolean;
}

interface EngineContextType {
  status: EngineStatus | null;
  refreshStatus: () => Promise<void>;
}

const EngineContext = createContext<EngineContextType | null>(null);

export function EngineProvider({ children }: { children: React.ReactNode }) {
  const [status, setStatus] = useState<EngineStatus | null>(null);

  const refreshStatus = async () => {
    try {
      const data = await EngineAPI.getStatus();
      setStatus(data);
    } catch (err) {
      console.error("Failed to contact engine:", err);
      setStatus({ engine_running: false, av_active: false, firewall_active: false, vpn_active: false });
    }
  };

  useEffect(() => {
    refreshStatus();
    const interval = setInterval(refreshStatus, 5000);
    return () => clearInterval(interval);
  }, []);

  return (
    <EngineContext.Provider value={{ status, refreshStatus }}>
      {children}
    </EngineContext.Provider>
  );
}

export function useEngine() {
  const context = useContext(EngineContext);
  if (!context) throw new Error("useEngine must be used within EngineProvider");
  return context;
}