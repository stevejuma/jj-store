import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

export const releaseRepository = "https://github.com/stevejuma/jj-store";

export const nativeReleaseTargets = [
  "x86_64-unknown-linux-gnu",
  "aarch64-unknown-linux-gnu",
  "aarch64-apple-darwin",
  "x86_64-apple-darwin",
];

export function nativeReleaseAssetNames(selectedVersion) {
  return nativeReleaseTargets.flatMap((target) => {
    const executable = `jj-store-${selectedVersion}-${target}`;
    return [executable, `${executable}.tar.gz`];
  });
}

export function releaseNotes(changelog, data = metadata()) {
  const tag = `v${data.version}`;
  const download = `${releaseRepository}/releases/download/${tag}`;
  const labels = new Map([
    ["x86_64-unknown-linux-gnu", "Linux x86-64"],
    ["aarch64-unknown-linux-gnu", "Linux ARM64"],
    ["aarch64-apple-darwin", "macOS Apple Silicon"],
    ["x86_64-apple-darwin", "macOS Intel"],
  ]);
  const native = nativeReleaseTargets.map((target) => {
    const executable = `jj-store-${data.version}-${target}`;
    return `- ${labels.get(target)}: [bundled CLI/server](${download}/${executable}.tar.gz) · [standalone server](${download}/${executable})`;
  });
  const packages = publishablePackages(data).map(
    ({ name }) =>
      `- [${name} ${data.version}](https://crates.io/crates/${name}/${data.version}) · [download .crate](https://crates.io/api/v1/crates/${name}/${data.version}/download)`,
  );
  return `${changelog.trim()}\n\n## Native downloads\n\n${native.join("\n")}\n\n## Container image\n\n\`docker pull ghcr.io/stevejuma/jj-store:${tag}\`\n\n## Rust packages\n\n${packages.join("\n")}\n`;
}

export function metadata(root = ".") {
  return JSON.parse(
    execFileSync(
      "python3",
      [
        "-c",
        `
import tomllib,json,sys
from pathlib import Path
r=Path(sys.argv[1]); w=tomllib.loads((r/'Cargo.toml').read_text())
items=[]
for rel in w['workspace']['members']+['runtime/embedded-rustfs']:
 d=tomllib.loads((r/rel/'Cargo.toml').read_text()); p=d['package']
 deps=[]
 for name,value in d.get('dependencies',{}).items():
  if isinstance(value,dict) and value.get('workspace'):
   v=w['workspace']['dependencies'].get(name,{})
   if isinstance(v,dict) and 'path' in v: deps.append(v.get('package',name))
 items.append(dict(name=p['name'],path=rel,version=w['workspace']['package']['version'] if isinstance(p['version'],dict) else p['version'],dependencies=deps,publish=p.get('publish', True) is not False))
print(json.dumps(dict(version=w['workspace']['package']['version'],packages=items)))
`,
        root,
      ],
      { encoding: "utf8" },
    ),
  );
}
export function orderedPackages(data) {
  const pending = new Map(data.packages.map((p) => [p.name, p]));
  const result = [];
  while (pending.size) {
    const ready = [...pending.values()]
      .filter((p) => p.dependencies.every((d) => !pending.has(d)))
      .sort((a, b) => a.name.localeCompare(b.name));
    if (!ready.length) throw Error("publication dependency cycle");
    for (const p of ready) {
      result.push(p);
      pending.delete(p.name);
    }
  }
  return result;
}
export function publishablePackages(data) {
  return orderedPackages({
    ...data,
    packages: data.packages.filter((pkg) => pkg.publish !== false),
  });
}
export function validateVersion(data, packageVersion) {
  if (
    !/^\d+\.\d+\.\d+$/.test(data.version) ||
    data.version !== packageVersion ||
    data.packages.some((p) => p.version !== data.version)
  )
    throw Error("Changesets, Cargo and helper versions must agree");
}
export function version(root = ".") {
  const data = metadata(root);
  validateVersion(
    data,
    JSON.parse(readFileSync(`${root}/package.json`, "utf8")).version,
  );
  return data.version;
}
export function validateTag(tag, selectedVersion) {
  if (tag !== `v${selectedVersion}`)
    throw Error("tag does not match release version");
}
