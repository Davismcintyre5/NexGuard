import { useState } from "react";
import { ShieldAlert } from "lucide-react";
import { Checkbox } from "../ui/Checkbox";

export function KillSwitchToggle() {
  const [enabled, setEnabled] = useState(false);

  return (
    <div className="mt-6 flex items-center justify-between rounded-lg border border-dark-700 bg-dark-800 p-4">
      <div className="flex items-center gap-3">
        <ShieldAlert className="h-5 w-5 text-brand-500" />
        <div>
          <p className="text-sm font-medium text-white">Kill Switch</p>
          <p className="text-xs text-slate-400">Block internet if VPN drops</p>
        </div>
      </div>
      <Checkbox checked={enabled} onChange={(e) => setEnabled(e.target.checked)} />
    </div>
  );
}