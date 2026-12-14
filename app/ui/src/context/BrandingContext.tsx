import React, { createContext, useContext, useState, useEffect } from "react";
import { getAppConfig } from "../api/public/app";

interface Branding {
  app_name: string;
  tagline: string;
  support_email: string;
  logo_url: string | null;
}

interface BrandingContextType {
  branding: Branding | null;
}

const BrandingContext = createContext<BrandingContextType | null>(null);

export function BrandingProvider({ children }: { children: React.ReactNode }) {
  const [branding, setBranding] = useState<Branding | null>({
    app_name: "NexGuard",
    tagline: "Total Security Guard",
    support_email: "support@nexguard.io",
    logo_url: null,
  });

  useEffect(() => {
    getAppConfig()
      .then((data) => {
        if (data?.settings) {
          setBranding({
            app_name: data.settings.app_name || "NexGuard",
            tagline: data.settings.tagline || "Total Security Guard",
            support_email: data.settings.support_email || "support@nexguard.io",
            logo_url: data.settings.logo_url || null,
          });
        }
      })
      .catch((err) => {
        console.warn("Failed to fetch branding, using defaults.", err);
      });
  }, []);

  return (
    <BrandingContext.Provider value={{ branding }}>
      {children}
    </BrandingContext.Provider>
  );
}

export function useBranding() {
  const context = useContext(BrandingContext);
  if (!context) throw new Error("useBranding must be used within BrandingProvider");
  return context;
}