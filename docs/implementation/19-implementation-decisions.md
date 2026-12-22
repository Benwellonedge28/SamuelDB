---
document_id: "SDB-DOC-9C7933DAAEF95B4C1F4D"
title: "Implementation defaults and remaining non-coding decisions"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/19-implementation-decisions"
contract_level: 3
design_path: "docs/implementation/19-implementation-decisions.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "46d2042c0964db2f05a3390835f1b99954251a3d3a047f1bff00511769063021"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "688c13479c69d83039189bc8db888ed16c8c36ce223d6a78830d55e195092bca"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Implementation defaults and remaining non-coding decisions

> **Revision 009 — [Safe Rust only](52-safe-rust-and-contract-governance.md).** Remove the exception. First-party modules and every dependency of a selected release profile must be Safe Rust; disable features that cannot meet the evidence gate.

These candidate decisions remove routine engineering ambiguity. If a target is unnamed, use embedded-dev with volatile only when the test does not claim durability; select qualified durable medium for crash work. This checklist does not authorize changes to the user's repository, production or license.
 
| Question a developer might ask | Decision |
|---|---|
| Is the first version a library or a server? | G1/G2 native embedded library and test harness; G3 server composes it. |
| How is data ordered? | Snapshot/commit position within one domain. No natural query order unless ORDER BY. Exact text key raw UTF-8 unless named comparator; quoted SQL identifier semantics explicitly use bytes. |
| May an index become storage truth? | No. Use authoritative snapshot/check constraints and activation fence. |
| Does “native Rust” allow transitive FFI? | No project unsafe Rust or in-process native FFI, including optional backends and selected dependency profiles. C is wire interoperability only; if no compliant provider exists, return Unsupported. |
| How to select dependencies? | Prefer std for leaf protocols/structures, approved reviewed libraries for crypto/TLS and optional providers. Stable Rust pinned in first implementation PR to verified toolchain; lock artifact graph; do not copy unvetted package or pin stale versions solely from design date. |
| What happens for ambiguous runtime or unsupported data? | Typed fail-closed result, no mock success, no weaker precision, no weak consistency without explicit opt-in. For production credentials/capacity use scoped caller config; defaults synthetic. |
| Can deployment serve requests before recovery? | No. Health may report Recovering; readiness only after authority, policy and provider check. |
| Is there a generic last-writer-wins mode? | No. The first CDC is at-least-once, offline merge restricted to explicitly commutative nonfinancial fields and externally visible conflicts. |
| Can conflicts be solved by application replication alone? | No duplicate consistency authority. Single shard first; later conservative distributed validation with stable fences. |
| Should every blueprint path be created immediately? | No. Implement only the smallest complete ownership slice, with tests; use file register and rebuild deterministic indexes. Split private helper files if ownership remains consistent. |
| Can sparse docs be filled by developer intuition? | Start at the nominated contract and acceptance row. If behavior depends on an unqualified optional feature, implement that feature with stated invariants or leave its capability disabled, add ADR/test before changing public behavior. |
| Who sets actual secrets, SLOs, public compatibility promises and visibility? | Deployment/release operators or maintainers using reviewed configuration. None is a coding prerequisite in synthetic profiles; none is authorized by this ZIP. |
 
## Source record
GitHub pinned tree remains 7f3fa81720bb4f64adade9c1f4fef7de55958b6e (three files). The Revision 003 [Project reconciliation](../design/26-research-and-project-reconciliation.md) remains the known source coverage. The additional private Project surface wasn't accessible in that review, so this archive cannot promise to incorporate unverified inputs. Proposed detailed defaults are engineering choices for implementation tickets; they are not claims of existing code, pure formal proofs, release approval, or full production readiness.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L3: literal candidate | Review context |
| Requirements | L3: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L3: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | L3: literal candidate | Review context |
| Testing | L5: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L22: Source record | Review section |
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
