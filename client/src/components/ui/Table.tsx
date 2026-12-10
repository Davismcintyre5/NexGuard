import { ReactNode } from 'react';
export function Table({ headers, children }: { headers: string[]; children: ReactNode }) {
  return (
    <div className="overflow-x-auto"><table className="w-full text-left text-sm">
      <thead><tr>{headers.map((header) => <th key={header} className="border-b border-white/10 px-4 py-3 font-medium text-slate-400">{header}</th>)}</tr></thead>
      <tbody>{children}</tbody>
    </table></div>
  );
}
