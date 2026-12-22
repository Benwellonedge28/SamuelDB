---
document_id: "SDB-DOC-F677AA40D8AC4A0DAA5E"
title: "P016: verified corruption isolation and repair admission"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/235-p016-corruption-isolation"
contract_level: 3
design_path: "docs/implementation/235-p016-corruption-isolation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F11","F22","P016"]
prior_document_sha256: "fb13f73be9aee586a846dbb826a27f1f3b4950ac35fff3ae63aaddd09e439a98"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "926e804f67ea1f8ccdf28c5f20f1695771e1bfac8a16cebb7b0fbf6abe5479b5"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# P016: verified corruption isolation and repair admission

**F11/F22 candidate.** CorruptionEvidence binds scoped current root/winning frontier, object generation, verification failure class, affected ranges and whether authoritative data, necessary recovery evidence or derived artifact. Record digests and structured error class privately; no protected payload in diagnostic. Detection is not a repair grant or automatic proof of how damage occurred.

Stop using suspect artifact. Follow only verified dependency evidence to bound affected scope. If independent coverage cannot be proved, fail closed on affected authority rather than serving apparently healthy subsets; absent authenticated current root prevents writable recovery. For a corrupted derived index, mark ineligible and qualify an authoritative exact scan before fallback. Authoritative replacement requires authorization plus independently verified same-history coverage, profile, original logical content and intended root lineage. Stage replacement privately and CAS current authority after durability proof. Never mask acknowledged frontier loss as rollback, inferred abort or success from an older signed checkpoint.

Fixtures: corrupt index permits equivalent scan if authoritative objects verify; corrupt segment with no evidence refuses scoped service; stale valid signed replacement cannot override latest; missing required protected WAL blocks live readiness. Log ref/failure class under scoped audit.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: literal candidate | Review context |
| Ownership | L5: literal candidate | Review context |
| Does not own | L5: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L5: literal candidate | Review context |
| Dependencies | L5: literal candidate | Review context |
| Data model | L3: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: P016: verified corruption isolation and repair admission | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L5: literal candidate | Review context |
| Errors | L3: literal candidate | Review context |
| Recovery | L3: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | L3: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L5: literal candidate | Review context |
| Traceability | L3: literal candidate | Review context |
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
