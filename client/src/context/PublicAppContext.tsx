import { AxiosError } from 'axios';
import { createContext, ReactNode, useCallback, useContext, useEffect, useState } from 'react';
import { publicAppApi } from '../api/public/app';

type PublicAppConfig = {
  settings: {
    app_name: string;
    tagline: string;
    support_email: string;
    support_phone: string | null;
    contact_email: string;
    logo_url: string | null;
    favicon_url: string | null;
    trial_length_days: number;
    default_currency: 'USD' | 'KES';
    usd_to_kes: number;
  };
  downloads: Array<{
    id: string;
    name: string;
    type: string;
    version: string;
    arch: string | null;
    link: string;
    size: string | null;
    minOS: string | null;
    releaseNotes: string | null;
  }>;
  legal: Array<{ slug: string; title: string; content: string; version: string; updated_at: string }>;
  plans: Array<{
    id: string;
    name: string;
    price: number;
    billing_cycle: string;
    stripe_available: boolean;
    mpesa_available: boolean;
  }>;
  payment_methods: { stripe: boolean; mpesa: boolean };
};

type PublicAppContextValue = {
  config: PublicAppConfig | null;
  loading: boolean;
  error: string;
  retry: () => Promise<void>;
};

const PublicAppContext = createContext<PublicAppContextValue>({
  config: null,
  loading: true,
  error: '',
  retry: async () => {},
});

export function PublicAppProvider({ children }: { children: ReactNode }) {
  const [config, setConfig] = useState<PublicAppConfig | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');

  const loadConfig = useCallback(async () => {
    setLoading(true);
    setError('');
    try {
      const { data } = await publicAppApi.config();
        if (!data || !Array.isArray(data.downloads) || !Array.isArray(data.legal) ||
          !Array.isArray(data.plans) || !data.settings || !data.payment_methods) {
          throw new Error('Unexpected public app configuration response');
        }
        setConfig(data);
    } catch (requestError) {
      setError(requestError instanceof AxiosError
        ? requestError.response?.data?.error || requestError.message
        : requestError instanceof Error ? requestError.message : 'Unable to load public app configuration');
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => { void loadConfig(); }, [loadConfig]);

  return (
    <PublicAppContext.Provider value={{ config, loading, error, retry: loadConfig }}>
      {children}
    </PublicAppContext.Provider>
  );
}

export function usePublicAppConfig() {
  return useContext(PublicAppContext);
}
