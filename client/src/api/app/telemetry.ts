import { api } from '../axios';

export type SecurityEvent = {
  id: string;
  ip_address: string | null;
  threat_type: string | null;
  payload: string | null;
  created_at: string | null;
};

export const telemetryApi = {
  events: () => api.get<SecurityEvent[]>('/api/telemetry/events'),
};
