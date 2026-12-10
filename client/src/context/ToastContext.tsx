import { createContext, useCallback, useContext, useState, ReactNode } from 'react';
import { X } from 'lucide-react';

type Toast = { id: number; message: string; type: 'success' | 'error' };
const ToastContext = createContext<(message: string, type?: 'success' | 'error') => void>(() => {});

export function ToastProvider({ children }: { children: ReactNode }) {
  const [toasts, setToasts] = useState<Toast[]>([]);
  const toast = useCallback((message: string, type: 'success' | 'error' = 'success') => {
    const id = Date.now();
    setToasts((items) => [...items, { id, message, type }]);
    window.setTimeout(() => setToasts((items) => items.filter((item) => item.id !== id)), 4000);
  }, []);
  return (
    <ToastContext.Provider value={toast}>
      {children}
      <div className="fixed bottom-5 right-5 z-50 flex w-[min(360px,calc(100vw-40px)] flex-col gap-2">
        {toasts.map((item) => (
          <div key={item.id} className={`flex items-center justify-between rounded-xl border px-4 py-3 text-sm shadow-2xl ${item.type === 'error' ? 'border-red-400/30 bg-red-950 text-red-100' : 'border-cyan-400/30 bg-slate-900 text-cyan-100'}`}>
            <span>{item.message}</span>
            <button aria-label="Dismiss" onClick={() => setToasts((items) => items.filter((i) => i.id !== item.id))}><X size={16} /></button>
          </div>
        ))}
      </div>
    </ToastContext.Provider>
  );
}

export const useToast = () => useContext(ToastContext);
