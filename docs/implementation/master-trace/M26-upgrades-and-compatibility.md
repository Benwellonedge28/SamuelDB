---
document_id: "SDB-DOC-6700DFD467C916FE244D"
title: "§26: Upgrades and Compatibility"
document_type: "traceability-record"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-trace/M26-upgrades-and-compatibility"
contract_level: 5
design_path: "docs/implementation/master-trace/M26-upgrades-and-compatibility.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "trace to master"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F27","F53","F81","F82"]
prior_document_sha256: "c649e95617b21ad699e1ad1b27a1c384ed2af123810fafe82bb0b10bf6041d3a"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4469acd9cca4c7b3c0f4f48d8b437fe1018ef043b72e51a9bb925a6d27bf0e4c"
coverage_review: {"role":"traceability-record","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# §26: Upgrades and Compatibility

[Master audit index](../MASTER-DESIGN-TRACE.md) · [pinned master source](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1180-L1193). Source excerpts are shortened; read the linked original for exact wording. Coverage describes designs, not implementation or test evidence.

| Clause / original lines | Source clause excerpt | Disposition | Controlling design and rationale |
|---|---|---|---|
| [M26-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1180-L1180) | Support: | Cross-cutting | [Upgrades](../../operations/UPGRADES.md): Upgrades baseline separates wire, schema, node and storage qualification. |
| [M26-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1182-L1182) | - Database format versioning. | Existing | [Concrete physical and wire registries](../20-format-and-wire-registries.md): Storage formats declare version and parsing contracts. |
| [M26-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1183-L1183) | - Schema migrations. | Existing | [F27: Schema/import migration and Vimbai parity](../features/F27.md): Schema migration stages mappings and checks exact cutover parity. |
| [M26-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1184-L1184) | - Rolling upgrades. | Added | [M26: Rolling upgrade, version admission and rollback](../master-subdesigns/M26-rolling-upgrade-contract.md): Stepwise node replacement preserves qualified feature floor and quorum. |
| [M26-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1185-L1185) | - Compatibility checks. | Existing | [F82: Defensive assurance and foundational compatibility gates](../features/F82.md): Old/new compatibility evidence gates activation and release. |
| [M26-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1186-L1186) | - Upgrade validation. | Added | [M26: Rolling upgrade, version admission and rollback](../master-subdesigns/M26-rolling-upgrade-contract.md): Preflight mixed versions, keys and restore capacity before mutation. |
| [M26-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1187-L1187) | - Rollback planning. | Added | [M26: Rolling upgrade, version admission and rollback](../master-subdesigns/M26-rolling-upgrade-contract.md): Rollback plan requires mapping newer writes or explicit refusal. |
| [M26-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1188-L1188) | - Driver compatibility. | Existing | [F81: Ecosystem releases and deterministic documentation generation](../features/F81.md): Driver capabilities follow wire/version tests and documented profiles. |
| [M26-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1189-L1189) | - Extension compatibility. | Existing | [F53: Extension sandbox, provider registry and custom host](../features/F53.md): Manifest/ABI compatibility checked at approval and activation. |
| [M26-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1190-L1190) | - Cluster version compatibility. | Added | [M26: Rolling upgrade, version admission and rollback](../master-subdesigns/M26-rolling-upgrade-contract.md): Peer/voter compatibility matrix governs mixed-version operation. |
| [M26-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1191-L1191) | - Backup compatibility. | Added | [M26: Rolling upgrade, version admission and rollback](../master-subdesigns/M26-rolling-upgrade-contract.md): Backup reader, custody and tested restore must cover previous format. |
| [M26-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1193-L1193) | Every persistent format change must have a migration and recovery strategy. | Added | [M26: Rolling upgrade, version admission and rollback](../master-subdesigns/M26-rolling-upgrade-contract.md): Irreversible format activation requires fencing and proved migration/recovery. |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This traceability-record is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
