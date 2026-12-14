import { NavLink } from "react-router-dom";
import { 
  Shield, ShieldAlert, Flame, Globe, CreditCard, Monitor, LogOut, Home, Scale, HardDrive
} from "lucide-react";
import { useAuth } from "../../context/AuthContext";
import { useBranding } from "../../context/BrandingContext";

export function AppSidebar() {
  const { logout, user } = useAuth();
  const { branding } = useBranding();

  const navItems = [
    { name: "Dashboard", path: "/", icon: Home },
    { name: "Antivirus", path: "/antivirus", icon: Shield },
    { name: "Firewall", path: "/firewall", icon: Flame },
    { name: "VPN", path: "/vpn", icon: Globe },
    { name: "Devices", path: "/devices", icon: HardDrive },
    { name: "Subscription", path: "/subscription", icon: CreditCard },
    { name: "Legal", path: "/legal", icon: Scale },
    { name: "Account", path: "/account", icon: Monitor },
  ];

  return (
    <aside className="flex h-full w-64 flex-col border-r border-dark-700 bg-dark-900">
      {/* Branding */}
      <div className="flex h-16 items-center gap-3 border-b border-dark-700 px-6">
        <ShieldAlert className="h-8 w-8 text-brand-500" />
        <span className="text-lg font-bold text-white tracking-wide">
          {branding?.app_name || "NexGuard"}
        </span>
      </div>

      {/* Navigation */}
      <nav className="flex-1 space-y-1 overflow-y-auto p-4">
        {navItems.map((item) => (
          <NavLink
            key={item.name}
            to={item.path}
            className={({ isActive }) =>
              `flex items-center gap-3 rounded-lg px-3 py-2.5 text-sm font-medium transition-colors ${
                isActive
                  ? "bg-brand-600/10 text-brand-500"
                  : "text-slate-400 hover:bg-dark-800 hover:text-white"
              }`
            }
          >
            <item.icon className="h-5 w-5" />
            {item.name}
          </NavLink>
        ))}
      </nav>

      {/* Footer / User Profile */}
      <div className="border-t border-dark-700 p-4">
        <div className="mb-4 flex items-center gap-3 rounded-lg bg-dark-800 p-3">
          <div className="flex h-8 w-8 items-center justify-center rounded-full bg-brand-600 text-sm font-bold text-white">
            {user?.email?.[0].toUpperCase() || "U"}
          </div>
          <div className="flex-1 overflow-hidden">
            <p className="truncate text-xs font-medium text-white">{user?.email}</p>
            <p className="text-[10px] text-slate-400">{user?.is_admin ? "Administrator" : "User"}</p>
          </div>
        </div>
        <button
          onClick={logout}
          className="flex w-full items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium text-red-400 hover:bg-red-500/10 hover:text-red-300 transition-colors"
        >
          <LogOut className="h-5 w-5" />
          Logout
        </button>
      </div>
    </aside>
  );
}