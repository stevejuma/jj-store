<script lang="ts">
  import StoreHelp from "../store-help/StoreHelp.svelte";
  import StoreNotice from "../store-notifications/StoreNotice.svelte";
  import StoreRepositoryPicker from "./StoreRepositoryPicker.svelte";
  import * as Alert from "@lapismd/design-core/shadcn/alert";
  import { Button } from "@lapismd/design-core/shadcn/button";
  import * as Card from "@lapismd/design-core/shadcn/card";
  import * as Field from "@lapismd/design-core/shadcn/field";
  import { Input } from "@lapismd/design-core/shadcn/input";
  import { Spinner } from "@lapismd/design-core/shadcn/spinner";
  import KeyRoundIcon from "@lucide/svelte/icons/key-round";
  import type {
    StoreConnection,
    StoreControllerStatus,
  } from "../../controller/contracts.js";

  let {
    status,
    accessMode = "authenticated",
    repositories = [],
    storageReady = false,
    onConnect,
    onPasskey,
  }: {
    status: StoreControllerStatus;
    accessMode?: "bootstrapping" | "authenticated" | "local_trusted";
    repositories?: readonly { id: string; name: string }[];
    storageReady?: boolean;
    onConnect: (connection: StoreConnection) => Promise<void>;
    onPasskey?: () => Promise<void>;
  } = $props();
  let token = $state("");
  const pending = $derived(
    accessMode === "bootstrapping" || status.connection === "connecting",
  );

  async function connect() {
    const credential = token;
    token = "";
    await onConnect({ repository: "", token: credential });
  }

  async function openRepository(repository: string) {
    await onConnect({ repository, token: null });
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    void connect();
  }
</script>

<main class="store-connection">
  <Card.Root class="store-connection__card">
    <Card.Header>
      <h1 class="store-connection__title">
        {accessMode === "local_trusted"
          ? "Open a local repository."
          : repositories.length > 0
            ? "Choose a repository."
            : "Explore native history."}
      </h1>
      <Card.Description>
        {#if accessMode === "bootstrapping"}Checking this jj-store installation…
        {:else if accessMode === "local_trusted"}Repositories registered by this
          local installation. The catalog is discovery metadata; repository
          authority is verified when opened.
        {:else if repositories.length > 0}Repositories currently authorized by
          this secure browser session.
        {:else}Enter one access token to start a secure browser session and
          discover every repository it currently authorizes. The token is
          exchanged once and is not stored by this page.
        {/if}
      </Card.Description>
    </Card.Header>
    <Card.Content>
      {#if accessMode === "bootstrapping"}
        <div
          class="store-connection__loading"
          role="status"
          aria-label="Loading installation status"
        >
          <Spinner aria-hidden="true" />
          <span>Loading installation status</span>
        </div>
      {:else if !storageReady}
        <Alert.Root variant="destructive">
          <Alert.Title>Storage unavailable</Alert.Title>
          <Alert.Description
            >The repository authority has not reported ready.</Alert.Description
          >
        </Alert.Root>
      {:else if repositories.length > 0}
        <StoreRepositoryPicker
          {repositories}
          label="Repository"
          disabled={pending}
          onChange={(repository) => void openRepository(repository)}
        />
      {:else if accessMode === "local_trusted"}
        <Alert.Root>
          <Alert.Title>No registered repositories</Alert.Title>
          <Alert.Description
            >Create or explicitly register a repository in this installation.</Alert.Description
          >
        </Alert.Root>
      {:else}
        {#if onPasskey}<Button
            class="store-connection__passkey"
            variant="outline"
            disabled={pending}
            onclick={() => void onPasskey?.()}
          >
            <KeyRoundIcon data-icon="inline-start" aria-hidden="true" />
            Sign in with a passkey
          </Button>
          <div class="store-connection__separator" role="separator">
            <span>or use a recovery token</span>
          </div>{/if}
        <form onsubmit={submit}>
          <Field.Group>
            <Field.Field>
              <Field.Label for="repository-token">Access token</Field.Label>
              <Input
                id="repository-token"
                type="password"
                bind:value={token}
                autocomplete="off"
                required
              />
            </Field.Field>
            <Button
              type="button"
              disabled={pending || !token}
              onclick={() => void connect()}
            >
              {#if pending}<Spinner data-icon="inline-start" />{/if}
              {pending ? "Connecting…" : "Continue"}
            </Button>
          </Field.Group>
        </form>
      {/if}
      <StoreNotice
        noticeKey="connection"
        title="Connection failed"
        message={status.error}
        {pending}
      />
    </Card.Content>
    <Card.Footer class="store-connection__footer">
      <div class="store-connection__help"><StoreHelp /></div>
    </Card.Footer>
  </Card.Root>
</main>

<style>
  .store-connection {
    display: grid;
    min-height: 100vh;
    place-items: center;
    padding: 1.5rem;
    background: var(--sidebar);
  }
  :global(.store-connection__card) {
    width: min(100%, 30rem);
    background: var(--background);
  }
  :global(.store-connection__footer) {
    justify-content: flex-end;
  }
  .store-connection__help {
    flex: 0 0 5rem;
  }
  .store-connection__title {
    margin: 0;
    font-size: 1.5rem;
    font-weight: 600;
    line-height: 1;
  }
  form,
  :global(.store-connection [data-slot="alert"]) {
    margin-block-start: 1rem;
  }
  .store-connection__loading {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    min-height: 5rem;
    color: var(--muted-foreground);
  }
  :global(.store-connection__passkey) {
    width: 100%;
    margin-block-start: 1rem;
  }
  .store-connection__separator {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin-block-start: 1rem;
    color: var(--muted-foreground);
    font-size: 0.75rem;
  }
  .store-connection__separator::before,
  .store-connection__separator::after {
    height: 1px;
    content: "";
    background: var(--border);
    flex: 1;
  }
</style>
