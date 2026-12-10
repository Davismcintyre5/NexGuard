import { api } from '../axios';

export const accountApi = {
  me: () => api.get('/api/auth/me'),
};
