---
document_id: "SDB-DOC-F55B65CF876943A7931B"
title: "P099 · File contracts reconciled with master requirements"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/415-r084-master-authority-and-boundary-audit"
contract_level: 3
design_path: "docs/implementation/415-r084-master-authority-and-boundary-audit.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "4854af77637fd1b2b1a152e0ca63e3368a14459af61bfaedd98209e349493732"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "53282d2a00e82c81b04d5e10d92eb3a74ec487b4c06d4da20b6414459ced6229"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# P099 · File contracts reconciled with master requirements

**Revision 084 · design only.** Each reviewed clause below is linked to at least one existing source companion that gains bounded design evidence. These are partial reviews, not implementation or full-clause closure. No capability is activated by this document.

**This pass:** 328 previously pending clauses now have documented partial decisions across 174 distinct Rust companions.

The pinned source remains Git blob `90ea102a5aa79b43906f08d915d2b5142e4158e8`. Compare [the depth ledger](depth-audit/README.md) and [the file inventory](RUST-CONTRACT-INDEX.md). The acceptance examples are specifications unless a separate runtime test report proves execution.

## Review limits

- A contract specifies only its admitted profile and the named evidence. A missing dependency, required proof, or independent qualification cannot become a silent downgrade.
- A clause may span additional operations and editions beyond the linked mechanisms. Full review must cover remaining acceptance, migration and failure cases before P099 or P100 can close.
- Changes update companion design documents only. No Rust implementation, external interface activation, repository edit or pull request.

## Source-linked decisions

### M01-001

[Pinned master lines 24–24](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L24-L24) · Executive Summary.

Scoped file decisions: [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M01-002

[Pinned master lines 26–26](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L26-L26) · Executive Summary.

Scoped file decisions: [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M01-003

[Pinned master lines 28–28](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L28-L28) · Executive Summary.

Scoped file decisions: [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M01-005

[Pinned master lines 32–32](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L32-L32) · Executive Summary.

Scoped file decisions: [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#p099--contract-level-requirement-audit-r084).

### M01-006

[Pinned master lines 33–33](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L33-L33) · Executive Summary.

Scoped file decisions: [`crates/samueldb-model/src/interoperability.rs`](../../crates/samueldb-model/src/interoperability.contract.md#p099--contract-level-requirement-audit-r084).

### M01-007

[Pinned master lines 34–34](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L34-L34) · Executive Summary.

Scoped file decisions: [`crates/samueldb-model/src/embedding_space.rs`](../../crates/samueldb-model/src/embedding_space.contract.md#p099--contract-level-requirement-audit-r084).

### M01-008

[Pinned master lines 35–35](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L35-L35) · Executive Summary.

Scoped file decisions: [`crates/samueldb-numeric/src/lib.rs`](../../crates/samueldb-numeric/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M01-009

[Pinned master lines 36–36](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L36-L36) · Executive Summary.

Scoped file decisions: [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#p099--contract-level-requirement-audit-r084).

### M01-010

[Pinned master lines 37–37](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L37-L37) · Executive Summary.

Scoped file decisions: [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#p099--contract-level-requirement-audit-r084).

### M01-011

[Pinned master lines 38–38](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L38-L38) · Executive Summary.

Scoped file decisions: [`crates/samueldb-distributed/src/coordinator.rs`](../../crates/samueldb-distributed/src/coordinator.contract.md#p099--contract-level-requirement-audit-r084).

### M01-012

[Pinned master lines 39–39](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L39-L39) · Executive Summary.

Scoped file decisions: [`crates/samueldb-core/src/database.rs`](../../crates/samueldb-core/src/database.contract.md#p099--contract-level-requirement-audit-r084).

### M01-013

[Pinned master lines 40–40](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L40-L40) · Executive Summary.

Scoped file decisions: [`crates/samueldb-model/src/spatial_topology.rs`](../../crates/samueldb-model/src/spatial_topology.contract.md#p099--contract-level-requirement-audit-r084).

### M01-014

[Pinned master lines 41–41](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L41-L41) · Executive Summary.

Scoped file decisions: [`crates/samueldb-sync/src/synchronizer.rs`](../../crates/samueldb-sync/src/synchronizer.contract.md#p099--contract-level-requirement-audit-r084).

### M01-015

[Pinned master lines 42–42](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L42-L42) · Executive Summary.

Scoped file decisions: [`crates/samueldb-model/src/relational/constraint.rs`](../../crates/samueldb-model/src/relational/constraint.contract.md#p099--contract-level-requirement-audit-r084).

### M01-016

[Pinned master lines 43–43](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L43-L43) · Executive Summary.

Scoped file decisions: [`crates/samueldb-registry/src/descriptor.rs`](../../crates/samueldb-registry/src/descriptor.contract.md#p099--contract-level-requirement-audit-r084).

### M01-017

[Pinned master lines 45–45](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L45-L45) · Executive Summary.

Scoped file decisions: [`crates/samueldb-core/src/database.rs`](../../crates/samueldb-core/src/database.contract.md#p099--contract-level-requirement-audit-r084).

### M01-018

[Pinned master lines 47–47](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L47-L47) · Executive Summary.

Scoped file decisions: [`crates/samueldb-core/src/database.rs`](../../crates/samueldb-core/src/database.contract.md#p099--contract-level-requirement-audit-r084).

### M01-019

[Pinned master lines 49–49](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L49-L49) · Executive Summary.

Scoped file decisions: [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#p099--contract-level-requirement-audit-r084).

### M04-001

[Pinned master lines 69–69](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L69-L69) · Core Objectives.

Scoped file decisions: [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M04-002

[Pinned master lines 70–70](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L70-L70) · Core Objectives.

Scoped file decisions: [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-governance/src/lineage.rs`](../../crates/samueldb-governance/src/lineage.contract.md#p099--contract-level-requirement-audit-r084).

### M04-003

[Pinned master lines 71–71](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L71-L71) · Core Objectives.

Scoped file decisions: [`crates/samueldb-numeric/src/lib.rs`](../../crates/samueldb-numeric/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M04-004

[Pinned master lines 72–72](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L72-L72) · Core Objectives.

Scoped file decisions: [`crates/samueldb-storage-native/src/lib.rs`](../../crates/samueldb-storage-native/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M04-005

[Pinned master lines 73–73](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L73-L73) · Core Objectives.

Scoped file decisions: [`crates/samueldb-transaction/src/lib.rs`](../../crates/samueldb-transaction/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M04-006

[Pinned master lines 74–74](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L74-L74) · Core Objectives.

Scoped file decisions: [`crates/samueldb-core/src/database.rs`](../../crates/samueldb-core/src/database.contract.md#p099--contract-level-requirement-audit-r084).

### M04-007

[Pinned master lines 75–75](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L75-L75) · Core Objectives.

Scoped file decisions: [`crates/samueldb-adaptive/src/controllers.rs`](../../crates/samueldb-adaptive/src/controllers.contract.md#p099--contract-level-requirement-audit-r084).

### M04-008

[Pinned master lines 76–76](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L76-L76) · Core Objectives.

Scoped file decisions: [`crates/samueldb-composition/src/ports/provider_set.rs`](../../crates/samueldb-composition/src/ports/provider_set.contract.md#p099--contract-level-requirement-audit-r084).

### M04-009

[Pinned master lines 77–77](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L77-L77) · Core Objectives.

Scoped file decisions: [`crates/samueldb-governance/src/evidence_scope.rs`](../../crates/samueldb-governance/src/evidence_scope.contract.md#p099--contract-level-requirement-audit-r084).

### M04-010

[Pinned master lines 78–78](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L78-L78) · Core Objectives.

Scoped file decisions: [`crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md#p099--contract-level-requirement-audit-r084).

### M04-011

[Pinned master lines 79–79](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L79-L79) · Core Objectives.

Scoped file decisions: [`crates/samueldb-core/src/capability.rs`](../../crates/samueldb-core/src/capability.contract.md#p099--contract-level-requirement-audit-r084).

### M04-012

[Pinned master lines 80–80](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L80-L80) · Core Objectives.

Scoped file decisions: [`crates/samueldb-client/src/lib.rs`](../../crates/samueldb-client/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M05-002

[Pinned master lines 88–88](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L88-L88) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-core/src/database_builder.rs`](../../crates/samueldb-core/src/database_builder.contract.md#p099--contract-level-requirement-audit-r084).

### M05-003

[Pinned master lines 90–90](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L90-L90) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#p099--contract-level-requirement-audit-r084).

### M05-004

[Pinned master lines 91–91](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L91-L91) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#p099--contract-level-requirement-audit-r084).

### M05-005

[Pinned master lines 92–92](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L92-L92) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#p099--contract-level-requirement-audit-r084).

### M05-006

[Pinned master lines 93–93](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L93-L93) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#p099--contract-level-requirement-audit-r084).

### M05-007

[Pinned master lines 94–94](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L94-L94) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#p099--contract-level-requirement-audit-r084).

### M05-008

[Pinned master lines 95–95](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L95-L95) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#p099--contract-level-requirement-audit-r084).

### M05-009

[Pinned master lines 96–96](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L96-L96) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#p099--contract-level-requirement-audit-r084).

### M05-010

[Pinned master lines 97–97](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L97-L97) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#p099--contract-level-requirement-audit-r084).

### M05-011

[Pinned master lines 98–98](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L98-L98) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#p099--contract-level-requirement-audit-r084).

### M05-012

[Pinned master lines 99–99](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L99-L99) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#p099--contract-level-requirement-audit-r084).

### M05-013

[Pinned master lines 100–100](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L100-L100) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#p099--contract-level-requirement-audit-r084).

### M05-014

[Pinned master lines 101–101](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L101-L101) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#p099--contract-level-requirement-audit-r084).

### M05-015

[Pinned master lines 102–102](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L102-L102) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#p099--contract-level-requirement-audit-r084).

### M05-016

[Pinned master lines 103–103](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L103-L103) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#p099--contract-level-requirement-audit-r084).

### M05-017

[Pinned master lines 104–104](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L104-L104) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#p099--contract-level-requirement-audit-r084).

### M05-018

[Pinned master lines 105–105](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L105-L105) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#p099--contract-level-requirement-audit-r084).

### M05-019

[Pinned master lines 106–106](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L106-L106) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#p099--contract-level-requirement-audit-r084).

### M05-020

[Pinned master lines 107–107](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L107-L107) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-core/src/capability.rs`](../../crates/samueldb-core/src/capability.contract.md#p099--contract-level-requirement-audit-r084).

### M05-021

[Pinned master lines 108–108](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L108-L108) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-registry/src/registration.rs`](../../crates/samueldb-registry/src/registration.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#p099--contract-level-requirement-audit-r084).

### M05-022

[Pinned master lines 109–109](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L109-L109) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#p099--contract-level-requirement-audit-r084).

### M05-023

[Pinned master lines 110–110](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L110-L110) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-core/src/capability.rs`](../../crates/samueldb-core/src/capability.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-registry/src/registration.rs`](../../crates/samueldb-registry/src/registration.contract.md#p099--contract-level-requirement-audit-r084).

### M05-024

[Pinned master lines 112–112](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L112-L112) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-core/src/database_builder.rs`](../../crates/samueldb-core/src/database_builder.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-resource/src/backpressure.rs`](../../crates/samueldb-resource/src/backpressure.contract.md#p099--contract-level-requirement-audit-r084).

### M05-025

[Pinned master lines 114–114](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L114-L114) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-core/src/database_builder.rs`](../../crates/samueldb-core/src/database_builder.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-resource/src/backpressure.rs`](../../crates/samueldb-resource/src/backpressure.contract.md#p099--contract-level-requirement-audit-r084).

### M05-026

[Pinned master lines 116–116](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L116-L116) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-core/src/database_descriptor.rs`](../../crates/samueldb-core/src/database_descriptor.contract.md#p099--contract-level-requirement-audit-r084).

### M05-027

[Pinned master lines 120–120](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L120-L120) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-core/src/database_builder.rs`](../../crates/samueldb-core/src/database_builder.contract.md#p099--contract-level-requirement-audit-r084).

### M05-028

[Pinned master lines 122–122](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L122-L122) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-error/src/error_code.rs`](../../crates/samueldb-error/src/error_code.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-resource/src/backpressure.rs`](../../crates/samueldb-resource/src/backpressure.contract.md#p099--contract-level-requirement-audit-r084).

### M05-029

[Pinned master lines 124–124](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L124-L124) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#p099--contract-level-requirement-audit-r084).

### M05-030

[Pinned master lines 126–126](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L126-L126) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#p099--contract-level-requirement-audit-r084).

### M05-031

[Pinned master lines 127–127](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L127-L127) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#p099--contract-level-requirement-audit-r084).

### M05-032

[Pinned master lines 128–128](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L128-L128) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#p099--contract-level-requirement-audit-r084).

### M05-033

[Pinned master lines 129–129](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L129-L129) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#p099--contract-level-requirement-audit-r084).

### M05-034

[Pinned master lines 130–130](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L130-L130) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#p099--contract-level-requirement-audit-r084).

### M05-035

[Pinned master lines 131–131](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L131-L131) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#p099--contract-level-requirement-audit-r084).

### M05-036

[Pinned master lines 132–132](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L132-L132) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#p099--contract-level-requirement-audit-r084).

### M05-037

[Pinned master lines 133–133](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L133-L133) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-error/src/error_code.rs`](../../crates/samueldb-error/src/error_code.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#p099--contract-level-requirement-audit-r084).

### M05-038

[Pinned master lines 134–134](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L134-L134) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-error/src/error_code.rs`](../../crates/samueldb-error/src/error_code.contract.md#p099--contract-level-requirement-audit-r084).

### M05-039

[Pinned master lines 138–138](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L138-L138) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-composition/src/profile/negotiation.rs`](../../crates/samueldb-composition/src/profile/negotiation.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-platform/src/capabilities.rs`](../../crates/samueldb-platform/src/capabilities.contract.md#p099--contract-level-requirement-audit-r084).

### M05-040

[Pinned master lines 140–140](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L140-L140) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-composition/src/profile/negotiation.rs`](../../crates/samueldb-composition/src/profile/negotiation.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-core/src/capability.rs`](../../crates/samueldb-core/src/capability.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-platform/src/capabilities.rs`](../../crates/samueldb-platform/src/capabilities.contract.md#p099--contract-level-requirement-audit-r084).

### M05-041

[Pinned master lines 144–144](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L144-L144) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-composition/src/ports/provider_set.rs`](../../crates/samueldb-composition/src/ports/provider_set.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-core/src/capability.rs`](../../crates/samueldb-core/src/capability.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-platform/src/provider.rs`](../../crates/samueldb-platform/src/provider.contract.md#p099--contract-level-requirement-audit-r084).

### M05-042

[Pinned master lines 148–148](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L148-L148) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-core/src/context.rs`](../../crates/samueldb-core/src/context.contract.md#p099--contract-level-requirement-audit-r084).

### M05-046

[Pinned master lines 154–154](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L154-L154) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-numeric/src/lib.rs`](../../crates/samueldb-numeric/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M05-049

[Pinned master lines 157–157](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L157-L157) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-core/src/context.rs`](../../crates/samueldb-core/src/context.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-resource/src/accounting.rs`](../../crates/samueldb-resource/src/accounting.contract.md#p099--contract-level-requirement-audit-r084).

### M05-050

[Pinned master lines 158–158](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L158-L158) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-core/src/context.rs`](../../crates/samueldb-core/src/context.contract.md#p099--contract-level-requirement-audit-r084).

### M05-051

[Pinned master lines 159–159](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L159-L159) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-registry/src/compatibility.rs`](../../crates/samueldb-registry/src/compatibility.contract.md#p099--contract-level-requirement-audit-r084).

### M05-052

[Pinned master lines 161–161](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L161-L161) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-core/src/context.rs`](../../crates/samueldb-core/src/context.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-resource/src/accounting.rs`](../../crates/samueldb-resource/src/accounting.contract.md#p099--contract-level-requirement-audit-r084).

### M05-053

[Pinned master lines 165–165](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L165-L165) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md#p099--contract-level-requirement-audit-r084).

### M05-054

[Pinned master lines 167–167](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L167-L167) · Core Design Philosophy.

Scoped file decisions: [`crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md#p099--contract-level-requirement-audit-r084).

### M06-001

[Pinned master lines 175–175](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L175-L175) · Architectural Overview.

Scoped file decisions: [`crates/samueldb-core/src/database_descriptor.rs`](../../crates/samueldb-core/src/database_descriptor.contract.md#p099--contract-level-requirement-audit-r084).

### M06-002

[Pinned master lines 177–177](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L177-L177) · Architectural Overview.

Scoped file decisions: [`crates/samueldb-core/src/database_descriptor.rs`](../../crates/samueldb-core/src/database_descriptor.contract.md#p099--contract-level-requirement-audit-r084).

### M06-003

[Pinned master lines 179–179](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L179-L179) · Architectural Overview.

Scoped file decisions: [`crates/samueldb-client/src/lib.rs`](../../crates/samueldb-client/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M06-004

[Pinned master lines 180–180](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L180-L180) · Architectural Overview.

Scoped file decisions: [`crates/samueldb-platform/src/network.rs`](../../crates/samueldb-platform/src/network.contract.md#p099--contract-level-requirement-audit-r084).

### M06-005

[Pinned master lines 181–181](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L181-L181) · Architectural Overview.

Scoped file decisions: [`crates/samueldb-query/src/lib.rs`](../../crates/samueldb-query/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M06-007

[Pinned master lines 183–183](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L183-L183) · Architectural Overview.

Scoped file decisions: [`crates/samueldb-transaction/src/lib.rs`](../../crates/samueldb-transaction/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M06-008

[Pinned master lines 184–184](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L184-L184) · Architectural Overview.

Scoped file decisions: [`crates/samueldb-adaptive/src/controllers.rs`](../../crates/samueldb-adaptive/src/controllers.contract.md#p099--contract-level-requirement-audit-r084).

### M06-009

[Pinned master lines 185–185](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L185-L185) · Architectural Overview.

Scoped file decisions: [`crates/samueldb-index-api/src/index_provider.rs`](../../crates/samueldb-index-api/src/index_provider.contract.md#p099--contract-level-requirement-audit-r084).

### M06-010

[Pinned master lines 186–186](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L186-L186) · Architectural Overview.

Scoped file decisions: [`crates/samueldb-storage-native/src/lib.rs`](../../crates/samueldb-storage-native/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M06-011

[Pinned master lines 187–187](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L187-L187) · Architectural Overview.

Scoped file decisions: [`crates/samueldb-numeric/src/lib.rs`](../../crates/samueldb-numeric/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M06-012

[Pinned master lines 188–188](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L188-L188) · Architectural Overview.

Scoped file decisions: [`crates/samueldb-distributed/src/coordinator.rs`](../../crates/samueldb-distributed/src/coordinator.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-platform/src/network.rs`](../../crates/samueldb-platform/src/network.contract.md#p099--contract-level-requirement-audit-r084).

### M06-013

[Pinned master lines 189–189](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L189-L189) · Architectural Overview.

Scoped file decisions: [`crates/samueldb-core/src/context.rs`](../../crates/samueldb-core/src/context.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-governance/src/evidence_scope.rs`](../../crates/samueldb-governance/src/evidence_scope.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-governance/src/lineage.rs`](../../crates/samueldb-governance/src/lineage.contract.md#p099--contract-level-requirement-audit-r084).

### M06-014

[Pinned master lines 190–190](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L190-L190) · Architectural Overview.

Scoped file decisions: [`crates/samueldb-core/src/lifecycle.rs`](../../crates/samueldb-core/src/lifecycle.contract.md#p099--contract-level-requirement-audit-r084).

### M06-015

[Pinned master lines 191–191](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L191-L191) · Architectural Overview.

Scoped file decisions: [`crates/samueldb-composition/src/profile/negotiation.rs`](../../crates/samueldb-composition/src/profile/negotiation.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-platform/src/capabilities.rs`](../../crates/samueldb-platform/src/capabilities.contract.md#p099--contract-level-requirement-audit-r084).

### M06-016

[Pinned master lines 193–193](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L193-L193) · Architectural Overview.

Scoped file decisions: [`crates/samueldb-core/src/database.rs`](../../crates/samueldb-core/src/database.contract.md#p099--contract-level-requirement-audit-r084).

### M06-017

[Pinned master lines 195–195](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L195-L195) · Architectural Overview.

Scoped file decisions: [`crates/samueldb-core/src/database.rs`](../../crates/samueldb-core/src/database.contract.md#p099--contract-level-requirement-audit-r084).

### M07-002

[Pinned master lines 239–239](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L239-L239) · High-Level Data Flow.

Scoped file decisions: [`crates/samueldb-distributed/src/coordinator.rs`](../../crates/samueldb-distributed/src/coordinator.contract.md#p099--contract-level-requirement-audit-r084).

### M07-003

[Pinned master lines 241–253](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L241-L253) · High-Level Data Flow.

Scoped file decisions: [`crates/samueldb-distributed/src/coordinator.rs`](../../crates/samueldb-distributed/src/coordinator.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-distributed/src/partition.rs`](../../crates/samueldb-distributed/src/partition.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-platform/src/network.rs`](../../crates/samueldb-platform/src/network.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-replication/src/apply.rs`](../../crates/samueldb-replication/src/apply.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-sync/src/synchronizer.rs`](../../crates/samueldb-sync/src/synchronizer.contract.md#p099--contract-level-requirement-audit-r084).

### M07-004

[Pinned master lines 255–255](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L255-L255) · High-Level Data Flow.

Scoped file decisions: [`crates/samueldb-adaptive/src/controllers.rs`](../../crates/samueldb-adaptive/src/controllers.contract.md#p099--contract-level-requirement-audit-r084).

### M07-005

[Pinned master lines 257–274](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L257-L274) · High-Level Data Flow.

Scoped file decisions: [`crates/samueldb-adaptive/src/controllers.rs`](../../crates/samueldb-adaptive/src/controllers.contract.md#p099--contract-level-requirement-audit-r084).

### M07-006

[Pinned master lines 276–276](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L276-L276) · High-Level Data Flow.

Scoped file decisions: [`crates/samueldb-adaptive/src/controllers.rs`](../../crates/samueldb-adaptive/src/controllers.contract.md#p099--contract-level-requirement-audit-r084).

### M08-011

[Pinned master lines 298–298](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L298-L298) · Universal Type System.

Scoped file decisions: [`crates/samueldb-types/src/scalar.rs`](../../crates/samueldb-types/src/scalar.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-types/src/temporal_context.rs`](../../crates/samueldb-types/src/temporal_context.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/temporal_and_spatial_profiles.rs`](../../tests/integration/temporal_and_spatial_profiles.contract.md#p099--contract-level-requirement-audit-r084).

### M08-012

[Pinned master lines 299–299](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L299-L299) · Universal Type System.

Scoped file decisions: [`crates/samueldb-types/src/scalar.rs`](../../crates/samueldb-types/src/scalar.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-types/src/temporal_context.rs`](../../crates/samueldb-types/src/temporal_context.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/temporal_and_spatial_profiles.rs`](../../tests/integration/temporal_and_spatial_profiles.contract.md#p099--contract-level-requirement-audit-r084).

### M08-013

[Pinned master lines 300–300](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L300-L300) · Universal Type System.

Scoped file decisions: [`crates/samueldb-model/src/timeseries/timestamp.rs`](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-types/src/scalar.rs`](../../crates/samueldb-types/src/scalar.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-types/src/temporal_context.rs`](../../crates/samueldb-types/src/temporal_context.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/temporal_and_spatial_profiles.rs`](../../tests/integration/temporal_and_spatial_profiles.contract.md#p099--contract-level-requirement-audit-r084).

### M08-014

[Pinned master lines 301–301](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L301-L301) · Universal Type System.

Scoped file decisions: [`crates/samueldb-model/src/timeseries/window.rs`](../../crates/samueldb-model/src/timeseries/window.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-types/src/scalar.rs`](../../crates/samueldb-types/src/scalar.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-types/src/temporal_context.rs`](../../crates/samueldb-types/src/temporal_context.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/temporal_and_spatial_profiles.rs`](../../tests/integration/temporal_and_spatial_profiles.contract.md#p099--contract-level-requirement-audit-r084).

### M08-028

[Pinned master lines 321–321](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L321-L321) · Universal Type System.

Scoped file decisions: [`crates/samueldb-model/src/vector/metric.rs`](../../crates/samueldb-model/src/vector/metric.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/vector/vector.rs`](../../crates/samueldb-model/src/vector/vector.contract.md#p099--contract-level-requirement-audit-r084).

### M08-029

[Pinned master lines 322–322](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L322-L322) · Universal Type System.

Scoped file decisions: [`crates/samueldb-model/src/tensor/dimension.rs`](../../crates/samueldb-model/src/tensor/dimension.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/tensor/shape.rs`](../../crates/samueldb-model/src/tensor/shape.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/tensor/tensor.rs`](../../crates/samueldb-model/src/tensor/tensor.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/sparse_views_and_ocr_exports.rs`](../../tests/integration/sparse_views_and_ocr_exports.contract.md#p099--contract-level-requirement-audit-r084).

### M08-030

[Pinned master lines 323–323](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L323-L323) · Universal Type System.

Scoped file decisions: [`crates/samueldb-model/src/tensor/dimension.rs`](../../crates/samueldb-model/src/tensor/dimension.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/tensor/shape.rs`](../../crates/samueldb-model/src/tensor/shape.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/tensor/tensor.rs`](../../crates/samueldb-model/src/tensor/tensor.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/sparse_views_and_ocr_exports.rs`](../../tests/integration/sparse_views_and_ocr_exports.contract.md#p099--contract-level-requirement-audit-r084).

### M08-031

[Pinned master lines 324–324](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L324-L324) · Universal Type System.

Scoped file decisions: [`crates/samueldb-model/src/tensor/sparsity.rs`](../../crates/samueldb-model/src/tensor/sparsity.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/sparse_views_and_ocr_exports.rs`](../../tests/integration/sparse_views_and_ocr_exports.contract.md#p099--contract-level-requirement-audit-r084).

### M08-034

[Pinned master lines 327–327](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L327-L327) · Universal Type System.

Scoped file decisions: [`crates/samueldb-model/src/timeseries/sample.rs`](../../crates/samueldb-model/src/timeseries/sample.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/timeseries/timestamp.rs`](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/timeseries/window.rs`](../../crates/samueldb-model/src/timeseries/window.contract.md#p099--contract-level-requirement-audit-r084).

### M08-038

[Pinned master lines 331–331](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L331-L331) · Universal Type System.

Scoped file decisions: [`crates/samueldb-model/src/embedding_space.rs`](../../crates/samueldb-model/src/embedding_space.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/vector/embedding.rs`](../../crates/samueldb-model/src/vector/embedding.contract.md#p099--contract-level-requirement-audit-r084).

### M08-039

[Pinned master lines 332–332](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L332-L332) · Universal Type System.

Scoped file decisions: [`crates/samueldb-model/src/interoperability.rs`](../../crates/samueldb-model/src/interoperability.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/model_descriptor.rs`](../../crates/samueldb-model/src/model_descriptor.contract.md#p099--contract-level-requirement-audit-r084).

### M08-040

[Pinned master lines 333–333](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L333-L333) · Universal Type System.

Scoped file decisions: [`crates/samueldb-model/src/interoperability.rs`](../../crates/samueldb-model/src/interoperability.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/model_descriptor.rs`](../../crates/samueldb-model/src/model_descriptor.contract.md#p099--contract-level-requirement-audit-r084).

### M09-045

[Pinned master lines 418–418](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L418-L418) · Universal Data Models.

Scoped file decisions: [`crates/samueldb-model/src/vector/vector.rs`](../../crates/samueldb-model/src/vector/vector.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-query/src/execution/exact_nearest.rs`](../../crates/samueldb-query/src/execution/exact_nearest.contract.md#p099--contract-level-requirement-audit-r084).

### M09-064

[Pinned master lines 447–447](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L447-L447) · Universal Data Models.

Scoped file decisions: [`crates/samueldb-model/src/document/update.rs`](../../crates/samueldb-model/src/document/update.contract.md#p099--contract-level-requirement-audit-r084).

### M09-071

[Pinned master lines 454–454](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L454-L454) · Universal Data Models.

Scoped file decisions: [`crates/samueldb-model/src/document/mod.rs`](../../crates/samueldb-model/src/document/mod.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/graph/mod.rs`](../../crates/samueldb-model/src/graph/mod.contract.md#p099--contract-level-requirement-audit-r084).

### M09-073

[Pinned master lines 456–456](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L456-L456) · Universal Data Models.

Scoped file decisions: [`crates/samueldb-model/src/graph/traversal.rs`](../../crates/samueldb-model/src/graph/traversal.contract.md#p099--contract-level-requirement-audit-r084).

### M09-074

[Pinned master lines 458–458](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L458-L458) · Universal Data Models.

Scoped file decisions: [`crates/samueldb-model/src/document/update.rs`](../../crates/samueldb-model/src/document/update.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/graph/edge.rs`](../../crates/samueldb-model/src/graph/edge.contract.md#p099--contract-level-requirement-audit-r084).

### M10-061

[Pinned master lines 554–554](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L554-L554) · Arbitrary-Precision Numerical Architecture.

Scoped file decisions: [`crates/samueldb-numeric/src/arithmetic.rs`](../../crates/samueldb-numeric/src/arithmetic.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-numeric/src/expression.rs`](../../crates/samueldb-numeric/src/expression.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/rounded_symbolic_and_ad.rs`](../../tests/integration/rounded_symbolic_and_ad.contract.md#p099--contract-level-requirement-audit-r084).

### M12-036

[Pinned master lines 657–657](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L657-L657) · Native Storage Engine.

Scoped file decisions: [`crates/samueldb-storage-api/src/batch.rs`](../../crates/samueldb-storage-api/src/batch.contract.md#p099--contract-level-requirement-audit-r084).

### M12-037

[Pinned master lines 658–658](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L658-L658) · Native Storage Engine.

Scoped file decisions: [`crates/samueldb-storage-api/src/iterator.rs`](../../crates/samueldb-storage-api/src/iterator.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-storage-btree/src/cursor.rs`](../../crates/samueldb-storage-btree/src/cursor.contract.md#p099--contract-level-requirement-audit-r084).

### M12-038

[Pinned master lines 659–659](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L659-L659) · Native Storage Engine.

Scoped file decisions: [`crates/samueldb-storage-api/src/iterator.rs`](../../crates/samueldb-storage-api/src/iterator.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-storage-columnar/src/column.rs`](../../crates/samueldb-storage-columnar/src/column.contract.md#p099--contract-level-requirement-audit-r084).

### M12-039

[Pinned master lines 660–660](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L660-L660) · Native Storage Engine.

Scoped file decisions: [`crates/samueldb-storage-columnar/src/column.rs`](../../crates/samueldb-storage-columnar/src/column.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-storage-native/src/segment.rs`](../../crates/samueldb-storage-native/src/segment.contract.md#p099--contract-level-requirement-audit-r084).

### M12-040

[Pinned master lines 661–661](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L661-L661) · Native Storage Engine.

Scoped file decisions: [`crates/samueldb-storage-api/src/batch.rs`](../../crates/samueldb-storage-api/src/batch.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-storage-native/src/segment.rs`](../../crates/samueldb-storage-native/src/segment.contract.md#p099--contract-level-requirement-audit-r084).

### M12-041

[Pinned master lines 662–662](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L662-L662) · Native Storage Engine.

Scoped file decisions: [`crates/samueldb-storage-btree/src/cursor.rs`](../../crates/samueldb-storage-btree/src/cursor.contract.md#p099--contract-level-requirement-audit-r084).

### M12-042

[Pinned master lines 663–663](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L663-L663) · Native Storage Engine.

Scoped file decisions: [`crates/samueldb-storage-columnar/src/encoding.rs`](../../crates/samueldb-storage-columnar/src/encoding.contract.md#p099--contract-level-requirement-audit-r084).

### M12-043

[Pinned master lines 664–664](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L664-L664) · Native Storage Engine.

Scoped file decisions: [`crates/samueldb-storage-memory/src/engine.rs`](../../crates/samueldb-storage-memory/src/engine.contract.md#p099--contract-level-requirement-audit-r084).

### M12-044

[Pinned master lines 665–665](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L665-L665) · Native Storage Engine.

Scoped file decisions: [`crates/samueldb-storage-native/src/io.rs`](../../crates/samueldb-storage-native/src/io.contract.md#p099--contract-level-requirement-audit-r084).

### M12-045

[Pinned master lines 666–666](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L666-L666) · Native Storage Engine.

Scoped file decisions: [`crates/samueldb-storage-lsm/src/engine.rs`](../../crates/samueldb-storage-lsm/src/engine.contract.md#p099--contract-level-requirement-audit-r084).

### M12-046

[Pinned master lines 667–667](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L667-L667) · Native Storage Engine.

Scoped file decisions: [`crates/samueldb-storage-lsm/src/engine.rs`](../../crates/samueldb-storage-lsm/src/engine.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-storage-native/src/io.rs`](../../crates/samueldb-storage-native/src/io.contract.md#p099--contract-level-requirement-audit-r084).

### M13-001

[Pinned master lines 673–673](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L673-L673) · Storage Lifecycle.

Scoped file decisions: [`crates/samueldb-mvcc/src/retention.rs`](../../crates/samueldb-mvcc/src/retention.contract.md#p099--contract-level-requirement-audit-r084).

### M14-002

[Pinned master lines 699–699](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L699-L699) · Transaction Engine.

Scoped file decisions: [`crates/samueldb-transaction/src/durability.rs`](../../crates/samueldb-transaction/src/durability.contract.md#p099--contract-level-requirement-audit-r084).

### M14-020

[Pinned master lines 721–721](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L721-L721) · Transaction Engine.

Scoped file decisions: [`crates/samueldb-mvcc/src/branch_base.rs`](../../crates/samueldb-mvcc/src/branch_base.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-mvcc/src/retention.rs`](../../crates/samueldb-mvcc/src/retention.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-mvcc/src/version.rs`](../../crates/samueldb-mvcc/src/version.contract.md#p099--contract-level-requirement-audit-r084).

### M14-033

[Pinned master lines 739–739](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L739-L739) · Transaction Engine.

Scoped file decisions: [`crates/samueldb-wal/src/record.rs`](../../crates/samueldb-wal/src/record.contract.md#p099--contract-level-requirement-audit-r084).

### M14-034

[Pinned master lines 741–741](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L741-L741) · Transaction Engine.

Scoped file decisions: [`crates/samueldb-wal/src/record.rs`](../../crates/samueldb-wal/src/record.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-wal/src/validation.rs`](../../crates/samueldb-wal/src/validation.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-wal/src/writer.rs`](../../crates/samueldb-wal/src/writer.contract.md#p099--contract-level-requirement-audit-r084).

### M14-036

[Pinned master lines 743–743](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L743-L743) · Transaction Engine.

Scoped file decisions: [`crates/samueldb-wal/src/sequence.rs`](../../crates/samueldb-wal/src/sequence.contract.md#p099--contract-level-requirement-audit-r084).

### M14-037

[Pinned master lines 744–744](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L744-L744) · Transaction Engine.

Scoped file decisions: [`crates/samueldb-wal/src/sequence.rs`](../../crates/samueldb-wal/src/sequence.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-wal/src/validation.rs`](../../crates/samueldb-wal/src/validation.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-wal/src/writer.rs`](../../crates/samueldb-wal/src/writer.contract.md#p099--contract-level-requirement-audit-r084).

### M14-038

[Pinned master lines 745–745](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L745-L745) · Transaction Engine.

Scoped file decisions: [`crates/samueldb-wal/src/sequence.rs`](../../crates/samueldb-wal/src/sequence.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-wal/src/validation.rs`](../../crates/samueldb-wal/src/validation.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-wal/src/writer.rs`](../../crates/samueldb-wal/src/writer.contract.md#p099--contract-level-requirement-audit-r084).

### M14-039

[Pinned master lines 746–746](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L746-L746) · Transaction Engine.

Scoped file decisions: [`crates/samueldb-checkpoint/src/coordinator.rs`](../../crates/samueldb-checkpoint/src/coordinator.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-checkpoint/src/metadata.rs`](../../crates/samueldb-checkpoint/src/metadata.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#p099--contract-level-requirement-audit-r084).

### M14-040

[Pinned master lines 747–747](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L747-L747) · Transaction Engine.

Scoped file decisions: [`crates/samueldb-checkpoint/src/coordinator.rs`](../../crates/samueldb-checkpoint/src/coordinator.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-wal/src/flush.rs`](../../crates/samueldb-wal/src/flush.contract.md#p099--contract-level-requirement-audit-r084).

### M14-041

[Pinned master lines 748–748](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L748-L748) · Transaction Engine.

Scoped file decisions: [`crates/samueldb-recovery/src/redo.rs`](../../crates/samueldb-recovery/src/redo.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-wal/src/reader.rs`](../../crates/samueldb-wal/src/reader.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#p099--contract-level-requirement-audit-r084).

### M14-042

[Pinned master lines 749–749](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L749-L749) · Transaction Engine.

Scoped file decisions: [`crates/samueldb-wal/src/flush.rs`](../../crates/samueldb-wal/src/flush.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-wal/src/reader.rs`](../../crates/samueldb-wal/src/reader.contract.md#p099--contract-level-requirement-audit-r084), [`tests/fault/storage_failure.rs`](../../tests/fault/storage_failure.contract.md#p099--contract-level-requirement-audit-r084).

### M14-043

[Pinned master lines 750–750](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L750-L750) · Transaction Engine.

Scoped file decisions: [`crates/samueldb-wal/src/reader.rs`](../../crates/samueldb-wal/src/reader.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-wal/src/record.rs`](../../crates/samueldb-wal/src/record.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-wal/src/validation.rs`](../../crates/samueldb-wal/src/validation.contract.md#p099--contract-level-requirement-audit-r084).

### M14-044

[Pinned master lines 751–751](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L751-L751) · Transaction Engine.

Scoped file decisions: [`crates/samueldb-recovery/src/redo.rs`](../../crates/samueldb-recovery/src/redo.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-wal/src/reader.rs`](../../crates/samueldb-wal/src/reader.contract.md#p099--contract-level-requirement-audit-r084), [`tests/fault/storage_failure.rs`](../../tests/fault/storage_failure.contract.md#p099--contract-level-requirement-audit-r084).

### M14-045

[Pinned master lines 752–752](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L752-L752) · Transaction Engine.

Scoped file decisions: [`crates/samueldb-checkpoint/src/coordinator.rs`](../../crates/samueldb-checkpoint/src/coordinator.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-checkpoint/src/metadata.rs`](../../crates/samueldb-checkpoint/src/metadata.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-mvcc/src/retention.rs`](../../crates/samueldb-mvcc/src/retention.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-wal/src/archive.rs`](../../crates/samueldb-wal/src/archive.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/backup_restore.rs`](../../tests/integration/backup_restore.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#p099--contract-level-requirement-audit-r084).

### M14-047

[Pinned master lines 758–758](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L758-L758) · Transaction Engine.

Scoped file decisions: [`crates/samueldb-transaction/src/durability.rs`](../../crates/samueldb-transaction/src/durability.contract.md#p099--contract-level-requirement-audit-r084).

### M15-030

[Pinned master lines 858–858](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L858-L858) · Universal Query Architecture.

Scoped file decisions: [`crates/languages/samueldb-language-api/src/frontend.rs`](../../crates/languages/samueldb-language-api/src/frontend.contract.md#p099--contract-level-requirement-audit-r084), [`crates/languages/samueldb-language-api/src/surface/expression.rs`](../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-query/src/statement.rs`](../../crates/samueldb-query/src/statement.contract.md#p099--contract-level-requirement-audit-r084).

### M16-008

[Pinned master lines 883–883](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L883-L883) · Indexing System.

Scoped file decisions: [`crates/samueldb-index-api/src/index_error.rs`](../../crates/samueldb-index-api/src/index_error.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-index-api/src/lib.rs`](../../crates/samueldb-index-api/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M17-012

[Pinned master lines 922–922](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L922-L922) · Adaptive Database Intelligence (ADI).

Scoped file decisions: [`crates/samueldb-adaptive/src/index_advisor.rs`](../../crates/samueldb-adaptive/src/index_advisor.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-adaptive/src/policy.rs`](../../crates/samueldb-adaptive/src/policy.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-adaptive/src/recommendation.rs`](../../crates/samueldb-adaptive/src/recommendation.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-adaptive/src/rollback.rs`](../../crates/samueldb-adaptive/src/rollback.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-adaptive/src/workload.rs`](../../crates/samueldb-adaptive/src/workload.contract.md#p099--contract-level-requirement-audit-r084).

### M17-015

[Pinned master lines 925–925](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L925-L925) · Adaptive Database Intelligence (ADI).

Scoped file decisions: [`crates/samueldb-adaptive/src/partition_advisor.rs`](../../crates/samueldb-adaptive/src/partition_advisor.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-adaptive/src/policy.rs`](../../crates/samueldb-adaptive/src/policy.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-adaptive/src/recommendation.rs`](../../crates/samueldb-adaptive/src/recommendation.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-adaptive/src/rollback.rs`](../../crates/samueldb-adaptive/src/rollback.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-adaptive/src/workload.rs`](../../crates/samueldb-adaptive/src/workload.contract.md#p099--contract-level-requirement-audit-r084).

### M17-018

[Pinned master lines 928–928](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L928-L928) · Adaptive Database Intelligence (ADI).

Scoped file decisions: [`crates/samueldb-adaptive/src/policy.rs`](../../crates/samueldb-adaptive/src/policy.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-adaptive/src/recommendation.rs`](../../crates/samueldb-adaptive/src/recommendation.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-adaptive/src/rollback.rs`](../../crates/samueldb-adaptive/src/rollback.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-adaptive/src/storage_advisor.rs`](../../crates/samueldb-adaptive/src/storage_advisor.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-adaptive/src/workload.rs`](../../crates/samueldb-adaptive/src/workload.contract.md#p099--contract-level-requirement-audit-r084).

### M19-001

[Pinned master lines 969–969](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L969-L969) · Distributed Architecture.

Scoped file decisions: [`crates/samueldb-distributed/src/coordinator.rs`](../../crates/samueldb-distributed/src/coordinator.contract.md#p099--contract-level-requirement-audit-r084).

### M19-017

[Pinned master lines 990–990](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L990-L990) · Distributed Architecture.

Scoped file decisions: [`crates/samueldb-distributed/src/partition.rs`](../../crates/samueldb-distributed/src/partition.contract.md#p099--contract-level-requirement-audit-r084).

### M19-026

[Pinned master lines 1004–1004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1004-L1004) · Distributed Architecture.

Scoped file decisions: [`crates/samueldb-replication/src/apply.rs`](../../crates/samueldb-replication/src/apply.contract.md#p099--contract-level-requirement-audit-r084).

### M19-035

[Pinned master lines 1017–1017](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1017-L1017) · Distributed Architecture.

Scoped file decisions: [`crates/samueldb-distributed/src/coordinator.rs`](../../crates/samueldb-distributed/src/coordinator.contract.md#p099--contract-level-requirement-audit-r084).

### M19-043

[Pinned master lines 1029–1029](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1029-L1029) · Distributed Architecture.

Scoped file decisions: [`crates/samueldb-sync/src/synchronizer.rs`](../../crates/samueldb-sync/src/synchronizer.contract.md#p099--contract-level-requirement-audit-r084).

### M20-002

[Pinned master lines 1055–1055](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1055-L1055) · Security Architecture.

Scoped file decisions: [`crates/samueldb-governance/src/evidence_scope.rs`](../../crates/samueldb-governance/src/evidence_scope.contract.md#p099--contract-level-requirement-audit-r084).

### M21-001

[Pinned master lines 1079–1079](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1079-L1079) · Governance.

Scoped file decisions: [`crates/samueldb-governance/src/evidence_scope.rs`](../../crates/samueldb-governance/src/evidence_scope.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-governance/src/retention.rs`](../../crates/samueldb-governance/src/retention.contract.md#p099--contract-level-requirement-audit-r084).

### M22-001

[Pinned master lines 1098–1098](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1098-L1098) · Extension Security.

Scoped file decisions: [`crates/samueldb-extension-api/src/lifecycle.rs`](../../crates/samueldb-extension-api/src/lifecycle.contract.md#p099--contract-level-requirement-audit-r084).

### M22-002

[Pinned master lines 1100–1100](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1100-L1100) · Extension Security.

Scoped file decisions: [`crates/samueldb-extension-api/src/manifest.rs`](../../crates/samueldb-extension-api/src/manifest.contract.md#p099--contract-level-requirement-audit-r084).

### M22-008

[Pinned master lines 1106–1106](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1106-L1106) · Extension Security.

Scoped file decisions: [`crates/samueldb-extension-api/src/manifest.rs`](../../crates/samueldb-extension-api/src/manifest.contract.md#p099--contract-level-requirement-audit-r084).

### M22-010

[Pinned master lines 1109–1109](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1109-L1109) · Extension Security.

Scoped file decisions: [`crates/samueldb-extension-api/src/capability.rs`](../../crates/samueldb-extension-api/src/capability.contract.md#p099--contract-level-requirement-audit-r084).

### M22-011

[Pinned master lines 1111–1111](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1111-L1111) · Extension Security.

Scoped file decisions: [`crates/samueldb-extension-api/src/lifecycle.rs`](../../crates/samueldb-extension-api/src/lifecycle.contract.md#p099--contract-level-requirement-audit-r084).

### M23-001

[Pinned master lines 1119–1119](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1119-L1119) · Backup and Recovery.

Scoped file decisions: [`crates/samueldb-wal/src/archive.rs`](../../crates/samueldb-wal/src/archive.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/backup_restore.rs`](../../tests/integration/backup_restore.contract.md#p099--contract-level-requirement-audit-r084).

### M24-001

[Pinned master lines 1138–1138](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1138-L1138) · Observability.

Scoped file decisions: [`crates/samueldb-observability/src/health.rs`](../../crates/samueldb-observability/src/health.contract.md#p099--contract-level-requirement-audit-r084).

### M25-001

[Pinned master lines 1160–1160](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1160-L1160) · Administration.

Scoped file decisions: [`crates/samueldb-cli/src/commands/mod.rs`](../../crates/samueldb-cli/src/commands/mod.contract.md#p099--contract-level-requirement-audit-r084).

### M26-001

[Pinned master lines 1180–1180](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1180-L1180) · Upgrades and Compatibility.

Scoped file decisions: [`crates/samueldb-config/src/reload.rs`](../../crates/samueldb-config/src/reload.contract.md#p099--contract-level-requirement-audit-r084).

### M27-001

[Pinned master lines 1201–1201](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1201-L1201) · SDKs and Interfaces.

Scoped file decisions: [`crates/samueldb-client/src/connection.rs`](../../crates/samueldb-client/src/connection.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/sdk_compatibility.rs`](../../tests/integration/sdk_compatibility.contract.md#p099--contract-level-requirement-audit-r084).

### M27-011

[Pinned master lines 1212–1212](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1212-L1212) · SDKs and Interfaces.

Scoped file decisions: [`crates/samueldb-cli/src/commands/query.rs`](../../crates/samueldb-cli/src/commands/query.contract.md#p099--contract-level-requirement-audit-r084).

### M28-001

[Pinned master lines 1221–1221](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1221-L1221) · Developer Tools.

Scoped file decisions: [`crates/samueldb-cli/src/commands/mod.rs`](../../crates/samueldb-cli/src/commands/mod.contract.md#p099--contract-level-requirement-audit-r084).

### M29-001

[Pinned master lines 1238–1238](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1238-L1238) · Extension Ecosystem.

Scoped file decisions: [`crates/samueldb-extension-api/src/version.rs`](../../crates/samueldb-extension-api/src/version.contract.md#p099--contract-level-requirement-audit-r084).

### M31-001

[Pinned master lines 1279–1279](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1279-L1279) · Computing-Domain Compatibility.

Scoped file decisions: [`crates/samueldb-model/src/adapter.rs`](../../crates/samueldb-model/src/adapter.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/model_descriptor.rs`](../../crates/samueldb-model/src/model_descriptor.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#p099--contract-level-requirement-audit-r084).

### M31-002

[Pinned master lines 1281–1281](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1281-L1281) · Computing-Domain Compatibility.

Scoped file decisions: [`crates/samueldb-model/src/adapter.rs`](../../crates/samueldb-model/src/adapter.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/scientific/provenance.rs`](../../crates/samueldb-model/src/scientific/provenance.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-platform/src/accelerator.rs`](../../crates/samueldb-platform/src/accelerator.contract.md#p099--contract-level-requirement-audit-r084).

### M31-003

[Pinned master lines 1282–1282](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1282-L1282) · Computing-Domain Compatibility.

Scoped file decisions: [`crates/samueldb-model/src/adapter.rs`](../../crates/samueldb-model/src/adapter.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/interoperability.rs`](../../crates/samueldb-model/src/interoperability.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/scientific/provenance.rs`](../../crates/samueldb-model/src/scientific/provenance.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-platform/src/accelerator.rs`](../../crates/samueldb-platform/src/accelerator.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/scientific_descriptors.rs`](../../tests/integration/scientific_descriptors.contract.md#p099--contract-level-requirement-audit-r084).

### M31-007

[Pinned master lines 1286–1286](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1286-L1286) · Computing-Domain Compatibility.

Scoped file decisions: [`crates/samueldb-model/src/adapter.rs`](../../crates/samueldb-model/src/adapter.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/scientific/measurement.rs`](../../crates/samueldb-model/src/scientific/measurement.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/scientific/provenance.rs`](../../crates/samueldb-model/src/scientific/provenance.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/scientific_descriptors.rs`](../../tests/integration/scientific_descriptors.contract.md#p099--contract-level-requirement-audit-r084).

### M31-008

[Pinned master lines 1287–1287](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1287-L1287) · Computing-Domain Compatibility.

Scoped file decisions: [`crates/samueldb-model/src/tensor/dimension.rs`](../../crates/samueldb-model/src/tensor/dimension.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/tensor/shape.rs`](../../crates/samueldb-model/src/tensor/shape.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/tensor/sparsity.rs`](../../crates/samueldb-model/src/tensor/sparsity.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/tensor/tensor.rs`](../../crates/samueldb-model/src/tensor/tensor.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-platform/src/accelerator.rs`](../../crates/samueldb-platform/src/accelerator.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/sparse_views_and_ocr_exports.rs`](../../tests/integration/sparse_views_and_ocr_exports.contract.md#p099--contract-level-requirement-audit-r084).

### M31-009

[Pinned master lines 1288–1288](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1288-L1288) · Computing-Domain Compatibility.

Scoped file decisions: [`crates/samueldb-model/src/interoperability.rs`](../../crates/samueldb-model/src/interoperability.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/model_descriptor.rs`](../../crates/samueldb-model/src/model_descriptor.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/scientific/provenance.rs`](../../crates/samueldb-model/src/scientific/provenance.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-platform/src/accelerator.rs`](../../crates/samueldb-platform/src/accelerator.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/scientific_descriptors.rs`](../../tests/integration/scientific_descriptors.contract.md#p099--contract-level-requirement-audit-r084).

### M31-010

[Pinned master lines 1289–1289](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1289-L1289) · Computing-Domain Compatibility.

Scoped file decisions: [`crates/samueldb-model/src/interoperability.rs`](../../crates/samueldb-model/src/interoperability.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/model_descriptor.rs`](../../crates/samueldb-model/src/model_descriptor.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-model/src/scientific/provenance.rs`](../../crates/samueldb-model/src/scientific/provenance.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/scientific_descriptors.rs`](../../tests/integration/scientific_descriptors.contract.md#p099--contract-level-requirement-audit-r084).

### M32-001

[Pinned master lines 1303–1303](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1303-L1303) · Formal Correctness.

Scoped file decisions: [`tests/integration/transaction_atomicity.rs`](../../tests/integration/transaction_atomicity.contract.md#p099--contract-level-requirement-audit-r084).

### M32-002

[Pinned master lines 1305–1305](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1305-L1305) · Formal Correctness.

Scoped file decisions: [`tests/integration/transaction_atomicity.rs`](../../tests/integration/transaction_atomicity.contract.md#p099--contract-level-requirement-audit-r084).

### M32-003

[Pinned master lines 1307–1307](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1307-L1307) · Formal Correctness.

Scoped file decisions: [`tests/integration/transaction_atomicity.rs`](../../tests/integration/transaction_atomicity.contract.md#p099--contract-level-requirement-audit-r084).

### M32-008

[Pinned master lines 1312–1312](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1312-L1312) · Formal Correctness.

Scoped file decisions: [`tests/integration/transaction_boundaries.rs`](../../tests/integration/transaction_boundaries.contract.md#p099--contract-level-requirement-audit-r084).

### M32-012

[Pinned master lines 1316–1316](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1316-L1316) · Formal Correctness.

Scoped file decisions: [`tests/compatibility/schema_versions.rs`](../../tests/compatibility/schema_versions.contract.md#p099--contract-level-requirement-audit-r084).

### M32-013

[Pinned master lines 1317–1317](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1317-L1317) · Formal Correctness.

Scoped file decisions: [`tests/compatibility/storage_formats.rs`](../../tests/compatibility/storage_formats.contract.md#p099--contract-level-requirement-audit-r084).

### M33-001

[Pinned master lines 1325–1325](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1325-L1325) · Core Invariants.

Scoped file decisions: [`tests/integration/advanced_feature_contracts.rs`](../../tests/integration/advanced_feature_contracts.contract.md#p099--contract-level-requirement-audit-r084).

### M33-005

[Pinned master lines 1330–1330](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1330-L1330) · Core Invariants.

Scoped file decisions: [`tests/integration/numeric_roundtrip.rs`](../../tests/integration/numeric_roundtrip.contract.md#p099--contract-level-requirement-audit-r084).

### M33-009

[Pinned master lines 1334–1334](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1334-L1334) · Core Invariants.

Scoped file decisions: [`tests/integration/resource_isolation.rs`](../../tests/integration/resource_isolation.contract.md#p099--contract-level-requirement-audit-r084).

### M34-001

[Pinned master lines 1344–1344](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1344-L1344) · Workspace Design.

Scoped file decisions: [`tests/integration/composition_profiles.rs`](../../tests/integration/composition_profiles.contract.md#p099--contract-level-requirement-audit-r084).

### M34-004

[Pinned master lines 1350–1350](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1350-L1350) · Workspace Design.

Scoped file decisions: [`tests/integration/advanced_feature_contracts.rs`](../../tests/integration/advanced_feature_contracts.contract.md#p099--contract-level-requirement-audit-r084).

### M34-005

[Pinned master lines 1352–1352](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1352-L1352) · Workspace Design.

Scoped file decisions: [`tests/integration/composition_profiles.rs`](../../tests/integration/composition_profiles.contract.md#p099--contract-level-requirement-audit-r084).

### M34-006

[Pinned master lines 1353–1353](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1353-L1353) · Workspace Design.

Scoped file decisions: [`tests/integration/composition_profiles.rs`](../../tests/integration/composition_profiles.contract.md#p099--contract-level-requirement-audit-r084).

### M34-009

[Pinned master lines 1356–1356](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1356-L1356) · Workspace Design.

Scoped file decisions: [`tests/integration/portability.rs`](../../tests/integration/portability.contract.md#p099--contract-level-requirement-audit-r084).

### M34-010

[Pinned master lines 1357–1357](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1357-L1357) · Workspace Design.

Scoped file decisions: [`tests/integration/composition_profiles.rs`](../../tests/integration/composition_profiles.contract.md#p099--contract-level-requirement-audit-r084).

### M35-001

[Pinned master lines 1361–2347](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1361-L2347) · Definitive Proposed Repository Structure.

Scoped file decisions: [`tests/integration/database_lifecycle.rs`](../../tests/integration/database_lifecycle.contract.md#p099--contract-level-requirement-audit-r084).

### M36-002

[Pinned master lines 2353–2353](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2353-L2353) · Directory Ownership Rules.

Scoped file decisions: [`tests/integration/composition_profiles.rs`](../../tests/integration/composition_profiles.contract.md#p099--contract-level-requirement-audit-r084).

### M36-007

[Pinned master lines 2359–2359](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2359-L2359) · Directory Ownership Rules.

Scoped file decisions: [`tests/integration/model_interoperability.rs`](../../tests/integration/model_interoperability.contract.md#p099--contract-level-requirement-audit-r084).

### M36-008

[Pinned master lines 2360–2360](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2360-L2360) · Directory Ownership Rules.

Scoped file decisions: [`tests/integration/numeric_extended_profiles.rs`](../../tests/integration/numeric_extended_profiles.contract.md#p099--contract-level-requirement-audit-r084).

### M36-009

[Pinned master lines 2361–2361](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2361-L2361) · Directory Ownership Rules.

Scoped file decisions: [`fuzz/fuzz_targets/encoding_decode.rs`](../../fuzz/fuzz_targets/encoding_decode.contract.md#p099--contract-level-requirement-audit-r084).

### M36-011

[Pinned master lines 2363–2363](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2363-L2363) · Directory Ownership Rules.

Scoped file decisions: [`tests/compatibility/schema_versions.rs`](../../tests/compatibility/schema_versions.contract.md#p099--contract-level-requirement-audit-r084).

### M36-012

[Pinned master lines 2364–2364](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2364-L2364) · Directory Ownership Rules.

Scoped file decisions: [`tests/integration/model_interoperability.rs`](../../tests/integration/model_interoperability.contract.md#p099--contract-level-requirement-audit-r084).

### M36-015

[Pinned master lines 2367–2367](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2367-L2367) · Directory Ownership Rules.

Scoped file decisions: [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#p099--contract-level-requirement-audit-r084).

### M36-016

[Pinned master lines 2368–2368](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2368-L2368) · Directory Ownership Rules.

Scoped file decisions: [`tests/integration/isolation.rs`](../../tests/integration/isolation.contract.md#p099--contract-level-requirement-audit-r084).

### M36-018

[Pinned master lines 2370–2370](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2370-L2370) · Directory Ownership Rules.

Scoped file decisions: [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#p099--contract-level-requirement-audit-r084).

### M36-020

[Pinned master lines 2372–2372](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2372-L2372) · Directory Ownership Rules.

Scoped file decisions: [`tests/fault/online_index_cutover.rs`](../../tests/fault/online_index_cutover.contract.md#p099--contract-level-requirement-audit-r084).

### M36-025

[Pinned master lines 2377–2377](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2377-L2377) · Directory Ownership Rules.

Scoped file decisions: [`tests/integration/hardware_recovery.rs`](../../tests/integration/hardware_recovery.contract.md#p099--contract-level-requirement-audit-r084).

### M36-026

[Pinned master lines 2378–2378](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2378-L2378) · Directory Ownership Rules.

Scoped file decisions: [`tests/integration/operational_interfaces.rs`](../../tests/integration/operational_interfaces.contract.md#p099--contract-level-requirement-audit-r084).

### M37-003

[Pinned master lines 2391–2391](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2391-L2391) · Dependency Direction.

Scoped file decisions: [`tests/integration/composition_profiles.rs`](../../tests/integration/composition_profiles.contract.md#p099--contract-level-requirement-audit-r084).

### M37-004

[Pinned master lines 2393–2429](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2393-L2429) · Dependency Direction.

Scoped file decisions: [`tests/integration/composition_profiles.rs`](../../tests/integration/composition_profiles.contract.md#p099--contract-level-requirement-audit-r084).

### M38-002

[Pinned master lines 2439–2439](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2439-L2439) · Authority Rules.

Scoped file decisions: [`tests/integration/numeric_extended_profiles.rs`](../../tests/integration/numeric_extended_profiles.contract.md#p099--contract-level-requirement-audit-r084).

### M38-010

[Pinned master lines 2447–2447](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2447-L2447) · Authority Rules.

Scoped file decisions: [`tests/integration/isolation.rs`](../../tests/integration/isolation.contract.md#p099--contract-level-requirement-audit-r084).

### M38-011

[Pinned master lines 2448–2448](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2448-L2448) · Authority Rules.

Scoped file decisions: [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#p099--contract-level-requirement-audit-r084).

### M38-012

[Pinned master lines 2449–2449](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2449-L2449) · Authority Rules.

Scoped file decisions: [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#p099--contract-level-requirement-audit-r084).

### M39-005

[Pinned master lines 2472–2472](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2472-L2472) · Development Phases.

Scoped file decisions: [`tests/integration/database_lifecycle.rs`](../../tests/integration/database_lifecycle.contract.md#p099--contract-level-requirement-audit-r084).

### M39-006

[Pinned master lines 2473–2473](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2473-L2473) · Development Phases.

Scoped file decisions: [`tests/security/defensive_assurance.rs`](../../tests/security/defensive_assurance.contract.md#p099--contract-level-requirement-audit-r084).

### M39-007

[Pinned master lines 2474–2474](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2474-L2474) · Development Phases.

Scoped file decisions: [`tests/integration/advanced_feature_contracts.rs`](../../tests/integration/advanced_feature_contracts.contract.md#p099--contract-level-requirement-audit-r084).

### M39-008

[Pinned master lines 2475–2475](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2475-L2475) · Development Phases.

Scoped file decisions: [`tests/integration/database_lifecycle.rs`](../../tests/integration/database_lifecycle.contract.md#p099--contract-level-requirement-audit-r084).

### M39-009

[Pinned master lines 2476–2476](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2476-L2476) · Development Phases.

Scoped file decisions: [`tests/integration/database_lifecycle.rs`](../../tests/integration/database_lifecycle.contract.md#p099--contract-level-requirement-audit-r084).

### M39-010

[Pinned master lines 2477–2477](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2477-L2477) · Development Phases.

Scoped file decisions: [`tests/integration/composition_profiles.rs`](../../tests/integration/composition_profiles.contract.md#p099--contract-level-requirement-audit-r084).

### M39-011

[Pinned master lines 2478–2478](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2478-L2478) · Development Phases.

Scoped file decisions: [`tests/integration/numeric_extended_profiles.rs`](../../tests/integration/numeric_extended_profiles.contract.md#p099--contract-level-requirement-audit-r084).

### M39-012

[Pinned master lines 2479–2479](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2479-L2479) · Development Phases.

Scoped file decisions: [`fuzz/fuzz_targets/encoding_decode.rs`](../../fuzz/fuzz_targets/encoding_decode.contract.md#p099--contract-level-requirement-audit-r084).

### M39-013

[Pinned master lines 2480–2480](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2480-L2480) · Development Phases.

Scoped file decisions: [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#p099--contract-level-requirement-audit-r084).

### M39-014

[Pinned master lines 2481–2481](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2481-L2481) · Development Phases.

Scoped file decisions: [`tests/integration/isolation.rs`](../../tests/integration/isolation.contract.md#p099--contract-level-requirement-audit-r084).

### M39-015

[Pinned master lines 2482–2482](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2482-L2482) · Development Phases.

Scoped file decisions: [`tests/security/defensive_assurance.rs`](../../tests/security/defensive_assurance.contract.md#p099--contract-level-requirement-audit-r084).

### M39-016

[Pinned master lines 2483–2483](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2483-L2483) · Development Phases.

Scoped file decisions: [`tests/integration/distributed_consistency.rs`](../../tests/integration/distributed_consistency.contract.md#p099--contract-level-requirement-audit-r084).

### M39-017

[Pinned master lines 2484–2484](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2484-L2484) · Development Phases.

Scoped file decisions: [`tests/integration/typed_language_effects.rs`](../../tests/integration/typed_language_effects.contract.md#p099--contract-level-requirement-audit-r084).

### M39-022

[Pinned master lines 2491–2491](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2491-L2491) · Development Phases.

Scoped file decisions: [`tests/integration/numeric_roundtrip.rs`](../../tests/integration/numeric_roundtrip.contract.md#p099--contract-level-requirement-audit-r084).

### M39-031

[Pinned master lines 2505–2505](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2505-L2505) · Development Phases.

Scoped file decisions: [`tests/integration/database_lifecycle.rs`](../../tests/integration/database_lifecycle.contract.md#p099--contract-level-requirement-audit-r084).

### M39-032

[Pinned master lines 2507–2507](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2507-L2507) · Development Phases.

Scoped file decisions: [`tests/integration/database_lifecycle.rs`](../../tests/integration/database_lifecycle.contract.md#p099--contract-level-requirement-audit-r084).

### M39-037

[Pinned master lines 2512–2512](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2512-L2512) · Development Phases.

Scoped file decisions: [`tests/integration/database_lifecycle.rs`](../../tests/integration/database_lifecycle.contract.md#p099--contract-level-requirement-audit-r084).

### M39-104

[Pinned master lines 2597–2597](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2597-L2597) · Development Phases.

Scoped file decisions: [`crates/samueldb-transaction/src/rollback.rs`](../../crates/samueldb-transaction/src/rollback.contract.md#p099--contract-level-requirement-audit-r084).

### M39-105

[Pinned master lines 2598–2598](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2598-L2598) · Development Phases.

Scoped file decisions: [`crates/samueldb-transaction/src/isolation.rs`](../../crates/samueldb-transaction/src/isolation.contract.md#p099--contract-level-requirement-audit-r084).

### M39-106

[Pinned master lines 2599–2599](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2599-L2599) · Development Phases.

Scoped file decisions: [`crates/samueldb-transaction/src/deadlock.rs`](../../crates/samueldb-transaction/src/deadlock.contract.md#p099--contract-level-requirement-audit-r084).

### M39-112

[Pinned master lines 2607–2607](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2607-L2607) · Development Phases.

Scoped file decisions: [`crates/samueldb-transaction/src/isolation.rs`](../../crates/samueldb-transaction/src/isolation.contract.md#p099--contract-level-requirement-audit-r084).

### M39-113

[Pinned master lines 2608–2608](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2608-L2608) · Development Phases.

Scoped file decisions: [`tests/fault/serializable_predicate_fences.rs`](../../tests/fault/serializable_predicate_fences.contract.md#p099--contract-level-requirement-audit-r084).

### M39-119

[Pinned master lines 2618–2618](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2618-L2618) · Development Phases.

Scoped file decisions: [`crates/samueldb-catalog/src/catalog.rs`](../../crates/samueldb-catalog/src/catalog.contract.md#p099--contract-level-requirement-audit-r084).

### M39-120

[Pinned master lines 2619–2619](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2619-L2619) · Development Phases.

Scoped file decisions: [`crates/samueldb-catalog/src/namespace.rs`](../../crates/samueldb-catalog/src/namespace.contract.md#p099--contract-level-requirement-audit-r084).

### M39-121

[Pinned master lines 2620–2620](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2620-L2620) · Development Phases.

Scoped file decisions: [`crates/samueldb-catalog/src/metadata.rs`](../../crates/samueldb-catalog/src/metadata.contract.md#p099--contract-level-requirement-audit-r084).

### M39-122

[Pinned master lines 2621–2621](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2621-L2621) · Development Phases.

Scoped file decisions: [`crates/samueldb-schema/src/schema.rs`](../../crates/samueldb-schema/src/schema.contract.md#p099--contract-level-requirement-audit-r084).

### M39-123

[Pinned master lines 2622–2622](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2622-L2622) · Development Phases.

Scoped file decisions: [`crates/samueldb-schema/src/schema_version.rs`](../../crates/samueldb-schema/src/schema_version.contract.md#p099--contract-level-requirement-audit-r084).

### M39-125

[Pinned master lines 2624–2624](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2624-L2624) · Development Phases.

Scoped file decisions: [`crates/samueldb-query/src/language/sql/validation.rs`](../../crates/samueldb-query/src/language/sql/validation.contract.md#p099--contract-level-requirement-audit-r084).

### M39-132

[Pinned master lines 2631–2631](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2631-L2631) · Development Phases.

Scoped file decisions: [`crates/languages/samueldb-language-api/src/surface/spatial.rs`](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-query/src/execution/spatial_filter.rs`](../../crates/samueldb-query/src/execution/spatial_filter.contract.md#p099--contract-level-requirement-audit-r084).

### M39-139

[Pinned master lines 2640–2640](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2640-L2640) · Development Phases.

Scoped file decisions: [`crates/samueldb-schema/src/validation.rs`](../../crates/samueldb-schema/src/validation.contract.md#p099--contract-level-requirement-audit-r084).

### M39-196

[Pinned master lines 2715–2715](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2715-L2715) · Development Phases.

Scoped file decisions: [`tests/fault/protected_storage.rs`](../../tests/fault/protected_storage.contract.md#p099--contract-level-requirement-audit-r084).

### M39-228

[Pinned master lines 2757–2757](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2757-L2757) · Development Phases.

Scoped file decisions: [`crates/samueldb-query/src/execution/incremental_view.rs`](../../crates/samueldb-query/src/execution/incremental_view.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-query/src/optimizer/plan_selection.rs`](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#p099--contract-level-requirement-audit-r084).

### M39-239

[Pinned master lines 2774–2774](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2774-L2774) · Development Phases.

Scoped file decisions: [`tests/compatibility/driver_protocol.rs`](../../tests/compatibility/driver_protocol.contract.md#p099--contract-level-requirement-audit-r084).

### M39-240

[Pinned master lines 2775–2775](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2775-L2775) · Development Phases.

Scoped file decisions: [`tests/compatibility/driver_protocol.rs`](../../tests/compatibility/driver_protocol.contract.md#p099--contract-level-requirement-audit-r084).

### M39-241

[Pinned master lines 2776–2776](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2776-L2776) · Development Phases.

Scoped file decisions: [`tests/compatibility/driver_protocol.rs`](../../tests/compatibility/driver_protocol.contract.md#p099--contract-level-requirement-audit-r084).

### M39-242

[Pinned master lines 2777–2777](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2777-L2777) · Development Phases.

Scoped file decisions: [`tests/compatibility/driver_protocol.rs`](../../tests/compatibility/driver_protocol.contract.md#p099--contract-level-requirement-audit-r084).

### M39-243

[Pinned master lines 2778–2778](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2778-L2778) · Development Phases.

Scoped file decisions: [`tests/integration/operational_interfaces.rs`](../../tests/integration/operational_interfaces.contract.md#p099--contract-level-requirement-audit-r084).

### M39-244

[Pinned master lines 2779–2779](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2779-L2779) · Development Phases.

Scoped file decisions: [`tests/integration/operational_interfaces.rs`](../../tests/integration/operational_interfaces.contract.md#p099--contract-level-requirement-audit-r084).

### M39-245

[Pinned master lines 2780–2780](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2780-L2780) · Development Phases.

Scoped file decisions: [`tests/compatibility/extension_versions.rs`](../../tests/compatibility/extension_versions.contract.md#p099--contract-level-requirement-audit-r084).

### M39-246

[Pinned master lines 2781–2781](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2781-L2781) · Development Phases.

Scoped file decisions: [`tests/integration/archive_format_parity.rs`](../../tests/integration/archive_format_parity.contract.md#p099--contract-level-requirement-audit-r084).

### M39-247

[Pinned master lines 2782–2782](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2782-L2782) · Development Phases.

Scoped file decisions: [`tests/integration/database_lifecycle.rs`](../../tests/integration/database_lifecycle.contract.md#p099--contract-level-requirement-audit-r084).

### M39-248

[Pinned master lines 2783–2783](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2783-L2783) · Development Phases.

Scoped file decisions: [`tests/integration/portability.rs`](../../tests/integration/portability.contract.md#p099--contract-level-requirement-audit-r084).

### M39-250

[Pinned master lines 2787–2787](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2787-L2787) · Development Phases.

Scoped file decisions: [`tests/compatibility/driver_protocol.rs`](../../tests/compatibility/driver_protocol.contract.md#p099--contract-level-requirement-audit-r084).

### M39-251

[Pinned master lines 2788–2788](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2788-L2788) · Development Phases.

Scoped file decisions: [`tests/compatibility/driver_protocol.rs`](../../tests/compatibility/driver_protocol.contract.md#p099--contract-level-requirement-audit-r084).

### M39-252

[Pinned master lines 2789–2789](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2789-L2789) · Development Phases.

Scoped file decisions: [`tests/security/defensive_assurance.rs`](../../tests/security/defensive_assurance.contract.md#p099--contract-level-requirement-audit-r084).

### M39-253

[Pinned master lines 2790–2790](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2790-L2790) · Development Phases.

Scoped file decisions: [`tests/compatibility/extension_versions.rs`](../../tests/compatibility/extension_versions.contract.md#p099--contract-level-requirement-audit-r084).

### M39-254

[Pinned master lines 2791–2791](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2791-L2791) · Development Phases.

Scoped file decisions: [`tests/integration/operational_interfaces.rs`](../../tests/integration/operational_interfaces.contract.md#p099--contract-level-requirement-audit-r084).

### M39-255

[Pinned master lines 2792–2792](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2792-L2792) · Development Phases.

Scoped file decisions: [`tests/integration/operational_interfaces.rs`](../../tests/integration/operational_interfaces.contract.md#p099--contract-level-requirement-audit-r084).

### M39-256

[Pinned master lines 2793–2793](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2793-L2793) · Development Phases.

Scoped file decisions: [`tests/integration/portability.rs`](../../tests/integration/portability.contract.md#p099--contract-level-requirement-audit-r084).

### M40-001

[Pinned master lines 2801–2801](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2801-L2801) · Numerical Testing.

Scoped file decisions: [`tests/integration/numeric_roundtrip.rs`](../../tests/integration/numeric_roundtrip.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/rounded_symbolic_and_ad.rs`](../../tests/integration/rounded_symbolic_and_ad.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/scientific_descriptors.rs`](../../tests/integration/scientific_descriptors.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/temporal_and_spatial_profiles.rs`](../../tests/integration/temporal_and_spatial_profiles.contract.md#p099--contract-level-requirement-audit-r084).

### M47-001

[Pinned master lines 2919–2919](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2919-L2919) · Rust Engineering Standards.

Scoped file decisions: [`crates/samueldb-testkit/src/safe_rust_gate.rs`](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#p099--contract-level-requirement-audit-r084).

### M47-002

[Pinned master lines 2921–2921](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2921-L2921) · Rust Engineering Standards.

Scoped file decisions: [`crates/samueldb-testkit/src/safe_rust_gate.rs`](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#p099--contract-level-requirement-audit-r084).

### M47-003

[Pinned master lines 2922–2922](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2922-L2922) · Rust Engineering Standards.

Scoped file decisions: [`crates/samueldb-testkit/src/safe_rust_gate.rs`](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#p099--contract-level-requirement-audit-r084).

### M48-001

[Pinned master lines 2932–2940](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2932-L2940) · Required Commands.

Scoped file decisions: [`crates/samueldb-testkit/src/contract_lint.rs`](../../crates/samueldb-testkit/src/contract_lint.contract.md#p099--contract-level-requirement-audit-r084).

### M48-002

[Pinned master lines 2942–2942](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2942-L2942) · Required Commands.

Scoped file decisions: [`crates/samueldb-testkit/src/lib.rs`](../../crates/samueldb-testkit/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M48-003

[Pinned master lines 2944–2952](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2944-L2952) · Required Commands.

Scoped file decisions: [`crates/samueldb-testkit/src/lib.rs`](../../crates/samueldb-testkit/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M49-001

[Pinned master lines 2958–2958](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2958-L2958) · Continuous Integration.

Scoped file decisions: [`crates/samueldb-testkit/src/contract_lint.rs`](../../crates/samueldb-testkit/src/contract_lint.contract.md#p099--contract-level-requirement-audit-r084).

### M49-003

[Pinned master lines 2961–2961](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2961-L2961) · Continuous Integration.

Scoped file decisions: [`crates/samueldb-testkit/src/safe_rust_gate.rs`](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#p099--contract-level-requirement-audit-r084).

### M51-001

[Pinned master lines 3004–3004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3004-L3004) · Long-Term Compatibility.

Scoped file decisions: [`crates/samueldb-testkit/src/storage.rs`](../../crates/samueldb-testkit/src/storage.contract.md#p099--contract-level-requirement-audit-r084).

### M51-002

[Pinned master lines 3006–3006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3006-L3006) · Long-Term Compatibility.

Scoped file decisions: [`crates/samueldb-testkit/src/storage.rs`](../../crates/samueldb-testkit/src/storage.contract.md#p099--contract-level-requirement-audit-r084).

### M51-007

[Pinned master lines 3011–3011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3011-L3011) · Long-Term Compatibility.

Scoped file decisions: [`crates/samueldb-extension-api/src/version.rs`](../../crates/samueldb-extension-api/src/version.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-testkit/src/fixtures.rs`](../../crates/samueldb-testkit/src/fixtures.contract.md#p099--contract-level-requirement-audit-r084).

### M51-009

[Pinned master lines 3014–3014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3014-L3014) · Long-Term Compatibility.

Scoped file decisions: [`crates/samueldb-config/src/reload.rs`](../../crates/samueldb-config/src/reload.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-testkit/src/fixtures.rs`](../../crates/samueldb-testkit/src/fixtures.contract.md#p099--contract-level-requirement-audit-r084).

### M52-001

[Pinned master lines 3018–3018](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3018-L3018) · Supply-Chain Security.

Scoped file decisions: [`crates/samueldb-testkit/src/lib.rs`](../../crates/samueldb-testkit/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M53-003

[Pinned master lines 3039–3039](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3039-L3039) · Vimbai as the First Major Consumer.

Scoped file decisions: [`crates/samueldb-server/src/admission.rs`](../../crates/samueldb-server/src/admission.contract.md#p099--contract-level-requirement-audit-r084), [`sdks/rust/src/lib.rs`](../../sdks/rust/src/lib.contract.md#p099--contract-level-requirement-audit-r084), [`tests/integration/sdk_compatibility.rs`](../../tests/integration/sdk_compatibility.contract.md#p099--contract-level-requirement-audit-r084).

### M53-004

[Pinned master lines 3041–3041](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3041-L3041) · Vimbai as the First Major Consumer.

Scoped file decisions: [`crates/samueldb-client/src/client.rs`](../../crates/samueldb-client/src/client.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-testkit/src/database.rs`](../../crates/samueldb-testkit/src/database.contract.md#p099--contract-level-requirement-audit-r084), [`sdks/rust/src/lib.rs`](../../sdks/rust/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M53-005

[Pinned master lines 3042–3042](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3042-L3042) · Vimbai as the First Major Consumer.

Scoped file decisions: [`crates/samueldb-testkit/src/database.rs`](../../crates/samueldb-testkit/src/database.contract.md#p099--contract-level-requirement-audit-r084), [`sdks/rust/src/lib.rs`](../../sdks/rust/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M53-007

[Pinned master lines 3044–3044](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3044-L3044) · Vimbai as the First Major Consumer.

Scoped file decisions: [`crates/samueldb-client/src/client.rs`](../../crates/samueldb-client/src/client.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-testkit/src/transactions.rs`](../../crates/samueldb-testkit/src/transactions.contract.md#p099--contract-level-requirement-audit-r084).

### M53-009

[Pinned master lines 3046–3046](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3046-L3046) · Vimbai as the First Major Consumer.

Scoped file decisions: [`crates/samueldb-client/src/transaction.rs`](../../crates/samueldb-client/src/transaction.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-testkit/src/transactions.rs`](../../crates/samueldb-testkit/src/transactions.contract.md#p099--contract-level-requirement-audit-r084).

### M53-010

[Pinned master lines 3047–3047](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3047-L3047) · Vimbai as the First Major Consumer.

Scoped file decisions: [`crates/samueldb-cli/src/commands/status.rs`](../../crates/samueldb-cli/src/commands/status.contract.md#p099--contract-level-requirement-audit-r084).

### M53-011

[Pinned master lines 3048–3048](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3048-L3048) · Vimbai as the First Major Consumer.

Scoped file decisions: [`crates/samueldb-server/src/request.rs`](../../crates/samueldb-server/src/request.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-testkit/src/database.rs`](../../crates/samueldb-testkit/src/database.contract.md#p099--contract-level-requirement-audit-r084).

### M53-016

[Pinned master lines 3055–3055](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3055-L3055) · Vimbai as the First Major Consumer.

Scoped file decisions: [`apps/samueldb-admin/src/workflow_runner.rs`](../../apps/samueldb-admin/src/workflow_runner.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-server/src/admission.rs`](../../crates/samueldb-server/src/admission.contract.md#p099--contract-level-requirement-audit-r084).

### M53-020

[Pinned master lines 3060–3060](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3060-L3060) · Vimbai as the First Major Consumer.

Scoped file decisions: [`apps/samueldb-admin/src/workflow_runner.rs`](../../apps/samueldb-admin/src/workflow_runner.contract.md#p099--contract-level-requirement-audit-r084).

### M56-003

[Pinned master lines 3109–3109](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3109-L3109) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M56-004

[Pinned master lines 3110–3110](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3110-L3110) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M56-005

[Pinned master lines 3111–3111](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3111-L3111) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-composition/src/lib.rs`](../../crates/samueldb-composition/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M56-007

[Pinned master lines 3113–3113](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3113-L3113) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M56-008

[Pinned master lines 3114–3114](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3114-L3114) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-numeric/src/lib.rs`](../../crates/samueldb-numeric/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M56-009

[Pinned master lines 3115–3115](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3115-L3115) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-core/src/database_descriptor.rs`](../../crates/samueldb-core/src/database_descriptor.contract.md#p099--contract-level-requirement-audit-r084).

### M56-010

[Pinned master lines 3116–3116](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3116-L3116) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-core/src/database_builder.rs`](../../crates/samueldb-core/src/database_builder.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-core/src/database_descriptor.rs`](../../crates/samueldb-core/src/database_descriptor.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-resource/src/accounting.rs`](../../crates/samueldb-resource/src/accounting.contract.md#p099--contract-level-requirement-audit-r084).

### M56-011

[Pinned master lines 3117–3117](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3117-L3117) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-composition/src/lib.rs`](../../crates/samueldb-composition/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M56-012

[Pinned master lines 3118–3118](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3118-L3118) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-storage-native/src/lib.rs`](../../crates/samueldb-storage-native/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M56-013

[Pinned master lines 3119–3119](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3119-L3119) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md#p099--contract-level-requirement-audit-r084).

### M56-014

[Pinned master lines 3120–3120](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3120-L3120) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-transaction/src/lib.rs`](../../crates/samueldb-transaction/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M56-015

[Pinned master lines 3121–3121](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3121-L3121) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-query/src/lib.rs`](../../crates/samueldb-query/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M56-016

[Pinned master lines 3122–3122](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3122-L3122) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-index-api/src/index_provider.rs`](../../crates/samueldb-index-api/src/index_provider.contract.md#p099--contract-level-requirement-audit-r084).

### M56-017

[Pinned master lines 3123–3123](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3123-L3123) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-adaptive/src/controllers.rs`](../../crates/samueldb-adaptive/src/controllers.contract.md#p099--contract-level-requirement-audit-r084).

### M56-018

[Pinned master lines 3124–3124](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3124-L3124) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-distributed/src/coordinator.rs`](../../crates/samueldb-distributed/src/coordinator.contract.md#p099--contract-level-requirement-audit-r084).

### M56-019

[Pinned master lines 3125–3125](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3125-L3125) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-governance/src/evidence_scope.rs`](../../crates/samueldb-governance/src/evidence_scope.contract.md#p099--contract-level-requirement-audit-r084).

### M56-020

[Pinned master lines 3126–3126](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3126-L3126) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-storage-native/src/lib.rs`](../../crates/samueldb-storage-native/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M56-021

[Pinned master lines 3127–3127](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3127-L3127) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-composition/src/ports/provider_set.rs`](../../crates/samueldb-composition/src/ports/provider_set.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-registry/src/registration.rs`](../../crates/samueldb-registry/src/registration.contract.md#p099--contract-level-requirement-audit-r084).

### M56-022

[Pinned master lines 3128–3128](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3128-L3128) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-composition/src/profile/negotiation.rs`](../../crates/samueldb-composition/src/profile/negotiation.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-core/src/capability.rs`](../../crates/samueldb-core/src/capability.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-platform/src/provider.rs`](../../crates/samueldb-platform/src/provider.contract.md#p099--contract-level-requirement-audit-r084).

### M56-023

[Pinned master lines 3129–3129](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3129-L3129) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-registry/src/compatibility.rs`](../../crates/samueldb-registry/src/compatibility.contract.md#p099--contract-level-requirement-audit-r084).

### M56-024

[Pinned master lines 3130–3130](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3130-L3130) · Decisions to Adopt.

Scoped file decisions: [`crates/samueldb-composition/src/builder.rs`](../../crates/samueldb-composition/src/builder.contract.md#p099--contract-level-requirement-audit-r084).

### M57-003

[Pinned master lines 3136–3136](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3136-L3136) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#p099--contract-level-requirement-audit-r084).

### M57-005

[Pinned master lines 3138–3138](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3138-L3138) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-index-api/src/index_provider.rs`](../../crates/samueldb-index-api/src/index_provider.contract.md#p099--contract-level-requirement-audit-r084).

### M57-006

[Pinned master lines 3139–3139](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3139-L3139) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-core/src/context.rs`](../../crates/samueldb-core/src/context.contract.md#p099--contract-level-requirement-audit-r084).

### M57-007

[Pinned master lines 3140–3140](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3140-L3140) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M57-015

[Pinned master lines 3148–3148](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3148-L3148) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-composition/src/readiness.rs`](../../crates/samueldb-composition/src/readiness.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-core/src/lifecycle.rs`](../../crates/samueldb-core/src/lifecycle.contract.md#p099--contract-level-requirement-audit-r084).

### M57-016

[Pinned master lines 3154–3154](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3154-L3154) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-governance/src/lineage.rs`](../../crates/samueldb-governance/src/lineage.contract.md#p099--contract-level-requirement-audit-r084).

### M57-018

[Pinned master lines 3158–3158](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3158-L3158) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-composition/src/lib.rs`](../../crates/samueldb-composition/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M57-019

[Pinned master lines 3159–3159](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3159-L3159) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-numeric/src/lib.rs`](../../crates/samueldb-numeric/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M57-021

[Pinned master lines 3161–3161](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3161-L3161) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-storage-native/src/lib.rs`](../../crates/samueldb-storage-native/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M57-022

[Pinned master lines 3162–3162](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3162-L3162) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-transaction/src/lib.rs`](../../crates/samueldb-transaction/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M57-023

[Pinned master lines 3163–3163](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3163-L3163) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-index-api/src/index_provider.rs`](../../crates/samueldb-index-api/src/index_provider.contract.md#p099--contract-level-requirement-audit-r084).

### M57-024

[Pinned master lines 3164–3164](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3164-L3164) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-query/src/lib.rs`](../../crates/samueldb-query/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M57-027

[Pinned master lines 3167–3167](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3167-L3167) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-core/src/context.rs`](../../crates/samueldb-core/src/context.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-governance/src/evidence_scope.rs`](../../crates/samueldb-governance/src/evidence_scope.contract.md#p099--contract-level-requirement-audit-r084).

### M57-028

[Pinned master lines 3168–3168](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3168-L3168) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md#p099--contract-level-requirement-audit-r084).

### M57-029

[Pinned master lines 3169–3169](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3169-L3169) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-composition/src/profile/negotiation.rs`](../../crates/samueldb-composition/src/profile/negotiation.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-platform/src/capabilities.rs`](../../crates/samueldb-platform/src/capabilities.contract.md#p099--contract-level-requirement-audit-r084).

### M57-031

[Pinned master lines 3173–3173](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3173-L3173) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-core/src/capability.rs`](../../crates/samueldb-core/src/capability.contract.md#p099--contract-level-requirement-audit-r084).

### M57-032

[Pinned master lines 3175–3175](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3175-L3175) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-composition/src/builder.rs`](../../crates/samueldb-composition/src/builder.contract.md#p099--contract-level-requirement-audit-r084).

### M57-033

[Pinned master lines 3177–3177](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3177-L3177) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-composition/src/builder.rs`](../../crates/samueldb-composition/src/builder.contract.md#p099--contract-level-requirement-audit-r084).

### M57-035

[Pinned master lines 3179–3179](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3179-L3179) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-composition/src/builder.rs`](../../crates/samueldb-composition/src/builder.contract.md#p099--contract-level-requirement-audit-r084).

### M57-038

[Pinned master lines 3182–3182](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3182-L3182) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-catalog/src/catalog.rs`](../../crates/samueldb-catalog/src/catalog.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-composition/src/builder.rs`](../../crates/samueldb-composition/src/builder.contract.md#p099--contract-level-requirement-audit-r084).

### M57-041

[Pinned master lines 3185–3185](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3185-L3185) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-composition/src/builder.rs`](../../crates/samueldb-composition/src/builder.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-governance/src/retention.rs`](../../crates/samueldb-governance/src/retention.contract.md#p099--contract-level-requirement-audit-r084).

### M57-044

[Pinned master lines 3188–3188](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3188-L3188) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-composition/src/builder.rs`](../../crates/samueldb-composition/src/builder.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-composition/src/readiness.rs`](../../crates/samueldb-composition/src/readiness.contract.md#p099--contract-level-requirement-audit-r084).

### M57-046

[Pinned master lines 3192–3192](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3192-L3192) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#p099--contract-level-requirement-audit-r084).

### M57-048

[Pinned master lines 3196–3196](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3196-L3196) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-composition/src/lib.rs`](../../crates/samueldb-composition/src/lib.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#p099--contract-level-requirement-audit-r084), [`crates/samueldb-governance/src/lineage.rs`](../../crates/samueldb-governance/src/lineage.contract.md#p099--contract-level-requirement-audit-r084).

### M57-059

[Pinned master lines 3220–3220](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3220-L3220) · Non-Negotiable Rules.

Scoped file decisions: [`crates/samueldb-composition/src/builder.rs`](../../crates/samueldb-composition/src/builder.contract.md#p099--contract-level-requirement-audit-r084).

## Remaining pending source units

These source units were not promoted by this batch. They are context and intent, product metadata, or section introductions rather than executable file-level contracts. They remain pending for explicit disposition in the master review; this report does not remove them.

- [M00-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1-L1) · Preamble.
- [M00-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3-L3) · Preamble.
- [M00-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L9-L16) · Preamble.
- [M01-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L30-L30) · Executive Summary.
- [M02-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L53-L53) · Product Identity.
- [M02-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L55-L55) · Product Identity.
- [M02-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L57-L57) · Product Identity.
- [M02-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L59-L59) · Product Identity.
- [M02-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L61-L61) · Product Identity.
- [M03-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L65-L65) · Mission.
- [M05-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L84-L84) · Core Design Philosophy.
- [M05-043](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L150-L150) · Core Design Philosophy.
- [M56-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3106-L3106) · Decisions to Adopt.
- [M57-017](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3156-L3156) · Non-Negotiable Rules.
- [M57-045](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3190-L3190) · Non-Negotiable Rules.
- [M57-047](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3194-L3194) · Non-Negotiable Rules.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L1255: literal candidate | Review context |
| Does not own | L11: literal candidate | Review context |
| Requirements | L1: P099 · File contracts reconciled with master requirements | Review section |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L11: literal candidate | Review context |
| Data model | L105: literal candidate | Review context |
| Interfaces | L13: literal candidate | Review context |
| Behaviour | L591: literal candidate | Review context |
| Integration | L1657: literal candidate | Review context |
| Concurrency | L813: literal candidate | Review context |
| Scalability | L123: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L123: literal candidate | Review context |
| Security | L943: literal candidate | Review context |
| Errors | L357: literal candidate | Review context |
| Recovery | L849: literal candidate | Review context |
| Serialization | L759: literal candidate | Review context |
| Compatibility | L11: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L15: Source-linked decisions | Review section |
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
