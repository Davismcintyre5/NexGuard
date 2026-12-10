import { Outlet } from 'react-router-dom';
import PublicHeader from './PublicHeader';
import PublicFooter from './PublicFooter';
import { PublicAppProvider } from '../../../context/PublicAppContext';

export default function PublicLayout() {
  return (
    <PublicAppProvider>
      <div className="min-h-screen bg-[#08111f] text-slate-100">
        <PublicHeader />
        <main><Outlet /></main>
        <PublicFooter />
      </div>
    </PublicAppProvider>
  );
}
