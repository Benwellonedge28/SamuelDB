---
document_id: "SDB-DOC-C440DBDBF6638FCC252A"
title: "Genesis attempts, concurrent checkpoints and regional restore evidence"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/346-r051-wal-checkpoint-contract"
contract_level: 3
design_path: "docs/implementation/346-r051-wal-checkpoint-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C440DBDBF6638FCC252A-R166-01"]
test_ids: ["TEST-C440DBDBF6638FCC252A-R166-01"]
referenced_requirement_ids: ["F09","F11","F19","F22","F75"]
prior_document_sha256: "76ee31c68990aca862198f68f12e61c5b87cc524a227b2241f501153fdcdfe74"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d8404a686a23e6b07eddbb2278aa65be7b99a04630826fd8108ea858d7d92c41"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-C440DBDBF6638FCC252A-R166-01","test":"TEST-C440DBDBF6638FCC252A-R166-01","status":"NotRun"}]
---

# Genesis attempts, concurrent checkpoints and regional restore evidence

**Revision 069:** [Receipt-preserving WAL retirement](412-r069-checkpoint-receipt-evidence-retirement.md) verifies the physical terminal cut and separates publication from reclamation.

**Revision 051 candidate · F09/F11/F19/F22/F75.** Refines [D1 bootstrap](64-store-bootstrap-and-authority-slots.md), [rotation and acknowledgement](90-d1c-genesis-rotation-and-ack.md), [checkpoint recovery](57-restart-checkpoint-and-durability-evidence.md), [B1 cut](76-d1c-backup-cut-and-publication.md) and [regional resilience](40-resilience-scrub-repair-and-dr.md). No storage byte change is implied.

## Resolve the same genesis attempt

A CreateAttempt binds issuance identity, intended StoreID, qualified root identity and intended provider/profile through control-plane evidence. Under the qualified writer fence return Ready for the attempt only when matching genesis manifest, authority slot, header-only active WAL and namespace durability verify. A later mature store can be admitted by its own open contract; it is not substituted as proof of an unverified attempt. Verified untouched emptiness permits same-attempt retry with the same grant/root; partial evidence or occupancy uncertainty returns CreateIndeterminate, without automatic cleanup, adoption or overwrite. Fixture loss after root-parent barrier resolves matching genesis once; metadata plus header with missing slot does not. Another root under the same pathname cannot prove the old attempt.

## Checkpoint pin and publication under writers

Pin immutable data cut, terminal physical cursor including aborts, store incarnation, catalog/policy generations and oldest retained cut. Build private checkpoint data while same-branch WAL from the pin is kept by protection independent of attempt lifetime. Before publishing reacquire the store fence; confirm ancestry and every required post-base terminal record including abort-only ranges, and validate current catalog interpretation. Rebase only through the admitted current physical authority, or discard staged checkpoint; don't replace a newer root with old data. This does not remove B1 capture quiescence. Fixture c20/a20 pin, then abort a21 and commit c21: publish only if the recovered model preserves both; missing a21 prevents publication.

## Region readiness is separately verified

Permission binds source backup bytes/digest and exact cut, all artifact classes, destination trust and persistence including relays/staging, residency epoch and authorized destination unwrap. Reconcile exact source inventory against independently verified destination bytes and authorized placement evidence per artifact class. Run isolated destination restore without needing the source service before certification as RegionalRestorable. Copied alone remains unverified. Key or policy loss blocks ready output and triggers reconciliation without relaxation. Fixture a destination has all rows but misses an abort-only member, or depends on source-region unwrap; neither qualifies regional recovery.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L17: literal candidate | Review context |
| Data model | L13: literal candidate | Review context |
| Interfaces | L17: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: Genesis attempts, concurrent checkpoints and regional restore evidence | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | L17: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L9: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | L1: Genesis attempts, concurrent checkpoints and regional restore evidence | Review section |
| Testing | L1: Genesis attempts, concurrent checkpoints and regional restore evidence | Review section |
| Acceptance criteria | L1: Genesis attempts, concurrent checkpoints and regional restore evidence | Review section |
| Traceability | L9: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Rev166 design scope reconciliation only. Mode-3 checkpoint proof MUST carry logical frontier, exact allocation H/ledger and inclusive physical coverage independently of the mode-2 receipt-only proof; no qualified candidate implies reclamation. Existing byte assignments and activation are unchanged.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md).

**REQ-C440DBDBF6638FCC252A-R166-01.** Mode-3 checkpoint proof MUST carry logical frontier, exact allocation H/ledger and inclusive physical coverage independently of the mode-2 receipt-only proof; no qualified candidate implies reclamation.

**TEST-C440DBDBF6638FCC252A-R166-01 (NotRun; verifies REQ-C440DBDBF6638FCC252A-R166-01).** A position-zero checkpoint has one reservation-only record and no outcomes. Do not accept legacy zero-outcome coverage as complete or release the only reservation evidence.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
