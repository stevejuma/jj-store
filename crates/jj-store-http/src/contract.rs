//! Offline OpenAPI generation from the executable route inventory and owned DTOs.
use crate::{dto::ErrorBody, m, routes};
use schemars::{JsonSchema, SchemaGenerator, generate::SchemaSettings};
use serde_json::{Map, Value, json};
mod application_websocket;
mod remote_agents;

pub(crate) enum Reply {
    Json(u16),
    Binary,
    Raster,
    Events,
    ApplicationEvents,
}
pub(crate) struct Document {
    output: SchemaGenerator,
    input: SchemaGenerator,
    paths: Map<String, Value>,
}
impl Document {
    fn new() -> Self {
        let mut settings = SchemaSettings::draft2020_12().for_serialize();
        settings.definitions_path = "/components/schemas".into();
        // Keep sibling constraints on references visible to OpenAPI client generators.
        settings
            .transforms
            .push(Box::<schemars::transform::RemoveRefSiblings>::default());
        let mut input = SchemaSettings::draft2020_12().for_deserialize();
        // HTTP request DTOs are finite records. Inline them so a type used in
        // both directions cannot accidentally reuse its opposite contract.
        input.inline_subschemas = true;
        Self {
            output: settings.into_generator(),
            input: input.into_generator(),
            paths: Map::new(),
        }
    }
    fn path_parameter(&mut self, name: &str) -> Value {
        let schema = match name {
            "repo" => self.output.subschema_for::<m::RepositoryId>().to_value(),
            "commit" | "id" => self.output.subschema_for::<m::CommitId>().to_value(),
            "request_id" => self.output.subschema_for::<m::RequestId>().to_value(),
            "file" => self.output.subschema_for::<m::FileId>().to_value(),
            "operation" => self.output.subschema_for::<m::OperationId>().to_value(),
            "session" => self
                .output
                .subschema_for::<jj_store_service::collaboration::AgentSessionIdentity>()
                .to_value(),
            "transcript" => self
                .output
                .subschema_for::<jj_store_service::collaboration::AgentTranscriptIdentity>()
                .to_value(),
            "checkpoint" => self
                .output
                .subschema_for::<jj_store_service::collaboration::AgentCheckpointIdentity>()
                .to_value(),
            "version" => self
                .output
                .subschema_for::<jj_store_service::collaboration::AgentCheckpointVersionIdentity>()
                .to_value(),
            "thread_id" => self
                .output
                .subschema_for::<jj_store_service::collab_model::ThreadId>()
                .to_value(),
            "message_id" => self
                .output
                .subschema_for::<jj_store_service::collab_model::HumanMessageId>()
                .to_value(),
            "message_revision" | "asset" => self
                .output
                .subschema_for::<jj_store_service::collab_model::CollabObjectId>()
                .to_value(),
            "emoji_id" => self
                .output
                .subschema_for::<jj_store_service::collab_model::CustomEmojiId>()
                .to_value(),
            "thread" => self
                .output
                .subschema_for::<jj_store_service::collaboration::ReviewThreadIdentity>()
                .to_value(),
            "kind" => {
                json!({"type":"string", "enum":["commit","tree","file","symlink","copy","view","operation"]})
            }
            "digest" => json!({"type":"string", "pattern":"^[0-9a-f]{64}$"}),
            "task" => {
                json!({"type":"string", "description":"Opaque process-local task ID; grants no access."})
            }
            _ => panic!("undocumented path parameter: {name}"),
        };
        json!({"name":name,"in":"path","required":true,"schema":schema})
    }
    pub(crate) fn endpoint<Q: JsonSchema, R: JsonSchema>(
        &mut self,
        method: &str,
        path: &str,
        id: &str,
        reply: Reply,
    ) {
        let query = self.input.subschema_for::<Q>().to_value();
        assert_eq!(
            query["additionalProperties"], false,
            "strict query DTO required"
        );
        let mut parameters = vec![];
        for part in path.split('/') {
            if let Some(name) = part.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
                parameters.push(self.path_parameter(name));
            }
        }
        assert_eq!(query["type"], "object", "query object");
        for (name, schema) in query["properties"].as_object().into_iter().flatten() {
            let required = query["required"]
                .as_array()
                .is_some_and(|fields| fields.contains(&json!(name)));
            parameters.push(json!({"name":name,"in":"query","required":required,
                "schema":non_null(schema.clone()), "style":"form", "explode":true}));
        }
        let error = self.output.subschema_for::<ErrorBody>();
        let mut responses = Map::new();
        for (status, description) in [
            (
                400,
                "Invalid request, unknown query field or invalid cursor.",
            ),
            (401, "Missing repository Bearer credential."),
            (
                403,
                "Access denied, including revoked credentials or disallowed Origin.",
            ),
            (
                404,
                "Object not committed in the selected snapshot or unknown route.",
            ),
            (405, "Unsupported method."),
            (408, "Native query canceled."),
            (
                409,
                "Select an operation, reselect after epoch/cursor reset, or prepare the reported snapshot index.",
            ),
            (410, "Index task expired or was lost on server restart."),
            (413, "Request or response resource limit exceeded."),
            (415, "Unsupported request media type or content encoding."),
            (503, "Busy, unavailable, corrupt or incomplete history."),
            (504, "Request or response deadline exceeded."),
        ] {
            responses.insert(
                status.to_string(),
                json!({"description":description,
                "content":{"application/json":{"schema":error}}}),
            );
        }
        let success = match reply {
            Reply::Json(status) => {
                responses.insert(
                    status.to_string(),
                    json!({"description":"Authorized result at the reported snapshot.",
                    "content":{"application/json":{"schema":self.output.subschema_for::<R>()}}}),
                );
                status
            }
            Reply::Events | Reply::ApplicationEvents => {
                let application = matches!(reply, Reply::ApplicationEvents);
                let id_schema = if application {
                    json!({"type":"string", "maxLength":128, "pattern":"^jse1:[0-9a-f]{32}:[0-9a-f]{32}:(0|[1-9][0-9]*)$"})
                } else {
                    event_id_schema()
                };
                parameters.push(json!({"name":"Last-Event-ID", "in":"header", "required":false,
                    "description":"Must agree with after when both are supplied.", "schema":id_schema}));
                for parameter in &mut parameters {
                    if parameter["name"] == "after" {
                        parameter["schema"] = id_schema.clone();
                    }
                }
                responses.insert("200".into(), json!({"description":"Bounded SSE stream. JSON data appears inside ready, repository-changed and reset frames. Authorized heartbeat comments do not advance IDs. Reset closes the stream. Resume the last fully parsed ID after EOF; post-header failures terminate the stream.",
                    "content":{"text/event-stream":{"schema":{"type":"string"},
                        "x-sse-data-schema":self.output.subschema_for::<R>(),
                        "x-sse-events": if application { json!({"ready":"ready", "changed":"changed", "reset":"reset"}) } else { json!({"ready":"ready", "repository-changed":"changed", "reset":"reset"}) },
                        "x-sse-id-schema":id_schema}}}));
                200
            }
            Reply::Raster => {
                let headers = json!({
                    "X-JJ-Store-Repository": {"schema": self.output.subschema_for::<m::RepositoryId>()},
                    "X-JJ-Store-Epoch": {"schema": self.output.subschema_for::<m::EpochId>()},
                    "X-JJ-Store-Position": {"schema": {"type":"integer", "minimum":0}},
                    "X-JJ-Store-Revision": {"schema": self.output.subschema_for::<m::RecordDigest>()},
                    "X-JJ-Store-Reaction-Asset": {"schema": self.output.subschema_for::<jj_store_service::collab_model::CollabObjectId>()}
                });
                let mut content = Map::new();
                for media in ["image/png", "image/jpeg", "image/gif", "image/webp"] {
                    content.insert(
                        media.into(),
                        json!({"schema":{"type":"string","format":"binary"}}),
                    );
                }
                responses.insert("200".into(), json!({"description":"Authorized retained raster. Source and static preview IDs are independent immutable assets. No byte ranges or external URLs; snapshot/content identity is in headers.", "headers": headers, "content":content}));
                200
            }
            Reply::Binary => {
                parameters.push(json!({"name":"Range", "in":"header", "required":false,
                    "schema":{"type":"string"}, "description":"One bytes=start-end, bytes=start- or bytes=-count range. Bounds are clamped to EOF after verifying the complete native file."}));
                for status in [200, 206] {
                    responses.insert(status.to_string(), json!({"description":"Verified binary attachment. Snapshot identity is in response headers. Chunks reauthorize access; errors after headers terminate delivery.",
                        "content":{"application/octet-stream":{"schema":{"type":"string","format":"binary"}}},
                        "headers":self.file_headers(status == 206)}));
                }
                responses.insert("416".into(), json!({"description":"Invalid or unsatisfiable byte range.",
                    "headers":{"Content-Range":{"schema":{"type":"string"},"description":"bytes */<full length>"}},
                    "content":{"application/json":{"schema":error}}}));
                200
            }
        };
        let mutation = path.contains("/mutations");
        let operation_id = if id == "collab_status" {
            format!("{id}_{}", path.split('/').nth(3).unwrap())
        } else {
            id.to_owned()
        };
        let mut operation = json!({"operationId":operation_id, "tags":["reads"],
            "description":"Requires current repository read permission. Unknown query fields are rejected. Source strings are untrusted data. Reads never reconcile or publish native operations.",
            "parameters":parameters, "responses":responses, "x-jj-store-query-schema":query,
            "security":[{"repositoryBearer":[]},{}]});
        if path.starts_with("/operator/") || path.contains("/agent-access") {
            operation["tags"] = json!(["administration"]);
            operation["security"] = json!([{"repositoryBearer":[]}]);
            operation["description"] = json!(if path == "/operator/access" {
                "Requires a current operator credential. Reports independent manage-agents, manage-configuration and manage-identities capabilities without requiring directory enrollment; grants no execution or repository authority."
            } else if path == "/operator/settings" {
                "Requires fresh manage-configuration operator permission on an authenticated deployment. Reads and conditionally saves bounded service, protection and replication settings while workflow hosts and launch-owned infrastructure remain local-only. Saved changes require an explicit supported reload or restart."
            } else if path.starts_with("/operator/") {
                "Requires fresh manage-agents operator permission on an authenticated native deployment. Reads saved and effective definitions and enrolled principals. Conditional saves replace only remote_agents in the private TOML file; activation requires a server restart. Unknown saves must be checked by reading saved state, never blindly replayed."
            } else {
                "Requires current native repository Admin permission. Write onboarding requires an enrolled credential for the specified principal. Retain the exact request identity, snapshot and intent; status checks the original native receipt without resubmitting. Agent sharing and installation enrollment remain independent."
            });
        }
        if mutation {
            operation["tags"] = json!(["mutations"]);
            operation["description"] = json!(
                "Requires current repository write permission, including status. Strict typed commands only. Preview does not publish. Apply may return outcome_unknown; status not_known never proves rejection. Retain the original request ID across every retry or transport failure. Request bytes are capped at 524288. Stale snapshots, bookmark expectations, multiple heads and changed intent return distinct 409 codes; protected transitions return 403. Browser mutation work remains deferred."
            );
            operation["responses"]["409"]["description"] = json!(
                "stale_snapshot, stale_bookmark, stale_conflict, protected_transition, reconciliation_required, no_changes, epoch_changed or intent_conflict. No publication by this rejected attempt."
            );
        }
        if path.ends_with("/search") || path.ends_with("/search/status") {
            operation["tags"] = json!(["search"]);
            operation["description"] = json!(
                "Requires current repository read permission. Only explicitly configured repositories advertise search. Search pins a native view and Tantivy generation, reauthorizes every page, and never publishes. q is required; at_op selects visible-commit mode, historical mode is explicit. All query inputs must match a continuation. Minimum-position waits are bounded; 409 index_lag includes authorized search_status. Expired/restarted cursors require reset. Indexed positions are distinct from current repository positions. Source strings are untrusted data."
            );
            operation["responses"]["501"] = json!({"description":"Search is not configured for this repository.", "content":{"application/json":{"schema":error}}});
            operation["responses"]["409"]["description"] = json!(
                "index_lag with search_status, select_operation with heads, cursor_reset or epoch_changed."
            );
            operation["responses"]["503"]["description"] =
                json!("search_not_ready, busy, unavailable, corrupt_index, or incomplete history.");
        }
        if path.contains("/work") {
            operation["tags"] = json!(["work"]);
            operation["description"] = json!(
                "Home-authorized native project/task metadata. Reads retain an immutable WorkStore root across query-bound opaque continuations. Commands derive authenticated actors and return durable receipts; unknown outcomes retain request IDs. Opening linked code requires separate target repository access. WorkStore origin replication is unsupported."
            );
            operation["responses"]["409"]["description"] =
                json!("stale_work, cursor_reset, intent_conflict or work_replication_unsupported.");
        } else if path.contains("/reviews/commands") {
            operation["tags"] = json!(["collaboration"]);
            operation["description"] = json!(
                "Requires current repository write permission. The authenticated session supplies the actor and repository-bound publication identity. Apply returns a manifest-selected durable receipt or outcome_unknown; status reauthorizes and returns that receipt after restart. not_known never proves rejection. Stale review preconditions, changed retries and cross-principal identities fail without publication."
            );
            operation["responses"]["409"]["description"] = json!(
                "stale_review, thread_resolved, thread_open, or intent_conflict. No publication by this rejected attempt."
            );
        } else if path.ends_with("/reviews/activity") {
            operation["tags"] = json!(["collaboration"]);
            operation["description"] = json!(
                "Requires current repository read permission. Returns count and maximum accepted event timestamp for the first bounded radix-ordered thread window of one admitted immutable ReviewStore root. threads_partial indicates an incomplete repository count and sampled timestamp. Contains no presentation or continuation, never dispatches or publishes."
            );
        } else if path.contains("/agent/") || path.contains("/reviews/") {
            operation["tags"] = json!(["collaboration"]);
            operation["description"] = json!(
                "Requires current repository read permission. Rows resolve from one immutable AgentStore or ReviewStore root. Signed process-local continuations retain that exact root and page size, reauthorize every page, and reset after expiry, restart or epoch replacement. Reads never dispatch an agent or publish repository state."
            );
            operation["responses"]["409"]["description"] = json!(
                "cursor_reset after expiry, process restart, or repository epoch replacement."
            );
        }
        if path.contains("/threads") && !path.contains("/reviews/")
            || path.contains("/reactions/")
            || path.contains("/reaction-emojis")
            || path.contains("/reaction-assets/")
        {
            operation["tags"] = json!(["collaboration"]);
            operation["description"] = json!(
                "Current repository permission is checked for every request. Commands and status require Write; all other routes require Read. Authenticated actors and publication identities are service-derived. Signed pages bind complete captured roots, viewer, exact query and page size; expiry/restart returns cursor_reset. Retain original request IDs after outcome_unknown; not_known never proves rejection. Native code writes require reducer 3; WorkStore homes retain their frozen origin ledger. Reads and imports never execute agents."
            );
            operation["responses"]["409"]["description"] = json!(
                "cursor_reset, stale_collaboration, intent_conflict or collaboration_replication_unsupported. No latest-state fallback or automatic retry."
            );
        }
        if path == "/repos/{repo}/reaction-emojis/{emoji_id}" {
            operation["requestBody"] = json!({"required":true, "description":"At most 2097152 encoded bytes; only bounded PNG/JPEG/GIF/WebP are admitted. Static preview is retained by the service.", "content":{"application/octet-stream":{"schema":{"type":"string","format":"binary"}}}});
        }
        if path == "/directory/image-uploads/{request_id}" {
            operation["description"] = json!(
                "Requires an enrolled personal identity or LocalTrusted administrator before reading bytes. Normalizes large PNG/JPEG/GIF/WebP avatars to at most 512 by 512 pixels, preserving aspect ratio and EXIF orientation. Images already within retained-media limits keep their exact bytes; resized animations become static. Returns an actor-bound durable receipt; replay retains the original request ID and original source bytes. Saving the profile is a separate mutation."
            );
            operation["requestBody"] = json!({"required":true,"description":"At most 20 MiB of source bytes; at most 8192 pixels per dimension and 16 megapixels decoded. Retained output remains at most 2 MiB and 512 by 512 pixels.","content":{"application/octet-stream":{"schema":{"type":"string","format":"binary"}}}});
        }
        if path.starts_with("/repos/{repo}/agent/history-imports") {
            operation["tags"] = json!(["agent-history"]);
            operation["security"] = json!([{"repositoryBearer":[]},{"browserSession":[]}]);
            operation["description"] = json!(
                "Authenticated native repository Write is required for every request. Source uploads are bounded and temporary. Only exact confirmed sanitized previews can publish imported AgentStore snapshots."
            );
            operation["responses"]["404"]["description"] = json!(
                "The preview expired or is inaccessible, or the request is not known. Unknown status does not prove non-publication."
            );
            operation["responses"]["409"]["description"] =
                json!("hosted_history_intent_conflict or hosted_history_busy.");
            operation["responses"]["503"]["description"] = json!(
                "Import unavailable or outcome unknown. Preserve the original request identity."
            );
            if method == "post" && path.ends_with("/preview") {
                operation["requestBody"] = json!({"required":true,"content":{"application/octet-stream":{"schema":{"type":"string","format":"binary"}}}});
            }
        }
        if path.ends_with("/conflict-uploads") {
            operation["tags"] = json!(["mutations"]);
            operation["description"] = json!(
                "Requires current repository write permission before body consumption. Binary staging only; never publishes history. Binding must name the exact current single-head snapshot and a committed target. Repeating identical bytes/binding returns the same scoped handle. Deadline or unavailable responses permit safe re-upload; no mutation receipt is created. Upload limits are advertised by capabilities."
            );
            operation["requestBody"] = json!({"required":true,"content":{"application/octet-stream":{"schema":{"type":"string","format":"binary"}}}});
        }
        let mut item = json!({method:operation});
        if method == "get" {
            let mut head = operation;
            head["operationId"] = json!(format!("{operation_id}_head"));
            head["description"] = json!(
                "Runs the same authorized GET validation and drops the body. No JSON, binary bytes or SSE frames are returned."
            );
            for response in head["responses"].as_object_mut().unwrap().values_mut() {
                response.as_object_mut().unwrap().remove("content");
            }
            assert!(head["responses"].get(success.to_string()).is_some());
            item["head"] = head;
        }
        let existing = self
            .paths
            .entry(format!("/v1{path}"))
            .or_insert_with(|| json!({}));
        for (method, operation) in item.as_object().unwrap() {
            assert!(
                existing
                    .as_object_mut()
                    .unwrap()
                    .insert(method.clone(), operation.clone())
                    .is_none(),
                "duplicate route method"
            );
        }
    }
    pub(crate) fn public_endpoint<Q: JsonSchema, R: JsonSchema>(
        &mut self,
        method: &str,
        path: &str,
        id: &str,
        reply: Reply,
    ) {
        self.endpoint::<Q, R>(method, path, id, reply);
        let item = self.paths.get_mut(&format!("/v1{path}")).unwrap();
        for operation in item.as_object_mut().unwrap().values_mut() {
            operation["security"] = json!([{}]);
            operation["description"] = json!(
                "Transport-protected deployment bootstrap. Exact authority, protocol-version, Origin and Fetch Metadata checks apply before this response. LocalTrusted repository entries are installation-owned discovery metadata, never repository authority. Authenticated deployments expose no repository catalog."
            );
        }
    }
    pub(crate) fn browser_session_endpoint<Q: JsonSchema, R: JsonSchema>(
        &mut self,
        method: &str,
        path: &str,
        id: &str,
    ) {
        self.endpoint::<Q, R>(method, path, id, Reply::Json(200));
        let item = self.paths.get_mut(&format!("/v1{path}")).unwrap();
        for verb in if method == "get" {
            vec!["get", "head"]
        } else {
            vec![method]
        } {
            let operation = item.get_mut(verb).unwrap();
            operation["tags"] = json!(["sessions"]);
            let public_passkey = matches!(
                path,
                "/session/passkeys/authenticate/start" | "/session/passkeys/authenticate/finish"
            );
            operation["security"] = if method == "post" && (path == "/session" || public_passkey) {
                json!([{}, {"browserSession":[]}])
            } else {
                json!([{"browserSession":[]}])
            };
            operation["description"] = json!(match (method, path) {
                ("get", "/session") =>
                    "Reports whether the opaque first-party browser session is current. The server resolves the Secure, HttpOnly cookie to repository credentials; bearer material is never returned to the browser.",
                ("post", "/session") =>
                    "Exchanges one repository Bearer credential for a new opaque first-party browser session after proving repository access. An existing browser session is rotated. The credential is accepted only in this bounded JSON body and is not retained by the web client.",
                ("post", "/session/logout") =>
                    "Revokes the presented opaque first-party browser session and expires its Secure, HttpOnly cookie. Repository Bearer credentials remain independently revocable.",
                ("post", "/session/passkeys/authenticate/start") =>
                    "Starts a bounded, single-use WebAuthn ceremony for a registered passkey. Available only for an HTTPS public origin or http://localhost development origin; no browser session is required.",
                ("post", "/session/passkeys/authenticate/finish") =>
                    "Finishes one WebAuthn ceremony, reauthorizes the passkey's encrypted bearer credential through current repository discovery, rotates any presented browser session and sets the ordinary opaque session cookie.",
                ("get", "/session/passkeys") =>
                    "Lists bounded labels and creation times for passkeys bound to the current browser session credential. Public keys and bearer material are never returned.",
                ("post", "/session/passkeys/register/start") =>
                    "Starts passkey registration for the current authenticated browser session. The bounded single-use ceremony remains only in server memory.",
                ("post", "/session/passkeys/register/finish") =>
                    "Finishes passkey registration and stores the public key plus an encrypted binding to the current bearer credential in private installation state outside repositories.",
                ("post", "/session/passkeys/revoke") =>
                    "Revokes one passkey owned by the current browser session credential without revoking that underlying bearer credential or other sessions.",
                _ => unreachable!("unknown browser-session contract"),
            });
            operation["responses"]["401"]["description"] = json!(if method == "post"
                && matches!(path, "/session" | "/session/passkeys/authenticate/finish")
            {
                "The supplied repository credential is missing, invalid, expired or revoked."
            } else {
                "The opaque browser session is missing, expired or revoked."
            });
        }
    }
    pub(crate) fn local_endpoint<Q: JsonSchema, R: JsonSchema>(
        &mut self,
        method: &str,
        path: &str,
        id: &str,
    ) {
        self.endpoint::<Q, R>(method, path, id, Reply::Json(200));
        let item = self.paths.get_mut(&format!("/v1{path}")).unwrap();
        for verb in if method == "get" {
            vec!["get", "head"]
        } else {
            vec![method]
        } {
            let operation = item.get_mut(verb).unwrap();
            operation["security"] = json!([{}]);
            operation["tags"] = json!(["local"]);
            operation["description"] = json!(
                "LocalTrusted loopback administration only. Exact protocol, authority, Origin and Fetch Metadata admission applies before reading or changing device state. Filesystem code queries pin an explicit operation and never publish heads, refs or checkout files. Registration and collaboration writes retain original request identities for unknown outcomes and replay."
            );
        }
    }

    pub(crate) fn local_events<R: JsonSchema>(&mut self, path: &str, id: &str) {
        self.local_endpoint::<routes::Empty, R>("get", path, id);
        let schema = self.output.subschema_for::<R>().to_value();
        let operation = self
            .paths
            .get_mut(&format!("/v1{path}"))
            .unwrap()
            .get_mut("get")
            .unwrap();
        operation["responses"]["200"]["description"] = json!(
            "Bounded LocalTrusted freshness stream; no durable replay cursor. Compare ready heads and companion ref against the retained display selection after reconnect. Only explicit refresh changes that selection."
        );
        operation["responses"]["200"]["content"] = json!({"text/event-stream":{
            "schema":{"type":"string"}, "x-sse-data-schema":schema,
            "x-sse-events":{"ready":"ready", "repository-changed":"changed"}
        }});
    }

    pub(crate) fn local_agent_events<Q: JsonSchema, R: JsonSchema>(
        &mut self,
        path: &str,
        id: &str,
    ) {
        self.local_endpoint::<Q, R>("get", path, id);
        let schema = self.output.subschema_for::<R>().to_value();
        let operation = self
            .paths
            .get_mut(&format!("/v1{path}"))
            .unwrap()
            .get_mut("get")
            .unwrap();
        operation["responses"]["200"]["description"] = json!(
            "Bounded live execution activity. Sequence cursors select sanitized device journal events; committed flags report AgentStore publication separately. Reconnect from the last delivered sequence; no command replay."
        );
        operation["responses"]["200"]["content"] = json!({"text/event-stream":{
            "schema":{"type":"string"}, "x-sse-data-schema":schema,
            "x-sse-events":{"agent-activity":"activity"}
        }});
    }

    pub(crate) fn body<T: JsonSchema>(&mut self, path: &str, method: &str) {
        let operation = self.paths.get_mut(path).unwrap().get_mut(method).unwrap();
        operation["requestBody"] = json!({"required":true,
            "content":{"application/json":{"schema":self.input.subschema_for::<T>()}}});
    }
    fn file_headers(&mut self, partial: bool) -> Value {
        let mut headers = json!({
            "Content-Disposition":{"schema":{"type":"string"}, "description":"attachment; filename=\"<file ID>.bin\""},
            "Accept-Ranges":{"schema":{"const":"bytes"}},
            "Content-Length":{"schema":{"type":"string", "pattern":"^[0-9]+$"}},
            "x-jj-store-repository":{"schema":self.output.subschema_for::<m::RepositoryId>()},
            "x-jj-store-epoch":{"schema":self.output.subschema_for::<m::EpochId>()},
            "x-jj-store-operation":{"schema":self.output.subschema_for::<m::OperationId>()},
            "x-jj-store-position":{"schema":{"type":"string", "pattern":"^[0-9]+$"}},
            "x-jj-store-revision":{"schema":{"type":"string", "pattern":"^[0-9]+$"}}
        });
        if partial {
            headers["Content-Range"] = json!({"schema":{"type":"string"},"description":"bytes <start>-<inclusive end>/<full length>"});
        }
        headers
    }
    fn finish(mut self) -> Value {
        assert!(
            self.input.definitions().is_empty(),
            "recursive input schemas require explicit separate naming"
        );
        json!({"openapi":"3.1.0", "jsonSchemaDialect":"https://json-schema.org/draft/2020-12/schema",
            "info":{"title":"jj-store application API", "version":"1.0.0", "license":{"name":"Apache-2.0","identifier":"Apache-2.0"},
                "description":"Native JJ read and typed mutation contracts. Access is deployment-dependent: authenticated deployments accept repository Bearer credentials and first-party opaque browser sessions, while LocalTrusted installations admit only protected literal-loopback requests and bind an installation principal. Bearer material never appears in paths, query strings or browser cookies. Shared browser deployments require HTTPS. Numeric JSON values retain Rust widths: clients must handle precision beyond JavaScript safe integers explicitly."},
            "servers":[{"url":"/"}], "tags":[{"name":"reads"},{"name":"mutations"},{"name":"search"},{"name":"collaboration"},{"name":"sessions"}],
            "security":[],
            "x-jj-store-access-policies":["authenticated","local_trusted"],
            "paths":self.paths,
            "components":{"securitySchemes":{"repositoryBearer":{"type":"http","scheme":"bearer","description":"Revocable repository-scoped token; read routes require read permission, mutation routes require write permission."},
                "browserSession":{"type":"apiKey","in":"cookie","name":crate::browser_session::COOKIE,"description":"Opaque Secure, HttpOnly, SameSite=Strict first-party session. Server-side state resolves to repository credentials and expires after seven days."}},
                "schemas":self.output.take_definitions(true)}})
    }
}
fn event_id_schema() -> Value {
    json!({"type":"string","maxLength":128,"pattern":"^v1:[0-9a-f]{32}:[0-9a-f]{32}:(0|[1-9][0-9]*)$",
        "description":"Committed replay cursor, not a credential. Position must fit u64."})
}
/// Query parameters can be omitted but cannot encode a JSON null value.
fn non_null(mut value: Value) -> Value {
    if let Some(types) = value.get_mut("type").and_then(Value::as_array_mut) {
        types.retain(|t| t != "null");
        if types.len() == 1 {
            value["type"] = types[0].clone();
        }
    }
    if let Some(options) = value.get_mut("anyOf").and_then(Value::as_array_mut) {
        options.retain(|v| v.get("type") != Some(&json!("null")));
        if options.len() == 1 {
            let mut selected = options[0].as_object().unwrap().clone();
            value.as_object_mut().unwrap().remove("anyOf");
            selected.extend(value.as_object().unwrap().clone());
            value = json!(selected);
        }
    }
    value
}
/// Deterministic, credential-free generation. No listener or object store is opened.
pub fn openapi() -> Value {
    let mut document = Document::new();
    routes::document(&mut document);
    crate::browser_session::document(&mut document);
    crate::application_events::document(&mut document);
    crate::local_browser::document(&mut document);
    crate::capture_management::document(&mut document);
    crate::hosted_history::document(&mut document);
    crate::agent_execution::document(&mut document);
    crate::connections::document(&mut document);
    crate::remote_agents::document(&mut document);
    crate::agent_administration::document(&mut document);
    crate::operator_settings::document(&mut document);
    crate::agent_access::document(&mut document);
    crate::runtime_reload::document(&mut document);
    crate::server_settings::document(&mut document);
    crate::directory::document(&mut document);
    document.finish()
}

#[cfg(test)]
mod capture_tests;
#[cfg(test)]
#[path = "contract/review_tests.rs"]
mod review_tests;
#[cfg(test)]
mod tests;
