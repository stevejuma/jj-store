<script lang="ts">
  import { untrack } from "svelte";
  import { Button } from "@lapismd/design-core/shadcn/button";
  import { Skeleton } from "@lapismd/design-core/shadcn/skeleton";
  import DownloadIcon from "@lucide/svelte/icons/download";
  import FolderIcon from "@lucide/svelte/icons/folder-open";
  import ArrowLeftIcon from "@lucide/svelte/icons/arrow-left";
  import RefreshIcon from "@lucide/svelte/icons/refresh-cw";
  import StoreNotice from "../store-notifications/StoreNotice.svelte";
  import StoreSettingsCard from "./StoreSettingsCard.svelte";
  import StoreHistoryTranscript from "./StoreHistoryTranscript.svelte";
  import StoreHistoryRequests from "./StoreHistoryRequests.svelte";
  import StoreSettingsEmpty from "./StoreSettingsEmpty.svelte";
  import {
    historyHarnesses,
    type HistorySource,
  } from "../../controller/history-import.js";
  import type { HistoryImport } from "../../controller/history-import.svelte.js";

  let {
    history,
    repositoryName,
  }: {
    history: HistoryImport;
    repositoryName: (repository: string) => string;
  } = $props();
  let showPreview = $state(false);
  let previewHeading = $state<HTMLElement>();
  let selectedButton: HTMLButtonElement | null = null;
  const browseId = $props.id();
  const groups = $derived.by(() => {
    const grouped = new Map<string, HistorySource[]>();
    for (const source of history.sources) {
      const list = grouped.get(source.repository) ?? [];
      list.push(source);
      grouped.set(source.repository, list);
    }
    return Array.from(grouped, ([repository, sources]) => ({
      repository,
      sources,
    }));
  });
  const formatDate = new Intl.DateTimeFormat(undefined, {
    dateStyle: "medium",
  });

  $effect(() => {
    const owner = history;
    untrack(() => {
      void owner.open();
    });
    return () => owner.close();
  });
</script>

<StoreNotice
  noticeKey={history.issue?.key ?? "history-import"}
  scope="local-history-import"
  title="Local session import"
  message={history.issue?.message}
/>

<StoreSettingsCard
  id={browseId}
  title="Import local sessions"
  Icon={DownloadIcon}
>
  {#if history.enabled === null}
    {#if history.issue}
      <Button variant="outline" onclick={() => history.open()}>Retry</Button>
    {:else}
      <div role="status" aria-label="Loading import settings">
        <Skeleton class="h-8 w-full" />
      </div>
    {/if}
  {:else if !history.enabled}
    <p>
      Browse transcripts on this device and import a snapshot into its verified
      repository.
    </p>
    <Button disabled={history.saving} onclick={() => history.setEnabled(true)}
      >Enable local history import</Button
    >
  {:else}
    <div class="history-actions">
      <Button
        variant="outline"
        disabled={history.listing}
        onclick={() => history.list(history.harness)}
      >
        <RefreshIcon aria-hidden="true" /> Refresh sessions
      </Button>
      <Button
        variant="ghost"
        disabled={history.saving}
        onclick={() => history.setEnabled(false)}
      >
        Turn off local history import
      </Button>
    </div>
    <div class="history-layout">
      <div class="history-columns" class:history-show-preview={showPreview}>
        <div
          class="history-source-list"
          aria-label="Local session sources"
          role="region"
        >
          <div
            class="history-harnesses"
            role="group"
            aria-label="Session harness"
          >
            {#each historyHarnesses as [id, label] (id)}
              <Button
                variant={history.harness === id ? "secondary" : "ghost"}
                size="sm"
                aria-pressed={history.harness === id}
                onclick={() => history.list(id)}
              >
                {label}
              </Button>
            {/each}
          </div>
          {#if history.listing && !groups.length}
            <div role="status" aria-label="Finding sessions">
              <Skeleton class="h-12 w-full" />
            </div>
          {:else if !groups.length}
            <StoreSettingsEmpty
              Icon={FolderIcon}
              title="No verified sessions"
              description="Sessions appear when their original workspace is linked to this installation."
            />
          {:else}
            {#each groups as group (group.repository)}
              <details open={groups.length === 1}>
                <summary>{repositoryName(group.repository)}</summary>
                <ul>
                  {#each group.sources as source (source.selector)}
                    <li>
                      <Button
                        variant={history.selected?.selector === source.selector
                          ? "secondary"
                          : "ghost"}
                        aria-pressed={history.selected?.selector ===
                          source.selector}
                        disabled={!!history.pending || history.saving}
                        onclick={(event) => {
                          selectedButton =
                            event.currentTarget as HTMLButtonElement;
                          showPreview = true;
                          void history.read(source);
                          requestAnimationFrame(() => previewHeading?.focus());
                        }}
                      >
                        <span>{source.title}</span>
                        {#if source.updated_at_millis !== null}
                          <span class="text-muted-foreground"
                            >{formatDate.format(source.updated_at_millis)}</span
                          >
                        {/if}
                      </Button>
                    </li>
                  {/each}
                </ul>
              </details>
            {/each}
          {/if}
          {#if history.more}
            <Button
              variant="outline"
              disabled={history.listing}
              onclick={() => history.list(history.harness, true)}
            >
              More sessions
            </Button>
          {/if}
          {#if history.limited}<p>
              Showing sessions within this scan’s limits.
            </p>{/if}
        </div>

        <div class="history-preview">
          <Button
            class="history-back"
            variant="ghost"
            size="sm"
            onclick={() => {
              showPreview = false;
              requestAnimationFrame(() => selectedButton?.focus());
            }}><ArrowLeftIcon aria-hidden="true" /> Sessions</Button
          >
          <h3 bind:this={previewHeading} tabindex="-1">Transcript preview</h3>
          {#if history.selected}
            <p>
              {repositoryName(history.selected.repository)} · Read-only preview
            </p>
            {#if history.reading && !history.entries.length}
              <div role="status" aria-label="Loading transcript">
                <Skeleton class="h-24 w-full" />
              </div>
            {/if}
            <StoreHistoryTranscript
              entries={history.entries}
              reading={history.reading}
            />
            <div class="history-actions">
              <Button
                variant="outline"
                disabled={history.reading || !!history.pending}
                onclick={() =>
                  history.selected && history.read(history.selected)}
                >Reload preview</Button
              >
              <Button
                disabled={!history.ready || history.saving || !!history.pending}
                onclick={() => history.submit()}>Import snapshot</Button
              >
            </div>
          {:else}
            <StoreSettingsEmpty
              Icon={FolderIcon}
              title="Choose a session"
              description="Review the transcript and its destination before importing."
            />
          {/if}
        </div>
      </div>
    </div>
  {/if}

  <StoreHistoryRequests {history} />
</StoreSettingsCard>

<style>
  .history-layout {
    container-type: inline-size;
  }
  .history-columns {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.8fr);
    gap: 1rem;
  }
  .history-source-list,
  .history-preview {
    min-width: 0;
    display: grid;
    align-content: start;
    gap: 0.75rem;
  }
  .history-preview {
    border-block-start: 1px solid var(--border);
    padding-block-start: 1rem;
  }
  .history-actions,
  .history-harnesses {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }
  .history-harnesses {
    margin-block-end: 0.5rem;
  }
  ul {
    display: grid;
    gap: 0.5rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  summary {
    padding: 0.5rem;
  }
  :global(.history-back) {
    display: none;
  }
  @container (max-width: 42rem) {
    .history-columns {
      display: block;
    }
    .history-columns:not(.history-show-preview) .history-preview {
      display: none;
    }
    .history-show-preview .history-source-list {
      display: none;
    }
    :global(.history-back) {
      display: inline-flex;
      justify-self: start;
    }
  }
</style>
