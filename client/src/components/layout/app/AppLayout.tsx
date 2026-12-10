import { useEffect, useState } from 'react';
import { Outlet, useLocation } from 'react-router-dom';
import AppHeader from './AppHeader';
import AppSidebar from './AppSidebar';
import { PublicAppProvider } from '../../../context/PublicAppContext';

export default function AppLayout() {
  const [menuOpen, setMenuOpen] = useState(false);
  const location = useLocation();

  useEffect(() => {
    setMenuOpen(false);
  }, [location.pathname]);

  return (
    <PublicAppProvider>
      <div className="min-h-screen bg-[#08111f] text-slate-100">
        <AppHeader menuOpen={menuOpen} onMenuClick={() => setMenuOpen((open) => !open)} />
        <div className="mx-auto flex min-h-[calc(100vh-4rem)] max-w-7xl">
          <AppSidebar mobileOpen={menuOpen} onNavigate={() => setMenuOpen(false)} />
          <main className="min-w-0 flex-1 px-4 py-6 sm:px-5 sm:py-8 md:px-8"><Outlet /></main>
        </div>
      </div>
    </PublicAppProvider>
  );
}
