import { useBranding } from "../../context/BrandingContext";

export function AppFooter() {
  const { branding } = useBranding();
  const year = new Date().getFullYear();

  return (
    <footer className="border-t border-dark-700 bg-dark-900 px-6 py-3 text-xs text-slate-500">
      <div className="flex flex-col items-center justify-between gap-2 sm:flex-row">
        <p>
          &copy; {year} {branding?.app_name || "NexGuard"}. All rights reserved.
        </p>
        <div className="flex items-center gap-4">
          <a href="/terms" className="hover:text-slate-300 transition-colors">Terms of Service</a>
          <a href="/privacy" className="hover:text-slate-300 transition-colors">Privacy Policy</a>
          <span className="text-slate-600">v1.0.0</span>
        </div>
      </div>
    </footer>
  );
}