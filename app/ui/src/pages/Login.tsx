import { useState } from "react";
import { useNavigate, Link } from "react-router-dom";
import { ShieldAlert } from "lucide-react";
import { api } from "../api/axios";
import { useAuth } from "../context/AuthContext";
import { useToast } from "../context/ToastContext";
import { Button } from "../components/ui/Button";
import { Input } from "../components/ui/Input";

export default function Login() {
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [loading, setLoading] = useState(false);
  
  const { login } = useAuth();
  const { toast } = useToast();
  const navigate = useNavigate();

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);

    try {
      const res = await api.post("/api/auth/login", { email, password });
      login(res.data.token, res.data.user);
      toast("Welcome back!", "success");
      navigate("/");
    } catch (err: any) {
      toast(err.response?.data?.error || "Login failed", "error");
    } finally {
      setLoading(false);
    }
  };

  return (
    <div className="flex min-h-screen items-center justify-center bg-dark-900 p-4">
      <div className="w-full max-w-md space-y-8 rounded-2xl border border-dark-700 bg-dark-800 p-8 shadow-2xl">
        <div className="text-center">
          <ShieldAlert className="mx-auto h-12 w-12 text-brand-500" />
          <h2 className="mt-4 text-2xl font-bold text-white">Sign in to NexGuard</h2>
          <p className="mt-2 text-sm text-slate-400">Enter your credentials to access your dashboard.</p>
        </div>

        <form className="mt-8 space-y-6" onSubmit={handleSubmit}>
          <Input
            label="Email address"
            type="email"
            required
            value={email}
            onChange={(e) => setEmail(e.target.value)}
            placeholder="you@example.com"
          />
          <Input
            label="Password"
            type="password"
            required
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            placeholder="••••••••"
          />
          <Button type="submit" className="w-full" loading={loading}>
            Sign In
          </Button>
        </form>

        <p className="text-center text-sm text-slate-400">
          Don't have an account?{" "}
          <Link to="/signup" className="font-medium text-brand-500 hover:text-brand-400">
            Sign up
          </Link>
        </p>
      </div>
    </div>
  );
}