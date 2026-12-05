import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import test from "node:test";
import YAML from "yaml";
import { intakeFacts } from "./workspace-intake.mjs";
import {
  verifyCatalogTransition,
  verifyImmutablePackages,
} from "./workspace-catalog.mjs";

const fixture = () =>
  JSON.parse(
    gunzipSync(
      readFileSync(
        new URL(
          "../fixtures/jj-store144-registry-intake.json.gz",
          import.meta.url,
        ),
      ),
    ),
  );
const check = (d) => {
  const policy = JSON.parse(d.policyBytes);
  const old = intakeFacts(policy, d.before),
    facts = intakeFacts(policy, d.after);
  verifyImmutablePackages(policy, d.before, d.after, old, facts);
  verifyCatalogTransition(policy, d.before, d.after, old, facts);
};
test("real PR144 registry peer refresh", () => check(fixture()));
for (const [label, mutate] of [
  [
    "direct third-party version change",
    (l) => {
      l.importers["."].devDependencies.yaml.version = "2.9.0";
    },
  ],
  [
    "new first-party importer peer",
    (l) => {
      l.importers["."].devDependencies.yaml.version +=
        "(@lapismd/agent-ui@9.0.0)";
    },
  ],
  [
    "unselected first-party metadata change",
    (l) => {
      l.packages["@lapismd/mira@0.2.0"].resolution.integrity =
        "sha512-" + "a".repeat(86) + "==";
    },
  ],
])
  test(`real candidate rejects ${label}`, () => {
    const d = fixture(),
      l = YAML.parse(d.after["pnpm-lock.yaml"]);
    mutate(l);
    d.after["pnpm-lock.yaml"] = YAML.stringify(l);
    assert.throws(() => check(d));
  });
