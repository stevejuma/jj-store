<script lang="ts">
  import { onDestroy } from "svelte";
  import { ApiError } from "../../api/api-error.js";
  import * as Dialog from "@lapismd/design-core/shadcn/dialog";
  import { Button } from "@lapismd/design-core/shadcn/button";
  import StoreHostedHistoryPicker from "./StoreHostedHistoryPicker.svelte";
  import StoreNotice from "../store-notifications/StoreNotice.svelte";
  import StoreHistoryTranscript from "../store-settings/StoreHistoryTranscript.svelte";
  import {
    type HostedHistory,
    type LocalHistoryFile,
  } from "../../controller/hosted-history.js";
  import {
    historyId,
    type HistoryEntry,
    type HistoryHarness,
  } from "../../controller/history-import.js";

  let {
    port,
    maxSourceBytes,
    name,
    principal,
    onClose,
    onOpenSession,
  }: {
    port: HostedHistory;
    maxSourceBytes: number;
    name: string;
    principal: string;
    onClose(): void;
    onOpenSession(id: string): void;
  } = $props();

  type Pending = { request_id: string; preview: string };
  let pending = $state<Pending>();
  let harness = $state<HistoryHarness>("codex");
  let files = $state<LocalHistoryFile[]>([]);
  let selected = $state(-1);
  let preview = $state<{ preview: string; entries: HistoryEntry[] }>();
  let session = $state<string>();
  let uploading = $state(false);
  let checking = $state(false);
  let notice = $state("");
  let noticeKey = $state("upload");
  let upload: AbortController | undefined;
  let disposed = false;
  const storageKey = $derived(
    `jj-store:history-import:${principal}:${port.repository}`,
  );

  $effect(() => {
    try {
      const value = JSON.parse(sessionStorage.getItem(storageKey) ?? "null");
      if (value && historyId(value.request_id) && historyId(value.preview))
        pending = value;
    } catch {
      // Browser storage may be unavailable in a restricted profile.
    }
  });

  function remember(value: Pending | undefined) {
    pending = value;
    try {
      if (value) sessionStorage.setItem(storageKey, JSON.stringify(value));
      else sessionStorage.removeItem(storageKey);
    } catch {
      // Keep the original identity visible in the active dialog.
    }
  }

  function report(key: string, message: string) {
    noticeKey = key;
    notice = message;
  }

  function resetPreview() {
    upload?.abort();
    upload = undefined;
    uploading = false;
    if (preview && !pending) void port.cancel(preview.preview).catch(() => {});
    preview = undefined;
  }

  onDestroy(() => {
    disposed = true;
    upload?.abort();
    if (preview && !pending) void port.cancel(preview.preview).catch(() => {});
  });

  function chooseFiles(candidates: LocalHistoryFile[]) {
    resetPreview();
    files = candidates;
    selected = candidates.length === 1 ? 0 : -1;
    notice = "";
    if (!candidates.length)
      report(
        "file-format",
        "Choose a folder or file containing a supported JSONL transcript.",
      );
  }

  async function start() {
    const candidate = files[selected];
    if (!candidate || uploading || pending) return;
    resetPreview();
    const controller = new AbortController();
    upload = controller;
    uploading = true;
    notice = "";
    try {
      const file = await candidate.read();
      if (controller.signal.aborted) return;
      if (!file.size || file.size > maxSourceBytes) {
        report(
          "file-size",
          "Choose a nonempty file within this server’s upload limit.",
        );
        return;
      }
      const result = await port.preview(harness, file, controller.signal);
      if (controller.signal.aborted || disposed) {
        void port.cancel(result.preview).catch(() => {});
        return;
      }
      preview = result;
    } catch {
      if (!controller.signal.aborted)
        report(
          "upload",
          "This file could not be uploaded or previewed. Check the selected format and try again.",
        );
    } finally {
      if (upload === controller) {
        upload = undefined;
        uploading = false;
      }
    }
  }

  async function confirm(inspect = false) {
    if (checking || (!pending && !preview)) return;
    const alreadyPending = !!pending;
    const command = pending ?? {
      request_id: crypto.randomUUID().replaceAll("-", ""),
      preview: preview!.preview,
    };
    remember(command);
    checking = true;
    try {
      const status = inspect
        ? await port.status(command.request_id)
        : await port.confirm(command);
      if (status.session && status.phase === "completed") {
        remember(undefined);
        preview = undefined;
        session = status.session;
        notice = "";
      }
    } catch (error) {
      if (
        !alreadyPending &&
        !inspect &&
        error instanceof ApiError &&
        [
          "hosted_history_not_known",
          "invalid_history_source",
          "hosted_history_capacity",
        ].includes(error.code)
      ) {
        remember(undefined);
        resetPreview();
        if (!disposed)
          report(
            command.request_id,
            "The snapshot was not accepted. Upload the file again to refresh its preview.",
          );
        return;
      }
      if (!disposed)
        report(
          command.request_id,
          "The outcome is unconfirmed. Check or retry the original request.",
        );
    } finally {
      checking = false;
    }
  }
</script>

<Dialog.Root
  open
  onOpenChange={(open) => {
    if (!open) onClose();
  }}
>
  <Dialog.Content class="max-h-[85vh] overflow-auto">
    <Dialog.Header>
      <Dialog.Title>Import local sessions</Dialog.Title>
      <Dialog.Description>
        Upload one transcript to {name} for a sanitized preview, then confirm the
        snapshot.
      </Dialog.Description>
    </Dialog.Header>
    <StoreNotice {noticeKey} title="Local session import" message={notice} />
    {#if session}
      <p role="status">Snapshot saved to {name}.</p>
      <Button
        onclick={() => {
          if (session) onOpenSession(session);
        }}>Open session</Button
      >
    {:else if pending}
      <p role="status">Request <code>{pending.request_id}</code></p>
      <div class="flex flex-wrap gap-2">
        <Button
          variant="outline"
          disabled={checking}
          onclick={() => confirm(true)}>Check status</Button
        >
        <Button disabled={checking} onclick={() => confirm()}
          >Retry original request</Button
        >
      </div>
    {:else}
      <StoreHostedHistoryPicker
        bind:harness
        bind:selected
        {files}
        disabled={uploading}
        onFiles={chooseFiles}
        onSelectionChange={resetPreview}
      />
      {#if files.length}
        {#if preview}
          <StoreHistoryTranscript
            entries={preview.entries}
            reading={false}
            plain
          />
          <Button disabled={checking} onclick={() => confirm()}
            >Import snapshot</Button
          >
        {:else if uploading}
          <p role="status">Uploading and preparing preview…</p>
          <Button variant="outline" onclick={resetPreview}>Cancel upload</Button
          >
        {:else}
          <Button disabled={selected === -1} onclick={start}
            >Upload and preview</Button
          >
        {/if}
      {/if}
    {/if}
  </Dialog.Content>
</Dialog.Root>
