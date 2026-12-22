---
document_id: "SDB-DOC-DEA922B37FF2B6BDD76E"
title: "Rust contract: crates/samueldb-server/src/shutdown.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-server/src/shutdown.rs"
contract_level: 4
design_path: "crates/samueldb-server/src/shutdown.contract.md"
implementation_path: "crates/samueldb-server/src/shutdown.rs"
parent_contract: "docs/implementation/crates/server.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DEA922B37FF2B6BDD76E-813FFB0E44","REQ-DEA922B37FF2B6BDD76E-6D2BA34116","REQ-DEA922B37FF2B6BDD76E-R154-01","REQ-DEA922B37FF2B6BDD76E-R154-02"]
test_ids: ["TEST-DEA922B37FF2B6BDD76E-A2E94225D0","TEST-DEA922B37FF2B6BDD76E-53324E2052","TEST-DEA922B37FF2B6BDD76E-D309996E76","TEST-DEA922B37FF2B6BDD76E-R154-01","TEST-DEA922B37FF2B6BDD76E-R154-02"]
referenced_requirement_ids: ["F01","F26"]
prior_document_sha256: "7d4bada4e930769910ba8b9a861f5e6902ed9e3fa05edcf4bbc3a04c35bbb575"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "40d4a6033b37c40da7001993a0a2cb37676f34dfc74bfb8296268d2495e0f52f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-DEA922B37FF2B6BDD76E-813FFB0E44","REQ-DEA922B37FF2B6BDD76E-6D2BA34116"],"dependency":["TEST-DEA922B37FF2B6BDD76E-D309996E76"],"verification":["TEST-DEA922B37FF2B6BDD76E-D309996E76"]}}
paired_requirement_tests: [{"requirement":"REQ-DEA922B37FF2B6BDD76E-R154-01","test":"TEST-DEA922B37FF2B6BDD76E-R154-01","status":"NotRun"},{"requirement":"REQ-DEA922B37FF2B6BDD76E-R154-02","test":"TEST-DEA922B37FF2B6BDD76E-R154-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-server/src/shutdown.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-server/src/shutdown.rs` · **Owner:** [server authority](../../../docs/implementation/crates/server.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F26](../../../docs/implementation/features/F26.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Lifecycle authority, admission fence and configured drain deadline → shutdown status and reconciliation summary

This file operates inside the server boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Stop new admission first; drain/cancel provisional work, retain durable/uncertain outcomes as reconciliation, release listeners and locks after authority is durably safe. Do not force unproven committed outcomes into abort.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
ShutdownPending; DrainDeadline; AuthorityUncertain.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Terminate service with one staged read and one durable write awaiting response: existing receipt survives, staged pins cleaned and no new writes admitted.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Delegate native drain rather than owning it (R063)

Server closes listener and network dispatch before requesting the owning core drain. Transport cancellation or timeout does not imply embedded engine Closed, safe writer release, or refunded worker quota. Report CoreDrainPending/RecoveryRequired using current authorized evidence; do not start another generation while old provider can mutate. An original durable commit remains resolvable under independently scoped authority. Fixture stop listener with executing blocked local job: transport closes, engine reports pending until worker/pins safely settle.

## Service drain and separate restart readiness (R078)

First qualified stop yields one scoped generation-bound DrainTicket. Repeated calls attach to that attempt and may shorten only their own wait. Deadline returns DrainPending while leases remain; it does not assert provider release, durable abort or process readiness.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**DrainAdmission(current server generation, bounded deadline, owner drain views) → drained or explicitly unresolved result.** Close admission first, wait only for tracked references until deadline, then report unresolved owning work separately from closed transports. A clean idle server drains completely; a stuck owner lease yields unresolved, not a synthetic commit/abort. In both cases new requests stay closed.

## Paired interface R089 · O09

[Integration rule O09](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o09) · [Counterpart](../../../crates/samueldb-server/src/server.contract.md).

**O09 consumer ← Server lifecycle (crates/samueldb-server/src/server.rs).** Close admission under matching generation, then await tracked accepted work until bounded deadline and release closed transport resources. Idle view drains; stuck owner disposition remains explicitly unresolved. Refuse stale drain request before affecting a newer startup instance.

## Implementation acceptance R094-OPS-12

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**SERVER-A03.** At close of admission take exactly two owner references, one naturally resolved and one blocked beyond bounded deadline. Report one surviving unresolved owner obligation while zero new admissions occur and transport resources close as specified. An empty active set drains with none unresolved, but neither status synthesizes owner decisions.

## End-to-end schedule R101-O07-3

[Implementation schedule O07](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o07) · [Step 1](../../../crates/samueldb-protocol/src/lib.contract.md#end-to-end-schedule-r101-o07-1) · [Step 2](../../../crates/samueldb-server/src/connection.contract.md#end-to-end-schedule-r101-o07-2). Documentary acceptance only; not executed.

**O07 · Drain bounded work.** Close new admission for G, retire transport exchanges, and observe accepted work until deadline. Already-decided owner result remains unchanged; unresolved owners are reported as unresolved, not rolled back by socket closure. Assert no successor-generation admission touched and no leaked retired slot.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Drain signoff.** Capture generation-scoped scheduler admission close point, queued/running leases and authoritative owner disposition independently. While one admitted lease is deliberately held through deadline, submit a concurrent post-close request; verify no new admission, transport leases retired and explicit unresolved owner work. Release held owner and confirm lifecycle accounting returns to baseline, with no mock terminal receipts.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Use server ServiceState for admission close and query/transaction/recovery owners for outstanding work evidence. Close admission first, retire socket leases separately, then assemble governed drain status from the owners; transport closure cannot satisfy a durable decision barrier. Missing completion evidence leaves explicit unresolved work, never a synthesised terminal success or abort.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Deadline expiration with tracked owner work yields explicit unresolved work even after transport closes; retire listener/waiter resources but never synthesize cancellation, abort or commit. Cached readiness from old generation must not resume admission. Later status checks use exact original owner references and current scope; a fresh service startup is separately qualified, not an implicit retry of old operations.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/crates/server.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Order drain as an admission close for exact generation plus owner-aware retirement of transport/runtime grants. Deadline expiration may end waiting and expose unresolved obligations, but cannot substitute its own transaction decision for owner evidence. Fresh startup must be separately qualified and cannot reuse closed generation or classify surviving work as aborted based on endpoint closure.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Hosted server draining is a separate qualified lifecycle boundary, not evidence of direct G1-V network support nor durable recovery. Establish exact admission closure and independently observed already-accepted owner states under drain/deadline. If unqualified, hosted profile stays unavailable; don't advertise clean drain semantics or misclassify unresolved owner work as aborted.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Server may query allowed transaction/recovery/query owner evidence, using own ServiceState and platform lifecycle. Do not import client/CLI or native storage/WAL internals to force terminal acknowledgments or replace owners. If tracked work stays unresolved at deadline, close eligible admission/transport resources and report explicit unresolved disposition rather than manufacture abort.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Drain worksheet.** On separately hosted qualified fixture begin drain with one tracked accepted operation and close admission at generation G, then attempt one new request. Independent admission and owner records show new work unaccepted while existing effect remains as actually decided or unresolved at deadline. Capture retired transport/resource handles separately from terminal owner evidence; no synthetic abort/commit claim.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R087 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L39: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R122 | Review section |
| Observability | L59: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-DEA922B37FF2B6BDD76E-813FFB0E44 | 12 | requirement_group |
| REQ-DEA922B37FF2B6BDD76E-6D2BA34116 | 17 | requirement_group |
| TEST-DEA922B37FF2B6BDD76E-A2E94225D0 | 22 | evidence_group |
| TEST-DEA922B37FF2B6BDD76E-53324E2052 | 59 | evidence_group |
| TEST-DEA922B37FF2B6BDD76E-D309996E76 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/server.md](../../../docs/implementation/crates/server.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R087; L40: **DrainAdmission(current server generation, bounded deadline, owner drain views) → drained or explicitly unresolved result.** Close admission first, wait only for tracked references until deadline, then report unresolved owning work separately from closed transports. A clean idle server drains completely; a stuck owner lease yields unresolved, not a synthetic commit/abort. In both cases new requests stay closed. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Stop new admission first; drain/cancel provisional work, retain durable/uncertain outcomes as reconciliation, release listeners and locks after authority is durably safe. Do not force unproven committed outcomes into abort.; existing IDs REQ-DEA922B37FF2B6BDD76E-813FFB0E44, REQ-DEA922B37FF2B6BDD76E-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R128; L94: **Dependency guard:** Server may query allowed transaction/recovery/query owner evidence, using own ServiceState and platform lifecycle. Do not import client/CLI or native storage/WAL internals to force terminal acknowledgments or replace owners. If tracked work stays unresolved at deadline, close eligible admission/transport resources and report explicit unresolved disposition rather than manufacture abort.; existing IDs TEST-DEA922B37FF2B6BDD76E-D309996E76 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R115; L76: **Failure decisions:** Deadline expiration with tracked owner work yields explicit unresolved work even after transport closes; retire listener/waiter resources but never synthesize cancellation, abort or commit. Cached readiness from old generation must not resume admission. Later status checks use exact original owner references and current scope; a fresh service startup is separately qualified, not an implicit retry of old operations. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R133; L100: **Drain worksheet.** On separately hosted qualified fixture begin drain with one tracked accepted operation and close admission at generation G, then attempt one new request. Independent admission and owner records show new work unaccepted while existing effect remains as actually decided or unresolved at deadline. Capture retired transport/resource handles separately from terminal owner evidence; no synthetic abort/commit claim.; existing IDs TEST-DEA922B37FF2B6BDD76E-D309996E76 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-DEA922B37FF2B6BDD76E-813FFB0E44, REQ-DEA922B37FF2B6BDD76E-6D2BA34116 and existing verification identifiers TEST-DEA922B37FF2B6BDD76E-D309996E76 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Admission fence and drain deadline to lifecycle closure and reconciliation, not transaction decision.

Controlling and related design paths: [server.md](../../../docs/implementation/crates/server.md).

### Normative behaviour and paired acceptance

**REQ-DEA922B37FF2B6BDD76E-R154-01.** MUST stop new admission before starting drain and preserve independently verified commit metadata through listener release

**TEST-DEA922B37FF2B6BDD76E-R154-01 (NotRun; verifies REQ-DEA922B37FF2B6BDD76E-R154-01).** NotRun: trigger shutdown while durable write receipt is pending and submit another write; assert second denied and first receipt preserved

**REQ-DEA922B37FF2B6BDD76E-R154-02.** MUST clean provisional resources on drain deadline while classifying unresolved authority outcomes as pending reconciliation instead of abort

**TEST-DEA922B37FF2B6BDD76E-R154-02 (NotRun; verifies REQ-DEA922B37FF2B6BDD76E-R154-02).** NotRun: expire drain deadline with staged read and submitted write lacking decision proof; assert read pins released and write remains uncertain

### Applicability and remaining decisions

Only the existing server owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
