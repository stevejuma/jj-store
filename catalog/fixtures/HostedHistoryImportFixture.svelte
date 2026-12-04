<script lang="ts">
  import type { HostedHistory } from "../../web/src/lib/controller/hosted-history.js";
  import StoreHostedHistoryImport from "../../web/src/lib/ui/store-collaboration/StoreHostedHistoryImport.svelte";
  import { ApiError } from "../../web/src/lib/api/api-error.js";
  let {
    loseResponse = false,
    expirePreview = false,
  }: { loseResponse?: boolean; expirePreview?: boolean } = $props();
  const repository = "ab".repeat(16);
  const preview = "ad".repeat(16);
  const session = "bc".repeat(16);
  let uploaded = $state("");
  let accepted: string | undefined;
  let opened = $state("");
  let open = $state(true);
  const port: HostedHistory = {
    repository,
    async capability() {
      return { max_source_bytes: 1024 };
    },
    async preview(harness, file) {
      if (harness !== "cursor" || file.name !== "chosen.jsonl") {
        throw new Error("Unexpected source");
      }
      uploaded = file.name;
      return {
        preview,
        entries: [{ kind: "assistant", text: "Sanitized transcript" }],
      };
    },
    async cancel() {},
    async confirm(command) {
      if (expirePreview) throw new ApiError("hosted_history_not_known");
      if (
        command.preview !== preview ||
        (accepted && accepted !== command.request_id)
      ) {
        throw new Error("Changed request");
      }
      if (loseResponse && !accepted) {
        accepted = command.request_id;
        throw new Error("Lost response");
      }
      accepted = command.request_id;
      return { repository, request_id: accepted, phase: "completed", session };
    },
    async status(request_id) {
      if (accepted !== request_id) throw new Error("Unknown request");
      return { repository, request_id, phase: "completed", session };
    },
  };
</script>

<span data-testid="uploaded-file" hidden>{uploaded}</span>
{#if opened}<p>Opened the imported session.</p>{/if}
{#if open}
  <StoreHostedHistoryImport
    {port}
    maxSourceBytes={1024}
    name="Hosted repository"
    principal={loseResponse ? "loss" : "folder"}
    onClose={() => (open = false)}
    onOpenSession={(id) => {
      opened = id;
      open = false;
    }}
  />
{/if}
