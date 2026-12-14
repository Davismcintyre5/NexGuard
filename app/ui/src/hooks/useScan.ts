import { useState, useRef } from "react";
import { EngineAPI } from "../api/invoke";

export function useScan() {
  const [scanning, setScanning] = useState(false);
  const [progress, setProgress] = useState(0);
  const [currentFile, setCurrentFile] = useState("");
  const [filesScanned, setFilesScanned] = useState(0);
  const [threatsFound, setThreatsFound] = useState(0);
  const [result, setResult] = useState<{ threats_found: number } | null>(null);
  const pollRef = useRef<number | null>(null);

  const startScan = async (type: "quick" | "full" | "custom") => {
    setScanning(true);
    setResult(null);
    setProgress(0);
    setFilesScanned(0);
    setThreatsFound(0);

    try {
      await EngineAPI.startScan(type);

      // Poll every 1 second
      pollRef.current = window.setInterval(async () => {
        try {
          const status = await EngineAPI.getScanStatus();
          setProgress(status.percent_complete);
          setCurrentFile(status.current_file);
          setFilesScanned(status.files_scanned);
          setThreatsFound(status.threats_found);

          if (status.finished || !status.scanning) {
            if (pollRef.current) window.clearInterval(pollRef.current);
            setScanning(false);
            setResult({ threats_found: status.last_threats });
            setProgress(100);
          }
        } catch (err) {
          console.error("Failed to poll scan status:", err);
        }
      }, 1000);
    } catch (err: any) {
      setScanning(false);
      console.error("Scan failed:", err);
    }
  };

  return { scanning, progress, currentFile, filesScanned, threatsFound, result, startScan };
}