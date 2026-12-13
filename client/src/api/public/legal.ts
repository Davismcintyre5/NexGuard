import { api } from '../axios';

export const legalApi = {
  getDocuments: () => api.get('/api/config').then(response => response.data.legal),
  getDocument: (slug: string) => api.get('/api/config')
    .then(response => response.data.legal.find((document: { slug: string }) => document.slug === slug) || null),
};
