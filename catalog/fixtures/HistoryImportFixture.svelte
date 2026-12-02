<script lang="ts">
  import StoreHistoryImport from "../../web/src/lib/ui/store-settings/StoreHistoryImport.svelte";
  import { createHistoryImport } from "../../web/src/lib/controller/history-import.svelte.js";
  import type { HistoryImportPort } from "../../web/src/lib/controller/history-import.js";
  import { untrack } from "svelte";
  let {
    loseResponse = false,
    staleOnce = false,
    narrow = false,
  }: {
    loseResponse?: boolean;
    staleOnce?: boolean;
    narrow?: boolean;
  } = $props();
  const repository = "ab".repeat(16);
  const selector = "ad".repeat(16);
  const preview = "bc".repeat(16);
  const session = "cd".repeat(16);
  let enabled = false;
  let stale = false;
  let accepted: string | null = null;
  const port: HistoryImportPort = {
    async settings() {
      return { enabled };
    },
    async setEnabled(next) {
      enabled = next;
      return { enabled };
    },
    async sources(harness) {
      return {
        sources: [
          {
            repository,
            selector,
            title: `${harness} test session`,
            updated_at_millis: null,
          },
        ],
        next: null,
        limited: false,
      };
    },
    async start() {
      return { preview };
    },
    async page(_, offset) {
      if (staleOnce && !stale) {
        stale = true;
        throw new Error("source changed");
      }
      return {
        preview,
        repository,
        offset,
        next: null,
        entries: [
          { kind: "assistant", text: "The local transcript is ready." },
        ],
        reading: false,
        ready_to_import: true,
      };
    },
    async cancel() {},
    async submit(command) {
      if (loseResponse && !accepted) {
        accepted = command.request_id;
        throw new Error("lost response");
      }
      if (accepted && accepted !== command.request_id)
        throw new Error("request was replaced");
      accepted = command.request_id;
      return {
        request_id: command.request_id,
        repository,
        phase: "completed",
        session,
      };
    },
    async inspect(id) {
      if (id !== accepted) throw new Error("receipt unavailable");
      return { request_id: id, repository, phase: "completed", session };
    },
  };
  const history = untrack(() => createHistoryImport(port));
</script>

<div style:max-width={narrow ? "36rem" : undefined}>
  <StoreHistoryImport {history} repositoryName={() => "Local repository"} />
</div>
