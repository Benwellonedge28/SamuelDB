---
document_id: "SDB-DOC-BA5A54E3B9E22869777C"
title: "SamuelDB · Pinned master clause reconciliation, second depth wave"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two"
contract_level: 3
design_path: "docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "cf63ebf54f45a4ce7886ae56486a989ec9b8e9752e4a4210f9cfd8051525d3be"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d0401459c6d0169df74b05724c66a9a28027a737420c681488f9e882bf19f95a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Pinned master clause reconciliation, second depth wave

**Revision 118 · design only.** 142 exact planned Rust companions gain a concrete normative decision tied to a distinct source clause. This crosswalk is anchored to the existing pinned master edition, not a new repository snapshot or the user's later design discussion. Together with [Revision 117](448-r117-pinned-master-clause-reconciliation.md), this reconciliation wave now covers 278 distinct clause/companion pairs. Each touched ledger entry remains Reviewed-partial. All runtime checks are **NotRun**.

## Scope and use

Each entry names one source range, the exact owning or implementing file boundary, and the refinement. These decisions narrow an implementation choice about canonical representation, gating, execution order, evidence or ownership. They do not transfer authority to the recipient, grant a later profile implicitly, or certify every implication of the source clause. For older generic aspirations and later named profiles, the exact local profile and explicit supersession are controlling. A source section's product ambition is not itself a qualified behavior.

Treat this as additional evidence for P099, not acceptance for P100. The normalized source inventory still has 1,403 clauses: 1,334 **Reviewed-partial**, 16 **Pending**, 5 **Supersession**, and 48 **Deferred**. No entry was promoted, and no source byte, source range, historical classification or previous decision link was removed. See the [ledger](depth-audit/README.md), [failure-decision register](447-r116-complete-failure-decision-register.md), [build handoff index](443-r112-complete-build-handoffs-and-failure-decisions.md#all-active-file-build-handoffs), and [all-file evidence index](438-r107-complete-signoff-evidence-register.md#all-active-file-evidence-links). Scenario, sign-off, build handoff and failure coverage remain complete for all 669 active planned Rust paths.

## Important boundaries

- A named consistency or durability guarantee requires exact same-profile evidence, and a scope change can block a new dispatch even when the data bytes still match.
- Recovery, replica and stream boundaries keep original known/unknown decisions separate from acknowledgements, apply observations and customer-visible output.
- Finite resources do not change exact value semantics. An unsupported or underfunded implementation path refuses rather than truncating an exact result.

## Clause-to-contract register

## Transactions and distributed authority

### M05-026

[Pinned source lines 116–116](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L116-L116) · [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#master-clause-reconciliation-r118-m05-026) · **Reviewed-partial**.

### M14-005

[Pinned source lines 703–703](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L703-L703) · [`crates/samueldb-transaction/src/transaction.rs`](../../crates/samueldb-transaction/src/transaction.contract.md#master-clause-reconciliation-r118-m14-005) · **Reviewed-partial**.

### M14-017

[Pinned source lines 715–715](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L715-L715) · [`crates/samueldb-core/src/lifecycle.rs`](../../crates/samueldb-core/src/lifecycle.contract.md#master-clause-reconciliation-r118-m14-017) · **Reviewed-partial**.

### M14-018

[Pinned source lines 716–716](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L716-L716) · [`crates/samueldb-cdc/src/change_record.rs`](../../crates/samueldb-cdc/src/change_record.contract.md#master-clause-reconciliation-r118-m14-018) · **Reviewed-partial**.

### M14-019

[Pinned source lines 717–717](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L717-L717) · [`crates/samueldb-transaction/src/closed_scope.rs`](../../crates/samueldb-transaction/src/closed_scope.contract.md#master-clause-reconciliation-r118-m14-019) · **Reviewed-partial**.

### M14-022

[Pinned source lines 724–724](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L724-L724) · [`crates/samueldb-mvcc/src/lib.rs`](../../crates/samueldb-mvcc/src/lib.contract.md#master-clause-reconciliation-r118-m14-022) · **Reviewed-partial**.

### M14-025

[Pinned source lines 727–727](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L727-L727) · [`crates/samueldb-transaction/src/manager.rs`](../../crates/samueldb-transaction/src/manager.contract.md#master-clause-reconciliation-r118-m14-025) · **Reviewed-partial**.

### M14-029

[Pinned source lines 731–731](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L731-L731) · [`crates/samueldb-mvcc/src/garbage_collection.rs`](../../crates/samueldb-mvcc/src/garbage_collection.contract.md#master-clause-reconciliation-r118-m14-029) · **Reviewed-partial**.

### M14-046

[Pinned source lines 756–756](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L756-L756) · [`crates/samueldb-composition/src/profile/negotiation.rs`](../../crates/samueldb-composition/src/profile/negotiation.contract.md#master-clause-reconciliation-r118-m14-046) · **Reviewed-partial**.

### M14-049

[Pinned source lines 761–761](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L761-L761) · [`crates/samueldb-core/src/database.rs`](../../crates/samueldb-core/src/database.contract.md#master-clause-reconciliation-r118-m14-049) · **Reviewed-partial**.

### M14-052

[Pinned source lines 764–764](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L764-L764) · [`crates/samueldb-stream/src/subscriber.rs`](../../crates/samueldb-stream/src/subscriber.contract.md#master-clause-reconciliation-r118-m14-052) · **Reviewed-partial**.

### M14-054

[Pinned source lines 767–767](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L767-L767) · [`crates/samueldb-composition/src/profile/mod.rs`](../../crates/samueldb-composition/src/profile/mod.contract.md#master-clause-reconciliation-r118-m14-054) · **Reviewed-partial**.

### M14-058

[Pinned source lines 775–775](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L775-L775) · [`crates/samueldb-sync/src/change.rs`](../../crates/samueldb-sync/src/change.contract.md#master-clause-reconciliation-r118-m14-058) · **Reviewed-partial**.

### M14-061

[Pinned source lines 778–778](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L778-L778) · [`crates/samueldb-transaction/src/durability.rs`](../../crates/samueldb-transaction/src/durability.contract.md#master-clause-reconciliation-r118-m14-061) · **Reviewed-partial**.

### M19-004

[Pinned source lines 973–973](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L973-L973) · [`crates/samueldb-cluster/src/discovery.rs`](../../crates/samueldb-cluster/src/discovery.contract.md#master-clause-reconciliation-r118-m19-004) · **Reviewed-partial**.

### M19-005

[Pinned source lines 974–974](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L974-L974) · [`crates/samueldb-distributed/src/partition.rs`](../../crates/samueldb-distributed/src/partition.contract.md#master-clause-reconciliation-r118-m19-005) · **Reviewed-partial**.

### M19-007

[Pinned source lines 976–976](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L976-L976) · [`crates/samueldb-replication/src/apply.rs`](../../crates/samueldb-replication/src/apply.contract.md#master-clause-reconciliation-r118-m19-007) · **Reviewed-partial**.

### M19-009

[Pinned source lines 978–978](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L978-L978) · [`crates/samueldb-cluster/src/health.rs`](../../crates/samueldb-cluster/src/health.contract.md#master-clause-reconciliation-r118-m19-009) · **Reviewed-partial**.

### M19-011

[Pinned source lines 980–980](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L980-L980) · [`crates/samueldb-distributed/src/query.rs`](../../crates/samueldb-distributed/src/query.contract.md#master-clause-reconciliation-r118-m19-011) · **Reviewed-partial**.

### M19-014

[Pinned source lines 983–983](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L983-L983) · [`crates/samueldb-distributed/src/recovery.rs`](../../crates/samueldb-distributed/src/recovery.contract.md#master-clause-reconciliation-r118-m19-014) · **Reviewed-partial**.

### M19-018

[Pinned source lines 992–992](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L992-L992) · [`crates/samueldb-distributed/src/routing.rs`](../../crates/samueldb-distributed/src/routing.contract.md#master-clause-reconciliation-r118-m19-018) · **Reviewed-partial**.

### M19-033

[Pinned source lines 1012–1012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1012-L1012) · [`crates/samueldb-replication/src/repair.rs`](../../crates/samueldb-replication/src/repair.contract.md#master-clause-reconciliation-r118-m19-033) · **Reviewed-partial**.

### M19-034

[Pinned source lines 1013–1013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1013-L1013) · [`crates/samueldb-replication/src/replica.rs`](../../crates/samueldb-replication/src/replica.contract.md#master-clause-reconciliation-r118-m19-034) · **Reviewed-partial**.

### M19-046

[Pinned source lines 1033–1033](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1033-L1033) · [`crates/samueldb-sync/src/checkpoint.rs`](../../crates/samueldb-sync/src/checkpoint.contract.md#master-clause-reconciliation-r118-m19-046) · **Reviewed-partial**.

### M19-048

[Pinned source lines 1035–1035](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1035-L1035) · [`crates/samueldb-sync/src/reconciliation.rs`](../../crates/samueldb-sync/src/reconciliation.contract.md#master-clause-reconciliation-r118-m19-048) · **Reviewed-partial**.

### M19-053

[Pinned source lines 1045–1045](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1045-L1045) · [`crates/samueldb-distributed/src/transaction.rs`](../../crates/samueldb-distributed/src/transaction.contract.md#master-clause-reconciliation-r118-m19-053) · **Reviewed-partial**.

## Types, models and numeric meaning

### M08-016

[Pinned source lines 303–303](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L303-L303) · [`crates/samueldb-types/src/optional.rs`](../../crates/samueldb-types/src/optional.contract.md#master-clause-reconciliation-r118-m08-016) · **Reviewed-partial**.

### M08-048

[Pinned source lines 346–346](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L346-L346) · [`crates/samueldb-types/src/type_descriptor.rs`](../../crates/samueldb-types/src/type_descriptor.contract.md#master-clause-reconciliation-r118-m08-048) · **Reviewed-partial**.

### M08-053

[Pinned source lines 352–352](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L352-L352) · [`crates/samueldb-types/src/extension.rs`](../../crates/samueldb-types/src/extension.contract.md#master-clause-reconciliation-r118-m08-053) · **Reviewed-partial**.

### M09-010

[Pinned source lines 368–368](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L368-L368) · [`crates/samueldb-model/src/relational/view.rs`](../../crates/samueldb-model/src/relational/view.contract.md#master-clause-reconciliation-r118-m09-010) · **Reviewed-partial**.

### M09-025

[Pinned source lines 389–389](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L389-L389) · [`crates/samueldb-model/src/graph/edge.rs`](../../crates/samueldb-model/src/graph/edge.contract.md#master-clause-reconciliation-r118-m09-025) · **Reviewed-partial**.

### M09-033

[Pinned source lines 400–400](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L400-L400) · [`crates/samueldb-model/src/key_value/entry.rs`](../../crates/samueldb-model/src/key_value/entry.contract.md#master-clause-reconciliation-r118-m09-033) · **Reviewed-partial**.

### M09-035

[Pinned source lines 402–402](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L402-L402) · [`crates/samueldb-model/src/key_value/mod.rs`](../../crates/samueldb-model/src/key_value/mod.contract.md#master-clause-reconciliation-r118-m09-035) · **Reviewed-partial**.

### M09-038

[Pinned source lines 408–408](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L408-L408) · [`crates/samueldb-model/src/timeseries/timestamp.rs`](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#master-clause-reconciliation-r118-m09-038) · **Reviewed-partial**.

### M09-056

[Pinned source lines 432–432](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L432-L432) · [`crates/samueldb-model/src/tensor/tensor.rs`](../../crates/samueldb-model/src/tensor/tensor.contract.md#master-clause-reconciliation-r118-m09-056) · **Reviewed-partial**.

### M09-060

[Pinned source lines 439–439](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L439-L439) · [`crates/samueldb-model/src/scientific/measurement.rs`](../../crates/samueldb-model/src/scientific/measurement.contract.md#master-clause-reconciliation-r118-m09-060) · **Reviewed-partial**.

### M09-074

[Pinned source lines 458–458](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L458-L458) · [`crates/samueldb-model/src/lib.rs`](../../crates/samueldb-model/src/lib.contract.md#master-clause-reconciliation-r118-m09-074) · **Reviewed-partial**.

### M10-006

[Pinned source lines 476–476](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L476-L476) · [`crates/samueldb-numeric/src/bigint.rs`](../../crates/samueldb-numeric/src/bigint.contract.md#master-clause-reconciliation-r118-m10-006) · **Reviewed-partial**.

### M10-023

[Pinned source lines 498–498](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L498-L498) · [`crates/samueldb-numeric/src/rounding.rs`](../../crates/samueldb-numeric/src/rounding.contract.md#master-clause-reconciliation-r118-m10-023) · **Reviewed-partial**.

### M10-051

[Pinned source lines 541–541](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L541-L541) · [`crates/samueldb-numeric/src/expression.rs`](../../crates/samueldb-numeric/src/expression.contract.md#master-clause-reconciliation-r118-m10-051) · **Reviewed-partial**.

### M10-057

[Pinned source lines 550–550](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L550-L550) · [`crates/samueldb-numeric/src/interval.rs`](../../crates/samueldb-numeric/src/interval.contract.md#master-clause-reconciliation-r118-m10-057) · **Reviewed-partial**.

### M10-066

[Pinned source lines 562–562](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L562-L562) · [`crates/samueldb-numeric/src/arithmetic.rs`](../../crates/samueldb-numeric/src/arithmetic.contract.md#master-clause-reconciliation-r118-m10-066) · **Reviewed-partial**.

### M11-007

[Pinned source lines 585–585](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L585-L585) · [`crates/samueldb-encoding/src/composite_encoding.rs`](../../crates/samueldb-encoding/src/composite_encoding.contract.md#master-clause-reconciliation-r118-m11-007) · **Reviewed-partial**.

### M11-011

[Pinned source lines 589–589](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L589-L589) · [`crates/samueldb-encoding/src/checksum.rs`](../../crates/samueldb-encoding/src/checksum.contract.md#master-clause-reconciliation-r118-m11-011) · **Reviewed-partial**.

### M11-014

[Pinned source lines 592–592](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L592-L592) · [`crates/samueldb-encoding/src/compatibility.rs`](../../crates/samueldb-encoding/src/compatibility.contract.md#master-clause-reconciliation-r118-m11-014) · **Reviewed-partial**.

### M31-015

[Pinned source lines 1295–1295](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1295-L1295) · [`crates/samueldb-model/src/scientific/mod.rs`](../../crates/samueldb-model/src/scientific/mod.contract.md#master-clause-reconciliation-r118-m31-015) · **Reviewed-partial**.

## Physical storage and recoverability

### M12-006

[Pinned source lines 616–616](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L616-L616) · [`crates/samueldb-storage-native/src/manifest.rs`](../../crates/samueldb-storage-native/src/manifest.contract.md#master-clause-reconciliation-r118-m12-006) · **Reviewed-partial**.

### M12-012

[Pinned source lines 622–622](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L622-L622) · [`crates/samueldb-storage-native/src/io.rs`](../../crates/samueldb-storage-native/src/io.contract.md#master-clause-reconciliation-r118-m12-012) · **Reviewed-partial**.

### M12-013

[Pinned source lines 623–623](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L623-L623) · [`crates/samueldb-storage-native/src/recovery.rs`](../../crates/samueldb-storage-native/src/recovery.contract.md#master-clause-reconciliation-r118-m12-013) · **Reviewed-partial**.

### M12-018

[Pinned source lines 633–633](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L633-L633) · [`crates/samueldb-storage-lsm/src/run.rs`](../../crates/samueldb-storage-lsm/src/run.contract.md#master-clause-reconciliation-r118-m12-018) · **Reviewed-partial**.

### M12-019

[Pinned source lines 634–634](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L634-L634) · [`crates/samueldb-storage-btree/src/tree.rs`](../../crates/samueldb-storage-btree/src/tree.contract.md#master-clause-reconciliation-r118-m12-019) · **Reviewed-partial**.

### M13-005

[Pinned source lines 678–678](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L678-L678) · [`crates/samueldb-storage-lsm/src/compaction.rs`](../../crates/samueldb-storage-lsm/src/compaction.contract.md#master-clause-reconciliation-r118-m13-005) · **Reviewed-partial**.

### M13-009

[Pinned source lines 682–682](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L682-L682) · [`crates/samueldb-checkpoint/src/coordinator.rs`](../../crates/samueldb-checkpoint/src/coordinator.contract.md#master-clause-reconciliation-r118-m13-009) · **Reviewed-partial**.

### M13-014

[Pinned source lines 687–687](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L687-L687) · [`crates/samueldb-storage-native/src/protected_frame.rs`](../../crates/samueldb-storage-native/src/protected_frame.contract.md#master-clause-reconciliation-r118-m13-014) · **Reviewed-partial**.

### M14-034

[Pinned source lines 741–741](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L741-L741) · [`crates/samueldb-wal/src/record.rs`](../../crates/samueldb-wal/src/record.contract.md#master-clause-reconciliation-r118-m14-034) · **Reviewed-partial**.

### M14-036

[Pinned source lines 743–743](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L743-L743) · [`crates/samueldb-wal/src/sequence.rs`](../../crates/samueldb-wal/src/sequence.contract.md#master-clause-reconciliation-r118-m14-036) · **Reviewed-partial**.

### M14-037

[Pinned source lines 744–744](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L744-L744) · [`crates/samueldb-wal/src/validation.rs`](../../crates/samueldb-wal/src/validation.contract.md#master-clause-reconciliation-r118-m14-037) · **Reviewed-partial**.

### M14-038

[Pinned source lines 745–745](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L745-L745) · [`crates/samueldb-wal/src/writer.rs`](../../crates/samueldb-wal/src/writer.contract.md#master-clause-reconciliation-r118-m14-038) · **Reviewed-partial**.

### M14-041

[Pinned source lines 748–748](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L748-L748) · [`crates/samueldb-recovery/src/replay.rs`](../../crates/samueldb-recovery/src/replay.contract.md#master-clause-reconciliation-r118-m14-041) · **Reviewed-partial**.

### M14-044

[Pinned source lines 751–751](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L751-L751) · [`crates/samueldb-recovery/src/analysis.rs`](../../crates/samueldb-recovery/src/analysis.contract.md#master-clause-reconciliation-r118-m14-044) · **Reviewed-partial**.

### M23-003

[Pinned source lines 1122–1122](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1122-L1122) · [`crates/samueldb-backup/src/incremental.rs`](../../crates/samueldb-backup/src/incremental.contract.md#master-clause-reconciliation-r118-m23-003) · **Reviewed-partial**.

### M23-006

[Pinned source lines 1125–1125](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1125-L1125) · [`crates/samueldb-backup/src/backup.rs`](../../crates/samueldb-backup/src/backup.contract.md#master-clause-reconciliation-r118-m23-006) · **Reviewed-partial**.

### M23-008

[Pinned source lines 1127–1127](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1127-L1127) · [`crates/samueldb-backup/src/point_in_time.rs`](../../crates/samueldb-backup/src/point_in_time.contract.md#master-clause-reconciliation-r118-m23-008) · **Reviewed-partial**.

### M23-009

[Pinned source lines 1128–1128](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1128-L1128) · [`crates/samueldb-backup/src/distributed_cut.rs`](../../crates/samueldb-backup/src/distributed_cut.contract.md#master-clause-reconciliation-r118-m23-009) · **Reviewed-partial**.

### M23-010

[Pinned source lines 1129–1129](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1129-L1129) · [`crates/samueldb-backup/src/protected_cut.rs`](../../crates/samueldb-backup/src/protected_cut.contract.md#master-clause-reconciliation-r118-m23-010) · **Reviewed-partial**.

### M23-012

[Pinned source lines 1131–1131](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1131-L1131) · [`crates/samueldb-backup/src/restore.rs`](../../crates/samueldb-backup/src/restore.contract.md#master-clause-reconciliation-r118-m23-012) · **Reviewed-partial**.

## Query, metadata and index semantics

### M09-004

[Pinned source lines 362–362](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L362-L362) · [`crates/samueldb-schema/src/field.rs`](../../crates/samueldb-schema/src/field.contract.md#master-clause-reconciliation-r118-m09-004) · **Reviewed-partial**.

### M09-005

[Pinned source lines 363–363](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L363-L363) · [`crates/samueldb-schema/src/validation.rs`](../../crates/samueldb-schema/src/validation.contract.md#master-clause-reconciliation-r118-m09-005) · **Reviewed-partial**.

### M09-039

[Pinned source lines 409–409](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L409-L409) · [`crates/samueldb-query/src/execution/time_buckets.rs`](../../crates/samueldb-query/src/execution/time_buckets.contract.md#master-clause-reconciliation-r118-m09-039) · **Reviewed-partial**.

### M09-054

[Pinned source lines 430–430](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L430-L430) · [`crates/samueldb-query/src/execution/tensor_slice.rs`](../../crates/samueldb-query/src/execution/tensor_slice.contract.md#master-clause-reconciliation-r118-m09-054) · **Reviewed-partial**.

### M09-065

[Pinned source lines 448–448](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L448-L448) · [`crates/samueldb-catalog/src/metadata.rs`](../../crates/samueldb-catalog/src/metadata.contract.md#master-clause-reconciliation-r118-m09-065) · **Reviewed-partial**.

### M09-072

[Pinned source lines 455–455](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L455-L455) · [`crates/samueldb-query/src/logical_plan.rs`](../../crates/samueldb-query/src/logical_plan.contract.md#master-clause-reconciliation-r118-m09-072) · **Reviewed-partial**.

### M16-001

[Pinned source lines 873–873](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L873-L873) · [`crates/samueldb-index-api/src/index_provider.rs`](../../crates/samueldb-index-api/src/index_provider.contract.md#master-clause-reconciliation-r118-m16-001) · **Reviewed-partial**.

### M16-003

[Pinned source lines 877–877](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L877-L877) · [`crates/samueldb-index-hash/src/lib.rs`](../../crates/samueldb-index-hash/src/lib.contract.md#master-clause-reconciliation-r118-m16-003) · **Reviewed-partial**.

### M16-004

[Pinned source lines 878–878](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L878-L878) · [`crates/samueldb-index-btree/src/lib.rs`](../../crates/samueldb-index-btree/src/lib.contract.md#master-clause-reconciliation-r118-m16-004) · **Reviewed-partial**.

### M16-005

[Pinned source lines 879–879](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L879-L879) · [`crates/samueldb-index-inverted/src/lib.rs`](../../crates/samueldb-index-inverted/src/lib.contract.md#master-clause-reconciliation-r118-m16-005) · **Reviewed-partial**.

### M16-007

[Pinned source lines 881–881](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L881-L881) · [`crates/samueldb-index-vector/src/lib.rs`](../../crates/samueldb-index-vector/src/lib.contract.md#master-clause-reconciliation-r118-m16-007) · **Reviewed-partial**.

### M16-010

[Pinned source lines 886–886](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L886-L886) · [`crates/samueldb-index-spatial/src/lib.rs`](../../crates/samueldb-index-spatial/src/lib.contract.md#master-clause-reconciliation-r118-m16-010) · **Reviewed-partial**.

### M17-003

[Pinned source lines 910–910](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L910-L910) · [`crates/samueldb-adaptive/src/observation.rs`](../../crates/samueldb-adaptive/src/observation.contract.md#master-clause-reconciliation-r118-m17-003) · **Reviewed-partial**.

### M17-013

[Pinned source lines 923–923](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L923-L923) · [`crates/samueldb-adaptive/src/index_advisor.rs`](../../crates/samueldb-adaptive/src/index_advisor.contract.md#master-clause-reconciliation-r118-m17-013) · **Reviewed-partial**.

### M17-014

[Pinned source lines 924–924](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L924-L924) · [`crates/samueldb-adaptive/src/storage_advisor.rs`](../../crates/samueldb-adaptive/src/storage_advisor.contract.md#master-clause-reconciliation-r118-m17-014) · **Reviewed-partial**.

### M17-015

[Pinned source lines 925–925](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L925-L925) · [`crates/samueldb-adaptive/src/partition_advisor.rs`](../../crates/samueldb-adaptive/src/partition_advisor.contract.md#master-clause-reconciliation-r118-m17-015) · **Reviewed-partial**.

### M17-016

[Pinned source lines 926–926](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L926-L926) · [`crates/samueldb-adaptive/src/compression_advisor.rs`](../../crates/samueldb-adaptive/src/compression_advisor.contract.md#master-clause-reconciliation-r118-m17-016) · **Reviewed-partial**.

### M17-017

[Pinned source lines 927–927](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L927-L927) · [`crates/samueldb-adaptive/src/cache_advisor.rs`](../../crates/samueldb-adaptive/src/cache_advisor.contract.md#master-clause-reconciliation-r118-m17-017) · **Reviewed-partial**.

### M17-022

[Pinned source lines 936–936](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L936-L936) · [`crates/samueldb-adaptive/src/recommendation.rs`](../../crates/samueldb-adaptive/src/recommendation.contract.md#master-clause-reconciliation-r118-m17-022) · **Reviewed-partial**.

### M17-024

[Pinned source lines 939–939](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L939-L939) · [`crates/samueldb-adaptive/src/policy.rs`](../../crates/samueldb-adaptive/src/policy.contract.md#master-clause-reconciliation-r118-m17-024) · **Reviewed-partial**.

## Language and semantic adapters

### M15-001

[Pinned source lines 789–789](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L789-L789) · [`crates/languages/samueldb-language-api/src/lib.rs`](../../crates/languages/samueldb-language-api/src/lib.contract.md#master-clause-reconciliation-r118-m15-001) · **Reviewed-partial**.

### M15-003

[Pinned source lines 793–793](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L793-L793) · [`crates/samueldb-query/src/language/sql/mod.rs`](../../crates/samueldb-query/src/language/sql/mod.contract.md#master-clause-reconciliation-r118-m15-003) · **Reviewed-partial**.

### M15-004

[Pinned source lines 794–794](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L794-L794) · [`crates/languages/samueldb-sdl/src/parser/statement.rs`](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#master-clause-reconciliation-r118-m15-004) · **Reviewed-partial**.

### M15-012

[Pinned source lines 802–802](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L802-L802) · [`crates/samueldb-client/src/client.rs`](../../crates/samueldb-client/src/client.contract.md#master-clause-reconciliation-r118-m15-012) · **Reviewed-partial**.

### M15-014

[Pinned source lines 839–839](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L839-L839) · [`crates/samueldb-query/src/language/sql/parser.rs`](../../crates/samueldb-query/src/language/sql/parser.contract.md#master-clause-reconciliation-r118-m15-014) · **Reviewed-partial**.

### M15-015

[Pinned source lines 840–840](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L840-L840) · [`crates/languages/samueldb-sdl/src/parser/tensor_slice.rs`](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#master-clause-reconciliation-r118-m15-015) · **Reviewed-partial**.

### M15-017

[Pinned source lines 842–842](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L842-L842) · [`crates/samueldb-query/src/language/sql/ast.rs`](../../crates/samueldb-query/src/language/sql/ast.contract.md#master-clause-reconciliation-r118-m15-017) · **Reviewed-partial**.

### M15-022

[Pinned source lines 847–847](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L847-L847) · [`crates/languages/samueldb-sdl/src/parser/graph.rs`](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#master-clause-reconciliation-r118-m15-022) · **Reviewed-partial**.

### M15-025

[Pinned source lines 850–850](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L850-L850) · [`crates/languages/samueldb-sdl/src/parser/subscription.rs`](../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md#master-clause-reconciliation-r118-m15-025) · **Reviewed-partial**.

### M15-026

[Pinned source lines 851–851](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L851-L851) · [`crates/languages/samueldb-language-api/src/request.rs`](../../crates/languages/samueldb-language-api/src/request.contract.md#master-clause-reconciliation-r118-m15-026) · **Reviewed-partial**.

### M15-030

[Pinned source lines 858–858](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L858-L858) · [`crates/languages/samueldb-language-api/src/surface/mod.rs`](../../crates/languages/samueldb-language-api/src/surface/mod.contract.md#master-clause-reconciliation-r118-m15-030) · **Reviewed-partial**.

### M15-033

[Pinned source lines 862–862](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L862-L862) · [`crates/samueldb-query/src/language/sql/validation.rs`](../../crates/samueldb-query/src/language/sql/validation.contract.md#master-clause-reconciliation-r118-m15-033) · **Reviewed-partial**.

### M15-035

[Pinned source lines 864–864](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L864-L864) · [`crates/languages/samueldb-sdl/src/parser/temporal.rs`](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#master-clause-reconciliation-r118-m15-035) · **Reviewed-partial**.

### M15-040

[Pinned source lines 869–869](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L869-L869) · [`crates/samueldb-server/src/request.rs`](../../crates/samueldb-server/src/request.contract.md#master-clause-reconciliation-r118-m15-040) · **Reviewed-partial**.

### M28-002

[Pinned source lines 1223–1223](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1223-L1223) · [`crates/samueldb-cli/src/main.rs`](../../crates/samueldb-cli/src/main.contract.md#master-clause-reconciliation-r118-m28-002) · **Reviewed-partial**.

### M29-008

[Pinned source lines 1246–1246](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1246-L1246) · [`crates/languages/samueldb-language-api/src/frontend.rs`](../../crates/languages/samueldb-language-api/src/frontend.contract.md#master-clause-reconciliation-r118-m29-008) · **Reviewed-partial**.

### M51-004

[Pinned source lines 3008–3008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3008-L3008) · [`crates/languages/samueldb-sdl/src/lexer/mod.rs`](../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md#master-clause-reconciliation-r118-m51-004) · **Reviewed-partial**.

## Operational and security interfaces

### M20-003

[Pinned source lines 1057–1057](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1057-L1057) · [`crates/samueldb-security/src/principal.rs`](../../crates/samueldb-security/src/principal.contract.md#master-clause-reconciliation-r118-m20-003) · **Reviewed-partial**.

### M20-006

[Pinned source lines 1060–1060](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1060-L1060) · [`crates/samueldb-security/src/policy_expression.rs`](../../crates/samueldb-security/src/policy_expression.contract.md#master-clause-reconciliation-r118-m20-006) · **Reviewed-partial**.

### M20-007

[Pinned source lines 1061–1061](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1061-L1061) · [`crates/samueldb-security/src/permission.rs`](../../crates/samueldb-security/src/permission.contract.md#master-clause-reconciliation-r118-m20-007) · **Reviewed-partial**.

### M20-010

[Pinned source lines 1064–1064](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1064-L1064) · [`crates/samueldb-security/src/masking.rs`](../../crates/samueldb-security/src/masking.contract.md#master-clause-reconciliation-r118-m20-010) · **Reviewed-partial**.

### M20-011

[Pinned source lines 1065–1065](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1065-L1065) · [`crates/samueldb-security/src/encryption.rs`](../../crates/samueldb-security/src/encryption.contract.md#master-clause-reconciliation-r118-m20-011) · **Reviewed-partial**.

### M20-014

[Pinned source lines 1068–1068](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1068-L1068) · [`crates/samueldb-security/src/key_registry.rs`](../../crates/samueldb-security/src/key_registry.contract.md#master-clause-reconciliation-r118-m20-014) · **Reviewed-partial**.

### M20-016

[Pinned source lines 1070–1070](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1070-L1070) · [`crates/samueldb-security/src/audit.rs`](../../crates/samueldb-security/src/audit.contract.md#master-clause-reconciliation-r118-m20-016) · **Reviewed-partial**.

### M21-008

[Pinned source lines 1087–1087](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1087-L1087) · [`crates/samueldb-governance/src/retention.rs`](../../crates/samueldb-governance/src/retention.contract.md#master-clause-reconciliation-r118-m21-008) · **Reviewed-partial**.

### M22-004

[Pinned source lines 1102–1102](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1102-L1102) · [`crates/samueldb-extension-api/src/capability.rs`](../../crates/samueldb-extension-api/src/capability.contract.md#master-clause-reconciliation-r118-m22-004) · **Reviewed-partial**.

### M22-007

[Pinned source lines 1105–1105](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1105-L1105) · [`crates/samueldb-extension-api/src/pure_validation.rs`](../../crates/samueldb-extension-api/src/pure_validation.contract.md#master-clause-reconciliation-r118-m22-007) · **Reviewed-partial**.

### M22-009

[Pinned source lines 1107–1107](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1107-L1107) · [`crates/samueldb-registry/src/registration.rs`](../../crates/samueldb-registry/src/registration.contract.md#master-clause-reconciliation-r118-m22-009) · **Reviewed-partial**.

### M22-010

[Pinned source lines 1109–1109](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1109-L1109) · [`crates/samueldb-extension-api/src/extension.rs`](../../crates/samueldb-extension-api/src/extension.contract.md#master-clause-reconciliation-r118-m22-010) · **Reviewed-partial**.

### M24-002

[Pinned source lines 1140–1140](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1140-L1140) · [`crates/samueldb-observability/src/logging.rs`](../../crates/samueldb-observability/src/logging.contract.md#master-clause-reconciliation-r118-m24-002) · **Reviewed-partial**.

### M24-014

[Pinned source lines 1152–1152](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1152-L1152) · [`crates/samueldb-observability/src/diagnostics.rs`](../../crates/samueldb-observability/src/diagnostics.contract.md#master-clause-reconciliation-r118-m24-014) · **Reviewed-partial**.

### M25-005

[Pinned source lines 1165–1165](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1165-L1165) · [`crates/samueldb-cli/src/commands/user.rs`](../../crates/samueldb-cli/src/commands/user.contract.md#master-clause-reconciliation-r118-m25-005) · **Reviewed-partial**.

### M25-007

[Pinned source lines 1167–1167](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1167-L1167) · [`crates/samueldb-cli/src/commands/schema.rs`](../../crates/samueldb-cli/src/commands/schema.contract.md#master-clause-reconciliation-r118-m25-007) · **Reviewed-partial**.

### M26-002

[Pinned source lines 1182–1182](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1182-L1182) · [`crates/samueldb-cli/src/commands/database.rs`](../../crates/samueldb-cli/src/commands/database.contract.md#master-clause-reconciliation-r118-m26-002) · **Reviewed-partial**.

### M26-011

[Pinned source lines 1191–1191](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1191-L1191) · [`apps/samueldb-archive-verify/src/reader.rs`](../../apps/samueldb-archive-verify/src/reader.contract.md#master-clause-reconciliation-r118-m26-011) · **Reviewed-partial**.

### M27-009

[Pinned source lines 1210–1210](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1210-L1210) · [`crates/samueldb-client/src/lib.rs`](../../crates/samueldb-client/src/lib.contract.md#master-clause-reconciliation-r118-m27-009) · **Reviewed-partial**.

### M53-020

[Pinned source lines 3060–3060](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3060-L3060) · [`apps/samueldb-admin/src/workflow_runner.rs`](../../apps/samueldb-admin/src/workflow_runner.contract.md#master-clause-reconciliation-r118-m53-020) · **Reviewed-partial**.

## Verification criteria

### M40-008

[Pinned source lines 2809–2809](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2809-L2809) · [`examples/arbitrary_precision/src/main.rs`](../../examples/arbitrary_precision/src/main.contract.md#master-clause-reconciliation-r118-m40-008) · **Reviewed-partial**.

### M40-012

[Pinned source lines 2813–2813](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2813-L2813) · [`tests/integration/rounded_symbolic_and_ad.rs`](../../tests/integration/rounded_symbolic_and_ad.contract.md#master-clause-reconciliation-r118-m40-012) · **Reviewed-partial**.

### M40-016

[Pinned source lines 2818–2818](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2818-L2818) · [`crates/samueldb-testkit/src/property.rs`](../../crates/samueldb-testkit/src/property.contract.md#master-clause-reconciliation-r118-m40-016) · **Reviewed-partial**.

### M41-012

[Pinned source lines 2834–2834](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2834-L2834) · [`tests/compatibility/storage_formats.rs`](../../tests/compatibility/storage_formats.contract.md#master-clause-reconciliation-r118-m41-012) · **Reviewed-partial**.

### M42-002

[Pinned source lines 2841–2841](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2841-L2841) · [`tests/integration/transaction_atomicity.rs`](../../tests/integration/transaction_atomicity.contract.md#master-clause-reconciliation-r118-m42-002) · **Reviewed-partial**.

### M42-006

[Pinned source lines 2845–2845](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2845-L2845) · [`tests/integration/transaction_boundaries.rs`](../../tests/integration/transaction_boundaries.contract.md#master-clause-reconciliation-r118-m42-006) · **Reviewed-partial**.

### M42-008

[Pinned source lines 2847–2847](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2847-L2847) · [`crates/samueldb-testkit/src/transactions.rs`](../../crates/samueldb-testkit/src/transactions.contract.md#master-clause-reconciliation-r118-m42-008) · **Reviewed-partial**.

### M42-013

[Pinned source lines 2852–2852](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2852-L2852) · [`tests/compatibility/opaque_outcome_adapters.rs`](../../tests/compatibility/opaque_outcome_adapters.contract.md#master-clause-reconciliation-r118-m42-013) · **Reviewed-partial**.

### M43-002

[Pinned source lines 2858–2858](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2858-L2858) · [`tests/fault/network_partition.rs`](../../tests/fault/network_partition.contract.md#master-clause-reconciliation-r118-m43-002) · **Reviewed-partial**.

### M43-004

[Pinned source lines 2860–2860](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2860-L2860) · [`tests/fault/replica_failure.rs`](../../tests/fault/replica_failure.contract.md#master-clause-reconciliation-r118-m43-004) · **Reviewed-partial**.

### M43-007

[Pinned source lines 2863–2863](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2863-L2863) · [`tests/integration/repartitioning_maintenance_and_signals.rs`](../../tests/integration/repartitioning_maintenance_and_signals.contract.md#master-clause-reconciliation-r118-m43-007) · **Reviewed-partial**.

### M43-011

[Pinned source lines 2867–2867](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2867-L2867) · [`tests/integration/distributed_faults.rs`](../../tests/integration/distributed_faults.contract.md#master-clause-reconciliation-r118-m43-011) · **Reviewed-partial**.

### M44-002

[Pinned source lines 2874–2874](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2874-L2874) · [`tests/compatibility/w1_scoped_sessions.rs`](../../tests/compatibility/w1_scoped_sessions.contract.md#master-clause-reconciliation-r118-m44-002) · **Reviewed-partial**.

### M44-006

[Pinned source lines 2878–2878](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2878-L2878) · [`fuzz/fuzz_targets/protocol_decode.rs`](../../fuzz/fuzz_targets/protocol_decode.contract.md#master-clause-reconciliation-r118-m44-006) · **Reviewed-partial**.

### M44-007

[Pinned source lines 2879–2879](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2879-L2879) · [`tests/integration/policy_extension_profiles.rs`](../../tests/integration/policy_extension_profiles.contract.md#master-clause-reconciliation-r118-m44-007) · **Reviewed-partial**.

### M45-008

[Pinned source lines 2895–2895](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2895-L2895) · [`tests/integration/sdl_editor_and_migration_profiles.rs`](../../tests/integration/sdl_editor_and_migration_profiles.contract.md#master-clause-reconciliation-r118-m45-008) · **Reviewed-partial**.

### M49-005

[Pinned source lines 2963–2963](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2963-L2963) · [`tests/integration/advanced_feature_contracts.rs`](../../tests/integration/advanced_feature_contracts.contract.md#master-clause-reconciliation-r118-m49-005) · **Reviewed-partial**.

### M50-016

[Pinned source lines 2996–2996](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2996-L2996) · [`crates/samueldb-testkit/src/fault_injection.rs`](../../crates/samueldb-testkit/src/fault_injection.contract.md#master-clause-reconciliation-r118-m50-016) · **Reviewed-partial**.

### M50-020

[Pinned source lines 3000–3000](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3000-L3000) · [`tests/integration/portability.rs`](../../tests/integration/portability.contract.md#master-clause-reconciliation-r118-m50-020) · **Reviewed-partial**.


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
| Data model | L15: literal candidate | Review context |
| Interfaces | L11: Important boundaries | Review section |
| Behaviour | L441: Operational and security interfaces | Review section |
| Integration | L7: literal candidate | Review context |
| Concurrency | L255: literal candidate | Review context |
| Scalability | L83: literal candidate | Review context |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L23: literal candidate | Review context |
| Security | L441: Operational and security interfaces | Review section |
| Errors | L15: literal candidate | Review context |
| Recovery | L14: literal candidate | Review context |
| Serialization | L193: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L523: Verification criteria | Review section |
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
