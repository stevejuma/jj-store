import { ApiError, decode, pretty, responseBytes } from "./client.js";

export interface PasskeySummary {
  id: string;
  label: string;
  created_at: number;
}

type Challenge = {
  ceremony_id: string;
  public_key: { publicKey: Record<string, unknown> };
};

type PasskeyList = {
  supported: boolean;
  passkeys: PasskeySummary[];
};

type CredentialClient = Pick<CredentialsContainer, "create" | "get">;

function client(): CredentialClient {
  if (!passkeyClientSupported()) throw new ApiError("passkeys_unsupported");
  return navigator.credentials;
}

export function passkeyClientSupported() {
  return (
    typeof window !== "undefined" &&
    window.isSecureContext &&
    typeof PublicKeyCredential !== "undefined" &&
    typeof navigator.credentials?.create === "function" &&
    typeof navigator.credentials?.get === "function"
  );
}

function decodeBase64Url(value: unknown): ArrayBuffer {
  if (typeof value !== "string") throw new ApiError("invalid_passkey_options");
  const base64 = value.replaceAll("-", "+").replaceAll("_", "/");
  const padded = base64.padEnd(Math.ceil(base64.length / 4) * 4, "=");
  const bytes = Uint8Array.from(atob(padded), (character) =>
    character.charCodeAt(0),
  );
  return bytes.buffer;
}

function encodeBase64Url(value: ArrayBuffer | null) {
  if (value === null) return null;
  const bytes = new Uint8Array(value);
  let binary = "";
  for (const byte of bytes) binary += String.fromCharCode(byte);
  return btoa(binary)
    .replaceAll("+", "-")
    .replaceAll("/", "_")
    .replace(/=+$/u, "");
}

function creationOptions(value: Challenge["public_key"]) {
  const publicKey = structuredClone(value.publicKey) as Record<string, any>;
  publicKey.challenge = decodeBase64Url(publicKey.challenge);
  publicKey.user.id = decodeBase64Url(publicKey.user.id);
  for (const credential of publicKey.excludeCredentials ?? [])
    credential.id = decodeBase64Url(credential.id);
  return { publicKey: publicKey as PublicKeyCredentialCreationOptions };
}

function requestOptions(value: Challenge["public_key"]) {
  const publicKey = structuredClone(value.publicKey) as Record<string, any>;
  publicKey.challenge = decodeBase64Url(publicKey.challenge);
  for (const credential of publicKey.allowCredentials ?? [])
    credential.id = decodeBase64Url(credential.id);
  return { publicKey: publicKey as PublicKeyCredentialRequestOptions };
}

function credentialJson(credential: Credential | null) {
  if (!(credential instanceof PublicKeyCredential))
    throw new ApiError("passkey_cancelled");
  const response = credential.response;
  const base = {
    id: credential.id,
    rawId: encodeBase64Url(credential.rawId),
    type: credential.type,
    extensions: credential.getClientExtensionResults(),
  };
  if (response instanceof AuthenticatorAttestationResponse)
    return {
      ...base,
      response: {
        attestationObject: encodeBase64Url(response.attestationObject),
        clientDataJSON: encodeBase64Url(response.clientDataJSON),
        transports: response.getTransports?.(),
      },
    };
  if (response instanceof AuthenticatorAssertionResponse)
    return {
      ...base,
      response: {
        authenticatorData: encodeBase64Url(response.authenticatorData),
        clientDataJSON: encodeBase64Url(response.clientDataJSON),
        signature: encodeBase64Url(response.signature),
        userHandle: encodeBase64Url(response.userHandle),
      },
    };
  throw new ApiError("invalid_passkey_response");
}

async function request<T>(
  path: string,
  fetcher: typeof fetch,
  method: "GET" | "POST",
  body?: unknown,
) {
  const response = await fetcher(`/v1/session/passkeys${path}`, {
    method,
    credentials: "same-origin",
    redirect: "error",
    cache: "no-store",
    signal: AbortSignal.timeout(35_000),
    headers: {
      "x-jj-store-protocol": "1",
      ...(method === "POST" ? { "content-type": "application/json" } : {}),
    },
    body: method === "POST" ? pretty(body ?? {}) : undefined,
  });
  const value = decode(
    new TextDecoder().decode(await responseBytes(response, 128 * 1024)),
  ) as T & { code?: string };
  if (!response.ok) throw new ApiError(value.code ?? "passkey_request_failed");
  return value;
}

export async function authenticateWithPasskey(
  fetcher: typeof fetch = fetch,
  credentials: CredentialClient = client(),
) {
  const start = await request<Challenge>(
    "/authenticate/start",
    fetcher,
    "POST",
  );
  const credential = await credentials.get(requestOptions(start.public_key));
  await request("/authenticate/finish", fetcher, "POST", {
    ceremony_id: start.ceremony_id,
    credential: credentialJson(credential),
  });
}

export async function listPasskeys(fetcher: typeof fetch = fetch) {
  const result = await request<PasskeyList>("", fetcher, "GET");
  if (result.supported !== true || !Array.isArray(result.passkeys))
    throw new ApiError("invalid_passkey_response");
  return result.passkeys;
}

export async function registerPasskey(
  label: string,
  fetcher: typeof fetch = fetch,
  credentials: CredentialClient = client(),
) {
  const start = await request<Challenge>("/register/start", fetcher, "POST", {
    label,
  });
  const credential = await credentials.create(
    creationOptions(start.public_key),
  );
  return request<PasskeySummary>("/register/finish", fetcher, "POST", {
    ceremony_id: start.ceremony_id,
    credential: credentialJson(credential),
  });
}

export async function revokePasskey(id: string, fetcher: typeof fetch = fetch) {
  const result = await request<PasskeyList>("/revoke", fetcher, "POST", { id });
  if (result.supported !== true || !Array.isArray(result.passkeys))
    throw new ApiError("invalid_passkey_response");
  return result.passkeys;
}
