import { FormEvent, useState } from 'react';
import { Link, useNavigate, useSearchParams } from 'react-router-dom';
import { AxiosError } from 'axios';
import AuthLayout from '../../components/layout/AuthLayout';
import Input from '../../components/ui/Input';
import Button from '../../components/ui/Button';
import { authApi } from '../../api/public/auth';
import { useToast } from '../../context/ToastContext';

type ApiError = { error?: string };

export default function ResetPassword() {
  const [params] = useSearchParams();
  const token = params.get('token');
  const [password, setPassword] = useState('');
  const [confirmation, setConfirmation] = useState('');
  const [busy, setBusy] = useState(false);
  const [complete, setComplete] = useState(false);
  const navigate = useNavigate();
  const toast = useToast();

  async function submit(event: FormEvent) {
    event.preventDefault();
    if (!token) {
      toast('This password reset link is missing its token.', 'error');
      return;
    }
    if (password !== confirmation) {
      toast('Passwords do not match.', 'error');
      return;
    }

    setBusy(true);
    try {
      await authApi.resetPassword(token, password);
      setComplete(true);
      window.setTimeout(() => navigate('/login', { replace: true }), 2000);
    } catch (error) {
      const message = (error as AxiosError<ApiError>).response?.data?.error || 'Unable to reset your password';
      toast(message, 'error');
    } finally {
      setBusy(false);
    }
  }

  if (!token) {
    return (
      <AuthLayout title="Invalid reset link" subtitle="This link is missing its reset token. Request a new one to continue.">
        <Link to="/forgot-password" className="btn-primary w-full">Request a new link</Link>
      </AuthLayout>
    );
  }

  if (complete) {
    return (
      <AuthLayout title="Password updated" subtitle="Your password has been reset successfully. Redirecting you to sign in...">
        <Link to="/login" className="btn-primary w-full">Sign in now</Link>
      </AuthLayout>
    );
  }

  return (
    <AuthLayout title="Choose a new password" subtitle="Use at least 8 characters.">
      <form onSubmit={submit} className="space-y-4">
        <Input label="New password" type="password" autoComplete="new-password" minLength={8} value={password} onChange={(event) => setPassword(event.target.value)} required />
        <Input label="Confirm new password" type="password" autoComplete="new-password" minLength={8} value={confirmation} onChange={(event) => setConfirmation(event.target.value)} required />
        <Button type="submit" disabled={busy} className="w-full">{busy ? 'Updating...' : 'Update password'}</Button>
      </form>
    </AuthLayout>
  );
}
