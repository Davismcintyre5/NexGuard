import { ScanStatusCard } from "../components/app/ScanStatusCard";
import { ScanProgress } from "../components/app/ScanProgress";
import { TrialBanner } from "../components/app/TrialBanner";
import { useEngine } from "../context/EngineContext";
import { Flame, Globe } from "lucide-react";
import { Badge } from "../components/ui/Badge";
import { useNavigate } from "react-router-dom";

export default function Dashboard() {
  const { status } = useEngine();
  const navigate = useNavigate();

  return (
    <div className="space-y-6">
      <TrialBanner />

      <div className="grid gap-6 md:grid-cols-3">
        {/* Antivirus Status */}
        <div className="rounded-xl border border-dark-700 bg-dark-800 p-6">
          <div className="flex items-center justify-between mb-4">
            <h3 className="font-semibold text-white">Antivirus</h3>
            <Badge variant={status?.av_active ? "success" : "danger"}>
              {status?.av_active ? "Active" : "Disabled"}
            </Badge>
          </div>
          <p className="text-sm text-slate-400">Real-time protection is {status?.av_active ? "running" : "stopped"}.</p>
        </div>

        {/* Firewall Status */}
        <div className="rounded-xl border border-dark-700 bg-dark-800 p-6">
          <div className="flex items-center justify-between mb-4">
            <h3 className="font-semibold text-white">Firewall</h3>
            <Badge variant={status?.firewall_active ? "success" : "danger"}>
              {status?.firewall_active ? "Active" : "Disabled"}
            </Badge>
          </div>
          <p className="text-sm text-slate-400">Network filtering is {status?.firewall_active ? "enabled" : "disabled"}.</p>
        </div>

        {/* VPN Status */}
        <div className="rounded-xl border border-dark-700 bg-dark-800 p-6">
          <div className="flex items-center justify-between mb-4">
            <h3 className="font-semibold text-white">VPN</h3>
            <Badge variant={status?.vpn_active ? "success" : "default"}>
              {status?.vpn_active ? "Connected" : "Disconnected"}
            </Badge>
          </div>
          <p className="text-sm text-slate-400">Your IP is {status?.vpn_active ? "protected" : "exposed"}.</p>
        </div>
      </div>

      <div className="grid gap-6 md:grid-cols-2">
        <div>
          <ScanStatusCard />
          <ScanProgress />
        </div>
        <div className="rounded-xl border border-dark-700 bg-dark-800 p-6">
          <h3 className="text-lg font-semibold text-white mb-4">Quick Actions</h3>
          <div className="space-y-3">
            <button
              type="button"
              onClick={() => navigate("/firewall")}
              className="flex w-full items-center gap-3 rounded-lg border border-dark-700 bg-dark-900 p-3 hover:bg-dark-800 transition-colors"
            >
              <Flame className="h-5 w-5 text-brand-500" />
              <span className="text-sm font-medium text-white">Open Firewall Rules</span>
            </button>
            <button
              type="button"
              onClick={() => navigate("/vpn")}
              className="flex w-full items-center gap-3 rounded-lg border border-dark-700 bg-dark-900 p-3 hover:bg-dark-800 transition-colors"
            >
              <Globe className="h-5 w-5 text-brand-500" />
              <span className="text-sm font-medium text-white">Connect VPN</span>
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}