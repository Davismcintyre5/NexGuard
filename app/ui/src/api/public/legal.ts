import { api } from "../axios";

export const getLegalDocuments = async () => {
  const response = await api.get("/api/config");
  return response.data.legal;
};