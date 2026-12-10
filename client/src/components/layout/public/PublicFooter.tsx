import { Link } from 'react-router-dom';
import { ShieldCheck } from 'lucide-react';
import { usePublicAppConfig } from '../../../context/PublicAppContext';

export default function PublicFooter() {
  const { config } = usePublicAppConfig();
  return (
    <footer className="border-t border-white/[0.07] px-5 py-10">
      <div className="mx-auto flex max-w-7xl flex-col items-center justify-between gap-4 text-sm text-slate-500 sm:flex-row">
        <span className="flex items-center gap-2"><ShieldCheck size={16} /> {config?.settings.app_name || 'NexGuard'}</span>
        <div className="flex flex-wrap justify-center gap-5">
          {config?.legal.map(document => <Link key={document.slug} to={`/legal/${document.slug}`}>{document.title}</Link>)}
        </div>
        <span>&copy; {new Date().getFullYear()} NexGuard</span>
      </div>
    </footer>
  );
}
