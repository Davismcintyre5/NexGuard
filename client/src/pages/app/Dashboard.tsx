import {
  ArrowRight,
  ArrowUpRight,
  CreditCard,
  Download,
  KeyRound,
  Monitor,
  ShieldCheck,
  Sparkles,
  UserRound,
} from 'lucide-react';
import { Link } from 'react-router-dom';
import Badge from '../../components/ui/Badge';
import { useAuth } from '../../context/AuthContext';
import { usePublicAppConfig } from '../../context/PublicAppContext';
import { useSubscription } from '../../hooks/useSubscription';
import { formatPlanPrice } from '../../utils/format';

const shortcuts = [
  {
    to: '/app/subscription',
    title: 'Subscription',
    description: 'Review your plan and billing options.',
    Icon: CreditCard,
    accent: 'text-cyan-300 bg-cyan-400/10',
  },
  {
    to: '/app/keys',
    title: 'API keys',
    description: 'Create and manage your access keys.',
    Icon: KeyRound,
    accent: 'text-violet-300 bg-violet-400/10',
  },
  {
    to: '/app/devices',
    title: 'Devices',
    description: 'View devices registered to your account.',
    Icon: Monitor,
    accent: 'text-emerald-300 bg-emerald-400/10',
  },
  {
    to: '/app/downloads',
    title: 'Downloads',
    description: 'Get the latest NexGuard apps.',
    Icon: Download,
    accent: 'text-amber-300 bg-amber-400/10',
  },
];

export default function Dashboard() {
  const { user } = useAuth();
  const { data, loading, error, refresh } = useSubscription();
  const { config } = usePublicAppConfig();
  const noSubscription = error.toLowerCase().includes('no subscription found');
  const currentPlan = config?.plans.find(plan => plan.id === data?.plan_id);
  const statusLabel = loading
    ? 'Loading'
    : data?.status === 'trialing'
      ? 'Free trial'
      : data?.status === 'active'
        ? 'Active'
        : data?.status
          ? data.status.replace(/^\w/, character => character.toUpperCase())
          : noSubscription
            ? 'No plan'
            : 'Unavailable';
  const subscriptionTitle = loading
    ? 'Checking…'
    : data?.plan_name
      || (data?.status === 'trialing'
        ? 'Free trial'
        : data?.status === 'active'
            ? 'Active subscription'
            : data?.status || (noSubscription ? 'No plan yet' : 'Status unavailable'));
  const badgeTone = data?.status === 'active' ? 'success' : data?.status === 'trialing' ? 'warning' : 'neutral';

  return (
    <div className="mx-auto max-w-6xl space-y-8">
      <header className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <p className="mb-2 text-sm font-medium text-cyan-300">NEXGUARD WORKSPACE</p>
          <h1 className="page-title">Dashboard</h1>
          <p className="mt-2 text-sm text-slate-400">
            Welcome back{user?.email ? `, ${user.email}` : ''}. Here&apos;s your account at a glance.
          </p>
        </div>
        <div className="hidden items-center gap-2 rounded-full border border-white/10 bg-white/[0.04] px-3 py-2 text-xs text-slate-300 sm:flex">
          <Sparkles size={14} className="text-cyan-300" />
          Your security workspace
        </div>
      </header>

      <section className="relative isolate overflow-hidden rounded-3xl border border-cyan-300/15 bg-gradient-to-br from-cyan-950/75 via-slate-900 to-indigo-950/70 p-6 shadow-2xl shadow-cyan-950/20 sm:p-8 lg:p-9">
        <div className="pointer-events-none absolute -right-20 -top-24 z-0 h-72 w-72 rounded-full bg-cyan-400/10 blur-3xl" />
        <div className="pointer-events-none absolute -bottom-36 left-1/3 z-0 h-64 w-64 rounded-full bg-indigo-400/10 blur-3xl" />
        <div className="relative z-10 grid gap-8 lg:grid-cols-[minmax(0,1.2fr)_minmax(280px,0.8fr)] lg:items-center">
          <div>
            <div className="mb-5 inline-flex items-center gap-2 rounded-full border border-cyan-200/15 bg-cyan-200/[0.07] px-3 py-1.5 text-xs font-medium text-cyan-100">
              <ShieldCheck size={14} />
              Account overview
            </div>
            <h2 className="max-w-xl text-3xl font-semibold leading-tight tracking-tight text-white sm:text-4xl">
              Everything you need to stay in control.
            </h2>
            <p className="mt-4 max-w-xl text-sm leading-6 text-slate-300 sm:text-base">
              Manage your subscription, access keys, devices, and NexGuard downloads from one place.
            </p>
            <div className="mt-7 flex flex-wrap gap-3">
              <Link to="/app/subscription" className="btn-primary">
                Manage subscription <ArrowRight size={17} />
              </Link>
              <Link to="/app/downloads" className="btn-secondary">
                Browse downloads
              </Link>
            </div>
          </div>

          <article className="rounded-2xl border border-white/10 bg-slate-950/35 p-5 backdrop-blur-sm sm:p-6">
            <div className="flex items-start justify-between gap-4">
              <div>
                <p className="text-sm text-slate-400">Subscription status</p>
                <h3 className="mt-2 text-2xl font-semibold text-white">
                  {subscriptionTitle}
                </h3>
              </div>
              <div className="rounded-xl border border-cyan-200/10 bg-cyan-300/10 p-3 text-cyan-200">
                <ShieldCheck size={22} />
              </div>
            </div>
            <div className="mt-4 flex flex-wrap items-center gap-3">
              <Badge tone={badgeTone}>{statusLabel}</Badge>
              {currentPlan && config && (
                <span className="text-sm text-slate-300">
                  {formatPlanPrice(
                    currentPlan.price,
                    config.settings.default_currency,
                    config.settings.usd_to_kes,
                  )}{' '}
                  / {currentPlan.billing_cycle}
                </span>
              )}
            </div>
            {data?.status === 'trialing' && (
              <p className="mt-4 border-t border-white/10 pt-4 text-sm text-slate-300">
                {data.days_remaining} trial {data.days_remaining === 1 ? 'day' : 'days'} remaining
              </p>
            )}
            {!loading && error && !noSubscription && (
              <div role="alert" className="mt-4 border-t border-white/10 pt-4">
                <p className="text-sm text-amber-200">{error}</p>
                <button
                  type="button"
                  className="mt-2 inline-flex items-center gap-1 text-sm font-medium text-cyan-200 hover:text-white"
                  onClick={() => void refresh()}
                >
                  Try again <ArrowRight size={14} />
                </button>
              </div>
            )}
          </article>
        </div>
      </section>

      <section aria-labelledby="shortcuts-heading">
        <div className="mb-4 flex items-end justify-between gap-4">
          <div>
            <h2 id="shortcuts-heading" className="text-lg font-semibold text-white">Quick access</h2>
            <p className="mt-1 text-sm text-slate-400">Jump straight to the tools you use most.</p>
          </div>
        </div>
        <div className="grid gap-3 sm:grid-cols-2 xl:grid-cols-4">
          {shortcuts.map(({ to, title, description, Icon, accent }) => (
            <Link
              key={to}
              to={to}
              className="group rounded-2xl border border-white/[0.08] bg-white/[0.035] p-5 transition duration-200 hover:-translate-y-0.5 hover:border-cyan-300/25 hover:bg-white/[0.06] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-cyan-300"
            >
              <div className="flex items-start justify-between gap-3">
                <span className={`rounded-xl p-2.5 ${accent}`}>
                  <Icon size={19} />
                </span>
                <ArrowUpRight
                  size={17}
                  className="text-slate-500 transition group-hover:-translate-y-0.5 group-hover:translate-x-0.5 group-hover:text-cyan-200"
                />
              </div>
              <h3 className="mt-5 font-semibold text-white">{title}</h3>
              <p className="mt-1.5 text-sm leading-5 text-slate-400">{description}</p>
            </Link>
          ))}
        </div>
      </section>

      <section className="grid gap-4 lg:grid-cols-2">
        <article className="flex items-center justify-between gap-4 rounded-2xl border border-white/[0.08] bg-white/[0.035] p-5 sm:p-6">
          <div className="flex min-w-0 items-center gap-4">
            <span className="rounded-xl bg-slate-400/10 p-3 text-slate-300">
              <UserRound size={20} />
            </span>
            <div className="min-w-0">
              <h2 className="font-semibold text-white">Account details</h2>
              <p className="mt-1 truncate text-sm text-slate-400">{user?.email || 'Manage your profile and preferences'}</p>
            </div>
          </div>
          <Link
            to="/app/account"
            aria-label="Open account details"
            className="shrink-0 rounded-lg p-2 text-slate-400 transition hover:bg-white/10 hover:text-white"
          >
            <ArrowRight size={18} />
          </Link>
        </article>

        <article className="flex items-center justify-between gap-4 rounded-2xl border border-white/[0.08] bg-white/[0.035] p-5 sm:p-6">
          <div>
            <p className="text-sm text-slate-400">Need help choosing a plan?</p>
            <h2 className="mt-1 font-semibold text-white">Compare available plans</h2>
          </div>
          <Link
            to="/app/subscription"
            className="inline-flex shrink-0 items-center gap-2 rounded-xl border border-cyan-300/20 bg-cyan-300/[0.08] px-3 py-2 text-sm font-medium text-cyan-100 transition hover:bg-cyan-300/[0.14]"
          >
            View plans <ArrowRight size={15} />
          </Link>
        </article>
      </section>
    </div>
  );
}
