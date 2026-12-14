import { useState } from "react";
import { EngineAPI } from "../api/invoke";

export function useScan() {
  const [scanning, setScanning] = useState(false);
  const [progress, setProgress] = useState(0);
  const [result, setResult] = useState<{ threats_found: number } | null>(null);

  const startScan = async (type: "quick" | "full" | "custom") => {
    setScanning(true);
    setResult(null);
    setProgress(10); // Mock initial progress
    
    try {
      const res = await EngineAPI.startScan(type);
      setResult(res);
      setProgress(100);
    } catch (err) {
      console.error(err);
    } finally {
      setScanning(false);
    }
  };

  return { scanning, progress, result, startScan };
}