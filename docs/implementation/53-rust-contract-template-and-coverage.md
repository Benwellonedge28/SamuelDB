---
document_id: "SDB-DOC-A506645C1DB1140FA8E5"
title: "Companion Rust contracts: scope and review"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/53-rust-contract-template-and-coverage"
contract_level: 3
design_path: "docs/implementation/53-rust-contract-template-and-coverage.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "87ebe948a91c8488ed1c64360f71f070579031147477959e305812e652c94a4f"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1e74507ebfaa57649211c7dbb1fcabf2c096594043caefc76178f37558b37dfa"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Companion Rust contracts: scope and review

**Revision 023:** [current inventory](RUST-CONTRACT-INDEX.md) includes 564 source/contract pairs; earlier counts below refer to the previous revision.
Rule: [Safe Rust and contract governance](52-safe-rust-and-contract-governance.md). Inventory: [547 companion pairs](RUST-CONTRACT-INDEX.md). Each contract is a sibling of its future source path. For example transaction/src/commit.rs → transaction/src/commit.contract.md; tests/integration/portability.rs → tests/integration/portability.contract.md. No executable Rust source is included. Earlier specifications remain rationale where they conflict with the controlling safety rule.

## Required contract fields
- Exact Rust path, crate/module purpose and target type, plus owning feature and authority. Specify what the file never owns.
- Owned inputs, results, checked bounds and failures. Use safe typed/budgeted interfaces; no global private handle leakage.
- Ordered behavior, invariants and effect/transaction boundaries; code cannot bypass named owners or test gates.
- At least one observable nominal case and a negative/error case, with qualified integration proof where required. Include reviewed host/dependency scope; absence of applicable proof disables the profile.
- Exact symmetry on additions and renames. Generate the archive from inventory with no orphan or duplicate contract and no active Rust file in the design-only delivery.
 
## Review procedure
Apply the linked feature, crate and subsystem contracts when implementing. The companion assigns specific file responsibilities, not public freeze of every internal helper name. Use internal safe alternatives when behavior/evidence are equivalent; add a companion and register the same day a new helper is introduced. Do not create zero-value module placeholders. Query unknown outcomes, retention and permission errors must stay explicit. Keep passing safety gate separate from runtime readiness.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: Companion Rust contracts: scope and review | Review section |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | L10: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L14: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L4: literal candidate | Review context |
| Errors | L10: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L10: literal candidate | Review context |
| Observability | L14: literal candidate | Review context |
| Testing | L9: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L4: literal candidate | Review context |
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
