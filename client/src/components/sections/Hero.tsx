import { Link } from 'react-router-dom';
import { ArrowRight, ShieldCheck } from 'lucide-react';
import { usePublicAppConfig } from '../../context/PublicAppContext';

export default function Hero() {
  const { config } = usePublicAppConfig();
  return <section className="mx-auto max-w-7xl px-4 py-16 text-center sm:px-5 sm:py-20 md:py-28"><div className="mx-auto mb-5 inline-flex max-w-full items-center gap-2 rounded-full border border-cyan-400/20 bg-cyan-400/[0.07] px-3 py-1 text-xs text-cyan-300"><ShieldCheck size={14} className="shrink-0"/> Real-time application protection</div><h1 className="mx-auto max-w-4xl text-4xl font-bold leading-[1.05] tracking-tight sm:text-5xl md:text-7xl">Stop threats before they reach your application.</h1><p className="mx-auto mt-6 max-w-2xl text-base text-slate-400 sm:text-lg">{config?.settings.tagline || 'NexGuard gives teams a simple API to inspect traffic, block abuse, and protect every request.'}</p><div className="mt-8 flex flex-wrap justify-center gap-3"><Link to="/signup" className="btn-primary">Start free <ArrowRight size={18}/></Link><Link to="/login" className="btn-secondary">Sign in</Link></div></section>;
}
