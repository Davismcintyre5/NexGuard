import { FirewallProfileSwitch } from "../components/app/FirewallProfileSwitch";
import { FirewallRuleTable } from "../components/app/FirewallRuleTable";

export default function Firewall() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-lg font-semibold text-white">Firewall Rules</h2>
          <p className="text-sm text-slate-400">Control inbound and outbound network traffic.</p>
        </div>
        <FirewallProfileSwitch />
      </div>
      <FirewallRuleTable />
    </div>
  );
}