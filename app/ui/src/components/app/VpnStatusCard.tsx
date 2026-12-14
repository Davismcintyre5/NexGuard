import { Globe, Power } from "lucide-react";
import { useVpn } from "../../hooks/useVpn";
import { Button } from "../ui/Button";

export function VpnStatusCard() {
  const { connected, loading, connect, disconnect } = useVpn();

  return (
    <div className="rounded-xl border border-dark-700 bg-dark-800 p-8 text-center">
      <Globe className={`mx-auto h-20 w-20 mb-6 ${connected ? "text-green-500" : "text-slate-500"}`} />
      
      <h2 className="text-2xl font-bold text-white mb-2">
        {connected ? "VPN Connected" : "VPN Disconnected"}
      </h2>
      
      <p className="text-sm text-slate-400 mb-8">
        {connected ? "Your traffic is encrypted and secure." : "Your traffic is exposed. Connect to a server."}
      </p>

      <Button
        size="lg"
        variant={connected ? "danger" : "primary"}
        onClick={connected ? disconnect : () => connect("fastest-server")}
        loading={loading}
        className="w-full max-w-xs mx-auto"
      >
        <Power className="mr-2 h-5 w-5" />
        {connected ? "Disconnect" : "Connect Now"}
      </Button>
    </div>
  );
}