---
document_id: "SDB-DOC-F00A273CB2AC4CB48502"
title: "Rust contract: crates/samueldb-client/src/foreign_source.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-client/src/foreign_source.rs"
contract_level: 4
design_path: "crates/samueldb-client/src/foreign_source.contract.md"
implementation_path: "crates/samueldb-client/src/foreign_source.rs"
parent_contract: "docs/implementation/crates/client.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F00A273CB2AC4CB48502-813FFB0E44","REQ-F00A273CB2AC4CB48502-6D2BA34116","REQ-F00A273CB2AC4CB48502-R154-01","REQ-F00A273CB2AC4CB48502-R154-02","REQ-F00A273CB2AC4CB48502-R193-01","REQ-F00A273CB2AC4CB48502-R195-01","REQ-F00A273CB2AC4CB48502-R196-01","REQ-F00A273CB2AC4CB48502-R196-02","REQ-F00A273CB2AC4CB48502-R235-01"]
test_ids: ["TEST-F00A273CB2AC4CB48502-A2E94225D0","TEST-F00A273CB2AC4CB48502-937C5C40E8","TEST-F00A273CB2AC4CB48502-5A1D7819C5","TEST-F00A273CB2AC4CB48502-R154-01","TEST-F00A273CB2AC4CB48502-R154-02","TEST-F00A273CB2AC4CB48502-R193-01","TEST-F00A273CB2AC4CB48502-R195-01","TEST-F00A273CB2AC4CB48502-R196-01","TEST-F00A273CB2AC4CB48502-R196-02","TEST-F00A273CB2AC4CB48502-R235-01"]
referenced_requirement_ids: ["F62"]
prior_document_sha256: "a8a458020cd5c409d9760c385c88874524bf2a1ca5ae52e0abd3b7a1fb99e98b"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fcf9846758f93c6a3779e40f24162223f962fdb45db8a5f69b7fea035d5d3ef1"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F00A273CB2AC4CB48502-813FFB0E44","REQ-F00A273CB2AC4CB48502-6D2BA34116"],"dependency":["TEST-F00A273CB2AC4CB48502-5A1D7819C5"],"verification":["TEST-F00A273CB2AC4CB48502-5A1D7819C5"]}}
paired_requirement_tests: [{"requirement":"REQ-F00A273CB2AC4CB48502-R154-01","test":"TEST-F00A273CB2AC4CB48502-R154-01","status":"NotRun"},{"requirement":"REQ-F00A273CB2AC4CB48502-R154-02","test":"TEST-F00A273CB2AC4CB48502-R154-02","status":"NotRun"},{"requirement":"REQ-F00A273CB2AC4CB48502-R193-01","test":"TEST-F00A273CB2AC4CB48502-R193-01","status":"NotRun"},{"requirement":"REQ-F00A273CB2AC4CB48502-R195-01","test":"TEST-F00A273CB2AC4CB48502-R195-01","status":"NotRun"},{"requirement":"REQ-F00A273CB2AC4CB48502-R196-01","test":"TEST-F00A273CB2AC4CB48502-R196-01","status":"NotRun"},{"requirement":"REQ-F00A273CB2AC4CB48502-R196-02","test":"TEST-F00A273CB2AC4CB48502-R196-02","status":"NotRun"},{"requirement":"REQ-F00A273CB2AC4CB48502-R235-01","test":"TEST-F00A273CB2AC4CB48502-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Qualified provider read-only cut/continuation interface and federated exact semantics remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["CLIENT-EXCHANGE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-client/src/foreign_source.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-client/src/foreign_source.rs` · **Owner:** [client authority](../../../docs/implementation/crates/client.md) · **Origin:** [26-universality-work-packages](../../../docs/implementation/26-universality-work-packages.md).  
**Feature obligations:** [F62](../../../docs/implementation/features/F62.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped source handle, projection and versioned snapshot policy → read-only fragment and source completeness

This file operates inside the client boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Require allowlisted endpoint and no unapproved egress; push down only equivalent operations and close resources

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported cross-source write, Unavailable or Incomplete on required source loss

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Drop source mid-stream and require explicit terminal state; no writes or leaked credentials
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Complete federated observations (R074)

FED-OBS1 pins connector/endpoint incarnation, admitted outbound operator, source identity, immutable source snapshot and semantic epoch. Each staged page binds observation, expected ordinal, predecessor/next continuation and canonical typed rows digest. Exact replay stages once; divergent same-ordinal page, token fork or no-progress loop closes observation. Transport EOF alone is not a source terminal.

## Bounded frames and exact transport grants (R079)

Require parent query grant and connector page credits before requesting data. Over-credit page is a refusal before scoring/release; discard incomplete candidate while retaining actual cleanup ownership.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ReadQualifiedForeignSlice(source grant, pinned source cut, projection, bounded read budget) → scoped batch or refusal.** Compare adapter identity and read cut before dispatch; release source cursor at terminal status or error. Valid pinned read may return one batch; a changed source generation cannot retry as latest, and partial evidence proves no complete federated result.

## Paired interface R092 · U07

[Integration rule U07](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u07) · [Counterpart](../../../crates/samueldb-governance/src/residency.contract.md).

**U07 consumer ← Governance Residency (crates/samueldb-governance/src/residency.rs).** Match exact adapter route and pinned source cut to RouteScopeEvidence before opening read cursor, without treating placement as access permission. Route relocation during staging invalidates affected delivery before publication; release cursor and private staging rather than silently retry at another region.

## Implementation acceptance R094-OPS-09

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**CLIENT-A03.** Source cut S returns two admitted batches in an authorized federation fixture. Advance source generation before second batch in a separate run: discard or cancel held candidate under source policy, never substitute the same query at latest. Client must not publish complete exact result for only batch one; cursor and private spill lease counts return to baseline.

## End-to-end schedule R098-O08-2

[Implementation schedule O08](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o08) · [Step 1](../../../crates/samueldb-governance/src/residency.contract.md#end-to-end-schedule-r098-o08-1) · [Step 3](../../../crates/samueldb-cli/src/commands/query.contract.md#end-to-end-schedule-r098-o08-3). Documentary acceptance only; not executed.

**O08 · Read pinned source.** Require current authorized connector, exact route and pinned source cut; two permitted batches can complete only under same admissible cut and continuity evidence. Lose second batch after first while source generation changes: close source cursor, no latest fallback or complete exact federated closure.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Pinned connector sign-off.** Record admitted route and immutable source cut plus actual cursor receipts for two eligible batches, comparing independently to expected source ordering. Rotate source generation after the first batch in control; no latest-cut fallback or complete closure, and source cursor/spill loans close. Presence of the valid first batch cannot qualify cross-generation equivalence.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Borrow only externally qualified connector via existing semantic path, requiring current source grant and exact pinned cut before opening cursor. Provide covered, typed scoped batches and explicit completion evidence to the consuming query; close denied or lost source state before ordinary complete publication. Unsupported connector or changed source generation cannot fall back to latest or invoke writes.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unqualified connector or denied residency/route evidence refuses before source cursor acquisition. On lost continuity after a partial read, close cursor and private output/spill and preserve explicit incomplete state, never successful exact closure or automatic latest cut. Retry only with authorized retained cut where supported or a separately requested new cut; no source writes.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/crates/client.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Pin foreign query proof to exact source identity, typed semantic profile, read cut and admitted coverage definition. Compatibility of remote row types alone does not qualify pushdown or closure. If evidence can cover a probe but not a complete range, return only its explicitly scoped qualification; missing continuation or expired grant prevents exact completion, not an implicit read at latest.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Federated foreign-source reads are outside first G1-V, separate even from ordinary W1 client connectivity. Need actual connector scope, source cut continuity, capability/equality and residency proof and a partial-stream interruption control. Until qualified disable federated exact closure rather than moving to latest, opaque fallback or unapproved remote writes.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Use admitted connector behaviors through core/typed client boundary without adding direct governance, platform or foreign engine dependencies to decide placement or scope. Approvals and source-cut evidence arrive from their owning route. Incomplete route/coverage blocks exact result and no latest-cut substitution, ambient endpoint or source write is allowed.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Foreign source worksheet.** Separately qualified read connector yields two scoped batches at immutable source cut C; independent source+sink witnesses prove complete ordered result at C. Rotate origin generation after first batch in control. Require no latest fallback or complete result and sources/cursors closed. Artifact captures exact governed route/cut and authorized batch identities, not hidden records.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-020

**Foreign numeric projection.**

- **Input and exact expected result:** A separately qualified exact connector fixture exposes adjacent Integers 9007199254740992 and 9007199254740993 at one admitted cut; compare independent typed equality/order and require two distinct values. Apparent remote display equality is not canonical compatibility.
- **Scope, failure and reviewer evidence:** If only binary64 output is available or source cap/cut changes during read, refuse exact pushdown/result and retire cursor; no rounding, regrouping or latest-read fallback. Retain required profile, exact source-candidate assertions and completion evidence separately.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R087 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L39: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R124 | Review section |
| Observability | L59: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-client/src/foreign_source.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F00A273CB2AC4CB48502-813FFB0E44 | 12 | requirement_group |
| REQ-F00A273CB2AC4CB48502-6D2BA34116 | 17 | requirement_group |
| TEST-F00A273CB2AC4CB48502-A2E94225D0 | 22 | evidence_group |
| TEST-F00A273CB2AC4CB48502-937C5C40E8 | 59 | evidence_group |
| TEST-F00A273CB2AC4CB48502-5A1D7819C5 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/client.md](../../../docs/implementation/crates/client.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R087; L40: **ReadQualifiedForeignSlice(source grant, pinned source cut, projection, bounded read budget) → scoped batch or refusal.** Compare adapter identity and read cut before dispatch; release source cursor at terminal status or error. Valid pinned read may return one batch; a changed source generation cannot retry as latest, and partial evidence proves no complete federated result. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Require allowlisted endpoint and no unapproved egress; push down only equivalent operations and close resources; existing IDs REQ-F00A273CB2AC4CB48502-813FFB0E44, REQ-F00A273CB2AC4CB48502-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R127; L94: **Dependency/authority guard:** Use admitted connector behaviors through core/typed client boundary without adding direct governance, platform or foreign engine dependencies to decide placement or scope. Approvals and source-cut evidence arrive from their owning route. Incomplete route/coverage blocks exact result and no latest-cut substitution, ambient endpoint or source write is allowed.; existing IDs TEST-F00A273CB2AC4CB48502-5A1D7819C5 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R114; L76: **Failure decisions:** Unqualified connector or denied residency/route evidence refuses before source cursor acquisition. On lost continuity after a partial read, close cursor and private output/spill and preserve explicit incomplete state, never successful exact closure or automatic latest cut. Retry only with authorized retained cut where supported or a separately requested new cut; no source writes. | Review applicability and completeness |
| Acceptance evidence | L96–101, Implementation evidence packet R134; L100: **Foreign source worksheet.** Separately qualified read connector yields two scoped batches at immutable source cut C; independent source+sink witnesses prove complete ordered result at C. Rotate origin generation after first batch in control. Require no latest fallback or complete result and sources/cursors closed. Artifact captures exact governed route/cut and authorized batch identities, not hidden records.; existing IDs TEST-F00A273CB2AC4CB48502-5A1D7819C5 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F00A273CB2AC4CB48502-813FFB0E44, REQ-F00A273CB2AC4CB48502-6D2BA34116 and existing verification identifiers TEST-F00A273CB2AC4CB48502-5A1D7819C5 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Read-only scoped foreign fragment adapter with authorized egress and source completeness.

Controlling and related design paths: [client.md](../../../docs/implementation/crates/client.md).

### Normative behaviour and paired acceptance

**REQ-F00A273CB2AC4CB48502-R154-01.** MUST dispatch only to allowlisted endpoint with semantically equivalent pushdown, without broadening projection or effect scope

**TEST-F00A273CB2AC4CB48502-R154-01 (NotRun; verifies REQ-F00A273CB2AC4CB48502-R154-01).** NotRun: request unsupported filter at registered endpoint and verify no broadened remote query dispatched unless explicitly qualified equivalent path

**REQ-F00A273CB2AC4CB48502-R154-02.** MUST record source loss as incomplete or unavailable and release credentials and stream resources without successful full result

**TEST-F00A273CB2AC4CB48502-R154-02 (NotRun; verifies REQ-F00A273CB2AC4CB48502-R154-02).** NotRun: disconnect foreign source after fragment 2 of expected 4; assert terminal incomplete and all leased credentials released

### Applicability and remaining decisions

Only the existing client owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Before issuing read, pin source adapter identity, incarnation, declared snapshot/cut and projection grant; each returned page must match that original binding and ordered continuation. On partial page or lost continuation release the source cursor, preserving an incomplete result distinct from an empty page. No ambient source discovery or latest fallback.

Readiness: targeted design refinement only. Qualified provider read-only cut/continuation interface and federated exact semantics remain open. No activation or implementation conformance is claimed.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [411-r069-sdk-recovery-journal.md](../../../docs/implementation/411-r069-sdk-recovery-journal.md).

**REQ-F00A273CB2AC4CB48502-R193-01.** Foreign source adapter MUST certify page continuation against the same authorized foreign cut, independently of valid payload shape.

**TEST-F00A273CB2AC4CB48502-R193-01 (NotRun; verifies REQ-F00A273CB2AC4CB48502-R193-01).** Receive first authorized page at cut C, then a syntactically valid final page from newer cut C+1. Refuse completion and release original cursor; do not splice C+1 into result.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Qualified provider read-only cut/continuation interface and federated exact semantics remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Check exact source adapter/incarnation/cut/projection and ordered ordinal; final complete marker produces only scoped fixture completion, mismatch Gap and close candidate.

Scoped only to CLIENT-EXCHANGE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [353-r052-durable-client-compatibility.md](../../../docs/implementation/353-r052-durable-client-compatibility.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [310-client-stream-and-telemetry-reconciliation.md](../../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [378-r056-replica-read-contract.md](../../../docs/implementation/378-r056-replica-read-contract.md) · [411-r069-sdk-recovery-journal.md](../../../docs/implementation/411-r069-sdk-recovery-journal.md).

**REQ-F00A273CB2AC4CB48502-R195-01.** Foreign page model MUST not silently splice pages from different pinned cuts.

**TEST-F00A273CB2AC4CB48502-R195-01 (NotRun; verifies REQ-F00A273CB2AC4CB48502-R195-01).** CE0-05 C page0 and C+1 page1 fails; exact C ordered final page qualifies.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-client/src/foreign_source.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLIENT-EXCHANGE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F00A273CB2AC4CB48502-R196-01.** Preserve exact approved role crates/samueldb-client/src/foreign_source.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-F00A273CB2AC4CB48502-R196-01 (NotRun; verifies REQ-F00A273CB2AC4CB48502-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-client/src/foreign_source.contract.md membership and scope CLIENT-EXCHANGE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. client-exchange0-reference -> tests/integration/federation.rs (relative ../../../tests/integration/federation.rs); client-exchange0-reference -> tests/integration/outbox_interchange_and_federation.rs (relative ../../../tests/integration/outbox_interchange_and_federation.rs).

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [federation.contract.md](../../../tests/integration/federation.contract.md) · [outbox_interchange_and_federation.contract.md](../../../tests/integration/outbox_interchange_and_federation.contract.md).

**REQ-F00A273CB2AC4CB48502-R196-02.** crates/samueldb-client/src/foreign_source.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-F00A273CB2AC4CB48502-R196-02 (NotRun; verifies REQ-F00A273CB2AC4CB48502-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/integration/federation.contract.md, tests/integration/outbox_interchange_and_federation.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-F00A273CB2AC4CB48502-R235-01: Exact immutable source incarnation/cut/projection and checked page ordinal, complete matching terminal only, gap/incomplete close candidate.

TEST-F00A273CB2AC4CB48502-R235-01: CE0-05 changed cut, exact final continuation, no later callback and exhausted grant. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.


## Revision 237 — Selected local implementation evidence

Attach the two exact registered private source-continuity verification children federation.rs and outbox_interchange_and_federation.rs in client-exchange0-reference only. Actual local selected tests and strict Clippy pass; no external provider, payload, outbox, durable effect or authority.
