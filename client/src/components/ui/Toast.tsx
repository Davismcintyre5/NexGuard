export default function Toast({ message, type = 'success' }: { message: string; type?: 'success' | 'error' }) {
  return <div className={`rounded-xl border px-4 py-3 text-sm ${type === 'error' ? 'border-red-400/30 bg-red-950 text-red-100' : 'border-cyan-400/30 bg-slate-900 text-cyan-100'}`}>{message}</div>;
}
