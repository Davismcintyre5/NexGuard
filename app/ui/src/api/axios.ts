import axios, {
  AxiosError,
  AxiosHeaders,
  type AxiosAdapter,
  type AxiosResponse,
} from "axios";
import { fetch as tauriFetch } from "@tauri-apps/plugin-http";

// Fallback to production URL if env var is missing
const BASE_URL = import.meta.env.VITE_API_URL || "https://nexguardapi.hdm.co.ke";
const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

const tauriAdapter: AxiosAdapter = async (config) => {
  const url = axios.getUri(config);
  const response = await tauriFetch(url, {
    method: config.method?.toUpperCase(),
    headers: config.headers.toJSON() as HeadersInit,
    body: config.data,
  });
  const text = await response.text();
  let data: unknown = text;
  if (text) {
    try {
      data = JSON.parse(text);
    } catch {
      data = text;
    }
  }

  const axiosResponse: AxiosResponse = {
    data,
    status: response.status,
    statusText: response.statusText,
    headers: AxiosHeaders.from(Object.fromEntries(response.headers.entries())),
    config,
  };

  if (response.ok) {
    return axiosResponse;
  }

  throw new AxiosError(
    response.statusText,
    AxiosError.ERR_BAD_RESPONSE,
    config,
    response,
    axiosResponse
  );
};

export const api = axios.create({
  baseURL: BASE_URL,
  adapter: isTauri ? tauriAdapter : "xhr",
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