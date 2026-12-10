import { api } from '../axios';

export const keysApi = {
  list: () => api.get('/api/keys'),
  create: (label: string) => api.post('/api/keys', { label }),
  revoke: (id: string) => api.delete(`/api/keys/${id}`),
};
