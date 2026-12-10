import { AxiosError } from 'axios';
import { useEffect, useMemo, useState } from 'react';
import Badge from '../../components/ui/Badge';
import Button from '../../components/ui/Button';
import Input from '../../components/ui/Input';
import Modal from '../../components/ui/Modal';
import { useToast } from '../../context/ToastContext';
import { usePublicAppConfig } from '../../context/PublicAppContext';
import { subscriptionApi } from '../../api/app/subscription';
import { useSubscription } from '../../hooks/useSubscription';
import { formatPlanPrice, formatUsdAndKes } from '../../utils/format';

type PaymentMethod = 'stripe' | 'mpesa';
type ApiError = { error?: string };

export default function Subscription() {
  const { config, loading: configLoading, error: configError, retry: reloadConfig } = usePublicAppConfig();
  const { data: subscription, loading: subscriptionLoading, error: subscriptionError, refresh } = useSubscription();
  const [selectedPlanId, setSelectedPlanId] = useState('');
  const [paymentMethod, setPaymentMethod] = useState<PaymentMethod | ''>('');
  const [phoneNumber, setPhoneNumber] = useState('');
  const [confirmOpen, setConfirmOpen] = useState(false);
  const [busy, setBusy] = useState(false);
  const [pendingPlanId, setPendingPlanId] = useState('');
  const [pendingMessage, setPendingMessage] = useState('');
  const toast = useToast();

  const plans = config?.plans || [];
  const selectedPlan = plans.find(plan => plan.id === selectedPlanId);
  const displayCurrency = config?.settings.default_currency ?? 'USD';
  const usdToKes = config?.settings.usd_to_kes ?? 130.07;
  const equivalentCurrency = displayCurrency === 'USD' ? 'KES' : 'USD';
  const trialDaysRemaining = subscription?.days_remaining;
  const availableMethods = useMemo(() => {
    if (!selectedPlan || selectedPlan.price <= 0) return [];
    const methods: PaymentMethod[] = [];
    if (config?.payment_methods.stripe && selectedPlan.stripe_available) methods.push('stripe');
    if (config?.payment_methods.mpesa && selectedPlan.mpesa_available) methods.push('mpesa');
    return methods;
  }, [config?.payment_methods, selectedPlan]);

  useEffect(() => {
    if (!plans.length || plans.some(plan => plan.id === selectedPlanId)) return;
    setSelectedPlanId(plans.find(plan => plan.price > 0)?.id || '');
  }, [plans, selectedPlanId]);

  useEffect(() => {
    if (paymentMethod && availableMethods.includes(paymentMethod)) return;
    setPaymentMethod(availableMethods[0] || '');
  }, [availableMethods, paymentMethod]);

  function openConfirmation() {
    if (!selectedPlan || !paymentMethod || !availableMethods.includes(paymentMethod)) {
      toast('Choose an available plan and payment method first.', 'error');
      return;
    }
    if (paymentMethod === 'mpesa' && !/^(?:0[17]\d{8}|254[17]\d{8})$/.test(phoneNumber.replace(/\D/g, ''))) {
      toast('Enter a valid Kenyan mobile number for M-Pesa.', 'error');
      return;
    }
    setConfirmOpen(true);
  }

  async function confirmUpgrade() {
    if (!selectedPlan || !paymentMethod || !availableMethods.includes(paymentMethod)) {
      setConfirmOpen(false);
      toast('That payment method is not currently available for this plan.', 'error');
      return;
    }

    setBusy(true);
    try {
      const response = await subscriptionApi.checkout({
        plan_id: selectedPlan.id,
        payment_method: paymentMethod,
        ...(paymentMethod === 'mpesa' ? { phone_number: phoneNumber } : {}),
      });

      if (paymentMethod === 'stripe') {
        const checkoutUrl = response.data.checkout_url;
        if (typeof checkoutUrl !== 'string' || !checkoutUrl) {
          throw new Error('Stripe did not return a checkout URL');
        }
        window.location.assign(checkoutUrl);
        return;
      }

      setConfirmOpen(false);
      setPendingPlanId(selectedPlan.id);
      setPendingMessage(response.data.message || 'Approve the payment prompt on your phone.');
    } catch (requestError) {
      const message = (requestError as AxiosError<ApiError>).response?.data?.error ||
        (requestError instanceof Error ? requestError.message : 'Unable to start checkout');
      toast(message, 'error');
    } finally {
      setBusy(false);
    }
  }

  async function checkPaymentStatus() {
    const updated = await refresh();
    if (updated?.status === 'active' && updated.plan_id === pendingPlanId) {
      setPendingPlanId('');
      setPendingMessage('');
      toast('Your subscription is active.');
    } else {
      setPendingMessage('Payment is still processing. Approve the prompt and check again shortly.');
    }
  }

  return (
    <div className="space-y-8">
      <div>
        <h1 className="page-title">Subscription</h1>
        <section className="card mt-5 p-5 sm:p-6">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div>
              <p className="text-sm text-slate-400">Current subscription</p>
              <p className="mt-1 text-xl font-semibold">{subscription?.plan_name || subscription?.status || 'Not available'}</p>
              {typeof trialDaysRemaining === 'number' && trialDaysRemaining > 0 && (
                <p className="mt-1 text-sm text-slate-400">{trialDaysRemaining} trial days remaining</p>
              )}
            </div>
            {subscription && <Badge tone={subscription.status === 'active' ? 'success' : 'neutral'}>{subscription.status}</Badge>}
          </div>
          {subscriptionLoading && <p className="mt-3 text-sm text-slate-400">Refreshing subscription status...</p>}
          {!subscriptionLoading && subscriptionError && (
            <p role="alert" className="mt-3 text-sm text-amber-300">{subscriptionError}</p>
          )}
        </section>
      </div>

      <section>
        <h2 className="text-lg font-semibold text-white">Available plans</h2>
        {configLoading ? (
          <p className="mt-4 text-sm text-slate-400">Loading plans...</p>
        ) : configError ? (
          <div className="mt-4 flex flex-wrap items-center gap-3 text-sm text-red-300">
            <span>Unable to load plans: {configError}</span>
            <button type="button" className="underline" onClick={() => void reloadConfig()}>Try again</button>
          </div>
        ) : plans.filter(plan => plan.price > 0).length === 0 ? (
          <p className="mt-4 text-sm text-slate-400">No paid plans are currently available.</p>
        ) : (
          <div className="mt-4 grid gap-4 md:grid-cols-2 xl:grid-cols-3">
            {plans.filter(plan => plan.price > 0).map(plan => (
              <label
                key={plan.id}
                className={`card block cursor-pointer p-5 transition ${selectedPlanId === plan.id ? 'border-cyan-400/60 ring-1 ring-cyan-400/30' : 'hover:border-white/20'}`}
              >
                <span className="flex items-start gap-3">
                  <input
                    type="radio"
                    name="subscription-plan"
                    className="mt-1 accent-cyan-400"
                    checked={selectedPlanId === plan.id}
                    onChange={() => setSelectedPlanId(plan.id)}
                  />
                  <span className="min-w-0 flex-1">
                    <span className="block font-semibold text-white">{plan.name}</span>
                    <span className="mt-2 block text-2xl font-bold">
                      {formatPlanPrice(plan.price, displayCurrency, usdToKes)}
                      <span className="ml-1 text-sm font-normal text-slate-400">/ {plan.billing_cycle}</span>
                    </span>
                    <span className="mt-1 block text-sm text-slate-400">
                      Equivalent: {formatPlanPrice(plan.price, equivalentCurrency, usdToKes)}
                    </span>
                    {subscription?.plan_id === plan.id && <span className="mt-3 inline-block"><Badge tone="success">Current plan</Badge></span>}
                  </span>
                </span>
              </label>
            ))}
          </div>
        )}
      </section>

      {!configLoading && !configError && plans.some(plan => plan.price > 0) && (
        <section className="card p-5 sm:p-6">
          <h2 className="font-semibold text-white">Payment method</h2>
          {!selectedPlan || availableMethods.length === 0 ? (
            <p className="mt-3 text-sm text-slate-400">No payment method is enabled and configured for this plan.</p>
          ) : (
            <div className="mt-3 grid gap-3 sm:grid-cols-2">
              {availableMethods.map(method => (
                <label key={method} className="flex cursor-pointer items-center gap-3 rounded-xl border border-white/10 p-4 hover:bg-white/[0.04]">
                  <input
                    type="radio"
                    name="payment-method"
                    checked={paymentMethod === method}
                    onChange={() => setPaymentMethod(method)}
                    className="accent-cyan-400"
                  />
                  <span>
                    <span className="block font-medium text-white">{method === 'mpesa' ? 'M-Pesa' : 'Stripe'}</span>
                    <span className="text-xs text-slate-400">{method === 'mpesa' ? 'Pay securely from your phone' : 'Pay by card using Stripe'}</span>
                  </span>
                </label>
              ))}
            </div>
          )}

          {paymentMethod === 'mpesa' && availableMethods.includes('mpesa') && (
            <div className="mt-4 max-w-sm">
              <Input
                label="M-Pesa phone number"
                type="tel"
                autoComplete="tel"
                placeholder="07XX XXX XXX"
                value={phoneNumber}
                onChange={event => setPhoneNumber(event.target.value)}
              />
              <p className="mt-1 text-xs text-slate-500">The plan amount will be charged in KES.</p>
            </div>
          )}

          <Button
            className="mt-5 w-full sm:w-auto"
            disabled={!selectedPlan || !paymentMethod || !availableMethods.includes(paymentMethod) || busy}
            onClick={openConfirmation}
          >
            Continue to confirmation
          </Button>
        </section>
      )}

      {pendingPlanId && (
        <div className="card flex flex-col gap-3 border-amber-400/20 p-5 sm:flex-row sm:items-center sm:justify-between">
          <div>
            <p className="font-medium text-amber-200">M-Pesa payment pending</p>
            <p className="mt-1 text-sm text-slate-400">{pendingMessage}</p>
          </div>
          <Button variant="secondary" disabled={subscriptionLoading} onClick={checkPaymentStatus}>
            Check payment status
          </Button>
        </div>
      )}

      <Modal open={confirmOpen} title="Confirm plan upgrade" onClose={() => !busy && setConfirmOpen(false)}>
        {selectedPlan && paymentMethod && (
          <div className="space-y-4">
            <div className="rounded-xl bg-white/[0.04] p-4">
              <p className="font-semibold text-white">{selectedPlan.name}</p>
              <p className="mt-1 text-sm text-slate-400">
                {formatUsdAndKes(selectedPlan.price, config?.settings.usd_to_kes || 130.07)} / {selectedPlan.billing_cycle}
              </p>
              <p className="mt-2 text-sm text-slate-300">Payment: {paymentMethod === 'mpesa' ? 'M-Pesa' : 'Stripe'}</p>
              {paymentMethod === 'mpesa' && <p className="text-sm text-slate-300">Phone: {phoneNumber}</p>}
            </div>
            <p className="text-sm text-slate-400">
              {paymentMethod === 'mpesa'
                ? 'Confirm to send an M-Pesa payment prompt to your phone.'
                : 'Confirm to continue to Stripe’s secure checkout.'}
            </p>
            <div className="flex flex-col-reverse gap-3 sm:flex-row sm:justify-end">
              <Button variant="secondary" disabled={busy} onClick={() => setConfirmOpen(false)}>Cancel</Button>
              <Button disabled={busy || !availableMethods.includes(paymentMethod)} onClick={confirmUpgrade}>
                {busy ? 'Starting payment...' : 'Confirm and continue'}
              </Button>
            </div>
          </div>
        )}
      </Modal>
    </div>
  );
}
