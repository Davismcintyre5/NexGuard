import { Shield, ShieldCheck, ShieldAlert, Loader2 } from "lucide-react";
import { Button } from "../ui/Button";
import { useScan } from "../../hooks/useScan";

export function ScanStatusCard() {
  const { scanning, result, startScan } = useScan();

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
          {scanning ? "Scanning in progress..." : result && result.threats_found > 0 ? "Threats Detected" : "You are protected"}
        </h2>
        
        <p className="text-sm text-slate-400 mb-6">
          {scanning 
            ? "Please wait while we scan your system."
            : result && result.threats_found > 0
            ? `We found ${result.threats_found} threats on your system. Check quarantine.`
            : "Your device is secure. Last scan found no threats."}
        </p>

        <div className="flex w-full gap-3">
          <Button 
            onClick={() => startScan("quick")} 
            disabled={scanning} 
            className="flex-1"
          >
            Quick Scan
          </Button>
          <Button 
            variant="secondary" 
            onClick={() => startScan("full")} 
            disabled={scanning} 
            className="flex-1"
          >
            Full Scan
          </Button>
        </div>
      </div>
    </div>
  );
}