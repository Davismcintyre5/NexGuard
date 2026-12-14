import axios from "axios";

// Fallback to production URL if env var is missing
const BASE_URL = import.meta.env.VITE_API_URL || "https://nexguardapi.hdm.co.ke";

export const api = axios.create({
  baseURL: BASE_URL,
  headers: {
    "Content-Type": "application/json",
  },
});

// Request interceptor: Attach JWT token if it exists
api.interceptors.request.use(
  (config) => {
    const token = localStorage.getItem("nexguard_token");
    if (token && config.headers) {
      config.headers.Authorization = `Bearer ${token}`;
    }
    return config;
  },
  (error) => Promise.reject(error)
);

// Response interceptor: Handle 401 Unauthorized globally
api.interceptors.response.use(
  (response) => response,
  (error) => {
    if (error.response?.status === 401) {
      // Token expired or invalid, clear storage and redirect to login
      localStorage.removeItem("nexguard_token");
      localStorage.removeItem("nexguard_user");
      window.location.href = "/login";
    }
    return Promise.reject(error);
  }
);