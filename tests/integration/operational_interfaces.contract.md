---
document_id: "SDB-DOC-EDB5D49837C4442C68B4"
title: "Contract: tests/integration/operational_interfaces.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/integration/operational_interfaces.rs"
contract_level: 5
design_path: "tests/integration/operational_interfaces.contract.md"
implementation_path: "tests/integration/operational_interfaces.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EDB5D49837C4442C68B4-R154-01","REQ-EDB5D49837C4442C68B4-R154-02","REQ-EDB5D49837C4442C68B4-R193-01","REQ-EDB5D49837C4442C68B4-R196-01","REQ-EDB5D49837C4442C68B4-R197-01"]
test_ids: ["TEST-EDB5D49837C4442C68B4-440AC05233","TEST-EDB5D49837C4442C68B4-88F5CC3D8B","TEST-EDB5D49837C4442C68B4-99608A2A07","TEST-EDB5D49837C4442C68B4-R154-01","TEST-EDB5D49837C4442C68B4-R154-02","TEST-EDB5D49837C4442C68B4-R193-01","TEST-EDB5D49837C4442C68B4-R196-01","TEST-EDB5D49837C4442C68B4-R197-01"]
referenced_requirement_ids: ["P067","P068","P069","P070","P099"]
prior_document_sha256: "4d7917a8c97ca3ab5e0c6e0d6021ce3a8665a76c187fdded6c27537a7a827498"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f763183144b79813af887c83c16fb7a5d1fb5dd45af161d0915d6880536caefb"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-EDB5D49837C4442C68B4-99608A2A07"],"verification":["TEST-EDB5D49837C4442C68B4-99608A2A07"]}}
paired_requirement_tests: [{"requirement":"REQ-EDB5D49837C4442C68B4-R154-01","test":"TEST-EDB5D49837C4442C68B4-R154-01","status":"NotRun"},{"requirement":"REQ-EDB5D49837C4442C68B4-R154-02","test":"TEST-EDB5D49837C4442C68B4-R154-02","status":"NotRun"},{"requirement":"REQ-EDB5D49837C4442C68B4-R193-01","test":"TEST-EDB5D49837C4442C68B4-R193-01","status":"NotRun"},{"requirement":"REQ-EDB5D49837C4442C68B4-R196-01","test":"TEST-EDB5D49837C4442C68B4-R196-01","status":"NotRun"},{"requirement":"REQ-EDB5D49837C4442C68B4-R197-01","test":"TEST-EDB5D49837C4442C68B4-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P067–P070 exact operational channels, terminal schema and scoped observability."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"actual CLI/REST terminal protocol, hosted diagnostics held."}
approved_design_scopes: ["VERIFY-OPERATIONAL_INTERFACES: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/operational_interfaces.rs

**Proposed test source, design only.** Owner: testkit. [P067](../../docs/implementation/295-p067-cli-machine-output.md) · [P068](../../docs/implementation/296-p068-rest-stream-terminal.md) · [P069](../../docs/implementation/297-p069-admin-health-surface.md) · [P070](../../docs/implementation/298-p070-observability-redaction-and-counters.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Independent integration oracles (R082)

Issue identical authorized operation via qualified CLI and REST projections. Compare admitted scope, typed outcome, and preserved exact value; compare error classes separately from display rendering. A transport status or human success string cannot replace authoritative result evidence.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M36-026](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m36-026), [M39-243](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-243), [M39-244](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-244), [M39-254](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-254), [M39-255](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-255).

From one authorized operational event, compare structured source, CLI/Studio rendering where qualified, and a doc/runbook example's reproduced typed verdict without leaking hidden input, token, or key. Freeze command contract, generator/Studio version and source evidence. Unsupported visualization or stale docs do not become product telemetry or successful operator instructions.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Bind operator-formatted and machine-readable outcomes independently to original scoped result. Stage a known committed transaction whose acknowledgement was lost; through a fresh CLI/REST invocation show explicit resolve outcome only upon current authority, preserving prior Unknown in logs as distinct event. Neither HTTP transport success nor human progress represents dispatch or durability by itself.

## Paired interface R092 · V11

[Integration rule V11](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v11) · [Counterpart](../../tests/integration/subscription_restart.contract.md).

V11 operator half: console/API status when transport reply is lost shows unresolved progress, without advancing durable cursor from last printed batch. An entitled reconnect through independent status path reports verified checkpoint C until fresh lease acknowledges B; then exposes that exact new verified state. Unsupported resolver or denied scope is not Complete and reveals no private positions.

## Implementation acceptance R095-TESTS-24

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B24 setup: CLI/REST permitted projection of same durable-capable operation after lost response. Interrupt at caller timeout before known canonical resolution. Report submitted/unknown according to proven authority, never successful mutation from process exit code or HTTP success. Fresh authorized lookup can return original receipt without duplicate Apply; clear ephemeral connection state only. Emit local response and outcome separately.

## End-to-end schedule R100-V08-2

[Implementation schedule V08](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v08) · [Step 1](../../tests/integration/outbox_interchange_and_federation.contract.md#end-to-end-schedule-r100-v08-1) · [Step 3](../../tests/integration/sdk_compatibility.contract.md#end-to-end-schedule-r100-v08-3). Documentary acceptance only; not executed.

V08 controlled fault: close client/observer after authoritative effect but before local receipt progress, and reopen new scope before any Apply. Authorized D may resolve same O; D2 cannot use O's proof for its own settlement. Inaccessible outcome remains unknown/no protected reply; release connection handles, retain unresolved progress without auto-redelivery-as-write. Scenario NotRun.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R100-V08-2 associate exact adapter target and original scoped O to independently confirmed destination decision, then capture reply loss and fresh D/D2 handles. Authorized D resolves same outcome; D2 cannot advance settlement or dispatch fresh effect through original identity. Missing pre-reconnect transmission or authoritative receipt witness is Incomplete, not validated by successful HTTP or display outcome.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require separately admitted transport/session and durable resolver through samueldb-server/src/request.rs and samueldb-client/src/transaction.rs before comparing operator projections. Freeze expected typed outcomes and display mappings independently, then exercise allowed command path and original receipt lookup with fresh current scope. Operator documentation reads machine and human evidence separately; missing actual outcome projection or dispatch observer blocks readiness instead of treating HTTP/process status as decision.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R100-V08-2: after response loss report unknown until qualified original Resolve; known local timeout alone is not abort. Reached automatic new Apply, overwrite of authoritative disposition or disclosure to D2 is Fail. Missing actual effect/attempt correlation observer is Incomplete. Preserve scoped source/receipt evidence and close ephemeral resources only; rerun isolated matching tuple with independent current authorization.

## Master clause reconciliation R117 M50-012

[Pinned master clause M50-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2992-L2992) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m50-012). Reviewed-partial; design only, runtime NotRun.

Observability fixture owner contrasts process-local metric and scope-resolved decision after an acknowledged/known commit loses response and runtime restarts. Receipt lookup finds original outcome while recovery/retransmit must not increment new-process durable-decision counter. Attach process epoch and local attempt/receipt classification independently; operator status cannot be promoted to transaction authority or complete cross-epoch history.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later CLI/REST/administrative projections only under separately admitted backend path and user scope. Interface owner must preserve typed receipt/Unknown and read/write visibility evidence rather than infer from status code. Missing qualified resolver does not retry or turn timeout into abort; show exact supported status. Requalify adapter, endpoint and scope contract changes, without extending memory-only engine readiness to operations deployment.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Synthetic CLI/service projections consume actual scope and dispatch through samueldb-server/src/request.rs and matching receipt-resolution semantics via samueldb-client/src/transaction.rs when opted in. Harness may inspect status formatting but must not fill authoritative disposition from HTTP exit, local timeout or a direct store read. Missing current resolution/dispatch proof yields known transport outcome only, not VerifiedSuccess or an implied retry.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP24 receiver worksheet: same named qualified operation reached authoritative durable commit but client times out. CLI and REST must project unknown caller experience distinctly from known original decision only after authorized exact resolve. Retain independent transport status, typed operation disposition and one Apply effect count. Negative actor under different destination scope gets no protected old receipt and does not advance prefix. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L72: Dependency and authority boundary R129 | Review section |
| Does not own | L72: Dependency and authority boundary R129 | Review section |
| Requirements | L12: P099 · Contract-level requirement audit (R084) | Review section |
| Invariants | L34: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L1: Contract: tests/integration/operational_interfaces.rs | Review section |
| Behaviour | L1: Contract: tests/integration/operational_interfaces.rs | Review section |
| Integration | L1: Contract: tests/integration/operational_interfaces.rs | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L34: literal candidate | Review context |
| Resource safety | L56: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L54: Failure decisions R115 | Review section |
| Recovery | L54: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R125 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/operational_interfaces.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L12: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-EDB5D49837C4442C68B4-440AC05233 | 5 | evidence_group |
| TEST-EDB5D49837C4442C68B4-88F5CC3D8B | 42 | evidence_group |
| TEST-EDB5D49837C4442C68B4-99608A2A07 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R087; L23: Bind operator-formatted and machine-readable outcomes independently to original scoped result. Stage a known committed transaction whose acknowledgement was lost; through a fresh CLI/REST invocation show explicit resolve outcome only upon current authority, preserving prior Unknown in logs as distinct event. Neither HTTP transport success nor human progress represents dispatch or durability by itself. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R129; L77: Synthetic CLI/service projections consume actual scope and dispatch through samueldb-server/src/request.rs and matching receipt-resolution semantics via samueldb-client/src/transaction.rs when opted in. Harness may inspect status formatting but must not fill authoritative disposition from HTTP exit, local timeout or a direct store read. Missing current resolution/dispatch proof yields known transport outcome only, not VerifiedSuccess or an implied retry.; existing IDs TEST-EDB5D49837C4442C68B4-99608A2A07 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R115; L59: R100-V08-2: after response loss report unknown until qualified original Resolve; known local timeout alone is not abort. Reached automatic new Apply, overwrite of authoritative disposition or disclosure to D2 is Fail. Missing actual effect/attempt correlation observer is Incomplete. Preserve scoped source/receipt evidence and close ephemeral resources only; rerun isolated matching tuple with independent current authorization. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R133; L83: VP24 receiver worksheet: same named qualified operation reached authoritative durable commit but client times out. CLI and REST must project unknown caller experience distinctly from known original decision only after authorized exact resolve. Retain independent transport status, typed operation disposition and one Apply effect count. Negative actor under different destination scope gets no protected old receipt and does not advance prefix. NotRun.; existing IDs TEST-EDB5D49837C4442C68B4-99608A2A07 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic scoped authoritative command/effect outcome → separate CLI/REST representation and transport observations.

Controlling and related design paths: [request.contract.md](../../crates/samueldb-server/src/request.contract.md) · [transaction.contract.md](../../crates/samueldb-client/src/transaction.contract.md) · [output.contract.md](../../crates/samueldb-cli/src/output.contract.md).

### Normative behaviour and paired acceptance

**REQ-EDB5D49837C4442C68B4-R154-01.** MUST preserve unknown outcome through response loss until original authorized Resolve

**TEST-EDB5D49837C4442C68B4-R154-01 (NotRun; verifies REQ-EDB5D49837C4442C68B4-R154-01).** NotRun: Known committed transaction loses response; first output Unknown, later matching authorized resolution gives definitive original receipt while prior event remains unknown at that time.

**REQ-EDB5D49837C4442C68B4-R154-02.** MUST reject unauthorized destination resolution and no fresh Apply based on HTTP or local timeout

**TEST-EDB5D49837C4442C68B4-R154-02 (NotRun; verifies REQ-EDB5D49837C4442C68B4-R154-02).** NotRun: Reroute status request to D2 with syntactically valid HTTP; verify no protected receipt or automatic new dispatch despite successful transport.

### Applicability and remaining decisions

Offline command integration fixtures; formatting/HTTP not durable effect authority.

**Open before D4:** Actual attempt/dispatch/receipt correlation and independent current scope remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Distinguish stdout framing, REST stream terminal, health and internal redaction from business authority. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [295-p067-cli-machine-output.md](../../docs/implementation/295-p067-cli-machine-output.md) · [296-p068-rest-stream-terminal.md](../../docs/implementation/296-p068-rest-stream-terminal.md) · [297-p069-admin-health-surface.md](../../docs/implementation/297-p069-admin-health-surface.md) · [298-p070-observability-redaction-and-counters.md](../../docs/implementation/298-p070-observability-redaction-and-counters.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md).

**REQ-EDB5D49837C4442C68B4-R193-01.** A successful transport response or health result MUST not stand in for a durable owner receipt or terminal stream completeness.

**TEST-EDB5D49837C4442C68B4-R193-01 (NotRun; verifies REQ-EDB5D49837C4442C68B4-R193-01).** Emit two stream items then interrupt before terminal; no Complete status. Separately render owner UnknownOutcome in machine-output fixture and confirm program does not print success; redacted diagnostic omits private field, health stays independently scoped. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P067–P070 exact operational channels, terminal schema and scoped observability..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

OBS0-SCALAR typed fixture diagnostics and health/redaction evidence only. New independently proposed verification-only attachment: existing source tests/integration/operational_interfaces.rs as one private child module of crates/samueldb-observability/src/lib.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector obs0-scalar (default-off, no combined selectors). Path relative to declaring source directory ../../../tests/integration/operational_interfaces.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-observability/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-observability/src/lib.contract.md) · [health.contract.md](../../crates/samueldb-observability/src/health.contract.md).

**REQ-EDB5D49837C4442C68B4-R196-01.** Delivery failure and owner committed state MUST not be collapsed, health observation must not become writer permission.

**TEST-EDB5D49837C4442C68B4-R196-01 (NotRun; verifies REQ-EDB5D49837C4442C68B4-R196-01).** NotRun: Valid Terminal Committed + Failed delivery retains both; latency None distinct Some(0). Expected G2 actual G1 all true Stale; matching G2 with unresolved recovery Unknown => Unresolved, all true ObservedReady only. Independent state tuple, no live collector/service or receipt fabrication. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** actual CLI/REST terminal protocol, hosted diagnostics held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/operational_interfaces.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-OPERATIONAL_INTERFACES. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-EDB5D49837C4442C68B4-R197-01.** Preserve exact approved role tests/integration/operational_interfaces.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-EDB5D49837C4442C68B4-R197-01 (NotRun; verifies REQ-EDB5D49837C4442C68B4-R197-01).** RV197-APPROVAL: compare exact tests/integration/operational_interfaces.contract.md membership and scope VERIFY-OPERATIONAL_INTERFACES with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev233 — isolated registered synthetic source roles

**REQ-EDB5D49837C4442C68B4-R233-01.** Exact private OBS0-SCALAR only test attachment; exercises counted signal duplicate/stale/redaction, latency None vs zero, independent committed/delivery and current health states, close dedup and None validation. Source selected only in independent scratch graph; ordinary workspace activation is held.

**TEST-EDB5D49837C4442C68B4-R233-01 (NotRun in design; verifies REQ-EDB5D49837C4442C68B4-R233-01).** Exercise matching selected local fixture and negative feature/custody controls; retain actual separate execution evidence. No hosted or production qualification.
