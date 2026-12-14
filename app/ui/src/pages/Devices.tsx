import { useState, useEffect } from "react";
import { Monitor, Smartphone, Laptop } from "lucide-react";
import { api } from "../api/axios";
import { Table } from "../components/ui/Table";
import { Badge } from "../components/ui/Badge";
import { formatDate } from "../utils/format";
import { Spinner } from "../components/ui/Spinner";

export default function Devices() {
  const [devices, setDevices] = useState<any[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    api.get("/api/devices")
      .then((res) => setDevices(res.data || []))
      .catch((err) => console.error("Failed to fetch devices", err))
      .finally(() => setLoading(false));
  }, []);

  const getIcon = (os: string) => {
    const lower = os?.toLowerCase() || "";
    if (lower.includes("windows") || lower.includes("mac") || lower.includes("linux")) return Monitor;
    if (lower.includes("ios") || lower.includes("android")) return Smartphone;
    return Laptop;
  };

  if (loading) return <Spinner size="lg" />;

  return (
    <div className="space-y-6">
      <div>
        <h2 className="text-lg font-semibold text-white">Devices</h2>
        <p className="text-sm text-slate-400">Manage devices linked to your NexGuard account.</p>
      </div>

      {devices.length === 0 ? (
        <div className="rounded-xl border border-dark-700 bg-dark-800 p-8 text-center">
          <Monitor className="mx-auto h-12 w-12 text-slate-600 mb-4" />
          <p className="text-sm text-slate-400">No devices registered yet.</p>
        </div>
      ) : (
        <Table headers={["Device", "OS", "Status", "Last Seen"]}>
          {devices.map((d) => {
            const Icon = getIcon(d.os);
            return (
              <tr key={d.id} className="hover:bg-dark-800/50">
                <td className="px-4 py-3">
                  <div className="flex items-center gap-3">
                    <Icon className="h-5 w-5 text-brand-500" />
                    <span className="text-sm font-medium text-white">{d.name || "Unknown Device"}</span>
                  </div>
                </td>
                <td className="px-4 py-3 text-xs text-slate-400">{d.os || "—"}</td>
                <td className="px-4 py-3">
                  <Badge variant={d.is_active ? "success" : "default"}>
                    {d.is_active ? "Active" : "Inactive"}
                  </Badge>
                </td>
                <td className="px-4 py-3 text-xs text-slate-400">{formatDate(d.last_seen)}</td>
              </tr>
            );
          })}
        </Table>
      )}
    </div>
  );
}