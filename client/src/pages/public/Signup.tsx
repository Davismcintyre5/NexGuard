import { FormEvent, useState } from 'react';
import { Link } from 'react-router-dom';
import AuthLayout from '../../components/layout/AuthLayout';
import Input from '../../components/ui/Input';
import Button from '../../components/ui/Button';
import { authApi } from '../../api/public/auth';
import { useToast } from '../../context/ToastContext';

export default function Signup() {
  const [email, setEmail] = useState(''); const [password, setPassword] = useState('');
  const [busy, setBusy] = useState(false); const [sent, setSent] = useState(false); const toast = useToast();
  async function submit(event: FormEvent) {
    event.preventDefault(); setBusy(true);
    try { await authApi.signup(email, password); setSent(true); }
    catch (error: any) { toast(error.response?.data?.error || 'Unable to create account', 'error'); }
    finally { setBusy(false); }
  }
  if (sent) return <AuthLayout title="Check your email" subtitle="We sent a verification link to your inbox."><Link to="/login" className="btn-primary w-full">Continue to sign in</Link></AuthLayout>;
  return <AuthLayout title="Create account" subtitle="Start protecting your applications."><form onSubmit={submit} className="space-y-4">
    <Input label="Email" type="email" value={email} onChange={(e) => setEmail(e.target.value)} required />
    <Input label="Password" type="password" minLength={8} value={password} onChange={(e) => setPassword(e.target.value)} required />
    <Button type="submit" disabled={busy} className="w-full">{busy ? 'Creating account...' : 'Create account'}</Button>
    <p className="text-center text-sm text-slate-400">Already have an account? <Link className="text-cyan-400" to="/login">Sign in</Link></p>
  </form></AuthLayout>;
}
