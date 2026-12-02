import {
  historyId,
  validateHistoryPage,
  mergeHistorySources,
  validateHistoryReceipt,
  retainedHistoryRequest,
  definiteHistoryRefusal,
  type HistoryEntry,
  type HistoryHarness,
  type HistoryImportCommand,
  type HistoryImportPort,
  type HistoryImportStatus,
  type HistorySource,
} from "./history-import.js";

export function createHistoryImport(port: HistoryImportPort) {
  let enabled = $state<boolean | null>(null);
  let harness = $state<HistoryHarness>("codex");
  let sources = $state<HistorySource[]>([]);
  let cursor = $state<string | null>(null);
  let limited = $state(false);
  let listing = $state(false);
  let saving = $state(false);
  let inspecting = $state(false);
  let selected = $state<HistorySource | null>(null);
  let entries = $state<HistoryEntry[]>([]);
  let reading = $state(false);
  let ready = $state(false);
  let issue = $state<{ key: string; message: string } | null>(null);
  let pending = $state<HistoryImportCommand | null>(null);
  let result = $state<HistoryImportStatus | null>(null);
  let lifecycle: AbortController | undefined;
  let listRead: AbortController | undefined;
  let previewRead: AbortController | undefined;
  let preview: string | undefined;
  let uncertain = false;
  const seenCursors = new Set<string>();

  function abortPreview() {
    const previous = preview;
    preview = undefined;
    previewRead?.abort();
    previewRead = undefined;
    if (previous && pending?.preview !== previous)
      void port.cancel(previous).catch(() => {});
    reading = false;
    ready = false;
    entries = [];
  }

  function close() {
    lifecycle?.abort();
    listRead?.abort();
    lifecycle = undefined;
    listRead = undefined;
    listing = false;
    inspecting = false;
    abortPreview();
    selected = null;
  }

  async function open() {
    close();
    const owner = (lifecycle = new AbortController());
    enabled = null;
    issue = null;
    try {
      const settings = await port.settings(owner.signal);
      if (!owner.signal.aborted) {
        enabled = settings.enabled;
        if (enabled) await list(harness);
      }
    } catch {
      if (!owner.signal.aborted)
        issue = {
          key: "settings",
          message: "Local history settings could not be loaded.",
        };
    }
  }

  async function setEnabled(next: boolean) {
    const owner = lifecycle;
    if (!owner || saving) return;
    saving = true;
    try {
      const settings = await port.setEnabled(next);
      if (owner.signal.aborted) return;
      enabled = settings.enabled;
      issue = null;
      if (enabled) await list(harness);
      else {
        listRead?.abort();
        abortPreview();
        sources = [];
        selected = null;
      }
    } catch {
      if (!owner.signal.aborted)
        issue = {
          key: "settings-save",
          message: "Local history settings could not be saved.",
        };
    } finally {
      saving = false;
    }
  }

  async function list(which: HistoryHarness, more = false) {
    if (!lifecycle || !enabled || (more && (!cursor || listing))) return;
    listRead?.abort();
    const owner = (listRead = new AbortController());
    if (!more) {
      harness = which;
      sources = [];
      cursor = null;
      limited = false;
      seenCursors.clear();
      selected = null;
      abortPreview();
    }
    listing = true;
    try {
      const page = await port.sources(which, cursor, owner.signal);
      if (owner.signal.aborted) return;
      sources = mergeHistorySources(sources, page, seenCursors);
      cursor = page.next;
      if (cursor) seenCursors.add(cursor);
      limited = page.limited;
      if (issue?.key === "sources") issue = null;
    } catch {
      if (!owner.signal.aborted)
        issue = {
          key: "sources",
          message: "Sessions could not be listed. Refresh to try again.",
        };
    } finally {
      if (!owner.signal.aborted) listing = false;
    }
  }

  async function read(source: HistorySource) {
    if (!lifecycle || !enabled || pending || saving) return;
    abortPreview();
    const owner = (previewRead = new AbortController());
    selected = source;
    reading = true;
    issue = null;
    try {
      const opened = await port.start(source.selector);
      if (!historyId(opened.preview)) throw new Error("Invalid preview");
      if (owner.signal.aborted) {
        void port.cancel(opened.preview).catch(() => {});
        return;
      }
      preview = opened.preview;
      for (let offset = 0; ;) {
        const page = await port.page(opened.preview, offset, owner.signal);
        if (owner.signal.aborted) return;
        validateHistoryPage(page, opened.preview, source.repository, offset);
        entries = [...entries, ...page.entries];
        if (page.next !== null) {
          offset = page.next;
        } else if (page.reading) {
          await new Promise<void>((resolve) => setTimeout(resolve, 250));
          if (owner.signal.aborted) return;
        } else {
          ready = page.ready_to_import;
          break;
        }
      }
    } catch {
      if (!owner.signal.aborted) {
        abortPreview();
        issue = {
          key: "preview",
          message:
            "This session changed or could not be verified. Reload the preview to try again.",
        };
      }
    } finally {
      if (previewRead === owner) reading = false;
    }
  }

  function receive(status: HistoryImportStatus, id: string) {
    validateHistoryReceipt(status, id);
    result = status;
    issue = null;
    if (pending?.request_id === id && status.phase !== "accepted") {
      pending = null;
      uncertain = false;
    }
  }

  async function inspect(id: string) {
    const owner = lifecycle;
    if (!owner || inspecting || !historyId(id)) return;
    inspecting = true;
    try {
      const value = await port.inspect(id, owner.signal);
      if (!owner.signal.aborted) {
        receive(value, id);
        if (!pending && value.phase === "accepted") {
          pending = { request_id: id, preview: null };
          uncertain = true;
        }
      }
    } catch {
      if (!owner.signal.aborted)
        issue = {
          key: "receipt",
          message:
            "The request could not be confirmed. Keep its original request ID.",
        };
    } finally {
      if (!owner.signal.aborted) inspecting = false;
    }
  }

  async function submit(retained?: string) {
    if (!pending && retained)
      pending = retainedHistoryRequest(result, retained);
    if (saving || (!pending && (!preview || !ready))) return;
    pending ??= {
      request_id: crypto.randomUUID().replaceAll("-", ""),
      preview: preview!,
    };
    const command = pending;
    saving = true;
    try {
      receive(await port.submit(command), command.request_id);
      ready = false;
    } catch (error) {
      if (!uncertain && definiteHistoryRefusal(error)) {
        pending = null;
        abortPreview();
        issue = {
          key: command.request_id,
          message:
            "The session could not be accepted for import. Reload the preview and check access.",
        };
        return;
      }
      uncertain = true;
      issue = {
        key: command.request_id,
        message:
          "The import outcome is unconfirmed. Inspect or retry the original request.",
      };
    } finally {
      saving = false;
    }
  }

  return {
    get enabled() {
      return enabled;
    },
    get harness() {
      return harness;
    },
    get sources() {
      return sources;
    },
    get more() {
      return cursor !== null;
    },
    get limited() {
      return limited;
    },
    get listing() {
      return listing;
    },
    get saving() {
      return saving;
    },
    get inspecting() {
      return inspecting;
    },
    get selected() {
      return selected;
    },
    get entries() {
      return entries;
    },
    get reading() {
      return reading;
    },
    get ready() {
      return ready;
    },
    get issue() {
      return issue;
    },
    get pending() {
      return pending;
    },
    get result() {
      return result;
    },
    open,
    close,
    setEnabled,
    list,
    read,
    inspect,
    submit,
  };
}
export type HistoryImport = ReturnType<typeof createHistoryImport>;
