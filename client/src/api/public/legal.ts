import { api } from '../axios';

export const legalApi = {
  getDocuments: () => api.get('/api/public/app').then(response => response.data.legal),
  getDocument: (slug: string) => api.get('/api/public/app')
    .then(response => response.data.legal.find((document: { slug: string }) => document.slug === slug) || null),
};
