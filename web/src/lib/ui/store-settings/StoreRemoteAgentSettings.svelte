<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { Button } from "@lapismd/design-core/shadcn/button";
  import * as Tabs from "@lapismd/design-core/shadcn/tabs";
  import BotIcon from "@lucide/svelte/icons/bot";
  import StoreNotice from "../store-notifications/StoreNotice.svelte";
  import StoreServerAgentConfiguration from "../store-agent-execution/StoreServerAgentConfiguration.svelte";
  import StoreServerAccessOnboarding from "../store-agent-execution/StoreServerAccessOnboarding.svelte";
  import type { StoreController } from "../../controller/contracts.js";
  import StoreSettingsCard from "./StoreSettingsCard.svelte";
  import StoreSettingsPage from "./StoreSettingsPage.svelte";

  let {
    controller,
    active = $bindable("configuration"),
  }: { controller: StoreController; active?: string } = $props();
  const manager = $derived(controller.agentAdministration);
  const disabled = $derived(Boolean(manager?.busy || manager?.pending));
  $effect(() => {
    const current = manager;
    if (!current?.available()) return;
    current.settingsOpen = true;
    untrack(() => void current.refresh());
    return () => {
      current.settingsOpen = false;
    };
  });
  onDestroy(() => {
    if (manager) manager.settingsOpen = false;
  });
  $effect(() => {
    if (manager?.access && !manager.access.agents && active === "configuration")
      active = "access";
  });
</script>

<StoreSettingsPage
  section="agents"
  bind:value={active}
  tabs={manager?.access?.agents
    ? [
        { value: "configuration", label: "Configuration and sharing" },
        { value: "access", label: "Access onboarding" },
      ]
    : [{ value: "access", label: "Access onboarding" }]}
  onRefresh={manager ? () => manager.refresh() : undefined}
  refreshLabel="Refresh server agents"
  refreshDisabled={disabled}
>
  {#if manager}
    <StoreNotice
      noticeKey="server-agent-settings"
      title="Server agent settings"
      message={manager.error?.replaceAll("_", " ")}
    />
    <StoreNotice
      noticeKey="server-agent-settings-success"
      title="Server agent settings updated"
      message={manager.notice}
      severity="info"
      lifetime="timed"
    />
    {#if manager.pending}<StoreSettingsCard
        id="server-agent-settings-recovery"
        title="Original outcome pending"
        Icon={BotIcon}
        description="Keep this server selected until the original request outcome is resolved."
      >
        <Button
          variant="outline"
          disabled={manager.busy}
          onclick={() => void manager.checkOutcome()}
          >Check original outcome</Button
        >
      </StoreSettingsCard>{/if}
    {#if manager.access}
      <Tabs.Content value="configuration" hidden={active !== "configuration"}>
        {#if manager.access.agents}<StoreServerAgentConfiguration
            {manager}
          />{/if}
      </Tabs.Content>
      <Tabs.Content value="access" hidden={active !== "access"}>
        <StoreServerAccessOnboarding
          {manager}
          repositories={controller.state.repositories}
        />
      </Tabs.Content>
    {:else}<StoreSettingsCard
        id="server-agent-settings-unavailable"
        title="Server administration unavailable"
        Icon={BotIcon}
      >
        <p>
          This account does not advertise agent or identity administration. Sign
          in with a server administrator credential, then refresh.
        </p>
      </StoreSettingsCard>{/if}
  {:else}<StoreSettingsCard
      id="server-agent-settings-unsupported"
      title="Server administration unavailable"
      Icon={BotIcon}
    >
      <p>This connection does not provide server agent administration.</p>
    </StoreSettingsCard>{/if}
</StoreSettingsPage>
