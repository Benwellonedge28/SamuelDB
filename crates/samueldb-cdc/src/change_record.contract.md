---
document_id: "SDB-DOC-F76AD264369BFC74C753"
title: "Rust contract: crates/samueldb-cdc/src/change_record.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cdc/src/change_record.rs"
contract_level: 4
design_path: "crates/samueldb-cdc/src/change_record.contract.md"
implementation_path: "crates/samueldb-cdc/src/change_record.rs"
parent_contract: "docs/implementation/crates/cdc.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F76AD264369BFC74C753-813FFB0E44","REQ-F76AD264369BFC74C753-6D2BA34116","REQ-F76AD264369BFC74C753-R154-01","REQ-F76AD264369BFC74C753-R154-02","REQ-F76AD264369BFC74C753-R193-01","REQ-F76AD264369BFC74C753-R195-01","REQ-F76AD264369BFC74C753-R196-01"]
test_ids: ["TEST-F76AD264369BFC74C753-A2E94225D0","TEST-F76AD264369BFC74C753-275DA258E8","TEST-F76AD264369BFC74C753-28E4535CA7","TEST-F76AD264369BFC74C753-R154-01","TEST-F76AD264369BFC74C753-R154-02","TEST-F76AD264369BFC74C753-R193-01","TEST-F76AD264369BFC74C753-R195-01","TEST-F76AD264369BFC74C753-R196-01"]
referenced_requirement_ids: ["F34"]
prior_document_sha256: "5aea53b654ced9cccfbb2834aa62628f9cecf0b50b0fc40628e44cabdd658f58"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a74fd65c723cf3507fe38ad15c93c653acc5340c645e87c032718c980a6c91bd"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F76AD264369BFC74C753-813FFB0E44","REQ-F76AD264369BFC74C753-6D2BA34116"],"dependency":["TEST-F76AD264369BFC74C753-28E4535CA7"],"verification":["TEST-F76AD264369BFC74C753-28E4535CA7"]}}
paired_requirement_tests: [{"requirement":"REQ-F76AD264369BFC74C753-R154-01","test":"TEST-F76AD264369BFC74C753-R154-01","status":"NotRun"},{"requirement":"REQ-F76AD264369BFC74C753-R154-02","test":"TEST-F76AD264369BFC74C753-R154-02","status":"NotRun"},{"requirement":"REQ-F76AD264369BFC74C753-R193-01","test":"TEST-F76AD264369BFC74C753-R193-01","status":"NotRun"},{"requirement":"REQ-F76AD264369BFC74C753-R195-01","test":"TEST-F76AD264369BFC74C753-R195-01","status":"NotRun"},{"requirement":"REQ-F76AD264369BFC74C753-R196-01","test":"TEST-F76AD264369BFC74C753-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact projection-specific envelope identity/encoding extension and qualified source adapter remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["CDC-FRONTIER0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cdc/src/change_record.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cdc/src/change_record.rs` · **Owner:** [cdc authority](../../../docs/implementation/crates/cdc.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F34](../../../docs/implementation/features/F34.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Published transaction intent and authorized projection → canonical filtered change envelope with permitted boundary/provenance.

This file operates inside the cdc boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check committed authority and epoch before encoding authorized rows, preserve replay identity and transaction boundary, and never expose filtered-out row counts.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
UncommittedIntent or ScopeDenied yields no CDC record for the unqualified work.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Filter two of three committed rows and verify one visible row with a boundary, but no hidden count in public envelope or diagnostics.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Atomic time-series correction across buckets (R075)

For existing qualified atomic correction consumers, represent old/new bucket changes as one source transaction group with exact membership at canonical ascending bucket ordinal and original receipt identity. Replay exact group once logically; missing retained member cannot be fabricated as an empty bucket or delivered as a complete correction.

## Scoped offline and CDC continuity (R079)

Keep canonical event identity separate from projected delivery identity. Digest/projection generation scope dedupe; two qualified projections of same event may differ without implying original corruption or interchangeable acknowledgment.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ProjectPublishedChange accepts verified committed origin, original logical event identity and a complete authorized before/after projection basis. Resolve identity and required image availability first, evaluate authorized shape independently from hidden row data, then produce an admitted ordered envelope or scoped incomplete/denied status. An absent required old image does not mean FALSE membership. Two subscriptions may project the same authoritative effect differently; prevent one projection's delivery identity acknowledging the other.

## Paired interface R092 · R11

[Integration rule R11](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r11) · [Counterpart](../../../crates/samueldb-stream/src/stream.contract.md).

R11 producer for stream/src/stream: emit only completely verified scoped committed change envelope with exact partition/snapshot lineage and authorized projection. A filtered commit can be internal progress without public empty data frame unless separately admitted. Envelopes with matching projections from two streams still have distinct scope/lease ownership.

## Implementation acceptance R097-STORAGE-22

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate PROJECTION-IDENTITY-SUBSTITUTION: project one verified committed mutation to eligible views A/B under distinct admitted projection identities with matching visible payload bytes. Scope-correct exact record identity can be offered under A, but neither transport acknowledgement nor B's equal bytes acknowledge A. Terminate failed offer before new effect, releasing temporary projection state while preserving the original resolved identity.

## End-to-end schedule R101-T10-1

[Implementation schedule T10](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t10) · [Step 2](../../../crates/samueldb-cdc/src/checkpoint_format.contract.md#end-to-end-schedule-r101-t10-2) · [Step 3](../../../crates/samueldb-cdc/src/lib.contract.md#end-to-end-schedule-r101-t10-3). Documentary acceptance only; not executed.

T10 · Step 1 of 3. In a qualified scoped feed, observe a two-change committed operation under one logical commit plus an abort-only physical terminal. Freeze redacted, ordered change identities, preserving the distinct terminal evidence without inventing a committed event for the abort. Negative supplies the abort physical cursor as a commit position; reject the substitution.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Check T10 against a fixture ledger with one logical commit, ordered redacted changes 1 and 2, and a separate abort-only physical terminal that contributes zero data changes. The change-record owner must retain both position classes and ordered output evidence. An injected abort cursor accepted as a commit position, a third visible event, or disclosure before redaction blocks sign-off.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require the transaction/history owner to supply a verified committed operation, ordered scoped row effects and separately tagged abort-terminal evidence. Apply authorized redaction before passing logical changes to delivery, keeping physical terminal evidence separate. Missing commit proof or a substituted abort cursor stops event formation without emitting placeholder changes.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

An exact scoped committed logical decision can supply its original ordered change identities; an abort-only physical terminal supplies no committed event. If record sequence or provenance disagrees, halt before disclosure and retain needed owner evidence for resolving the gap. Retrying the feed may replay eligible committed records, not invent an effect from the physical offset or duplicate logical intent.

## Master clause reconciliation R118 M14-018

[Pinned master clause M14-018](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L716-L716) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-018). Reviewed-partial; design only, runtime NotRun.

Project transaction history from authoritative published logical decisions within the declared scope and revision. Maintain distinct original commit, per-change order and physical-terminal identity; a valid physical abort can explain retention without emitting a committed event. Unknown or unretained historical scope must not be fabricated from the current row image.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Gate logical change-record exposure on the chosen SNAPTAIL1 or STREAM2 feed's verified outbox/commit scope, not physical append or abort coordinates. A fixture that emits an abort-only terminal as a committed event blocks that named feed; leave projection unavailable until exact authorized two-change control and abort-only negative are witnessed. G1-V remains unchanged.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use the declared transaction and WAL edges to consume only verified logical change provenance, with security/current stream scope for disclosure. CDC must not import page formats or concrete providers to infer committed business effects from recovered raw bytes. An abort-only terminal or incomplete dependency becomes no committed event, not an invented delete.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-CDCF02: Feed a scoped committed update with captured old amount 1 and final amount 3 to a subscription that projects amounts greater than 2. Retain the independently derived boundary-entry result and commit identity; then remove the essential original image and show explicit gap/refusal with no replacement by the now-latest value. Keep physical WAL events out of expected output.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L45: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R115 | Review section |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L83: Release qualification relevance R124 | Review section |
| Observability | L59: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F76AD264369BFC74C753-813FFB0E44 | 12 | requirement_group |
| REQ-F76AD264369BFC74C753-6D2BA34116 | 17 | requirement_group |
| TEST-F76AD264369BFC74C753-A2E94225D0 | 22 | evidence_group |
| TEST-F76AD264369BFC74C753-275DA258E8 | 59 | evidence_group |
| TEST-F76AD264369BFC74C753-28E4535CA7 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cdc.md](../../../docs/implementation/crates/cdc.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R088; L40: ProjectPublishedChange accepts verified committed origin, original logical event identity and a complete authorized before/after projection basis. Resolve identity and required image availability first, evaluate authorized shape independently from hidden row data, then produce an admitted ordered envelope or scoped incomplete/denied status. An absent required old image does not mean FALSE membership. Two subscriptions may project the same authoritative effect differently; prevent one projection' […] | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check committed authority and epoch before encoding authorized rows, preserve replay identity and transaction boundary, and never expose filtered-out row counts.; existing IDs REQ-F76AD264369BFC74C753-813FFB0E44, REQ-F76AD264369BFC74C753-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R129; L94: Use the declared transaction and WAL edges to consume only verified logical change provenance, with security/current stream scope for disclosure. CDC must not import page formats or concrete providers to infer committed business effects from recovered raw bytes. An abort-only terminal or incomplete dependency becomes no committed event, not an invented delete.; existing IDs TEST-F76AD264369BFC74C753-28E4535CA7 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R115; L76: An exact scoped committed logical decision can supply its original ordered change identities; an abort-only physical terminal supplies no committed event. If record sequence or provenance disagrees, halt before disclosure and retain needed owner evidence for resolving the gap. Retrying the feed may replay eligible committed records, not invent an effect from the physical offset or duplicate logical intent. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R132; L100: R132-CDCF02: Feed a scoped committed update with captured old amount 1 and final amount 3 to a subscription that projects amounts greater than 2. Retain the independently derived boundary-entry result and commit identity; then remove the essential original image and show explicit gap/refusal with no replacement by the now-latest value. Keep physical WAL events out of expected output.; existing IDs TEST-F76AD264369BFC74C753-28E4535CA7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F76AD264369BFC74C753-813FFB0E44, REQ-F76AD264369BFC74C753-6D2BA34116 and existing verification identifiers TEST-F76AD264369BFC74C753-28E4535CA7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Published transaction proof and current authorized projection -> stable filtered change envelope.

Controlling and related design paths: [cdc.md](../../../docs/implementation/crates/cdc.md) · [change_feed.contract.md](change_feed.contract.md) · [cursor.contract.md](cursor.contract.md).

### Normative behaviour and paired acceptance

**REQ-F76AD264369BFC74C753-R154-01.** Change-record encoder MUST refuse uncommitted intent even if payload is identical to a committed event.

**TEST-F76AD264369BFC74C753-R154-01 (NotRun; verifies REQ-F76AD264369BFC74C753-R154-01).** NotRun: Compare proposed row write and committed row with same contents but different proof; only committed authorized intent yields record.

**REQ-F76AD264369BFC74C753-R154-02.** Change-record envelope MUST retain visible transaction boundary without disclosing count of filtered sibling rows.

**TEST-F76AD264369BFC74C753-R154-02 (NotRun; verifies REQ-F76AD264369BFC74C753-R154-02).** NotRun: Project one row from committed transaction with three hidden siblings; visible envelope has boundary but no hidden counts or IDs in diagnostics.

### Applicability and remaining decisions

Record authority is projection of committed evidence, not a commit receipt generator.

**Open before D4:** Exact envelope and redaction implementation remain unverified.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Projection-specific envelope construction first proves committed complete transaction evidence and separately qualifies predicate use and output transform on the same immutable context. Encode permitted change kinds from qualified before/after states, retaining visible transaction identity without internal count; if any needed preimage is absent, return gap instead of converting a missing image to null or Exit.

Readiness: targeted design refinement only. Exact projection-specific envelope identity/encoding extension and qualified source adapter remain open. No activation or implementation conformance is claimed.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [391-r058-subscription-depth-contract.md](../../../docs/implementation/391-r058-subscription-depth-contract.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md).

**REQ-F76AD264369BFC74C753-R193-01.** A change envelope MUST distinguish proved absent before/after under the admitted image contract from unavailable evidence.

**TEST-F76AD264369BFC74C753-R193-01 (NotRun; verifies REQ-F76AD264369BFC74C753-R193-01).** For update changing predicate membership, remove required before-image evidence but leave after-image and transaction stamp valid; no Enter/Update/Exit, no hidden count, and gap/refusal retained at original position.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact projection-specific envelope identity/encoding extension and qualified source adapter remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Exact four-case membership transition table over authorized synthetic scalar images plus Absent/Missing distinction; true/true Update even identical projected value.

Scoped only to CDC-FRONTIER0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [125-sdl-stream1-change-semantics.md](../../../docs/implementation/125-sdl-stream1-change-semantics.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [128-sdl-stream2-restart-resume.md](../../../docs/implementation/128-sdl-stream2-restart-resume.md) · [129-c1-checkpoint-format-and-publication.md](../../../docs/implementation/129-c1-checkpoint-format-and-publication.md) · [130-stream2-retention-and-recovery.md](../../../docs/implementation/130-stream2-retention-and-recovery.md) · [391-r058-subscription-depth-contract.md](../../../docs/implementation/391-r058-subscription-depth-contract.md).

**REQ-F76AD264369BFC74C753-R195-01.** Change model MUST not fabricate null/nonmember from missing or denied image.

**TEST-F76AD264369BFC74C753-R195-01 (NotRun; verifies REQ-F76AD264369BFC74C753-R195-01).** CF0-01 identical projected 7→7 Update; missing preimage Gap.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cdc/src/change_record.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CDC-FRONTIER0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cdc.md](../../../docs/implementation/crates/cdc.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F76AD264369BFC74C753-R196-01.** Preserve exact approved role crates/samueldb-cdc/src/change_record.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-F76AD264369BFC74C753-R196-01 (NotRun; verifies REQ-F76AD264369BFC74C753-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cdc/src/change_record.contract.md membership and scope CDC-FRONTIER0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Exact scoped inert reference source

**REQ-F76AD264369BFC74C753-R234-CDC-01.** Exact four-case synthetic admitted membership table, Truth Unknown nonmember, Missing or incomplete Gap; denied or mismatched scope Refused. Identical visible values still Update; no raw field or live event. Existing broader operational profiles and source ownership remain held. No active workspace/lock or provider activation.

**TEST-F76AD264369BFC74C753-R234-CDC-01 (NotRun in design; verifies REQ-F76AD264369BFC74C753-R234-CDC-01).** Independently execute named CF0 or C1S fixture obligations under exact isolated selected graph, positive and malformed scope/bytes/coverage/grant controls. Compiler, selected graph and actual runtime evidence recorded separately from the design.
