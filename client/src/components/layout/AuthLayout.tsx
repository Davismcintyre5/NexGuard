import { ReactNode } from 'react';
import { ShieldCheck } from 'lucide-react';
import { Link } from 'react-router-dom';

export default function AuthLayout({ children, title, subtitle }: { children: ReactNode; title: string; subtitle: string }) {
  return (
    <div className="mx-auto min-h-[calc(100vh-240px)] max-w-md px-5 py-16">
      <Link to="/" className="mb-8 flex items-center justify-center gap-2 text-lg font-bold"><ShieldCheck className="text-cyan-400" /> NexGuard</Link>
      <div className="card p-6 md:p-8">
        <h1 className="text-2xl font-bold">{title}</h1>
        <p className="mt-2 text-sm text-slate-400">{subtitle}</p>
        <div className="mt-6">{children}</div>
      </div>
    </div>
  );
}
