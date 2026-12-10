import { InputHTMLAttributes } from 'react';

export default function Input({ label, className = '', ...props }: InputHTMLAttributes<HTMLInputElement> & { label?: string }) {
  return (
    <label className="block">
      {label && <span className="label">{label}</span>}
      <input className={`field ${className}`} {...props} />
    </label>
  );
}
