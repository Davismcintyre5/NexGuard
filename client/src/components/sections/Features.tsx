import { Gauge, LockKeyhole, Radar } from 'lucide-react';
const features = [{ icon: Radar, title: 'Real-time inspection', text: 'Evaluate requests in milliseconds with a single API call.' }, { icon: LockKeyhole, title: 'Secure by default', text: 'Scoped API keys and signed secrets protect every integration.' }, { icon: Gauge, title: 'Built for scale', text: 'A resilient gateway designed for high-volume applications.' }];
export default function Features() {
  return <section id="features" className="mx-auto max-w-7xl scroll-mt-20 px-5 py-16"><div className="grid gap-4 md:grid-cols-3">{features.map(({icon: Icon,title,text}) => <article key={title} className="card p-6"><Icon className="text-cyan-400"/><h3 className="mt-5 text-lg font-semibold">{title}</h3><p className="mt-2 text-sm leading-6 text-slate-400">{text}</p></article>)}</div></section>;
}
