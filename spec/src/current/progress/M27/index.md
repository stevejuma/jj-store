# M27 remote server connections and authenticated agents

| ID  | Status      | Depends | Requirements                       | Gate                                                                      | Next                                                                     | Evidence                                                                                                                                                                                                                                                                                                                                                                                                                                            |
| --- | ----------- | ------- | ---------------------------------- | ------------------------------------------------------------------------- | ------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| M27 | In progress | M24,M26 | JST-SEC-009,JST-API-011,JST-UI-022 | Isolated connections, delegated execution and cold Linux/macOS acceptance | Qualify Linux real-storage, desktop delivery and other provider profiles | E-REMOTE-AGENTS-001,E-REMOTE-AGENTS-002,E-REMOTE-INTEGRATION-001,E-REMOTE-LAND-001,E-SERVER-CONTROLS-001,E-SERVER-CONTROLS-002,E-REMOTE-ADMIN-001,E-APP-RELOAD-001,E-WORKFLOW-SETTINGS-001,E-RUNNER-ENVIRONMENT-001,E-APPLICATION-MENU-001,E-SERVER-ADMIN-001,E-PASSKEY-AUTH-001,E-PASSKEY-AUTH-CI-001,E-AUTHENTICATED-UI-POLISH-001,E-AUTHENTICATED-UI-POLISH-CI-001,E-HOSTED-PARITY-001,E-CI-HTTP-CONTRACT-INVENTORY-001,E-CI-HTTP-DOC-REVIEW-001 |

Implementation was rebased onto the current default workspace, preserving its
directory/avatar normalization and grouped Settings work. Integration and
inherited cleanup are recorded in E-REMOTE-INTEGRATION-001 and
E-LEDGER-CLEANUP-001. E-REMOTE-LAND-001 records landing in default, retiring
remote-agents and restarting main with all four existing repositories retained.
Real storage, installed agents, desktop/browser cold runs and each platform gate
require separate evidence.

The gateway, scoped production owners, authenticated execution/delegation and
cold production-App fixture checks pass. E-REMOTE-AGENTS-002 adds macOS cold
built-App and two-instance real RustFS acceptance with a deterministic ACP
process: live gateway freshness, directory/avatar isolation, native publication,
independent grant revocation, installation fencing and exact restart recovery.
This qualifies that integration slice, not installed providers, Linux real
storage or desktop delivery. The production freshness Origin regression is
recorded with its failing before state and passing correction. The inherited
dialog stories, source-limit violations and malformed historical metadata first
recorded in E-REMOTE-AGENTS-001 are repaired by the integration records.
Original evidence payloads and outcomes remain immutable. No platform or
provider gate is promoted by cleanup or deterministic ACP acceptance.

E-SERVER-CONTROLS-001 qualifies sidebar-matched server buttons, the two-entry
limit and horizontal-kebab overflow, and the shared Settings connection form.
Focused interaction/Axe, owner-history/guard checks and live main responsive
review pass. Switching, authorization, tokens, drafts and development data are
retained. M27 stays In progress; platform/provider and visual gates are
unchanged.

E-SERVER-CONTROLS-002 corrects compressed Add/More action sizing and moves the
connection introduction into the card header. Focused sizing, interaction and
accessibility acceptance passes; the existing M27 gates stay unchanged.

E-REMOTE-ADMIN-001 qualifies independent `manage-agents` configuration/sharing,
identity enrollment and explicit native Write onboarding. The cold built App
checks independent roles, drafts, mobile/Axe, reload, history and secret
non-persistence. Two disposable macOS real-RustFS servers exercise installed
Codex through the gateway: an isolated file edit, session publication, exact
restart recovery without prompt replay and identity revocation. This includes
the authenticated Agents/Threads route-restoration correction and compact
connection-dialog header spacing. Main development data remains retained.

M27 remains In progress. This installed macOS Codex slice does not qualify
Linux, desktop delivery, other providers, hostile-user sandboxing, automatic
home provisioning or Git transfer. Those gates remain separate; no visual
baseline is updated. E-APP-RELOAD-001 qualifies saved operational reload without
server restart, including current protection/sharing, retained capture and sync
owners, original-outcome recovery and cold production UI. The
[runtime reload review](runtime-reload-review.md) keeps M24/M27 In progress and
their independent platform/provider and visual gates unchanged.
E-WORKFLOW-SETTINGS-001 reviews M27 with status unchanged. LocalTrusted Admin
host configuration separates conditional saves from explicit workflows reload.
Shared native/HTTP admission and a CLI-owned optional runtime retain listeners,
journals and original uncertain work. Focused UI, activation and cold acceptance
qualify this configuration slice; provider, Forgejo protocol, additional
platform and visual baseline gates remain separate.

E-RUNNER-ENVIRONMENT-001 reviews M28/M27 with status unchanged. Version-2 runner
environments derive local identity and registered native attachments in the CLI
host; recorded jobs retain exact source selection. Explicit admission, legacy
configurations and uncertain journals remain guarded. Three-step
real-storage/cold-history acceptance, settings save/reload and focused
interaction/Axe qualify this slice. Live providers, Forgejo protocol, additional
platforms and approved visual baselines remain separate.

E-APPLICATION-MENU-001 reviews M27/M28 with status unchanged. One shared
Application menu moves from the desktop header to the mobile body toolbar;
Workflows follows Projects. Dialog/draft retention, original-outcome recovery
and keyboard focus have focused UI evidence. Reload authority, native execution
and independent provider/platform/visual gates remain unchanged.

E-SERVER-ADMIN-001 reviews M27 with status unchanged. One explicit
operator-scoped Admin grant aggregates the existing remote server capabilities
while repository Admin remains independently granted and LocalTrusted host
authority stays unavailable remotely. Hosted qualification and deployment are
recorded in that evidence; platform/provider/visual gates remain unchanged.

E-PASSKEY-AUTH-001 reviews M27 with status unchanged. Authenticated first-party
browsers can register, use and revoke passkeys while token login remains the
bootstrap/recovery route. Passkeys resolve an encrypted server-side token
binding and re-run current authorization before issuing the existing session
cookie. This browser-authentication slice does not qualify M27's remaining
platform, provider, real-storage, desktop-delivery or visual gates.

E-AUTHENTICATED-UI-POLISH-001 reviews M27 with status unchanged. Personal
Security presents passkeys as padded, icon-led settings rows with one divider
between surfaces, and the remote Agents directory suppresses an orphaned Unknown
activity label when no session or request exists. Authentication, authorization,
recovery, provider, storage, platform and visual gates are unchanged.

E-AUTHENTICATED-UI-POLISH-CI-001 closes the source-review fingerprint exposed by
hosted UI-input and Pages builds without changing that product behavior. The
exact documentation render passes; M27 and its independent platform, provider,
storage, desktop-delivery and visual gates remain unchanged.

E-HOSTED-PARITY-001 reviews M27 with status unchanged. Authenticated Settings
now exposes server-safe Server and Agents pages under independent operator
capabilities; the hosted bootstrap credential carries aggregate operator Admin,
and first-party images/archives include `lapis-acp` plus the paired custom JJ.
Local workflow hosts, filesystem/integration/device controls and independent
repository/execution grants remain unchanged. Focused UI, contract, authority,
configuration and release-tool checks qualify this parity slice; cold candidate
image, deployed `jj.ju.ma`, Linux real-storage, other providers, desktop
delivery and visual approval remain separate gates.

E-HOSTED-PARITY-CI-001 preserves that scope while keeping the shared remote
agent-administration controller inside the production line budget. Exact
architecture, controller and formatting reruns pass; M27 and its independent
image, deployment, platform, provider, storage and visual gates remain
unchanged.

E-HOSTED-PARITY-DOCS-001 documents the hosted Server and Agents Settings
surface, independent operator roles, retained LocalTrusted-only controls and
bundled execution resources. All affected documentation fingerprints and the
complete manual render pass; M27 and its independent image, deployment,
platform, provider, storage and visual gates remain unchanged.

E-HOSTED-PARITY-ASSET-001 reviews M27 with status unchanged. The hosted parity
bundle now groups its already-eager agent-administration helper with the mounted
application environment, retaining every lazy view and reviewed icon inside the
unchanged 256-entry and 16-KiB native inventory. Focused cold manifest and
dynamic-closure checks pass; exact-head CI, image publication, live deployment
and independent platform, provider, storage and visual gates remain open.

E-HOSTED-PARITY-REBASE-001 reviews M27 with status unchanged. Current-main
integration preserves merged passkey/history reviews and every hosted parity
change. Exact generated HTTP references now separate operator settings/access
from installation/device content so the complete indexed Help closure remains
inside unchanged asset bounds. Exact-head CI, image publication, live deployment
and independent platform, provider, storage, desktop-delivery and visual gates
remain open.

E-CI-HTTP-CONTRACT-INVENTORY-001 reviews M27 with status unchanged. The hosted
operator-settings route was already present in the generated OpenAPI contract;
the aggregate inventory test now counts that non-local path consistently with
its focused route assertion. Production contracts and formats remain unchanged.
Fresh exact-head CI and M27's independent deployment, platform, provider,
storage, desktop-delivery and visual gates remain open.

E-CI-HTTP-DOC-REVIEW-001 reviews M27 with status unchanged. The HTTP
documentation source fingerprint now acknowledges the aggregate test correction
after confirming that production routes and generated references are unchanged.
The complete manual closure passes locally; fresh Pages and exact-head CI remain
merge gates, while M27's independent deployment and product gates stay open.
<!-- generated-navigation -->

## Pages

- [Runtime reload review](runtime-reload-review.md)
- [M27 task histories](history/index.md)
