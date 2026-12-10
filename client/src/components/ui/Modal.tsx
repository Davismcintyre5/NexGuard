import { ReactNode } from 'react';
import { X } from 'lucide-react';

export default function Modal({ open, title, onClose, children }: { open: boolean; title: string; onClose: () => void; children: ReactNode }) {
  if (!open) return null;
  return (
    <div className="fixed inset-0 z-50 grid place-items-center bg-black/70 p-5" onMouseDown={onClose}>
      <div className="card w-full max-w-md p-6" onMouseDown={(event) => event.stopPropagation()}>
        <div className="flex items-center justify-between"><h2 className="text-lg font-bold">{title}</h2><button onClick={onClose}><X size={18} /></button></div>
        <div className="mt-5">{children}</div>
      </div>
    </div>
  );
}
