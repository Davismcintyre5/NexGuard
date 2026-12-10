import { AxiosError } from 'axios';
import { useCallback, useEffect, useState } from 'react';
import { Clock3, MapPin, RefreshCw, ShieldAlert } from 'lucide-react';
import { Link } from 'react-router-dom';
import Badge from '../../components/ui/Badge';
import Button from '../../components/ui/Button';
import { telemetryApi, SecurityEvent } from '../../api/app/telemetry';

type ApiError = { error?: string };

function formatEventTime(value: string | null) {
  if (!value) return 'Time not recorded';
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return 'Time not recorded';
  return new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' }).format(date);
}

export default function Threats() {
  const [events, setEvents] = useState<SecurityEvent[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');

  const loadEvents = useCallback(async () => {
    setLoading(true);
    setError('');
    try {
      const response = await telemetryApi.events();
      if (!Array.isArray(response.data)) {
        throw new Error('Unexpected threat events response');
      }
      setEvents(response.data);
    } catch (requestError) {
      const message = requestError instanceof AxiosError
        ? requestError.response?.data?.error || requestError.message
        : requestError instanceof Error ? requestError.message : 'Unable to load threat events';
      setError(message);
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { void loadEvents(); }, [loadEvents]);

  return (
    <div className="mx-auto max-w-6xl space-y-7">
      <header className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="mb-2 text-sm font-medium text-cyan-300">SECURITY ACTIVITY</p>
          <h1 className="page-title">Threats</h1>
          <p className="mt-2 text-sm text-slate-400">
            Recent blocked requests detected through your NexGuard API key.
          </p>
        </div>
        <Button variant="secondary" onClick={() => void loadEvents()} disabled={loading}>
          <RefreshCw size={16} className={loading ? 'animate-spin' : ''} />
          Refresh
        </Button>
      </header>

      <section className="card overflow-hidden">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-white/[0.07] px-5 py-4 sm:px-6">
          <div>
            <h2 className="font-semibold text-white">Recent detections</h2>
            <p className="mt-1 text-xs text-slate-400">Showing up to 50 events for your account</p>
          </div>
          {!loading && !error && (
            <Badge tone={events.length ? 'warning' : 'neutral'}>
              {events.length} {events.length === 1 ? 'event' : 'events'}
            </Badge>
          )}
        </div>

        {loading && events.length === 0 ? (
          <div className="px-6 py-12 text-center text-sm text-slate-400">Loading threat events…</div>
        ) : error ? (
          <div role="alert" className="flex flex-col items-center gap-3 px-6 py-12 text-center">
            <p className="text-sm text-red-300">Unable to load threat events: {error}</p>
            <Button variant="secondary" onClick={() => void loadEvents()}>Try again</Button>
          </div>
        ) : events.length === 0 ? (
          <div className="flex flex-col items-center px-6 py-12 text-center">
            <span className="rounded-2xl border border-emerald-300/10 bg-emerald-300/[0.07] p-4 text-emerald-200">
              <ShieldAlert size={25} />
            </span>
            <h3 className="mt-4 font-semibold text-white">No threats recorded</h3>
            <p className="mt-2 max-w-md text-sm leading-6 text-slate-400">
              Blocked requests sent through your integration will appear here.
            </p>
            <Link to="/app/developer-support" className="mt-4 text-sm font-medium text-cyan-300 hover:text-cyan-200">
              View developer integration guide
            </Link>
          </div>
        ) : (
          <ul className="divide-y divide-white/[0.06]">
            {events.map(event => {
              const payload = event.payload?.trim();
              const payloadPreview = payload
                ? payload.length > 360 ? `${payload.slice(0, 360)}…` : payload
                : '';

              return (
                <li key={event.id} className="px-5 py-5 sm:px-6">
                  <div className="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
                    <div className="flex min-w-0 items-start gap-3">
                      <span className="mt-0.5 rounded-xl border border-rose-300/10 bg-rose-300/[0.07] p-2.5 text-rose-200">
                        <ShieldAlert size={18} />
                      </span>
                      <div className="min-w-0">
                        <div className="flex flex-wrap items-center gap-2">
                          <h3 className="font-semibold text-white">{event.threat_type || 'Threat detected'}</h3>
                          <Badge tone="warning">Blocked</Badge>
                        </div>
                        <div className="mt-2 flex flex-wrap gap-x-4 gap-y-1 text-xs text-slate-400">
                          <span className="inline-flex items-center gap-1.5">
                            <MapPin size={13} /> {event.ip_address || 'IP not recorded'}
                          </span>
                          <span className="inline-flex items-center gap-1.5">
                            <Clock3 size={13} /> {formatEventTime(event.created_at)}
                          </span>
                        </div>
                        {payloadPreview && (
                          <details className="mt-3 max-w-2xl">
                            <summary className="cursor-pointer text-xs font-medium text-cyan-300 hover:text-cyan-200">
                              View captured payload
                            </summary>
                            <pre className="mt-2 max-h-40 overflow-auto whitespace-pre-wrap break-all rounded-xl border border-white/[0.07] bg-black/20 p-3 font-mono text-xs leading-5 text-slate-300">
                              {payloadPreview}
                            </pre>
                          </details>
                        )}
                      </div>
                    </div>
                  </div>
                </li>
              );
            })}
          </ul>
        )}
      </section>
    </div>
  );
}
