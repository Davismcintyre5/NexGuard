import { FormEvent, useEffect, useState } from 'react';
import Button from '../../components/ui/Button';
import Input from '../../components/ui/Input';
import Modal from '../../components/ui/Modal';
import { Table } from '../../components/ui/Table';
import Badge from '../../components/ui/Badge';
import { keysApi } from '../../api/app/keys';
import { useToast } from '../../context/ToastContext';

type Key = { id: string; prefix: string; label: string; created_at: string };
export default function ApiKeys() {
  const [keys, setKeys] = useState<Key[]>([]); const [open, setOpen] = useState(false); const [label, setLabel] = useState(''); const [created, setCreated] = useState(''); const toast = useToast();
  async function load() { try { setKeys((await keysApi.list()).data); } catch { toast('Unable to load API keys', 'error'); } }
  useEffect(() => { load(); }, []);
  async function create(event: FormEvent) { event.preventDefault(); try { const res = await keysApi.create(label); setCreated(res.data.key); setLabel(''); await load(); } catch (e: any) { toast(e.response?.data?.error || 'Unable to create key', 'error'); } }
  async function revoke(id: string) { if (!confirm('Revoke this API key?')) return; try { await keysApi.revoke(id); await load(); toast('API key revoked'); } catch { toast('Unable to revoke key', 'error'); } }
  return <div><div className="flex items-center justify-between"><h1 className="page-title">API keys</h1><Button onClick={() => { setCreated(''); setOpen(true); }}>Create key</Button></div><div className="card mt-6"><Table headers={['Label','Prefix','Created','Action']}>{keys.map((key) => <tr key={key.id} className="border-b border-white/[0.06] last:border-0"><td className="px-4 py-4">{key.label}</td><td className="px-4 py-4 font-mono text-cyan-300">{key.prefix}</td><td className="px-4 py-4 text-slate-400">{new Date(key.created_at).toLocaleDateString()}</td><td className="px-4 py-4"><button className="text-red-300" onClick={() => revoke(key.id)}>Revoke</button></td></tr>)}</Table>{keys.length === 0 && <p className="p-6 text-sm text-slate-400">No API keys yet.</p>}</div>
  <Modal open={open} title={created ? 'Save your API key' : 'Create API key'} onClose={() => setOpen(false)}>{created ? <div><p className="mb-3 text-sm text-amber-300">This key is shown once. Copy it now.</p><code className="block break-all rounded-lg bg-black/30 p-3 text-cyan-300">{created}</code><Button className="mt-4 w-full" onClick={() => setOpen(false)}>Done</Button></div> : <form onSubmit={create} className="space-y-4"><Input label="Key label" value={label} onChange={(e) => setLabel(e.target.value)} placeholder="Production" required/><Button type="submit" className="w-full">Create key</Button></form>}</Modal></div>;
}
