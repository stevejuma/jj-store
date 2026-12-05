import { ApiError, decode, pretty, responseBytes } from "./client.js";
export {
  browserSessionCredential,
  isBrowserSessionCredential,
} from "./credentials.js";

async function request(
  method: "GET" | "POST",
  fetcher: typeof fetch,
  body?: unknown,
  signal?: AbortSignal,
) {
  const response = await fetcher(
    method === "POST" && body === undefined
      ? "/v1/session/logout"
      : "/v1/session",
    {
      method,
      credentials: "same-origin",
      redirect: "error",
      cache: "no-store",
      signal: AbortSignal.any([
        signal ?? new AbortController().signal,
        AbortSignal.timeout(35_000),
      ]),
      headers: {
        "x-jj-store-protocol": "1",
        ...(method === "POST" ? { "content-type": "application/json" } : {}),
      },
      body: method === "POST" ? pretty(body ?? {}) : undefined,
    },
  );
  const value = decode(
    new TextDecoder().decode(await responseBytes(response, 64 * 1024)),
  ) as { authenticated?: boolean; code?: string };
  return { response, value };
}

export async function restoreBrowserSession(
  fetcher: typeof fetch = fetch,
  signal?: AbortSignal,
) {
  const { response, value } = await request("GET", fetcher, undefined, signal);
  if (response.status === 401 || response.status === 403) return false;
  if (!response.ok || value.authenticated !== true)
    throw new ApiError(value.code ?? "session_unavailable");
  return true;
}

export async function createBrowserSession(
  token: string,
  fetcher: typeof fetch = fetch,
  signal?: AbortSignal,
) {
  const { response, value } = await request("POST", fetcher, { token }, signal);
  if (!response.ok || value.authenticated !== true)
    throw new ApiError(value.code ?? "invalid_credential");
}

export async function revokeBrowserSession(
  fetcher: typeof fetch = fetch,
  signal?: AbortSignal,
) {
  const { response, value } = await request("POST", fetcher, undefined, signal);
  if (!response.ok || value.authenticated !== false)
    throw new ApiError(value.code ?? "session_logout_failed");
}
