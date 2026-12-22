---
document_id: "SDB-DOC-D5F3385168B68E4CDD42"
title: "SamuelDB · Pinned master clause reconciliation, first new depth wave"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/448-r117-pinned-master-clause-reconciliation"
contract_level: 3
design_path: "docs/implementation/448-r117-pinned-master-clause-reconciliation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "039166bc1768247c9fd8c365c44b40e4f59793b50597d8b9f6155eb2e49d0662"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "aad292b958c342ef9e871143e68ec559a52a8fd93414c99c21292587b1dc43d8"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Pinned master clause reconciliation, first new depth wave

**Revision 117 · design only.** 136 exact planned Rust companions gain a concrete normative decision tied to a distinct source clause. This crosswalk is anchored to the existing pinned master edition, not a new repository snapshot or the user's later design discussion. Each touched ledger entry remains Reviewed-partial. All runtime checks are **NotRun**.

## Scope and use

Each entry names one source range, the exact owning or implementing file boundary, and the refinement. These decisions narrow an implementation choice about canonical representation, gating, execution order, evidence or ownership. They do not transfer authority to the recipient, grant a later profile implicitly, or certify every implication of the source clause. For older generic aspirations and later named profiles, the exact local profile and explicit supersession are controlling. A source section's product ambition is not itself a qualified behavior.

Treat this as additional evidence for P099, not acceptance for P100. The normalized source inventory still has 1,403 clauses: 1,334 **Reviewed-partial**, 16 **Pending**, 5 **Supersession**, and 48 **Deferred**. No entry was promoted, and no source byte, source range, historical classification or previous decision link was removed. See the [ledger](depth-audit/README.md), [failure-decision register](447-r116-complete-failure-decision-register.md), [build handoff index](443-r112-complete-build-handoffs-and-failure-decisions.md#all-active-file-build-handoffs), and [all-file evidence index](438-r107-complete-signoff-evidence-register.md#all-active-file-evidence-links). Scenario, sign-off, build handoff and failure coverage remain complete for all 669 active planned Rust paths.

## Important boundaries

- The transaction owner decides logical effects, even when a model, replication, stream or outbox owner observes facts downstream. Verified terminal durability and publication effects cannot be read off a response.
- Descriptor identity, representation and semantic equality are different. Preserve scale, type context, approved conversions and current authorization rather than declaring parity from display or row counts.
- Proof from one edition, instance or profile is not interchangeable with another. Qualified exact local execution, D1C synthetic durability and optional distributed/stream/SDK support remain separate.

## Clause-to-contract register

## Transactions and distributed authority

### M14-001

[Pinned source lines 697–697](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L697-L697) · [`crates/samueldb-transaction/src/lib.rs`](../../crates/samueldb-transaction/src/lib.contract.md#master-clause-reconciliation-r117-m14-001) · **Reviewed-partial**.

### M14-004

[Pinned source lines 702–702](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L702-L702) · [`crates/samueldb-transaction/src/commit.rs`](../../crates/samueldb-transaction/src/commit.contract.md#master-clause-reconciliation-r117-m14-004) · **Reviewed-partial**.

### M14-007

[Pinned source lines 705–705](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L705-L705) · [`crates/samueldb-mvcc/src/snapshot.rs`](../../crates/samueldb-mvcc/src/snapshot.contract.md#master-clause-reconciliation-r117-m14-007) · **Reviewed-partial**.

### M14-008

[Pinned source lines 706–706](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L706-L706) · [`crates/samueldb-mvcc/src/visibility.rs`](../../crates/samueldb-mvcc/src/visibility.contract.md#master-clause-reconciliation-r117-m14-008) · **Reviewed-partial**.

### M14-009

[Pinned source lines 707–707](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L707-L707) · [`crates/samueldb-transaction/src/isolation.rs`](../../crates/samueldb-transaction/src/isolation.contract.md#master-clause-reconciliation-r117-m14-009) · **Reviewed-partial**.

### M14-012

[Pinned source lines 710–710](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L710-L710) · [`crates/samueldb-transaction/src/savepoint.rs`](../../crates/samueldb-transaction/src/savepoint.contract.md#master-clause-reconciliation-r117-m14-012) · **Reviewed-partial**.

### M14-013

[Pinned source lines 711–711](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L711-L711) · [`crates/samueldb-transaction/src/state.rs`](../../crates/samueldb-transaction/src/state.contract.md#master-clause-reconciliation-r117-m14-013) · **Reviewed-partial**.

### M14-014

[Pinned source lines 712–712](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L712-L712) · [`crates/samueldb-transaction/src/retry.rs`](../../crates/samueldb-transaction/src/retry.contract.md#master-clause-reconciliation-r117-m14-014) · **Reviewed-partial**.

### M14-015

[Pinned source lines 713–713](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L713-L713) · [`crates/samueldb-transaction/src/deadlock.rs`](../../crates/samueldb-transaction/src/deadlock.contract.md#master-clause-reconciliation-r117-m14-015) · **Reviewed-partial**.

### M14-016

[Pinned source lines 714–714](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L714-L714) · [`crates/samueldb-transaction/src/rollback.rs`](../../crates/samueldb-transaction/src/rollback.contract.md#master-clause-reconciliation-r117-m14-016) · **Reviewed-partial**.

### M14-021

[Pinned source lines 723–723](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L723-L723) · [`crates/samueldb-mvcc/src/version.rs`](../../crates/samueldb-mvcc/src/version.contract.md#master-clause-reconciliation-r117-m14-021) · **Reviewed-partial**.

### M14-026

[Pinned source lines 728–728](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L728-L728) · [`crates/samueldb-mvcc/src/conflict.rs`](../../crates/samueldb-mvcc/src/conflict.contract.md#master-clause-reconciliation-r117-m14-026) · **Reviewed-partial**.

### M14-027

[Pinned source lines 729–729](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L729-L729) · [`crates/samueldb-mvcc/src/retention.rs`](../../crates/samueldb-mvcc/src/retention.contract.md#master-clause-reconciliation-r117-m14-027) · **Reviewed-partial**.

### M14-028

[Pinned source lines 730–730](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L730-L730) · [`crates/samueldb-mvcc/src/vacuum.rs`](../../crates/samueldb-mvcc/src/vacuum.contract.md#master-clause-reconciliation-r117-m14-028) · **Reviewed-partial**.

### M14-032

[Pinned source lines 735–735](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L735-L735) · [`crates/samueldb-resource/src/usage.rs`](../../crates/samueldb-resource/src/usage.contract.md#master-clause-reconciliation-r117-m14-032) · **Reviewed-partial**.

### M14-035

[Pinned source lines 742–742](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L742-L742) · [`crates/samueldb-transaction/src/transaction_id.rs`](../../crates/samueldb-transaction/src/transaction_id.contract.md#master-clause-reconciliation-r117-m14-035) · **Reviewed-partial**.

### M14-053

[Pinned source lines 765–765](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L765-L765) · [`crates/samueldb-sync/src/conflict.rs`](../../crates/samueldb-sync/src/conflict.contract.md#master-clause-reconciliation-r117-m14-053) · **Reviewed-partial**.

### M14-062

[Pinned source lines 779–779](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L779-L779) · [`crates/samueldb-transaction/src/job_receipts.rs`](../../crates/samueldb-transaction/src/job_receipts.contract.md#master-clause-reconciliation-r117-m14-062) · **Reviewed-partial**.

### M19-002

[Pinned source lines 971–971](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L971-L971) · [`crates/samueldb-cluster/src/node.rs`](../../crates/samueldb-cluster/src/node.contract.md#master-clause-reconciliation-r117-m19-002) · **Reviewed-partial**.

### M19-003

[Pinned source lines 972–972](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L972-L972) · [`crates/samueldb-cluster/src/membership.rs`](../../crates/samueldb-cluster/src/membership.contract.md#master-clause-reconciliation-r117-m19-003) · **Reviewed-partial**.

### M19-008

[Pinned source lines 977–977](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L977-L977) · [`crates/samueldb-distributed/src/consensus.rs`](../../crates/samueldb-distributed/src/consensus.contract.md#master-clause-reconciliation-r117-m19-008) · **Reviewed-partial**.

### M19-012

[Pinned source lines 981–981](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L981-L981) · [`crates/samueldb-distributed/src/coordinator.rs`](../../crates/samueldb-distributed/src/coordinator.contract.md#master-clause-reconciliation-r117-m19-012) · **Reviewed-partial**.

### M19-013

[Pinned source lines 982–982](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L982-L982) · [`crates/samueldb-distributed/src/rebalance.rs`](../../crates/samueldb-distributed/src/rebalance.contract.md#master-clause-reconciliation-r117-m19-013) · **Reviewed-partial**.

### M19-031

[Pinned source lines 1010–1010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1010-L1010) · [`crates/samueldb-replication/src/lag.rs`](../../crates/samueldb-replication/src/lag.contract.md#master-clause-reconciliation-r117-m19-031) · **Reviewed-partial**.

### M19-032

[Pinned source lines 1011–1011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1011-L1011) · [`crates/samueldb-replication/src/verification.rs`](../../crates/samueldb-replication/src/verification.contract.md#master-clause-reconciliation-r117-m19-032) · **Reviewed-partial**.

### M19-040

[Pinned source lines 1023–1023](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1023-L1023) · [`crates/samueldb-cluster/src/placement.rs`](../../crates/samueldb-cluster/src/placement.contract.md#master-clause-reconciliation-r117-m19-040) · **Reviewed-partial**.

### M19-049

[Pinned source lines 1036–1036](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1036-L1036) · [`crates/samueldb-sync/src/schema_sync.rs`](../../crates/samueldb-sync/src/schema_sync.contract.md#master-clause-reconciliation-r117-m19-049) · **Reviewed-partial**.

### M19-050

[Pinned source lines 1037–1037](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1037-L1037) · [`crates/samueldb-sync/src/synchronizer.rs`](../../crates/samueldb-sync/src/synchronizer.contract.md#master-clause-reconciliation-r117-m19-050) · **Reviewed-partial**.

## Types, models and numeric meaning

### M08-020

[Pinned source lines 310–310](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L310-L310) · [`crates/samueldb-types/src/map.rs`](../../crates/samueldb-types/src/map.contract.md#master-clause-reconciliation-r117-m08-020) · **Reviewed-partial**.

### M08-024

[Pinned source lines 314–314](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L314-L314) · [`crates/samueldb-types/src/composite.rs`](../../crates/samueldb-types/src/composite.contract.md#master-clause-reconciliation-r117-m08-024) · **Reviewed-partial**.

### M08-044

[Pinned source lines 342–342](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L342-L342) · [`crates/samueldb-types/src/type_version.rs`](../../crates/samueldb-types/src/type_version.contract.md#master-clause-reconciliation-r117-m08-044) · **Reviewed-partial**.

### M09-019

[Pinned source lines 380–380](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L380-L380) · [`crates/samueldb-model/src/document/update.rs`](../../crates/samueldb-model/src/document/update.contract.md#master-clause-reconciliation-r117-m09-019) · **Reviewed-partial**.

### M09-029

[Pinned source lines 393–393](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L393-L393) · [`crates/samueldb-model/src/temporal_relationship.rs`](../../crates/samueldb-model/src/temporal_relationship.contract.md#master-clause-reconciliation-r117-m09-029) · **Reviewed-partial**.

### M09-041

[Pinned source lines 411–411](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L411-L411) · [`crates/samueldb-model/src/timeseries/window.rs`](../../crates/samueldb-model/src/timeseries/window.contract.md#master-clause-reconciliation-r117-m09-041) · **Reviewed-partial**.

### M09-050

[Pinned source lines 423–423](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L423-L423) · [`crates/samueldb-model/src/vector/embedding.rs`](../../crates/samueldb-model/src/vector/embedding.contract.md#master-clause-reconciliation-r117-m09-050) · **Reviewed-partial**.

### M09-052

[Pinned source lines 428–428](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L428-L428) · [`crates/samueldb-model/src/tensor/dimension.rs`](../../crates/samueldb-model/src/tensor/dimension.contract.md#master-clause-reconciliation-r117-m09-052) · **Reviewed-partial**.

### M10-018

[Pinned source lines 489–489](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L489-L489) · [`crates/samueldb-numeric/src/limb.rs`](../../crates/samueldb-numeric/src/limb.contract.md#master-clause-reconciliation-r117-m10-018) · **Reviewed-partial**.

### M10-021

[Pinned source lines 496–496](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L496-L496) · [`crates/samueldb-numeric/src/bigdecimal.rs`](../../crates/samueldb-numeric/src/bigdecimal.contract.md#master-clause-reconciliation-r117-m10-021) · **Reviewed-partial**.

### M10-026

[Pinned source lines 501–501](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L501-L501) · [`crates/samueldb-numeric/src/formatting.rs`](../../crates/samueldb-numeric/src/formatting.contract.md#master-clause-reconciliation-r117-m10-026) · **Reviewed-partial**.

### M10-035

[Pinned source lines 516–516](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L516-L516) · [`crates/samueldb-numeric/src/bigrational.rs`](../../crates/samueldb-numeric/src/bigrational.contract.md#master-clause-reconciliation-r117-m10-035) · **Reviewed-partial**.

### M10-043

[Pinned source lines 528–528](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L528-L528) · [`crates/samueldb-numeric/src/precision.rs`](../../crates/samueldb-numeric/src/precision.contract.md#master-clause-reconciliation-r117-m10-043) · **Reviewed-partial**.

### M10-054

[Pinned source lines 544–544](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L544-L544) · [`crates/samueldb-numeric/src/symbolic.rs`](../../crates/samueldb-numeric/src/symbolic.contract.md#master-clause-reconciliation-r117-m10-054) · **Reviewed-partial**.

### M11-005

[Pinned source lines 583–583](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L583-L583) · [`crates/samueldb-types/src/record.rs`](../../crates/samueldb-types/src/record.contract.md#master-clause-reconciliation-r117-m11-005) · **Reviewed-partial**.

### M11-009

[Pinned source lines 587–587](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L587-L587) · [`crates/samueldb-encoding/src/decoder.rs`](../../crates/samueldb-encoding/src/decoder.contract.md#master-clause-reconciliation-r117-m11-009) · **Reviewed-partial**.

### M11-019

[Pinned source lines 599–599](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L599-L599) · [`crates/samueldb-encoding/src/numeric_encoding.rs`](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#master-clause-reconciliation-r117-m11-019) · **Reviewed-partial**.

### M31-010

[Pinned source lines 1289–1289](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1289-L1289) · [`crates/samueldb-model/src/interoperability.rs`](../../crates/samueldb-model/src/interoperability.contract.md#master-clause-reconciliation-r117-m31-010) · **Reviewed-partial**.

## Physical storage and recoverability

### M12-003

[Pinned source lines 613–613](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L613-L613) · [`crates/samueldb-storage-native/src/page.rs`](../../crates/samueldb-storage-native/src/page.contract.md#master-clause-reconciliation-r117-m12-003) · **Reviewed-partial**.

### M12-004

[Pinned source lines 614–614](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L614-L614) · [`crates/samueldb-storage-native/src/segment.rs`](../../crates/samueldb-storage-native/src/segment.contract.md#master-clause-reconciliation-r117-m12-004) · **Reviewed-partial**.

### M12-005

[Pinned source lines 615–615](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L615-L615) · [`crates/samueldb-storage-native/src/file.rs`](../../crates/samueldb-storage-native/src/file.contract.md#master-clause-reconciliation-r117-m12-005) · **Reviewed-partial**.

### M12-007

[Pinned source lines 617–617](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L617-L617) · [`crates/samueldb-storage-native/src/allocator.rs`](../../crates/samueldb-storage-native/src/allocator.contract.md#master-clause-reconciliation-r117-m12-007) · **Reviewed-partial**.

### M12-009

[Pinned source lines 619–619](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L619-L619) · [`crates/samueldb-storage-native/src/checksum.rs`](../../crates/samueldb-storage-native/src/checksum.contract.md#master-clause-reconciliation-r117-m12-009) · **Reviewed-partial**.

### M12-014

[Pinned source lines 627–627](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L627-L627) · [`crates/samueldb-storage-api/src/capability.rs`](../../crates/samueldb-storage-api/src/capability.contract.md#master-clause-reconciliation-r117-m12-014) · **Reviewed-partial**.

### M12-016

[Pinned source lines 631–631](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L631-L631) · [`crates/samueldb-storage-memory/src/snapshot.rs`](../../crates/samueldb-storage-memory/src/snapshot.contract.md#master-clause-reconciliation-r117-m12-016) · **Reviewed-partial**.

### M12-020

[Pinned source lines 635–635](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L635-L635) · [`crates/samueldb-storage-columnar/src/segment.rs`](../../crates/samueldb-storage-columnar/src/segment.contract.md#master-clause-reconciliation-r117-m12-020) · **Reviewed-partial**.

### M13-013

[Pinned source lines 686–686](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L686-L686) · [`crates/samueldb-storage-native/src/free_space.rs`](../../crates/samueldb-storage-native/src/free_space.contract.md#master-clause-reconciliation-r117-m13-013) · **Reviewed-partial**.

### M13-015

[Pinned source lines 689–689](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L689-L689) · [`crates/samueldb-recovery/src/undo.rs`](../../crates/samueldb-recovery/src/undo.contract.md#master-clause-reconciliation-r117-m13-015) · **Reviewed-partial**.

### M14-039

[Pinned source lines 746–746](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L746-L746) · [`crates/samueldb-checkpoint/src/metadata.rs`](../../crates/samueldb-checkpoint/src/metadata.contract.md#master-clause-reconciliation-r117-m14-039) · **Reviewed-partial**.

### M14-040

[Pinned source lines 747–747](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L747-L747) · [`crates/samueldb-wal/src/flush.rs`](../../crates/samueldb-wal/src/flush.contract.md#master-clause-reconciliation-r117-m14-040) · **Reviewed-partial**.

### M14-042

[Pinned source lines 749–749](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L749-L749) · [`crates/samueldb-wal/src/reader.rs`](../../crates/samueldb-wal/src/reader.contract.md#master-clause-reconciliation-r117-m14-042) · **Reviewed-partial**.

### M14-045

[Pinned source lines 752–752](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L752-L752) · [`crates/samueldb-wal/src/archive.rs`](../../crates/samueldb-wal/src/archive.contract.md#master-clause-reconciliation-r117-m14-045) · **Reviewed-partial**.

### M23-002

[Pinned source lines 1121–1121](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1121-L1121) · [`crates/samueldb-backup/src/archive.rs`](../../crates/samueldb-backup/src/archive.contract.md#master-clause-reconciliation-r117-m23-002) · **Reviewed-partial**.

### M23-007

[Pinned source lines 1126–1126](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1126-L1126) · [`crates/samueldb-backup/src/snapshot.rs`](../../crates/samueldb-backup/src/snapshot.contract.md#master-clause-reconciliation-r117-m23-007) · **Reviewed-partial**.

### M23-011

[Pinned source lines 1130–1130](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1130-L1130) · [`crates/samueldb-backup/src/verification.rs`](../../crates/samueldb-backup/src/verification.contract.md#master-clause-reconciliation-r117-m23-011) · **Reviewed-partial**.

### M23-014

[Pinned source lines 1134–1134](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1134-L1134) · [`crates/samueldb-backup/src/lib.rs`](../../crates/samueldb-backup/src/lib.contract.md#master-clause-reconciliation-r117-m23-014) · **Reviewed-partial**.

## Query, metadata and index semantics

### M09-011

[Pinned source lines 369–369](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L369-L369) · [`crates/samueldb-query/src/execution/join.rs`](../../crates/samueldb-query/src/execution/join.contract.md#master-clause-reconciliation-r117-m09-011) · **Reviewed-partial**.

### M09-012

[Pinned source lines 370–370](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L370-L370) · [`crates/samueldb-query/src/execution/aggregation.rs`](../../crates/samueldb-query/src/execution/aggregation.contract.md#master-clause-reconciliation-r117-m09-012) · **Reviewed-partial**.

### M09-026

[Pinned source lines 390–390](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L390-L390) · [`crates/samueldb-query/src/execution/recursive.rs`](../../crates/samueldb-query/src/execution/recursive.contract.md#master-clause-reconciliation-r117-m09-026) · **Reviewed-partial**.

### M09-066

[Pinned source lines 449–449](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L449-L449) · [`crates/samueldb-query/src/parameter.rs`](../../crates/samueldb-query/src/parameter.contract.md#master-clause-reconciliation-r117-m09-066) · **Reviewed-partial**.

### M09-070

[Pinned source lines 453–453](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L453-L453) · [`crates/samueldb-query/src/execution/sort.rs`](../../crates/samueldb-query/src/execution/sort.contract.md#master-clause-reconciliation-r117-m09-070) · **Reviewed-partial**.

### M10-068

[Pinned source lines 564–564](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L564-L564) · [`crates/samueldb-query/src/reproducibility.rs`](../../crates/samueldb-query/src/reproducibility.contract.md#master-clause-reconciliation-r117-m10-068) · **Reviewed-partial**.

### M16-016

[Pinned source lines 892–892](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L892-L892) · [`crates/samueldb-index-api/src/index_descriptor.rs`](../../crates/samueldb-index-api/src/index_descriptor.contract.md#master-clause-reconciliation-r117-m16-016) · **Reviewed-partial**.

### M16-017

[Pinned source lines 894–894](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L894-L894) · [`crates/samueldb-query/src/optimizer/rules.rs`](../../crates/samueldb-query/src/optimizer/rules.contract.md#master-clause-reconciliation-r117-m16-017) · **Reviewed-partial**.

### M16-018

[Pinned source lines 896–896](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L896-L896) · [`crates/samueldb-index-api/src/index_error.rs`](../../crates/samueldb-index-api/src/index_error.contract.md#master-clause-reconciliation-r117-m16-018) · **Reviewed-partial**.

### M17-004

[Pinned source lines 911–911](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L911-L911) · [`crates/samueldb-adaptive/src/workload.rs`](../../crates/samueldb-adaptive/src/workload.contract.md#master-clause-reconciliation-r117-m17-004) · **Reviewed-partial**.

### M17-006

[Pinned source lines 913–913](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L913-L913) · [`crates/samueldb-query/src/optimizer/cost.rs`](../../crates/samueldb-query/src/optimizer/cost.contract.md#master-clause-reconciliation-r117-m17-006) · **Reviewed-partial**.

### M17-011

[Pinned source lines 918–918](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L918-L918) · [`crates/samueldb-adaptive/src/anomaly.rs`](../../crates/samueldb-adaptive/src/anomaly.contract.md#master-clause-reconciliation-r117-m17-011) · **Reviewed-partial**.

### M17-020

[Pinned source lines 930–930](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L930-L930) · [`crates/samueldb-adaptive/src/prediction.rs`](../../crates/samueldb-adaptive/src/prediction.contract.md#master-clause-reconciliation-r117-m17-020) · **Reviewed-partial**.

### M17-025

[Pinned source lines 940–940](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L940-L940) · [`crates/samueldb-adaptive/src/controllers.rs`](../../crates/samueldb-adaptive/src/controllers.contract.md#master-clause-reconciliation-r117-m17-025) · **Reviewed-partial**.

### M17-030

[Pinned source lines 945–945](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L945-L945) · [`crates/samueldb-adaptive/src/rollback.rs`](../../crates/samueldb-adaptive/src/rollback.contract.md#master-clause-reconciliation-r117-m17-030) · **Reviewed-partial**.

### M39-153

[Pinned source lines 2658–2658](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2658-L2658) · [`crates/samueldb-query/src/cancellation.rs`](../../crates/samueldb-query/src/cancellation.contract.md#master-clause-reconciliation-r117-m39-153) · **Reviewed-partial**.

### M39-154

[Pinned source lines 2659–2659](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2659-L2659) · [`crates/samueldb-query/src/explain.rs`](../../crates/samueldb-query/src/explain.contract.md#master-clause-reconciliation-r117-m39-154) · **Reviewed-partial**.

### M39-229

[Pinned source lines 2758–2758](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2758-L2758) · [`crates/samueldb-query/src/execution/subscription_filter.rs`](../../crates/samueldb-query/src/execution/subscription_filter.contract.md#master-clause-reconciliation-r117-m39-229) · **Reviewed-partial**.

## Language and semantic adapters

### M15-005

[Pinned source lines 795–795](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L795-L795) · [`crates/languages/samueldb-sdl/src/parser/document_read.rs`](../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md#master-clause-reconciliation-r117-m15-005) · **Reviewed-partial**.

### M15-006

[Pinned source lines 796–796](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L796-L796) · [`crates/languages/samueldb-language-api/src/surface/graph.rs`](../../crates/languages/samueldb-language-api/src/surface/graph.contract.md#master-clause-reconciliation-r117-m15-006) · **Reviewed-partial**.

### M15-007

[Pinned source lines 797–797](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L797-L797) · [`crates/languages/samueldb-language-api/src/surface/lookup.rs`](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#master-clause-reconciliation-r117-m15-007) · **Reviewed-partial**.

### M15-008

[Pinned source lines 798–798](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L798-L798) · [`crates/languages/samueldb-sdl/src/parser/vector_search.rs`](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#master-clause-reconciliation-r117-m15-008) · **Reviewed-partial**.

### M15-009

[Pinned source lines 799–799](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L799-L799) · [`crates/languages/samueldb-language-api/src/surface/tensor_slice.rs`](../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md#master-clause-reconciliation-r117-m15-009) · **Reviewed-partial**.

### M15-010

[Pinned source lines 800–800](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L800-L800) · [`crates/languages/samueldb-sdl/src/parser/time_series.rs`](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md#master-clause-reconciliation-r117-m15-010) · **Reviewed-partial**.

### M15-011

[Pinned source lines 801–801](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L801-L801) · [`crates/languages/samueldb-language-api/src/surface/subscription.rs`](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#master-clause-reconciliation-r117-m15-011) · **Reviewed-partial**.

### M15-013

[Pinned source lines 806–835](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L806-L835) · [`crates/languages/samueldb-sdl/src/parser/mod.rs`](../../crates/languages/samueldb-sdl/src/parser/mod.contract.md#master-clause-reconciliation-r117-m15-013) · **Reviewed-partial**.

### M15-016

[Pinned source lines 841–841](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L841-L841) · [`crates/languages/samueldb-sdl/src/parser/expression.rs`](../../crates/languages/samueldb-sdl/src/parser/expression.contract.md#master-clause-reconciliation-r117-m15-016) · **Reviewed-partial**.

### M15-021

[Pinned source lines 846–846](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L846-L846) · [`crates/languages/samueldb-language-api/src/surface/temporal.rs`](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#master-clause-reconciliation-r117-m15-021) · **Reviewed-partial**.

### M15-023

[Pinned source lines 848–848](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L848-L848) · [`crates/languages/samueldb-language-api/src/surface/vector_search.rs`](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#master-clause-reconciliation-r117-m15-023) · **Reviewed-partial**.

### M15-024

[Pinned source lines 849–849](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L849-L849) · [`crates/languages/samueldb-language-api/src/surface/spatial.rs`](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#master-clause-reconciliation-r117-m15-024) · **Reviewed-partial**.

### M15-031

[Pinned source lines 860–860](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L860-L860) · [`crates/languages/samueldb-language-api/src/surface/expression.rs`](../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#master-clause-reconciliation-r117-m15-031) · **Reviewed-partial**.

### M15-034

[Pinned source lines 863–863](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L863-L863) · [`crates/languages/samueldb-language-api/src/surface/time_series.rs`](../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md#master-clause-reconciliation-r117-m15-034) · **Reviewed-partial**.

### M15-036

[Pinned source lines 865–865](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L865-L865) · [`crates/languages/samueldb-sdl/src/lowering.rs`](../../crates/languages/samueldb-sdl/src/lowering.contract.md#master-clause-reconciliation-r117-m15-036) · **Reviewed-partial**.

### M15-037

[Pinned source lines 866–866](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L866-L866) · [`crates/languages/samueldb-sdl/src/lib.rs`](../../crates/languages/samueldb-sdl/src/lib.contract.md#master-clause-reconciliation-r117-m15-037) · **Reviewed-partial**.

### M15-038

[Pinned source lines 867–867](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L867-L867) · [`crates/languages/samueldb-sdl/src/ast/statement.rs`](../../crates/languages/samueldb-sdl/src/ast/statement.contract.md#master-clause-reconciliation-r117-m15-038) · **Reviewed-partial**.

### M15-039

[Pinned source lines 868–868](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L868-L868) · [`crates/languages/samueldb-language-api/src/diagnostics.rs`](../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#master-clause-reconciliation-r117-m15-039) · **Reviewed-partial**.

## Operational and security interfaces

### M21-003

[Pinned source lines 1082–1082](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1082-L1082) · [`crates/samueldb-governance/src/lineage.rs`](../../crates/samueldb-governance/src/lineage.contract.md#master-clause-reconciliation-r117-m21-003) · **Reviewed-partial**.

### M21-004

[Pinned source lines 1083–1083](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1083-L1083) · [`crates/samueldb-governance/src/provenance.rs`](../../crates/samueldb-governance/src/provenance.contract.md#master-clause-reconciliation-r117-m21-004) · **Reviewed-partial**.

### M21-005

[Pinned source lines 1084–1084](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1084-L1084) · [`crates/samueldb-governance/src/classification.rs`](../../crates/samueldb-governance/src/classification.contract.md#master-clause-reconciliation-r117-m21-005) · **Reviewed-partial**.

### M21-006

[Pinned source lines 1085–1085](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1085-L1085) · [`crates/samueldb-governance/src/quality.rs`](../../crates/samueldb-governance/src/quality.contract.md#master-clause-reconciliation-r117-m21-006) · **Reviewed-partial**.

### M21-009

[Pinned source lines 1088–1088](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1088-L1088) · [`crates/samueldb-governance/src/residency.rs`](../../crates/samueldb-governance/src/residency.contract.md#master-clause-reconciliation-r117-m21-009) · **Reviewed-partial**.

### M21-011

[Pinned source lines 1090–1090](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1090-L1090) · [`crates/samueldb-security/src/privacy.rs`](../../crates/samueldb-security/src/privacy.contract.md#master-clause-reconciliation-r117-m21-011) · **Reviewed-partial**.

### M22-006

[Pinned source lines 1104–1104](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1104-L1104) · [`crates/samueldb-extension-api/src/compatibility.rs`](../../crates/samueldb-extension-api/src/compatibility.contract.md#master-clause-reconciliation-r117-m22-006) · **Reviewed-partial**.

### M22-008

[Pinned source lines 1106–1106](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1106-L1106) · [`crates/samueldb-extension-api/src/manifest.rs`](../../crates/samueldb-extension-api/src/manifest.contract.md#master-clause-reconciliation-r117-m22-008) · **Reviewed-partial**.

### M24-003

[Pinned source lines 1141–1141](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1141-L1141) · [`crates/samueldb-observability/src/metrics.rs`](../../crates/samueldb-observability/src/metrics.contract.md#master-clause-reconciliation-r117-m24-003) · **Reviewed-partial**.

### M24-004

[Pinned source lines 1142–1142](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1142-L1142) · [`crates/samueldb-observability/src/tracing.rs`](../../crates/samueldb-observability/src/tracing.contract.md#master-clause-reconciliation-r117-m24-004) · **Reviewed-partial**.

### M24-013

[Pinned source lines 1151–1151](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1151-L1151) · [`crates/samueldb-observability/src/health.rs`](../../crates/samueldb-observability/src/health.contract.md#master-clause-reconciliation-r117-m24-013) · **Reviewed-partial**.

### M24-016

[Pinned source lines 1156–1156](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1156-L1156) · [`crates/samueldb-observability/src/redaction.rs`](../../crates/samueldb-observability/src/redaction.contract.md#master-clause-reconciliation-r117-m24-016) · **Reviewed-partial**.

### M25-009

[Pinned source lines 1169–1169](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1169-L1169) · [`crates/samueldb-cli/src/commands/backup.rs`](../../crates/samueldb-cli/src/commands/backup.contract.md#master-clause-reconciliation-r117-m25-009) · **Reviewed-partial**.

### M25-010

[Pinned source lines 1170–1170](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1170-L1170) · [`crates/samueldb-cli/src/commands/restore.rs`](../../crates/samueldb-cli/src/commands/restore.contract.md#master-clause-reconciliation-r117-m25-010) · **Reviewed-partial**.

### M26-008

[Pinned source lines 1188–1188](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1188-L1188) · [`crates/samueldb-protocol/src/version.rs`](../../crates/samueldb-protocol/src/version.contract.md#master-clause-reconciliation-r117-m26-008) · **Reviewed-partial**.

### M27-013

[Pinned source lines 1215–1215](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1215-L1215) · [`sdks/rust/src/lib.rs`](../../sdks/rust/src/lib.contract.md#master-clause-reconciliation-r117-m27-013) · **Reviewed-partial**.

### M27-014

[Pinned source lines 1217–1217](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1217-L1217) · [`crates/samueldb-protocol/src/negotiation.rs`](../../crates/samueldb-protocol/src/negotiation.contract.md#master-clause-reconciliation-r117-m27-014) · **Reviewed-partial**.

### M51-007

[Pinned source lines 3011–3011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3011-L3011) · [`crates/samueldb-extension-api/src/version.rs`](../../crates/samueldb-extension-api/src/version.contract.md#master-clause-reconciliation-r117-m51-007) · **Reviewed-partial**.

## Verification criteria

### M40-007

[Pinned source lines 2808–2808](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2808-L2808) · [`tests/integration/numeric_extended_profiles.rs`](../../tests/integration/numeric_extended_profiles.contract.md#master-clause-reconciliation-r117-m40-007) · **Reviewed-partial**.

### M40-009

[Pinned source lines 2810–2810](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2810-L2810) · [`fuzz/fuzz_targets/numeric_parse.rs`](../../fuzz/fuzz_targets/numeric_parse.contract.md#master-clause-reconciliation-r117-m40-009) · **Reviewed-partial**.

### M40-010

[Pinned source lines 2811–2811](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2811-L2811) · [`tests/integration/numeric_roundtrip.rs`](../../tests/integration/numeric_roundtrip.contract.md#master-clause-reconciliation-r117-m40-010) · **Reviewed-partial**.

### M41-004

[Pinned source lines 2826–2826](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2826-L2826) · [`tests/fault/process_crash.rs`](../../tests/fault/process_crash.contract.md#master-clause-reconciliation-r117-m41-004) · **Reviewed-partial**.

### M41-010

[Pinned source lines 2832–2832](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2832-L2832) · [`tests/integration/storage_reorganization_and_repair.rs`](../../tests/integration/storage_reorganization_and_repair.contract.md#master-clause-reconciliation-r117-m41-010) · **Reviewed-partial**.

### M41-013

[Pinned source lines 2835–2835](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2835-L2835) · [`tests/fault/storage_failure.rs`](../../tests/fault/storage_failure.contract.md#master-clause-reconciliation-r117-m41-013) · **Reviewed-partial**.

### M42-007

[Pinned source lines 2846–2846](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2846-L2846) · [`tests/integration/idempotency_and_delivery_receipts.rs`](../../tests/integration/idempotency_and_delivery_receipts.contract.md#master-clause-reconciliation-r117-m42-007) · **Reviewed-partial**.

### M42-009

[Pinned source lines 2848–2848](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2848-L2848) · [`examples/transactions/src/main.rs`](../../examples/transactions/src/main.contract.md#master-clause-reconciliation-r117-m42-009) · **Reviewed-partial**.

### M42-010

[Pinned source lines 2849–2849](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2849-L2849) · [`tests/integration/isolation.rs`](../../tests/integration/isolation.contract.md#master-clause-reconciliation-r117-m42-010) · **Reviewed-partial**.

### M43-006

[Pinned source lines 2862–2862](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2862-L2862) · [`tests/integration/frontier_and_membership.rs`](../../tests/integration/frontier_and_membership.contract.md#master-clause-reconciliation-r117-m43-006) · **Reviewed-partial**.

### M43-010

[Pinned source lines 2866–2866](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2866-L2866) · [`tests/fault/distributed_prepared_recovery.rs`](../../tests/fault/distributed_prepared_recovery.contract.md#master-clause-reconciliation-r117-m43-010) · **Reviewed-partial**.

### M43-012

[Pinned source lines 2868–2868](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2868-L2868) · [`tests/integration/backup_restore.rs`](../../tests/integration/backup_restore.contract.md#master-clause-reconciliation-r117-m43-012) · **Reviewed-partial**.

### M44-004

[Pinned source lines 2876–2876](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2876-L2876) · [`tests/security/tenant_isolation.rs`](../../tests/security/tenant_isolation.contract.md#master-clause-reconciliation-r117-m44-004) · **Reviewed-partial**.

### M44-008

[Pinned source lines 2880–2880](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2880-L2880) · [`tests/fault/protected_storage.rs`](../../tests/fault/protected_storage.contract.md#master-clause-reconciliation-r117-m44-008) · **Reviewed-partial**.

### M44-010

[Pinned source lines 2882–2882](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2882-L2882) · [`tests/integration/outbox_interchange_and_federation.rs`](../../tests/integration/outbox_interchange_and_federation.contract.md#master-clause-reconciliation-r117-m44-010) · **Reviewed-partial**.

### M45-003

[Pinned source lines 2890–2890](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2890-L2890) · [`fuzz/fuzz_targets/encoding_decode.rs`](../../fuzz/fuzz_targets/encoding_decode.contract.md#master-clause-reconciliation-r117-m45-003) · **Reviewed-partial**.

### M50-012

[Pinned source lines 2992–2992](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2992-L2992) · [`tests/integration/operational_interfaces.rs`](../../tests/integration/operational_interfaces.contract.md#master-clause-reconciliation-r117-m50-012) · **Reviewed-partial**.

### M50-015

[Pinned source lines 2995–2995](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2995-L2995) · [`tests/compatibility/driver_protocol.rs`](../../tests/compatibility/driver_protocol.contract.md#master-clause-reconciliation-r117-m50-015) · **Reviewed-partial**.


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
| Behaviour | L429: Operational and security interfaces | Review section |
| Integration | L7: literal candidate | Review context |
| Concurrency | L31: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L79: literal candidate | Review context |
| Security | L429: Operational and security interfaces | Review section |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L51: literal candidate | Review context |
| Serialization | L197: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L503: Verification criteria | Review section |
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
