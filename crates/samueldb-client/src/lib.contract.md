---
document_id: "SDB-DOC-E128C97722A9DB318BBE"
title: "Rust contract: crates/samueldb-client/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-client/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-client/src/lib.contract.md"
implementation_path: "crates/samueldb-client/src/lib.rs"
parent_contract: "docs/implementation/crates/client.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E128C97722A9DB318BBE-813FFB0E44","REQ-E128C97722A9DB318BBE-6D2BA34116","REQ-E128C97722A9DB318BBE-R154-01","REQ-E128C97722A9DB318BBE-R154-02","REQ-E128C97722A9DB318BBE-R193-01","REQ-E128C97722A9DB318BBE-R195-01","REQ-E128C97722A9DB318BBE-R196-01","REQ-E128C97722A9DB318BBE-R235-01"]
test_ids: ["TEST-E128C97722A9DB318BBE-A2E94225D0","TEST-E128C97722A9DB318BBE-1559B87472","TEST-E128C97722A9DB318BBE-FCECD3959D","TEST-E128C97722A9DB318BBE-R154-01","TEST-E128C97722A9DB318BBE-R154-02","TEST-E128C97722A9DB318BBE-R193-01","TEST-E128C97722A9DB318BBE-R195-01","TEST-E128C97722A9DB318BBE-R196-01","TEST-E128C97722A9DB318BBE-R235-01"]
referenced_requirement_ids: ["F24","F25","F54","P099"]
prior_document_sha256: "b3d5dc39d0a074810821e07143434d6e0be877adc913dd83ff1dbe53872fbd2b"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c447e3d009e49b4023d3ec521f967404e2b4d459dea66bd4aca7778cf8e1dc83"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E128C97722A9DB318BBE-813FFB0E44","REQ-E128C97722A9DB318BBE-6D2BA34116"],"dependency":["TEST-E128C97722A9DB318BBE-FCECD3959D"],"verification":["TEST-E128C97722A9DB318BBE-FCECD3959D"]}}
paired_requirement_tests: [{"requirement":"REQ-E128C97722A9DB318BBE-R154-01","test":"TEST-E128C97722A9DB318BBE-R154-01","status":"NotRun"},{"requirement":"REQ-E128C97722A9DB318BBE-R154-02","test":"TEST-E128C97722A9DB318BBE-R154-02","status":"NotRun"},{"requirement":"REQ-E128C97722A9DB318BBE-R193-01","test":"TEST-E128C97722A9DB318BBE-R193-01","status":"NotRun"},{"requirement":"REQ-E128C97722A9DB318BBE-R195-01","test":"TEST-E128C97722A9DB318BBE-R195-01","status":"NotRun"},{"requirement":"REQ-E128C97722A9DB318BBE-R196-01","test":"TEST-E128C97722A9DB318BBE-R196-01","status":"NotRun"},{"requirement":"REQ-E128C97722A9DB318BBE-R235-01","test":"TEST-E128C97722A9DB318BBE-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Actual public Rust handle visibility and selected feature graph remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["CLIENT-EXCHANGE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-client/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-client/src/lib.rs` · **Owner:** [client authority](../../../docs/implementation/crates/client.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F54](../../../docs/implementation/features/F54.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the client boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for client; bind declared sibling modules (client, connection, error, foreign_source, pool, transaction), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Client and server authority handoff (R081)

Export request values and explicit connection/profile factories, not constructors for negotiated capability grants, scoped receipts or authenticated sessions. Constructing a request pure value performs no discovery or I/O; ensure the minimal client exposes no hidden connection startup path.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M04-012](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m04-012), [M06-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-003).

SDK and administration layers attach qualification to each operation, not to the connected socket or compiled language binding. Ordinary typed data success and admitted remote admin authority are separate methods and rights; failure to authorize the latter must not disable an otherwise eligible scoped read. Developer discovery explicitly shows unavailable modes and cannot start them.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**PrepareClientRequest(inert typed request values, selected local profile) → inert validated request or input refusal.** Validate shape without starting discovery, opening sockets or reading ambient credentials. An exact value is retained as typed input; a caller-supplied pretend session token is not accepted as authenticated state through the public façade.

## Paired interface R092 · U04

[Integration rule U04](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u04) · [Counterpart](../../../sdks/rust/src/lib.contract.md).

**U04 producer → Native Rust SDK (sdks/rust/src/lib.rs).** Expose inert typed request and supported mode/evidence shapes, never public constructors for scope grant or receipt identity. A prepared local request allocates no network state, and malformed exact value refuses before factory use; request cleanup releases temporary argument buffers.

## Implementation acceptance R097-OPS-04

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D04.** Construct a direct typed read request on platform with network unavailable; all I/O counters remain zero until route explicitly runs. Supply a user-created text value shaped like a session identifier in an authority slot; inert public constructors cannot turn it into a binding, with no provider discovery or direct fallback.

## End-to-end schedule R100-O02-1

[Implementation schedule O02](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o02) · [Step 2](../../../crates/samueldb-client/src/client.contract.md#end-to-end-schedule-r100-o02-2) · [Step 3](../../../sdks/rust/src/lib.contract.md#end-to-end-schedule-r100-o02-3). Documentary acceptance only; not executed.

**O02 · Prepare.** Construct inert typed read over exact rational 1/3 and selected qualified frontend, without allocating a socket. Reject malformed typed argument before choosing authority; represent no fabricated session grant. Drop temporary typed buffers on refusal.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

**Inert client surface sign-off.** Construct typed 1/3 request and compare its representational value to independent exact numerator/denominator oracle, under separately monitored provider factories. Unsupported typed mode or forged apparent session identifier cannot turn request construction into a scope grant. Factory invocations stay zero and all construction scratch is released.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Expose inert typed request construction and existing ClientSession/ScopedCursor/StreamReader façades only. Choose explicit admitted direct/core or remote/protocol route before creating an owner lease, preserving exact value representation and profile. If unsupported route is requested, fail before I/O; importing the façade cannot start discovery, driver sessions or local fallback.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Malformed typed request or unsupported explicit profile rejects while still inert, with zero factory/I/O use and scratch returned. A subsequently admitted direct/remote call whose result cannot be projected yields local projection failure without rewriting disposition. Rebuild only supported input/route by explicit admission; unknown post-dispatch effect needs original owner resolution first.

## Master clause reconciliation R118 M27-009

[Pinned master clause M27-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1210-L1210) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m27-009). Reviewed-partial; design only, runtime NotRun.

REST consumers are separate qualified adapters over client/owner semantics, not alternate storage or authority. A decoded HTTP body or success status alone proves neither accepted write nor terminal effect; exact values, declared output shapes and resolution identity must map without weakening scope. Unqualified adapter routes expose no generic pass-through or local fallback under the Rust facade.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Native G1-V typed direct client facade may qualify with actual zero socket use and exact local fixture behavior, while remote Session/StreamReader capabilities require independent W1 and source gates. Missing supported route leaves typed surface inert or explicitly unavailable. Import cannot activate optional providers; requalify each new mode without broadening previously admitted scopes.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Export bounded ClientSession and typed requests over allowed protocol/core/types/resource/error only. No provider, server or security internals are exposed to let a caller fabricate session or durable receipt. Unsupported route/profile refuses before I/O, without importing concrete storage or silently routing to embedded mode.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Drive typed request construction for rational 1/3 and wide integer 9007199254740993 from inert request values, then separately dispatch through admitted G1-V route. An independent value oracle verifies exact rational/integer rather than adapting CV1 fixtures produced by the same implementation. Record zero provider/connect activity during construction and zero network factories over direct route.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-003

**Sdk g1 normal dec.**

- **Input and exact expected result:** G1-V typed Decimal 12.30 normalizes to value 12.3 with G1V-N04 canonical bytes 04080302017b03020201; presentation scale is not part of this scope. A consumer requiring scale retention must request an admitted carrier with explicit qualifier instead.
- **Scope, failure and reviewer evidence:** Underbudget typed value/unknown projection refuses without type change and releases inert argument buffers. Evidence compares actual G1-V value equality, canonical bytes and absence of unqualified scale claim.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Client and server authority handoff (R081) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L27: Client and server authority handoff (R081) | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L95: literal candidate | Review context |
| Determinism | L111: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L111: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E128C97722A9DB318BBE-813FFB0E44 | 12 | requirement_group |
| REQ-E128C97722A9DB318BBE-6D2BA34116 | 17 | requirement_group |
| TEST-E128C97722A9DB318BBE-A2E94225D0 | 22 | evidence_group |
| TEST-E128C97722A9DB318BBE-1559B87472 | 61 | evidence_group |
| TEST-E128C97722A9DB318BBE-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/client.md](../../../docs/implementation/crates/client.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: **PrepareClientRequest(inert typed request values, selected local profile) → inert validated request or input refusal.** Validate shape without starting discovery, opening sockets or reading ambient credentials. An exact value is retained as typed input; a caller-supplied pretend session token is not accepted as authenticated state through the public façade. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for client; bind declared sibling modules (client, connection, error, foreign_source, pool, transaction), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-E128C97722A9DB318BBE-813FFB0E44, REQ-E128C97722A9DB318BBE-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: **Dependency/authority guard:** Export bounded ClientSession and typed requests over allowed protocol/core/types/resource/error only. No provider, server or security internals are exposed to let a caller fabricate session or durable receipt. Unsupported route/profile refuses before I/O, without importing concrete storage or silently routing to embedded mode.; existing IDs TEST-E128C97722A9DB318BBE-FCECD3959D | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: **Failure decisions:** Malformed typed request or unsupported explicit profile rejects while still inert, with zero factory/I/O use and scratch returned. A subsequently admitted direct/remote call whose result cannot be projected yields local projection failure without rewriting disposition. Rebuild only supported input/route by explicit admission; unknown post-dispatch effect needs original owner resolution first. | Review applicability and completeness |
| Acceptance evidence | L98–103, Implementation evidence packet R131; L102: **First-build evidence:** Drive typed request construction for rational 1/3 and wide integer 9007199254740993 from inert request values, then separately dispatch through admitted G1-V route. An independent value oracle verifies exact rational/integer rather than adapting CV1 fixtures produced by the same implementation. Record zero provider/connect activity during construction and zero network factories over direct route.; existing IDs TEST-E128C97722A9DB318BBE-FCECD3959D | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E128C97722A9DB318BBE-813FFB0E44, REQ-E128C97722A9DB318BBE-6D2BA34116 and existing verification identifiers TEST-E128C97722A9DB318BBE-FCECD3959D are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Client public façade on owned session, connection, error, foreign-source, pool and transaction roles.

Controlling and related design paths: [client.md](../../../docs/implementation/crates/client.md).

### Normative behaviour and paired acceptance

**REQ-E128C97722A9DB318BBE-R154-01.** MUST limit public API to qualified client interfaces without publishing provider handles or unqualified credentials

**TEST-E128C97722A9DB318BBE-R154-01 (NotRun; verifies REQ-E128C97722A9DB318BBE-R154-01).** NotRun: compile minimal façade and attempt direct private authenticated pool entry access; assert inaccessible

**REQ-E128C97722A9DB318BBE-R154-02.** MUST prevent importing client surface from establishing transport or external-source egress absent an explicit admitted request

**TEST-E128C97722A9DB318BBE-R154-02 (NotRun; verifies REQ-E128C97722A9DB318BBE-R154-02).** NotRun: load client library with synthetic endpoint configuration; assert zero connection opens and no default profile autoactivation

### Applicability and remaining decisions

Only the existing client owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Separate inert data builders from capability-bearing client/session handles. Public construction of a request never asserts authorization, opens a connection or auto-selects a route. Do not reexport private authentication tokens, pool checkout internals or retry decision adapters.

Readiness: targeted design refinement only. Actual public Rust handle visibility and selected feature graph remain open. No activation or implementation conformance is claimed.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [411-r069-sdk-recovery-journal.md](../../../docs/implementation/411-r069-sdk-recovery-journal.md).

**REQ-E128C97722A9DB318BBE-R193-01.** Client façade MUST not create an authenticated/dispatched operation from request values alone.

**TEST-E128C97722A9DB318BBE-R193-01 (NotRun; verifies REQ-E128C97722A9DB318BBE-R193-01).** Create a typed request containing a forged target context, verify only inert validation occurs, and require separately issued live route before dispatch is available; zero transport factory calls.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Actual public Rust handle visibility and selected feature graph remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Expose scalar fixture route, correlation and retry decision data only; no real transport factory, scoped client session or mutation API.

Scoped only to CLIENT-EXCHANGE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [353-r052-durable-client-compatibility.md](../../../docs/implementation/353-r052-durable-client-compatibility.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [310-client-stream-and-telemetry-reconciliation.md](../../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [378-r056-replica-read-contract.md](../../../docs/implementation/378-r056-replica-read-contract.md) · [411-r069-sdk-recovery-journal.md](../../../docs/implementation/411-r069-sdk-recovery-journal.md).

**REQ-E128C97722A9DB318BBE-R195-01.** Client fixture facade MUST not construct live session or authorized route.

**TEST-E128C97722A9DB318BBE-R195-01 (NotRun; verifies REQ-E128C97722A9DB318BBE-R195-01).** CE0-01 selection candidate does not open network.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-client/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLIENT-EXCHANGE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-E128C97722A9DB318BBE-R196-01.** Preserve exact approved role crates/samueldb-client/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-E128C97722A9DB318BBE-R196-01 (NotRun; verifies REQ-E128C97722A9DB318BBE-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-client/src/lib.contract.md membership and scope CLIENT-EXCHANGE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-E128C97722A9DB318BBE-R235-01: Only seven exact local CLIENT-EXCHANGE0 roles; no sockets, SDK, actual owner or payload.

TEST-E128C97722A9DB318BBE-R235-01: Selected source/edge graph and inline CE0-01–05. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.
