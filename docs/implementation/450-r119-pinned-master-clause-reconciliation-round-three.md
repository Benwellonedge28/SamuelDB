---
document_id: "SDB-DOC-66F2C73055FF55BE6144"
title: "SamuelDB · Pinned master clause reconciliation, third depth wave"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three"
contract_level: 3
design_path: "docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "913df1429af8649dda00255ba8c6a559ff2c9f70c3336777afbe0022bc8f6faa"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bf811ef3c4dbe3ec94d66595c858691bd98f7c341240c543dd38dfc2f63fcd6b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Pinned master clause reconciliation, third depth wave

**Revision 119 · design only.** 139 exact planned Rust companions gain a concrete normative decision tied to a distinct source clause. This crosswalk is anchored to the existing pinned master edition, not a new repository snapshot or the user's later design discussion. Together with [Revision 117](448-r117-pinned-master-clause-reconciliation.md) and [Revision 118](449-r118-pinned-master-clause-reconciliation-round-two.md), this reconciliation pass now covers 417 distinct clause/companion pairs. Each touched ledger entry remains Reviewed-partial. All runtime checks are **NotRun**.

## Scope and use

Each entry names one source range, the exact owning or implementing file boundary, and the refinement. These decisions narrow an implementation choice about canonical representation, gating, execution order, evidence or ownership. They do not transfer authority to the recipient, grant a later profile implicitly, or certify every implication of the source clause. For older generic aspirations and later named profiles, the exact local profile and explicit supersession are controlling. A source section's product ambition is not itself a qualified behavior.

Treat this as additional evidence for P099, not acceptance for P100. The normalized source inventory still has 1,403 clauses: 1,334 **Reviewed-partial**, 16 **Pending**, 5 **Supersession**, and 48 **Deferred**. No entry was promoted, and no source byte, source range, historical classification or previous decision link was removed. See the [ledger](depth-audit/README.md), [failure-decision register](447-r116-complete-failure-decision-register.md), [build handoff index](443-r112-complete-build-handoffs-and-failure-decisions.md#all-active-file-build-handoffs), and [all-file evidence index](438-r107-complete-signoff-evidence-register.md#all-active-file-evidence-links). Scenario, sign-off, build handoff and failure coverage remain complete for all 669 active planned Rust paths.

## Important boundaries

- In-process G1-V, synthetic D1C and replicated or edge-connected delivery are separate acquisition and activation paths. Partial eligibility cannot stand in for an admitted profile.
- Provider discovery gives actual target facts, not ownership, semantic parity or settled durability. Qualified proof must match the exact target, operator and current scope.
- A valid scoped resource envelope and a permission to mutate state are separate. Even verified grants cannot supply an authoritative decision, complete closure or a different profile's capabilities.

## Clause-to-contract register

## Transactions and distributed authority

### M18-001

[Pinned source lines 955–955](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L955-L955) · [`crates/samueldb-composition/src/builder.rs`](../../crates/samueldb-composition/src/builder.contract.md#master-clause-reconciliation-r119-m18-001) · **Reviewed-partial**.

### M18-002

[Pinned source lines 957–957](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L957-L957) · [`crates/samueldb-composition/src/lib.rs`](../../crates/samueldb-composition/src/lib.contract.md#master-clause-reconciliation-r119-m18-002) · **Reviewed-partial**.

### M18-004

[Pinned source lines 959–959](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L959-L959) · [`crates/samueldb-replication/src/lib.rs`](../../crates/samueldb-replication/src/lib.contract.md#master-clause-reconciliation-r119-m18-004) · **Reviewed-partial**.

### M18-005

[Pinned source lines 960–960](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L960-L960) · [`crates/samueldb-distributed/src/lib.rs`](../../crates/samueldb-distributed/src/lib.contract.md#master-clause-reconciliation-r119-m18-005) · **Reviewed-partial**.

### M18-008

[Pinned source lines 963–963](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L963-L963) · [`crates/samueldb-sync/src/lib.rs`](../../crates/samueldb-sync/src/lib.contract.md#master-clause-reconciliation-r119-m18-008) · **Reviewed-partial**.

### M18-009

[Pinned source lines 965–965](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L965-L965) · [`crates/samueldb-composition/src/ports/provider_set.rs`](../../crates/samueldb-composition/src/ports/provider_set.contract.md#master-clause-reconciliation-r119-m18-009) · **Reviewed-partial**.

### M19-006

[Pinned source lines 975–975](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L975-L975) · [`crates/samueldb-distributed/src/shard.rs`](../../crates/samueldb-distributed/src/shard.contract.md#master-clause-reconciliation-r119-m19-006) · **Reviewed-partial**.

### M19-010

[Pinned source lines 979–979](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L979-L979) · [`crates/samueldb-platform/src/network.rs`](../../crates/samueldb-platform/src/network.contract.md#master-clause-reconciliation-r119-m19-010) · **Reviewed-partial**.

### M19-025

[Pinned source lines 1000–1000](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1000-L1000) · [`crates/samueldb-cluster/src/topology.rs`](../../crates/samueldb-cluster/src/topology.contract.md#master-clause-reconciliation-r119-m19-025) · **Reviewed-partial**.

### M19-037

[Pinned source lines 1020–1020](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1020-L1020) · [`crates/samueldb-cluster/src/rebalancing.rs`](../../crates/samueldb-cluster/src/rebalancing.contract.md#master-clause-reconciliation-r119-m19-037) · **Reviewed-partial**.

### M19-044

[Pinned source lines 1031–1031](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1031-L1031) · [`crates/samueldb-sync/src/offline.rs`](../../crates/samueldb-sync/src/offline.contract.md#master-clause-reconciliation-r119-m19-044) · **Reviewed-partial**.

### M19-051

[Pinned source lines 1039–1039](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1039-L1039) · [`crates/samueldb-migration/src/branch_merge.rs`](../../crates/samueldb-migration/src/branch_merge.contract.md#master-clause-reconciliation-r119-m19-051) · **Reviewed-partial**.

### M19-052

[Pinned source lines 1043–1043](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1043-L1043) · [`crates/samueldb-composition/src/readiness.rs`](../../crates/samueldb-composition/src/readiness.contract.md#master-clause-reconciliation-r119-m19-052) · **Reviewed-partial**.

### M30-003

[Pinned source lines 1265–1265](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1265-L1265) · [`crates/samueldb-platform/src/processor.rs`](../../crates/samueldb-platform/src/processor.contract.md#master-clause-reconciliation-r119-m30-003) · **Reviewed-partial**.

### M30-004

[Pinned source lines 1266–1266](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1266-L1266) · [`crates/samueldb-platform/src/memory.rs`](../../crates/samueldb-platform/src/memory.contract.md#master-clause-reconciliation-r119-m30-004) · **Reviewed-partial**.

### M30-008

[Pinned source lines 1270–1270](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1270-L1270) · [`crates/samueldb-platform/src/accelerator.rs`](../../crates/samueldb-platform/src/accelerator.contract.md#master-clause-reconciliation-r119-m30-008) · **Reviewed-partial**.

### M30-012

[Pinned source lines 1275–1275](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1275-L1275) · [`crates/samueldb-platform/src/capabilities.rs`](../../crates/samueldb-platform/src/capabilities.contract.md#master-clause-reconciliation-r119-m30-012) · **Reviewed-partial**.

### M36-003

[Pinned source lines 2355–2355](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2355-L2355) · [`crates/samueldb-core/src/database_id.rs`](../../crates/samueldb-core/src/database_id.contract.md#master-clause-reconciliation-r119-m36-003) · **Reviewed-partial**.

### M36-005

[Pinned source lines 2357–2357](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2357-L2357) · [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#master-clause-reconciliation-r119-m36-005) · **Reviewed-partial**.

### M36-022

[Pinned source lines 2374–2374](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2374-L2374) · [`crates/samueldb-replication/src/acknowledgement.rs`](../../crates/samueldb-replication/src/acknowledgement.contract.md#master-clause-reconciliation-r119-m36-022) · **Reviewed-partial**.

### M36-023

[Pinned source lines 2375–2375](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2375-L2375) · [`crates/samueldb-stream/src/checkpoint.rs`](../../crates/samueldb-stream/src/checkpoint.contract.md#master-clause-reconciliation-r119-m36-023) · **Reviewed-partial**.

### M36-025

[Pinned source lines 2377–2377](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2377-L2377) · [`crates/samueldb-platform/src/lib.rs`](../../crates/samueldb-platform/src/lib.contract.md#master-clause-reconciliation-r119-m36-025) · **Reviewed-partial**.

### M38-007

[Pinned source lines 2444–2444](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2444-L2444) · [`crates/samueldb-resource/src/accounting.rs`](../../crates/samueldb-resource/src/accounting.contract.md#master-clause-reconciliation-r119-m38-007) · **Reviewed-partial**.

## Types, models and numeric meaning

### M08-009

[Pinned source lines 296–296](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L296-L296) · [`crates/samueldb-types/src/scalar.rs`](../../crates/samueldb-types/src/scalar.contract.md#master-clause-reconciliation-r119-m08-009) · **Reviewed-partial**.

### M08-017

[Pinned source lines 307–307](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L307-L307) · [`crates/samueldb-types/src/array.rs`](../../crates/samueldb-types/src/array.contract.md#master-clause-reconciliation-r119-m08-017) · **Reviewed-partial**.

### M08-026

[Pinned source lines 316–316](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L316-L316) · [`crates/samueldb-types/src/reference.rs`](../../crates/samueldb-types/src/reference.contract.md#master-clause-reconciliation-r119-m08-026) · **Reviewed-partial**.

### M08-040

[Pinned source lines 333–333](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L333-L333) · [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#master-clause-reconciliation-r119-m08-040) · **Reviewed-partial**.

### M08-043

[Pinned source lines 341–341](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L341-L341) · [`crates/samueldb-types/src/type_id.rs`](../../crates/samueldb-types/src/type_id.contract.md#master-clause-reconciliation-r119-m08-043) · **Reviewed-partial**.

### M09-017

[Pinned source lines 378–378](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L378-L378) · [`crates/samueldb-model/src/document/path.rs`](../../crates/samueldb-model/src/document/path.contract.md#master-clause-reconciliation-r119-m09-017) · **Reviewed-partial**.

### M09-023

[Pinned source lines 387–387](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L387-L387) · [`crates/samueldb-model/src/graph/mod.rs`](../../crates/samueldb-model/src/graph/mod.contract.md#master-clause-reconciliation-r119-m09-023) · **Reviewed-partial**.

### M09-027

[Pinned source lines 391–391](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L391-L391) · [`crates/samueldb-model/src/graph/path.rs`](../../crates/samueldb-model/src/graph/path.contract.md#master-clause-reconciliation-r119-m09-027) · **Reviewed-partial**.

### M09-031

[Pinned source lines 398–398](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L398-L398) · [`crates/samueldb-model/src/key_value/namespace.rs`](../../crates/samueldb-model/src/key_value/namespace.contract.md#master-clause-reconciliation-r119-m09-031) · **Reviewed-partial**.

### M09-036

[Pinned source lines 406–406](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L406-L406) · [`crates/samueldb-model/src/timeseries/sample.rs`](../../crates/samueldb-model/src/timeseries/sample.contract.md#master-clause-reconciliation-r119-m09-036) · **Reviewed-partial**.

### M09-046

[Pinned source lines 419–419](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L419-L419) · [`crates/samueldb-model/src/vector/metric.rs`](../../crates/samueldb-model/src/vector/metric.contract.md#master-clause-reconciliation-r119-m09-046) · **Reviewed-partial**.

### M09-053

[Pinned source lines 429–429](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L429-L429) · [`crates/samueldb-model/src/tensor/sparsity.rs`](../../crates/samueldb-model/src/tensor/sparsity.contract.md#master-clause-reconciliation-r119-m09-053) · **Reviewed-partial**.

### M09-059

[Pinned source lines 438–438](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L438-L438) · [`crates/samueldb-model/src/digital_twin.rs`](../../crates/samueldb-model/src/digital_twin.contract.md#master-clause-reconciliation-r119-m09-059) · **Reviewed-partial**.

### M09-061

[Pinned source lines 440–440](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L440-L440) · [`crates/samueldb-model/src/scientific/provenance.rs`](../../crates/samueldb-model/src/scientific/provenance.contract.md#master-clause-reconciliation-r119-m09-061) · **Reviewed-partial**.

### M10-017

[Pinned source lines 487–487](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L487-L487) · [`crates/samueldb-numeric/src/parsing.rs`](../../crates/samueldb-numeric/src/parsing.contract.md#master-clause-reconciliation-r119-m10-017) · **Reviewed-partial**.

### M10-041

[Pinned source lines 526–526](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L526-L526) · [`crates/samueldb-numeric/src/bigfloat.rs`](../../crates/samueldb-numeric/src/bigfloat.contract.md#master-clause-reconciliation-r119-m10-041) · **Reviewed-partial**.

### M10-046

[Pinned source lines 531–531](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L531-L531) · [`crates/samueldb-numeric/src/conversion.rs`](../../crates/samueldb-numeric/src/conversion.contract.md#master-clause-reconciliation-r119-m10-046) · **Reviewed-partial**.

### M10-056

[Pinned source lines 549–549](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L549-L549) · [`crates/samueldb-numeric/src/complex.rs`](../../crates/samueldb-numeric/src/complex.contract.md#master-clause-reconciliation-r119-m10-056) · **Reviewed-partial**.

### M10-069

[Pinned source lines 565–565](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L565-L565) · [`crates/samueldb-numeric/src/comparison.rs`](../../crates/samueldb-numeric/src/comparison.contract.md#master-clause-reconciliation-r119-m10-069) · **Reviewed-partial**.

### M11-003

[Pinned source lines 581–581](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L581-L581) · [`crates/samueldb-encoding/src/type_encoding.rs`](../../crates/samueldb-encoding/src/type_encoding.contract.md#master-clause-reconciliation-r119-m11-003) · **Reviewed-partial**.

### M11-010

[Pinned source lines 588–588](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L588-L588) · [`crates/samueldb-encoding/src/format_version.rs`](../../crates/samueldb-encoding/src/format_version.contract.md#master-clause-reconciliation-r119-m11-010) · **Reviewed-partial**.

### M11-022

[Pinned source lines 603–603](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L603-L603) · [`crates/samueldb-encoding/src/canonical.rs`](../../crates/samueldb-encoding/src/canonical.contract.md#master-clause-reconciliation-r119-m11-022) · **Reviewed-partial**.

## Physical storage and recoverability

### M12-001

[Pinned source lines 607–607](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L607-L607) · [`crates/samueldb-storage-api/src/lib.rs`](../../crates/samueldb-storage-api/src/lib.contract.md#master-clause-reconciliation-r119-m12-001) · **Reviewed-partial**.

### M12-002

[Pinned source lines 609–609](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L609-L609) · [`crates/samueldb-storage-native/src/lib.rs`](../../crates/samueldb-storage-native/src/lib.contract.md#master-clause-reconciliation-r119-m12-002) · **Reviewed-partial**.

### M12-010

[Pinned source lines 620–620](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L620-L620) · [`crates/samueldb-recovery/src/scrub.rs`](../../crates/samueldb-recovery/src/scrub.contract.md#master-clause-reconciliation-r119-m12-010) · **Reviewed-partial**.

### M12-011

[Pinned source lines 621–621](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L621-L621) · [`crates/samueldb-storage-native/src/page_id.rs`](../../crates/samueldb-storage-native/src/page_id.contract.md#master-clause-reconciliation-r119-m12-011) · **Reviewed-partial**.

### M12-022

[Pinned source lines 639–639](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L639-L639) · [`crates/samueldb-storage-columnar/src/engine.rs`](../../crates/samueldb-storage-columnar/src/engine.contract.md#master-clause-reconciliation-r119-m12-022) · **Reviewed-partial**.

### M12-029

[Pinned source lines 646–646](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L646-L646) · [`crates/samueldb-storage-api/src/media_profile.rs`](../../crates/samueldb-storage-api/src/media_profile.contract.md#master-clause-reconciliation-r119-m12-029) · **Reviewed-partial**.

### M12-030

[Pinned source lines 647–647](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L647-L647) · [`crates/samueldb-storage-columnar/src/encoding.rs`](../../crates/samueldb-storage-columnar/src/encoding.contract.md#master-clause-reconciliation-r119-m12-030) · **Reviewed-partial**.

### M12-036

[Pinned source lines 657–657](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L657-L657) · [`crates/samueldb-storage-api/src/batch.rs`](../../crates/samueldb-storage-api/src/batch.contract.md#master-clause-reconciliation-r119-m12-036) · **Reviewed-partial**.

### M12-037

[Pinned source lines 658–658](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L658-L658) · [`crates/samueldb-storage-btree/src/cursor.rs`](../../crates/samueldb-storage-btree/src/cursor.contract.md#master-clause-reconciliation-r119-m12-037) · **Reviewed-partial**.

### M12-043

[Pinned source lines 664–664](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L664-L664) · [`crates/samueldb-storage-memory/src/engine.rs`](../../crates/samueldb-storage-memory/src/engine.contract.md#master-clause-reconciliation-r119-m12-043) · **Reviewed-partial**.

### M12-045

[Pinned source lines 666–666](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L666-L666) · [`crates/samueldb-storage-lsm/src/engine.rs`](../../crates/samueldb-storage-lsm/src/engine.contract.md#master-clause-reconciliation-r119-m12-045) · **Reviewed-partial**.

### M12-047

[Pinned source lines 669–669](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L669-L669) · [`crates/samueldb-storage-api/src/engine.rs`](../../crates/samueldb-storage-api/src/engine.contract.md#master-clause-reconciliation-r119-m12-047) · **Reviewed-partial**.

### M13-002

[Pinned source lines 675–675](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L675-L675) · [`crates/samueldb-storage-memory/src/store.rs`](../../crates/samueldb-storage-memory/src/store.contract.md#master-clause-reconciliation-r119-m13-002) · **Reviewed-partial**.

### M13-010

[Pinned source lines 683–683](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L683-L683) · [`crates/samueldb-recovery/src/validation.rs`](../../crates/samueldb-recovery/src/validation.contract.md#master-clause-reconciliation-r119-m13-010) · **Reviewed-partial**.

### M14-056

[Pinned source lines 773–773](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L773-L773) · [`crates/samueldb-storage-api/src/transaction.rs`](../../crates/samueldb-storage-api/src/transaction.contract.md#master-clause-reconciliation-r119-m14-056) · **Reviewed-partial**.

### M23-013

[Pinned source lines 1132–1132](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1132-L1132) · [`crates/samueldb-recovery/src/recovery_state.rs`](../../crates/samueldb-recovery/src/recovery_state.contract.md#master-clause-reconciliation-r119-m23-013) · **Reviewed-partial**.

### M39-023

[Pinned source lines 2492–2492](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2492-L2492) · [`crates/samueldb-storage-api/src/error.rs`](../../crates/samueldb-storage-api/src/error.contract.md#master-clause-reconciliation-r119-m39-023) · **Reviewed-partial**.

### M39-082

[Pinned source lines 2569–2569](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2569-L2569) · [`crates/samueldb-storage-btree/src/page.rs`](../../crates/samueldb-storage-btree/src/page.contract.md#master-clause-reconciliation-r119-m39-082) · **Reviewed-partial**.

### M39-084

[Pinned source lines 2571–2571](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2571-L2571) · [`crates/samueldb-storage-lsm/src/manifest.rs`](../../crates/samueldb-storage-lsm/src/manifest.contract.md#master-clause-reconciliation-r119-m39-084) · **Reviewed-partial**.

### M39-097

[Pinned source lines 2590–2590](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2590-L2590) · [`crates/samueldb-wal/src/lib.rs`](../../crates/samueldb-wal/src/lib.contract.md#master-clause-reconciliation-r119-m39-097) · **Reviewed-partial**.

### M39-108

[Pinned source lines 2601–2601](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2601-L2601) · [`crates/samueldb-checkpoint/src/checkpoint.rs`](../../crates/samueldb-checkpoint/src/checkpoint.contract.md#master-clause-reconciliation-r119-m39-108) · **Reviewed-partial**.

### M39-116

[Pinned source lines 2611–2611](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2611-L2611) · [`crates/samueldb-recovery/src/redo.rs`](../../crates/samueldb-recovery/src/redo.contract.md#master-clause-reconciliation-r119-m39-116) · **Reviewed-partial**.

## Query, metadata and index semantics

### M09-002

[Pinned source lines 360–360](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L360-L360) · [`crates/samueldb-catalog/src/object.rs`](../../crates/samueldb-catalog/src/object.contract.md#master-clause-reconciliation-r119-m09-002) · **Reviewed-partial**.

### M09-006

[Pinned source lines 364–364](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L364-L364) · [`crates/samueldb-schema/src/constraint.rs`](../../crates/samueldb-schema/src/constraint.contract.md#master-clause-reconciliation-r119-m09-006) · **Reviewed-partial**.

### M09-008

[Pinned source lines 366–366](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L366-L366) · [`crates/samueldb-schema/src/evolution.rs`](../../crates/samueldb-schema/src/evolution.contract.md#master-clause-reconciliation-r119-m09-008) · **Reviewed-partial**.

### M09-013

[Pinned source lines 371–371](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L371-L371) · [`crates/samueldb-catalog/src/transaction.rs`](../../crates/samueldb-catalog/src/transaction.contract.md#master-clause-reconciliation-r119-m09-013) · **Reviewed-partial**.

### M09-049

[Pinned source lines 422–422](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L422-L422) · [`crates/samueldb-query/src/retrieval.rs`](../../crates/samueldb-query/src/retrieval.contract.md#master-clause-reconciliation-r119-m09-049) · **Reviewed-partial**.

### M09-069

[Pinned source lines 452–452](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L452-L452) · [`crates/samueldb-index-api/src/lib.rs`](../../crates/samueldb-index-api/src/lib.contract.md#master-clause-reconciliation-r119-m09-069) · **Reviewed-partial**.

### M16-006

[Pinned source lines 880–880](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L880-L880) · [`crates/samueldb-query/src/optimizer/mod.rs`](../../crates/samueldb-query/src/optimizer/mod.contract.md#master-clause-reconciliation-r119-m16-006) · **Reviewed-partial**.

### M16-008

[Pinned source lines 883–883](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L883-L883) · [`crates/samueldb-index-api/src/index.rs`](../../crates/samueldb-index-api/src/index.contract.md#master-clause-reconciliation-r119-m16-008) · **Reviewed-partial**.

### M17-002

[Pinned source lines 906–906](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L906-L906) · [`crates/samueldb-adaptive/src/lib.rs`](../../crates/samueldb-adaptive/src/lib.contract.md#master-clause-reconciliation-r119-m17-002) · **Reviewed-partial**.

### M17-007

[Pinned source lines 914–914](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L914-L914) · [`crates/samueldb-adaptive/src/intelligence.rs`](../../crates/samueldb-adaptive/src/intelligence.contract.md#master-clause-reconciliation-r119-m17-007) · **Reviewed-partial**.

### M17-008

[Pinned source lines 915–915](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L915-L915) · [`crates/samueldb-query/src/execution/spill.rs`](../../crates/samueldb-query/src/execution/spill.contract.md#master-clause-reconciliation-r119-m17-008) · **Reviewed-partial**.

### M17-019

[Pinned source lines 929–929](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L929-L929) · [`crates/samueldb-query/src/optimizer/plan_selection.rs`](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#master-clause-reconciliation-r119-m17-019) · **Reviewed-partial**.

### M17-023

[Pinned source lines 938–938](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L938-L938) · [`crates/samueldb-query/src/optimizer/statistics.rs`](../../crates/samueldb-query/src/optimizer/statistics.contract.md#master-clause-reconciliation-r119-m17-023) · **Reviewed-partial**.

### M17-026

[Pinned source lines 941–941](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L941-L941) · [`crates/samueldb-query/src/physical_plan.rs`](../../crates/samueldb-query/src/physical_plan.contract.md#master-clause-reconciliation-r119-m17-026) · **Reviewed-partial**.

### M39-142

[Pinned source lines 2647–2647](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2647-L2647) · [`crates/samueldb-index-api/src/index_key.rs`](../../crates/samueldb-index-api/src/index_key.contract.md#master-clause-reconciliation-r119-m39-142) · **Reviewed-partial**.

### M39-147

[Pinned source lines 2652–2652](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2652-L2652) · [`crates/samueldb-query/src/expression.rs`](../../crates/samueldb-query/src/expression.contract.md#master-clause-reconciliation-r119-m39-147) · **Reviewed-partial**.

### M39-149

[Pinned source lines 2654–2654](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2654-L2654) · [`crates/samueldb-query/src/statement.rs`](../../crates/samueldb-query/src/statement.contract.md#master-clause-reconciliation-r119-m39-149) · **Reviewed-partial**.

### M39-152

[Pinned source lines 2657–2657](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2657-L2657) · [`crates/samueldb-query/src/execution/executor.rs`](../../crates/samueldb-query/src/execution/executor.contract.md#master-clause-reconciliation-r119-m39-152) · **Reviewed-partial**.

### M39-159

[Pinned source lines 2666–2666](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2666-L2666) · [`crates/samueldb-query/src/execution/pipeline.rs`](../../crates/samueldb-query/src/execution/pipeline.contract.md#master-clause-reconciliation-r119-m39-159) · **Reviewed-partial**.

### M39-160

[Pinned source lines 2667–2667](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2667-L2667) · [`crates/samueldb-query/src/execution/mod.rs`](../../crates/samueldb-query/src/execution/mod.contract.md#master-clause-reconciliation-r119-m39-160) · **Reviewed-partial**.

## Language and semantic adapters

### M05-008

[Pinned source lines 95–95](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L95-L95) · [`crates/languages/samueldb-sdl/src/parser/media_read.rs`](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#master-clause-reconciliation-r119-m05-008) · **Reviewed-partial**.

### M08-010

[Pinned source lines 297–297](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L297-L297) · [`crates/languages/samueldb-language-api/src/surface/media.rs`](../../crates/languages/samueldb-language-api/src/surface/media.contract.md#master-clause-reconciliation-r119-m08-010) · **Reviewed-partial**.

### M14-003

[Pinned source lines 701–701](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L701-L701) · [`crates/languages/samueldb-language-api/src/surface/write.rs`](../../crates/languages/samueldb-language-api/src/surface/write.contract.md#master-clause-reconciliation-r119-m14-003) · **Reviewed-partial**.

### M20-005

[Pinned source lines 1059–1059](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1059-L1059) · [`crates/languages/samueldb-sdl/src/parser/policy.rs`](../../crates/languages/samueldb-sdl/src/parser/policy.contract.md#master-clause-reconciliation-r119-m20-005) · **Reviewed-partial**.

### M39-128

[Pinned source lines 2627–2627](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2627-L2627) · [`crates/languages/samueldb-sdl/src/parser/key_lookup.rs`](../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md#master-clause-reconciliation-r119-m39-128) · **Reviewed-partial**.

### M39-132

[Pinned source lines 2631–2631](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2631-L2631) · [`crates/languages/samueldb-sdl/src/parser/spatial.rs`](../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md#master-clause-reconciliation-r119-m39-132) · **Reviewed-partial**.

### M39-157

[Pinned source lines 2664–2664](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2664-L2664) · [`crates/languages/samueldb-sdl/src/ast/mod.rs`](../../crates/languages/samueldb-sdl/src/ast/mod.contract.md#master-clause-reconciliation-r119-m39-157) · **Reviewed-partial**.

### M51-009

[Pinned source lines 3014–3014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3014-L3014) · [`crates/languages/samueldb-sdl/src/formatter.rs`](../../crates/languages/samueldb-sdl/src/formatter.contract.md#master-clause-reconciliation-r119-m51-009) · **Reviewed-partial**.

## Operational and security interfaces

### M20-004

[Pinned source lines 1058–1058](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1058-L1058) · [`crates/samueldb-security/src/authorization.rs`](../../crates/samueldb-security/src/authorization.contract.md#master-clause-reconciliation-r119-m20-004) · **Reviewed-partial**.

### M20-008

[Pinned source lines 1062–1062](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1062-L1062) · [`crates/samueldb-server/src/session.rs`](../../crates/samueldb-server/src/session.contract.md#master-clause-reconciliation-r119-m20-008) · **Reviewed-partial**.

### M20-012

[Pinned source lines 1066–1066](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1066-L1066) · [`crates/samueldb-protocol/src/handshake.rs`](../../crates/samueldb-protocol/src/handshake.contract.md#master-clause-reconciliation-r119-m20-012) · **Reviewed-partial**.

### M20-013

[Pinned source lines 1067–1067](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1067-L1067) · [`crates/samueldb-security/src/key_management.rs`](../../crates/samueldb-security/src/key_management.contract.md#master-clause-reconciliation-r119-m20-013) · **Reviewed-partial**.

### M20-017

[Pinned source lines 1071–1071](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1071-L1071) · [`crates/samueldb-protocol/src/codec.rs`](../../crates/samueldb-protocol/src/codec.contract.md#master-clause-reconciliation-r119-m20-017) · **Reviewed-partial**.

### M21-012

[Pinned source lines 1091–1091](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1091-L1091) · [`crates/samueldb-governance/src/evidence_scope.rs`](../../crates/samueldb-governance/src/evidence_scope.contract.md#master-clause-reconciliation-r119-m21-012) · **Reviewed-partial**.

### M21-014

[Pinned source lines 1094–1094](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1094-L1094) · [`crates/samueldb-security/src/retention.rs`](../../crates/samueldb-security/src/retention.contract.md#master-clause-reconciliation-r119-m21-014) · **Reviewed-partial**.

### M22-005

[Pinned source lines 1103–1103](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1103-L1103) · [`crates/samueldb-extension-api/src/permission.rs`](../../crates/samueldb-extension-api/src/permission.contract.md#master-clause-reconciliation-r119-m22-005) · **Reviewed-partial**.

### M22-011

[Pinned source lines 1111–1111](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1111-L1111) · [`crates/samueldb-extension-api/src/lifecycle.rs`](../../crates/samueldb-extension-api/src/lifecycle.contract.md#master-clause-reconciliation-r119-m22-011) · **Reviewed-partial**.

### M24-015

[Pinned source lines 1154–1154](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1154-L1154) · [`crates/samueldb-observability/src/lib.rs`](../../crates/samueldb-observability/src/lib.contract.md#master-clause-reconciliation-r119-m24-015) · **Reviewed-partial**.

### M25-003

[Pinned source lines 1163–1163](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1163-L1163) · [`crates/samueldb-config/src/config.rs`](../../crates/samueldb-config/src/config.contract.md#master-clause-reconciliation-r119-m25-003) · **Reviewed-partial**.

### M25-012

[Pinned source lines 1172–1172](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1172-L1172) · [`crates/samueldb-cli/src/commands/cluster.rs`](../../crates/samueldb-cli/src/commands/cluster.contract.md#master-clause-reconciliation-r119-m25-012) · **Reviewed-partial**.

### M25-016

[Pinned source lines 1176–1176](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1176-L1176) · [`crates/samueldb-cli/src/commands/diagnostics.rs`](../../crates/samueldb-cli/src/commands/diagnostics.contract.md#master-clause-reconciliation-r119-m25-016) · **Reviewed-partial**.

### M27-010

[Pinned source lines 1211–1211](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1211-L1211) · [`crates/samueldb-client/src/pool.rs`](../../crates/samueldb-client/src/pool.contract.md#master-clause-reconciliation-r119-m27-010) · **Reviewed-partial**.

### M27-011

[Pinned source lines 1212–1212](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1212-L1212) · [`crates/samueldb-cli/src/commands/query.rs`](../../crates/samueldb-cli/src/commands/query.contract.md#master-clause-reconciliation-r119-m27-011) · **Reviewed-partial**.

### M27-012

[Pinned source lines 1213–1213](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1213-L1213) · [`crates/samueldb-cli/src/commands/mod.rs`](../../crates/samueldb-cli/src/commands/mod.contract.md#master-clause-reconciliation-r119-m27-012) · **Reviewed-partial**.

### M28-007

[Pinned source lines 1228–1228](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1228-L1228) · [`crates/samueldb-cli/src/lib.rs`](../../crates/samueldb-cli/src/lib.contract.md#master-clause-reconciliation-r119-m28-007) · **Reviewed-partial**.

### M28-010

[Pinned source lines 1231–1231](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1231-L1231) · [`crates/samueldb-server/src/server.rs`](../../crates/samueldb-server/src/server.contract.md#master-clause-reconciliation-r119-m28-010) · **Reviewed-partial**.

### M51-006

[Pinned source lines 3010–3010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3010-L3010) · [`crates/samueldb-protocol/src/lib.rs`](../../crates/samueldb-protocol/src/lib.contract.md#master-clause-reconciliation-r119-m51-006) · **Reviewed-partial**.

### M53-008

[Pinned source lines 3045–3045](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3045-L3045) · [`crates/samueldb-client/src/transaction.rs`](../../crates/samueldb-client/src/transaction.contract.md#master-clause-reconciliation-r119-m53-008) · **Reviewed-partial**.

### M53-013

[Pinned source lines 3050–3050](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3050-L3050) · [`crates/samueldb-server/src/admission.rs`](../../crates/samueldb-server/src/admission.contract.md#master-clause-reconciliation-r119-m53-013) · **Reviewed-partial**.

### M53-021

[Pinned source lines 3061–3061](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3061-L3061) · [`crates/samueldb-security/src/lib.rs`](../../crates/samueldb-security/src/lib.contract.md#master-clause-reconciliation-r119-m53-021) · **Reviewed-partial**.

## Verification criteria

### M40-004

[Pinned source lines 2805–2805](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2805-L2805) · [`tests/integration/sdl_conformance.rs`](../../tests/integration/sdl_conformance.contract.md#master-clause-reconciliation-r119-m40-004) · **Reviewed-partial**.

### M40-005

[Pinned source lines 2806–2806](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2806-L2806) · [`tests/integration/exact_intervals_and_units.rs`](../../tests/integration/exact_intervals_and_units.contract.md#master-clause-reconciliation-r119-m40-005) · **Reviewed-partial**.

### M40-014

[Pinned source lines 2815–2815](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2815-L2815) · [`tests/integration/sdk_compatibility.rs`](../../tests/integration/sdk_compatibility.contract.md#master-clause-reconciliation-r119-m40-014) · **Reviewed-partial**.

### M41-005

[Pinned source lines 2827–2827](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2827-L2827) · [`fuzz/fuzz_targets/wal_replay.rs`](../../fuzz/fuzz_targets/wal_replay.contract.md#master-clause-reconciliation-r119-m41-005) · **Reviewed-partial**.

### M41-006

[Pinned source lines 2828–2828](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2828-L2828) · [`crates/samueldb-testkit/src/storage.rs`](../../crates/samueldb-testkit/src/storage.contract.md#master-clause-reconciliation-r119-m41-006) · **Reviewed-partial**.

### M41-007

[Pinned source lines 2829–2829](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2829-L2829) · [`tests/compatibility/protected_bootstrap_metadata.rs`](../../tests/compatibility/protected_bootstrap_metadata.contract.md#master-clause-reconciliation-r119-m41-007) · **Reviewed-partial**.

### M41-009

[Pinned source lines 2831–2831](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2831-L2831) · [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#master-clause-reconciliation-r119-m41-009) · **Reviewed-partial**.

### M41-011

[Pinned source lines 2833–2833](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2833-L2833) · [`tests/integration/database_lifecycle.rs`](../../tests/integration/database_lifecycle.contract.md#master-clause-reconciliation-r119-m41-011) · **Reviewed-partial**.

### M42-003

[Pinned source lines 2842–2842](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2842-L2842) · [`tests/fault/serializable_predicate_fences.rs`](../../tests/fault/serializable_predicate_fences.contract.md#master-clause-reconciliation-r119-m42-003) · **Reviewed-partial**.

### M42-004

[Pinned source lines 2843–2843](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2843-L2843) · [`crates/samueldb-testkit/src/recovery.rs`](../../crates/samueldb-testkit/src/recovery.contract.md#master-clause-reconciliation-r119-m42-004) · **Reviewed-partial**.

### M42-005

[Pinned source lines 2844–2844](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2844-L2844) · [`tests/integration/typed_document_patch.rs`](../../tests/integration/typed_document_patch.contract.md#master-clause-reconciliation-r119-m42-005) · **Reviewed-partial**.

### M42-011

[Pinned source lines 2850–2850](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2850-L2850) · [`tests/integration/resource_isolation.rs`](../../tests/integration/resource_isolation.contract.md#master-clause-reconciliation-r119-m42-011) · **Reviewed-partial**.

### M43-003

[Pinned source lines 2859–2859](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2859-L2859) · [`examples/distributed/src/main.rs`](../../examples/distributed/src/main.contract.md#master-clause-reconciliation-r119-m43-003) · **Reviewed-partial**.

### M43-005

[Pinned source lines 2861–2861](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2861-L2861) · [`tests/integration/hardware_recovery.rs`](../../tests/integration/hardware_recovery.contract.md#master-clause-reconciliation-r119-m43-005) · **Reviewed-partial**.

### M43-008

[Pinned source lines 2864–2864](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2864-L2864) · [`tests/integration/distributed_consistency.rs`](../../tests/integration/distributed_consistency.contract.md#master-clause-reconciliation-r119-m43-008) · **Reviewed-partial**.

### M44-003

[Pinned source lines 2875–2875](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2875-L2875) · [`tests/security/authorization.rs`](../../tests/security/authorization.contract.md#master-clause-reconciliation-r119-m44-003) · **Reviewed-partial**.

### M44-005

[Pinned source lines 2877–2877](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2877-L2877) · [`tests/fault/live_authorization.rs`](../../tests/fault/live_authorization.contract.md#master-clause-reconciliation-r119-m44-005) · **Reviewed-partial**.

### M44-009

[Pinned source lines 2881–2881](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2881-L2881) · [`tests/integration/protected_media_and_replica_evidence.rs`](../../tests/integration/protected_media_and_replica_evidence.contract.md#master-clause-reconciliation-r119-m44-009) · **Reviewed-partial**.

### M44-011

[Pinned source lines 2883–2883](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2883-L2883) · [`tests/security/malformed_inputs.rs`](../../tests/security/malformed_inputs.contract.md#master-clause-reconciliation-r119-m44-011) · **Reviewed-partial**.

### M45-004

[Pinned source lines 2891–2891](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2891-L2891) · [`fuzz/fuzz_targets/schema_parse.rs`](../../fuzz/fuzz_targets/schema_parse.contract.md#master-clause-reconciliation-r119-m45-004) · **Reviewed-partial**.

### M45-005

[Pinned source lines 2892–2892](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2892-L2892) · [`fuzz/fuzz_targets/query_parse.rs`](../../fuzz/fuzz_targets/query_parse.contract.md#master-clause-reconciliation-r119-m45-005) · **Reviewed-partial**.

### M47-004

[Pinned source lines 2923–2923](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2923-L2923) · [`crates/samueldb-testkit/src/safe_rust_gate.rs`](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#master-clause-reconciliation-r119-m47-004) · **Reviewed-partial**.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope and use | Review section |
| Ownership | L19: Transactions and distributed authority | Review section |
| Does not own | L19: Transactions and distributed authority | Review section |
| Requirements | L14: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L301: literal candidate | Review context |
| Interfaces | L11: Important boundaries | Review section |
| Behaviour | L409: Operational and security interfaces | Review section |
| Integration | L7: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L15: literal candidate | Review context |
| Security | L409: Operational and security interfaces | Review section |
| Errors | L271: literal candidate | Review context |
| Recovery | L215: literal candidate | Review context |
| Serialization | L193: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L499: Verification criteria | Review section |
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
