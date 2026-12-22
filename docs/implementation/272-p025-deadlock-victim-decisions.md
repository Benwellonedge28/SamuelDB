---
document_id: "SDB-DOC-C014E6886CFD03DE3340"
title: "P025 · Deterministic deadlock resolution (LOCK-VICTIM1)"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/272-p025-deadlock-victim-decisions"
contract_level: 3
design_path: "docs/implementation/272-p025-deadlock-victim-decisions.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-C014E6886CFD03DE3340-EF2CBE70A6"]
referenced_requirement_ids: ["F13","F76","P025"]
prior_document_sha256: "67891d14fbb2395c2fbac088aac70e6718b03808b7ba66ec06b93feb1f27f8ef"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9140271c5292a930589820cac2aa172fb760ec291f9c96ff8a9d5af018f92d0e"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-C014E6886CFD03DE3340-EF2CBE70A6"],"verification":["TEST-C014E6886CFD03DE3340-EF2CBE70A6"]}}
---

# P025 · Deterministic deadlock resolution (LOCK-VICTIM1)

**Revision 076:** [Local lock conversions](../../crates/samueldb-transaction/src/deadlock.contract.md) verify exact wait and blocker generations while retaining the existing victim order.

**Revision 050:** [Scoped design refinement](340-r050-transaction-boundary-contract.md); this takes precedence for its named first profiles only.

**Revision 045 · candidate design, not an implementation.** [F13](features/F13.md) · [F76](features/F76.md) · [Existing owner contract](../../crates/samueldb-transaction/src/deadlock.contract.md).

## Scope, authority and contract

The transaction owner maintains a generation-stamped wait-for graph over current holders, scoped to one local lock authority. Detect cycles by deterministic traversal of canonical transaction IDs; choose the eligible victim with lowest priority, then newest admission ordinal, then lexicographically greatest ID. Prepared/decided transactions are ineligible; no eligible victim yields an unresolved diagnostic and never unlocks prepared intents. In the same authority step validate unchanged cycle edges and victim eligibility, record an abort, then release that victim's waits and locks; a stale generation reruns detection. A victim receives a typed retryable predecision Deadlock result only after definitive abort; other tenants see no foreign keys or graph details.

## Acceptance evidence

Fixture: T1 at ordinal 9 and T2 at 10 form a same-priority cycle. Abort T2 exactly once. If its wait edge has already gone, neither transaction is aborted on the stale observation.

Before enablement, run the linked scenario against both the Safe Rust reference model and the intended integration boundary, plus fault injection at the final authority transition. Older readers or clients that cannot represent this profile must refuse rather than interpret it as a weaker one. An archive integrity check alone does not qualify the feature.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Scope, authority and contract | Review section |
| Ownership | L9: Scope, authority and contract | Review section |
| Does not own | L9: Scope, authority and contract | Review section |
| Requirements | L17: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L11: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: P025 · Deterministic deadlock resolution (LOCK-VICTIM1) | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L11: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L17: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L17: literal candidate | Review context |
| Observability | L13: Acceptance evidence | Review section |
| Testing | L13: Acceptance evidence | Review section |
| Acceptance criteria | L13: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-C014E6886CFD03DE3340-EF2CBE70A6 | 13 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L10–13, Scope, authority and contract; L12: The transaction owner maintains a generation-stamped wait-for graph over current holders, scoped to one local lock authority. Detect cycles by deterministic traversal of canonical transaction IDs; choose the eligible victim with lowest priority, then newest admission ordinal, then lexicographically greatest ID. Prepared/decided transactions are ineligible; no eligible victim yields an unresolved diagnostic and never unlocks prepared intents. In the same authority step validate unchanged cycle ed […]; existing IDs TEST-C014E6886CFD03DE3340-EF2CBE70A6 | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L14–20, Acceptance evidence; L16: Fixture: T1 at ordinal 9 and T2 at 10 form a same-priority cycle. Abort T2 exactly once. If its wait edge has already gone, neither transaction is aborted on the stale observation.; existing IDs TEST-C014E6886CFD03DE3340-EF2CBE70A6 | Review applicability and completeness |

Open evidence-location review: requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
