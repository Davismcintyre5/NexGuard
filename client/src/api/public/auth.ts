import { api } from '../axios';

export const authApi = {
  signup: (email: string, password: string) => api.post('/api/auth/signup', { email, password }),
  login: (email: string, password: string) => api.post('/api/auth/login', { email, password }),
  verify: (token: string) => api.post('/api/auth/verify', { token }),
  forgotPassword: (email: string) => api.post('/api/auth/forgot-password', { email }),
  resetPassword: (token: string, newPassword: string) =>
    api.post('/api/auth/reset-password', { token, new_password: newPassword }),
  me: () => api.get('/api/auth/me'),
};
