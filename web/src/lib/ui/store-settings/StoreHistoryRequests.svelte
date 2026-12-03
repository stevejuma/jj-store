<script lang="ts">
  import { CopyableValue } from "@lapismd/design-core/workspace/settings";
  import { Input } from "@lapismd/design-core/shadcn/input";
  import { Button } from "@lapismd/design-core/shadcn/button";
  import { historyId } from "../../controller/history-import.js";
  import type { HistoryImport } from "../../controller/history-import.svelte.js";
  let { history }: { history: HistoryImport } = $props();
  const requestId = $props.id();
  let request = $state("");
</script>

{#if history.enabled || history.pending || history.result}
  <div class="history-requests">
    <h3>Import requests</h3>
    {#if history.pending}
      <CopyableValue
        label="Original request ID"
        value={history.pending.request_id}
      />
      <div class="history-actions">
        <Button
          variant="outline"
          disabled={history.saving}
          onclick={() => history.submit()}>Retry original request</Button
        >
        <Button
          variant="outline"
          disabled={history.inspecting}
          onclick={() =>
            history.pending && history.inspect(history.pending.request_id)}
          >Check original request</Button
        >
      </div>
    {/if}
    <form
      class="history-actions"
      onsubmit={(event) => {
        event.preventDefault();
        void history.inspect(request);
      }}
    >
      <label for={requestId + "-request"}>Previous snapshot request ID</label>
      <Input
        id={requestId + "-request"}
        bind:value={request}
        maxlength={32}
        aria-invalid={!!request && !historyId(request)}
      />
      <Button
        type="submit"
        variant="outline"
        disabled={history.inspecting || !historyId(request)}
        >Inspect snapshot request</Button
      >
    </form>
    {#if history.result}
      <p role="status">
        {history.result.phase === "completed"
          ? "Snapshot published"
          : history.result.phase === "withheld"
            ? "Publication withheld"
            : "Accepted · awaiting publication"}
      </p>
      {#if history.result.phase === "withheld"}
        <Button
          variant="outline"
          disabled={history.saving || !!history.pending}
          onclick={() =>
            history.result && history.submit(history.result.request_id)}
        >
          Retry retained request
        </Button>
      {/if}
      {#if history.result.session}
        <a
          class="history-open"
          href={`#/repos/${history.result.repository}/agents?session=${history.result.session}`}
          >Open session</a
        >
      {/if}
    {/if}
  </div>
{/if}

<style>
  .history-requests {
    display: grid;
    gap: 0.75rem;
    border-block-start: 1px solid var(--border);
    padding-block-start: 1rem;
  }
  .history-actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }
  .history-actions :global(input) {
    width: min(100%, 20rem);
  }
  .history-open {
    justify-self: start;
    text-decoration: underline;
  }
</style>
