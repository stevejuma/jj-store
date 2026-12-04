import type {
  RepositoryCapabilities,
  RepositoryHead,
  RepositoryProfile,
} from "./repository-profile.js";
import type * as Browse from "./repository-read-types.js";
import type { Exact, Head, Model, Task } from "../api/client.js";
import type { operations } from "../api/generated.js";
import type {
  StoreMutationOutcome,
  StoreMutationPreview,
  StoreMutationRequest,
  StoreMutationStatusResponse,
} from "./store-mutation-types.js";

export type IndexPreparationKind = "graph" | Model<"KindPreparationKind">;
export type KindPreparationTask = Model<"KindPreparationTask">;

export interface GraphQuery {
  operation: string;
  cursor?: string;
  limit?: number;
  revset?: string;
  operationQuery?: string;
  signal?: AbortSignal;
  workspace?: string;
  userEmail?: string;
  atTimeMillis?: number;
  commit?: string;
}

/** Head/base range and cursor stay bound to one explicit code operation. */
export interface StackHistoryQuery {
  operation: string;
  head: string;
  base?: string;
  cursor?: string;
  limit?: number;
  signal?: AbortSignal;
}

export interface ReferenceQuery {
  kind?: "bookmarks" | "workspaces" | "changes" | "all";
  exact?: string;
  query?: string;
  signal?: AbortSignal;
}

export interface PathQuery {
  includeLastChange?: boolean;
  lastChangeMode?: "quick" | "history";
  anchor?: string;
  signal?: AbortSignal;
  path?: string;
  recursive?: boolean;
  cursor?: string;
  limit?: number;
}

export interface SearchQuery {
  query: string;
  operation: string;
  cursor?: string;
  limit?: number;
}
export type StoreReviewCommandRequest = Exact<
  NonNullable<
    operations["review_command_apply"]["requestBody"]
  >["content"]["application/json"]
>;

export interface StoreDataSource {
  readonly blame?: import("./blame-types.js").BlameController;
  readonly repository: string;
  readonly workingCopy?: import("./working-copy-types.js").WorkingCopyTransport;
  readonly stacks?: import("./stack-workspace/local-transport.js").LocalStacksTransport;
  readonly workingTree?: import("./working-tree-types.js").WorkingTreeTransport;
  readonly threads?: import("./thread-types.js").ThreadTransport;
  readonly profile?: RepositoryProfile;
  readonly searchSettings?: import("./search-settings.js").SearchSettingsTransport;
  readonly storage?: import("./storage-settings.js").StorageTransport;
  readonly sync?: import("./sync-settings.js").SyncTransport;
  readonly localWorkspaces?: import("./workspace-link-types.js").WorkspaceLinkTransport;
  readonly work?: import("./projects-hub-types.js").WorkBrowseTransport;
  queryInfo?(
    operation: string,
  ): Promise<import("./history-query-types.js").HistoryQueryInfo>;
  capabilities(): Promise<RepositoryCapabilities>;
  snapshot(fresh?: boolean): Promise<RepositoryHead>;
  codeSummary?(
    operation: string,
    signal?: AbortSignal,
  ): Promise<Browse.CodeEnvelope<Browse.CodeSummary>>;
  references(
    operation: string,
    cursor?: string,
    query?: ReferenceQuery,
  ): Promise<Browse.CodeWindow<Browse.CodeReferences>>;
  graph(
    kind: "log" | "operations" | "evolution",
    query: GraphQuery,
  ): Promise<Browse.CodeEnvelope<Browse.CodeGraph>>;
  stackHistory?(
    query: StackHistoryQuery,
  ): Promise<Browse.CodeEnvelope<Model<"LocalStackHistoryPage">>>;
  commitSummary?(
    id: string,
    operation: string,
    signal?: AbortSignal,
  ): Promise<
    Browse.CodeEnvelope<
      | import("../api/client.js").Model<"ContentObject">
      | import("../api/client.js").Model<"LocalCodeObject">
    >
  >;
  commit(
    id: string,
    operation: string,
  ): Promise<Browse.CodeEnvelope<Browse.CodeCommitDetail>>;
  paths(
    commit: string,
    operation: string,
    query?: PathQuery,
  ): Promise<Browse.CodeWindow<Browse.CodePaths>>;
  file(
    id: string,
    operation: string,
    context?: { commit: string; path: string; signal?: AbortSignal },
  ): Promise<{
    text?: string;
    bytes: number;
  }>;
  operation(
    id: string,
  ): Promise<Browse.CodeEnvelope<Browse.CodeOperationDetail>>;
  operationDiff(
    id: string,
    parent?: string,
  ): Promise<Browse.CodeEnvelope<Browse.CodeOperationDiff>>;
  operationChanges(
    id: string,
    parent: string,
    cursor?: string,
  ): Promise<Browse.CodeWindow<Browse.CodeOperationChanges>>;
  diffPaths(
    operation: string,
    from: string,
    to: string,
    cursor?: string,
    signal?: AbortSignal,
  ): Promise<Browse.CodeWindow<Browse.CodeDiffPaths>>;
  diff(
    operation: string,
    from: string,
    to: string,
    path: string,
    signal?: AbortSignal,
  ): Promise<Browse.CodeEnvelope<Browse.CodeDiff>>;
  conflicts(
    operation: string,
    commit: string,
  ): Promise<Browse.CodeEnvelope<Browse.CodeConflicts>>;
  uploadConflict(
    head: Head,
    commit: string,
    path: string,
    fingerprint: string,
    bytes: Uint8Array,
  ): Promise<Model<"ConflictUpload">>;
  search(query: SearchQuery): Promise<Model<"SearchPage">>;
  searchStatus(fresh?: boolean): Promise<Model<"SearchStatus">>;
  readonly hostedHistory?: import("./hosted-history.js").HostedHistory;
  agentSessions(cursor?: string): Promise<Browse.AgentPage>;
  agentSession(id: string, fresh?: boolean): Promise<Browse.AgentDetail>;
  agentRelations(
    subject: { commit: string } | { operation: string },
    cursor?: string,
  ): Promise<Browse.AgentRelations>;
  agentTranscript(
    session: string,
    transcript: Model<"AgentTranscriptDescriptor">,
    cursor?: string,
  ): Promise<Browse.AgentTranscript>;
  reviewActivity?(signal?: AbortSignal): Promise<Browse.ReviewActivitySummary>;
  reviewThreads(
    cursor?: string,
    signal?: AbortSignal,
  ): Promise<Browse.ReviewPage>;
  reviewThread(id: string): Promise<Browse.ReviewDetail>;
  applyReviewCommand(
    request: StoreReviewCommandRequest,
  ): Promise<Browse.ReviewOutcome>;
  reviewCommandStatus(id: string): Promise<Browse.ReviewStatus>;
  previewMutation(request: StoreMutationRequest): Promise<StoreMutationPreview>;
  applyMutation(request: StoreMutationRequest): Promise<StoreMutationOutcome>;
  mutationStatus(requestId: string): Promise<StoreMutationStatusResponse>;
  prepareKindIndex?(
    operation: string,
    kind: Model<"KindPreparationKind">,
    signal?: AbortSignal,
  ): Promise<KindPreparationTask>;
  kindIndexTask?(
    id: string,
    signal?: AbortSignal,
  ): Promise<KindPreparationTask>;
  cancelKindIndexTask?(
    id: string,
    signal?: AbortSignal,
  ): Promise<KindPreparationTask>;
  prepareCodeIndex?(
    operation: string,
    signal?: AbortSignal,
  ): Promise<Task | Model<"LocalIndexTask">>;
  prepareIndex(
    operation: string,
    signal?: AbortSignal,
  ): Promise<Task | Model<"LocalIndexTask">>;
  indexTask(
    id: string,
    signal?: AbortSignal,
  ): Promise<Task | Model<"LocalIndexTask">>;
  cancelIndexTask(
    id: string,
    signal?: AbortSignal,
  ): Promise<Task | Model<"LocalIndexTask">>;
  events(
    after: string | undefined,
    signal: AbortSignal,
    deliver: (event: Browse.RepositoryFreshness, id?: string) => void,
  ): Promise<void>;
  close(): void;
}
