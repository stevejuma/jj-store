import { bootstrap } from "../api/bootstrap.js";
import { revokeBrowserSession } from "../api/browser-session.js";
import { ApiError } from "../api/client.js";
import type { StoreDataSource } from "./native-data-source.js";

export async function loadProductionBootstrap(
  fetcher: typeof fetch | undefined,
  signal: AbortSignal,
) {
  try {
    return await bootstrap(fetcher, signal);
  } catch (cause) {
    if (!(cause instanceof ApiError) || cause.code !== "session_expired")
      throw cause;
    await revokeBrowserSession(fetcher, signal);
    return bootstrap(fetcher, signal);
  }
}

export function requireProductionSource(source: StoreDataSource | null) {
  if (!source) throw new ApiError("not_connected");
  return source;
}
