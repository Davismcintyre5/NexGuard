import { Link } from 'react-router-dom';
import { Menu, ShieldCheck, X } from 'lucide-react';
import { useState } from 'react';
import { usePublicAppConfig } from '../../../context/PublicAppContext';

export default function PublicHeader() {
  const [menuOpen, setMenuOpen] = useState(false);
  const { config } = usePublicAppConfig();
  const appName = config?.settings.app_name || 'NexGuard';
  return (
    <header className="sticky top-0 z-40 border-b border-white/[0.07] bg-[#08111f]/95 backdrop-blur">
      <div className="mx-auto flex h-16 max-w-7xl items-center justify-between px-4 sm:px-5">
        <Link to="/" className="flex items-center gap-2 font-bold text-white"><ShieldCheck className="text-cyan-400" /> {appName}</Link>
        <nav className="hidden items-center gap-3 text-sm md:flex">
          <Link to="/#features" className="px-3 py-2 text-slate-300 hover:text-white">Features</Link>
          <Link to="/#pricing" className="px-3 py-2 text-slate-300 hover:text-white">Pricing</Link>
          <Link to="/#faq" className="px-3 py-2 text-slate-300 hover:text-white">FAQ</Link>
          <Link to="/downloads" className="px-3 py-2 text-slate-300 hover:text-white">Downloads</Link>
          <Link to="/login" className="px-3 py-2 text-slate-300 hover:text-white">Sign in</Link>
          <Link to="/signup" className="btn-primary px-4 py-2">Get started</Link>
        </nav>
        <button
          type="button"
          className="grid h-10 w-10 place-items-center rounded-lg text-slate-300 hover:bg-white/5 md:hidden"
          aria-label={menuOpen ? 'Close navigation menu' : 'Open navigation menu'}
          aria-expanded={menuOpen}
          aria-controls="public-mobile-navigation"
          onClick={() => setMenuOpen((open) => !open)}
        >
          {menuOpen ? <X size={21} /> : <Menu size={21} />}
        </button>
      </div>
      {menuOpen && (
        <nav id="public-mobile-navigation" className="absolute left-0 right-0 top-full flex flex-col gap-1 border-b border-white/10 bg-[#0b1626] p-4 text-sm shadow-xl md:hidden">
          <Link to="/#features" onClick={() => setMenuOpen(false)} className="rounded-lg px-3 py-3 text-slate-300 hover:bg-white/5">Features</Link>
          <Link to="/#pricing" onClick={() => setMenuOpen(false)} className="rounded-lg px-3 py-3 text-slate-300 hover:bg-white/5">Pricing</Link>
          <Link to="/#faq" onClick={() => setMenuOpen(false)} className="rounded-lg px-3 py-3 text-slate-300 hover:bg-white/5">FAQ</Link>
          <Link to="/downloads" onClick={() => setMenuOpen(false)} className="rounded-lg px-3 py-3 text-slate-300 hover:bg-white/5">Downloads</Link>
          <Link to="/login" onClick={() => setMenuOpen(false)} className="rounded-lg px-3 py-3 text-slate-300 hover:bg-white/5">Sign in</Link>
          <Link to="/signup" onClick={() => setMenuOpen(false)} className="btn-primary">Get started</Link>
        </nav>
      )}
    </header>
  );
}
