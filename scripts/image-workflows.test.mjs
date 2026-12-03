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
  assert.match(
    dockerfile,
    /^FROM debian:bookworm-slim@sha256:[a-f0-9]{64} AS runtime-libs$/m,
  );
  assert.match(
    dockerfile,
    /^FROM gcr\.io\/distroless\/cc-debian12:nonroot@sha256:[a-f0-9]{64}$/m,
  );
  const install = dockerfile.indexOf("libdbus-1-3");
  const nonroot = dockerfile.indexOf("USER 65532:65532");
  assert.ok(install >= 0 && install < nonroot);
  assert.match(dockerfile, /COPY --from=runtime-libs \/runtime-libs\/ \//);
});

test("server images carry the paired first-party agent runtime", () => {
  const dockerfile = readFileSync("Dockerfile", "utf8");
  assert.match(dockerfile, /payload\/jj-store-jj/);
  assert.match(dockerfile, /payload\/lapis-acp/);
  assert.match(
    dockerfile,
    /JJ_STORE_AGENT_JJ_EXECUTABLE=\/usr\/local\/bin\/jj-store-jj/,
  );
  assert.match(
    dockerfile,
    /JJ_STORE_ACP_EXECUTABLE=\/usr\/local\/bin\/lapis-acp/,
  );
  for (const path of [
    ".github/workflows/publish-main-image.yml",
    ".github/workflows/publish-release.yml",
  ]) {
    const workflow = readFileSync(path, "utf8");
    assert.match(workflow, /cp .*jj-store-jj \.release\/image\/jj-store-jj/);
    assert.match(workflow, /cp .*lapis-acp \.release\/image\/lapis-acp/);
  }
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
  assert.match(acceptance, /f"type=volume,src=\{volume\},dst=\/data"/);
  assert.match(acceptance, /Path\('\/state\/jj-store\/server\.toml'\)/);
  assert.match(acceptance, /run\(first, True\)/);
  assert.match(acceptance, /run\(second, False\)/);
});
