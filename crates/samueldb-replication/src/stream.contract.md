---
document_id: "SDB-DOC-AA91C89D1ADB049E08B8"
title: "Rust contract: crates/samueldb-replication/src/stream.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-replication/src/stream.rs"
contract_level: 4
design_path: "crates/samueldb-replication/src/stream.contract.md"
implementation_path: "crates/samueldb-replication/src/stream.rs"
parent_contract: "docs/implementation/crates/replication.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-AA91C89D1ADB049E08B8-813FFB0E44","REQ-AA91C89D1ADB049E08B8-6D2BA34116","REQ-AA91C89D1ADB049E08B8-R154-01","REQ-AA91C89D1ADB049E08B8-R154-02","REQ-AA91C89D1ADB049E08B8-R193-01","REQ-AA91C89D1ADB049E08B8-R195-01","REQ-AA91C89D1ADB049E08B8-R196-01"]
test_ids: ["TEST-AA91C89D1ADB049E08B8-A2E94225D0","TEST-AA91C89D1ADB049E08B8-25FC8B2EAD","TEST-AA91C89D1ADB049E08B8-DC6826F8DE","TEST-AA91C89D1ADB049E08B8-R154-01","TEST-AA91C89D1ADB049E08B8-R154-02","TEST-AA91C89D1ADB049E08B8-R193-01","TEST-AA91C89D1ADB049E08B8-R195-01","TEST-AA91C89D1ADB049E08B8-R196-01"]
referenced_requirement_ids: ["F29","F30","F31","P099"]
prior_document_sha256: "9c0a94e1e5bf83612b668261c8a463c6910b9184a63261090b5f9587b95bc28b"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a8db70f98dd1880ee9252242f734e2aaaab51641e167b018f073e6bc2b485d52"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-AA91C89D1ADB049E08B8-813FFB0E44","REQ-AA91C89D1ADB049E08B8-6D2BA34116"],"dependency":["TEST-AA91C89D1ADB049E08B8-DC6826F8DE"],"verification":["TEST-AA91C89D1ADB049E08B8-DC6826F8DE"]}}
paired_requirement_tests: [{"requirement":"REQ-AA91C89D1ADB049E08B8-R154-01","test":"TEST-AA91C89D1ADB049E08B8-R154-01","status":"NotRun"},{"requirement":"REQ-AA91C89D1ADB049E08B8-R154-02","test":"TEST-AA91C89D1ADB049E08B8-R154-02","status":"NotRun"},{"requirement":"REQ-AA91C89D1ADB049E08B8-R193-01","test":"TEST-AA91C89D1ADB049E08B8-R193-01","status":"NotRun"},{"requirement":"REQ-AA91C89D1ADB049E08B8-R195-01","test":"TEST-AA91C89D1ADB049E08B8-R195-01","status":"NotRun"},{"requirement":"REQ-AA91C89D1ADB049E08B8-R196-01","test":"TEST-AA91C89D1ADB049E08B8-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact peer append/probe wire representation and bounded queue/accounting interface remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["REPL-MODEL0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-replication/src/stream.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-replication/src/stream.rs` · **Owner:** [replication authority](../../../docs/implementation/crates/replication.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../../docs/implementation/features/F29.md), [F30](../../../docs/implementation/features/F30.md), [F31](../../../docs/implementation/features/F31.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped follower progress and committed leader state → bounded ordered log batches or snapshot transfer.

This file operates inside the replication boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify preceding index/term, never truncate committed prefix, and stage snapshots until full matching identity, digest and persistence evidence exist.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PrefixMismatch or SnapshotIncomplete withholds completion and leaves the last verified applied frontier.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Interrupt snapshot transfer before completion and resume without promoting the incomplete content or skipping the preceding qualified log position.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Per-source shard copy convergence (R077)

Every covered source commit produces range effects or an authenticated no-effect span bound to original source incarnation, exact target bounds and projection descriptor. Missing data cannot masquerade as an empty filtered commit. Preserve even commits with effects exclusively in other ranges as proved no-effect.

## Exact ownership through movement and replication (R081)

Resume by qualified predecessor identity and exact ordered position, not equal numeric position alone. An interrupted snapshot remains private and must not redefine the receiver's applied prefix. Missing final member prevents install; never repair an incompatible committed prefix by truncation.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M19-030](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m19-030).

For explicitly admitted asynchronous replication, distinguish source durable decision, stream delivery and remote applied persistence. Losing an unacknowledged asynchronous follower copy cannot reverse the committed source; it can increase replica lag and must not satisfy a remote strong-read proof.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input current membership-scoped stream grant and expected predecessor identity; output bounded verified append candidate or refusal. Check incoming coordinate and bounded body before advancing any proven prefix; hold resource credit until consuming or draining its batch. Fixture restarts peer mid-chunk and changes incarnation: continuation under old stream token fails without accepting a partial prefix or using new identity to confirm the old bytes.

## Paired interface R092 · R08

[Integration rule R08](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r08) · [Counterpart](../../../crates/samueldb-platform/src/network.contract.md).

R08 consumer of platform/src/network: rebind verified group/member/term and original predecessor before using transport evidence for append or resume. Fragment completeness admits bounded parse only; a confirmed delivery cannot certify follower persistence or matching applied state. After transport replacement same address with wrong peer incarnation cannot resume an old persisted stream.

## Implementation acceptance R097-STORAGE-13

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate CHUNK-BOUNDARY-INCARNATION: send identical valid prefix in two splits, then restart peer before suffix; scope stays qualified only on original unchanged stream attempt. Complete same-incarnation stream yields verified append candidate, replay across replacement without requalification refuses, and partial prefix never becomes complete. Cancel/close drains that stream's credit and preserves durable application evidence held elsewhere.

## End-to-end schedule R099-T06-1

[Implementation schedule T06](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t06) · [Step 2](../../../crates/samueldb-replication/src/apply.contract.md#end-to-end-schedule-r099-t06-2) · [Step 3](../../../crates/samueldb-replication/src/acknowledgement.contract.md#end-to-end-schedule-r099-t06-3). Documentary acceptance only; not executed.

T06 · Step 1 of 3. Under registered scoped replica profile serve exact committed ordered range 12–14 with predecessor proof. Fixture deliver 14 before required 13 and keep 13 pending; transport fragment acceptance emits neither applied nor durable ACK. Reject a resumed range from wrong term/configuration even at equal displayed local position.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

At R099-T06 use a separately enumerated committed source range 12–14 and retain the observed coverage, request scope and emitted record ordinals. Omit required 13, duplicate 12 or replace scope without changing ordinals; typed refusal cannot emit a falsely contiguous suffix or release the correct subscriber's retention. Private buffers and actual outgoing sends are observed separately.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require committed ordered source coverage and scope from the authoritative log owner, plus verified peer/term and retained read authorization. Collect bounded contiguous records before handing them to transport; no suffix can skip a missing predecessor or turn receive status into applied evidence. Terminal cleanup releases only this sender's pin and does not move commit or receiver frontier.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A contiguous committed retained requested range may be offered to the approved scoped replica. A gap, unknown policy or stale session stops before advertising full coverage; an offered suffix is distinct from remote application. Deallocate sender scratch and only its own protection, and resume using current exact range/receipt evidence instead of assuming the peer caught up.

## Master clause reconciliation R120 M39-202

[Pinned master clause M39-202](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2725-L2725) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-202). Reviewed-partial; design only, runtime NotRun.

Build scoped replication stream only from committed ordered range evidence, independently authorized session and retained-prefix protection. Contiguous authorized delivery can proceed; a gap, mixed epoch or foreign group must refuse any completeness claim and must not hand receivers a synthesized member or advance their application status.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later authenticated replication stream must deliver exact bounded contiguous committed range under its authorized retention. Test missing middle record and retained borrower disposal without new applied progress. If coverage/custody can't be independently observed, keep the scoped stream unavailable; a complete transport buffer or local D1C history does not qualify it.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Route through permitted platform/protocol, cluster and owning WAL interfaces. Replication cannot call distributed leadership logic or concrete physical providers to present unavailable history as contiguous. Distinguish exact committed range coverage and observed send; a transport callback never certifies receiver durability or applied effects.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Offer ledger indexes 11–13 under one exact replicated group lineage with record 12 missing in the retained source. A full matching 11–13 control may transfer bytes; the gap control cannot advertise contiguous coverage or skip to 13. Drop transport ACK on an admitted send to distinguish sent from receiver persistence. Retain exact range manifest and separate send/durable/apply observations.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L89: Release qualification relevance R125 | Review section |
| Observability | L65: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L27: Per-source shard copy convergence (R077) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-AA91C89D1ADB049E08B8-813FFB0E44 | 12 | requirement_group |
| REQ-AA91C89D1ADB049E08B8-6D2BA34116 | 17 | requirement_group |
| TEST-AA91C89D1ADB049E08B8-A2E94225D0 | 22 | evidence_group |
| TEST-AA91C89D1ADB049E08B8-25FC8B2EAD | 65 | evidence_group |
| TEST-AA91C89D1ADB049E08B8-DC6826F8DE | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/replication.md](../../../docs/implementation/crates/replication.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: Input current membership-scoped stream grant and expected predecessor identity; output bounded verified append candidate or refusal. Check incoming coordinate and bounded body before advancing any proven prefix; hold resource credit until consuming or draining its batch. Fixture restarts peer mid-chunk and changes incarnation: continuation under old stream token fails without accepting a partial prefix or using new identity to confirm the old bytes. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Verify preceding index/term, never truncate committed prefix, and stage snapshots until full matching identity, digest and persistence evidence exist.; existing IDs REQ-AA91C89D1ADB049E08B8-813FFB0E44, REQ-AA91C89D1ADB049E08B8-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R127; L100: Route through permitted platform/protocol, cluster and owning WAL interfaces. Replication cannot call distributed leadership logic or concrete physical providers to present unavailable history as contiguous. Distinguish exact committed range coverage and observed send; a transport callback never certifies receiver durability or applied effects.; existing IDs TEST-AA91C89D1ADB049E08B8-DC6826F8DE | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R115; L82: A contiguous committed retained requested range may be offered to the approved scoped replica. A gap, unknown policy or stale session stops before advertising full coverage; an offered suffix is distinct from remote application. Deallocate sender scratch and only its own protection, and resume using current exact range/receipt evidence instead of assuming the peer caught up. | Review applicability and completeness |
| Acceptance evidence | L102–108, Implementation evidence packet R134; L106: Offer ledger indexes 11–13 under one exact replicated group lineage with record 12 missing in the retained source. A full matching 11–13 control may transfer bytes; the gap control cannot advertise contiguous coverage or skip to 13. Drop transport ACK on an admitted send to distinguish sent from receiver persistence. Retain exact range manifest and separate send/durable/apply observations.; existing IDs TEST-AA91C89D1ADB049E08B8-DC6826F8DE | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-AA91C89D1ADB049E08B8-813FFB0E44, REQ-AA91C89D1ADB049E08B8-6D2BA34116 and existing verification identifiers TEST-AA91C89D1ADB049E08B8-DC6826F8DE are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authenticated leader state and follower progress to bounded ordered logs or snapshot transfer.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [replication.md](../../../docs/implementation/crates/replication.md) · [replica.contract.md](replica.contract.md) · [verification.contract.md](verification.contract.md).

### Normative behaviour and paired acceptance

**REQ-AA91C89D1ADB049E08B8-R154-01.** Stream MUST preserve preceding qualified log coordinate until complete snapshot adoption.

**TEST-AA91C89D1ADB049E08B8-R154-01 (NotRun; verifies REQ-AA91C89D1ADB049E08B8-R154-01).** NotRun — Interrupt snapshot at chunk 3 of 5; follower position remains pre-snapshot and no promotion.

**REQ-AA91C89D1ADB049E08B8-R154-02.** Stream MUST reject resumed transfer with incompatible snapshot identity or frontier.

**TEST-AA91C89D1ADB049E08B8-R154-02 (NotRun; verifies REQ-AA91C89D1ADB049E08B8-R154-02).** NotRun — Resume S1 using chunk from S2 at same chunk ordinal; reject without combining bytes.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

One append prefix probe per peer generation binds nonce, previous index/term, and maximum sent bound. On negative reply do not lower certified match merely by hint; probe retained predecessors and stage qualified snapshot if predecessor unavailable. Old cancellation/nonce callback cannot affect replacement probe.

Readiness: targeted design refinement only. Exact peer append/probe wire representation and bounded queue/accounting interface remain open. No activation or implementation conformance is claimed.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [379-r056-replicated-authority-contract.md](../../../docs/implementation/379-r056-replicated-authority-contract.md).

**REQ-AA91C89D1ADB049E08B8-R193-01.** Replication stream MUST preserve verified match when stale hint arrives and avoid probing compacted history.

**TEST-AA91C89D1ADB049E08B8-R193-01 (NotRun; verifies REQ-AA91C89D1ADB049E08B8-R193-01).** Current probe N2 follows N1; receive old N1 NACK asking predecessor below retained floor. Ignore old hint; current verified probe requiring earlier than floor selects staged snapshot, not missing-log retry.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact peer append/probe wire representation and bounded queue/accounting interface remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Model retained predecessor selection from fixture floor and requested predecessor; below floor returns StageSnapshot, conflict committed prefix IntegrityFault. No actual peer traffic.

Scoped only to REPL-MODEL0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [379-r056-replicated-authority-contract.md](../../../docs/implementation/379-r056-replicated-authority-contract.md) · [253-p017-replica-repair-evidence.md](../../../docs/implementation/253-p017-replica-repair-evidence.md).

**REQ-AA91C89D1ADB049E08B8-R195-01.** Catch-up selection model MUST not probe compacted predecessor or truncate conflicting committed history.

**TEST-AA91C89D1ADB049E08B8-R195-01 (NotRun; verifies REQ-AA91C89D1ADB049E08B8-R195-01).** RM-01 predecessor39/floor40 selects snapshot; committed prefix conflict IntegrityFault.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-replication/src/stream.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): REPL-MODEL0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-AA91C89D1ADB049E08B8-R196-01.** Preserve exact approved role crates/samueldb-replication/src/stream.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-AA91C89D1ADB049E08B8-R196-01 (NotRun; verifies REQ-AA91C89D1ADB049E08B8-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-replication/src/stream.contract.md membership and scope REPL-MODEL0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-AA91C89D1ADB049E08B8-R235-01.** Retained predecessor selection versus floor, committed conflict integrity fault, no truncation or snapshot transfer. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-AA91C89D1ADB049E08B8-R235-01 (NotRun in design; verifies REQ-AA91C89D1ADB049E08B8-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
