<script lang="ts">
  import { onMount } from "svelte";
  import { Button } from "@lapismd/design-core/shadcn/button";
  import { Input } from "@lapismd/design-core/shadcn/input";
  import * as Field from "@lapismd/design-core/shadcn/field";
  import KeyRoundIcon from "@lucide/svelte/icons/key-round";
  import TrashIcon from "@lucide/svelte/icons/trash-2";
  import StoreSettingsCard from "./StoreSettingsCard.svelte";
  import StoreSettingsFooter from "./StoreSettingsFooter.svelte";
  import StoreSettingsIcon from "./StoreSettingsIcon.svelte";
  import StoreNotificationHost from "../store-notifications/StoreNotificationHost.svelte";
  import { ownNotifications } from "../../notifications/notification-context.svelte.js";
  import { storeErrorMessage } from "../../controller/store-error.js";
  import type { PasskeyManagement } from "../../controller/passkey-management.js";
  import type { PasskeySummary } from "../../api/passkeys.js";

  let { management }: { management?: PasskeyManagement } = $props();
  const id = $props.id();
  const notifications = ownNotifications();
  let passkeys = $state<PasskeySummary[]>([]);
  let label = $state("");
  let loading = $state(false);
  let registering = $state(false);
  let revoking = $state<string | null>(null);

  function report(title: string, cause: unknown) {
    notifications.context.service.publish({
      scope: "passkeys",
      key: "passkey-command",
      title,
      message: storeErrorMessage(cause),
      lifetime: "dismiss",
    });
  }

  async function refresh() {
    if (!management || loading) return;
    loading = true;
    try {
      passkeys = await management.list();
      notifications.context.service.resolve("passkeys", "passkey-command");
    } catch (cause) {
      report("Could not load passkeys", cause);
    } finally {
      loading = false;
    }
  }

  async function register() {
    const name = label.trim();
    if (!management?.clientSupported || !name || registering) return;
    registering = true;
    try {
      await management.register(name);
      label = "";
      passkeys = await management.list();
      notifications.context.service.publish({
        scope: "passkeys",
        key: "passkey-command",
        title: "Passkey added",
        message: `${name} can now sign in to this server.`,
        severity: "info",
        lifetime: "timed",
      });
    } catch (cause) {
      report("Could not add passkey", cause);
    } finally {
      registering = false;
    }
  }

  async function revoke(passkey: PasskeySummary) {
    if (!management || revoking) return;
    revoking = passkey.id;
    try {
      passkeys = await management.revoke(passkey.id);
      notifications.context.service.publish({
        scope: "passkeys",
        key: "passkey-command",
        title: "Passkey removed",
        message: `${passkey.label} can no longer sign in to this server.`,
        severity: "info",
        lifetime: "timed",
      });
    } catch (cause) {
      report("Could not remove passkey", cause);
    } finally {
      revoking = null;
    }
  }

  onMount(() => {
    void refresh();
  });
</script>

<StoreSettingsCard
  id={`${id}-passkeys`}
  title="Passkeys"
  description="Use Touch ID, Windows Hello, a security key or your password manager to sign in. Your access token remains available for recovery."
  Icon={KeyRoundIcon}
>
  {#if !management}
    <p class="store-passkeys__empty">
      Passkeys are available only for authenticated server connections.
    </p>
  {:else}
    {#if loading && passkeys.length === 0}
      <p class="store-passkeys__empty" role="status">Loading passkeys…</p>
    {:else if passkeys.length === 0}
      <p class="store-passkeys__empty">No passkeys are registered yet.</p>
    {:else}
      <ul class="store-passkeys__list" aria-label="Registered passkeys">
        {#each passkeys as passkey (passkey.id)}
          <li>
            <StoreSettingsIcon Icon={KeyRoundIcon} />
            <div>
              <strong>{passkey.label}</strong>
              <span
                >Added {new Date(
                  passkey.created_at * 1000,
                ).toLocaleDateString()}</span
              >
            </div>
            <Button
              variant="ghost"
              size="icon-sm"
              aria-label={`Remove ${passkey.label}`}
              disabled={Boolean(revoking)}
              onclick={() => void revoke(passkey)}
            >
              <TrashIcon aria-hidden="true" />
            </Button>
          </li>
        {/each}
      </ul>
    {/if}
    <form
      onsubmit={(event) => {
        event.preventDefault();
        void register();
      }}
    >
      <div class="store-passkeys__form-fields">
        <Field.Group>
          <Field.Field>
            <Field.Label for={`${id}-passkey-label`}>Passkey name</Field.Label>
            <Input
              id={`${id}-passkey-label`}
              name="passkey-label"
              autocomplete="off"
              bind:value={label}
              maxlength={80}
              placeholder="MacBook Touch ID…"
              disabled={registering || !management.clientSupported}
              required
            />
            {#if !management.clientSupported}<Field.Description
                >This browser or connection cannot create passkeys.</Field.Description
              >{/if}
          </Field.Field>
        </Field.Group>
      </div>
      <StoreSettingsFooter>
        {#snippet description()}
          Registration requires your current authenticated session.
        {/snippet}
        <Button
          type="submit"
          disabled={registering || !label.trim() || !management.clientSupported}
        >
          <KeyRoundIcon data-icon="inline-start" aria-hidden="true" />
          {registering ? "Adding…" : "Add passkey"}
        </Button>
      </StoreSettingsFooter>
    </form>
  {/if}
</StoreSettingsCard>

{#if notifications.owned}<StoreNotificationHost owner={notifications} />{/if}

<style>
  .store-passkeys__empty {
    margin: 0;
    padding: 0.85rem 1rem;
    color: var(--muted-foreground);
  }
  .store-passkeys__list {
    display: grid;
    gap: 0;
    padding: 0;
    margin: 0;
    list-style: none;
  }
  .store-passkeys__list li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    align-items: center;
    gap: 0.75rem;
    min-height: 4rem;
    padding: 0.65rem 1rem;
  }
  .store-passkeys__list li + li {
    border-block-start: 1px solid var(--border);
  }
  .store-passkeys__list div {
    display: grid;
    gap: 0.125rem;
    min-width: 0;
  }
  .store-passkeys__list strong,
  .store-passkeys__list span {
    overflow-wrap: anywhere;
  }
  .store-passkeys__list span {
    color: var(--muted-foreground);
    font-size: 0.75rem;
  }
  .store-passkeys__form-fields {
    padding: 0.85rem 1rem;
    border-block-start: 1px solid var(--border);
  }
</style>
