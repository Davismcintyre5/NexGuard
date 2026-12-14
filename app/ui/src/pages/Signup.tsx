import { useState } from "react";
import { Link } from "react-router-dom";
import { ShieldAlert } from "lucide-react";
import { api } from "../api/axios";
import { useToast } from "../context/ToastContext";
import { Button } from "../components/ui/Button";
import { Input } from "../components/ui/Input";

export default function Signup() {
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [loading, setLoading] = useState(false);
  const [success, setSuccess] = useState(false);
  
  const { toast } = useToast();

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setLoading(true);

    try {
      await api.post("/api/auth/signup", { email, password });
      setSuccess(true);
      toast("Account created! Check your email to verify.", "success");
    } catch (err: any) {
      toast(err.response?.data?.error || "Signup failed", "error");
    } finally {
      setLoading(false);
    }
  };

  if (success) {
    return (
      <div className="flex min-h-screen items-center justify-center bg-dark-900 p-4 text-center">
        <div className="max-w-md space-y-4">
          <ShieldAlert className="mx-auto h-16 w-16 text-green-500" />
          <h2 className="text-2xl font-bold text-white">Check your email</h2>
          <p className="text-slate-400">We've sent a verification link to <strong>{email}</strong>. Please verify to continue.</p>
          <Link to="/login" className="text-brand-500 hover:underline">Back to login</Link>
        </div>
      </div>
    );
  }

  return (
    <div className="flex min-h-screen items-center justify-center bg-dark-900 p-4">
      <div className="w-full max-w-md space-y-8 rounded-2xl border border-dark-700 bg-dark-800 p-8 shadow-2xl">
        <div className="text-center">
          <ShieldAlert className="mx-auto h-12 w-12 text-brand-500" />
          <h2 className="mt-4 text-2xl font-bold text-white">Create an account</h2>
        </div>

        <form className="mt-8 space-y-6" onSubmit={handleSubmit}>
          <Input
            label="Email address"
            type="email"
            required
            value={email}
            onChange={(e) => setEmail(e.target.value)}
          />
          <Input
            label="Password"
            type="password"
            required
            value={password}
            onChange={(e) => setPassword(e.target.value)}
          />
          <Button type="submit" className="w-full" loading={loading}>
            Create Account
          </Button>
        </form>

        <p className="text-center text-sm text-slate-400">
          Already have an account?{" "}
          <Link to="/login" className="font-medium text-brand-500 hover:text-brand-400">
            Sign in
          </Link>
        </p>
      </div>
    </div>
  );
}