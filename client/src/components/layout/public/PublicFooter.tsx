import { Link } from 'react-router-dom';
import { ShieldCheck } from 'lucide-react';
import { usePublicAppConfig } from '../../../context/PublicAppContext';

export default function PublicFooter() {
  const { config } = usePublicAppConfig();
  const appName = config?.settings.app_name || 'NexGuard';
  const supportEmail = config?.settings.support_email;
  const supportPhone = config?.settings.support_phone;

  return (
    <footer className="border-t border-white/[0.07] px-5 py-12">
      <div className="mx-auto max-w-7xl">
        <div className="grid gap-10 sm:grid-cols-2 lg:grid-cols-4">
          <div>
            <Link to="/" className="flex items-center gap-2 font-bold text-white">
              <ShieldCheck size={18} className="text-cyan-400" /> {appName}
            </Link>
            <p className="mt-4 max-w-xs text-sm leading-6 text-slate-400">
              {config?.settings.tagline || 'Simple, real-time protection for every application.'}
            </p>
          </div>

          <nav aria-label="Product" className="flex flex-col items-start gap-3 text-sm">
            <h2 className="mb-1 font-semibold text-white">Product</h2>
            <Link className="text-slate-400 hover:text-white" to="/#features">Features</Link>
            <Link className="text-slate-400 hover:text-white" to="/#pricing">Pricing</Link>
            <Link className="text-slate-400 hover:text-white" to="/#faq">FAQ</Link>
            <Link className="text-slate-400 hover:text-white" to="/downloads">Downloads</Link>
          </nav>

          <nav aria-label="Account" className="flex flex-col items-start gap-3 text-sm">
            <h2 className="mb-1 font-semibold text-white">Account</h2>
            <Link className="text-slate-400 hover:text-white" to="/login">Sign in</Link>
            <Link className="text-slate-400 hover:text-white" to="/signup">Create account</Link>
            <Link className="text-slate-400 hover:text-white" to="/forgot-password">Forgot password</Link>
          </nav>

          <div className="text-sm">
            <h2 className="mb-4 font-semibold text-white">Legal & support</h2>
            <div className="flex flex-col items-start gap-3">
              {config?.legal.map(document => (
                <Link key={document.slug} className="text-slate-400 hover:text-white" to={`/legal/${document.slug}`}>
                  {document.title}
                </Link>
              ))}
              {supportEmail && (
                <a className="text-slate-400 hover:text-white" href={`mailto:${supportEmail}`}>{supportEmail}</a>
              )}
              {supportPhone && (
                <a className="text-slate-400 hover:text-white" href={`tel:${supportPhone}`}>{supportPhone}</a>
              )}
            </div>
          </div>
        </div>

        <div className="mt-10 border-t border-white/[0.07] pt-6 text-sm text-slate-500">
          <span>&copy; {new Date().getFullYear()} {appName}. All rights reserved.</span>
        </div>
      </div>
    </footer>
  );
}
