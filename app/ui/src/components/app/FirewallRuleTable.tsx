import { Table } from "../ui/Table";
import { Badge } from "../ui/Badge";

export function FirewallRuleTable() {
  // Mock data (In production, this comes from the engine)
  const rules = [
    { id: "1", app: "Chrome", port: 443, protocol: "TCP", action: "allow", direction: "outbound" },
    { id: "2", app: "Unknown", ip: "192.168.1.100", port: 22, protocol: "TCP", action: "block", direction: "inbound" },
  ];

  return (
    <Table headers={["Application", "Target", "Port", "Protocol", "Action"]}>
      {rules.map((r) => (
        <tr key={r.id} className="hover:bg-dark-800/50">
          <td className="px-4 py-3 text-sm text-white">{r.app}</td>
          <td className="px-4 py-3 text-xs text-slate-400">{r.ip || "Any"}</td>
          <td className="px-4 py-3 text-xs text-slate-400">{r.port}</td>
          <td className="px-4 py-3 text-xs text-slate-400">{r.protocol}</td>
          <td className="px-4 py-3">
            <Badge variant={r.action === "allow" ? "success" : "danger"}>{r.action}</Badge>
          </td>
        </tr>
      ))}
    </Table>
  );
}