import test from "node:test";
import assert from "node:assert/strict";
import { Client, EventParser, decode, pretty } from "../src/lib/api/client.ts";
import { bootstrap } from "../src/lib/api/bootstrap.ts";
import { repositories } from "../src/lib/api/repositories.ts";
import { layout, displayable } from "../src/lib/graph.ts";

test("native_numbers_remain_exact_and_fractional_values_fail", () => {
  const value = decode(
    '{"position":18446744073709551615,"time":-9223372036854775808,"small":3}',
  ) as Record<string, number | bigint>;
  assert.equal(value.position, 18446744073709551615n);
  assert.equal(value.time, -9223372036854775808n);
  assert.equal(value.small, 3);
  assert.match(pretty(value), /18446744073709551615/);
  assert.throws(() => decode('{"position":1.5}'));
});
test("event_frames_resume_only_after_complete_validated_data", () => {
  const repo = "11".repeat(16),
    epoch = "22".repeat(16);
  const id = `v1:${repo}:${epoch}:18446744073709551615`;
  const data = `{"version":1,"cursor":{"repository":"${repo}","epoch":"${epoch}","position":18446744073709551615},"type":"changed"}`;
  const seen: string[] = [];
  const parser = new EventParser(repo, (_, id) => seen.push(id));
  parser.push(": heartbeat\r\n\r\n");
  parser.push(`id: ${id}\r\nevent: repository-changed\r\ndata: ${data}\r\n`);
  assert.deepEqual(seen, []);
  parser.push("\r\n");
  assert.deepEqual(seen, [id]);
  assert.throws(() =>
    parser.push(
      `id: v1:${repo}:${epoch}:4\nevent: repository-changed\ndata: ${data}\n\n`,
    ),
  );
  assert.throws(() => new EventParser(repo, () => {}).push("x".repeat(131073)));
});
test("credentials_stay_in_headers_and_close_aborts_pending_requests", async () => {
  const repo = "11".repeat(16);
  let signal: AbortSignal | undefined;
  let uri = "";
  let init: RequestInit | undefined;
  const fetcher = async (input: RequestInfo | URL, options?: RequestInit) => {
    uri = String(input);
    init = options;
    signal = options?.signal ?? undefined;
    return new Response('{"version":1}', {
      headers: { "content-type": "application/json" },
    });
  };
  const client = new Client(repo, "test-memory-token", () => {}, fetcher);
  await client.request("snapshot");
  assert.equal(uri, `/v1/repos/${repo}/snapshot`);
  assert.equal(init?.credentials, "omit");
  assert.equal(init?.redirect, "error");
  assert.equal(
    new Headers(init?.headers).get("authorization"),
    "Bearer test-memory-token",
  );
  assert.equal(new Headers(init?.headers).get("x-jj-store-protocol"), "1");
  client.close();
  assert.equal(signal?.aborted, true);
  await assert.rejects(() => client.request("snapshot"), {
    name: "AbortError",
  });
});
test("bootstrap_and_local_clients_use_protocol_binding_without_credentials", async () => {
  const repo = "11".repeat(16);
  const requests: RequestInit[] = [];
  const fetcher: typeof fetch = async (input, init = {}) => {
    requests.push(init);
    const path = String(input);
    return new Response(
      path === "/v1/bootstrap"
        ? JSON.stringify({
            version: 1,
            access_mode: "local_trusted",
            capabilities: {},
            storage: { ready: true },
            backups: [],
          })
        : path.startsWith("/v1/repositories?")
          ? JSON.stringify({
              version: 1,
              generation: 1,
              repositories: [{ id: repo, name: "Local", permission: "admin" }],
            })
          : '{"heads":[]}',
      { headers: { "content-type": "application/json" } },
    );
  };
  const result = await bootstrap(fetcher);
  assert.equal(requests[0]?.credentials, "same-origin");
  assert.equal(result.access_mode, "local_trusted");
  assert.equal((await repositories(null, fetcher))[0]?.name, "Local");
  const client = new Client(repo, null, () => {}, fetcher);
  await client.request("snapshot");
  for (const init of requests) {
    const headers = new Headers(init.headers);
    assert.equal(headers.get("x-jj-store-protocol"), "1");
    assert.equal(headers.has("authorization"), false);
  }
  client.close();
});
test("revocation_closes_the_client_and_calls_its_owner", async () => {
  let denied = 0;
  const client = new Client(
    "11".repeat(16),
    "test-token",
    () => denied++,
    async () => new Response("", { status: 403 }),
  );
  await assert.rejects(() => client.request("snapshot"), /access denied/);
  assert.equal(denied, 1);
  await assert.rejects(() => client.request("snapshot"), {
    name: "AbortError",
  });
});
test("oversized_json_is_rejected_before_rendering", async () => {
  const client = new Client(
    "11".repeat(16),
    "test-token",
    () => {},
    async () =>
      new Response("x".repeat(16 * 1024 * 1024 + 1), {
        headers: { "content-type": "application/json" },
      }),
  );
  await assert.rejects(() => client.request("snapshot"), /response limit/);
  client.close();
});
test("layout_draws_only_declared_edges_and_marks_off_page_targets", () => {
  const result = layout([
    {
      id: "a",
      title: "",
      subtitle: "",
      badges: [],
      edges: [
        { target: "b", indirect: false },
        { target: "missing", indirect: true },
      ],
    },
    { id: "b", title: "", subtitle: "", badges: [], edges: [] },
  ]);
  assert.equal(result.edges.length, 2);
  assert.equal(result.edges[0].dashed, false);
  assert.equal(result.edges[1].dashed, true);
  assert.equal(result.edges[1].to.y, 192);
});

test("empty_file_range_retries_a_bounded_full_read", async () => {
  const repo = "11".repeat(16),
    operation = "22".repeat(64),
    file = "33".repeat(64);
  const ranges: (string | null)[] = [];
  const client = new Client(
    repo,
    "test-token",
    () => {},
    async (_url, options) => {
      ranges.push(new Headers(options?.headers).get("Range"));
      return ranges.length === 1
        ? new Response("", {
            status: 416,
            headers: { "content-range": "bytes */0" },
          })
        : new Response("", {
            headers: {
              "content-type": "application/octet-stream",
              "x-jj-store-operation": operation,
              "x-jj-store-repository": repo,
            },
          });
    },
  );
  assert.deepEqual(
    await client.file(file, operation, new AbortController().signal),
    { text: "", bytes: 0, range: null, hex: "" },
  );
  assert.deepEqual(ranges, ["bytes=0-262143", null]);
  client.close();
});

test("graph_rendering_bounds_nodes_and_edges_before_layout", () => {
  const graph = {
    data: { graph: "operations", nodes: [{ parents: Array(4097).fill("a") }] },
  } as unknown as import("../src/lib/api/client").Graph;
  assert.equal(displayable(graph), false);
  graph.data.nodes = Array(1001).fill({ parents: [] });
  assert.equal(displayable(graph), false);
  graph.data.nodes = [{ parents: [] }] as typeof graph.data.nodes;
  assert.equal(displayable(graph), true);
});
test("reaction_assets_keep_credentials_in_headers_and_admit_only_bounded_rasters", async () => {
  let url = "",
    headers = new Headers();
  const client = new Client(
    "11".repeat(16),
    "fixture-memory-only",
    () => {},
    async (input, init) => {
      url = String(input);
      headers = new Headers(init?.headers);
      return new Response(new Uint8Array([1, 2, 3]), {
        headers: { "content-type": "image/png" },
      });
    },
  );
  const asset = await client.asset("22".repeat(32));
  assert.equal(asset.type, "image/png");
  assert.deepEqual([...asset.bytes], [1, 2, 3]);
  assert.equal(url.includes("fixture-memory-only"), false);
  assert.equal(headers.get("authorization"), "Bearer fixture-memory-only");
  const svg = new Client(
    "11".repeat(16),
    null,
    () => {},
    async () =>
      new Response("<svg/>", { headers: { "content-type": "image/svg+xml" } }),
  );
  await assert.rejects(
    () => svg.asset("22".repeat(32)),
    /unsupported reaction asset media/,
  );
  const huge = new Client(
    "11".repeat(16),
    null,
    () => {},
    async () =>
      new Response(new Uint8Array(2 * 1024 * 1024 + 1), {
        headers: { "content-type": "image/png" },
      }),
  );
  await assert.rejects(() => huge.asset("22".repeat(32)), /response limit/);
  client.close();
  svg.close();
  huge.close();
});
