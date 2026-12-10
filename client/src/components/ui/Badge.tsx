export default function Badge({ children, tone = 'neutral' }: { children: React.ReactNode; tone?: 'neutral' | 'success' | 'warning' }) {
  const colors = { neutral: 'bg-slate-500/15 text-slate-300', success: 'bg-emerald-400/15 text-emerald-300', warning: 'bg-amber-400/15 text-amber-300' };
  return <span className={`inline-flex rounded-full px-2.5 py-1 text-xs font-semibold ${colors[tone]}`}>{children}</span>;
}
