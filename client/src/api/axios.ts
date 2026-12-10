import axios from 'axios';
import { REFRESH_KEY, TOKEN_KEY } from '../utils/constants';

export const API_BASE_URL = import.meta.env.VITE_API_URL || '';

export const api = axios.create({
  baseURL: API_BASE_URL,
  headers: { 'Content-Type': 'application/json' },
});

api.interceptors.request.use((config) => {
  const token = localStorage.getItem(TOKEN_KEY);
  if (token) config.headers.Authorization = `Bearer ${token}`;
  return config;
});

api.interceptors.response.use(
  (response) => response,
  async (error) => {
    const status = error.response?.status;
    if (status === 401 && !error.config?._retry) {
      error.config._retry = true;
      const refreshToken = localStorage.getItem(REFRESH_KEY);
      if (refreshToken) {
        try {
          const response = await api.post('/api/auth/refresh', { refreshToken });
          localStorage.setItem(TOKEN_KEY, response.data.accessToken || response.data.token);
          localStorage.setItem(REFRESH_KEY, response.data.refreshToken);
          error.config.headers.Authorization = `Bearer ${localStorage.getItem(TOKEN_KEY)}`;
          return api(error.config);
        } catch {
          localStorage.removeItem(TOKEN_KEY);
          localStorage.removeItem(REFRESH_KEY);
        }
      }
    }
    return Promise.reject(error);
  },
);
