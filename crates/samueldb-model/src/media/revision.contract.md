---
document_id: "SDB-DOC-6CCEEDD488FE721EFC92"
title: "Contract: crates/samueldb-model/src/media/revision.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/media/revision.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/media/revision.contract.md"
implementation_path: "crates/samueldb-model/src/media/revision.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6CCEEDD488FE721EFC92-R153-01","REQ-6CCEEDD488FE721EFC92-R153-02","REQ-6CCEEDD488FE721EFC92-R193-01","REQ-6CCEEDD488FE721EFC92-R195-01","REQ-6CCEEDD488FE721EFC92-R196-01","REQ-6CCEEDD488FE721EFC92-R235-01"]
test_ids: ["TEST-6CCEEDD488FE721EFC92-91F18CA287","TEST-6CCEEDD488FE721EFC92-6E05B205D0","TEST-6CCEEDD488FE721EFC92-R153-01","TEST-6CCEEDD488FE721EFC92-R153-02","TEST-6CCEEDD488FE721EFC92-R193-01","TEST-6CCEEDD488FE721EFC92-R195-01","TEST-6CCEEDD488FE721EFC92-R196-01","TEST-6CCEEDD488FE721EFC92-R235-01"]
referenced_requirement_ids: []
prior_document_sha256: "261ea168779d55472dcb37628d2eed2cadde08c96374e3541e52af74cce8a3c4"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "143f20d4aefa9047edc209f9c63879ecc8678211005b049cef9da461fe9ca233"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-6CCEEDD488FE721EFC92-6E05B205D0"],"verification":["TEST-6CCEEDD488FE721EFC92-6E05B205D0"]}}
paired_requirement_tests: [{"requirement":"REQ-6CCEEDD488FE721EFC92-R153-01","test":"TEST-6CCEEDD488FE721EFC92-R153-01","status":"NotRun"},{"requirement":"REQ-6CCEEDD488FE721EFC92-R153-02","test":"TEST-6CCEEDD488FE721EFC92-R153-02","status":"NotRun"},{"requirement":"REQ-6CCEEDD488FE721EFC92-R193-01","test":"TEST-6CCEEDD488FE721EFC92-R193-01","status":"NotRun"},{"requirement":"REQ-6CCEEDD488FE721EFC92-R195-01","test":"TEST-6CCEEDD488FE721EFC92-R195-01","status":"NotRun"},{"requirement":"REQ-6CCEEDD488FE721EFC92-R196-01","test":"TEST-6CCEEDD488FE721EFC92-R196-01","status":"NotRun"},{"requirement":"REQ-6CCEEDD488FE721EFC92-R235-01","test":"TEST-6CCEEDD488FE721EFC92-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Immutable revision registration and byte assurance profile"}
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-MEDIA1-range-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
approved_design_scopes: ["MODEL-MEDIA1-range-pure: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-model/src/media/revision.rs

**Proposed Safe Rust source; not implemented.** Owner: model. [Multimodal model](../../../../docs/implementation/153-multimodal-model-and-authority.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Immutable original-byte descriptor, length, digest and representation/profile provenance.

## Required acceptance
A new/transcoded byte sequence never rewrites existing revision identity.

## Current-source derivative publication (R068)

Separate immutable source revision from the current search membership/slot generation. On verified source switch advance its collecting membership generation and withdraw predecessor active slots in the same decision, without changing old revision identity.

## Multimodal identity and typed coordinates (R081)

Bind original byte length, original digest and representation provenance to one immutable RevisionID under its AssetID. A transcoded or cropped file cannot be supplied as the original just because its pixel interpretation matches. A byte-for-byte copy under another typed asset identity does not satisfy a revision-keyed proof; retain historical metadata only under its independently governed read path.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

SealOriginalRevision takes authorized staging identity, declared exact stream length, original SHA-256 and ordered part evidence. Walk verified positions from zero, check next offset equals current end, advance by checked part length, verify total and original digest before producing inert seal bound to owner/scope. Fixture contiguous 2+3 parts yield exact length 5; swapping parts of equal length can pass total arithmetic but fails order/digest proof and cannot produce a publishable seal.

## Paired interface R089 · N09

[Integration rule N09](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n09) · [Counterpart](../../../../crates/samueldb-model/src/media/selector.contract.md).

N09 → crates/samueldb-model/src/media/selector.contract.md. PublishRepresentationReference takes committed source revision, exact representation ID/digest, coordinate-profile binding and verified authority; the revision pointer only names the immutable source, not a generic reattachment route. A replacement with same original digest but different representation or revision does not become the earlier selector's anchor.

## Implementation acceptance R094-MODEL-24

[Evidence protocol and card register](../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

Original-byte verification fixture two immutable parts 'ab' at [0,2) and 'cd' at [2,4) with subject digest SHA-256('abcd'); retained revision seal is created only when exact length, coverage, scope and digest match. Reorder to 'cdab' or repeat an offset with same total lengths and require failure/no live seal, then release only private staged reachability according to owner protocol.

## End-to-end schedule R101-N06-1

[Implementation schedule N06](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n06) · [Step 2](../../../../crates/samueldb-model/src/media/mod.contract.md#end-to-end-schedule-r101-n06-2) · [Step 3](../../../../crates/samueldb-encoding/src/validation.contract.md#end-to-end-schedule-r101-n06-3). Documentary acceptance only; not executed.

N06 role 1/3 · Freeze committed original revision R3 with exact bytes [08,10,20,30], proven part coverage/digest and scope. Stale handle to R4 or replaced part evidence with equal length does not validate R3; do not promote a matching length/digest display label into original content authority.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R101-N06 retain scope, exact original R3 descriptor, part coverage and digest for bytes 08 10 20 30, verifying original digest independently of stage metadata. Present equal-length changed part or R4 evidence and verify no R3 seal/proof can be produced. Digest-only lookup treating a different revision as equivalent or retaining failed staged reachability blocks publication qualification.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

For optional MEDIA1, owner supplies scoped staging manifest, source identity, verified stored-part coverage and original whole-stream proof. Check exact positions, length/digest and immutable revision binding before returning a sealed logical revision proposal for the transaction owner. Model does not perform raw storage or external ingestion itself; missing complete coverage or changed scope blocks seal without substituting a rendition or publishing partly verified data.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A verified contiguous original stream with exact digest may seal a revision; changed order, overlap/gap or missing part proof blocks seal even when total length matches. Candidate stage remains private/reclaimable under ownership, no exposed original bytes or half lineage. Retry with complete qualified scope and preserved part proof; if prior publication is uncertain resolve original identity before staging again.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Verify wholly contiguous original stream extent and original digest before sealing even if every individual staged part checksum passes. Part reordering or substitution changes the declared ordered original proof; a provider locator or matching total length is not enough. Authorize committed revision publication through existing transaction owner and keep private stage outside ordinary reads until terminal proof; interruption does not permit exposing only already verified parts as original revision.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later MEDIA1 original immutable revision candidate: complete original byte coverage, scope and verified immutable seal must precede read or owner publication. Missing part/order proof or authorization leaves stage private and original/derivative equivalence unclaimed. Exit requires exact original digest and checked scoped range/terminal checks under [ multimodal ingestion and range integrity](../../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md); protected storage and extraction remain separately gated.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Receive owner-verified scoped original coverage/digest and exact revision identity through caller; use model's typed/core/catalog/error seams to build immutable logical revision proposal. Do not add media runtime, ingestion, encoding, storage or transaction dependencies just to recompute proofs or publish. Missing contiguous original/authority evidence blocks sealing; private stage cannot turn into readable revision by descriptor construction.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-ORIG-MANIFEST: committed original simulation "abcdef" occupies verified parts [0,2)="ab", [2,6)="cdef". Independently hash complete ordered bytes and confirm both interval witnesses before seal. A reordered or gapped part with otherwise individually valid digest gives no original authority. Retain manifest/order proof, digest and private-stage ownership on failure, no typed media detection capability.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-MED-002 · MediaRevisionID](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-002)
- [TYPE-MED-003 · MediaRevisionDescriptor](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-003)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L23: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L73: Dependency and authority boundary R128 | Review section |
| Requirements | L71: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L49: Build prerequisites and handoff R109 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L19: Implementation handoff R086 | Review section |
| Behaviour | L41: literal candidate | Review context |
| Integration | L19: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L57: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L55: Failure decisions R115 | Review section |
| Recovery | L55: Failure decisions R115 | Review section |
| Serialization | L39: literal candidate | Review context |
| Compatibility | L67: Release qualification relevance R123 | Review section |
| Observability | L43: Implementation sign-off evidence R107 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L11: Current-source derivative publication (R068) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-6CCEEDD488FE721EFC92-91F18CA287 | 43 | evidence_group |
| TEST-6CCEEDD488FE721EFC92-6E05B205D0 | 79 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L20–25, Implementation handoff R086; L24: SealOriginalRevision takes authorized staging identity, declared exact stream length, original SHA-256 and ordered part evidence. Walk verified positions from zero, check next offset equals current end, advance by checked part length, verify total and original digest before producing inert seal bound to owner/scope. Fixture contiguous 2+3 parts yield exact length 5; swapping parts of equal length can pass total arithmetic but fails order/digest proof and cannot produce a publishable seal. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L74–79, Dependency and authority boundary R128; L78: Receive owner-verified scoped original coverage/digest and exact revision identity through caller; use model's typed/core/catalog/error seams to build immutable logical revision proposal. Do not add media runtime, ingestion, encoding, storage or transaction dependencies just to recompute proofs or publish. Missing contiguous original/authority evidence blocks sealing; private stage cannot turn into readable revision by descriptor construction.; existing IDs TEST-6CCEEDD488FE721EFC92-6E05B205D0 | Review applicability and completeness |
| Failure/recovery | L56–61, Failure decisions R115; L60: A verified contiguous original stream with exact digest may seal a revision; changed order, overlap/gap or missing part proof blocks seal even when total length matches. Candidate stage remains private/reclaimable under ownership, no exposed original bytes or half lineage. Retry with complete qualified scope and preserved part proof; if prior publication is uncertain resolve original identity before staging again. | Review applicability and completeness |
| Acceptance evidence | L80–85, Implementation evidence packet R134; L84: V134-ORIG-MANIFEST: committed original simulation "abcdef" occupies verified parts [0,2)="ab", [2,6)="cdef". Independently hash complete ordered bytes and confirm both interval witnesses before seal. A reordered or gapped part with otherwise individually valid digest gives no original authority. Retain manifest/order proof, digest and private-stage ownership on failure, no typed media detection capability.; existing IDs TEST-6CCEEDD488FE721EFC92-6E05B205D0 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Immutable original bytes length/digest and representation → verified scoped revision descriptor. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [154-multimodal-ingestion-and-range-integrity.md](../../../../docs/implementation/154-multimodal-ingestion-and-range-integrity.md) · [153-multimodal-model-and-authority.md](../../../../docs/implementation/153-multimodal-model-and-authority.md) · [420-r089-paired-interface-consistency-review.md](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md) · [459-r128-module-dependency-and-authority-round-three.md](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md) · [selector.contract.md](selector.contract.md).

### Normative behaviour and paired acceptance

**REQ-6CCEEDD488FE721EFC92-R153-01.** MUST create separate revision for changed/transcoded bytes

**TEST-6CCEEDD488FE721EFC92-R153-01 (NotRun; verifies REQ-6CCEEDD488FE721EFC92-R153-01).** Bytes A decoded and transcoded to B; original r1 still digest H(A), candidate r2 distinct and linked. (NotRun).

**REQ-6CCEEDD488FE721EFC92-R153-02.** MUST require complete ordered byte evidence before releasing descriptor

**TEST-6CCEEDD488FE721EFC92-R153-02 (NotRun; verifies REQ-6CCEEDD488FE721EFC92-R153-02).** Expected chunks 1,2,3; receive 1,3,2 with no verified assembly order; do not publish verified r1. (NotRun).

### Applicability and remaining decisions

Later MEDIA1 immutable original. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish immutable original bytes length/digest and representation under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Carry length, digest and encoding/provenance independently of asset identity; a verified digest still requires exact expected revision association. Transcode creates a distinct immutable revision. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [153-multimodal-model-and-authority.md](../../../../docs/implementation/153-multimodal-model-and-authority.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [420-r089-paired-interface-consistency-review.md](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md).

**REQ-6CCEEDD488FE721EFC92-R193-01.** Carry length, digest and encoding/provenance independently of asset identity; a verified digest still requires exact expected revision association; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-6CCEEDD488FE721EFC92-R193-01 (NotRun; verifies REQ-6CCEEDD488FE721EFC92-R193-01).** Same asset has original and transcoded revision; selecting old identity returns old descriptor, not the replacement bytes.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Immutable revision registration and byte assurance profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Validate supplied immutable RevisionID, asset association, declared original byte length and digest/provenance metadata, without asserting actual bytes checked or changing revision. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [155-multimodal-selectors-and-derived-lineage.md](../../../../docs/implementation/155-multimodal-selectors-and-derived-lineage.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [asset.contract.md](asset.contract.md) · [selector.contract.md](selector.contract.md) · [mod.contract.md](mod.contract.md) · [153-multimodal-model-and-authority.md](../../../../docs/implementation/153-multimodal-model-and-authority.md) · [156-sdl-media1-authorized-asset-reads.md](../../../../docs/implementation/156-sdl-media1-authorized-asset-reads.md).

**REQ-6CCEEDD488FE721EFC92-R195-01.** This media/revision role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-6CCEEDD488FE721EFC92-R195-01 (NotRun; verifies REQ-6CCEEDD488FE721EFC92-R195-01).** R1 length5 and R2 length6 remain distinct immutable descriptors; negative declared length or mismatched asset refuses; digest equal does not merge revision IDs. Actual acceptance NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-MEDIA1-range-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/media/revision.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-MEDIA1-range-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-6CCEEDD488FE721EFC92-R196-01.** Preserve exact approved role crates/samueldb-model/src/media/revision.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-6CCEEDD488FE721EFC92-R196-01 (NotRun; verifies REQ-6CCEEDD488FE721EFC92-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/media/revision.contract.md membership and scope MODEL-MEDIA1-range-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R235 integrated isolated Model fixture candidate

**REQ-6CCEEDD488FE721EFC92-R235-01.** Exact original revision scope/asset/coordinate/digest metadata, native signed nonnegative length before unsigned conversion, no byte verification. Maintain original exact Model normal edges and no live provider authority, durable claim or source mutation. Original contract and prior scope remain controlling.

**TEST-6CCEEDD488FE721EFC92-R235-01 (NotRun in documentary register; separate local evidence).** Actual lengths5/6, negative refused. External owner supplies exact typed inputs and original Resource custody without Model dev/build edge. Unavailable source roles and private unit children remain separately held.
