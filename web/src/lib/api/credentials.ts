/** Opaque UI state: authenticated by an HttpOnly cookie, never a bearer value. */
export const browserSessionCredential = "jj-store:browser-session";

export function isBrowserSessionCredential(token: string | null) {
  return token === browserSessionCredential;
}

export function bearerCredential(token: string | null) {
  return isBrowserSessionCredential(token) ? null : token;
}

export function credentialMode(token: string | null): RequestCredentials {
  return isBrowserSessionCredential(token) ? "same-origin" : "omit";
}
