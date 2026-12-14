import { useAuth } from "../context/AuthContext";
import { Input } from "../components/ui/Input";
import { Button } from "../components/ui/Button";

export default function Account() {
  const { user } = useAuth();

  return (
    <div className="max-w-xl space-y-6">
      <div>
        <h2 className="text-lg font-semibold text-white">Account Settings</h2>
        <p className="text-sm text-slate-400">Manage your profile and preferences.</p>
      </div>

      <div className="rounded-xl border border-dark-700 bg-dark-800 p-6 space-y-4">
        <Input label="Email Address" value={user?.email || ""} disabled />
        <Input label="New Password" type="password" placeholder="••••••••" />
        <Button>Update Password</Button>
      </div>
    </div>
  );
}