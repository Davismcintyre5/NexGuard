import { ProgressBar } from "../ui/ProgressBar";
import { useScan } from "../../hooks/useScan";

export function ScanProgress() {
  const { scanning, progress } = useScan();

  if (!scanning) return null;

  return (
    <div className="mt-4 rounded-lg bg-dark-900 p-4 border border-dark-700">
      <ProgressBar progress={progress} label="Scanning system..." />
    </div>
  );
}