import { api } from "../axios";

export const getAppConfig = async () => {
  const response = await api.get("/api/config");
  return response.data;
};