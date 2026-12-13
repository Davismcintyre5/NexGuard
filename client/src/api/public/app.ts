import { api } from '../axios';

export const publicAppApi = {
  config: () => api.get('/api/config'),
  health: () => api.get('/health'),
  support: () => api.get('/api/support'),
};
