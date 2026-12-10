import { FormEvent, useState } from 'react';
import { Link } from 'react-router-dom';
import { AxiosError } from 'axios';
import AuthLayout from '../../components/layout/AuthLayout';
import Input from '../../components/ui/Input';
import Button from '../../components/ui/Button';
import { authApi } from '../../api/public/auth';
import { useToast } from '../../context/ToastContext';

type ApiError = { error?: string };

export default function ForgotPassword() {
  const [email, setEmail] = useState('');
  const [busy, setBusy] = useState(false);
  const [sent, setSent] = useState(false);
  const toast = useToast();

  async function submit(event: FormEvent) {
    event.preventDefault();
    setBusy(true);
    try {
      await authApi.forgotPassword(email);
      setSent(true);
    } catch (error) {
      const message = (error as AxiosError<ApiError>).response?.data?.error || 'Unable to request a password reset';
      toast(message, 'error');
    } finally {
      setBusy(false);
    }
  }

  return (
    <AuthLayout
      title={sent ? 'Check your email' : 'Reset password'}
      subtitle={sent
        ? 'If an account exists for that email, reset instructions have been sent.'
        : 'Enter the email associated with your account.'}
    >
      {sent ? (
        <Link to="/login" className="btn-primary w-full">Back to sign in</Link>
      ) : (
        <form onSubmit={submit} className="space-y-4">
          <Input label="Email" type="email" autoComplete="email" value={email} onChange={(event) => setEmail(event.target.value)} required />
          <Button type="submit" disabled={busy} className="w-full">{busy ? 'Sending...' : 'Send reset link'}</Button>
        </form>
      )}
    </AuthLayout>
  );
}
