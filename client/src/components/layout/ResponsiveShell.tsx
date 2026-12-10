import { ReactNode } from 'react';

export default function ResponsiveShell({ children }: { children: ReactNode }) {
  return <div className="mx-auto w-full max-w-7xl px-5">{children}</div>;
}
