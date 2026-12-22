---
document_id: "SDB-DOC-B4C211160DF01D43A4E1"
title: "SamuelDB · Pinned master clause reconciliation, fourth depth wave"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four"
contract_level: 3
design_path: "docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "6b253501fe40e24419cebd04e89efff64347b38f3b4736936f727d60798d551c"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1f4fd35b55e57972a23e9b46b8e4203cc0e1fcaf00b1ef084e137f2ed33c72e4"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Pinned master clause reconciliation, fourth depth wave

**Revision 120 · design only.** 133 exact planned Rust companions gain a concrete normative decision tied to a distinct source clause. This crosswalk is anchored to the existing pinned master edition, not a new repository snapshot or the user's later design discussion. Together with [Revision 117](448-r117-pinned-master-clause-reconciliation.md) [Revision 118](449-r118-pinned-master-clause-reconciliation-round-two.md), and [Revision 119](450-r119-pinned-master-clause-reconciliation-round-three.md), this reconciliation pass now covers 550 distinct clause/companion pairs. Each touched ledger entry remains Reviewed-partial. All runtime checks are **NotRun**.

## Scope and use

Each entry names one source range, the exact owning or implementing file boundary, and the refinement. These decisions narrow an implementation choice about canonical representation, gating, execution order, evidence or ownership. They do not transfer authority to the recipient, grant a later profile implicitly, or certify every implication of the source clause. For older generic aspirations and later named profiles, the exact local profile and explicit supersession are controlling. A source section's product ambition is not itself a qualified behavior.

Treat this as additional evidence for P099, not acceptance for P100. The normalized source inventory still has 1,403 clauses: 1,334 **Reviewed-partial**, 16 **Pending**, 5 **Supersession**, and 48 **Deferred**. No entry was promoted, and no source byte, source range, historical classification or previous decision link was removed. See the [ledger](depth-audit/README.md), [failure-decision register](447-r116-complete-failure-decision-register.md), [build handoff index](443-r112-complete-build-handoffs-and-failure-decisions.md#all-active-file-build-handoffs), and [all-file evidence index](438-r107-complete-signoff-evidence-register.md#all-active-file-evidence-links). Scenario, sign-off, build handoff and failure coverage remain complete for all 669 active planned Rust paths.

## Important boundaries

- Hosted, embedded, multi-region and hardware-assisted behavior each require the named target's proofs. Resource admission, provider fitness, role eligibility and scope have independent owners.
- Input shape, type context, import custody and successful comparison are not the same as permission to commit an upgrade. A verified old format may be read without being rewritten.
- A refusal before effects and an unresolved acknowledgment after a handoff demand different retry decisions; do not let adapters guess a terminal outcome.

## Clause-to-contract register

## Transactions and distributed authority

### M05-024

[Pinned source lines 112–112](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L112-L112) · [`crates/samueldb-platform/src/memory_provider.rs`](../../crates/samueldb-platform/src/memory_provider.contract.md#master-clause-reconciliation-r120-m05-024) · **Reviewed-partial**.

### M05-028

[Pinned source lines 122–122](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L122-L122) · [`crates/samueldb-resource/src/backpressure.rs`](../../crates/samueldb-resource/src/backpressure.contract.md#master-clause-reconciliation-r120-m05-028) · **Reviewed-partial**.

### M05-039

[Pinned source lines 138–138](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L138-L138) · [`crates/samueldb-platform/src/platform.rs`](../../crates/samueldb-platform/src/platform.contract.md#master-clause-reconciliation-r120-m05-039) · **Reviewed-partial**.

### M18-003

[Pinned source lines 958–958](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L958-L958) · [`crates/samueldb-platform/src/provider.rs`](../../crates/samueldb-platform/src/provider.contract.md#master-clause-reconciliation-r120-m18-003) · **Reviewed-partial**.

### M18-006

[Pinned source lines 961–961](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L961-L961) · [`crates/samueldb-cluster/src/lib.rs`](../../crates/samueldb-cluster/src/lib.contract.md#master-clause-reconciliation-r120-m18-006) · **Reviewed-partial**.

### M37-002

[Pinned source lines 2389–2389](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2389-L2389) · [`crates/samueldb-core/src/prelude.rs`](../../crates/samueldb-core/src/prelude.contract.md#master-clause-reconciliation-r120-m37-002) · **Reviewed-partial**.

### M38-016

[Pinned source lines 2454–2454](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2454-L2454) · [`crates/samueldb-composition/src/ports/mod.rs`](../../crates/samueldb-composition/src/ports/mod.contract.md#master-clause-reconciliation-r120-m38-016) · **Reviewed-partial**.

### M39-037

[Pinned source lines 2512–2512](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2512-L2512) · [`crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md#master-clause-reconciliation-r120-m39-037) · **Reviewed-partial**.

### M39-039

[Pinned source lines 2514–2514](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2514-L2514) · [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#master-clause-reconciliation-r120-m39-039) · **Reviewed-partial**.

### M39-092

[Pinned source lines 2581–2581](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2581-L2581) · [`crates/samueldb-resource/src/lib.rs`](../../crates/samueldb-resource/src/lib.contract.md#master-clause-reconciliation-r120-m39-092) · **Reviewed-partial**.

### M39-202

[Pinned source lines 2725–2725](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2725-L2725) · [`crates/samueldb-replication/src/stream.rs`](../../crates/samueldb-replication/src/stream.contract.md#master-clause-reconciliation-r120-m39-202) · **Reviewed-partial**.

### M39-208

[Pinned source lines 2731–2731](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2731-L2731) · [`crates/samueldb-stream/src/lib.rs`](../../crates/samueldb-stream/src/lib.contract.md#master-clause-reconciliation-r120-m39-208) · **Reviewed-partial**.

### M56-010

[Pinned source lines 3116–3116](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3116-L3116) · [`crates/samueldb-resource/src/reservation.rs`](../../crates/samueldb-resource/src/reservation.contract.md#master-clause-reconciliation-r120-m56-010) · **Reviewed-partial**.

### M57-004

[Pinned source lines 3137–3137](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3137-L3137) · [`crates/samueldb-cdc/src/durable_checkpoint.rs`](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#master-clause-reconciliation-r120-m57-004) · **Reviewed-partial**.

### M57-008

[Pinned source lines 3141–3141](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3141-L3141) · [`crates/samueldb-core/src/capability.rs`](../../crates/samueldb-core/src/capability.contract.md#master-clause-reconciliation-r120-m57-008) · **Reviewed-partial**.

## Types, models and numeric meaning

### M08-001

[Pinned source lines 284–284](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L284-L284) · [`crates/samueldb-types/src/lib.rs`](../../crates/samueldb-types/src/lib.contract.md#master-clause-reconciliation-r120-m08-001) · **Reviewed-partial**.

### M08-013

[Pinned source lines 300–300](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L300-L300) · [`crates/samueldb-types/src/temporal_context.rs`](../../crates/samueldb-types/src/temporal_context.contract.md#master-clause-reconciliation-r120-m08-013) · **Reviewed-partial**.

### M08-028

[Pinned source lines 321–321](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L321-L321) · [`crates/samueldb-model/src/vector/vector.rs`](../../crates/samueldb-model/src/vector/vector.contract.md#master-clause-reconciliation-r120-m08-028) · **Reviewed-partial**.

### M08-029

[Pinned source lines 322–322](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L322-L322) · [`crates/samueldb-model/src/tensor/mod.rs`](../../crates/samueldb-model/src/tensor/mod.contract.md#master-clause-reconciliation-r120-m08-029) · **Reviewed-partial**.

### M08-032

[Pinned source lines 325–325](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L325-L325) · [`crates/samueldb-model/src/spatial/geometry.rs`](../../crates/samueldb-model/src/spatial/geometry.contract.md#master-clause-reconciliation-r120-m08-032) · **Reviewed-partial**.

### M08-047

[Pinned source lines 345–345](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L345-L345) · [`crates/samueldb-types/src/validation.rs`](../../crates/samueldb-types/src/validation.contract.md#master-clause-reconciliation-r120-m08-047) · **Reviewed-partial**.

### M09-007

[Pinned source lines 365–365](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L365-L365) · [`crates/samueldb-model/src/relational/constraint.rs`](../../crates/samueldb-model/src/relational/constraint.contract.md#master-clause-reconciliation-r120-m09-007) · **Reviewed-partial**.

### M09-014

[Pinned source lines 375–375](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L375-L375) · [`crates/samueldb-model/src/document/document.rs`](../../crates/samueldb-model/src/document/document.contract.md#master-clause-reconciliation-r120-m09-014) · **Reviewed-partial**.

### M09-021

[Pinned source lines 385–385](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L385-L385) · [`crates/samueldb-model/src/graph/node.rs`](../../crates/samueldb-model/src/graph/node.contract.md#master-clause-reconciliation-r120-m09-021) · **Reviewed-partial**.

### M09-051

[Pinned source lines 427–427](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L427-L427) · [`crates/samueldb-model/src/tensor/shape.rs`](../../crates/samueldb-model/src/tensor/shape.contract.md#master-clause-reconciliation-r120-m09-051) · **Reviewed-partial**.

### M09-062

[Pinned source lines 441–441](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L441-L441) · [`crates/samueldb-model/src/model_descriptor.rs`](../../crates/samueldb-model/src/model_descriptor.contract.md#master-clause-reconciliation-r120-m09-062) · **Reviewed-partial**.

### M09-067

[Pinned source lines 450–450](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L450-L450) · [`crates/samueldb-model/src/adapter.rs`](../../crates/samueldb-model/src/adapter.contract.md#master-clause-reconciliation-r120-m09-067) · **Reviewed-partial**.

### M09-068

[Pinned source lines 451–451](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L451-L451) · [`crates/samueldb-encoding/src/lib.rs`](../../crates/samueldb-encoding/src/lib.contract.md#master-clause-reconciliation-r120-m09-068) · **Reviewed-partial**.

### M10-002

[Pinned source lines 468–468](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L468-L468) · [`crates/samueldb-numeric/src/lib.rs`](../../crates/samueldb-numeric/src/lib.contract.md#master-clause-reconciliation-r120-m10-002) · **Reviewed-partial**.

### M10-004

[Pinned source lines 474–474](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L474-L474) · [`crates/samueldb-numeric/src/sign.rs`](../../crates/samueldb-numeric/src/sign.contract.md#master-clause-reconciliation-r120-m10-004) · **Reviewed-partial**.

### M10-058

[Pinned source lines 551–551](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L551-L551) · [`crates/samueldb-numeric/src/units.rs`](../../crates/samueldb-numeric/src/units.contract.md#master-clause-reconciliation-r120-m10-058) · **Reviewed-partial**.

### M10-060

[Pinned source lines 553–553](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L553-L553) · [`crates/samueldb-numeric/src/measurement_context.rs`](../../crates/samueldb-numeric/src/measurement_context.contract.md#master-clause-reconciliation-r120-m10-060) · **Reviewed-partial**.

### M11-008

[Pinned source lines 586–586](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L586-L586) · [`crates/samueldb-encoding/src/validation.rs`](../../crates/samueldb-encoding/src/validation.contract.md#master-clause-reconciliation-r120-m11-008) · **Reviewed-partial**.

### M11-013

[Pinned source lines 591–591](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L591-L591) · [`crates/samueldb-encoding/src/interchange.rs`](../../crates/samueldb-encoding/src/interchange.contract.md#master-clause-reconciliation-r120-m11-013) · **Reviewed-partial**.

### M11-016

[Pinned source lines 596–596](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L596-L596) · [`crates/samueldb-encoding/src/encoder.rs`](../../crates/samueldb-encoding/src/encoder.contract.md#master-clause-reconciliation-r120-m11-016) · **Reviewed-partial**.

### M31-004

[Pinned source lines 1283–1283](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1283-L1283) · [`crates/samueldb-model/src/embedding_space.rs`](../../crates/samueldb-model/src/embedding_space.contract.md#master-clause-reconciliation-r120-m31-004) · **Reviewed-partial**.

## Physical storage and recoverability

### M12-015

[Pinned source lines 629–629](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L629-L629) · [`crates/samueldb-storage-btree/src/engine.rs`](../../crates/samueldb-storage-btree/src/engine.contract.md#master-clause-reconciliation-r120-m12-015) · **Reviewed-partial**.

### M12-032

[Pinned source lines 649–649](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L649-L649) · [`crates/samueldb-recovery/src/protected_authority.rs`](../../crates/samueldb-recovery/src/protected_authority.contract.md#master-clause-reconciliation-r120-m12-032) · **Reviewed-partial**.

### M12-038

[Pinned source lines 659–659](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L659-L659) · [`crates/samueldb-storage-columnar/src/column.rs`](../../crates/samueldb-storage-columnar/src/column.contract.md#master-clause-reconciliation-r120-m12-038) · **Reviewed-partial**.

### M12-039

[Pinned source lines 660–660](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L660-L660) · [`crates/samueldb-storage-columnar/src/chunk.rs`](../../crates/samueldb-storage-columnar/src/chunk.contract.md#master-clause-reconciliation-r120-m12-039) · **Reviewed-partial**.

### M12-041

[Pinned source lines 662–662](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L662-L662) · [`crates/samueldb-storage-lsm/src/bloom.rs`](../../crates/samueldb-storage-lsm/src/bloom.contract.md#master-clause-reconciliation-r120-m12-041) · **Reviewed-partial**.

### M13-011

[Pinned source lines 684–684](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L684-L684) · [`crates/samueldb-archive-format/src/ap1/verify/coverage.rs`](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#master-clause-reconciliation-r120-m13-011) · **Reviewed-partial**.

### M14-024

[Pinned source lines 726–726](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L726-L726) · [`crates/samueldb-storage-lsm/src/memtable.rs`](../../crates/samueldb-storage-lsm/src/memtable.contract.md#master-clause-reconciliation-r120-m14-024) · **Reviewed-partial**.

### M14-030

[Pinned source lines 732–732](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L732-L732) · [`crates/samueldb-storage-api/src/iterator.rs`](../../crates/samueldb-storage-api/src/iterator.contract.md#master-clause-reconciliation-r120-m14-030) · **Reviewed-partial**.

### M14-060

[Pinned source lines 777–777](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L777-L777) · [`crates/samueldb-wal/src/log.rs`](../../crates/samueldb-wal/src/log.contract.md#master-clause-reconciliation-r120-m14-060) · **Reviewed-partial**.

### M32-007

[Pinned source lines 1311–1311](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1311-L1311) · [`crates/samueldb-checkpoint/src/validation.rs`](../../crates/samueldb-checkpoint/src/validation.contract.md#master-clause-reconciliation-r120-m32-007) · **Reviewed-partial**.

### M39-076

[Pinned source lines 2563–2563](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2563-L2563) · [`crates/samueldb-archive-format/src/ap1/member.rs`](../../crates/samueldb-archive-format/src/ap1/member.contract.md#master-clause-reconciliation-r120-m39-076) · **Reviewed-partial**.

### M39-077

[Pinned source lines 2564–2564](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2564-L2564) · [`crates/samueldb-archive-format/src/ap1/manifest.rs`](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md#master-clause-reconciliation-r120-m39-077) · **Reviewed-partial**.

### M39-078

[Pinned source lines 2565–2565](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2565-L2565) · [`crates/samueldb-archive-format/src/ap1/mod.rs`](../../crates/samueldb-archive-format/src/ap1/mod.contract.md#master-clause-reconciliation-r120-m39-078) · **Reviewed-partial**.

### M39-080

[Pinned source lines 2567–2567](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2567-L2567) · [`crates/samueldb-storage-btree/src/lib.rs`](../../crates/samueldb-storage-btree/src/lib.contract.md#master-clause-reconciliation-r120-m39-080) · **Reviewed-partial**.

### M39-086

[Pinned source lines 2573–2573](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2573-L2573) · [`crates/samueldb-storage-memory/src/lib.rs`](../../crates/samueldb-storage-memory/src/lib.contract.md#master-clause-reconciliation-r120-m39-086) · **Reviewed-partial**.

### M39-089

[Pinned source lines 2578–2578](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2578-L2578) · [`crates/samueldb-archive-format/src/ap1/verify/mod.rs`](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md#master-clause-reconciliation-r120-m39-089) · **Reviewed-partial**.

### M39-090

[Pinned source lines 2579–2579](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2579-L2579) · [`crates/samueldb-archive-format/src/error.rs`](../../crates/samueldb-archive-format/src/error.contract.md#master-clause-reconciliation-r120-m39-090) · **Reviewed-partial**.

### M39-093

[Pinned source lines 2582–2582](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2582-L2582) · [`crates/samueldb-storage-api/src/instance.rs`](../../crates/samueldb-storage-api/src/instance.contract.md#master-clause-reconciliation-r120-m39-093) · **Reviewed-partial**.

### M39-107

[Pinned source lines 2600–2600](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2600-L2600) · [`crates/samueldb-recovery/src/lib.rs`](../../crates/samueldb-recovery/src/lib.contract.md#master-clause-reconciliation-r120-m39-107) · **Reviewed-partial**.

### M39-164

[Pinned source lines 2675–2675](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2675-L2675) · [`crates/samueldb-storage-api/src/config.rs`](../../crates/samueldb-storage-api/src/config.contract.md#master-clause-reconciliation-r120-m39-164) · **Reviewed-partial**.

### M39-250

[Pinned source lines 2787–2787](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2787-L2787) · [`crates/samueldb-storage-columnar/src/lib.rs`](../../crates/samueldb-storage-columnar/src/lib.contract.md#master-clause-reconciliation-r120-m39-250) · **Reviewed-partial**.

### M39-253

[Pinned source lines 2790–2790](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2790-L2790) · [`crates/samueldb-archive-format/src/lib.rs`](../../crates/samueldb-archive-format/src/lib.contract.md#master-clause-reconciliation-r120-m39-253) · **Reviewed-partial**.

## Query, metadata and index semantics

### M09-001

[Pinned source lines 356–356](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L356-L356) · [`crates/samueldb-query/src/profile.rs`](../../crates/samueldb-query/src/profile.contract.md#master-clause-reconciliation-r120-m09-001) · **Reviewed-partial**.

### M09-009

[Pinned source lines 367–367](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L367-L367) · [`crates/samueldb-query/src/execution/incremental_view.rs`](../../crates/samueldb-query/src/execution/incremental_view.contract.md#master-clause-reconciliation-r120-m09-009) · **Reviewed-partial**.

### M09-016

[Pinned source lines 377–377](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L377-L377) · [`crates/samueldb-schema/src/schema.rs`](../../crates/samueldb-schema/src/schema.contract.md#master-clause-reconciliation-r120-m09-016) · **Reviewed-partial**.

### M09-020

[Pinned source lines 381–381](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L381-L381) · [`crates/samueldb-schema/src/schema_version.rs`](../../crates/samueldb-schema/src/schema_version.contract.md#master-clause-reconciliation-r120-m09-020) · **Reviewed-partial**.

### M09-022

[Pinned source lines 386–386](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L386-L386) · [`crates/samueldb-query/src/execution/graph_match.rs`](../../crates/samueldb-query/src/execution/graph_match.contract.md#master-clause-reconciliation-r120-m09-022) · **Reviewed-partial**.

### M09-043

[Pinned source lines 413–413](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L413-L413) · [`crates/samueldb-query/src/execution/historical.rs`](../../crates/samueldb-query/src/execution/historical.contract.md#master-clause-reconciliation-r120-m09-043) · **Reviewed-partial**.

### M09-044

[Pinned source lines 417–417](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L417-L417) · [`crates/samueldb-query/src/language/vector/mod.rs`](../../crates/samueldb-query/src/language/vector/mod.contract.md#master-clause-reconciliation-r120-m09-044) · **Reviewed-partial**.

### M09-048

[Pinned source lines 421–421](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L421-L421) · [`crates/samueldb-query/src/execution/exact_nearest.rs`](../../crates/samueldb-query/src/execution/exact_nearest.contract.md#master-clause-reconciliation-r120-m09-048) · **Reviewed-partial**.

### M09-058

[Pinned source lines 437–437](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L437-L437) · [`crates/samueldb-query/src/execution/media_read.rs`](../../crates/samueldb-query/src/execution/media_read.contract.md#master-clause-reconciliation-r120-m09-058) · **Reviewed-partial**.

### M09-063

[Pinned source lines 445–445](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L445-L445) · [`crates/samueldb-catalog/src/object_id.rs`](../../crates/samueldb-catalog/src/object_id.contract.md#master-clause-reconciliation-r120-m09-063) · **Reviewed-partial**.

### M09-071

[Pinned source lines 454–454](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L454-L454) · [`crates/samueldb-catalog/src/validation.rs`](../../crates/samueldb-catalog/src/validation.contract.md#master-clause-reconciliation-r120-m09-071) · **Reviewed-partial**.

### M16-012

[Pinned source lines 888–888](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L888-L888) · [`crates/samueldb-index-api/src/index_scan.rs`](../../crates/samueldb-index-api/src/index_scan.contract.md#master-clause-reconciliation-r120-m16-012) · **Reviewed-partial**.

### M16-015

[Pinned source lines 891–891](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L891-L891) · [`crates/samueldb-query/src/execution/spatial_filter.rs`](../../crates/samueldb-query/src/execution/spatial_filter.contract.md#master-clause-reconciliation-r120-m16-015) · **Reviewed-partial**.

### M39-119

[Pinned source lines 2618–2618](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2618-L2618) · [`crates/samueldb-catalog/src/lib.rs`](../../crates/samueldb-catalog/src/lib.contract.md#master-clause-reconciliation-r120-m39-119) · **Reviewed-partial**.

### M39-120

[Pinned source lines 2619–2619](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2619-L2619) · [`crates/samueldb-schema/src/schema_id.rs`](../../crates/samueldb-schema/src/schema_id.contract.md#master-clause-reconciliation-r120-m39-120) · **Reviewed-partial**.

### M39-121

[Pinned source lines 2620–2620](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2620-L2620) · [`crates/samueldb-catalog/src/catalog.rs`](../../crates/samueldb-catalog/src/catalog.contract.md#master-clause-reconciliation-r120-m39-121) · **Reviewed-partial**.

### M39-122

[Pinned source lines 2621–2621](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2621-L2621) · [`crates/samueldb-schema/src/lib.rs`](../../crates/samueldb-schema/src/lib.contract.md#master-clause-reconciliation-r120-m39-122) · **Reviewed-partial**.

### M39-123

[Pinned source lines 2622–2622](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2622-L2622) · [`crates/samueldb-schema/src/migration.rs`](../../crates/samueldb-schema/src/migration.contract.md#master-clause-reconciliation-r120-m39-123) · **Reviewed-partial**.

### M39-148

[Pinned source lines 2653–2653](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2653-L2653) · [`crates/samueldb-query/src/language/sql/lexer.rs`](../../crates/samueldb-query/src/language/sql/lexer.contract.md#master-clause-reconciliation-r120-m39-148) · **Reviewed-partial**.

## Ingestion, portability and migration

### M05-027

[Pinned source lines 120–120](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L120-L120) · [`crates/samueldb-ingestion/src/bulk.rs`](../../crates/samueldb-ingestion/src/bulk.contract.md#master-clause-reconciliation-r120-m05-027) · **Reviewed-partial**.

### M05-049

[Pinned source lines 157–157](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L157-L157) · [`crates/samueldb-ingestion/src/pipeline.rs`](../../crates/samueldb-ingestion/src/pipeline.contract.md#master-clause-reconciliation-r120-m05-049) · **Reviewed-partial**.

### M13-007

[Pinned source lines 680–680](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L680-L680) · [`crates/samueldb-migration/src/migration.rs`](../../crates/samueldb-migration/src/migration.contract.md#master-clause-reconciliation-r120-m13-007) · **Reviewed-partial**.

### M26-003

[Pinned source lines 1183–1183](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1183-L1183) · [`crates/samueldb-ingestion/src/import.rs`](../../crates/samueldb-ingestion/src/import.contract.md#master-clause-reconciliation-r120-m26-003) · **Reviewed-partial**.

### M26-005

[Pinned source lines 1185–1185](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1185-L1185) · [`crates/samueldb-migration/src/compatibility.rs`](../../crates/samueldb-migration/src/compatibility.contract.md#master-clause-reconciliation-r120-m26-005) · **Reviewed-partial**.

### M26-006

[Pinned source lines 1186–1186](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1186-L1186) · [`crates/samueldb-migration/src/validator.rs`](../../crates/samueldb-migration/src/validator.contract.md#master-clause-reconciliation-r120-m26-006) · **Reviewed-partial**.

### M26-007

[Pinned source lines 1187–1187](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1187-L1187) · [`crates/samueldb-migration/src/rollback.rs`](../../crates/samueldb-migration/src/rollback.contract.md#master-clause-reconciliation-r120-m26-007) · **Reviewed-partial**.

### M26-012

[Pinned source lines 1193–1193](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1193-L1193) · [`crates/samueldb-migration/src/executor.rs`](../../crates/samueldb-migration/src/executor.contract.md#master-clause-reconciliation-r120-m26-012) · **Reviewed-partial**.

### M28-008

[Pinned source lines 1229–1229](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1229-L1229) · [`crates/samueldb-ingestion/src/source.rs`](../../crates/samueldb-ingestion/src/source.contract.md#master-clause-reconciliation-r120-m28-008) · **Reviewed-partial**.

### M32-012

[Pinned source lines 1316–1316](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1316-L1316) · [`crates/samueldb-migration/src/planner.rs`](../../crates/samueldb-migration/src/planner.contract.md#master-clause-reconciliation-r120-m32-012) · **Reviewed-partial**.

### M33-007

[Pinned source lines 1332–1332](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1332-L1332) · [`crates/samueldb-migration/src/mapping_plan.rs`](../../crates/samueldb-migration/src/mapping_plan.contract.md#master-clause-reconciliation-r120-m33-007) · **Reviewed-partial**.

### M33-009

[Pinned source lines 1334–1334](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1334-L1334) · [`crates/samueldb-ingestion/src/media_stage.rs`](../../crates/samueldb-ingestion/src/media_stage.contract.md#master-clause-reconciliation-r120-m33-009) · **Reviewed-partial**.

### M39-190

[Pinned source lines 2707–2707](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2707-L2707) · [`crates/samueldb-migration/src/lib.rs`](../../crates/samueldb-migration/src/lib.contract.md#master-clause-reconciliation-r120-m39-190) · **Reviewed-partial**.

### M51-002

[Pinned source lines 3006–3006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3006-L3006) · [`crates/samueldb-migration/src/portable_archive.rs`](../../crates/samueldb-migration/src/portable_archive.contract.md#master-clause-reconciliation-r120-m51-002) · **Reviewed-partial**.

### M53-014

[Pinned source lines 3051–3051](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3051-L3051) · [`crates/samueldb-ingestion/src/lib.rs`](../../crates/samueldb-ingestion/src/lib.contract.md#master-clause-reconciliation-r120-m53-014) · **Reviewed-partial**.

## Operational and security interfaces

### M20-020

[Pinned source lines 1074–1074](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1074-L1074) · [`crates/samueldb-security/src/classification.rs`](../../crates/samueldb-security/src/classification.contract.md#master-clause-reconciliation-r120-m20-020) · **Reviewed-partial**.

### M20-021

[Pinned source lines 1075–1075](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1075-L1075) · [`crates/samueldb-security/src/share_grant.rs`](../../crates/samueldb-security/src/share_grant.contract.md#master-clause-reconciliation-r120-m20-021) · **Reviewed-partial**.

### M21-013

[Pinned source lines 1092–1092](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1092-L1092) · [`crates/samueldb-governance/src/lib.rs`](../../crates/samueldb-governance/src/lib.contract.md#master-clause-reconciliation-r120-m21-013) · **Reviewed-partial**.

### M22-002

[Pinned source lines 1100–1100](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1100-L1100) · [`crates/samueldb-registry/src/descriptor.rs`](../../crates/samueldb-registry/src/descriptor.contract.md#master-clause-reconciliation-r120-m22-002) · **Reviewed-partial**.

### M22-003

[Pinned source lines 1101–1101](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1101-L1101) · [`crates/samueldb-extension-api/src/portable_function.rs`](../../crates/samueldb-extension-api/src/portable_function.contract.md#master-clause-reconciliation-r120-m22-003) · **Reviewed-partial**.

### M24-012

[Pinned source lines 1150–1150](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1150-L1150) · [`crates/samueldb-error/src/error_category.rs`](../../crates/samueldb-error/src/error_category.contract.md#master-clause-reconciliation-r120-m24-012) · **Reviewed-partial**.

### M25-001

[Pinned source lines 1160–1160](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1160-L1160) · [`apps/samueldb-admin/src/main.rs`](../../apps/samueldb-admin/src/main.contract.md#master-clause-reconciliation-r120-m25-001) · **Reviewed-partial**.

### M25-002

[Pinned source lines 1162–1162](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1162-L1162) · [`crates/samueldb-server/src/lib.rs`](../../crates/samueldb-server/src/lib.contract.md#master-clause-reconciliation-r120-m25-002) · **Reviewed-partial**.

### M25-015

[Pinned source lines 1175–1175](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1175-L1175) · [`crates/samueldb-config/src/reload.rs`](../../crates/samueldb-config/src/reload.contract.md#master-clause-reconciliation-r120-m25-015) · **Reviewed-partial**.

### M27-004

[Pinned source lines 1205–1205](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1205-L1205) · [`crates/samueldb-client/src/connection.rs`](../../crates/samueldb-client/src/connection.contract.md#master-clause-reconciliation-r120-m27-004) · **Reviewed-partial**.

### M28-011

[Pinned source lines 1232–1232](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1232-L1232) · [`apps/samueldb-archive-verify/src/main.rs`](../../apps/samueldb-archive-verify/src/main.contract.md#master-clause-reconciliation-r120-m28-011) · **Reviewed-partial**.

### M29-003

[Pinned source lines 1241–1241](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1241-L1241) · [`crates/samueldb-registry/src/provider.rs`](../../crates/samueldb-registry/src/provider.contract.md#master-clause-reconciliation-r120-m29-003) · **Reviewed-partial**.

### M29-007

[Pinned source lines 1245–1245](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1245-L1245) · [`crates/samueldb-extension-api/src/pure_eval.rs`](../../crates/samueldb-extension-api/src/pure_eval.contract.md#master-clause-reconciliation-r120-m29-007) · **Reviewed-partial**.

### M29-009

[Pinned source lines 1247–1247](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1247-L1247) · [`crates/samueldb-protocol/src/framing.rs`](../../crates/samueldb-protocol/src/framing.contract.md#master-clause-reconciliation-r120-m29-009) · **Reviewed-partial**.

### M29-014

[Pinned source lines 1253–1253](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1253-L1253) · [`crates/samueldb-extension-api/src/lib.rs`](../../crates/samueldb-extension-api/src/lib.contract.md#master-clause-reconciliation-r120-m29-014) · **Reviewed-partial**.

### M51-005

[Pinned source lines 3009–3009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3009-L3009) · [`crates/samueldb-cli/src/output.rs`](../../crates/samueldb-cli/src/output.contract.md#master-clause-reconciliation-r120-m51-005) · **Reviewed-partial**.

### M51-008

[Pinned source lines 3012–3012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3012-L3012) · [`crates/samueldb-protocol/src/message.rs`](../../crates/samueldb-protocol/src/message.contract.md#master-clause-reconciliation-r120-m51-008) · **Reviewed-partial**.

### M53-015

[Pinned source lines 3053–3053](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3053-L3053) · [`crates/samueldb-server/src/session_manager.rs`](../../crates/samueldb-server/src/session_manager.contract.md#master-clause-reconciliation-r120-m53-015) · **Reviewed-partial**.

### M53-022

[Pinned source lines 3063–3063](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3063-L3063) · [`crates/samueldb-cli/src/commands/status.rs`](../../crates/samueldb-cli/src/commands/status.contract.md#master-clause-reconciliation-r120-m53-022) · **Reviewed-partial**.

## Verification criteria

### M40-002

[Pinned source lines 2803–2803](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2803-L2803) · [`examples/vector/src/main.rs`](../../examples/vector/src/main.contract.md#master-clause-reconciliation-r120-m40-002) · **Reviewed-partial**.

### M40-006

[Pinned source lines 2807–2807](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2807-L2807) · [`tests/integration/portable_functions.rs`](../../tests/integration/portable_functions.contract.md#master-clause-reconciliation-r120-m40-006) · **Reviewed-partial**.

### M40-013

[Pinned source lines 2814–2814](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2814-L2814) · [`tests/integration/exact_units_and_comparison.rs`](../../tests/integration/exact_units_and_comparison.contract.md#master-clause-reconciliation-r120-m40-013) · **Reviewed-partial**.

### M40-015

[Pinned source lines 2816–2816](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2816-L2816) · [`tests/integration/sdl_bounded_procedure.rs`](../../tests/integration/sdl_bounded_procedure.contract.md#master-clause-reconciliation-r120-m40-015) · **Reviewed-partial**.

### M41-002

[Pinned source lines 2824–2824](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2824-L2824) · [`crates/samueldb-testkit/src/database.rs`](../../crates/samueldb-testkit/src/database.contract.md#master-clause-reconciliation-r120-m41-002) · **Reviewed-partial**.

### M41-003

[Pinned source lines 2825–2825](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2825-L2825) · [`tests/integration/kv_cas_and_pinned_range.rs`](../../tests/integration/kv_cas_and_pinned_range.contract.md#master-clause-reconciliation-r120-m41-003) · **Reviewed-partial**.

### M45-009

[Pinned source lines 2897–2897](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2897-L2897) · [`crates/samueldb-testkit/src/fixtures.rs`](../../crates/samueldb-testkit/src/fixtures.contract.md#master-clause-reconciliation-r120-m45-009) · **Reviewed-partial**.

### M46-003

[Pinned source lines 2905–2905](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2905-L2905) · [`examples/relational/src/main.rs`](../../examples/relational/src/main.contract.md#master-clause-reconciliation-r120-m46-003) · **Reviewed-partial**.

### M46-004

[Pinned source lines 2906–2906](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2906-L2906) · [`examples/embedded/src/main.rs`](../../examples/embedded/src/main.contract.md#master-clause-reconciliation-r120-m46-004) · **Reviewed-partial**.

### M46-005

[Pinned source lines 2907–2907](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2907-L2907) · [`tests/integration/sparse_views_and_ocr_exports.rs`](../../tests/integration/sparse_views_and_ocr_exports.contract.md#master-clause-reconciliation-r120-m46-005) · **Reviewed-partial**.

### M46-007

[Pinned source lines 2909–2909](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2909-L2909) · [`examples/graph/src/main.rs`](../../examples/graph/src/main.contract.md#master-clause-reconciliation-r120-m46-007) · **Reviewed-partial**.

### M47-008

[Pinned source lines 2927–2927](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2927-L2927) · [`crates/samueldb-testkit/src/contract_lint.rs`](../../crates/samueldb-testkit/src/contract_lint.contract.md#master-clause-reconciliation-r120-m47-008) · **Reviewed-partial**.

### M48-004

[Pinned source lines 2954–2954](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2954-L2954) · [`tests/security/defensive_assurance.rs`](../../tests/security/defensive_assurance.contract.md#master-clause-reconciliation-r120-m48-004) · **Reviewed-partial**.

### M49-009

[Pinned source lines 2967–2967](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2967-L2967) · [`tests/compatibility/schema_versions.rs`](../../tests/compatibility/schema_versions.contract.md#master-clause-reconciliation-r120-m49-009) · **Reviewed-partial**.

### M49-012

[Pinned source lines 2971–2971](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2971-L2971) · [`crates/samueldb-testkit/src/lib.rs`](../../crates/samueldb-testkit/src/lib.contract.md#master-clause-reconciliation-r120-m49-012) · **Reviewed-partial**.

### M50-003

[Pinned source lines 2983–2983](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2983-L2983) · [`tests/integration/external_read_language_profiles.rs`](../../tests/integration/external_read_language_profiles.contract.md#master-clause-reconciliation-r120-m50-003) · **Reviewed-partial**.

### M50-008

[Pinned source lines 2988–2988](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2988-L2988) · [`examples/backup_restore/src/main.rs`](../../examples/backup_restore/src/main.contract.md#master-clause-reconciliation-r120-m50-008) · **Reviewed-partial**.

### M50-009

[Pinned source lines 2989–2989](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2989-L2989) · [`tests/integration/security_isolation.rs`](../../tests/integration/security_isolation.contract.md#master-clause-reconciliation-r120-m50-009) · **Reviewed-partial**.

### M50-010

[Pinned source lines 2990–2990](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2990-L2990) · [`tests/fault/online_index_cutover.rs`](../../tests/fault/online_index_cutover.contract.md#master-clause-reconciliation-r120-m50-010) · **Reviewed-partial**.

### M50-011

[Pinned source lines 2991–2991](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2991-L2991) · [`tests/fault/offline_grant_expiry.rs`](../../tests/fault/offline_grant_expiry.contract.md#master-clause-reconciliation-r120-m50-011) · **Reviewed-partial**.

### M50-013

[Pinned source lines 2993–2993](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2993-L2993) · [`tests/integration/multimodal_qualification.rs`](../../tests/integration/multimodal_qualification.contract.md#master-clause-reconciliation-r120-m50-013) · **Reviewed-partial**.

### M50-017

[Pinned source lines 2997–2997](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2997-L2997) · [`tests/integration/composition_profiles.rs`](../../tests/integration/composition_profiles.contract.md#master-clause-reconciliation-r120-m50-017) · **Reviewed-partial**.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope and use | Review section |
| Ownership | L19: Transactions and distributed authority | Review section |
| Does not own | L19: Transactions and distributed authority | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L14: literal candidate | Review context |
| Interfaces | L11: Important boundaries | Review section |
| Behaviour | L397: Operational and security interfaces | Review section |
| Integration | L7: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L55: literal candidate | Review context |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L13: literal candidate | Review context |
| Security | L397: Operational and security interfaces | Review section |
| Errors | L15: literal candidate | Review context |
| Recovery | L15: literal candidate | Review context |
| Serialization | L14: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L475: Verification criteria | Review section |
| Acceptance criteria | L9: literal candidate | Review context |
| Traceability | L17: Clause-to-contract register | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–11, Scope and use; L8: Each entry names one source range, the exact owning or implementing file boundary, and the refinement. These decisions narrow an implementation choice about canonical representation, gating, execution order, evidence or ownership. They do not transfer authority to the recipient, grant a later profile implicitly, or certify every implication of the source clause. For older generic aspirations and later named profiles, the exact local profile and explicit supersession are controlling. A source sec […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
