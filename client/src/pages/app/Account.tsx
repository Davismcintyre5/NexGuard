import { useAuth } from '../../context/AuthContext';
import Badge from '../../components/ui/Badge';

export default function Account() {
  const { user } = useAuth();
  return <div><h1 className="page-title">Account</h1><div className="card mt-6 max-w-xl p-6"><dl className="space-y-5"><div><dt className="text-sm text-slate-400">Email</dt><dd className="mt-1 font-medium">{user?.email}</dd></div><div><dt className="text-sm text-slate-400">Status</dt><dd className="mt-2"><Badge tone={user?.is_verified ? 'success' : 'warning'}>{user?.is_verified ? 'Verified' : 'Pending verification'}</Badge></dd></div><div><dt className="text-sm text-slate-400">Account ID</dt><dd className="mt-1 break-all font-mono text-sm text-slate-300">{user?.id}</dd></div></dl></div></div>;
}
