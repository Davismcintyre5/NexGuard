import { Link } from 'react-router-dom';
import { usePublicAppConfig } from '../../context/PublicAppContext';
import { formatPlanPrice } from '../../utils/format';

export default function Pricing() {
  const { config, loading, error, retry } = usePublicAppConfig();
  const methods = config?.payment_methods;
  const trialDays = config?.settings?.trial_length_days;
  const enabledMethods = [
    methods?.stripe && 'Cards',
    methods?.mpesa && 'M-Pesa',
  ].filter(Boolean);

  return (
    <section id="pricing" className="mx-auto max-w-7xl scroll-mt-20 px-5 py-16">
      <div className="mb-8 text-center">
        <h2 className="text-3xl font-bold">Simple pricing</h2>
        <p className="mt-2 text-slate-400">Start free, upgrade when you grow.</p>
        {typeof trialDays === 'number' && trialDays > 0 && (
          <p className="mt-2 text-sm text-slate-400">{trialDays}-day free trial</p>
        )}
      </div>
      {loading ? (
        <p className="text-center text-sm text-slate-400">Loading plans...</p>
      ) : error ? (
        <p role="alert" className="text-center text-sm text-red-300">
          Unable to load plans: {error}{' '}
          <button type="button" className="underline underline-offset-2" onClick={() => void retry()}>Try again</button>
        </p>
      ) : config?.plans.length ? (
        <div className="mx-auto grid max-w-5xl gap-4 sm:grid-cols-2 lg:grid-cols-3">
          {config.plans.map(plan => (
            <article key={plan.id} className="card flex flex-col p-6">
              <p className="text-sm text-cyan-300">{plan.name}</p>
              <div className="mt-3 text-3xl font-bold">
                {formatPlanPrice(plan.price, config.settings.default_currency, config.settings.usd_to_kes)}
                <span className="text-base font-normal text-slate-400"> / {plan.billing_cycle}</span>
              </div>
              {enabledMethods.length > 0 && (
                <p className="mt-4 text-sm text-slate-400">Payments: {enabledMethods.join(', ')}</p>
              )}
              <Link to="/signup" className="btn-primary mt-6 w-full">Start free</Link>
            </article>
          ))}
        </div>
      ) : (
        <p className="text-center text-sm text-slate-400">No plans are currently available.</p>
      )}
    </section>
  );
}
