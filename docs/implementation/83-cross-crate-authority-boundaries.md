---
document_id: "SDB-DOC-168F671C9F9BE91B851C"
title: "Cross-crate authority boundaries and overlap decisions"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/83-cross-crate-authority-boundaries"
contract_level: 3
design_path: "docs/implementation/83-cross-crate-authority-boundaries.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "3323a37d382a13e7d74e15b5fddd9f12e5da1ef9f7484b910ba320be4522d8cb"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f4283c66cbc3cdf4199394deb14e750d582e4bed9d527d8768c3b07a1ddc3948"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Cross-crate authority boundaries and overlap decisions

**Revision 093:** [Complete cross-module handoff](424-r093-complete-cross-module-handoff.md) adds 66 reciprocal handoff or test pairs. All 669 planned files now participate in the paired review.

**Revision 092:** [Paired admission and retirement review](423-r092-paired-admission-and-retirement-review.md) adds 70 new reciprocal rules for precise readiness, identity and cleanup.

**Revision 091:** [Paired failure and release review](422-r091-paired-failure-and-release-review.md) adds 75 reciprocal rules and corrects seven older scope/semantic descriptions.

**Revision 090:** [Paired boundary review](421-r090-paired-interface-boundary-review.md) adds 75 distinct reciprocal acceptance rules and corrects ten older contract descriptions.

**Revision 089:** [Paired interface consistency](420-r089-paired-interface-consistency-review.md) specifies 72 producer/consumer or cross-oracle acceptance pairs and corrects selected ambiguous ownership descriptions.

**Revision 048:** [Scoped design refinement](327-r048-workspace-activation-and-authority.md); this takes precedence for its named first profiles only.

**Revision 017 · design only.** These decisions resolve places where two planned files have similar names or copied behavioral text. They do not add Cargo edges, new source paths, or runtime claims. Use the [feature-to-file crosswalk](82-feature-to-file-crosswalk.md) and [Safe Rust policy](52-safe-rust-and-contract-governance.md). Underlying transaction, profile and format authorities still control.

| Overlap | Owns the decision | Supplies input or realizes its result | Forbidden shortcut |
|---|---|---|---|
| Native storage recovery vs logical WAL replay | [Recovery replay](../../crates/samueldb-recovery/src/replay.contract.md) validates continuity and applies verified terminal WAL units through the [transaction coordinator](../../crates/samueldb-transaction/src/commit.contract.md). | [Native recovery](../../crates/samueldb-storage-native/src/recovery.contract.md) opens and validates physical store structures, reports availability of manifest members and verified observations through storage-api, and handles authorized physical maintenance. | The native provider must not decide whether a transaction committed, replay logical mutations, pick a newer corrupt frontier or repair away required evidence. |
| Schema migration rules vs migration-job execution | [Schema migration rules](../../crates/samueldb-schema/src/migration.contract.md) validate the transformation and return a version-bound proposal. | [Migration executor](../../crates/samueldb-migration/src/executor.contract.md) owns backfill, staging, catch-up and exact reconciliation; submits the proposal via the catalog/transaction interface for one cutover. | Schema must not run I/O/jobs; migration cannot directly swap a catalog epoch or carry source access privileges into the target. |
| Spatial value topology vs persisted topology | [Spatial topology primitives](../../crates/samueldb-model/src/spatial/topology.contract.md) define geometry validity, incidence and exact boundary predicates for the registered CRS. | [Topology mutation adapter](../../crates/samueldb-model/src/spatial_topology.contract.md) combines primitives, a scoped snapshot and affected IDs into typed edits; [query spatial join](../../crates/samueldb-query/src/execution/spatial_join.contract.md) uses the primitives to refine index candidates. | Do not duplicate geometry math or let an index make topology a side effect. Adapter proposes; transaction publishes. |
| Classification vs disclosure | [Governance classification](../../crates/samueldb-governance/src/classification.contract.md) establishes effective tags, versioning and provenance. | [Security classification](../../crates/samueldb-security/src/classification.contract.md) consumes typed tag/scope evidence and applies policy to the current principal; the engine supplies it through the authorized call context. | No direct security → governance dependency; no reclassification, permit-by-missing-tag or cross-tenant evidence reuse in the security adapter. |
| Group agreement vs multi-group publication | [Membership](../../crates/samueldb-cluster/src/membership.contract.md) supplies verified configuration; [replication](../../crates/samueldb-replication/src/replica.contract.md) owns one group’s replicated prefix. | [Distributed consensus adapter](../../crates/samueldb-distributed/src/consensus.contract.md) consumes eligible committed group evidence when coordinating multi-group metadata; [distributed transaction](../../crates/samueldb-distributed/src/transaction.contract.md) owns global decision under its own qualified profile. | No second election/log in the distributed adapter, and no promotion of arbitrary network replies to quorum evidence. |
| Committed feed vs offline operations | [CDC change feed](../../crates/samueldb-cdc/src/change_feed.contract.md) publishes verified committed effects at authorized coordinates. | [Sync reconciliation](../../crates/samueldb-sync/src/reconciliation.contract.md) proposes and deduplicates offline changes, then submits admitted mutations through transaction. | A tentative device state cannot appear as committed CDC, or make a duplicate change when the earlier outcome was unknown. |
| Core lifecycle vs profile assembly | [Core database handle](../../crates/samueldb-core/src/database.contract.md) owns scoped database lifecycle and operations. | [Composition builder](../../crates/samueldb-composition/src/builder.contract.md) may assemble injected components if adopted. [Server](../../crates/samueldb-server/src/server.contract.md) still owns session/listener lifecycle. | No provider can mint an engine Ready token; assembly cannot override restrictive policy or durability. |
| Physical restore vs logical archive vs independent verification | [B1 restore](../../crates/samueldb-backup/src/restore.contract.md) owns verification and read-only restore of a D1C physical checkpoint through existing recovery. | [First-party AP1 format](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md) verifies logical transfer bytes; [migration executor](../../crates/samueldb-migration/src/executor.contract.md) owns authorized import; [independent AP1 reader](../../apps/samueldb-archive-verify/src/reader.contract.md) supplies a separate decoding/verification oracle. | Do not pass B1 to an AP1 reader, promote a store after format verification alone, or use the production codec as the only verification oracle. |

## Handoff rule

When data crosses a boundary, write the input scope, current authorization/epoch, output evidence, refusal and invalidation rule into both companion contracts. Keep value and outcome authority in exactly one owner; any consuming façade provides distinct evidence rather than a competing conclusion. Use existing ports and data contracts. A cycle in the allowed dependency graph is a design conflict to resolve, not permission to add an untracked façade or duplicate a subsystem.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L30: literal candidate | Review context |
| Ownership | L1: Cross-crate authority boundaries and overlap decisions | Review section |
| Does not own | L1: Cross-crate authority boundaries and overlap decisions | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L30: literal candidate | Review context |
| Data model | L30: literal candidate | Review context |
| Interfaces | L28: Handoff rule | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L28: Handoff rule | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L30: literal candidate | Review context |
| Errors | L30: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L30: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L30: literal candidate | Review context |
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
