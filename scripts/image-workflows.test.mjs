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
