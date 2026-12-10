import { AxiosError } from 'axios';
import { useCallback, useEffect, useState } from 'react';
import { ArrowUpRight, BookOpen, Code2, KeyRound, LifeBuoy } from 'lucide-react';
import { Link } from 'react-router-dom';
import Badge from '../../components/ui/Badge';
import Button from '../../components/ui/Button';
import { API_BASE_URL } from '../../api/axios';
import { publicAppApi } from '../../api/public/app';

type ApiEndpoint = {
  description: string;
  request_body: Record<string, string>;
  response_body: Record<string, string>;
};

type DeveloperInfo = {
  service: string;
  version: string;
  description: string;
  authentication: {
    type: string;
    header: string;
    note: string;
  };
  endpoints: Record<string, ApiEndpoint>;
  integration_example: {
    language: string;
    code: string;
  };
  support: {
    email: string;
    documentation: string;
  };
};

type ApiError = { error?: string };

export default function DeveloperSupport() {
  const [info, setInfo] = useState<DeveloperInfo | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');

  const loadInfo = useCallback(async () => {
    setLoading(true);
    setError('');
    try {
      const response = await publicAppApi.support();
      if (!response.data || typeof response.data !== 'object' || !response.data.authentication) {
        throw new Error('Unexpected developer support response');
      }
      setInfo(response.data);
    } catch (requestError) {
      const message = requestError instanceof AxiosError
        ? requestError.response?.data?.error || requestError.message
        : requestError instanceof Error ? requestError.message : 'Unable to load developer resources';
      setError(message);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { void loadInfo(); }, [loadInfo]);

  const endpointEntry = info ? Object.entries(info.endpoints)[0] : undefined;
  const integrationCode = info?.integration_example.code.replace(
    /https?:\/\/[^/]+(?=\/v1\/inspect)/,
    API_BASE_URL.replace(/\/+$/, ''),
  );

  return (
    <div className="mx-auto max-w-6xl space-y-7">
      <header>
        <p className="mb-2 text-sm font-medium text-cyan-300">BUILD WITH NEXGUARD</p>
        <h1 className="page-title">Developer &amp; Support</h1>
        <p className="mt-2 max-w-2xl text-sm leading-6 text-slate-400">
          Integration details, API reference, and support contacts in one place.
        </p>
      </header>

      {loading && !info && (
        <div className="card px-6 py-12 text-center text-sm text-slate-400">Loading developer resources…</div>
      )}
      {error && (
        <div role="alert" className="card flex flex-col items-center gap-3 px-6 py-10 text-center">
          <p className="text-sm text-red-300">Unable to load developer resources: {error}</p>
          <Button variant="secondary" onClick={() => void loadInfo()}>Try again</Button>
        </div>
      )}

      {info && (
        <>
          <section className="relative overflow-hidden rounded-3xl border border-cyan-300/15 bg-gradient-to-br from-cyan-950/65 via-slate-900 to-indigo-950/55 p-6 sm:p-8">
            <div className="pointer-events-none absolute -right-16 -top-20 h-56 w-56 rounded-full bg-cyan-300/[0.08] blur-3xl" />
            <div className="relative flex flex-col gap-6 sm:flex-row sm:items-start sm:justify-between">
              <div className="max-w-3xl">
                <div className="mb-4 flex flex-wrap items-center gap-2">
                  <Badge tone="success">API v{info.version}</Badge>
                  <span className="inline-flex items-center gap-1.5 text-xs text-slate-300">
                    <Code2 size={14} className="text-cyan-300" /> {info.service}
                  </span>
                </div>
                <h2 className="text-2xl font-semibold tracking-tight text-white sm:text-3xl">Ship with confidence.</h2>
                <p className="mt-3 text-sm leading-6 text-slate-300">{info.description}</p>
              </div>
              <Link to="/app/keys" className="btn-primary shrink-0">
                <KeyRound size={17} /> Manage API keys
              </Link>
            </div>
          </section>

          {endpointEntry && (
            <section className="grid gap-5 lg:grid-cols-[minmax(0,1.05fr)_minmax(0,0.95fr)]">
              <article className="card p-5 sm:p-6">
                <div className="flex items-start gap-3">
                  <span className="rounded-xl bg-cyan-300/10 p-2.5 text-cyan-200"><BookOpen size={19} /></span>
                  <div>
                    <h2 className="font-semibold text-white">API reference</h2>
                    <p className="mt-1 text-sm leading-5 text-slate-400">{endpointEntry[1].description}</p>
                  </div>
                </div>
                <div className="mt-5 rounded-xl border border-white/[0.08] bg-black/20 p-4">
                  <p className="font-mono text-sm font-semibold text-cyan-200">{endpointEntry[0]}</p>
                  <p className="mt-3 text-xs font-semibold uppercase tracking-wide text-slate-400">Authentication</p>
                  <p className="mt-1 text-sm text-slate-300">{info.authentication.note}</p>
                  <p className="mt-3 font-mono text-xs text-slate-400">
                    {info.authentication.header}: &lt;your-api-key&gt;
                  </p>
                </div>
                <div className="mt-5 grid gap-5 sm:grid-cols-2">
                  <div>
                    <h3 className="mb-2 text-xs font-semibold uppercase tracking-wide text-slate-400">Request fields</h3>
                    <dl className="space-y-2">
                      {Object.entries(endpointEntry[1].request_body).map(([field, description]) => (
                        <div key={field} className="text-xs leading-5">
                          <dt className="inline font-mono text-cyan-200">{field}</dt>
                          <dd className="ml-1 inline text-slate-400">{description}</dd>
                        </div>
                      ))}
                    </dl>
                  </div>
                  <div>
                    <h3 className="mb-2 text-xs font-semibold uppercase tracking-wide text-slate-400">Response fields</h3>
                    <dl className="space-y-2">
                      {Object.entries(endpointEntry[1].response_body).map(([field, description]) => (
                        <div key={field} className="text-xs leading-5">
                          <dt className="inline font-mono text-cyan-200">{field}</dt>
                          <dd className="ml-1 inline text-slate-400">{description}</dd>
                        </div>
                      ))}
                    </dl>
                  </div>
                </div>
              </article>

              <article className="card min-w-0 overflow-hidden">
                <div className="flex items-center justify-between gap-3 border-b border-white/[0.07] px-5 py-4">
                  <div>
                    <h2 className="font-semibold text-white">Integration example</h2>
                    <p className="mt-1 text-xs text-slate-400">{info.integration_example.language}</p>
                  </div>
                  <Code2 size={18} className="text-cyan-300" />
                </div>
                <pre className="max-h-[34rem] overflow-auto p-5 text-xs leading-6 text-slate-300 sm:text-sm">
                  <code>{integrationCode}</code>
                </pre>
              </article>
            </section>
          )}

          <section className="grid gap-4 sm:grid-cols-2">
            <a
              href={`mailto:${info.support.email}`}
              className="group flex items-center justify-between gap-4 rounded-2xl border border-white/[0.08] bg-white/[0.035] p-5 transition hover:border-cyan-300/20 hover:bg-white/[0.06]"
            >
              <span className="flex min-w-0 items-center gap-3">
                <span className="rounded-xl bg-violet-300/10 p-2.5 text-violet-200"><LifeBuoy size={19} /></span>
                <span className="min-w-0">
                  <span className="block font-semibold text-white">Contact support</span>
                  <span className="mt-1 block truncate text-sm text-slate-400">{info.support.email}</span>
                </span>
              </span>
              <ArrowUpRight size={17} className="shrink-0 text-slate-500 group-hover:text-cyan-200" />
            </a>
            <a
              href={info.support.documentation}
              target="_blank"
              rel="noreferrer"
              className="group flex items-center justify-between gap-4 rounded-2xl border border-white/[0.08] bg-white/[0.035] p-5 transition hover:border-cyan-300/20 hover:bg-white/[0.06]"
            >
              <span className="flex min-w-0 items-center gap-3">
                <span className="rounded-xl bg-emerald-300/10 p-2.5 text-emerald-200"><BookOpen size={19} /></span>
                <span>
                  <span className="block font-semibold text-white">Documentation</span>
                  <span className="mt-1 block text-sm text-slate-400">Browse the full developer guide</span>
                </span>
              </span>
              <ArrowUpRight size={17} className="shrink-0 text-slate-500 group-hover:text-cyan-200" />
            </a>
          </section>
        </>
      )}
    </div>
  );
}
