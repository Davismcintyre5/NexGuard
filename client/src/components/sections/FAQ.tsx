const faqs = [
  { q: 'How quickly can I integrate?', a: 'Most teams make their first protected request in under an hour.' },
  { q: 'Do you offer a free trial?', a: 'Yes. New accounts begin with a trial period.' },
  { q: 'Can I revoke API keys?', a: 'Yes. API keys can be revoked instantly from the dashboard.' },
  { q: 'Which platforms are supported?', a: 'NexGuard provides downloads for the supported desktop platforms listed on the downloads page.' },
  { q: 'Where can I find my account and billing details?', a: 'Sign in to your account to manage your subscription, API keys, devices, and downloads.' },
];
export default function FAQ() { return <section id="faq" className="mx-auto max-w-3xl scroll-mt-20 px-5 py-16"><h2 className="mb-8 text-center text-3xl font-bold">Frequently asked questions</h2><div className="space-y-3">{faqs.map(({q,a}) => <details key={q} className="card px-5 py-4"><summary className="cursor-pointer font-medium">{q}</summary><p className="mt-3 text-sm text-slate-400">{a}</p></details>)}</div></section>; }
