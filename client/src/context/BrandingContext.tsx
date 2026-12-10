import { createContext, useContext, ReactNode } from 'react';

const BrandingContext = createContext({
  name: 'NexGuard',
  primaryColor: '#2dd4bf',
  supportEmail: 'support@nexguard.io',
});

export function BrandingProvider({ children }: { children: ReactNode }) {
  return <BrandingContext.Provider value={{ name: 'NexGuard', primaryColor: '#2dd4bf', supportEmail: 'support@nexguard.io' }}>{children}</BrandingContext.Provider>;
}

export const useBranding = () => useContext(BrandingContext);
