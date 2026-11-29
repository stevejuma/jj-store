import { releaseRepository } from "./release-metadata.mjs";

const headers = {
  "User-Agent": "jj-store release verification (github.com/stevejuma/jj-store)",
};
const normalize = (value) =>
  value?.replace(/\/$/, "").replace(/\.git$/, "") ?? null;

export async function assertCrateNameAvailableOrOwned(name, request = fetch) {
  const response = await request(`https://crates.io/api/v1/crates/${name}`, {
    headers,
  });
  if (response.status === 404) return;
  if (!response.ok)
    throw Error(`registry package metadata ${name}: HTTP ${response.status}`);
  const info = await response.json();
  const repository = normalize(info.crate?.repository);
  if (repository !== releaseRepository)
    throw Error(
      `crates.io package name ${name} belongs to ${repository ?? "another publisher"}`,
    );
}
