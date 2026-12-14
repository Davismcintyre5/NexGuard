import { AxiosError } from "axios";
import { useCallback, useEffect, useState } from "react";
import { subscriptionApi } from "../api/app/subscription";

interface Subscription {
  status: string;
  trial_expires_at: string | null;
  days_remaining: number;
  provider: string | null;
  plan_id: string | null;
  plan_name: string | null;
}

export function useSubscription() {
  const [subscription, setSubscription] = useState<Subscription | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState("");

  const refresh = useCallback(async () => {
    setLoading(true);
    setError("");
    try {
      const response = await subscriptionApi.status();
      setSubscription(response.data);
      return response.data as Subscription;
    } catch (requestError) {
      const message =
        (requestError as AxiosError<{ error?: string }>).response?.data?.error ||
        "Unable to load subscription";
      setError(message);
      setSubscription(null);
      return null;
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  return { subscription, loading, error, refresh };
}