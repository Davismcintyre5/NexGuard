import { useState } from "react";
import { useVpn } from "../../hooks/useVpn";
import { Badge } from "../ui/Badge";

export function VpnServerList() {
  const { connect } = useVpn();
  const [servers] = useState([
    { id: "1", name: "Kenya - Nairobi", country: "Kenya", latency: 12 },
    { id: "2", name: "US - New York", country: "USA", latency: 180 },
    { id: "3", name: "UK - London", country: "UK", latency: 140 },
  ]);

  return (
    <div className="mt-6 space-y-2">
      <h3 className="text-sm font-medium text-slate-400 mb-2">Available Servers</h3>
      {servers.map((s) => (
        <div key={s.id} className="flex items-center justify-between rounded-lg border border-dark-700 bg-dark-800 p-3">
          <div>
            <p className="text-sm font-medium text-white">{s.name}</p>
            <p className="text-xs text-slate-500">{s.country}</p>
          </div>
          <div className="flex items-center gap-4">
            <span className={`text-xs font-mono ${s.latency < 50 ? "text-green-500" : "text-yellow-500"}`}>
              {s.latency} ms
            </span>
            <Badge variant="success">Fast</Badge>
          </div>
        </div>
      ))}
    </div>
  );
}