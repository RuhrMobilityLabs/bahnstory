import { useEffect, useState } from "react";
import { api } from "./api";
import type { PublicConfig } from "./types";

let cached: Promise<PublicConfig> | null = null;

/** Public server configuration (operator details for imprint/privacy), loaded once. */
export function usePublicConfig() {
  const [config, setConfig] = useState<PublicConfig | null>(null);
  const [error, setError] = useState(false);
  useEffect(() => {
    cached ??= api.config();
    cached.then(setConfig, () => {
      cached = null;
      setError(true);
    });
  }, []);
  return { config, error };
}
