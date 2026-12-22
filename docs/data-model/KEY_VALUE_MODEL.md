---
document_id: "SDB-DOC-F35A82055342BCB789C2"
title: "Key Value Model"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/data-model/KEY_VALUE_MODEL"
contract_level: 1
design_path: "docs/data-model/KEY_VALUE_MODEL.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F35A82055342BCB789C2-4421DB0FF9","REQ-F35A82055342BCB789C2-CC14086A9F","REQ-F35A82055342BCB789C2-R166-01"]
test_ids: ["TEST-F35A82055342BCB789C2-3E27B86423","TEST-F35A82055342BCB789C2-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "283450681e8cc4f712176c25c9ef116067cbfc24ee2dfe9837a3f4ee58f5a07a"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3bfa894cb1178c627ef6a679bce568da1b300f5cdd110eb7a0e2d592b99e257f"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F35A82055342BCB789C2-4421DB0FF9","REQ-F35A82055342BCB789C2-CC14086A9F"],"verification":["TEST-F35A82055342BCB789C2-3E27B86423"]}}
paired_requirement_tests: [{"requirement":"REQ-F35A82055342BCB789C2-R166-01","test":"TEST-F35A82055342BCB789C2-R166-01","status":"NotRun"}]
---

# Key Value Model

**Status:** proposed design.

## Design decision
Keys are typed and scoped by object id, with declared comparator. View supports get, conditional put/delete and range scans over a snapshot.

## Operational contract
Distinguish absent from tombstone and null; provide expected version for compare-and-set. Range ordering uses key encoding, not arbitrary bytes of an encoded record.

## Acceptance evidence
Race repeated conditional writes; validate ranges and deletion visibility at earlier snapshots.

[Parent subsystem contract](../design/02-types-catalog-models.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: Design decision | Review section |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | L14: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L6: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L8: Operational contract | Review section |
| Algorithms | L9: literal candidate | Review context |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L6: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L9: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L9: literal candidate | Review context |
| Compatibility | L9: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L11: Acceptance evidence | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L11: Acceptance evidence | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L11: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | L5: Design decision | Review section |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L14: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F35A82055342BCB789C2-4421DB0FF9 | 5 | requirement_group |
| REQ-F35A82055342BCB789C2-CC14086A9F | 8 | requirement_group |
| TEST-F35A82055342BCB789C2-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L6–8, Design decision; L7: Keys are typed and scoped by object id, with declared comparator. View supports get, conditional put/delete and range scans over a snapshot.; existing IDs REQ-F35A82055342BCB789C2-4421DB0FF9, REQ-F35A82055342BCB789C2-CC14086A9F | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–17, Acceptance evidence; L13: Race repeated conditional writes; validate ranges and deletion visibility at earlier snapshots.; existing IDs TEST-F35A82055342BCB789C2-3E27B86423 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F35A82055342BCB789C2-4421DB0FF9, REQ-F35A82055342BCB789C2-CC14086A9F and existing verification identifiers TEST-F35A82055342BCB789C2-3E27B86423 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: interface, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Design-only integration boundary. This supplement changes no existing profile selection, runtime behavior, dependencies or recorded evidence.

Controlling design references: [UNIVERSAL_TYPE_SYSTEM.md](UNIVERSAL_TYPE_SYSTEM.md) · [73-d1c-rows-keys-and-reads.md](../implementation/73-d1c-rows-keys-and-reads.md).

**REQ-F35A82055342BCB789C2-R166-01.** MUST distinguish generic model possibility from explicit first-profile rules: no standalone KV Null in D1C or ID1; absent, observed tombstone and typed value remain separate internal states, and public read does not expose private deletion provenance.

**TEST-F35A82055342BCB789C2-R166-01 (NotRun; verifies REQ-F35A82055342BCB789C2-R166-01).** NotRun: Under synthetic D1C, standalone Null write is refused; after a qualified deletion, read reports public absence rather than Null or delete metadata.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
