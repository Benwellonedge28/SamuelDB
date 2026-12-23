---
document_id: "SDB-DOC-A7BE9CDB7FFD42BAF1D1"
title: "Rust contract: crates/samueldb-sync/src/change.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-sync/src/change.rs"
contract_level: 4
design_path: "crates/samueldb-sync/src/change.contract.md"
implementation_path: "crates/samueldb-sync/src/change.rs"
parent_contract: "docs/implementation/crates/sync.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A7BE9CDB7FFD42BAF1D1-813FFB0E44","REQ-A7BE9CDB7FFD42BAF1D1-6D2BA34116","REQ-A7BE9CDB7FFD42BAF1D1-R154-01","REQ-A7BE9CDB7FFD42BAF1D1-R154-02","REQ-A7BE9CDB7FFD42BAF1D1-R193-01","REQ-A7BE9CDB7FFD42BAF1D1-R195-01","REQ-A7BE9CDB7FFD42BAF1D1-R196-01"]
test_ids: ["TEST-A7BE9CDB7FFD42BAF1D1-A2E94225D0","TEST-A7BE9CDB7FFD42BAF1D1-E3641F06A0","TEST-A7BE9CDB7FFD42BAF1D1-83E15902D6","TEST-A7BE9CDB7FFD42BAF1D1-R154-01","TEST-A7BE9CDB7FFD42BAF1D1-R154-02","TEST-A7BE9CDB7FFD42BAF1D1-R193-01","TEST-A7BE9CDB7FFD42BAF1D1-R195-01","TEST-A7BE9CDB7FFD42BAF1D1-R196-01"]
referenced_requirement_ids: ["F10","F35"]
prior_document_sha256: "cc5c536e618cfbdd140979b921a7c2d07febfda3bc7434d7c7e980e7c914224b"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "345a1f775417b99ff329051f7b3d1eef5459d499dee27caa4b04e2484e1013f3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-A7BE9CDB7FFD42BAF1D1-813FFB0E44","REQ-A7BE9CDB7FFD42BAF1D1-6D2BA34116"],"dependency":["TEST-A7BE9CDB7FFD42BAF1D1-83E15902D6"],"verification":["TEST-A7BE9CDB7FFD42BAF1D1-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-A7BE9CDB7FFD42BAF1D1-R154-01","test":"TEST-A7BE9CDB7FFD42BAF1D1-R154-01","status":"NotRun"},{"requirement":"REQ-A7BE9CDB7FFD42BAF1D1-R154-02","test":"TEST-A7BE9CDB7FFD42BAF1D1-R154-02","status":"NotRun"},{"requirement":"REQ-A7BE9CDB7FFD42BAF1D1-R193-01","test":"TEST-A7BE9CDB7FFD42BAF1D1-R193-01","status":"NotRun"},{"requirement":"REQ-A7BE9CDB7FFD42BAF1D1-R195-01","test":"TEST-A7BE9CDB7FFD42BAF1D1-R195-01","status":"NotRun"},{"requirement":"REQ-A7BE9CDB7FFD42BAF1D1-R196-01","test":"TEST-A7BE9CDB7FFD42BAF1D1-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact offline canonical envelope, digest registry and authentication profile remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["OFF1-SETTLE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-sync/src/change.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-sync/src/change.rs` · **Owner:** [sync authority](../../../docs/implementation/crates/sync.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F35](../../../docs/implementation/features/F35.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Device/incarnation/sequence, canonical operation digest and qualified schema/base → immutable staged change envelope.

This file operates inside the sync boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate identity, declared canonical encoding, bounded payload and registered scope before comparing against previous receipt or preparing local effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
OperationIdentityMismatch or ScopeDenied refuses reuse with another digest or incarnation and exposes no prior payload.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Send an operation twice with same identity but changed value and verify only the original can own the durable disposition.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped offline and CDC continuity (R079)

Authenticate complete exact dependency manifest, including explicit empty membership, ordering and digest before using its effects. Removing one predecessor field invalidates original envelope even when mutation bytes match.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

VerifyOfflineEnvelope takes scoped initial Store/Device/Incarnation and exact declared source schema, order coordinate and immutable canonical digest. Match authorized scope and required clock evidence before decoding remaining body, freeze original canonical intent then admit translation only under approved evidence preserving the original identity. Fixture table-field rename by stable ID can qualify a new staged effect under existing approved mapping; changed exact scale requires review, not silently rewriting the original digest.

## Paired interface R090 · F10

[Integration rule F10](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f10) · [Counterpart](../../../crates/samueldb-sync/src/synchronizer.contract.md).

F10 producer for sync/src/synchronizer: seal canonical original bytes, exact ordered member digests, device incarnation and operation identity after scoped checking. A set of independently valid members cannot be considered a whole group if a required member is missing. Fixture same replay number for two device incarnations must remain two independent lineage references.

## Implementation acceptance R097-STORAGE-30

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate CANONICAL-PROVISIONAL-REPLAY: input original operation under scoped device incarnation and exact canonical bytes; demonstrate group inventory stable across reconnect. Reordered or altered effect-bearing group under same key cannot replace original digest, even if application rows appear equal. Refuse before staging a new effect, preserving original provisional proof and returning private normalization scratch.

## End-to-end schedule R099-T08-1

[Implementation schedule T08](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t08) · [Step 2](../../../crates/samueldb-sync/src/offline.contract.md#end-to-end-schedule-r099-t08-2) · [Step 3](../../../crates/samueldb-sync/src/reconciliation.contract.md#end-to-end-schedule-r099-t08-3). Documentary acceptance only; not executed.

T08 · Step 1 of 3. Seal original two-member group G under exact historical typed intent, device incarnation and canonical member digests. Authorized exact rename mapping may generate separate target evidence, but original identity remains frozen. An altered second member with same label/key cannot reuse exact group or be treated as harmless configuration change.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

In R099-T08 capture the two exact member identities, canonical historical intent and device incarnation using an independent fixture description. Resubmit an altered group retaining the same labels; reject mismatched binding before authoritative effect. A signed or formatted payload alone cannot pass as original intent; no staged member is cleared from a partial or different receipt.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build the immutable pending intent group from exact device identity, complete member list and approved canonical historical representation before handing it to qualified OFF1 admission. Maintain stable original group identity independently of transport attempts. A partial, changed or cross-device group cannot reuse original proof, and grouping alone doesn't create authority to apply or retire members.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A complete immutable pending intent group under one exact device identity can advance to OFF1 admission, not directly apply or retire members. A changed, partial or cross-device group refuses reuse of original proof, even after transport cancellation. Drain only attempt-private state and retain pending original membership; retry the same qualified group after checking its authoritative outcome, or admit a changed group independently.

## Master clause reconciliation R118 M14-058

[Pinned master clause M14-058](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L775-L775) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-058). Reviewed-partial; design only, runtime NotRun.

Canonicalize and freeze the scope, original operation set, ordered members and intent identity before offline transmission. Repeated transport under the approved scope does not create a new intent; same label with conflicting member bytes must not deduplicate to success. The qualified owner still must return exact original outcome evidence before acknowledging any effect or retiring provisional rows.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Separately named OFF1 requires exact canonical original group membership, historical schema and device-incarnation continuity before any effects. A same-label changed group cannot settle or retire existing pending intent. Keep upload-only data inert and preserve original unresolved state when proof is missing; requalify with exact scope and independent owner receipt comparisons.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Build the pending group from typed core device identity, catalog-qualified historical schema and security/resource admission. Do not depend on protocol or stream to derive original group identity from re-uploads or replace a transaction receipt with delivery proof. Partial membership, different incarnation or missing canonical source proof leaves the original group pending without a new effect.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Construct one OFF1 original group with members a and b under device D incarnation 2 and exact historical schema. Replay identical transmission, then omit b or substitute incarnation 3 while preserving upload label. Only original canonical group can enter original resolution; no altered input may clear pending members. Retain membership/identity digest and authoritative effect/retirement counters independently of transmitted labels.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A7BE9CDB7FFD42BAF1D1-813FFB0E44 | 12 | requirement_group |
| REQ-A7BE9CDB7FFD42BAF1D1-6D2BA34116 | 17 | requirement_group |
| TEST-A7BE9CDB7FFD42BAF1D1-A2E94225D0 | 22 | evidence_group |
| TEST-A7BE9CDB7FFD42BAF1D1-E3641F06A0 | 55 | evidence_group |
| TEST-A7BE9CDB7FFD42BAF1D1-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sync.md](../../../docs/implementation/crates/sync.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: VerifyOfflineEnvelope takes scoped initial Store/Device/Incarnation and exact declared source schema, order coordinate and immutable canonical digest. Match authorized scope and required clock evidence before decoding remaining body, freeze original canonical intent then admit translation only under approved evidence preserving the original identity. Fixture table-field rename by stable ID can qualify a new staged effect under existing approved mapping; changed exact scale requires review, not s […] | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate identity, declared canonical encoding, bounded payload and registered scope before comparing against previous receipt or preparing local effect.; existing IDs REQ-A7BE9CDB7FFD42BAF1D1-813FFB0E44, REQ-A7BE9CDB7FFD42BAF1D1-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Build the pending group from typed core device identity, catalog-qualified historical schema and security/resource admission. Do not depend on protocol or stream to derive original group identity from re-uploads or replace a transaction receipt with delivery proof. Partial membership, different incarnation or missing canonical source proof leaves the original group pending without a new effect.; existing IDs TEST-A7BE9CDB7FFD42BAF1D1-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: A complete immutable pending intent group under one exact device identity can advance to OFF1 admission, not directly apply or retire members. A changed, partial or cross-device group refuses reuse of original proof, even after transport cancellation. Drain only attempt-private state and retain pending original membership; retry the same qualified group after checking its authoritative outcome, or admit a changed group independently. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Construct one OFF1 original group with members a and b under device D incarnation 2 and exact historical schema. Replay identical transmission, then omit b or substitute incarnation 3 while preserving upload label. Only original canonical group can enter original resolution; no altered input may clear pending members. Retain membership/identity digest and authoritative effect/retirement counters independently of transmitted labels.; existing IDs TEST-A7BE9CDB7FFD42BAF1D1-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-A7BE9CDB7FFD42BAF1D1-813FFB0E44, REQ-A7BE9CDB7FFD42BAF1D1-6D2BA34116 and existing verification identifiers TEST-A7BE9CDB7FFD42BAF1D1-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Device incarnation, sequence, schema/base and canonical digest to immutable staged envelope.

Controlling and related design paths: [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [sync.md](../../../docs/implementation/crates/sync.md) · [offline.contract.md](offline.contract.md) · [checkpoint.contract.md](checkpoint.contract.md).

### Normative behaviour and paired acceptance

**REQ-A7BE9CDB7FFD42BAF1D1-R154-01.** Envelope MUST bind stable operation identity and exact digest.

**TEST-A7BE9CDB7FFD42BAF1D1-R154-01 (NotRun; verifies REQ-A7BE9CDB7FFD42BAF1D1-R154-01).** NotRun — Submit device D/incarnation 3/seq 12 with value 3, then same key with 4; second conflicts.

**REQ-A7BE9CDB7FFD42BAF1D1-R154-02.** Envelope MUST remain provisional before destination authority.

**TEST-A7BE9CDB7FFD42BAF1D1-R154-02 (NotRun; verifies REQ-A7BE9CDB7FFD42BAF1D1-R154-02).** NotRun — Serialize authenticated local change and send transport ack; no authoritative mutation or committed CDC asserted.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Preserve immutable original device/sequence/incarnation/authenticated scope, original declared schema and exact canonical request digest. A target migration may derive a separate qualified effect digest but cannot alter historical operation or its signed bytes. Queue serialization is provisional, never an authoritative committed receipt.

Readiness: targeted design refinement only. Exact offline canonical envelope, digest registry and authentication profile remain open. No activation or implementation conformance is claimed.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [390-r058-offline-settlement-contract.md](../../../docs/implementation/390-r058-offline-settlement-contract.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-A7BE9CDB7FFD42BAF1D1-R193-01.** Offline change admission MUST reject edited payload reusing original identity even if target descriptor/effect appears equivalent.

**TEST-A7BE9CDB7FFD42BAF1D1-R193-01 (NotRun; verifies REQ-A7BE9CDB7FFD42BAF1D1-R193-01).** Stage op K with original Decimal 1.00 under S1; submit same K with payload 1.0 or changed schema tag. Even equal numeric value does not bypass original digest mismatch; no target write unless separately authorized corrected identity.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact offline canonical envelope, digest registry and authentication profile remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Compare complete immutable historical identity and original digest, group ordered membership and sequence, not modified payload or target-derived digest.

Scoped only to OFF1-SETTLE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [390-r058-offline-settlement-contract.md](../../../docs/implementation/390-r058-offline-settlement-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [200-offline-provisional-batches.md](../../../docs/implementation/200-offline-provisional-batches.md) · [201-offline-bounded-reconnect.md](../../../docs/implementation/201-offline-bounded-reconnect.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-A7BE9CDB7FFD42BAF1D1-R195-01.** Change model MUST reject changed original digest or identity despite equivalent derived semantics.

**TEST-A7BE9CDB7FFD42BAF1D1-R195-01 (NotRun; verifies REQ-A7BE9CDB7FFD42BAF1D1-R195-01).** OF0-02 changed schema/digest cannot reuse original key under same group.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-sync/src/change.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): OFF1-SETTLE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-A7BE9CDB7FFD42BAF1D1-R196-01.** Preserve exact approved role crates/samueldb-sync/src/change.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-A7BE9CDB7FFD42BAF1D1-R196-01 (NotRun; verifies REQ-A7BE9CDB7FFD42BAF1D1-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-sync/src/change.contract.md membership and scope OFF1-SETTLE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-A7BE9CDB7FFD42BAF1D1-R235-01.** Exact complete immutable same-scope contiguous sequence group, duplicate operation key rejects, original request/historical schema/digest retained. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-A7BE9CDB7FFD42BAF1D1-R235-01 (NotRun in design; verifies REQ-A7BE9CDB7FFD42BAF1D1-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
