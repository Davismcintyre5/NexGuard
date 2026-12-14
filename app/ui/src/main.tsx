import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./index.css";

// Providers
import { AuthProvider } from "./context/AuthContext";
import { ThemeProvider } from "./context/ThemeContext";
import { ToastProvider } from "./context/ToastContext";
import { BrandingProvider } from "./context/BrandingContext";
import { EngineProvider } from "./context/EngineContext";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <ThemeProvider>
      <ToastProvider>
        <BrandingProvider>
          <AuthProvider>
            <EngineProvider>
              <App />
            </EngineProvider>
          </AuthProvider>
        </BrandingProvider>
      </ToastProvider>
    </ThemeProvider>
  </React.StrictMode>
);