import { usePublicAppConfig } from '../context/PublicAppContext';

export function useDownloads() {
  const { config, loading, error, retry } = usePublicAppConfig();
  return { downloads: config?.downloads || [], loading, error, retry };
}
