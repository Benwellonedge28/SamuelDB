---
document_id: "SDB-DOC-D836A940A268B50B02DA"
title: "Advanced capabilities: ownership, dependencies and delivery order"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/35-advanced-features-work-packages"
contract_level: 3
design_path: "docs/implementation/35-advanced-features-work-packages.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F04","F08","F12","F14","F17","F22","F23","F24","F27","F28","F34","F40","F47","F61","F64","F65","F66","F67","F68","F69","F70","F71"]
prior_document_sha256: "7c384c88af944a1bc4b44ab3e8021ce1378a17e3605e5d2d6874184758ff86de"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7b1e5408697a5d0c4926d663168599a39e372e7a7fb4ac34914487b4e20d87bb"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Advanced capabilities: ownership, dependencies and delivery order
**Revision 006 design overlay.** Seven additional features are gated independently. The first working durable embedded engine, exact operation receipts and portable archive remain the delivery priority. Optional advanced features are off by default until their prerequisites and conformance pass; a document is not a supported capability. Do not add separate transaction, security, query or type authorities.

| Feature | Authority and prerequisite | Initial slice and safe default |
|---|---|---|
| F65 Branch workspaces | MVCC+catalog+transaction, migration staging; F12, F14, F22 for protected stores, F27 | Same scoped tenant, isolated writable simulation, reviewed three-way merge. No external dispatch. |
| F66 Reproducibility receipts | Query + encoding + governance, AP1 verified source; F17, F28, F64 | Exact local result structure/digest and separate re-verification. Foreign claims remain explicitly scoped. |
| F67 Durable workflows | Transactional outbox and authorized runner composition, not workflow authority inside numeric/query; F04, F24, F28, F34 | Start operator-owned local multi-step work; remote effects need qualified adapter and separate authorization. |
| F68 Temporal/measurement contexts | Types/numeric/schema and application-owned reference choices; F08, F14, F40, F61 | Versioned timezones, Gregorian civil dates, registered units/reference values. Refuse ambiguous/unknown inputs. |
| F69 Incremental exact views | Query, model, CDC and storage providers; F17, F34, F47 | Exact one-source bounded count/sum and deterministic recompute. Retract, rebuild or fail stale; never silently substitute approximate totals. |
| F70 Governed sharing | Security/governance, client/server and AP1; F22, F23, F28, F64 | Live grants first; signed scoped AP1 shares after approval. Distinguish policy revocation and hard deletion. |
| F71 Privacy-preserving releases | Governance authorizes, query computes private input, transaction persists atomic spend/result, reviewed external mechanism provider isolated; F23, F28, F66, F69 | Experimental bounded count template only initially; synthetic fixtures until independent approval. No arbitrary exact report export. |

No implementation requires an extra engine crate initially. The workflow runner is an optional composition layer (daemon/app or provider); do not move application policy or remote effects into core. Recheck repository path ownership and qualify any new optional crate before implementation. Original 902-path count remains unchanged; this page is the additive path proposal.

| Proposed path | Contract and evidence |
|---|---|
| `crates/samueldb-mvcc/src/branch_base.rs` | Bounded base pins, monotonic branch frontier and classed clone snapshot; A-65 |
| `crates/samueldb-migration/src/branch_merge.rs` | Reviewed typed three-way diff and fence-ready plan; transaction publishes, not this module; A-65 |
| `crates/samueldb-query/src/reproducibility.rs` | Canonical exact-plan/result evidence; reauthorization and separate proof verdicts; A-66 |
| `crates/samueldb-governance/src/evidence_scope.rs` | Evidence input/output policy, pins/retention and approved export; A-66/A-70 |
| `crates/samueldb-transaction/src/job_receipts.rs` | Scoped leases/fences, atomic job effects/intents and durable identity; A-67 |
| `apps/samueldb-admin/src/workflow_runner.rs` | Opt-in execution composition; no arbitrary connector and no recovery redispatch; A-67 |
| `crates/samueldb-types/src/temporal_context.rs` | Typed civil/instant/reference rule identity and AP1 compatible fields; A-68 |
| `crates/samueldb-numeric/src/measurement_context.rs` | Checked exact conversion and point vs relative affine semantics; A-68 |
| `crates/samueldb-query/src/execution/incremental_view.rs` | Signed multiplicities, frontier-qualified publish and exact recompute fallback; A-69 |
| `crates/samueldb-security/src/share_grant.rs` | Recipient/purpose scope, policy epoch and revocation/cursor checks; A-70 |
| `crates/samueldb-governance/src/private_releases.rs` | Qualified privacy template/budget and approved recipient releases; no exact result disclosure; A-71 |
| `tests/integration/advanced_feature_contracts.rs` | Synthetic cohesive test suite; drive every case through a public qualified API; A-65 through A-71 |

## Delivery order
1. Require a qualified R005 core/portability path before adding branches. Build F65 plus F66 replay over tagged branch/base snapshots; F68 temporal/measurement contexts can advance independently once substrate prerequisites exist.
2. Build F69 exact single-source views and F67 durable local workflows independently over committed CDC. No external calls until scope, connectors and proof are approved.
3. Verify F70 scoped shares across authorized test principals; prove revocation limits and retention explicitly. Run F71 only with synthetic data until parameters, threat model, approved implementation and publication safety are reviewed.
4. At every gate retain earlier read/recovery/precision promises. Report unsupported features explicitly, run acceptance cases and cross-feature [synthetic conformance](36-advanced-feature-conformance.md), record source/profile/seed/evidence and never link review completion to actual runtime qualification.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L33: literal candidate | Review context |
| Ownership | L1: Advanced capabilities: ownership, dependencies and delivery order | Review section |
| Does not own | L35: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L35: literal candidate | Review context |
| Dependencies | L1: Advanced capabilities: ownership, dependencies and delivery order | Review section |
| Data model | L35: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L33: literal candidate | Review context |
| Errors | L35: literal candidate | Review context |
| Recovery | L35: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L35: literal candidate | Review context |
| Observability | L35: literal candidate | Review context |
| Testing | L34: literal candidate | Review context |
| Acceptance criteria | L14: literal candidate | Review context |
| Traceability | L33: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–31, Advanced capabilities: ownership, dependencies and delivery order; L5: &#124; Feature &#124; Authority and prerequisite &#124; Initial slice and safe default &#124; | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L2–31, Advanced capabilities: ownership, dependencies and delivery order; L5: &#124; Feature &#124; Authority and prerequisite &#124; Initial slice and safe default &#124; | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
