import { ReactNode } from "react";

export function Table({ headers, children }: { headers: string[]; children: ReactNode }) {
  return (
    <div className="w-full overflow-x-auto rounded-lg border border-dark-700">
      <table className="w-full text-left text-sm text-slate-300">
        <thead className="bg-dark-800 text-xs uppercase text-slate-400">
          <tr>
            {headers.map((h) => (
              <th key={h} className="px-4 py-3 font-medium">{h}</th>
            ))}
          </tr>
        </thead>
        <tbody className="divide-y divide-dark-700 bg-dark-900">
          {children}
        </tbody>
      </table>
    </div>
  );
}