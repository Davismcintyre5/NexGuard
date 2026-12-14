import { ScanStatusCard } from "../components/app/ScanStatusCard";
import { ScanProgress } from "../components/app/ScanProgress";
import { QuarantineList } from "../components/app/QuarantineList";

export default function Antivirus() {
  return (
    <div className="space-y-6">
      <div className="max-w-md">
        <ScanStatusCard />
        <ScanProgress />
      </div>
      <QuarantineList />
    </div>
  );
}