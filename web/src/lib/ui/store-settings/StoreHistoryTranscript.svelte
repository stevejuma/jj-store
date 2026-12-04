<script lang="ts">
  import type { HistoryEntry } from "../../controller/history-import.js";
  import CommunityMarkdownContent from "../community-markdown-content/CommunityMarkdownContent.svelte";
  let {
    entries,
    reading,
    plain = false,
  }: {
    entries: readonly HistoryEntry[];
    reading: boolean;
    plain?: boolean;
  } = $props();
  const roles = {
    user: "You",
    assistant: "Assistant",
    tool: "Tool evidence",
    omission: "Omitted",
  };
</script>

<ol aria-label="Transcript entries" aria-busy={reading}>
  {#each entries as entry, index (index)}
    <li>
      <strong>{roles[entry.kind]}</strong>
      {#if !plain && (entry.kind === "user" || entry.kind === "assistant")}
        <CommunityMarkdownContent content={entry.text} fullWidth />
      {:else}
        <p>{entry.text}</p>
      {/if}
    </li>
  {/each}
</ol>

<style>
  ol {
    display: grid;
    gap: 0.75rem;
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 0.75rem;
    min-width: 0;
  }
  p {
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
