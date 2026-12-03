import {
  listPasskeys,
  passkeyClientSupported,
  registerPasskey,
  revokePasskey,
  type PasskeySummary,
} from "../api/passkeys.js";

export interface PasskeyManagement {
  readonly clientSupported: boolean;
  list(): Promise<PasskeySummary[]>;
  register(label: string): Promise<PasskeySummary>;
  revoke(id: string): Promise<PasskeySummary[]>;
}

export function createPasskeyManagement(
  fetcher: typeof fetch | undefined,
): PasskeyManagement {
  return {
    get clientSupported() {
      return passkeyClientSupported();
    },
    list: () => listPasskeys(fetcher),
    register: (label) => registerPasskey(label, fetcher),
    revoke: (id) => revokePasskey(id, fetcher),
  };
}
