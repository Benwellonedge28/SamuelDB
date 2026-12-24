---
document_id: "SDB-DOC-77A9774D6DBFE088F9C9"
title: "Rust contract: crates/samueldb-cdc/src/change_feed.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cdc/src/change_feed.rs"
contract_level: 4
design_path: "crates/samueldb-cdc/src/change_feed.contract.md"
implementation_path: "crates/samueldb-cdc/src/change_feed.rs"
parent_contract: "docs/implementation/crates/cdc.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-77A9774D6DBFE088F9C9-9E73E878F3","REQ-77A9774D6DBFE088F9C9-53D0C7ED15","REQ-77A9774D6DBFE088F9C9-R154-01","REQ-77A9774D6DBFE088F9C9-R154-02","REQ-77A9774D6DBFE088F9C9-R193-01","REQ-77A9774D6DBFE088F9C9-R195-01","REQ-77A9774D6DBFE088F9C9-R196-01"]
test_ids: ["TEST-77A9774D6DBFE088F9C9-2B1D6194EB","TEST-77A9774D6DBFE088F9C9-E6702D6CA5","TEST-77A9774D6DBFE088F9C9-85D3849F55","TEST-77A9774D6DBFE088F9C9-R154-01","TEST-77A9774D6DBFE088F9C9-R154-02","TEST-77A9774D6DBFE088F9C9-R193-01","TEST-77A9774D6DBFE088F9C9-R195-01","TEST-77A9774D6DBFE088F9C9-R196-01"]
referenced_requirement_ids: ["F34","P099"]
prior_document_sha256: "a1dd8b4329e0d5ddd9bf5c6a0e7dd5db9137bf3d4e67565e24bef15b9c7131af"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5d08949dabbe007ff41276c02b7f1fed8fd43c3a4bebbe25974ad2c036a69dfc"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-77A9774D6DBFE088F9C9-9E73E878F3","REQ-77A9774D6DBFE088F9C9-53D0C7ED15"],"dependency":["TEST-77A9774D6DBFE088F9C9-85D3849F55"],"verification":["TEST-77A9774D6DBFE088F9C9-85D3849F55"]}}
paired_requirement_tests: [{"requirement":"REQ-77A9774D6DBFE088F9C9-R154-01","test":"TEST-77A9774D6DBFE088F9C9-R154-01","status":"NotRun"},{"requirement":"REQ-77A9774D6DBFE088F9C9-R154-02","test":"TEST-77A9774D6DBFE088F9C9-R154-02","status":"NotRun"},{"requirement":"REQ-77A9774D6DBFE088F9C9-R193-01","test":"TEST-77A9774D6DBFE088F9C9-R193-01","status":"NotRun"},{"requirement":"REQ-77A9774D6DBFE088F9C9-R195-01","test":"TEST-77A9774D6DBFE088F9C9-R195-01","status":"NotRun"},{"requirement":"REQ-77A9774D6DBFE088F9C9-R196-01","test":"TEST-77A9774D6DBFE088F9C9-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"SNAPTAIL1 exact page/seal representation, source promotion interface and profile approval remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["CDC-FRONTIER0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cdc/src/change_feed.rs

**SDL-STREAM1 seam:** SDL-STREAM1 evaluates verified original/final committed row images only. If an essential image or source lineage cannot be reconstructed at the required cut, refuse or report a gap; never query latest as replacement. [Profile contract](../../../docs/implementation/125-sdl-stream1-change-semantics.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cdc/src/change_feed.rs` · **Owner:** [cdc authority](../../../docs/implementation/crates/cdc.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F34](../../../docs/implementation/features/F34.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized projection, immutable snapshot cut and retained committed suffix → deterministic snapshot batches then scoped CDC batches.

This file operates inside the cdc boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Pin cut and suffix before enumeration, emit bootstrap completion after the cut, and read committed outbox only under current scope until terminal state.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
ResnapshotRequired or PolicyRevoked cannot be returned as complete continuity.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Commit row B while snapshot emits row A and assert B appears in the suffix without a gap, including a reconnect around the completion marker.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Private progress through filtered stream history (R071)

Distinguish verified committed no-visible-output from evidence gap, cancellation and an abort that contributes no row event. The reader may skip only positively verified envelopes and only while covered by the same retention lease and definition. A required stream field missing in either admitted image blocks coverage instead of treating it as SQL NULL.

## Scoped offline and CDC continuity (R079)

Only a separately qualified profile may release an opaque continuity-only marker without hidden counts. Existing STREAM2 private empty scan stays private. Do not synthesize visible change or advance through missing lineage.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-052](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-052), [M14-054](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-054).

An explicitly selected eventual projection must report source and verified applied frontier separately from authoritative progress; lag is not proof of source absence. If a projection has applied commit n−1 while source n is committed, report its admitted older view only under the explicit projection profile, never as a strong current read.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input authoritative committed effect stream and current authorized projection; output ordered visible change batches bound to the exact source frontier. Read through a stable eligible prefix, preserve complete commit boundaries, and keep internal empty scan progress distinct from visible delivery. Drain/return snapshot and suffix credits on closure. Aborted or unresolved effects cannot enter the feed, and an internal no-visible-change advance cannot counterfeit acknowledged delivery.

## Paired interface R089 · T11

[Integration rule T11](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t11) · [Counterpart](../../../crates/samueldb-sync/src/reconciliation.contract.md).

T11 consumer of samueldb-sync/src/reconciliation: source CDC only from verified committed ordered effects and the correct projection/policy; do not consume provisional operation envelopes as commits. An authorized offline settlement publishes once under original group outcome, then any allowed stream delivery retry uses stable current-basis delivery identity without a duplicate authoritative effect.

## Paired interface R093 · P05

[Integration rule P05](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#p05) · [Counterpart](../../../crates/samueldb-cdc/src/lib.contract.md).

P05 provider counterpart to cdc/src/lib: accept exact qualified committed source coordinates, validate current projection permission, then construct scoped envelope only for verified visible change and independently track any admitted private empty progress. Release source and projection resources on cancellation after drain. Fixture filtered committed interval may move the supported internal scan coordinate; cannot mint a wider cursor or a delivered envelope for already expired authorization.

## Implementation acceptance R094-ROOT-19

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-19. Freeze typed current authorized projection and one original committed transaction. Emit its intended once-source record; redeliver on transport under same logical projected identity where permitted. Then revoke projection before a newly buffered result release; do not emit false membership Exit or expose excluded row counts. Compare original decision identity, current emission eligibility and checkpoint progress independently.

## End-to-end schedule R100-T04-1

[Implementation schedule T04](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t04) · [Step 2](../../../crates/samueldb-cdc/src/cursor.contract.md#end-to-end-schedule-r100-t04-2) · [Step 3](../../../crates/samueldb-cdc/src/retention.contract.md#end-to-end-schedule-r100-t04-3). Documentary acceptance only; not executed.

T04 · Step 1 of 3. Under explicitly qualified SNAPTAIL1, begin at retained c12, pin snapshot and suffix, then publish transaction c13 after the cut. Emit the c12 projection and its completion before c13. Suppress the c13 delivery transition in the negative control while retaining the emitted c12 evidence.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R100-T04 record independent c12 scan membership and first c13 commit lineage. Control proves c12 projection emits before its completion and c13 suffix follows; the suspended c13 delivery branch emits no fictional c13 application credit. Both pins must be present across bootstrap, and cleanup must not drop another retained lease.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require current projection authority and a pinned coherent snapshot plus verified retained committed suffix from their owners. Acquire all needed pins before reading, emit snapshot records and completion first, then offer committed eligible outbox records. Interrupted delivery belongs to session/resume; a physical abort-only terminal or leaked hidden metadata cannot be emitted as a logical change.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Keep the authorized c12 snapshot and committed c13 suffix separately pinned during the qualified SNAPTAIL1 offer. Missing expected suffix proof before bootstrap completion cannot produce a successful continuous feed. If a published item reached transport but delivery is unproved, keep delivery uncertainty separate and resume only from the verified owned cut; release unrelated attempt buffers, not backup/recovery holds.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Bind SNAPTAIL1 bootstrap completion to the exact pinned snapshot cut before consuming the eligible committed suffix. Verify credit at actual publication rather than counting prepared batches. If c13 exists but cannot yet be lawfully delivered, retain its scoped continuity proof or return explicit interruption; never publish it as part of the c12 snapshot or mark it acknowledged.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Exact SNAPTAIL1 snapshot-cut plus committed suffix needs separately qualified authorization and pin coverage. Do not enable a feed on G1-V or imply STREAM2. Missing independent c12/c13 phase and delivery evidence keeps bootstrap incomplete or fails the qualified path; no invented continuity from current root, no borrowed retention pins.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

CDC consumes exact transaction/outbox and WAL retention proof plus approved security/stream interfaces, and must not depend directly on a concrete engine or invent committed history from page diffs. Feed owner delivers only admitted authorized snapshot/suffix; missing scope or coverage keeps projection paused or explicitly unavailable.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-CDCF01: Under separately qualified SNAPTAIL1 pin the bootstrap cut at C and commit an update to one snapshot row at its next valid suffix coordinate while enumeration is paused. Compare with the hand-derived output ledger: exactly the old row in bootstrap, completion of C, then one scoped suffix update. Remove suffix availability before admission as a negative control and retain the typed gap/refusal plus source pin and emission traces; never fill from latest.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L103: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L79: Build prerequisites and handoff R110 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L85: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L97: Release qualification relevance R123 | Review section |
| Observability | L73: Implementation sign-off evidence R106 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L37: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-77A9774D6DBFE088F9C9-9E73E878F3 | 14 | requirement_group |
| REQ-77A9774D6DBFE088F9C9-53D0C7ED15 | 19 | requirement_group |
| TEST-77A9774D6DBFE088F9C9-2B1D6194EB | 24 | evidence_group |
| TEST-77A9774D6DBFE088F9C9-E6702D6CA5 | 73 | evidence_group |
| TEST-77A9774D6DBFE088F9C9-85D3849F55 | 109 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cdc.md](../../../docs/implementation/crates/cdc.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R086; L48: Input authoritative committed effect stream and current authorized projection; output ordered visible change batches bound to the exact source frontier. Read through a stable eligible prefix, preserve complete commit boundaries, and keep internal empty scan progress distinct from visible delivery. Drain/return snapshot and suffix credits on closure. Aborted or unresolved effects cannot enter the feed, and an internal no-visible-change advance cannot counterfeit acknowledged delivery. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Pin cut and suffix before enumeration, emit bootstrap completion after the cut, and read committed outbox only under current scope until terminal state.; existing IDs REQ-77A9774D6DBFE088F9C9-9E73E878F3, REQ-77A9774D6DBFE088F9C9-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L104–109, Dependency and authority boundary R127; L108: CDC consumes exact transaction/outbox and WAL retention proof plus approved security/stream interfaces, and must not depend directly on a concrete engine or invent committed history from page diffs. Feed owner delivers only admitted authorized snapshot/suffix; missing scope or coverage keeps projection paused or explicitly unavailable.; existing IDs TEST-77A9774D6DBFE088F9C9-85D3849F55 | Review applicability and completeness |
| Failure/recovery | L86–91, Failure decisions R115; L90: Keep the authorized c12 snapshot and committed c13 suffix separately pinned during the qualified SNAPTAIL1 offer. Missing expected suffix proof before bootstrap completion cannot produce a successful continuous feed. If a published item reached transport but delivery is unproved, keep delivery uncertainty separate and resume only from the verified owned cut; release unrelated attempt buffers, not backup/recovery holds. | Review applicability and completeness |
| Acceptance evidence | L110–116, Implementation evidence packet R132; L114: R132-CDCF01: Under separately qualified SNAPTAIL1 pin the bootstrap cut at C and commit an update to one snapshot row at its next valid suffix coordinate while enumeration is paused. Compare with the hand-derived output ledger: exactly the old row in bootstrap, completion of C, then one scoped suffix update. Remove suffix availability before admission as a negative control and retain the typed gap/refusal plus source pin and emission traces; never fill from latest.; existing IDs TEST-77A9774D6DBFE088F9C9-85D3849F55 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-77A9774D6DBFE088F9C9-9E73E878F3, REQ-77A9774D6DBFE088F9C9-53D0C7ED15 and existing verification identifiers TEST-77A9774D6DBFE088F9C9-85D3849F55 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized projection, frozen snapshot and retained committed suffix -> snapshot batches, exact boundary and scoped committed changes.

Controlling and related design paths: [cdc.md](../../../docs/implementation/crates/cdc.md) · [change_record.contract.md](change_record.contract.md) · [cursor.contract.md](cursor.contract.md).

### Normative behaviour and paired acceptance

**REQ-77A9774D6DBFE088F9C9-R154-01.** Feed MUST pin cut and complete required suffix before claiming continuous snapshot-to-log transition.

**TEST-77A9774D6DBFE088F9C9-R154-01 (NotRun; verifies REQ-77A9774D6DBFE088F9C9-R154-01).** NotRun: Advance source after emitted first snapshot batch, drop required intervening log segment before completion; report resnapshot instead of continuous stream.

**REQ-77A9774D6DBFE088F9C9-R154-02.** Feed MUST revalidate current projection authority before emitting suffix and avoid revealing hidden rows via counts.

**TEST-77A9774D6DBFE088F9C9-R154-02 (NotRun; verifies REQ-77A9774D6DBFE088F9C9-R154-02).** NotRun: Revoke projection between snapshot completion and first suffix event; no unauthorized event or hidden row count emitted.

### Applicability and remaining decisions

CDC observes committed source; no transaction mutation or stream transport ownership.

**Open before D4:** Snapshot/log crossover oracle and redaction tests remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

For SNAPTAIL1, represent snapshot traversal, verified full BootstrapSeal, authorized isolated-base promotion, and eligible tail as distinct phases. A snapshot page accepted by output does not complete bootstrap; retain the original S and suffix pin across the transition and recheck grant before promotion rather than letting tail output overwrite an incomplete base. STREAM2 remains separately scoped without initial snapshot.

Readiness: targeted design refinement only. SNAPTAIL1 exact page/seal representation, source promotion interface and profile approval remain open. No activation or implementation conformance is claimed.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [391-r058-subscription-depth-contract.md](../../../docs/implementation/391-r058-subscription-depth-contract.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md).

**REQ-77A9774D6DBFE088F9C9-R193-01.** Tail delivery MUST remain gated until both complete seal evidence and authorized promotion of the original bootstrap base.

**TEST-77A9774D6DBFE088F9C9-R193-01 (NotRun; verifies REQ-77A9774D6DBFE088F9C9-R193-01).** At S enumerate two pages; deliver both, then deny promotion before first tail frame. Neither live subscription nor tail delivery occurs; retain/settle only the owned original cut and suffix references.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** SNAPTAIL1 exact page/seal representation, source promotion interface and profile approval remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Validate complete ordered unique fixture batch before count/nth result, never return valid prefix from damaged trailing row; no source access or emission.

Scoped only to CDC-FRONTIER0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [125-sdl-stream1-change-semantics.md](../../../docs/implementation/125-sdl-stream1-change-semantics.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [129-c1-checkpoint-format-and-publication.md](../../../docs/implementation/129-c1-checkpoint-format-and-publication.md) · [130-stream2-retention-and-recovery.md](../../../docs/implementation/130-stream2-retention-and-recovery.md) · [391-r058-subscription-depth-contract.md](../../../docs/implementation/391-r058-subscription-depth-contract.md).

**REQ-77A9774D6DBFE088F9C9-R195-01.** Projection reference MUST not expose a partial complete transaction batch candidate.

**TEST-77A9774D6DBFE088F9C9-R195-01 (NotRun; verifies REQ-77A9774D6DBFE088F9C9-R195-01).** CF0-02 two eligible observations, nth1 Update; damaged last no result even nth0.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cdc/src/change_feed.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CDC-FRONTIER0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-77A9774D6DBFE088F9C9-R196-01.** Preserve exact approved role crates/samueldb-cdc/src/change_feed.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-77A9774D6DBFE088F9C9-R196-01 (NotRun; verifies REQ-77A9774D6DBFE088F9C9-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cdc/src/change_feed.contract.md membership and scope CDC-FRONTIER0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Exact scoped inert reference source

**REQ-77A9774D6DBFE088F9C9-R234-CDC-01.** Verify complete strictly ordered unique input and all authorized before/after transitions before counting or nth result, second exact scan for requested visible event, work prechecked, no partial result on damaged suffix. Existing broader operational profiles and source ownership remain held. No active workspace/lock or provider activation.

**TEST-77A9774D6DBFE088F9C9-R234-CDC-01 (NotRun in design; verifies REQ-77A9774D6DBFE088F9C9-R234-CDC-01).** Independently execute named CF0 or C1S fixture obligations under exact isolated selected graph, positive and malformed scope/bytes/coverage/grant controls. Compiler, selected graph and actual runtime evidence recorded separately from the design.
