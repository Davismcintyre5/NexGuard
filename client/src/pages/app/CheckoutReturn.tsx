import { Link, useSearchParams } from 'react-router-dom';
import { CheckCircle2, XCircle } from 'lucide-react';

export default function CheckoutReturn() {
  const [params] = useSearchParams();
  const success = params.get('checkout') !== 'cancel';
  return <div className="grid min-h-[60vh] place-items-center text-center"><div>{success ? <CheckCircle2 className="mx-auto text-cyan-400" size={48}/> : <XCircle className="mx-auto text-amber-400" size={48}/>}<h1 className="mt-5 text-3xl font-bold">{success ? 'Checkout complete' : 'Checkout cancelled'}</h1><p className="mt-2 text-slate-400">{success ? 'Your subscription status will update shortly.' : 'No payment was completed.'}</p><Link to="/app/subscription" className="btn-primary mt-6">View subscription</Link></div></div>;
}
