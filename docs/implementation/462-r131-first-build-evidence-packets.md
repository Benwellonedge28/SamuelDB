---
document_id: "SDB-DOC-47AF5F85DDBBBB5E2BC0"
title: "SamuelDB · First-build evidence packets"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/462-r131-first-build-evidence-packets"
contract_level: 3
design_path: "docs/implementation/462-r131-first-build-evidence-packets.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "118d000d622411f91f43f3c67bf3926f0ce48ea685b9eb2a770511d62f5c0935"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "72132e946e875eb97125fc6579653680cc63acb423298f0c69c0df31c710396b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · First-build evidence packets

**Revision 131 · design only.** These 151 per-file worksheets identify a testable input, an expected observable result and the evidence a reviewer should retain. They add proof obligations to existing contracts; they do not add product behavior or make an optional profile available. All runtime results are **NotRun**.

## Review and acceptance

For each submitted packet retain the exact planned Rust path and worksheet ID or title; implementation commit (including generated/test/build inputs); resolved dependency graph and target/feature/profile tuple; fixture version or digest and deterministic schedule/seed where relevant; independently derived expected observations; actual capture and earliest differing event; and the owning reviewer’s verdict. Use synthetic fixtures. Strip opaque credentials, host-specific pointers and transcript secrets before sharing evidence. Keep skipped or unsupported runs distinct from passes. A mock alone satisfies neither a host/storage claim nor a deployment gate.

| Packet | Work to land and compare | Blocker and ownership |
|---|---|---|
| A · Build and host admission | Pin source and feature graph for the first local target, show Safe Rust closure, then exercise explicit volatile-only admission and the negative capability shape on the same host. Capture separate build and behavioral evidence. | Build owner cannot waive unreviewed code, provider, generated source or link input. An absent durable/SQL/network path is expected for this packet. |
| B · Exact values and rows | Keep golden CV1 bytes and a mathematical or hand-authored row oracle separate from implementation output. Verify checked allocation paths, noncanonical refusals, canonical typed ordering and nullable full-row rules. | Value owners resolve a byte or value mismatch. Do not widen the admitted types, use host floating point as a reference for exact values, or count null rejection in a KV lane as relational evidence. |
| C · First local build | Exercise LV1–LV8 for embedded G1-V: explicit volatile open, native single writer, coherent reader pins, exact reads and scans, root publication, bounded retention, and incarnation reset. Join report rows on deterministic fixture IDs and event order, never on timing alone. | Transaction and publication owners must agree on a single observable switch. Unrun/mixed-root/second-writer evidence blocks the claim. Proof of successful G1-V never carries over to durable or network behavior. |
| D · First durable candidate | Start a separate opt-in synthetic D1C evidence run. Select the exact authorized root and qualified provider; distinguish admitted write, barrier completion, logical effect, readback and any unresolved original outcome. Capture before/after bytes and authority where appropriate. | Do not proceed on a missing barrier/host/storage proof, possible-but-unverified publication, or mismatch of recorded scopes. No G1-V fallback, real customer data, or automatic protected write authorization. B1/archive/recovery claims need their own evidence. |
| E · Later interfaces | Independently select the language, version, named profile and required backend capability. Save lexer/binder/result or refusal traces and proof that a blocked request never dispatches. Keep disabled-path evidence distinct from successful qualification. | Language or adapter owners may describe syntax but cannot approve runtime, policy or storage. No SQL or SDL compatibility is inherited from G1-V. |

Packets A and B may be prepared in parallel; the first G1-V implementation claim needs A through C and their [controlling release order](88-g1v-acceptance-and-release-order.md). D and E are separate gates, not G1-V release requirements. Reuse [documented dependency boundaries](461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing), [sign-off links](438-r107-complete-signoff-evidence-register.md#all-active-file-evidence-links) and [failure decisions](447-r116-complete-failure-decision-register.md#all-active-file-failure-decisions). A worksheet is accepted only for the path/profile and observation it names; a shared fixture can contribute to more than one worksheet only when each distinct observation is captured. P099 master depth and P100 final design acceptance are still open.

## Per-file worksheets

### C. Native volatile ownership and publication (19)

- [`crates/samueldb-core/src/capability.rs`](../../crates/samueldb-core/src/capability.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-core/src/context.rs`](../../crates/samueldb-core/src/context.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-core/src/database.rs`](../../crates/samueldb-core/src/database.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-core/src/database_builder.rs`](../../crates/samueldb-core/src/database_builder.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-core/src/database_descriptor.rs`](../../crates/samueldb-core/src/database_descriptor.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-core/src/database_id.rs`](../../crates/samueldb-core/src/database_id.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-core/src/lifecycle.rs`](../../crates/samueldb-core/src/lifecycle.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-mvcc/src/conflict.rs`](../../crates/samueldb-mvcc/src/conflict.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-mvcc/src/retention.rs`](../../crates/samueldb-mvcc/src/retention.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-mvcc/src/snapshot.rs`](../../crates/samueldb-mvcc/src/snapshot.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-mvcc/src/version.rs`](../../crates/samueldb-mvcc/src/version.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-mvcc/src/visibility.rs`](../../crates/samueldb-mvcc/src/visibility.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-transaction/src/commit.rs`](../../crates/samueldb-transaction/src/commit.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-transaction/src/durability.rs`](../../crates/samueldb-transaction/src/durability.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-transaction/src/isolation.rs`](../../crates/samueldb-transaction/src/isolation.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-transaction/src/manager.rs`](../../crates/samueldb-transaction/src/manager.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-transaction/src/rollback.rs`](../../crates/samueldb-transaction/src/rollback.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-transaction/src/state.rs`](../../crates/samueldb-transaction/src/state.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-transaction/src/transaction_id.rs`](../../crates/samueldb-transaction/src/transaction_id.contract.md#implementation-evidence-packet-r131)

### B. Exact values and encodings (24)

- [`crates/samueldb-encoding/src/canonical.rs`](../../crates/samueldb-encoding/src/canonical.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-encoding/src/composite_encoding.rs`](../../crates/samueldb-encoding/src/composite_encoding.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-encoding/src/decoder.rs`](../../crates/samueldb-encoding/src/decoder.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-encoding/src/encoder.rs`](../../crates/samueldb-encoding/src/encoder.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-encoding/src/numeric_encoding.rs`](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-encoding/src/validation.rs`](../../crates/samueldb-encoding/src/validation.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-model/src/key_value/entry.rs`](../../crates/samueldb-model/src/key_value/entry.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-model/src/relational/row.rs`](../../crates/samueldb-model/src/relational/row.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-numeric/src/arithmetic.rs`](../../crates/samueldb-numeric/src/arithmetic.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-numeric/src/bigdecimal.rs`](../../crates/samueldb-numeric/src/bigdecimal.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-numeric/src/bigint.rs`](../../crates/samueldb-numeric/src/bigint.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-numeric/src/bigrational.rs`](../../crates/samueldb-numeric/src/bigrational.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-numeric/src/comparison.rs`](../../crates/samueldb-numeric/src/comparison.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-numeric/src/conversion.rs`](../../crates/samueldb-numeric/src/conversion.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-numeric/src/digit_count.rs`](../../crates/samueldb-numeric/src/digit_count.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-numeric/src/limb.rs`](../../crates/samueldb-numeric/src/limb.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-numeric/src/parsing.rs`](../../crates/samueldb-numeric/src/parsing.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-numeric/src/sign.rs`](../../crates/samueldb-numeric/src/sign.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-types/src/optional.rs`](../../crates/samueldb-types/src/optional.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-types/src/record.rs`](../../crates/samueldb-types/src/record.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-types/src/type_descriptor.rs`](../../crates/samueldb-types/src/type_descriptor.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-types/src/type_id.rs`](../../crates/samueldb-types/src/type_id.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-types/src/validation.rs`](../../crates/samueldb-types/src/validation.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-types/src/value.rs`](../../crates/samueldb-types/src/value.contract.md#implementation-evidence-packet-r131)

### C. Catalog, schema and query boundaries (22)

- [`crates/samueldb-catalog/src/catalog.rs`](../../crates/samueldb-catalog/src/catalog.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-catalog/src/namespace.rs`](../../crates/samueldb-catalog/src/namespace.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-catalog/src/object.rs`](../../crates/samueldb-catalog/src/object.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-catalog/src/object_id.rs`](../../crates/samueldb-catalog/src/object_id.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-catalog/src/transaction.rs`](../../crates/samueldb-catalog/src/transaction.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-catalog/src/validation.rs`](../../crates/samueldb-catalog/src/validation.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-catalog/src/version.rs`](../../crates/samueldb-catalog/src/version.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-index-api/src/index_key.rs`](../../crates/samueldb-index-api/src/index_key.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-index-api/src/index_scan.rs`](../../crates/samueldb-index-api/src/index_scan.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-query/src/execution/exact_nearest.rs`](../../crates/samueldb-query/src/execution/exact_nearest.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-query/src/execution/executor.rs`](../../crates/samueldb-query/src/execution/executor.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-query/src/execution/policy_barrier.rs`](../../crates/samueldb-query/src/execution/policy_barrier.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-query/src/optimizer/plan_selection.rs`](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-query/src/parameter.rs`](../../crates/samueldb-query/src/parameter.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-query/src/profile.rs`](../../crates/samueldb-query/src/profile.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-query/src/reproducibility.rs`](../../crates/samueldb-query/src/reproducibility.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-query/src/validation.rs`](../../crates/samueldb-query/src/validation.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-schema/src/field.rs`](../../crates/samueldb-schema/src/field.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-schema/src/schema.rs`](../../crates/samueldb-schema/src/schema.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-schema/src/schema_id.rs`](../../crates/samueldb-schema/src/schema_id.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-schema/src/schema_version.rs`](../../crates/samueldb-schema/src/schema_version.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-schema/src/validation.rs`](../../crates/samueldb-schema/src/validation.contract.md#implementation-evidence-packet-r131)

### A/C. Host entry points and absence checks (20)

- [`crates/samueldb-cli/src/main.rs`](../../crates/samueldb-cli/src/main.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-cli/src/output.rs`](../../crates/samueldb-cli/src/output.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-client/src/client.rs`](../../crates/samueldb-client/src/client.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-client/src/error.rs`](../../crates/samueldb-client/src/error.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-client/src/lib.rs`](../../crates/samueldb-client/src/lib.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-client/src/transaction.rs`](../../crates/samueldb-client/src/transaction.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-config/src/config.rs`](../../crates/samueldb-config/src/config.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-config/src/defaults.rs`](../../crates/samueldb-config/src/defaults.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-error/src/result.rs`](../../crates/samueldb-error/src/result.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-protocol/src/handshake.rs`](../../crates/samueldb-protocol/src/handshake.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-protocol/src/lib.rs`](../../crates/samueldb-protocol/src/lib.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-protocol/src/version.rs`](../../crates/samueldb-protocol/src/version.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-registry/src/lib.rs`](../../crates/samueldb-registry/src/lib.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-registry/src/negotiation.rs`](../../crates/samueldb-registry/src/negotiation.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-registry/src/provider.rs`](../../crates/samueldb-registry/src/provider.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-security/src/authorization.rs`](../../crates/samueldb-security/src/authorization.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-security/src/encryption.rs`](../../crates/samueldb-security/src/encryption.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-security/src/lib.rs`](../../crates/samueldb-security/src/lib.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-security/src/principal.rs`](../../crates/samueldb-security/src/principal.contract.md#implementation-evidence-packet-r131)
- [`sdks/rust/src/lib.rs`](../../sdks/rust/src/lib.contract.md#implementation-evidence-packet-r131)

### A–E. Independent verification harnesses (22)

- [`crates/samueldb-testkit/src/contract_lint.rs`](../../crates/samueldb-testkit/src/contract_lint.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-testkit/src/database.rs`](../../crates/samueldb-testkit/src/database.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-testkit/src/fault_injection.rs`](../../crates/samueldb-testkit/src/fault_injection.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-testkit/src/fixtures.rs`](../../crates/samueldb-testkit/src/fixtures.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-testkit/src/property.rs`](../../crates/samueldb-testkit/src/property.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-testkit/src/recovery.rs`](../../crates/samueldb-testkit/src/recovery.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-testkit/src/safe_rust_gate.rs`](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-testkit/src/storage.rs`](../../crates/samueldb-testkit/src/storage.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-testkit/src/transactions.rs`](../../crates/samueldb-testkit/src/transactions.contract.md#implementation-evidence-packet-r131)
- [`examples/embedded/src/main.rs`](../../examples/embedded/src/main.contract.md#implementation-evidence-packet-r131)
- [`examples/relational/src/main.rs`](../../examples/relational/src/main.contract.md#implementation-evidence-packet-r131)
- [`fuzz/fuzz_targets/encoding_decode.rs`](../../fuzz/fuzz_targets/encoding_decode.contract.md#implementation-evidence-packet-r131)
- [`tests/compatibility/w1_scoped_sessions.rs`](../../tests/compatibility/w1_scoped_sessions.contract.md#implementation-evidence-packet-r131)
- [`tests/fault/process_crash.rs`](../../tests/fault/process_crash.contract.md#implementation-evidence-packet-r131)
- [`tests/integration/backup_restore.rs`](../../tests/integration/backup_restore.contract.md#implementation-evidence-packet-r131)
- [`tests/integration/database_lifecycle.rs`](../../tests/integration/database_lifecycle.contract.md#implementation-evidence-packet-r131)
- [`tests/integration/distributed_consistency.rs`](../../tests/integration/distributed_consistency.contract.md#implementation-evidence-packet-r131)
- [`tests/integration/isolation.rs`](../../tests/integration/isolation.contract.md#implementation-evidence-packet-r131)
- [`tests/integration/numeric_roundtrip.rs`](../../tests/integration/numeric_roundtrip.contract.md#implementation-evidence-packet-r131)
- [`tests/integration/resource_isolation.rs`](../../tests/integration/resource_isolation.contract.md#implementation-evidence-packet-r131)
- [`tests/integration/sdl_conformance.rs`](../../tests/integration/sdl_conformance.contract.md#implementation-evidence-packet-r131)
- [`tests/integration/transaction_atomicity.rs`](../../tests/integration/transaction_atomicity.contract.md#implementation-evidence-packet-r131)

### D. Separately qualified D1C and physical boundaries (22)

- [`crates/samueldb-checkpoint/src/coordinator.rs`](../../crates/samueldb-checkpoint/src/coordinator.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-checkpoint/src/metadata.rs`](../../crates/samueldb-checkpoint/src/metadata.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-checkpoint/src/validation.rs`](../../crates/samueldb-checkpoint/src/validation.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-recovery/src/analysis.rs`](../../crates/samueldb-recovery/src/analysis.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-recovery/src/recovery_state.rs`](../../crates/samueldb-recovery/src/recovery_state.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-recovery/src/replay.rs`](../../crates/samueldb-recovery/src/replay.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-storage-api/src/engine.rs`](../../crates/samueldb-storage-api/src/engine.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-storage-btree/src/engine.rs`](../../crates/samueldb-storage-btree/src/engine.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-storage-memory/src/engine.rs`](../../crates/samueldb-storage-memory/src/engine.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-storage-native/src/checksum.rs`](../../crates/samueldb-storage-native/src/checksum.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-storage-native/src/file.rs`](../../crates/samueldb-storage-native/src/file.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-storage-native/src/free_space.rs`](../../crates/samueldb-storage-native/src/free_space.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-storage-native/src/io.rs`](../../crates/samueldb-storage-native/src/io.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-storage-native/src/manifest.rs`](../../crates/samueldb-storage-native/src/manifest.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-storage-native/src/protected_frame.rs`](../../crates/samueldb-storage-native/src/protected_frame.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-storage-native/src/segment.rs`](../../crates/samueldb-storage-native/src/segment.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-wal/src/flush.rs`](../../crates/samueldb-wal/src/flush.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-wal/src/reader.rs`](../../crates/samueldb-wal/src/reader.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-wal/src/record.rs`](../../crates/samueldb-wal/src/record.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-wal/src/sequence.rs`](../../crates/samueldb-wal/src/sequence.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-wal/src/validation.rs`](../../crates/samueldb-wal/src/validation.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-wal/src/writer.rs`](../../crates/samueldb-wal/src/writer.contract.md#implementation-evidence-packet-r131)

### E. Opt-in language behavior (22)

- [`crates/languages/samueldb-language-api/src/frontend.rs`](../../crates/languages/samueldb-language-api/src/frontend.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-language-api/src/surface/graph.rs`](../../crates/languages/samueldb-language-api/src/surface/graph.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-language-api/src/surface/lookup.rs`](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-language-api/src/surface/media.rs`](../../crates/languages/samueldb-language-api/src/surface/media.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-language-api/src/surface/media_search.rs`](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-language-api/src/surface/policy.rs`](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-language-api/src/surface/spatial.rs`](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-language-api/src/surface/subscription.rs`](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-language-api/src/surface/temporal.rs`](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-language-api/src/surface/tensor_slice.rs`](../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-language-api/src/surface/time_series.rs`](../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-language-api/src/surface/vector_search.rs`](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-language-api/src/surface/write.rs`](../../crates/languages/samueldb-language-api/src/surface/write.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-sdl/src/formatter.rs`](../../crates/languages/samueldb-sdl/src/formatter.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-sdl/src/parser/document_read.rs`](../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-sdl/src/parser/media_search.rs`](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-sdl/src/parser/policy.rs`](../../crates/languages/samueldb-sdl/src/parser/policy.contract.md#implementation-evidence-packet-r131)
- [`crates/languages/samueldb-sdl/src/parser/write.rs`](../../crates/languages/samueldb-sdl/src/parser/write.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-query/src/language/sql/lexer.rs`](../../crates/samueldb-query/src/language/sql/lexer.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-query/src/language/sql/mod.rs`](../../crates/samueldb-query/src/language/sql/mod.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-query/src/language/sql/parser.rs`](../../crates/samueldb-query/src/language/sql/parser.contract.md#implementation-evidence-packet-r131)
- [`crates/samueldb-query/src/language/sql/validation.rs`](../../crates/samueldb-query/src/language/sql/validation.contract.md#implementation-evidence-packet-r131)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L21: C. Native volatile ownership and publication (19) | Review section |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L168: E. Opt-in language behavior (22) | Review section |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L7: literal candidate | Review context |
| Data model | L70: C. Catalog, schema and query boundaries (22) | Review section |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L168: E. Opt-in language behavior (22) | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L17: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L43: B. Exact values and encodings (24) | Review section |
| Compatibility | L7: literal candidate | Review context |
| Observability | L1: SamuelDB · First-build evidence packets | Review section |
| Testing | L1: SamuelDB · First-build evidence packets | Review section |
| Acceptance criteria | L1: SamuelDB · First-build evidence packets | Review section |
| Traceability | L7: literal candidate | Review context |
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
| Acceptance evidence | L6–19, Review and acceptance; L8: For each submitted packet retain the exact planned Rust path and worksheet ID or title; implementation commit (including generated/test/build inputs); resolved dependency graph and target/feature/profile tuple; fixture version or digest and deterministic schedule/seed where relevant; independently derived expected observations; actual capture and earliest differing event; and the owning reviewer’s verdict. Use synthetic fixtures. Strip opaque credentials, host-specific pointers and transcript se […] | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
