import { useState } from "react";
import { EngineAPI } from "../../api/invoke";
import { useToast } from "../../context/ToastContext";
import { Home, Globe } from "lucide-react";

export function FirewallProfileSwitch() {
  const [profile, setProfile] = useState<"home" | "public" | "custom">("home");
  const { toast } = useToast();

  const handleSwitch = async (newProfile: typeof profile) => {
    try {
      await EngineAPI.setFirewallProfile(newProfile);
      setProfile(newProfile);
    } catch (err: any) {
      toast(err.message || "Failed to apply firewall profile", "error");
    }
  };

  return (
    <div className="flex gap-2 rounded-lg bg-dark-800 p-1">
      <button
        onClick={() => handleSwitch("home")}
        className={`flex items-center gap-2 rounded-md px-4 py-2 text-sm font-medium transition-colors ${profile === "home" ? "bg-brand-600 text-white" : "text-slate-400 hover:text-white"}`}
      >
        <Home className="h-4 w-4" /> Home
      </button>
      <button
        onClick={() => handleSwitch("public")}
        className={`flex items-center gap-2 rounded-md px-4 py-2 text-sm font-medium transition-colors ${profile === "public" ? "bg-brand-600 text-white" : "text-slate-400 hover:text-white"}`}
      >
        <Globe className="h-4 w-4" /> Public
      </button>
    </div>
  );
}