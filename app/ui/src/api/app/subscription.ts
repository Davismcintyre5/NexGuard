import { api } from "../axios";

export const subscriptionApi = {
  status: () => api.get("/api/subscription/status"),
  checkout: (payload: {
    plan_id: string;
    payment_method: "stripe" | "mpesa";
    phone_number?: string;
  }) => api.post("/api/subscription/checkout", payload),
};
