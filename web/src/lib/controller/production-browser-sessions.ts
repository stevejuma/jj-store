import {
  browserSessionCredential,
  restoreBrowserSession,
  revokeBrowserSession,
} from "../api/browser-session.js";

import type { ProductionStoreState } from "./production-store-state.svelte.js";

export async function initializeAuthenticatedBrowserStore(options: {
  data: ProductionStoreState;
  enabled?: boolean;
  repository: string;
  connect: (repository: string, token: string | null) => Promise<void>;
  fetcher?: typeof fetch;
  signal: AbortSignal;
}) {
  if (
    options.enabled &&
    (await restoreBrowserSession(options.fetcher, options.signal))
  ) {
    await options.connect(options.repository, browserSessionCredential);
    return;
  }
  options.data.repositories = [];
  options.data.status.repositories = "idle";
  options.data.status.connection = "disconnected";
}

export function createBrowserSessions(
  data: ProductionStoreState,
  fetcher: typeof fetch | undefined,
  applicationActive: (() => boolean) | undefined,
) {
  const supported = !(
    fetcher as (typeof fetch & { connectionEvents?: unknown }) | undefined
  )?.connectionEvents;
  return {
    supported,
    async signOut(disconnect: () => void) {
      if (data.accessMode === "authenticated" && supported)
        await revokeBrowserSession(fetcher).catch(() => {});
      disconnect();
    },
    activityReady(token: string | null) {
      return (
        (applicationActive?.() ?? true) &&
        data.storageReady &&
        (data.accessMode === "local_trusted" || token !== null)
      );
    },
  };
}
