import { api } from '../axios';

export const publicAppApi = {
  config: () => api.get('/api/public/app'),
  health: () => api.get('/health'),
  support: () => api.get('/api/support'),
};
