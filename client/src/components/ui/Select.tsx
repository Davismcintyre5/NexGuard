import { SelectHTMLAttributes } from 'react';
export default function Select({ label, className = '', ...props }: SelectHTMLAttributes<HTMLSelectElement> & { label?: string }) {
  return <label className="block">{label && <span className="label">{label}</span>}<select className={`field ${className}`} {...props} /></label>;
}
