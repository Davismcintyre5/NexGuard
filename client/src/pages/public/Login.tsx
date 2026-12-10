import { FormEvent, useState } from 'react';
import { Link, useNavigate } from 'react-router-dom';
import AuthLayout from '../../components/layout/AuthLayout';
import Input from '../../components/ui/Input';
import Button from '../../components/ui/Button';
import { useAuth } from '../../context/AuthContext';
import { useToast } from '../../context/ToastContext';

export default function Login() {
  const [email, setEmail] = useState(''); const [password, setPassword] = useState('');
  const [busy, setBusy] = useState(false); const { login } = useAuth(); const navigate = useNavigate(); const toast = useToast();
  async function submit(event: FormEvent) {
    event.preventDefault(); setBusy(true);
    try { await login(email, password); navigate('/app/dashboard'); }
    catch (error: any) { toast(error.response?.data?.error || 'Unable to sign in', 'error'); }
    finally { setBusy(false); }
  }
  return <AuthLayout title="Welcome back" subtitle="Sign in to your NexGuard account"><form onSubmit={submit} className="space-y-4">
    <Input label="Email" type="email" value={email} onChange={(e) => setEmail(e.target.value)} required />
    <Input label="Password" type="password" value={password} onChange={(e) => setPassword(e.target.value)} required />
    <Button type="submit" disabled={busy} className="w-full">{busy ? 'Signing in...' : 'Sign in'}</Button>
    <div className="flex justify-between text-sm"><Link className="text-cyan-400" to="/forgot-password">Forgot password?</Link><Link className="text-slate-400" to="/signup">Create account</Link></div>
  </form></AuthLayout>;
}
