import { NavLink } from 'react-router-dom';
import { LayoutDashboard, CreditCard, KeyRound, Monitor, Download, UserCircle, ShieldAlert, Code2 } from 'lucide-react';

const links = [
  ['/app/dashboard', LayoutDashboard, 'Dashboard'],
  ['/app/subscription', CreditCard, 'Subscription'],
  ['/app/keys', KeyRound, 'API keys'],
  ['/app/devices', Monitor, 'Devices'],
  ['/app/threats', ShieldAlert, 'Threats'],
  ['/app/developer-support', Code2, 'Developers'],
  ['/app/downloads', Download, 'Downloads'],
  ['/app/account', UserCircle, 'Account'],
] as const;

export default function AppSidebar({ mobileOpen, onNavigate }: { mobileOpen: boolean; onNavigate: () => void }) {
  const navigation = (
    <nav className="space-y-1">
      {links.map(([to, Icon, label]) => (
        <NavLink
          key={to}
          to={to}
          onClick={onNavigate}
          className={({ isActive }) => `flex items-center gap-3 rounded-xl px-3 py-3 text-sm ${isActive ? 'bg-cyan-400/10 text-cyan-300' : 'text-slate-400 hover:bg-white/[0.04] hover:text-white'}`}
        >
          <Icon size={18} /> {label}
        </NavLink>
      ))}
    </nav>
  );

  return (
    <>
      <aside className="hidden w-56 shrink-0 border-r border-white/[0.07] p-5 md:block">
        <div className="sticky top-24">{navigation}</div>
      </aside>
      {mobileOpen && (
        <div id="app-mobile-navigation" className="fixed inset-0 top-16 z-40 md:hidden">
          <button className="absolute inset-0 h-full w-full bg-black/60" aria-label="Close navigation menu" onClick={onNavigate} />
          <aside className="absolute bottom-0 left-0 top-0 w-[min(18rem,85vw)] overflow-y-auto border-r border-white/10 bg-[#0b1626] p-4 shadow-2xl">
            {navigation}
          </aside>
        </div>
      )}
    </>
  );
}
