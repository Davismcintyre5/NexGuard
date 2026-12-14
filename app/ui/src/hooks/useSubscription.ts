import { useState, useEffect } from "react";
import { api } from "../api/axios";

interface Subscription {
  status: "trialing" | "active" | "expired" | "canceled";
  days_remaining: number;
  plan_name?: string;
}

export function useSubscription() {
  const [subscription, setSubscription] = useState<Subscription | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    api.get("/api/subscription/status")
      .then(res => setSubscription(res.data))
      .catch(() => setSubscription(null))
      .finally(() => setLoading(false));
  }, []);

  return { subscription, loading };
}