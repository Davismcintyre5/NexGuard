import { ShieldCheck, ShieldAlert, Loader2 } from "lucide-react";
import { Button } from "../ui/Button";
import { useScan } from "../../hooks/useScan";
import { ProgressBar } from "../ui/ProgressBar";

export function ScanStatusCard() {
  const { scanning, progress, currentFile, filesScanned, threatsFound, result, startScan } = useScan();

  return (
    <div className="rounded-xl border border-dark-700 bg-dark-800 p-6 shadow-sm">
      <div className="flex flex-col items-center text-center">
        {scanning ? (
          <Loader2 className="h-16 w-16 animate-spin text-brand-500 mb-4" />
        ) : result && result.threats_found > 0 ? (
          <ShieldAlert className="h-16 w-16 text-red-500 mb-4" />
        ) : (
          <ShieldCheck className="h-16 w-16 text-green-500 mb-4" />
        )}

        <h2 className="text-xl font-bold text-white mb-2">
          {scanning ? "Scanning in progress..."
            : result && result.threats_found > 0 ? `${result.threats_found} Threats Found`
            : result ? "Scan Complete - No Threats"
            : "You are protected"}
        </h2>
        
        {scanning ? (
          <div className="w-full mb-4">
            <p className="text-xs text-slate-500 mb-2 truncate">{currentFile || "Preparing..."}</p>
            <ProgressBar progress={progress} label={`${filesScanned} files scanned · ${threatsFound} threats`} />
          </div>
        ) : (
          <p className="text-sm text-slate-400 mb-6">
            {result && result.threats_found > 0 ? `We found ${result.threats_found} threats.` 
             : result ? "Your system is clean."
             : "Your device is secure. Last scan found no threats."}
          </p>
        )}

        <div className="flex w-full gap-3">
          <Button onClick={() => startScan("quick")} disabled={scanning} className="flex-1">
            Quick Scan
          </Button>
          <Button variant="secondary" onClick={() => startScan("full")} disabled={scanning} className="flex-1">
            Full Scan
          </Button>
        </div>
      </div>
    </div>
  );
}