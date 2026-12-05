import test from "node:test";
import assert from "node:assert/strict";
import { cohortPackages, sourceEdges, workspaceGraph } from "./ci-packages.mjs";
import { impact } from "./ci-plan.mjs";

test("documentation review receipts preserve the actual server change scope", () => {
  const coverage = "docs/maintenance/coverage.json";
  const graph = workspaceGraph();
  const inputs = sourceEdges(graph);
  for (const file of [coverage, "scripts/ci-doc-review-scope.test.mjs"]) {
    const plan = impact([file], false, graph, inputs);
    assert.deepEqual(plan.packages, []);
    assert.deepEqual(plan.backend_packages, []);
    assert.equal(plan.web, false);
    assert.ok(Object.values(plan.selection.domains).every((value) => !value));
  }

  const server = [
    "crates/jj-store-server/src/history_import/hosted.rs",
    "crates/jj-store-cli/src/agent_commands/history.rs",
  ];
  const selected = impact(server, false, graph, inputs);
  const reviewed = impact([...server, coverage], false, graph, inputs);
  assert.deepEqual(reviewed.selection.packages, selected.selection.packages);
  assert.deepEqual(reviewed.selection.domains, selected.selection.domains);
  assert.deepEqual(reviewed.packages, []);
  assert.deepEqual(reviewed.backend_packages, ["jj-store", "jj-store-server"]);
  assert.equal(reviewed.selection.domains.catalog, false);

  for (const plan of [
    impact([coverage], true, graph, inputs),
    impact([coverage, "crates/jj-store-jj/Cargo.toml"], false, graph, inputs),
  ]) {
    assert.deepEqual(plan.packages, cohortPackages(graph, "ordinary"));
    assert.deepEqual(
      [...plan.backend_packages].sort(),
      cohortPackages(graph, "targeted"),
    );
    assert.ok(Object.values(plan.selection.domains).every(Boolean));
  }
});
