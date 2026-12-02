import type { components, operations } from "../api/generated.js";
import { ApiError } from "../api/api-error.js";
import type { LocalClient } from "../api/local-client.js";

export type HistoryHarness =
  operations["local_capture_history_sources"]["parameters"]["query"]["harness"];
export const historyHarnesses = [
  ["codex", "Codex"],
  ["cursor", "Cursor"],
  ["open_code", "OpenCode"],
] as const satisfies readonly [HistoryHarness, string][];

export type HistorySource = components["schemas"]["HistorySource"];
export type HistorySourcePage = components["schemas"]["HistorySourcePage"];
export type HistoryEntry = components["schemas"]["HistoryEntry"];
export type HistoryPreviewPage = components["schemas"]["HistoryPreviewPage"];
export type HistoryImportStatus = components["schemas"]["HistoryImportStatus"];
export type HistoryImportCommand =
  operations["local_capture_history_submit"]["requestBody"]["content"]["application/json"];
export interface HistoryImportPort {
  settings(signal: AbortSignal): Promise<{ enabled: boolean }>;
  setEnabled(enabled: boolean): Promise<{ enabled: boolean }>;
  sources(
    harness: HistoryHarness,
    cursor: string | null,
    signal: AbortSignal,
  ): Promise<HistorySourcePage>;
  start(source: string): Promise<{ preview: string }>;
  page(
    preview: string,
    offset: number,
    signal: AbortSignal,
  ): Promise<HistoryPreviewPage>;
  cancel(preview: string): Promise<unknown>;
  submit(command: HistoryImportCommand): Promise<HistoryImportStatus>;
  inspect(request: string, signal: AbortSignal): Promise<HistoryImportStatus>;
}
export const historyId = (value: string) =>
  /^[0-9a-f]{32}$/.test(value) && /[1-9a-f]/.test(value);

export function historyImportPort(client: LocalClient): HistoryImportPort {
  const path = "capture/history";
  return {
    settings: (signal) => client.request(`${path}/settings`, undefined, signal),
    setEnabled: (enabled) => client.request(`${path}/settings`, { enabled }),
    sources: (harness, cursor, signal) =>
      client.request(
        `${path}/sources?${new URLSearchParams({ harness, ...(cursor ? { cursor } : {}) })}`,
        undefined,
        signal,
      ),
    start: (source) => client.request(`${path}/preview`, { source }),
    page: (preview, offset, signal) =>
      client.request(
        `${path}/preview?${new URLSearchParams({ preview, offset: String(offset) })}`,
        undefined,
        signal,
      ),
    cancel: (preview) => client.request(`${path}/preview/cancel`, { preview }),
    submit: (command) => client.request(`${path}/imports`, command),
    inspect: (id, signal) =>
      client.request(
        `${path}/imports?request_id=${encodeURIComponent(id)}`,
        undefined,
        signal,
      ),
  };
}

export function validateHistoryPage(
  page: HistoryPreviewPage,
  preview: string,
  repository: string,
  offset: number,
) {
  if (
    page.preview !== preview ||
    page.repository !== repository ||
    page.offset !== offset ||
    !Array.isArray(page.entries) ||
    offset + page.entries.length > 256 ||
    page.entries.length > 64 ||
    page.entries.some(
      (entry) =>
        !["user", "assistant", "tool", "omission"].includes(entry.kind) ||
        typeof entry.text !== "string" ||
        entry.text.length > 65536,
    ) ||
    (page.next !== null &&
      (page.next <= offset || page.next !== offset + page.entries.length)) ||
    (page.ready_to_import && (page.next !== null || page.reading))
  ) {
    throw new Error("The preview response could not be verified.");
  }
}

export function validateHistoryReceipt(
  status: HistoryImportStatus,
  id: string,
) {
  if (
    status.request_id !== id ||
    !historyId(status.repository) ||
    (status.phase === "completed" &&
      (!status.session || !historyId(status.session))) ||
    !["accepted", "withheld", "completed"].includes(status.phase)
  ) {
    throw new Error("Invalid history receipt");
  }
}
export function definiteHistoryRefusal(error: unknown) {
  return (
    error instanceof ApiError &&
    [
      "capture_source_selection_changed",
      "capture_disabled",
      "capture_management_denied",
      "capture_control_capacity",
    ].includes(error.code)
  );
}

export function mergeHistorySources(
  current: HistorySource[],
  page: HistorySourcePage,
  seen: ReadonlySet<string>,
) {
  if (
    page.sources.length > 128 ||
    page.sources.some(
      (source) => !historyId(source.selector) || !historyId(source.repository),
    ) ||
    (page.next && (!historyId(page.next) || seen.has(page.next)))
  )
    throw new Error("Invalid history sources");
  const bySelector = new Map(current.map((row) => [row.selector, row]));
  for (const row of page.sources) bySelector.set(row.selector, row);
  return [...bySelector.values()];
}

export function retainedHistoryRequest(
  status: HistoryImportStatus | null,
  request: string,
): HistoryImportCommand | null {
  return status?.phase === "withheld" && status.request_id === request
    ? { request_id: request, preview: null }
    : null;
}
