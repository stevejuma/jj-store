import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";

import { parse as parseYaml } from "yaml";

test("local candidates stay loadable while registry images retain attestations", () => {
  for (const [path, jobName] of [
    [".github/workflows/publish-main-image.yml", "architecture"],
    [".github/workflows/publish-release.yml", "image"],
  ]) {
    const steps = parseYaml(readFileSync(path, "utf8")).jobs[jobName].steps;
    const candidate = steps.find((step) => step.with?.load === true);
    const published = steps.find((step) => step.with?.push === true);
    assert.equal(
      candidate.with.provenance,
      false,
      `${path} candidate provenance`,
    );
    assert.equal(candidate.with.sbom, false, `${path} candidate SBOM`);
    assert.equal(published.with.provenance, "mode=max", `${path} provenance`);
    assert.equal(published.with.sbom, true, `${path} SBOM`);
  }
});

test("development scans are advisory while release scans remain blocking", () => {
  const mainSteps = parseYaml(
    readFileSync(".github/workflows/publish-main-image.yml", "utf8"),
  ).jobs.architecture.steps;
  const releaseSteps = parseYaml(
    readFileSync(".github/workflows/publish-release.yml", "utf8"),
  ).jobs.image.steps;
  const scan = (steps) =>
    steps.find((step) => step.uses?.startsWith("aquasecurity/trivy-action@"));
  const mainScan = scan(mainSteps);
  const releaseScan = scan(releaseSteps);
  assert.equal(mainScan.with["exit-code"], "1");
  assert.equal(mainScan["continue-on-error"], true);
  assert.equal(releaseScan.with["exit-code"], "1");
  assert.equal(releaseScan["continue-on-error"], undefined);
});

test("main image installs protoc before the embedded runtime build", () => {
  const steps = parseYaml(
    readFileSync(".github/workflows/publish-main-image.yml", "utf8"),
  ).jobs.architecture.steps;
  const install = steps.findIndex(
    (step) =>
      step.uses?.startsWith("taiki-e/install-action@") &&
      step.with?.tool === "protoc@3.36.2",
  );
  const report = steps.findIndex((step) => step.run === "protoc --version");
  const build = steps.findIndex((step) =>
    step.run?.includes("runtime/embedded-rustfs/Cargo.toml"),
  );
  assert.ok(install >= 0 && install < report && report < build);
});

test("server container installs its runtime D-Bus library before dropping privileges", () => {
  const dockerfile = readFileSync("Dockerfile", "utf8");
  assert.match(dockerfile, /^FROM debian:12-slim@sha256:[a-f0-9]{64}$/m);
  const install = dockerfile.indexOf("libdbus-1-3");
  const nonroot = dockerfile.indexOf("USER 65532:65532");
  assert.ok(install >= 0 && install < nonroot);
  assert.match(dockerfile, /rm -rf \/var\/lib\/apt\/lists\/\*/);
});

test("server container leaves the registry state directory for explicit initialization", () => {
  const dockerfile = readFileSync("Dockerfile", "utf8");
  assert.doesNotMatch(
    dockerfile,
    /^WORKDIR\s+\/var\/lib\/jj-store(?:\/|\s*$)/mu,
  );
});

test("container acceptance initializes an absent registry below the writable volume root", () => {
  const acceptance = readFileSync("scripts/container-acceptance.py", "utf8");
  assert.match(
    acceptance,
    /^registry_state = "\/var\/lib\/jj-store\/registry"$/mu,
  );
  assert.match(acceptance, /"registry", "init", "--state-dir", registry_state/);
  assert.match(
    acceptance,
    /installation = "\{registry_state\}\/installation\.json"/,
  );
  assert.match(
    acceptance,
    /catalog = "\{registry_state\}\/repositories\.json"/,
  );
});
