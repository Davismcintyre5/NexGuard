import { AxiosError } from 'axios';
import { useCallback, useEffect, useState } from 'react';
import { subscriptionApi } from '../api/app/subscription';

type SubscriptionStatus = {
  status: string;
  trial_expires_at: string | null;
  days_remaining: number;
  provider: string | null;
  plan_id: string | null;
  plan_name: string | null;
};

export function useSubscription() {
  const [data, setData] = useState<SubscriptionStatus | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');

  const refresh = useCallback(async () => {
    setLoading(true);
    setError('');
    try {
      const response = await subscriptionApi.status();
      setData(response.data);
      return response.data as SubscriptionStatus;
    } catch (requestError) {
      const message = (requestError as AxiosError<{ error?: string }>).response?.data?.error || 'Unable to load subscription';
      setError(message);
      return null;
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { void refresh(); }, [refresh]);

  return { data, loading, error, refresh };
}
