import { VpnStatusCard } from "../components/app/VpnStatusCard";
import { VpnServerList } from "../components/app/VpnServerList";
import { KillSwitchToggle } from "../components/app/KillSwitchToggle";

export default function Vpn() {
  return (
    <div className="grid gap-6 md:grid-cols-2">
      <div>
        <VpnStatusCard />
        <KillSwitchToggle />
      </div>
      <div>
        <VpnServerList />
      </div>
    </div>
  );
}