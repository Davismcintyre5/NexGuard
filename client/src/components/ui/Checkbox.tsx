import { InputHTMLAttributes } from 'react';
export default function Checkbox({ label, ...props }: InputHTMLAttributes<HTMLInputElement> & { label: string }) {
  return <label className="flex items-center gap-2 text-sm text-slate-300"><input type="checkbox" className="h-4 w-4 accent-cyan-400" {...props} />{label}</label>;
}
