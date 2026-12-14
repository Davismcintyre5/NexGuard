import { useState, useEffect } from "react";
import { Table } from "../ui/Table";
import { EngineAPI } from "../../api/invoke";
import { formatDate } from "../../utils/format";
import { Button } from "../ui/Button";
import { Trash2, RotateCcw } from "lucide-react";

export function QuarantineList() {
  const [items, setItems] = useState<any[]>([]);

  useEffect(() => {
    EngineAPI.getQuarantine().then(res => setItems(res.items)).catch(console.error);
  }, []);

  return (
    <div className="mt-8">
      <h3 className="mb-4 text-lg font-semibold text-white">Quarantine Vault</h3>
      {items.length === 0 ? (
        <p className="text-sm text-slate-500">No files in quarantine.</p>
      ) : (
        <Table headers={["Threat Name", "Original Path", "Date", "Actions"]}>
          {items.map((item) => (
            <tr key={item.id} className="hover:bg-dark-800/50">
              <td className="px-4 py-3 font-medium text-red-400">{item.threat_name}</td>
              <td className="px-4 py-3 text-xs text-slate-400">{item.original_path}</td>
              <td className="px-4 py-3 text-xs text-slate-400">{formatDate(item.quarantined_at)}</td>
              <td className="px-4 py-3 flex gap-2">
                <Button size="sm" variant="ghost" title="Restore"><RotateCcw className="h-4 w-4" /></Button>
                <Button size="sm" variant="ghost" className="text-red-400 hover:text-red-300" title="Delete"><Trash2 className="h-4 w-4" /></Button>
              </td>
            </tr>
          ))}
        </Table>
      )}
    </div>
  );
}