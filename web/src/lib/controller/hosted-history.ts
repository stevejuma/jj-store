import type { Client } from "../api/client.js";
import {
  historyId,
  validateHistoryPage,
  validateHistoryReceipt,
  type HistoryEntry,
  type HistoryHarness,
  type HistoryImportCommand,
  type HistoryImportStatus,
  type HistoryPreviewPage,
} from "./history-import.js";

export interface HostedHistory {
  readonly repository: string;
  capability(signal: AbortSignal): Promise<{ max_source_bytes: number }>;
  preview(
    harness: HistoryHarness,
    file: File,
    signal: AbortSignal,
  ): Promise<{ preview: string; entries: HistoryEntry[] }>;
  cancel(preview: string): Promise<unknown>;
  confirm(command: HistoryImportCommand): Promise<HistoryImportStatus>;
  status(id: string): Promise<HistoryImportStatus>;
}

export function hostedHistory(client: Client): HostedHistory {
  const path = "agent/history-imports";
  const check = (result: HistoryImportStatus, id: string) => {
    validateHistoryReceipt(result, id);
    if (result.repository !== client.repository)
      throw new Error("Receipt repository changed");
    return result;
  };
  const cancel = (preview: string) =>
    client.request(`${path}/preview/cancel`, { preview }, { method: "POST" });

  return {
    repository: client.repository,
    capability: (signal) =>
      client.request(`${path}/capability`, {}, { signal }),
    async preview(harness, file, signal) {
      const { preview } = await client.request<{ preview: string }>(
        `${path}/preview`,
        { harness },
        {
          method: "POST",
          headers: { "content-type": "application/octet-stream" },
          body: file,
          signal,
        },
      );
      if (!historyId(preview)) throw new Error("Invalid preview selection");
      const entries: HistoryEntry[] = [];
      const until = Date.now() + 180_000;
      try {
        while (entries.length < 256) {
          const offset = entries.length;
          const page = await client.request<HistoryPreviewPage>(
            `${path}/preview`,
            { preview, offset },
            { signal },
          );
          validateHistoryPage(page, preview, client.repository, offset);
          if (page.reading && offset === 0 && Date.now() < until) {
            await new Promise((resolve) => setTimeout(resolve, 300));
            signal.throwIfAborted();
            continue;
          }
          entries.push(...page.entries);
          if (page.ready_to_import && entries.length)
            return { preview, entries };
          if (page.next === null) break;
        }
        throw new Error("Incomplete preview");
      } catch (error) {
        void cancel(preview).catch(() => {});
        throw error;
      }
    },
    cancel,
    async confirm(command) {
      return check(
        await client.request(
          path,
          {},
          {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify(command),
          },
        ),
        command.request_id,
      );
    },
    async status(request_id) {
      return check(await client.request(path, { request_id }), request_id);
    },
  };
}

export interface LocalHistoryFile {
  name: string;
  read(): Promise<File>;
}

export function historyFiles(files: FileList | null): LocalHistoryFile[] {
  const candidates: LocalHistoryFile[] = [];
  for (let index = 0; files && index < Math.min(files.length, 4096); index++) {
    const file = files.item(index);
    if (file && /\.jsonl$/i.test(file.name)) {
      candidates.push({
        name: file.webkitRelativePath || file.name,
        read: async () => file,
      });
    }
    if (candidates.length === 256) break;
  }
  return candidates;
}

type DirectoryPicker = () => Promise<FileSystemDirectoryHandle>;

export function historyDirectoryPicker(): DirectoryPicker | undefined {
  const source = window as Window & { showDirectoryPicker?: DirectoryPicker };
  return source.showDirectoryPicker?.bind(source);
}

export async function historyFolder(
  pick: DirectoryPicker,
): Promise<LocalHistoryFile[]> {
  const root = await pick();
  const folders = [{ prefix: "", handle: root }];
  const files: LocalHistoryFile[] = [];
  let examined = 0;
  for (const { prefix, handle } of folders) {
    for await (const child of handle.values()) {
      if (++examined > 4096) return files;
      const name = prefix + child.name;
      if (child.kind === "directory") {
        folders.push({
          prefix: name + "/",
          handle: child as FileSystemDirectoryHandle,
        });
      } else if (/\.jsonl$/i.test(child.name)) {
        files.push({
          name,
          read: () => (child as FileSystemFileHandle).getFile(),
        });
        if (files.length === 256) return files;
      }
    }
  }
  return files;
}
