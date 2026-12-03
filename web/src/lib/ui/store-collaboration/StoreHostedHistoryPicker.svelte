<script lang="ts">
  import { onDestroy } from "svelte";
  import { Button } from "@lapismd/design-core/shadcn/button";
  import {
    historyDirectoryPicker,
    historyFiles,
    historyFolder,
    type LocalHistoryFile,
  } from "../../controller/hosted-history.js";
  import {
    historyHarnesses,
    type HistoryHarness,
  } from "../../controller/history-import.js";

  let {
    harness = $bindable(),
    selected = $bindable(),
    files,
    disabled,
    onFiles,
    onSelectionChange,
  }: {
    harness: HistoryHarness;
    selected: number;
    files: readonly LocalHistoryFile[];
    disabled: boolean;
    onFiles(files: LocalHistoryFile[]): void;
    onSelectionChange(): void;
  } = $props();

  let directoryInput = $state<HTMLInputElement>();
  let fileInput = $state<HTMLInputElement>();
  let disposed = false;
  onDestroy(() => {
    disposed = true;
  });

  async function chooseFolder() {
    const picker = historyDirectoryPicker();
    if (!picker) {
      directoryInput?.click();
      return;
    }
    try {
      const candidates = await historyFolder(picker);
      if (!disposed) onFiles(candidates);
    } catch (error) {
      if (
        disposed ||
        (error instanceof DOMException && error.name === "AbortError")
      )
        return;
      directoryInput?.click();
    }
  }
</script>

<label class="grid gap-1">
  Source format
  <select
    bind:value={harness}
    {disabled}
    onchange={onSelectionChange}
    class="rounded-md border bg-background p-2"
  >
    {#each historyHarnesses as [value, label] (value)}
      <option {value}>{label}</option>
    {/each}
  </select>
</label>
{#if harness === "open_code"}
  <p>
    Use <code>jj agent history export-opencode</code> to create a single-session JSONL
    file.
  </p>
{/if}
<input
  hidden
  type="file"
  accept=".jsonl"
  bind:this={fileInput}
  onchange={(event) => onFiles(historyFiles(event.currentTarget.files))}
/>
<input
  hidden
  type="file"
  webkitdirectory
  multiple
  bind:this={directoryInput}
  onchange={(event) => onFiles(historyFiles(event.currentTarget.files))}
/>
<div class="flex flex-wrap gap-2">
  <Button variant="outline" {disabled} onclick={() => fileInput?.click()}
    >Choose file</Button
  >
  <Button variant="outline" {disabled} onclick={chooseFolder}
    >Choose folder</Button
  >
</div>
{#if files.length}
  <label class="grid gap-1">
    Transcript file
    <select
      bind:value={selected}
      {disabled}
      onchange={onSelectionChange}
      class="min-w-0 rounded-md border bg-background p-2"
    >
      <option value={-1}>Select a file</option>
      {#each files as file, index (file)}
        <option value={index}>{file.name}</option>
      {/each}
    </select>
  </label>
{/if}
