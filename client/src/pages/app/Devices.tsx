import { Monitor } from 'lucide-react';

export default function Devices() {
  return <div><h1 className="page-title">Devices</h1><div className="card mt-6 flex items-center gap-4 p-6"><Monitor className="text-cyan-400"/><div><p className="font-semibold">No linked devices</p><p className="mt-1 text-sm text-slate-400">Desktop device registration will appear here.</p></div></div></div>;
}
