---
document_id: "SDB-DOC-1A4135924773978DB4BA"
title: "Contract: crates/samueldb-model/src/media/derivation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/media/derivation.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/media/derivation.contract.md"
implementation_path: "crates/samueldb-model/src/media/derivation.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1A4135924773978DB4BA-R153-01","REQ-1A4135924773978DB4BA-R153-02"]
test_ids: ["TEST-1A4135924773978DB4BA-6FF1BE9AF5","TEST-1A4135924773978DB4BA-505E70D13A","TEST-1A4135924773978DB4BA-R153-01","TEST-1A4135924773978DB4BA-R153-02"]
referenced_requirement_ids: ["P091"]
prior_document_sha256: "32ac917f133aedda61097d225d5fff7cc3f38c7ff19a10481e77f2835d68c529"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cc901b81ea1c78224160086fc94bece497c5cf55ea47f810b6ff578853dc5974"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-1A4135924773978DB4BA-505E70D13A"],"verification":["TEST-1A4135924773978DB4BA-505E70D13A"]}}
paired_requirement_tests: [{"requirement":"REQ-1A4135924773978DB4BA-R153-01","test":"TEST-1A4135924773978DB4BA-R153-01","status":"NotRun"},{"requirement":"REQ-1A4135924773978DB4BA-R153-02","test":"TEST-1A4135924773978DB4BA-R153-02","status":"NotRun"}]
---

# Contract: crates/samueldb-model/src/media/derivation.rs

**Revision 044 P091:** [Candidate refinement](../../../../docs/implementation/257-p091-ocr-export-evidence.md). Existing authority remains controlling.

**Proposed Safe Rust source; not implemented.** Owner: model. [Multimodal model](../../../../docs/implementation/153-multimodal-model-and-authority.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Bind output representation, source revision set, processor/version, config, quality evidence and publication status.

## Required acceptance
Late or unauthorized output cannot alter replacement revision or claim reviewed truth.

## Current-source derivative publication (R068)

An active slot carries exact source, selector context, parent representation/digest, review generation, model/config/space and output digest. Verify the complete dependency chain; no source-only vector reuse for text-derived embeddings and no opaque dependency graph in this profile.

## Derived export custody and destination proof (R078)

Seal derivative-only composition against allowlisted manifest and payload fields. No hidden original embedded as debug data, attachment or thumbnail. Refuse if serializer cannot prove composition exactly; allow independently approved source refs only.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#science). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindDerivedOutput takes exact source revisions and selected representations, processor/input/output digests, and current classification/retention eligibility. Resolve lineage first, stage a scoped immutable edge, and let existing transaction authority publish once. Fixture a result computed for A/1 can attach to A/1 only if still allowed after A/2 appears; attaching same bytes to A/2 or silently promoting historical output to current is refusal.

## Paired interface R090 · A06

[Integration rule A06](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a06) · [Counterpart](../../../../crates/samueldb-model/src/media/asset.contract.md).

A06 ← crates/samueldb-model/src/media/asset.contract.md. StageDerivationOnPinnedSource verifies frozen source/selector/worker identities and current eligibility before returning transaction-owned lineage proposal. Fixture finish OCR started on A/1 after A/2 publishes: output may attach to A/1 if still allowed, never A/2 by digest match; current publication must independently qualify the current required slot.

## Implementation acceptance R095-MODEL-27

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Pinned job for source A/3 representation R1 produces D with valid exact source digest and declared model/config. Replacing current source by A/4 with same bytes still permits historical A/3 attachment only when current governance allows; D cannot attach to A/4 as current review evidence. Before commit loss of source eligibility discards D's staged edge, while already committed historical provenance is not silently relabeled.

## End-to-end schedule R098-N06-2

[Implementation schedule N06](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n06) · [Step 1](../../../../crates/samueldb-model/src/media/asset.contract.md#end-to-end-schedule-r098-n06-1) · [Step 3](../../../../crates/samueldb-model/src/vector/embedding.contract.md#end-to-end-schedule-r098-n06-3). Documentary acceptance only; not executed.

N06 role 2/3 · Stage immutable derivative d1 against r1/R1 plus selector/config/model and exact output digest. Fence newly revoked source eligibility before attach; if still authorized only historical r1 attachment may publish. Do not move proposal to r2 by digest match, and release staged derivative ownership if source/attempt no longer qualifies.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R098-N06 capture immutable source M/r1/R1 selector, actual processor/config and output digest, and independent authority proof of original attachment scope. Make r2 byte-identical while work is in flight; accepted artifact may link historically to r1 only if current governance allows, never populate r2's required slot. Staging ownership surviving denied attach or auto-rebinding despite equal source bytes blocks qualification.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Optional derivative staging consumes immutable committed source revision and representation/selector evidence, approved worker-run identity/config, exact result digest and current authorized source/derivative scope. Validate provenance before assembling inert logical edge for transaction publication. No model dependency on native media runtime or external worker/transport; without evidence or after rights change, withhold edge and current-release eligibility rather than relink to the latest source.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A validated result may attach to original source revision while still authorized; displaced source eligibility or changed required current slot cannot silently relink output to newer byte-identical media. Discard stale/current proposal and release private resources while leaving lawful committed history untouched. If completion outcome is uncertain consult original scoped operation; retry attachment only with current evidence for that same lineage.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/410-r068-current-media-derivative-generations.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Stage a derivative under exact asset/revision, selector, representation and processor attempt eligibility before building a publish proposal. If source head changes while processing, the old valid result has only separately authorized historical lineage; the new head's Pending required slot remains Pending. Equal bytes or embed dimensions cannot establish new current-source evidence. Only an admitted atomic manifest transition can make a staged compatible derivative current.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified MEDIA-CURRENT1 lineage: must prove exact source revision, representation, current required slot and policy/review generation before derivative release. Historical exact bytes cannot substitute for authorized current Pending despite identical content; no partial current response. Exit with source-replacement and concurrent withdrawal/release evidence in [410 r068 current media derivative generations](../../../../docs/implementation/410-r068-current-media-derivative-generations.md); original-byte reads and extraction each remain separate.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Model consumes scoped typed source/selector evidence through its declared interfaces and a verified outcome from the allowed worker/admission boundary, but has no direct ingestion, media runtime or governance/transaction edge. Return inert logical derivative proposal with exact lineage; the owner checks current eligibility and commits. Absent immutable source/attempt proof or stale rights withholds attachment and current-release claim.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-DERIVE-HEAD: exact derivative of A/r9 representation p is completed while same-content replacement r10 becomes current. Owner evidence permits only historical r9 attach when authorized; r10 stays Pending if its required slot lacks proof. Independent head/slot oracle with original execution attempt key, no relinking, and expected scope/refusal/reclamation trace retained.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-MED-011 · MediaRepresentationRef](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-011)
- [TYPE-MED-012 · MediaDerivationRecord](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-012)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L49: literal candidate | Review context |
| Ownership | L7: Responsibility | Review section |
| Does not own | L75: Dependency and authority boundary R127 | Review section |
| Requirements | L31: literal candidate | Review context |
| Invariants | L31: literal candidate | Review context |
| Dependencies | L51: Build prerequisites and handoff R108 | Review section |
| Data model | L79: literal candidate | Review context |
| Interfaces | L17: Derived export custody and destination proof (R078) | Review section |
| Behaviour | L55: literal candidate | Review context |
| Integration | L21: Implementation handoff R086 | Review section |
| Concurrency | L43: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L59: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L57: Failure decisions R115 | Review section |
| Recovery | L57: Failure decisions R115 | Review section |
| Serialization | L89: literal candidate | Review context |
| Compatibility | L69: Release qualification relevance R125 | Review section |
| Observability | L45: Implementation sign-off evidence R104 | Review section |
| Testing | L10: Required acceptance | Review section |
| Acceptance criteria | L10: Required acceptance | Review section |
| Traceability | L13: Current-source derivative publication (R068) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-1A4135924773978DB4BA-6FF1BE9AF5 | 45 | evidence_group |
| TEST-1A4135924773978DB4BA-505E70D13A | 81 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L22–27, Implementation handoff R086; L26: BindDerivedOutput takes exact source revisions and selected representations, processor/input/output digests, and current classification/retention eligibility. Resolve lineage first, stage a scoped immutable edge, and let existing transaction authority publish once. Fixture a result computed for A/1 can attach to A/1 only if still allowed after A/2 appears; attaching same bytes to A/2 or silently promoting historical output to current is refusal. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L76–81, Dependency and authority boundary R127; L80: Model consumes scoped typed source/selector evidence through its declared interfaces and a verified outcome from the allowed worker/admission boundary, but has no direct ingestion, media runtime or governance/transaction edge. Return inert logical derivative proposal with exact lineage; the owner checks current eligibility and commits. Absent immutable source/attempt proof or stale rights withholds attachment and current-release claim.; existing IDs TEST-1A4135924773978DB4BA-505E70D13A | Review applicability and completeness |
| Failure/recovery | L58–63, Failure decisions R115; L62: A validated result may attach to original source revision while still authorized; displaced source eligibility or changed required current slot cannot silently relink output to newer byte-identical media. Discard stale/current proposal and release private resources while leaving lawful committed history untouched. If completion outcome is uncertain consult original scoped operation; retry attachment only with current evidence for that same lineage. | Review applicability and completeness |
| Acceptance evidence | L82–87, Implementation evidence packet R134; L86: V134-DERIVE-HEAD: exact derivative of A/r9 representation p is completed while same-content replacement r10 becomes current. Owner evidence permits only historical r9 attach when authorized; r10 stays Pending if its required slot lacks proof. Independent head/slot oracle with original execution attempt key, no relinking, and expected scope/refusal/reclamation trace retained.; existing IDs TEST-1A4135924773978DB4BA-505E70D13A | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Source revision, processor edition, config and reviewed publication context → scoped derived-link proposal. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [410-r068-current-media-derivative-generations.md](../../../../docs/implementation/410-r068-current-media-derivative-generations.md) · [153-multimodal-model-and-authority.md](../../../../docs/implementation/153-multimodal-model-and-authority.md) · [421-r090-paired-interface-boundary-review.md](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [asset.contract.md](asset.contract.md).

### Normative behaviour and paired acceptance

**REQ-1A4135924773978DB4BA-R153-01.** MUST not substitute historical derivative for required current slot

**TEST-1A4135924773978DB4BA-R153-01 (NotRun; verifies REQ-1A4135924773978DB4BA-R153-01).** r1 OCR Ready, r2 OCR Pending; current r2 request refuses rather than returns r1. (NotRun).

**REQ-1A4135924773978DB4BA-R153-02.** MUST keep machine output from asserting reviewed truth

**TEST-1A4135924773978DB4BA-R153-02 (NotRun; verifies REQ-1A4135924773978DB4BA-R153-02).** Late result for old r1 arrives after replacement r2: preserve historical eligibility only under owner, cannot promote r2 or review status. (NotRun).

### Applicability and remaining decisions

Later MEDIA-CURRENT1. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish source revision, processor edition, config and reviewed publication context under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
