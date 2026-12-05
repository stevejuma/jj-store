import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import {
  orderedPackages,
  publishablePackages,
  validateVersion,
  validateTag,
  metadata,
  nativeReleaseAssetNames,
  nativeReleaseTargets,
  releaseNotes,
} from "./release-metadata.mjs";
import { assertCrateNameAvailableOrOwned } from "./release-registry-client.mjs";
import {
  releaseArchitectureTag,
  shortSource,
  sourceArchitectureTag,
  sourceImageTag,
} from "./image-tags.mjs";
test("publication order resolves internal edges and rejects cycles", () => {
  const packages = [
    { name: "server", dependencies: ["model"] },
    { name: "model", dependencies: [] },
  ];
  assert.deepEqual(
    orderedPackages({ packages }).map((p) => p.name),
    ["model", "server"],
  );
  assert.throws(
    () =>
      orderedPackages({
        packages: [
          { name: "a", dependencies: ["b"] },
          { name: "b", dependencies: ["a"] },
        ],
      }),
    /cycle/,
  );
});
test("release rejects divergent helper, Changesets and tag identities", () => {
  const data = { version: "0.1.0", packages: [{ version: "0.1.1" }] };
  assert.throws(() => validateVersion(data, "0.1.0"), /agree/);
  assert.throws(() => validateTag("v0.2.0", "0.1.0"), /match/);
  validateTag("v0.1.0", "0.1.0");
});
test("native releases expose a bundle and standalone server for every target", () => {
  assert.deepEqual(nativeReleaseTargets, [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
  ]);
  assert.deepEqual(nativeReleaseAssetNames("0.1.0"), [
    "jj-store-0.1.0-x86_64-unknown-linux-gnu",
    "jj-store-0.1.0-x86_64-unknown-linux-gnu.tar.gz",
    "jj-store-0.1.0-aarch64-unknown-linux-gnu",
    "jj-store-0.1.0-aarch64-unknown-linux-gnu.tar.gz",
    "jj-store-0.1.0-aarch64-apple-darwin",
    "jj-store-0.1.0-aarch64-apple-darwin.tar.gz",
    "jj-store-0.1.0-x86_64-apple-darwin",
    "jj-store-0.1.0-x86_64-apple-darwin.tar.gz",
  ]);
  assert.match(
    readFileSync("scripts/release-archive.mjs", "utf8"),
    /cpSync\(`target\/\$\{target\}\/release\/jj-store`, join\("dist", name\)\)/,
  );
  assert.match(
    readFileSync("scripts/release-finalize.mjs", "utf8"),
    /expected four native bundles and four server executables/,
  );
});
test("main images use bounded source and architecture tags", () => {
  const source = "0123456789abcdef0123456789abcdef01234567";
  assert.equal(shortSource(source), "0123456789ab");
  assert.equal(sourceImageTag(source), "sha-0123456789ab");
  assert.equal(
    sourceArchitectureTag(source, "arm64"),
    "sha-0123456789ab-arm64",
  );
  assert.equal(
    releaseArchitectureTag(source, "amd64"),
    "release-sha-0123456789ab-amd64",
  );
  assert.throws(() => sourceImageTag("0123456"), /invalid/);
  assert.throws(() => sourceArchitectureTag(source, "ppc64"), /unsupported/);
});
test("container images retain the paired embedded RustFS runtime", () => {
  const dockerfile = readFileSync("Dockerfile", "utf8");
  assert.match(
    dockerfile,
    /COPY --from=qualified-payload \/payload\/jj-store-rustfs \/usr\/local\/bin\/jj-store-rustfs/,
  );
  assert.match(dockerfile, /EXPOSE 8080/);
  assert.match(dockerfile, /CMD \["serve-hosted"\]/);
  assert.match(
    dockerfile,
    /HEALTHCHECK --interval=10s --timeout=5s --start-period=120s --retries=6/,
  );
  assert.match(
    dockerfile,
    /CMD \["\/usr\/local\/bin\/jj-store", "healthcheck", "--config", "\/data\/jj-store\/server\.toml"\]/,
  );
  assert.match(
    dockerfile,
    /COPY --from=qualified-payload \/payload\/jj-store-jj \/usr\/local\/bin\/jj-store-jj/,
  );
  assert.match(
    dockerfile,
    /COPY --from=qualified-payload \/payload\/lapis-acp \/usr\/local\/bin\/lapis-acp/,
  );
  assert.match(
    dockerfile,
    /JJ_STORE_ACP_EXECUTABLE=\/usr\/local\/bin\/lapis-acp/,
  );
  assert.match(
    dockerfile,
    /JJ_STORE_AGENT_JJ_EXECUTABLE=\/usr\/local\/bin\/jj-store-jj/,
  );
  for (const path of [
    ".github/workflows/publish-main-image.yml",
    ".github/workflows/publish-release.yml",
  ])
    assert.match(
      readFileSync(path, "utf8"),
      /cp .*jj-store-rustfs \.release\/image\/jj-store-rustfs/,
    );
  for (const path of [
    ".github/workflows/publish-main-image.yml",
    ".github/workflows/publish-release.yml",
  ]) {
    const source = readFileSync(path, "utf8");
    assert.match(source, /cp .*jj-store-jj \.release\/image\/jj-store-jj/);
    assert.match(source, /cp .*lapis-acp \.release\/image\/lapis-acp/);
  }
});
test("all public package versions have an acyclic coordinated graph", () => {
  const data = metadata();
  const graph = JSON.parse(
    execFileSync(
      "cargo",
      [
        "metadata",
        "--locked",
        "--offline",
        "--no-deps",
        "--format-version",
        "1",
      ],
      { encoding: "utf8" },
    ),
  );
  const members = new Set(graph.workspace_members);
  const expected = graph.packages
    .filter((pkg) => members.has(pkg.id))
    .map((pkg) => pkg.name);
  expected.push("jj-store-embedded-rustfs");
  assert.deepEqual(
    data.packages.map((pkg) => pkg.name).sort(),
    expected.sort(),
  );
  assert.ok(data.packages.some((p) => p.name === "jj-forge"));
  const order = new Map(
    orderedPackages(data).map((pkg, index) => [pkg.name, index]),
  );
  const external = {
    "jj-store-capture": ["lapis-agent-redaction", "lapis-ai-capture"],
    "jj-store-conversations": ["lapis-agent-redaction"],
    "jj-store-server": ["lapis-ai-runtime", "lapis-ai-config"],
  };
  for (const pkg of data.packages)
    for (const dependency of pkg.dependencies) {
      if (!order.has(dependency))
        assert.ok(
          external[pkg.name]?.includes(dependency),
          `unmodelled external dependency ${dependency}`,
        );
      else
        assert.ok(
          order.get(dependency) < order.get(pkg.name),
          `${dependency} before ${pkg.name}`,
        );
    }
  validateVersion(data, data.version);
  const published = publishablePackages(data).map((pkg) => pkg.name);
  for (const name of [
    "jj-history-service",
    "jj-vault",
    "tauri-plugin-jj-store",
    "jj-store-embedded-rustfs",
  ])
    assert.equal(published.includes(name), false, name);
  assert.ok(published.includes("jj-store"));
  assert.ok(published.includes("jj-store-model"));
});
test("coordinated release uses repository-owned Cargo package names", () => {
  const published = publishablePackages(metadata()).map((pkg) => pkg.name);
  assert.ok(published.includes("jj-store-work"));
  assert.equal(published.includes("jj-work"), false);
});
test("GitHub release notes link native downloads and every Cargo package", () => {
  for (const version of new Set([
    metadata().version,
    "0.2.0",
    "0.3.0",
    "1.2.3",
  ])) {
    const data = { ...metadata(), version };
    const notes = releaseNotes("# Changes", data);
    assert.ok(
      notes.includes(
        `releases/download/v${version}/jj-store-${version}-aarch64-apple-darwin.tar.gz`,
      ),
    );
    assert.ok(
      notes.includes(`docker pull ghcr.io/stevejuma/jj-store:v${version}`),
    );
    for (const { name } of publishablePackages(data)) {
      assert.ok(notes.includes(`https://crates.io/crates/${name}/${version})`));
      assert.ok(
        notes.includes(
          `https://crates.io/api/v1/crates/${name}/${version}/download)`,
        ),
      );
    }
  }
});
test("Cargo publication rejects a package name owned by another repository", async () => {
  const response = (status, repository) => async () => ({
    status,
    ok: status >= 200 && status < 300,
    json: async () => ({ crate: { repository } }),
  });
  await assertCrateNameAvailableOrOwned("new-name", response(404));
  await assertCrateNameAvailableOrOwned(
    "owned-name",
    response(200, "https://github.com/stevejuma/jj-store.git/"),
  );
  await assert.rejects(
    assertCrateNameAvailableOrOwned(
      "taken-name",
      response(200, "https://github.com/other/project"),
    ),
    /belongs to https:\/\/github\.com\/other\/project/,
  );
});
