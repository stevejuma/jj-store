import type { Model } from "../api/client.js";
import { historyImportPort } from "./history-import.js";
import { LocalClient } from "../api/local-client.js";
import { HttpCaptureManagement } from "./capture-http.js";
import { createCaptureManagement } from "./capture-management.svelte.js";
import type { ProductionStoreState } from "./production-store-state.svelte.js";

export function createProductionCaptureManagement(
  data: ProductionStoreState,
  fetcher?: typeof fetch,
  freshness?: import("./application-freshness.js").ApplicationFreshness,
) {
  const client = new LocalClient("", fetcher);
  return createCaptureManagement({
    freshness,
    transport: new HttpCaptureManagement(client),
    history: {
      available: () => data.captureHistorySupported,
      port: historyImportPort(client),
    },
    available: () =>
      data.accessMode === "local_trusted" &&
      data.storageReady &&
      data.captureSupported,
  });
}

export function applyCaptureCapabilities(
  data: ProductionStoreState,
  capabilities: Pick<
    Model<"Capabilities">,
    "local_capture_management" | "local_capture_history_import"
  >,
) {
  data.captureSupported = capabilities.local_capture_management === true;
  data.captureHistorySupported =
    capabilities.local_capture_history_import === true;
}
