import { useEffect, useState } from 'react';
import { useSearchParams, Link } from 'react-router-dom';
import AuthLayout from '../../components/layout/AuthLayout';
import Spinner from '../../components/ui/Spinner';
import { authApi } from '../../api/public/auth';

export default function VerifyEmail() {
  const [params] = useSearchParams(); const [status, setStatus] = useState<'loading' | 'success' | 'error'>('loading');
  useEffect(() => {
    const token = params.get('token');
    if (!token) { setStatus('error'); return; }
    authApi.verify(token).then(() => setStatus('success')).catch(() => setStatus('error'));
  }, [params]);
  if (status === 'loading') return <Spinner fullPage />;
  return <AuthLayout title={status === 'success' ? 'Email verified' : 'Verification failed'} subtitle={status === 'success' ? 'Your account is ready.' : 'The link may be invalid or expired.'}>
    <Link to="/login" className="btn-primary w-full">Continue to sign in</Link>
  </AuthLayout>;
}
