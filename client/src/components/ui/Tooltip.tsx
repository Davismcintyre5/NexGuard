import { ReactNode } from 'react';
export default function Tooltip({ children, text }: { children: ReactNode; text: string }) {
  return <span className="group relative">{children}<span className="pointer-events-none absolute bottom-full left-1/2 mb-2 hidden -translate-x-1/2 whitespace-nowrap rounded-lg bg-black px-2 py-1 text-xs group-hover:block">{text}</span></span>;
}
