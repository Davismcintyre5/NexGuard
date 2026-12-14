import { useLocation } from "react-router-dom";
import { useEngine } from "../../context/EngineContext";
import { Badge } from "../ui/Badge";

export function AppHeader() {
  const location = useLocation();
  const { status } = useEngine();

  // Simple title mapping based on route
  const getTitle = () => {
    const path = location.pathname;
    if (path === "/" || path === "/dashboard") return "Dashboard";
    if (path === "/antivirus") return "Antivirus";
    if (path === "/firewall") return "Firewall";
    if (path === "/vpn") return "VPN";
    if (path === "/subscription") return "Subscription";
    if (path === "/account") return "Account";
    return "NexGuard";
  };

  return (
    <header className="flex h-16 items-center justify-between border-b border-dark-700 bg-dark-900/80 px-6 backdrop-blur-md">
      <h1 className="text-xl font-semibold text-white">{getTitle()}</h1>

      <div className="flex items-center gap-4">
        <div className="flex items-center gap-2 text-sm text-slate-400">
          <span>Engine:</span>
          {status?.engine_running ? (
            <Badge variant="success">Connected</Badge>
          ) : (
            <Badge variant="danger">Disconnected</Badge>
          )}
        </div>
      </div>
    </header>
  );
}