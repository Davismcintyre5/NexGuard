import { useState } from 'react';

export function useAppInfo() {
  const [info] = useState({ name: 'NexGuard', version: '1.0.0', environment: import.meta.env.MODE });
  return info;
}
