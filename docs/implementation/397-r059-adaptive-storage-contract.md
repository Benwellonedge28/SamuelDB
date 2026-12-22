---
document_id: "SDB-DOC-2C0F6ED75755EF7D180A"
title: "Comparable tier costs and complete codec trial cohorts"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/397-r059-adaptive-storage-contract"
contract_level: 3
design_path: "docs/implementation/397-r059-adaptive-storage-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F28","F49","F52","F56","F74"]
prior_document_sha256: "9e0b315bf6be97e05fb8b3ccc4cfab09433eef1cef6530c96c2a0e18f99a0e0c"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7389039c591f4cb526de061f1b0af3d6724cc5ec726331058d3afb5fe6a84f3c"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Comparable tier costs and complete codec trial cohorts

**Revision 059 candidate · F28/F49/F52/F56/F74.** Refines [storage migration](223-p072-adaptive-storage-migration.md), [lossless compression](224-p073-adaptive-lossless-compression.md), [physical member checks](337-r050-persisted-integrity-contract.md) and [canary evidence](326-r048-adaptive-contract.md).

## Qualify before ranking tiers

For one tenant/object class pin sealed comparable workload and decision horizon. Translate each declared typed metric to exact dimensionless cost points using versioned nonnegative rational weights. Hard-filter durability, residency, retention and supported capabilities/objectives before ranking. Conservative net lower bound is baseline running lower bound minus candidate running upper bound minus one-time migration, verification and overlap/rollback reserve cost upper bound, with same running horizon. Missing required terms yield InsufficientEvidence, never zero. Require separately eligible peak staged bytes; negative or no qualifying positive proposal retains current state. Tie-break exact equal qualifying benefit by stable provider identity. This is recommendation, never dispatch. Fixture costs 100−65−25−15=−5; even cheaper overlap yielding +5 does not qualify if storage headroom is unavailable.

## Codec results include the overhead and all mandatory readers

Advisory new-block trial binds qualified codec/version, permitted existing dictionary if any, workload strata, fixed sample identities and exact baseline. Compare stored bytes including framing and allocated dictionary costs, encode/decode work and peak memory under frozen policy. Require exact authorized round trip, complete required strata and independent reader/restore qualification; timeouts or unsupported samples are failures, not omitted from denominator. Revoked dictionary or changed scope invalidates proposal; retained protected/history obligations still require qualified old decoding or verified migration. Payload 60 vs baseline 100 plus framing 25 and dictionary 20 costs 105, not 60. Missing a required small-block stratum refuses even if large trials saved bytes. Does not assign a new codec or P1R1 flag.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | L7: literal candidate | Review context |
| Serialization | L1: Comparable tier costs and complete codec trial cohorts | Review section |
| Compatibility | L11: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
