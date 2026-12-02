import test from "node:test";
import assert from "node:assert/strict";
import {
  authenticateWithPasskey,
  registerPasskey,
} from "../src/lib/api/passkeys.js";

class AssertionResponse {
  authenticatorData = Uint8Array.from([7, 8]).buffer;
  clientDataJSON = Uint8Array.from([9, 10]).buffer;
  signature = Uint8Array.from([11, 12]).buffer;
  userHandle = null;
}

class AttestationResponse {
  attestationObject = Uint8Array.from([13, 14]).buffer;
  clientDataJSON = Uint8Array.from([15, 16]).buffer;
  getTransports() {
    return ["internal"];
  }
}

class Credential {
  id = "credential";
  rawId = Uint8Array.from([5, 6]).buffer;
  type = "public-key";
  constructor(readonly response: AssertionResponse | AttestationResponse) {}
  getClientExtensionResults() {
    return {};
  }
}

function globals() {
  const previous = {
    PublicKeyCredential: globalThis.PublicKeyCredential,
    AuthenticatorAssertionResponse: globalThis.AuthenticatorAssertionResponse,
    AuthenticatorAttestationResponse:
      globalThis.AuthenticatorAttestationResponse,
  };
  Object.assign(globalThis, {
    PublicKeyCredential: Credential,
    AuthenticatorAssertionResponse: AssertionResponse,
    AuthenticatorAttestationResponse: AttestationResponse,
  });
  return () => Object.assign(globalThis, previous);
}

test("passkey authentication decodes options and encodes the assertion", async () => {
  const restore = globals();
  const calls: { path: string; body?: unknown }[] = [];
  const fetcher = async (input: RequestInfo | URL, init?: RequestInit) => {
    const path = input.toString();
    calls.push({
      path,
      ...(init?.body ? { body: JSON.parse(init.body.toString()) } : {}),
    });
    return path.endsWith("/start")
      ? Response.json({
          ceremony_id: "12".repeat(32),
          public_key: {
            publicKey: {
              challenge: "AQI",
              allowCredentials: [{ type: "public-key", id: "AwQ" }],
            },
          },
        })
      : Response.json({ authenticated: true });
  };
  try {
    await authenticateWithPasskey(fetcher as typeof fetch, {
      async get(options) {
        const publicKey =
          options?.publicKey as PublicKeyCredentialRequestOptions;
        assert.deepEqual([...new Uint8Array(publicKey.challenge)], [1, 2]);
        assert.deepEqual(
          [...new Uint8Array(publicKey.allowCredentials![0].id)],
          [3, 4],
        );
        return new Credential(new AssertionResponse()) as any;
      },
      async create() {
        throw new Error("unexpected registration");
      },
    });
    assert.equal(calls.length, 2);
    assert.deepEqual(calls[1].body, {
      ceremony_id: "12".repeat(32),
      credential: {
        id: "credential",
        rawId: "BQY",
        type: "public-key",
        extensions: {},
        response: {
          authenticatorData: "Bwg",
          clientDataJSON: "CQo",
          signature: "Cww",
          userHandle: null,
        },
      },
    });
  } finally {
    restore();
  }
});

test("passkey registration decodes the user and returns the server record", async () => {
  const restore = globals();
  let finish: unknown;
  const fetcher = async (input: RequestInfo | URL, init?: RequestInit) => {
    const path = input.toString();
    if (path.endsWith("/start"))
      return Response.json({
        ceremony_id: "34".repeat(32),
        public_key: {
          publicKey: {
            challenge: "AQI",
            user: { id: "AwQ", name: "token", displayName: "jj-store" },
            rp: { id: "jj.ju.ma", name: "jj-store" },
            pubKeyCredParams: [{ type: "public-key", alg: -7 }],
            excludeCredentials: [{ type: "public-key", id: "BQY" }],
          },
        },
      });
    finish = JSON.parse(init!.body!.toString());
    return Response.json({
      id: "56".repeat(32),
      label: "MacBook Touch ID",
      created_at: 1,
    });
  };
  try {
    const result = await registerPasskey(
      "MacBook Touch ID",
      fetcher as typeof fetch,
      {
        async create(options) {
          const publicKey =
            options?.publicKey as PublicKeyCredentialCreationOptions;
          assert.deepEqual([...new Uint8Array(publicKey.challenge)], [1, 2]);
          assert.deepEqual([...new Uint8Array(publicKey.user.id)], [3, 4]);
          assert.deepEqual(
            [...new Uint8Array(publicKey.excludeCredentials![0].id)],
            [5, 6],
          );
          return new Credential(new AttestationResponse()) as any;
        },
        async get() {
          throw new Error("unexpected authentication");
        },
      },
    );
    assert.equal(result.label, "MacBook Touch ID");
    assert.deepEqual(finish, {
      ceremony_id: "34".repeat(32),
      credential: {
        id: "credential",
        rawId: "BQY",
        type: "public-key",
        extensions: {},
        response: {
          attestationObject: "DQ4",
          clientDataJSON: "DxA",
          transports: ["internal"],
        },
      },
    });
  } finally {
    restore();
  }
});
