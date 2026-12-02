import { RuntimeReload } from "./runtime-reload.svelte.js";
import { Integrations } from "./integrations.svelte.js";
import { authenticatedAgentFetch } from "../connections/agent-transport.js";
import { createDirectory } from "./directory.svelte.js";
import { ServerAgentAdministration } from "./server-agent-administration.svelte.js";
import { LocalClient } from "../api/local-client.js";
import { ServerAdministrationClient } from "../api/server-administration-client.js";
import { AgentExecution } from "./agent-execution.svelte.js";
import { createServerSettings } from "./server-settings.svelte.js";
import { createProductionCaptureManagement } from "./production-capture-management.js";
import type { ProductionStoreState } from "./production-store-state.svelte.js";
export function createLocalConfiguration(
  data: ProductionStoreState,
  fetcher?: typeof fetch,
  freshness?: import("./application-freshness.js").ApplicationFreshness,
  token: () => string | null = () => null,
  denied?: () => void,
  active: () => boolean = () => true,
  host?: import("../host/contracts.js").HostEnvironment,
) {
  const integrations = new Integrations(
    () => active() && data.accessMode === "local_trusted",
    new LocalClient("", fetcher),
  );
  const directory = createDirectory({
    available: () =>
      active() &&
      data.directorySupported &&
      (data.accessMode === "local_trusted" || token() !== null),
    token,
    denied,
    fetcher,
    freshness,
  });
  const agentAdministration = new ServerAgentAdministration(
    () => active() && data.accessMode === "authenticated" && token() !== null,
    token,
    fetcher,
  );
  const capture = createProductionCaptureManagement(data, fetcher, freshness);
  const execution = new AgentExecution(
    () =>
      active() &&
      data.executionSupported &&
      (data.accessMode === "local_trusted" || token() !== null),
    (input, init) =>
      data.accessMode === "local_trusted"
        ? (fetcher ?? fetch)(input, init)
        : authenticatedAgentFetch(fetcher, token)(input, init),
    (repository) =>
      data.repositories.find((r) => r.id === repository)?.principal ?? "",
    freshness,
    () => data.accessMode === "local_trusted",
    host,
  );
  const localSettings = new LocalClient("", fetcher);
  const operatorSettings = new ServerAdministrationClient(
    () => active() && data.accessMode === "authenticated",
    token,
    fetcher,
  );
  const configuration = createServerSettings({
    available: () =>
      active() &&
      ((data.accessMode === "local_trusted" && data.settingsSupported) ||
        (data.accessMode === "authenticated" &&
          agentAdministration.access?.configuration === true)),
    operator: () => data.accessMode === "authenticated",
    client: {
      request: <T>(path: string, body?: unknown, signal?: AbortSignal) =>
        data.accessMode === "authenticated"
          ? operatorSettings.request<T>(`operator/${path}`, body)
          : localSettings.request<T>(path, body, signal),
      close() {
        localSettings.close();
        operatorSettings.close();
      },
    },
  });
  const reload = new RuntimeReload(
    () =>
      active() &&
      (data.accessMode === "local_trusted" ||
        (data.accessMode === "authenticated" && token() !== null)),
    token,
    fetcher,
    async () => {
      await Promise.allSettled([
        configuration.observe(),
        capture.refresh(),
        agentAdministration.refresh(),
      ]);
    },
  );
  return {
    integrations,
    reload,
    capture,
    execution,
    configuration,
    directory,
    agentAdministration,
    destroy() {
      integrations.destroy();
      reload.destroy();
      freshness?.destroy();
      capture.destroy();
      execution.destroy();
      configuration.destroy();
      directory.destroy();
      agentAdministration.destroy();
    },
  };
}
