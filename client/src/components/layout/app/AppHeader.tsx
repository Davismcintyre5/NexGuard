import { Link } from 'react-router-dom';
import { Menu, ShieldCheck, X } from 'lucide-react';
import { useAuth } from '../../../context/AuthContext';
import { usePublicAppConfig } from '../../../context/PublicAppContext';

export default function AppHeader({ menuOpen, onMenuClick }: { menuOpen: boolean; onMenuClick: () => void }) {
  const { user, logout } = useAuth();
  const { config } = usePublicAppConfig();
  return (
    <header className="sticky top-0 z-50 border-b border-white/[0.07] bg-[#0b1626]">
      <div className="mx-auto flex h-16 max-w-7xl items-center justify-between gap-3 px-4 sm:px-5">
        <button
          type="button"
          className="grid h-10 w-10 shrink-0 place-items-center rounded-lg text-slate-300 hover:bg-white/5 md:hidden"
          aria-label={menuOpen ? 'Close navigation menu' : 'Open navigation menu'}
          aria-expanded={menuOpen}
          aria-controls="app-mobile-navigation"
          onClick={onMenuClick}
        >
          {menuOpen ? <X size={21} /> : <Menu size={21} />}
        </button>
        <Link to="/app/dashboard" className="flex items-center gap-2 font-bold"><ShieldCheck className="text-cyan-400" /> {config?.settings.app_name || 'NexGuard'}</Link>
        <div className="flex min-w-0 items-center gap-2 text-sm sm:gap-3">
          <span className="hidden max-w-48 truncate text-slate-400 lg:inline">{user?.email}</span>
          <button onClick={logout} className="shrink-0 rounded-lg border border-white/10 px-2.5 py-2 hover:bg-white/5 sm:px-3">Sign out</button>
        </div>
      </div>
    </header>
  );
}
