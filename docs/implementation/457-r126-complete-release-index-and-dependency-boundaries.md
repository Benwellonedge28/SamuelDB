---
document_id: "SDB-DOC-D132661B9D245D784C0D"
title: "SamuelDB · Complete release index and dependency boundaries"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/457-r126-complete-release-index-and-dependency-boundaries"
contract_level: 3
design_path: "docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D132661B9D245D784C0D-R166-01"]
test_ids: ["TEST-D132661B9D245D784C0D-R166-01"]
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "3787327bf99a0d58ce1432eef58890f8ccd9166b047e786d8928d4e9af159d41"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0558edda73744619e73c549cf2935cee7c294c053b297e090e93187471d0deb1"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-D132661B9D245D784C0D-R166-01","test":"TEST-D132661B9D245D784C0D-R166-01","status":"NotRun"}]
---

# SamuelDB · Complete release index and dependency boundaries

**Revision 126 · design only.** The last 45 active planned files gain release-specific evidence and stop conditions. Each of the **669** planned active Rust files now has exactly one named release-relevance section. Another **84** files receive explicit allowed-interface and forbidden-authority notes. The retired in-process C entry stays trace-only. These are contracts for implementation and acceptance, not completed builds or tests. Runtime evidence is **NotRun**.

## Release qualification

The [named release gates](453-r122-master-dispositions-and-qualified-release-gates.md), [first build handoff](416-r085-first-implementation-handoff.md) and [G1-V acceptance order](88-g1v-acceptance-and-release-order.md) control. A local G1-V implementation must prove exact data, bounded work and one writer with coherent pinned readers before qualifying that named target. No separately gated language, durability, network, protected storage, rollback, stream or distributed profile inherits qualification. Use the full index below to locate the required proof for a file; lack of a required proof keeps only its dependent profile/operation unavailable (and any foundational proof that dependents need is still mandatory).

## Dependency and authority

Consult each owning crate's declared allowlist and the [layer boundaries](../architecture/LAYER_BOUNDARIES.md). For every target and enabled build feature inspect actual dependency graph and direct internal imports, including generated/build/test-time roles. A box in an architecture sketch or an evidence handoff in a contract does not approve a new manifest edge. A term or format owned by another module is consumed as qualified typed evidence through the current allowed seam.

| Review question | Reject when |
|---|---|
| Which module owns the decision? | A transport, model adapter, index, fixture, policy proposal or verification tool is allowed to publish a result for the real decision owner. |
| Is a direct dependency declared for this consumer? | A helper imports a higher-level crate, a concrete provider from core, or its own downstream recipient, or hides an edge behind generated code or feature combinations. |
| Where does missing proof stop work? | The consumer constructs a plausible terminal fact, writer grant, ready state or private data result when it cannot obtain authoritative exact scope/evidence. |
| Is the output narrower than or equal to authorized input? | The returned scope or privilege widens, a stale generation can replace a current owner, or a failed candidate starts a second service using stored defaults. |

Examples: Core uses the injected engine port and does not import concrete storage; Stream does not import CDC for durable checkpoint ownership; resource priority/limits never recreate transaction arbitration. For unresolved ownership, use a qualified existing injected seam or keep the operation gated pending architectural review. No new direct crate dependencies, runtime APIs, capability codes or file formats are added here. P099 and P100 remain open.

## First boundary decision wave

### root
- [`crates/samueldb-cdc/src/durable_checkpoint.rs`](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-composition/src/ports/mod.rs`](../../crates/samueldb-composition/src/ports/mod.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-composition/src/readiness.rs`](../../crates/samueldb-composition/src/readiness.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-core/src/context.rs`](../../crates/samueldb-core/src/context.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-core/src/database.rs`](../../crates/samueldb-core/src/database.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-distributed/src/coordinator.rs`](../../crates/samueldb-distributed/src/coordinator.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-mvcc/src/visibility.rs`](../../crates/samueldb-mvcc/src/visibility.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-replication/src/apply.rs`](../../crates/samueldb-replication/src/apply.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-resource/src/accounting.rs`](../../crates/samueldb-resource/src/accounting.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-stream/src/checkpoint.rs`](../../crates/samueldb-stream/src/checkpoint.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-transaction/src/commit.rs`](../../crates/samueldb-transaction/src/commit.contract.md#dependency-and-authority-boundary-r126)

### model
- [`crates/samueldb-encoding/src/interchange.rs`](../../crates/samueldb-encoding/src/interchange.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-encoding/src/lib.rs`](../../crates/samueldb-encoding/src/lib.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-encoding/src/type_encoding.rs`](../../crates/samueldb-encoding/src/type_encoding.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-model/src/adapter.rs`](../../crates/samueldb-model/src/adapter.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-model/src/domain_event.rs`](../../crates/samueldb-model/src/domain_event.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-model/src/scientific/provenance.rs`](../../crates/samueldb-model/src/scientific/provenance.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-numeric/src/conversion.rs`](../../crates/samueldb-numeric/src/conversion.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-numeric/src/expression.rs`](../../crates/samueldb-numeric/src/expression.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-numeric/src/formatting.rs`](../../crates/samueldb-numeric/src/formatting.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-types/src/array.rs`](../../crates/samueldb-types/src/array.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-types/src/map.rs`](../../crates/samueldb-types/src/map.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-types/src/type_version.rs`](../../crates/samueldb-types/src/type_version.contract.md#dependency-and-authority-boundary-r126)

### storage
- [`crates/samueldb-archive-format/src/ap1/verify/mod.rs`](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-backup/src/incremental.rs`](../../crates/samueldb-backup/src/incremental.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-backup/src/restore.rs`](../../crates/samueldb-backup/src/restore.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-checkpoint/src/coordinator.rs`](../../crates/samueldb-checkpoint/src/coordinator.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-recovery/src/replay.rs`](../../crates/samueldb-recovery/src/replay.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-storage-api/src/transaction.rs`](../../crates/samueldb-storage-api/src/transaction.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-storage-btree/src/tree.rs`](../../crates/samueldb-storage-btree/src/tree.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-storage-columnar/src/engine.rs`](../../crates/samueldb-storage-columnar/src/engine.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-storage-lsm/src/compaction.rs`](../../crates/samueldb-storage-lsm/src/compaction.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-storage-memory/src/store.rs`](../../crates/samueldb-storage-memory/src/store.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-storage-native/src/recovery.rs`](../../crates/samueldb-storage-native/src/recovery.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-wal/src/flush.rs`](../../crates/samueldb-wal/src/flush.contract.md#dependency-and-authority-boundary-r126)

### query
- [`crates/samueldb-adaptive/src/controllers.rs`](../../crates/samueldb-adaptive/src/controllers.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-adaptive/src/rollback.rs`](../../crates/samueldb-adaptive/src/rollback.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-catalog/src/catalog.rs`](../../crates/samueldb-catalog/src/catalog.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-catalog/src/transaction.rs`](../../crates/samueldb-catalog/src/transaction.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-index-api/src/index_provider.rs`](../../crates/samueldb-index-api/src/index_provider.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-query/src/execution/distributed.rs`](../../crates/samueldb-query/src/execution/distributed.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-query/src/execution/media_read.rs`](../../crates/samueldb-query/src/execution/media_read.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-query/src/execution/policy_barrier.rs`](../../crates/samueldb-query/src/execution/policy_barrier.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-query/src/execution/spill.rs`](../../crates/samueldb-query/src/execution/spill.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-query/src/language/mod.rs`](../../crates/samueldb-query/src/language/mod.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-query/src/optimizer/cost.rs`](../../crates/samueldb-query/src/optimizer/cost.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-schema/src/migration.rs`](../../crates/samueldb-schema/src/migration.contract.md#dependency-and-authority-boundary-r126)

### language
- [`crates/languages/samueldb-language-api/src/frontend.rs`](../../crates/languages/samueldb-language-api/src/frontend.contract.md#dependency-and-authority-boundary-r126)
- [`crates/languages/samueldb-language-api/src/request.rs`](../../crates/languages/samueldb-language-api/src/request.contract.md#dependency-and-authority-boundary-r126)
- [`crates/languages/samueldb-language-api/src/surface/expression.rs`](../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#dependency-and-authority-boundary-r126)
- [`crates/languages/samueldb-language-api/src/surface/media_search.rs`](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#dependency-and-authority-boundary-r126)
- [`crates/languages/samueldb-language-api/src/surface/policy.rs`](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#dependency-and-authority-boundary-r126)
- [`crates/languages/samueldb-language-api/src/surface/subscription.rs`](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#dependency-and-authority-boundary-r126)
- [`crates/languages/samueldb-language-api/src/surface/temporal.rs`](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#dependency-and-authority-boundary-r126)
- [`crates/languages/samueldb-sdl/src/formatter.rs`](../../crates/languages/samueldb-sdl/src/formatter.contract.md#dependency-and-authority-boundary-r126)
- [`crates/languages/samueldb-sdl/src/lexer/scanner.rs`](../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#dependency-and-authority-boundary-r126)
- [`crates/languages/samueldb-sdl/src/lowering.rs`](../../crates/languages/samueldb-sdl/src/lowering.contract.md#dependency-and-authority-boundary-r126)
- [`crates/languages/samueldb-sdl/src/lowering/write.rs`](../../crates/languages/samueldb-sdl/src/lowering/write.contract.md#dependency-and-authority-boundary-r126)
- [`crates/languages/samueldb-sdl/src/parser/mod.rs`](../../crates/languages/samueldb-sdl/src/parser/mod.contract.md#dependency-and-authority-boundary-r126)

### ops
- [`crates/samueldb-cli/src/commands/restore.rs`](../../crates/samueldb-cli/src/commands/restore.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-cli/src/commands/schema.rs`](../../crates/samueldb-cli/src/commands/schema.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-client/src/connection.rs`](../../crates/samueldb-client/src/connection.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-client/src/transaction.rs`](../../crates/samueldb-client/src/transaction.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-config/src/validation.rs`](../../crates/samueldb-config/src/validation.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-extension-api/src/manifest.rs`](../../crates/samueldb-extension-api/src/manifest.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-extension-api/src/pure_eval.rs`](../../crates/samueldb-extension-api/src/pure_eval.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-governance/src/private_releases.rs`](../../crates/samueldb-governance/src/private_releases.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-observability/src/redaction.rs`](../../crates/samueldb-observability/src/redaction.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-protocol/src/codec.rs`](../../crates/samueldb-protocol/src/codec.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-protocol/src/handshake.rs`](../../crates/samueldb-protocol/src/handshake.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-server/src/session_manager.rs`](../../crates/samueldb-server/src/session_manager.contract.md#dependency-and-authority-boundary-r126)

### tests
- [`crates/samueldb-testkit/src/fault_injection.rs`](../../crates/samueldb-testkit/src/fault_injection.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-testkit/src/lib.rs`](../../crates/samueldb-testkit/src/lib.contract.md#dependency-and-authority-boundary-r126)
- [`crates/samueldb-testkit/src/storage.rs`](../../crates/samueldb-testkit/src/storage.contract.md#dependency-and-authority-boundary-r126)
- [`examples/relational/src/main.rs`](../../examples/relational/src/main.contract.md#dependency-and-authority-boundary-r126)
- [`fuzz/fuzz_targets/protocol_decode.rs`](../../fuzz/fuzz_targets/protocol_decode.contract.md#dependency-and-authority-boundary-r126)
- [`tests/compatibility/driver_protocol.rs`](../../tests/compatibility/driver_protocol.contract.md#dependency-and-authority-boundary-r126)
- [`tests/fault/online_index_cutover.rs`](../../tests/fault/online_index_cutover.contract.md#dependency-and-authority-boundary-r126)
- [`tests/integration/distributed_consistency.rs`](../../tests/integration/distributed_consistency.contract.md#dependency-and-authority-boundary-r126)
- [`tests/integration/media_search.rs`](../../tests/integration/media_search.contract.md#dependency-and-authority-boundary-r126)
- [`tests/integration/numeric_roundtrip.rs`](../../tests/integration/numeric_roundtrip.contract.md#dependency-and-authority-boundary-r126)
- [`tests/integration/offline_scope_and_merge.rs`](../../tests/integration/offline_scope_and_merge.contract.md#dependency-and-authority-boundary-r126)
- [`tests/integration/sdk_compatibility.rs`](../../tests/integration/sdk_compatibility.contract.md#dependency-and-authority-boundary-r126)

## All active file release relevance

| Planned Rust source | Evidence gate and safe stop |
|---|---|
| `apps/samueldb-admin/src/main.rs` | [Release relevance](../../apps/samueldb-admin/src/main.contract.md#release-qualification-relevance-r123) |
| `apps/samueldb-admin/src/workflow_runner.rs` | [Release relevance](../../apps/samueldb-admin/src/workflow_runner.contract.md#release-qualification-relevance-r124) |
| `apps/samueldb-archive-verify/src/main.rs` | [Release relevance](../../apps/samueldb-archive-verify/src/main.contract.md#release-qualification-relevance-r123) |
| `apps/samueldb-archive-verify/src/reader.rs` | [Release relevance](../../apps/samueldb-archive-verify/src/reader.contract.md#release-qualification-relevance-r124) |
| `apps/samueldb-server/src/main.rs` | [Release relevance](../../apps/samueldb-server/src/main.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-language-api/src/diagnostics.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/frontend.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/frontend.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/lib.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/lib.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/request.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/request.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/surface/expression.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/surface/graph.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/surface/graph.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/surface/lookup.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/surface/media.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/surface/media.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/surface/media_search.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/surface/mod.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/surface/mod.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/surface/policy.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/surface/spatial.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/surface/subscription.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/surface/temporal.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/surface/tensor_slice.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/surface/time_series.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/surface/vector_search.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-language-api/src/surface/write.rs` | [Release relevance](../../crates/languages/samueldb-language-api/src/surface/write.contract.md#release-qualification-relevance-r122) |
| `crates/languages/samueldb-sdl/src/ast/mod.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/ast/mod.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/ast/statement.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/ast/statement.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/ast/write.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/ast/write.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/formatter.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/formatter.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/lexer/mod.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/lexer/scanner.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/lib.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/lib.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/lowering.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/lowering.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/lowering/write.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/lowering/write.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/parser/document_read.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/parser/expression.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/parser/expression.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/parser/graph.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/parser/key_lookup.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/parser/media_read.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/parser/media_search.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/parser/mod.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/parser/mod.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/parser/policy.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/parser/policy.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/parser/spatial.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/parser/statement.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/parser/subscription.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/parser/temporal.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/parser/tensor_slice.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/parser/time_series.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/parser/vector_search.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#release-qualification-relevance-r123) |
| `crates/languages/samueldb-sdl/src/parser/write.rs` | [Release relevance](../../crates/languages/samueldb-sdl/src/parser/write.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-adaptive/src/anomaly.rs` | [Release relevance](../../crates/samueldb-adaptive/src/anomaly.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-adaptive/src/cache_advisor.rs` | [Release relevance](../../crates/samueldb-adaptive/src/cache_advisor.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-adaptive/src/compression_advisor.rs` | [Release relevance](../../crates/samueldb-adaptive/src/compression_advisor.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-adaptive/src/controllers.rs` | [Release relevance](../../crates/samueldb-adaptive/src/controllers.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-adaptive/src/index_advisor.rs` | [Release relevance](../../crates/samueldb-adaptive/src/index_advisor.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-adaptive/src/intelligence.rs` | [Release relevance](../../crates/samueldb-adaptive/src/intelligence.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-adaptive/src/lib.rs` | [Release relevance](../../crates/samueldb-adaptive/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-adaptive/src/observation.rs` | [Release relevance](../../crates/samueldb-adaptive/src/observation.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-adaptive/src/partition_advisor.rs` | [Release relevance](../../crates/samueldb-adaptive/src/partition_advisor.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-adaptive/src/policy.rs` | [Release relevance](../../crates/samueldb-adaptive/src/policy.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-adaptive/src/prediction.rs` | [Release relevance](../../crates/samueldb-adaptive/src/prediction.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-adaptive/src/recommendation.rs` | [Release relevance](../../crates/samueldb-adaptive/src/recommendation.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-adaptive/src/rollback.rs` | [Release relevance](../../crates/samueldb-adaptive/src/rollback.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-adaptive/src/storage_advisor.rs` | [Release relevance](../../crates/samueldb-adaptive/src/storage_advisor.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-adaptive/src/workload.rs` | [Release relevance](../../crates/samueldb-adaptive/src/workload.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-archive-format/src/ap1/manifest.rs` | [Release relevance](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-archive-format/src/ap1/member.rs` | [Release relevance](../../crates/samueldb-archive-format/src/ap1/member.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-archive-format/src/ap1/mod.rs` | [Release relevance](../../crates/samueldb-archive-format/src/ap1/mod.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-archive-format/src/ap1/verify/coverage.rs` | [Release relevance](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-archive-format/src/ap1/verify/mod.rs` | [Release relevance](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-archive-format/src/error.rs` | [Release relevance](../../crates/samueldb-archive-format/src/error.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-archive-format/src/lib.rs` | [Release relevance](../../crates/samueldb-archive-format/src/lib.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-backup/src/archive.rs` | [Release relevance](../../crates/samueldb-backup/src/archive.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-backup/src/backup.rs` | [Release relevance](../../crates/samueldb-backup/src/backup.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-backup/src/distributed_cut.rs` | [Release relevance](../../crates/samueldb-backup/src/distributed_cut.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-backup/src/incremental.rs` | [Release relevance](../../crates/samueldb-backup/src/incremental.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-backup/src/lib.rs` | [Release relevance](../../crates/samueldb-backup/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-backup/src/point_in_time.rs` | [Release relevance](../../crates/samueldb-backup/src/point_in_time.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-backup/src/protected_cut.rs` | [Release relevance](../../crates/samueldb-backup/src/protected_cut.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-backup/src/restore.rs` | [Release relevance](../../crates/samueldb-backup/src/restore.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-backup/src/snapshot.rs` | [Release relevance](../../crates/samueldb-backup/src/snapshot.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-backup/src/verification.rs` | [Release relevance](../../crates/samueldb-backup/src/verification.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-catalog/src/catalog.rs` | [Release relevance](../../crates/samueldb-catalog/src/catalog.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-catalog/src/dependency.rs` | [Release relevance](../../crates/samueldb-catalog/src/dependency.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-catalog/src/lib.rs` | [Release relevance](../../crates/samueldb-catalog/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-catalog/src/metadata.rs` | [Release relevance](../../crates/samueldb-catalog/src/metadata.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-catalog/src/namespace.rs` | [Release relevance](../../crates/samueldb-catalog/src/namespace.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-catalog/src/object.rs` | [Release relevance](../../crates/samueldb-catalog/src/object.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-catalog/src/object_id.rs` | [Release relevance](../../crates/samueldb-catalog/src/object_id.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-catalog/src/transaction.rs` | [Release relevance](../../crates/samueldb-catalog/src/transaction.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-catalog/src/validation.rs` | [Release relevance](../../crates/samueldb-catalog/src/validation.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-catalog/src/version.rs` | [Release relevance](../../crates/samueldb-catalog/src/version.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-cdc/src/change_feed.rs` | [Release relevance](../../crates/samueldb-cdc/src/change_feed.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-cdc/src/change_record.rs` | [Release relevance](../../crates/samueldb-cdc/src/change_record.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-cdc/src/checkpoint_format.rs` | [Release relevance](../../crates/samueldb-cdc/src/checkpoint_format.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-cdc/src/cursor.rs` | [Release relevance](../../crates/samueldb-cdc/src/cursor.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-cdc/src/durable_checkpoint.rs` | [Release relevance](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-cdc/src/lib.rs` | [Release relevance](../../crates/samueldb-cdc/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-cdc/src/retention.rs` | [Release relevance](../../crates/samueldb-cdc/src/retention.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-checkpoint/src/checkpoint.rs` | [Release relevance](../../crates/samueldb-checkpoint/src/checkpoint.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-checkpoint/src/coordinator.rs` | [Release relevance](../../crates/samueldb-checkpoint/src/coordinator.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-checkpoint/src/lib.rs` | [Release relevance](../../crates/samueldb-checkpoint/src/lib.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-checkpoint/src/metadata.rs` | [Release relevance](../../crates/samueldb-checkpoint/src/metadata.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-checkpoint/src/validation.rs` | [Release relevance](../../crates/samueldb-checkpoint/src/validation.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-cli/src/commands/backup.rs` | [Release relevance](../../crates/samueldb-cli/src/commands/backup.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-cli/src/commands/cluster.rs` | [Release relevance](../../crates/samueldb-cli/src/commands/cluster.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-cli/src/commands/database.rs` | [Release relevance](../../crates/samueldb-cli/src/commands/database.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-cli/src/commands/diagnostics.rs` | [Release relevance](../../crates/samueldb-cli/src/commands/diagnostics.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-cli/src/commands/mod.rs` | [Release relevance](../../crates/samueldb-cli/src/commands/mod.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-cli/src/commands/query.rs` | [Release relevance](../../crates/samueldb-cli/src/commands/query.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-cli/src/commands/restore.rs` | [Release relevance](../../crates/samueldb-cli/src/commands/restore.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-cli/src/commands/schema.rs` | [Release relevance](../../crates/samueldb-cli/src/commands/schema.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-cli/src/commands/status.rs` | [Release relevance](../../crates/samueldb-cli/src/commands/status.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-cli/src/commands/user.rs` | [Release relevance](../../crates/samueldb-cli/src/commands/user.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-cli/src/lib.rs` | [Release relevance](../../crates/samueldb-cli/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-cli/src/main.rs` | [Release relevance](../../crates/samueldb-cli/src/main.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-cli/src/output.rs` | [Release relevance](../../crates/samueldb-cli/src/output.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-client/src/client.rs` | [Release relevance](../../crates/samueldb-client/src/client.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-client/src/connection.rs` | [Release relevance](../../crates/samueldb-client/src/connection.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-client/src/error.rs` | [Release relevance](../../crates/samueldb-client/src/error.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-client/src/foreign_source.rs` | [Release relevance](../../crates/samueldb-client/src/foreign_source.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-client/src/lib.rs` | [Release relevance](../../crates/samueldb-client/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-client/src/pool.rs` | [Release relevance](../../crates/samueldb-client/src/pool.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-client/src/transaction.rs` | [Release relevance](../../crates/samueldb-client/src/transaction.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-cluster/src/discovery.rs` | [Release relevance](../../crates/samueldb-cluster/src/discovery.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-cluster/src/health.rs` | [Release relevance](../../crates/samueldb-cluster/src/health.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-cluster/src/lib.rs` | [Release relevance](../../crates/samueldb-cluster/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-cluster/src/membership.rs` | [Release relevance](../../crates/samueldb-cluster/src/membership.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-cluster/src/node.rs` | [Release relevance](../../crates/samueldb-cluster/src/node.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-cluster/src/placement.rs` | [Release relevance](../../crates/samueldb-cluster/src/placement.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-cluster/src/rebalancing.rs` | [Release relevance](../../crates/samueldb-cluster/src/rebalancing.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-cluster/src/topology.rs` | [Release relevance](../../crates/samueldb-cluster/src/topology.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-composition/src/builder.rs` | [Release relevance](../../crates/samueldb-composition/src/builder.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-composition/src/lib.rs` | [Release relevance](../../crates/samueldb-composition/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-composition/src/ports/mod.rs` | [Release relevance](../../crates/samueldb-composition/src/ports/mod.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-composition/src/ports/provider_set.rs` | [Release relevance](../../crates/samueldb-composition/src/ports/provider_set.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-composition/src/profile/mod.rs` | [Release relevance](../../crates/samueldb-composition/src/profile/mod.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-composition/src/profile/negotiation.rs` | [Release relevance](../../crates/samueldb-composition/src/profile/negotiation.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-composition/src/readiness.rs` | [Release relevance](../../crates/samueldb-composition/src/readiness.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-config/src/config.rs` | [Release relevance](../../crates/samueldb-config/src/config.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-config/src/defaults.rs` | [Release relevance](../../crates/samueldb-config/src/defaults.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-config/src/lib.rs` | [Release relevance](../../crates/samueldb-config/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-config/src/loader.rs` | [Release relevance](../../crates/samueldb-config/src/loader.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-config/src/reload.rs` | [Release relevance](../../crates/samueldb-config/src/reload.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-config/src/validation.rs` | [Release relevance](../../crates/samueldb-config/src/validation.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-core/src/capability.rs` | [Release relevance](../../crates/samueldb-core/src/capability.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-core/src/context.rs` | [Release relevance](../../crates/samueldb-core/src/context.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-core/src/database.rs` | [Release relevance](../../crates/samueldb-core/src/database.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-core/src/database_builder.rs` | [Release relevance](../../crates/samueldb-core/src/database_builder.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-core/src/database_descriptor.rs` | [Release relevance](../../crates/samueldb-core/src/database_descriptor.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-core/src/database_id.rs` | [Release relevance](../../crates/samueldb-core/src/database_id.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-core/src/identity.rs` | [Release relevance](../../crates/samueldb-core/src/identity.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-core/src/lib.rs` | [Release relevance](../../crates/samueldb-core/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-core/src/lifecycle.rs` | [Release relevance](../../crates/samueldb-core/src/lifecycle.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-core/src/prelude.rs` | [Release relevance](../../crates/samueldb-core/src/prelude.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-core/src/version.rs` | [Release relevance](../../crates/samueldb-core/src/version.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-distributed/src/consensus.rs` | [Release relevance](../../crates/samueldb-distributed/src/consensus.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-distributed/src/coordinator.rs` | [Release relevance](../../crates/samueldb-distributed/src/coordinator.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-distributed/src/lib.rs` | [Release relevance](../../crates/samueldb-distributed/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-distributed/src/partition.rs` | [Release relevance](../../crates/samueldb-distributed/src/partition.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-distributed/src/query.rs` | [Release relevance](../../crates/samueldb-distributed/src/query.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-distributed/src/rebalance.rs` | [Release relevance](../../crates/samueldb-distributed/src/rebalance.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-distributed/src/recovery.rs` | [Release relevance](../../crates/samueldb-distributed/src/recovery.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-distributed/src/routing.rs` | [Release relevance](../../crates/samueldb-distributed/src/routing.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-distributed/src/shard.rs` | [Release relevance](../../crates/samueldb-distributed/src/shard.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-distributed/src/transaction.rs` | [Release relevance](../../crates/samueldb-distributed/src/transaction.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-encoding/src/canonical.rs` | [Release relevance](../../crates/samueldb-encoding/src/canonical.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-encoding/src/checksum.rs` | [Release relevance](../../crates/samueldb-encoding/src/checksum.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-encoding/src/compatibility.rs` | [Release relevance](../../crates/samueldb-encoding/src/compatibility.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-encoding/src/composite_encoding.rs` | [Release relevance](../../crates/samueldb-encoding/src/composite_encoding.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-encoding/src/decoder.rs` | [Release relevance](../../crates/samueldb-encoding/src/decoder.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-encoding/src/encoder.rs` | [Release relevance](../../crates/samueldb-encoding/src/encoder.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-encoding/src/format_version.rs` | [Release relevance](../../crates/samueldb-encoding/src/format_version.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-encoding/src/interchange.rs` | [Release relevance](../../crates/samueldb-encoding/src/interchange.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-encoding/src/lib.rs` | [Release relevance](../../crates/samueldb-encoding/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-encoding/src/numeric_encoding.rs` | [Release relevance](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-encoding/src/type_encoding.rs` | [Release relevance](../../crates/samueldb-encoding/src/type_encoding.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-encoding/src/validation.rs` | [Release relevance](../../crates/samueldb-encoding/src/validation.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-error/src/diagnostic.rs` | [Release relevance](../../crates/samueldb-error/src/diagnostic.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-error/src/error.rs` | [Release relevance](../../crates/samueldb-error/src/error.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-error/src/error_category.rs` | [Release relevance](../../crates/samueldb-error/src/error_category.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-error/src/error_code.rs` | [Release relevance](../../crates/samueldb-error/src/error_code.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-error/src/error_context.rs` | [Release relevance](../../crates/samueldb-error/src/error_context.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-error/src/lib.rs` | [Release relevance](../../crates/samueldb-error/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-error/src/result.rs` | [Release relevance](../../crates/samueldb-error/src/result.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-extension-api/src/capability.rs` | [Release relevance](../../crates/samueldb-extension-api/src/capability.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-extension-api/src/compatibility.rs` | [Release relevance](../../crates/samueldb-extension-api/src/compatibility.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-extension-api/src/extension.rs` | [Release relevance](../../crates/samueldb-extension-api/src/extension.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-extension-api/src/lib.rs` | [Release relevance](../../crates/samueldb-extension-api/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-extension-api/src/lifecycle.rs` | [Release relevance](../../crates/samueldb-extension-api/src/lifecycle.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-extension-api/src/manifest.rs` | [Release relevance](../../crates/samueldb-extension-api/src/manifest.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-extension-api/src/permission.rs` | [Release relevance](../../crates/samueldb-extension-api/src/permission.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-extension-api/src/portable_function.rs` | [Release relevance](../../crates/samueldb-extension-api/src/portable_function.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-extension-api/src/pure_eval.rs` | [Release relevance](../../crates/samueldb-extension-api/src/pure_eval.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-extension-api/src/pure_validation.rs` | [Release relevance](../../crates/samueldb-extension-api/src/pure_validation.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-extension-api/src/version.rs` | [Release relevance](../../crates/samueldb-extension-api/src/version.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-governance/src/classification.rs` | [Release relevance](../../crates/samueldb-governance/src/classification.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-governance/src/evidence_scope.rs` | [Release relevance](../../crates/samueldb-governance/src/evidence_scope.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-governance/src/lib.rs` | [Release relevance](../../crates/samueldb-governance/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-governance/src/lineage.rs` | [Release relevance](../../crates/samueldb-governance/src/lineage.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-governance/src/private_releases.rs` | [Release relevance](../../crates/samueldb-governance/src/private_releases.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-governance/src/provenance.rs` | [Release relevance](../../crates/samueldb-governance/src/provenance.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-governance/src/quality.rs` | [Release relevance](../../crates/samueldb-governance/src/quality.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-governance/src/residency.rs` | [Release relevance](../../crates/samueldb-governance/src/residency.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-governance/src/retention.rs` | [Release relevance](../../crates/samueldb-governance/src/retention.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-index-api/src/index.rs` | [Release relevance](../../crates/samueldb-index-api/src/index.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-index-api/src/index_descriptor.rs` | [Release relevance](../../crates/samueldb-index-api/src/index_descriptor.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-index-api/src/index_error.rs` | [Release relevance](../../crates/samueldb-index-api/src/index_error.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-index-api/src/index_key.rs` | [Release relevance](../../crates/samueldb-index-api/src/index_key.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-index-api/src/index_provider.rs` | [Release relevance](../../crates/samueldb-index-api/src/index_provider.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-index-api/src/index_scan.rs` | [Release relevance](../../crates/samueldb-index-api/src/index_scan.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-index-api/src/lib.rs` | [Release relevance](../../crates/samueldb-index-api/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-index-btree/src/lib.rs` | [Release relevance](../../crates/samueldb-index-btree/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-index-hash/src/lib.rs` | [Release relevance](../../crates/samueldb-index-hash/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-index-inverted/src/lib.rs` | [Release relevance](../../crates/samueldb-index-inverted/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-index-spatial/src/lib.rs` | [Release relevance](../../crates/samueldb-index-spatial/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-index-vector/src/lib.rs` | [Release relevance](../../crates/samueldb-index-vector/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-ingestion/src/bulk.rs` | [Release relevance](../../crates/samueldb-ingestion/src/bulk.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-ingestion/src/import.rs` | [Release relevance](../../crates/samueldb-ingestion/src/import.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-ingestion/src/lib.rs` | [Release relevance](../../crates/samueldb-ingestion/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-ingestion/src/media_extract_job.rs` | [Release relevance](../../crates/samueldb-ingestion/src/media_extract_job.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-ingestion/src/media_stage.rs` | [Release relevance](../../crates/samueldb-ingestion/src/media_stage.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-ingestion/src/pipeline.rs` | [Release relevance](../../crates/samueldb-ingestion/src/pipeline.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-ingestion/src/source.rs` | [Release relevance](../../crates/samueldb-ingestion/src/source.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-ingestion/src/validation.rs` | [Release relevance](../../crates/samueldb-ingestion/src/validation.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-migration/src/branch_merge.rs` | [Release relevance](../../crates/samueldb-migration/src/branch_merge.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-migration/src/compatibility.rs` | [Release relevance](../../crates/samueldb-migration/src/compatibility.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-migration/src/executor.rs` | [Release relevance](../../crates/samueldb-migration/src/executor.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-migration/src/lib.rs` | [Release relevance](../../crates/samueldb-migration/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-migration/src/mapping_plan.rs` | [Release relevance](../../crates/samueldb-migration/src/mapping_plan.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-migration/src/migration.rs` | [Release relevance](../../crates/samueldb-migration/src/migration.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-migration/src/planner.rs` | [Release relevance](../../crates/samueldb-migration/src/planner.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-migration/src/portable_archive.rs` | [Release relevance](../../crates/samueldb-migration/src/portable_archive.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-migration/src/rollback.rs` | [Release relevance](../../crates/samueldb-migration/src/rollback.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-migration/src/validator.rs` | [Release relevance](../../crates/samueldb-migration/src/validator.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/adapter.rs` | [Release relevance](../../crates/samueldb-model/src/adapter.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/digital_twin.rs` | [Release relevance](../../crates/samueldb-model/src/digital_twin.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/document/document.rs` | [Release relevance](../../crates/samueldb-model/src/document/document.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/document/mod.rs` | [Release relevance](../../crates/samueldb-model/src/document/mod.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/document/path.rs` | [Release relevance](../../crates/samueldb-model/src/document/path.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-model/src/document/update.rs` | [Release relevance](../../crates/samueldb-model/src/document/update.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-model/src/domain_event.rs` | [Release relevance](../../crates/samueldb-model/src/domain_event.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/embedding_space.rs` | [Release relevance](../../crates/samueldb-model/src/embedding_space.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-model/src/event/event.rs` | [Release relevance](../../crates/samueldb-model/src/event/event.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-model/src/event/event_metadata.rs` | [Release relevance](../../crates/samueldb-model/src/event/event_metadata.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/event/mod.rs` | [Release relevance](../../crates/samueldb-model/src/event/mod.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-model/src/graph/edge.rs` | [Release relevance](../../crates/samueldb-model/src/graph/edge.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/graph/mod.rs` | [Release relevance](../../crates/samueldb-model/src/graph/mod.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-model/src/graph/node.rs` | [Release relevance](../../crates/samueldb-model/src/graph/node.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/graph/path.rs` | [Release relevance](../../crates/samueldb-model/src/graph/path.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/graph/traversal.rs` | [Release relevance](../../crates/samueldb-model/src/graph/traversal.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-model/src/interoperability.rs` | [Release relevance](../../crates/samueldb-model/src/interoperability.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/key_value/entry.rs` | [Release relevance](../../crates/samueldb-model/src/key_value/entry.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-model/src/key_value/mod.rs` | [Release relevance](../../crates/samueldb-model/src/key_value/mod.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/key_value/namespace.rs` | [Release relevance](../../crates/samueldb-model/src/key_value/namespace.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-model/src/lib.rs` | [Release relevance](../../crates/samueldb-model/src/lib.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-model/src/media/asset.rs` | [Release relevance](../../crates/samueldb-model/src/media/asset.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-model/src/media/derivation.rs` | [Release relevance](../../crates/samueldb-model/src/media/derivation.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/media/extraction_result.rs` | [Release relevance](../../crates/samueldb-model/src/media/extraction_result.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-model/src/media/mod.rs` | [Release relevance](../../crates/samueldb-model/src/media/mod.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-model/src/media/review.rs` | [Release relevance](../../crates/samueldb-model/src/media/review.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-model/src/media/revision.rs` | [Release relevance](../../crates/samueldb-model/src/media/revision.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-model/src/media/selector.rs` | [Release relevance](../../crates/samueldb-model/src/media/selector.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/model.rs` | [Release relevance](../../crates/samueldb-model/src/model.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-model/src/model_descriptor.rs` | [Release relevance](../../crates/samueldb-model/src/model_descriptor.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-model/src/model_id.rs` | [Release relevance](../../crates/samueldb-model/src/model_id.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-model/src/relational/column.rs` | [Release relevance](../../crates/samueldb-model/src/relational/column.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/relational/constraint.rs` | [Release relevance](../../crates/samueldb-model/src/relational/constraint.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/relational/mod.rs` | [Release relevance](../../crates/samueldb-model/src/relational/mod.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-model/src/relational/row.rs` | [Release relevance](../../crates/samueldb-model/src/relational/row.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-model/src/relational/table.rs` | [Release relevance](../../crates/samueldb-model/src/relational/table.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-model/src/relational/view.rs` | [Release relevance](../../crates/samueldb-model/src/relational/view.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/scientific/dataset.rs` | [Release relevance](../../crates/samueldb-model/src/scientific/dataset.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-model/src/scientific/measurement.rs` | [Release relevance](../../crates/samueldb-model/src/scientific/measurement.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-model/src/scientific/mod.rs` | [Release relevance](../../crates/samueldb-model/src/scientific/mod.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-model/src/scientific/provenance.rs` | [Release relevance](../../crates/samueldb-model/src/scientific/provenance.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-model/src/spatial/coordinate.rs` | [Release relevance](../../crates/samueldb-model/src/spatial/coordinate.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-model/src/spatial/geometry.rs` | [Release relevance](../../crates/samueldb-model/src/spatial/geometry.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-model/src/spatial/mod.rs` | [Release relevance](../../crates/samueldb-model/src/spatial/mod.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-model/src/spatial/topology.rs` | [Release relevance](../../crates/samueldb-model/src/spatial/topology.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/spatial_topology.rs` | [Release relevance](../../crates/samueldb-model/src/spatial_topology.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-model/src/temporal_relationship.rs` | [Release relevance](../../crates/samueldb-model/src/temporal_relationship.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-model/src/tensor/dimension.rs` | [Release relevance](../../crates/samueldb-model/src/tensor/dimension.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/tensor/mod.rs` | [Release relevance](../../crates/samueldb-model/src/tensor/mod.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-model/src/tensor/shape.rs` | [Release relevance](../../crates/samueldb-model/src/tensor/shape.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/tensor/sparsity.rs` | [Release relevance](../../crates/samueldb-model/src/tensor/sparsity.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-model/src/tensor/tensor.rs` | [Release relevance](../../crates/samueldb-model/src/tensor/tensor.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-model/src/timeseries/mod.rs` | [Release relevance](../../crates/samueldb-model/src/timeseries/mod.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-model/src/timeseries/sample.rs` | [Release relevance](../../crates/samueldb-model/src/timeseries/sample.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-model/src/timeseries/timestamp.rs` | [Release relevance](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-model/src/timeseries/window.rs` | [Release relevance](../../crates/samueldb-model/src/timeseries/window.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-model/src/vector/embedding.rs` | [Release relevance](../../crates/samueldb-model/src/vector/embedding.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-model/src/vector/metric.rs` | [Release relevance](../../crates/samueldb-model/src/vector/metric.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-model/src/vector/mod.rs` | [Release relevance](../../crates/samueldb-model/src/vector/mod.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-model/src/vector/vector.rs` | [Release relevance](../../crates/samueldb-model/src/vector/vector.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-mvcc/src/branch_base.rs` | [Release relevance](../../crates/samueldb-mvcc/src/branch_base.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-mvcc/src/conflict.rs` | [Release relevance](../../crates/samueldb-mvcc/src/conflict.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-mvcc/src/garbage_collection.rs` | [Release relevance](../../crates/samueldb-mvcc/src/garbage_collection.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-mvcc/src/lib.rs` | [Release relevance](../../crates/samueldb-mvcc/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-mvcc/src/retention.rs` | [Release relevance](../../crates/samueldb-mvcc/src/retention.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-mvcc/src/snapshot.rs` | [Release relevance](../../crates/samueldb-mvcc/src/snapshot.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-mvcc/src/vacuum.rs` | [Release relevance](../../crates/samueldb-mvcc/src/vacuum.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-mvcc/src/version.rs` | [Release relevance](../../crates/samueldb-mvcc/src/version.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-mvcc/src/visibility.rs` | [Release relevance](../../crates/samueldb-mvcc/src/visibility.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-numeric/src/arithmetic.rs` | [Release relevance](../../crates/samueldb-numeric/src/arithmetic.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-numeric/src/bigdecimal.rs` | [Release relevance](../../crates/samueldb-numeric/src/bigdecimal.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-numeric/src/bigfloat.rs` | [Release relevance](../../crates/samueldb-numeric/src/bigfloat.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-numeric/src/bigint.rs` | [Release relevance](../../crates/samueldb-numeric/src/bigint.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-numeric/src/bigrational.rs` | [Release relevance](../../crates/samueldb-numeric/src/bigrational.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-numeric/src/comparison.rs` | [Release relevance](../../crates/samueldb-numeric/src/comparison.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-numeric/src/complex.rs` | [Release relevance](../../crates/samueldb-numeric/src/complex.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-numeric/src/conversion.rs` | [Release relevance](../../crates/samueldb-numeric/src/conversion.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-numeric/src/digit_count.rs` | [Release relevance](../../crates/samueldb-numeric/src/digit_count.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-numeric/src/expression.rs` | [Release relevance](../../crates/samueldb-numeric/src/expression.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-numeric/src/formatting.rs` | [Release relevance](../../crates/samueldb-numeric/src/formatting.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-numeric/src/interval.rs` | [Release relevance](../../crates/samueldb-numeric/src/interval.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-numeric/src/lib.rs` | [Release relevance](../../crates/samueldb-numeric/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-numeric/src/limb.rs` | [Release relevance](../../crates/samueldb-numeric/src/limb.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-numeric/src/measurement_context.rs` | [Release relevance](../../crates/samueldb-numeric/src/measurement_context.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-numeric/src/parsing.rs` | [Release relevance](../../crates/samueldb-numeric/src/parsing.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-numeric/src/precision.rs` | [Release relevance](../../crates/samueldb-numeric/src/precision.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-numeric/src/rounding.rs` | [Release relevance](../../crates/samueldb-numeric/src/rounding.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-numeric/src/sign.rs` | [Release relevance](../../crates/samueldb-numeric/src/sign.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-numeric/src/symbolic.rs` | [Release relevance](../../crates/samueldb-numeric/src/symbolic.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-numeric/src/units.rs` | [Release relevance](../../crates/samueldb-numeric/src/units.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-observability/src/diagnostics.rs` | [Release relevance](../../crates/samueldb-observability/src/diagnostics.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-observability/src/health.rs` | [Release relevance](../../crates/samueldb-observability/src/health.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-observability/src/lib.rs` | [Release relevance](../../crates/samueldb-observability/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-observability/src/logging.rs` | [Release relevance](../../crates/samueldb-observability/src/logging.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-observability/src/metrics.rs` | [Release relevance](../../crates/samueldb-observability/src/metrics.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-observability/src/redaction.rs` | [Release relevance](../../crates/samueldb-observability/src/redaction.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-observability/src/tracing.rs` | [Release relevance](../../crates/samueldb-observability/src/tracing.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-platform/src/accelerator.rs` | [Release relevance](../../crates/samueldb-platform/src/accelerator.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-platform/src/capabilities.rs` | [Release relevance](../../crates/samueldb-platform/src/capabilities.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-platform/src/filesystem.rs` | [Release relevance](../../crates/samueldb-platform/src/filesystem.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-platform/src/lib.rs` | [Release relevance](../../crates/samueldb-platform/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-platform/src/memory.rs` | [Release relevance](../../crates/samueldb-platform/src/memory.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-platform/src/memory_provider.rs` | [Release relevance](../../crates/samueldb-platform/src/memory_provider.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-platform/src/network.rs` | [Release relevance](../../crates/samueldb-platform/src/network.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-platform/src/platform.rs` | [Release relevance](../../crates/samueldb-platform/src/platform.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-platform/src/processor.rs` | [Release relevance](../../crates/samueldb-platform/src/processor.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-platform/src/provider.rs` | [Release relevance](../../crates/samueldb-platform/src/provider.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-protocol/src/codec.rs` | [Release relevance](../../crates/samueldb-protocol/src/codec.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-protocol/src/error.rs` | [Release relevance](../../crates/samueldb-protocol/src/error.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-protocol/src/framing.rs` | [Release relevance](../../crates/samueldb-protocol/src/framing.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-protocol/src/handshake.rs` | [Release relevance](../../crates/samueldb-protocol/src/handshake.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-protocol/src/lib.rs` | [Release relevance](../../crates/samueldb-protocol/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-protocol/src/message.rs` | [Release relevance](../../crates/samueldb-protocol/src/message.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-protocol/src/negotiation.rs` | [Release relevance](../../crates/samueldb-protocol/src/negotiation.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-protocol/src/version.rs` | [Release relevance](../../crates/samueldb-protocol/src/version.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/cancellation.rs` | [Release relevance](../../crates/samueldb-query/src/cancellation.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/execution/aggregation.rs` | [Release relevance](../../crates/samueldb-query/src/execution/aggregation.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-query/src/execution/distributed.rs` | [Release relevance](../../crates/samueldb-query/src/execution/distributed.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-query/src/execution/document_path.rs` | [Release relevance](../../crates/samueldb-query/src/execution/document_path.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-query/src/execution/exact_nearest.rs` | [Release relevance](../../crates/samueldb-query/src/execution/exact_nearest.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-query/src/execution/executor.rs` | [Release relevance](../../crates/samueldb-query/src/execution/executor.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-query/src/execution/filter.rs` | [Release relevance](../../crates/samueldb-query/src/execution/filter.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-query/src/execution/graph_match.rs` | [Release relevance](../../crates/samueldb-query/src/execution/graph_match.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/execution/historical.rs` | [Release relevance](../../crates/samueldb-query/src/execution/historical.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-query/src/execution/incremental_view.rs` | [Release relevance](../../crates/samueldb-query/src/execution/incremental_view.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/execution/join.rs` | [Release relevance](../../crates/samueldb-query/src/execution/join.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-query/src/execution/media_read.rs` | [Release relevance](../../crates/samueldb-query/src/execution/media_read.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/execution/media_search.rs` | [Release relevance](../../crates/samueldb-query/src/execution/media_search.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-query/src/execution/mod.rs` | [Release relevance](../../crates/samueldb-query/src/execution/mod.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/execution/operator.rs` | [Release relevance](../../crates/samueldb-query/src/execution/operator.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/execution/pipeline.rs` | [Release relevance](../../crates/samueldb-query/src/execution/pipeline.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/execution/policy_barrier.rs` | [Release relevance](../../crates/samueldb-query/src/execution/policy_barrier.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-query/src/execution/recursive.rs` | [Release relevance](../../crates/samueldb-query/src/execution/recursive.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-query/src/execution/sort.rs` | [Release relevance](../../crates/samueldb-query/src/execution/sort.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-query/src/execution/spatial_filter.rs` | [Release relevance](../../crates/samueldb-query/src/execution/spatial_filter.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/execution/spatial_join.rs` | [Release relevance](../../crates/samueldb-query/src/execution/spatial_join.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/execution/spill.rs` | [Release relevance](../../crates/samueldb-query/src/execution/spill.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-query/src/execution/subscription_filter.rs` | [Release relevance](../../crates/samueldb-query/src/execution/subscription_filter.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-query/src/execution/tensor_slice.rs` | [Release relevance](../../crates/samueldb-query/src/execution/tensor_slice.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-query/src/execution/time_buckets.rs` | [Release relevance](../../crates/samueldb-query/src/execution/time_buckets.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/explain.rs` | [Release relevance](../../crates/samueldb-query/src/explain.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/expression.rs` | [Release relevance](../../crates/samueldb-query/src/expression.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-query/src/federation.rs` | [Release relevance](../../crates/samueldb-query/src/federation.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-query/src/language/document/mod.rs` | [Release relevance](../../crates/samueldb-query/src/language/document/mod.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/language/graph/mod.rs` | [Release relevance](../../crates/samueldb-query/src/language/graph/mod.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-query/src/language/mod.rs` | [Release relevance](../../crates/samueldb-query/src/language/mod.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-query/src/language/sql/ast.rs` | [Release relevance](../../crates/samueldb-query/src/language/sql/ast.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/language/sql/lexer.rs` | [Release relevance](../../crates/samueldb-query/src/language/sql/lexer.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/language/sql/mod.rs` | [Release relevance](../../crates/samueldb-query/src/language/sql/mod.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-query/src/language/sql/parser.rs` | [Release relevance](../../crates/samueldb-query/src/language/sql/parser.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/language/sql/validation.rs` | [Release relevance](../../crates/samueldb-query/src/language/sql/validation.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-query/src/language/timeseries/mod.rs` | [Release relevance](../../crates/samueldb-query/src/language/timeseries/mod.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-query/src/language/vector/mod.rs` | [Release relevance](../../crates/samueldb-query/src/language/vector/mod.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-query/src/lib.rs` | [Release relevance](../../crates/samueldb-query/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/logical_plan.rs` | [Release relevance](../../crates/samueldb-query/src/logical_plan.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/optimizer/cost.rs` | [Release relevance](../../crates/samueldb-query/src/optimizer/cost.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/optimizer/mod.rs` | [Release relevance](../../crates/samueldb-query/src/optimizer/mod.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-query/src/optimizer/plan_selection.rs` | [Release relevance](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-query/src/optimizer/rules.rs` | [Release relevance](../../crates/samueldb-query/src/optimizer/rules.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-query/src/optimizer/statistics.rs` | [Release relevance](../../crates/samueldb-query/src/optimizer/statistics.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-query/src/parameter.rs` | [Release relevance](../../crates/samueldb-query/src/parameter.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-query/src/physical_plan.rs` | [Release relevance](../../crates/samueldb-query/src/physical_plan.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-query/src/profile.rs` | [Release relevance](../../crates/samueldb-query/src/profile.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-query/src/reproducibility.rs` | [Release relevance](../../crates/samueldb-query/src/reproducibility.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-query/src/retrieval.rs` | [Release relevance](../../crates/samueldb-query/src/retrieval.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-query/src/statement.rs` | [Release relevance](../../crates/samueldb-query/src/statement.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-query/src/validation.rs` | [Release relevance](../../crates/samueldb-query/src/validation.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-recovery/src/analysis.rs` | [Release relevance](../../crates/samueldb-recovery/src/analysis.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-recovery/src/lib.rs` | [Release relevance](../../crates/samueldb-recovery/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-recovery/src/protected_authority.rs` | [Release relevance](../../crates/samueldb-recovery/src/protected_authority.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-recovery/src/recovery_state.rs` | [Release relevance](../../crates/samueldb-recovery/src/recovery_state.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-recovery/src/redo.rs` | [Release relevance](../../crates/samueldb-recovery/src/redo.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-recovery/src/replay.rs` | [Release relevance](../../crates/samueldb-recovery/src/replay.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-recovery/src/scrub.rs` | [Release relevance](../../crates/samueldb-recovery/src/scrub.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-recovery/src/undo.rs` | [Release relevance](../../crates/samueldb-recovery/src/undo.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-recovery/src/validation.rs` | [Release relevance](../../crates/samueldb-recovery/src/validation.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-registry/src/compatibility.rs` | [Release relevance](../../crates/samueldb-registry/src/compatibility.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-registry/src/descriptor.rs` | [Release relevance](../../crates/samueldb-registry/src/descriptor.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-registry/src/discovery.rs` | [Release relevance](../../crates/samueldb-registry/src/discovery.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-registry/src/lib.rs` | [Release relevance](../../crates/samueldb-registry/src/lib.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-registry/src/negotiation.rs` | [Release relevance](../../crates/samueldb-registry/src/negotiation.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-registry/src/provider.rs` | [Release relevance](../../crates/samueldb-registry/src/provider.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-registry/src/registration.rs` | [Release relevance](../../crates/samueldb-registry/src/registration.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-registry/src/registry.rs` | [Release relevance](../../crates/samueldb-registry/src/registry.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-replication/src/acknowledgement.rs` | [Release relevance](../../crates/samueldb-replication/src/acknowledgement.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-replication/src/apply.rs` | [Release relevance](../../crates/samueldb-replication/src/apply.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-replication/src/lag.rs` | [Release relevance](../../crates/samueldb-replication/src/lag.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-replication/src/lib.rs` | [Release relevance](../../crates/samueldb-replication/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-replication/src/repair.rs` | [Release relevance](../../crates/samueldb-replication/src/repair.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-replication/src/replica.rs` | [Release relevance](../../crates/samueldb-replication/src/replica.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-replication/src/stream.rs` | [Release relevance](../../crates/samueldb-replication/src/stream.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-replication/src/verification.rs` | [Release relevance](../../crates/samueldb-replication/src/verification.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-resource/src/accounting.rs` | [Release relevance](../../crates/samueldb-resource/src/accounting.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-resource/src/admission.rs` | [Release relevance](../../crates/samueldb-resource/src/admission.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-resource/src/backpressure.rs` | [Release relevance](../../crates/samueldb-resource/src/backpressure.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-resource/src/budget.rs` | [Release relevance](../../crates/samueldb-resource/src/budget.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-resource/src/estimate.rs` | [Release relevance](../../crates/samueldb-resource/src/estimate.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-resource/src/lib.rs` | [Release relevance](../../crates/samueldb-resource/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-resource/src/priority.rs` | [Release relevance](../../crates/samueldb-resource/src/priority.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-resource/src/reservation.rs` | [Release relevance](../../crates/samueldb-resource/src/reservation.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-resource/src/usage.rs` | [Release relevance](../../crates/samueldb-resource/src/usage.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-schema/src/compatibility.rs` | [Release relevance](../../crates/samueldb-schema/src/compatibility.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-schema/src/constraint.rs` | [Release relevance](../../crates/samueldb-schema/src/constraint.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-schema/src/evolution.rs` | [Release relevance](../../crates/samueldb-schema/src/evolution.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-schema/src/field.rs` | [Release relevance](../../crates/samueldb-schema/src/field.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-schema/src/lib.rs` | [Release relevance](../../crates/samueldb-schema/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-schema/src/migration.rs` | [Release relevance](../../crates/samueldb-schema/src/migration.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-schema/src/schema.rs` | [Release relevance](../../crates/samueldb-schema/src/schema.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-schema/src/schema_id.rs` | [Release relevance](../../crates/samueldb-schema/src/schema_id.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-schema/src/schema_version.rs` | [Release relevance](../../crates/samueldb-schema/src/schema_version.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-schema/src/validation.rs` | [Release relevance](../../crates/samueldb-schema/src/validation.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-security/src/audit.rs` | [Release relevance](../../crates/samueldb-security/src/audit.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-security/src/authorization.rs` | [Release relevance](../../crates/samueldb-security/src/authorization.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-security/src/classification.rs` | [Release relevance](../../crates/samueldb-security/src/classification.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-security/src/encryption.rs` | [Release relevance](../../crates/samueldb-security/src/encryption.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-security/src/key_management.rs` | [Release relevance](../../crates/samueldb-security/src/key_management.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-security/src/key_registry.rs` | [Release relevance](../../crates/samueldb-security/src/key_registry.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-security/src/lib.rs` | [Release relevance](../../crates/samueldb-security/src/lib.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-security/src/masking.rs` | [Release relevance](../../crates/samueldb-security/src/masking.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-security/src/permission.rs` | [Release relevance](../../crates/samueldb-security/src/permission.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-security/src/policy.rs` | [Release relevance](../../crates/samueldb-security/src/policy.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-security/src/policy_admin.rs` | [Release relevance](../../crates/samueldb-security/src/policy_admin.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-security/src/policy_expression.rs` | [Release relevance](../../crates/samueldb-security/src/policy_expression.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-security/src/policy_fence.rs` | [Release relevance](../../crates/samueldb-security/src/policy_fence.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-security/src/principal.rs` | [Release relevance](../../crates/samueldb-security/src/principal.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-security/src/privacy.rs` | [Release relevance](../../crates/samueldb-security/src/privacy.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-security/src/retention.rs` | [Release relevance](../../crates/samueldb-security/src/retention.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-security/src/share_grant.rs` | [Release relevance](../../crates/samueldb-security/src/share_grant.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-server/src/admission.rs` | [Release relevance](../../crates/samueldb-server/src/admission.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-server/src/connection.rs` | [Release relevance](../../crates/samueldb-server/src/connection.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-server/src/lib.rs` | [Release relevance](../../crates/samueldb-server/src/lib.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-server/src/listener.rs` | [Release relevance](../../crates/samueldb-server/src/listener.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-server/src/request.rs` | [Release relevance](../../crates/samueldb-server/src/request.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-server/src/server.rs` | [Release relevance](../../crates/samueldb-server/src/server.contract.md#release-qualification-relevance-r126) |
| `crates/samueldb-server/src/session.rs` | [Release relevance](../../crates/samueldb-server/src/session.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-server/src/session_manager.rs` | [Release relevance](../../crates/samueldb-server/src/session_manager.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-server/src/shutdown.rs` | [Release relevance](../../crates/samueldb-server/src/shutdown.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-storage-api/src/batch.rs` | [Release relevance](../../crates/samueldb-storage-api/src/batch.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-storage-api/src/capability.rs` | [Release relevance](../../crates/samueldb-storage-api/src/capability.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-storage-api/src/config.rs` | [Release relevance](../../crates/samueldb-storage-api/src/config.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-storage-api/src/engine.rs` | [Release relevance](../../crates/samueldb-storage-api/src/engine.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-storage-api/src/error.rs` | [Release relevance](../../crates/samueldb-storage-api/src/error.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-storage-api/src/instance.rs` | [Release relevance](../../crates/samueldb-storage-api/src/instance.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-storage-api/src/iterator.rs` | [Release relevance](../../crates/samueldb-storage-api/src/iterator.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-api/src/lib.rs` | [Release relevance](../../crates/samueldb-storage-api/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-api/src/media_profile.rs` | [Release relevance](../../crates/samueldb-storage-api/src/media_profile.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-storage-api/src/transaction.rs` | [Release relevance](../../crates/samueldb-storage-api/src/transaction.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-storage-btree/src/cursor.rs` | [Release relevance](../../crates/samueldb-storage-btree/src/cursor.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-btree/src/engine.rs` | [Release relevance](../../crates/samueldb-storage-btree/src/engine.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-storage-btree/src/lib.rs` | [Release relevance](../../crates/samueldb-storage-btree/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-btree/src/node.rs` | [Release relevance](../../crates/samueldb-storage-btree/src/node.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-storage-btree/src/page.rs` | [Release relevance](../../crates/samueldb-storage-btree/src/page.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-btree/src/tree.rs` | [Release relevance](../../crates/samueldb-storage-btree/src/tree.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-storage-columnar/src/chunk.rs` | [Release relevance](../../crates/samueldb-storage-columnar/src/chunk.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-storage-columnar/src/column.rs` | [Release relevance](../../crates/samueldb-storage-columnar/src/column.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-columnar/src/encoding.rs` | [Release relevance](../../crates/samueldb-storage-columnar/src/encoding.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-storage-columnar/src/engine.rs` | [Release relevance](../../crates/samueldb-storage-columnar/src/engine.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-columnar/src/lib.rs` | [Release relevance](../../crates/samueldb-storage-columnar/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-columnar/src/segment.rs` | [Release relevance](../../crates/samueldb-storage-columnar/src/segment.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-storage-lsm/src/bloom.rs` | [Release relevance](../../crates/samueldb-storage-lsm/src/bloom.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-lsm/src/compaction.rs` | [Release relevance](../../crates/samueldb-storage-lsm/src/compaction.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-storage-lsm/src/engine.rs` | [Release relevance](../../crates/samueldb-storage-lsm/src/engine.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-lsm/src/lib.rs` | [Release relevance](../../crates/samueldb-storage-lsm/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-lsm/src/manifest.rs` | [Release relevance](../../crates/samueldb-storage-lsm/src/manifest.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-storage-lsm/src/memtable.rs` | [Release relevance](../../crates/samueldb-storage-lsm/src/memtable.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-lsm/src/run.rs` | [Release relevance](../../crates/samueldb-storage-lsm/src/run.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-storage-memory/src/engine.rs` | [Release relevance](../../crates/samueldb-storage-memory/src/engine.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-storage-memory/src/lib.rs` | [Release relevance](../../crates/samueldb-storage-memory/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-memory/src/snapshot.rs` | [Release relevance](../../crates/samueldb-storage-memory/src/snapshot.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-storage-memory/src/store.rs` | [Release relevance](../../crates/samueldb-storage-memory/src/store.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-native/src/allocator.rs` | [Release relevance](../../crates/samueldb-storage-native/src/allocator.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-native/src/checksum.rs` | [Release relevance](../../crates/samueldb-storage-native/src/checksum.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-native/src/file.rs` | [Release relevance](../../crates/samueldb-storage-native/src/file.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-storage-native/src/free_space.rs` | [Release relevance](../../crates/samueldb-storage-native/src/free_space.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-storage-native/src/io.rs` | [Release relevance](../../crates/samueldb-storage-native/src/io.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-storage-native/src/lib.rs` | [Release relevance](../../crates/samueldb-storage-native/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-native/src/manifest.rs` | [Release relevance](../../crates/samueldb-storage-native/src/manifest.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-storage-native/src/page.rs` | [Release relevance](../../crates/samueldb-storage-native/src/page.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-native/src/page_id.rs` | [Release relevance](../../crates/samueldb-storage-native/src/page_id.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-storage-native/src/protected_frame.rs` | [Release relevance](../../crates/samueldb-storage-native/src/protected_frame.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-storage-native/src/recovery.rs` | [Release relevance](../../crates/samueldb-storage-native/src/recovery.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-storage-native/src/segment.rs` | [Release relevance](../../crates/samueldb-storage-native/src/segment.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-stream/src/checkpoint.rs` | [Release relevance](../../crates/samueldb-stream/src/checkpoint.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-stream/src/delivery.rs` | [Release relevance](../../crates/samueldb-stream/src/delivery.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-stream/src/lib.rs` | [Release relevance](../../crates/samueldb-stream/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-stream/src/publisher.rs` | [Release relevance](../../crates/samueldb-stream/src/publisher.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-stream/src/restart_resume.rs` | [Release relevance](../../crates/samueldb-stream/src/restart_resume.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-stream/src/stream.rs` | [Release relevance](../../crates/samueldb-stream/src/stream.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-stream/src/subscriber.rs` | [Release relevance](../../crates/samueldb-stream/src/subscriber.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-sync/src/change.rs` | [Release relevance](../../crates/samueldb-sync/src/change.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-sync/src/checkpoint.rs` | [Release relevance](../../crates/samueldb-sync/src/checkpoint.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-sync/src/conflict.rs` | [Release relevance](../../crates/samueldb-sync/src/conflict.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-sync/src/lib.rs` | [Release relevance](../../crates/samueldb-sync/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-sync/src/offline.rs` | [Release relevance](../../crates/samueldb-sync/src/offline.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-sync/src/reconciliation.rs` | [Release relevance](../../crates/samueldb-sync/src/reconciliation.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-sync/src/schema_sync.rs` | [Release relevance](../../crates/samueldb-sync/src/schema_sync.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-sync/src/synchronizer.rs` | [Release relevance](../../crates/samueldb-sync/src/synchronizer.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-testkit/src/contract_lint.rs` | [Release relevance](../../crates/samueldb-testkit/src/contract_lint.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-testkit/src/database.rs` | [Release relevance](../../crates/samueldb-testkit/src/database.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-testkit/src/fault_injection.rs` | [Release relevance](../../crates/samueldb-testkit/src/fault_injection.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-testkit/src/fixtures.rs` | [Release relevance](../../crates/samueldb-testkit/src/fixtures.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-testkit/src/lib.rs` | [Release relevance](../../crates/samueldb-testkit/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-testkit/src/property.rs` | [Release relevance](../../crates/samueldb-testkit/src/property.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-testkit/src/recovery.rs` | [Release relevance](../../crates/samueldb-testkit/src/recovery.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-testkit/src/safe_rust_gate.rs` | [Release relevance](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-testkit/src/storage.rs` | [Release relevance](../../crates/samueldb-testkit/src/storage.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-testkit/src/transactions.rs` | [Release relevance](../../crates/samueldb-testkit/src/transactions.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-transaction/src/closed_scope.rs` | [Release relevance](../../crates/samueldb-transaction/src/closed_scope.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-transaction/src/commit.rs` | [Release relevance](../../crates/samueldb-transaction/src/commit.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-transaction/src/deadlock.rs` | [Release relevance](../../crates/samueldb-transaction/src/deadlock.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-transaction/src/durability.rs` | [Release relevance](../../crates/samueldb-transaction/src/durability.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-transaction/src/isolation.rs` | [Release relevance](../../crates/samueldb-transaction/src/isolation.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-transaction/src/job_receipts.rs` | [Release relevance](../../crates/samueldb-transaction/src/job_receipts.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-transaction/src/lib.rs` | [Release relevance](../../crates/samueldb-transaction/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-transaction/src/manager.rs` | [Release relevance](../../crates/samueldb-transaction/src/manager.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-transaction/src/retry.rs` | [Release relevance](../../crates/samueldb-transaction/src/retry.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-transaction/src/rollback.rs` | [Release relevance](../../crates/samueldb-transaction/src/rollback.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-transaction/src/savepoint.rs` | [Release relevance](../../crates/samueldb-transaction/src/savepoint.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-transaction/src/state.rs` | [Release relevance](../../crates/samueldb-transaction/src/state.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-transaction/src/transaction.rs` | [Release relevance](../../crates/samueldb-transaction/src/transaction.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-transaction/src/transaction_id.rs` | [Release relevance](../../crates/samueldb-transaction/src/transaction_id.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-types/src/array.rs` | [Release relevance](../../crates/samueldb-types/src/array.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-types/src/composite.rs` | [Release relevance](../../crates/samueldb-types/src/composite.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-types/src/extension.rs` | [Release relevance](../../crates/samueldb-types/src/extension.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-types/src/lib.rs` | [Release relevance](../../crates/samueldb-types/src/lib.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-types/src/map.rs` | [Release relevance](../../crates/samueldb-types/src/map.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-types/src/optional.rs` | [Release relevance](../../crates/samueldb-types/src/optional.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-types/src/record.rs` | [Release relevance](../../crates/samueldb-types/src/record.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-types/src/reference.rs` | [Release relevance](../../crates/samueldb-types/src/reference.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-types/src/scalar.rs` | [Release relevance](../../crates/samueldb-types/src/scalar.contract.md#release-qualification-relevance-r124) |
| `crates/samueldb-types/src/temporal_context.rs` | [Release relevance](../../crates/samueldb-types/src/temporal_context.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-types/src/type_descriptor.rs` | [Release relevance](../../crates/samueldb-types/src/type_descriptor.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-types/src/type_id.rs` | [Release relevance](../../crates/samueldb-types/src/type_id.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-types/src/type_version.rs` | [Release relevance](../../crates/samueldb-types/src/type_version.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-types/src/validation.rs` | [Release relevance](../../crates/samueldb-types/src/validation.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-types/src/value.rs` | [Release relevance](../../crates/samueldb-types/src/value.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-wal/src/archive.rs` | [Release relevance](../../crates/samueldb-wal/src/archive.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-wal/src/flush.rs` | [Release relevance](../../crates/samueldb-wal/src/flush.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-wal/src/lib.rs` | [Release relevance](../../crates/samueldb-wal/src/lib.contract.md#release-qualification-relevance-r125) |
| `crates/samueldb-wal/src/log.rs` | [Release relevance](../../crates/samueldb-wal/src/log.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-wal/src/reader.rs` | [Release relevance](../../crates/samueldb-wal/src/reader.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-wal/src/record.rs` | [Release relevance](../../crates/samueldb-wal/src/record.contract.md#release-qualification-relevance-r122) |
| `crates/samueldb-wal/src/sequence.rs` | [Release relevance](../../crates/samueldb-wal/src/sequence.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-wal/src/validation.rs` | [Release relevance](../../crates/samueldb-wal/src/validation.contract.md#release-qualification-relevance-r123) |
| `crates/samueldb-wal/src/writer.rs` | [Release relevance](../../crates/samueldb-wal/src/writer.contract.md#release-qualification-relevance-r122) |
| `examples/arbitrary_precision/src/main.rs` | [Release relevance](../../examples/arbitrary_precision/src/main.contract.md#release-qualification-relevance-r124) |
| `examples/backup_restore/src/main.rs` | [Release relevance](../../examples/backup_restore/src/main.contract.md#release-qualification-relevance-r125) |
| `examples/distributed/src/main.rs` | [Release relevance](../../examples/distributed/src/main.contract.md#release-qualification-relevance-r123) |
| `examples/document/src/main.rs` | [Release relevance](../../examples/document/src/main.contract.md#release-qualification-relevance-r124) |
| `examples/embedded/src/main.rs` | [Release relevance](../../examples/embedded/src/main.contract.md#release-qualification-relevance-r123) |
| `examples/graph/src/main.rs` | [Release relevance](../../examples/graph/src/main.contract.md#release-qualification-relevance-r124) |
| `examples/relational/src/main.rs` | [Release relevance](../../examples/relational/src/main.contract.md#release-qualification-relevance-r124) |
| `examples/transactions/src/main.rs` | [Release relevance](../../examples/transactions/src/main.contract.md#release-qualification-relevance-r124) |
| `examples/vector/src/main.rs` | [Release relevance](../../examples/vector/src/main.contract.md#release-qualification-relevance-r122) |
| `fuzz/fuzz_targets/encoding_decode.rs` | [Release relevance](../../fuzz/fuzz_targets/encoding_decode.contract.md#release-qualification-relevance-r123) |
| `fuzz/fuzz_targets/numeric_parse.rs` | [Release relevance](../../fuzz/fuzz_targets/numeric_parse.contract.md#release-qualification-relevance-r123) |
| `fuzz/fuzz_targets/protocol_decode.rs` | [Release relevance](../../fuzz/fuzz_targets/protocol_decode.contract.md#release-qualification-relevance-r124) |
| `fuzz/fuzz_targets/query_parse.rs` | [Release relevance](../../fuzz/fuzz_targets/query_parse.contract.md#release-qualification-relevance-r124) |
| `fuzz/fuzz_targets/schema_parse.rs` | [Release relevance](../../fuzz/fuzz_targets/schema_parse.contract.md#release-qualification-relevance-r124) |
| `fuzz/fuzz_targets/wal_replay.rs` | [Release relevance](../../fuzz/fuzz_targets/wal_replay.contract.md#release-qualification-relevance-r124) |
| `sdks/rust/src/lib.rs` | [Release relevance](../../sdks/rust/src/lib.contract.md#release-qualification-relevance-r122) |
| `tests/compatibility/driver_protocol.rs` | [Release relevance](../../tests/compatibility/driver_protocol.contract.md#release-qualification-relevance-r124) |
| `tests/compatibility/extension_versions.rs` | [Release relevance](../../tests/compatibility/extension_versions.contract.md#release-qualification-relevance-r124) |
| `tests/compatibility/opaque_outcome_adapters.rs` | [Release relevance](../../tests/compatibility/opaque_outcome_adapters.contract.md#release-qualification-relevance-r123) |
| `tests/compatibility/protected_bootstrap_metadata.rs` | [Release relevance](../../tests/compatibility/protected_bootstrap_metadata.contract.md#release-qualification-relevance-r123) |
| `tests/compatibility/schema_versions.rs` | [Release relevance](../../tests/compatibility/schema_versions.contract.md#release-qualification-relevance-r124) |
| `tests/compatibility/storage_formats.rs` | [Release relevance](../../tests/compatibility/storage_formats.contract.md#release-qualification-relevance-r123) |
| `tests/compatibility/w1_scoped_sessions.rs` | [Release relevance](../../tests/compatibility/w1_scoped_sessions.contract.md#release-qualification-relevance-r122) |
| `tests/fault/distributed_prepared_recovery.rs` | [Release relevance](../../tests/fault/distributed_prepared_recovery.contract.md#release-qualification-relevance-r122) |
| `tests/fault/live_authorization.rs` | [Release relevance](../../tests/fault/live_authorization.contract.md#release-qualification-relevance-r123) |
| `tests/fault/network_partition.rs` | [Release relevance](../../tests/fault/network_partition.contract.md#release-qualification-relevance-r124) |
| `tests/fault/offline_grant_expiry.rs` | [Release relevance](../../tests/fault/offline_grant_expiry.contract.md#release-qualification-relevance-r124) |
| `tests/fault/offline_reconnect_disposition.rs` | [Release relevance](../../tests/fault/offline_reconnect_disposition.contract.md#release-qualification-relevance-r124) |
| `tests/fault/online_index_cutover.rs` | [Release relevance](../../tests/fault/online_index_cutover.contract.md#release-qualification-relevance-r123) |
| `tests/fault/process_crash.rs` | [Release relevance](../../tests/fault/process_crash.contract.md#release-qualification-relevance-r122) |
| `tests/fault/protected_storage.rs` | [Release relevance](../../tests/fault/protected_storage.contract.md#release-qualification-relevance-r124) |
| `tests/fault/replica_failure.rs` | [Release relevance](../../tests/fault/replica_failure.contract.md#release-qualification-relevance-r124) |
| `tests/fault/serializable_predicate_fences.rs` | [Release relevance](../../tests/fault/serializable_predicate_fences.contract.md#release-qualification-relevance-r123) |
| `tests/fault/storage_failure.rs` | [Release relevance](../../tests/fault/storage_failure.contract.md#release-qualification-relevance-r124) |
| `tests/integration/adaptive_shadow_and_rollback.rs` | [Release relevance](../../tests/integration/adaptive_shadow_and_rollback.contract.md#release-qualification-relevance-r123) |
| `tests/integration/advanced_feature_contracts.rs` | [Release relevance](../../tests/integration/advanced_feature_contracts.contract.md#release-qualification-relevance-r124) |
| `tests/integration/archive_format_parity.rs` | [Release relevance](../../tests/integration/archive_format_parity.contract.md#release-qualification-relevance-r124) |
| `tests/integration/backup_restore.rs` | [Release relevance](../../tests/integration/backup_restore.contract.md#release-qualification-relevance-r122) |
| `tests/integration/composition_profiles.rs` | [Release relevance](../../tests/integration/composition_profiles.contract.md#release-qualification-relevance-r124) |
| `tests/integration/crash_recovery.rs` | [Release relevance](../../tests/integration/crash_recovery.contract.md#release-qualification-relevance-r124) |
| `tests/integration/database_lifecycle.rs` | [Release relevance](../../tests/integration/database_lifecycle.contract.md#release-qualification-relevance-r122) |
| `tests/integration/distributed_consistency.rs` | [Release relevance](../../tests/integration/distributed_consistency.contract.md#release-qualification-relevance-r125) |
| `tests/integration/distributed_faults.rs` | [Release relevance](../../tests/integration/distributed_faults.contract.md#release-qualification-relevance-r125) |
| `tests/integration/document_graph_authority.rs` | [Release relevance](../../tests/integration/document_graph_authority.contract.md#release-qualification-relevance-r125) |
| `tests/integration/exact_intervals_and_units.rs` | [Release relevance](../../tests/integration/exact_intervals_and_units.contract.md#release-qualification-relevance-r125) |
| `tests/integration/exact_units_and_comparison.rs` | [Release relevance](../../tests/integration/exact_units_and_comparison.contract.md#release-qualification-relevance-r125) |
| `tests/integration/external_read_language_profiles.rs` | [Release relevance](../../tests/integration/external_read_language_profiles.contract.md#release-qualification-relevance-r125) |
| `tests/integration/federation.rs` | [Release relevance](../../tests/integration/federation.contract.md#release-qualification-relevance-r123) |
| `tests/integration/forecast_explain_rebuild.rs` | [Release relevance](../../tests/integration/forecast_explain_rebuild.contract.md#release-qualification-relevance-r125) |
| `tests/integration/frontier_and_membership.rs` | [Release relevance](../../tests/integration/frontier_and_membership.contract.md#release-qualification-relevance-r125) |
| `tests/integration/governance_authority.rs` | [Release relevance](../../tests/integration/governance_authority.contract.md#release-qualification-relevance-r125) |
| `tests/integration/hardware_recovery.rs` | [Release relevance](../../tests/integration/hardware_recovery.contract.md#release-qualification-relevance-r123) |
| `tests/integration/idempotency_and_delivery_receipts.rs` | [Release relevance](../../tests/integration/idempotency_and_delivery_receipts.contract.md#release-qualification-relevance-r125) |
| `tests/integration/isolation.rs` | [Release relevance](../../tests/integration/isolation.contract.md#release-qualification-relevance-r122) |
| `tests/integration/kv_cas_and_pinned_range.rs` | [Release relevance](../../tests/integration/kv_cas_and_pinned_range.contract.md#release-qualification-relevance-r123) |
| `tests/integration/media_extraction.rs` | [Release relevance](../../tests/integration/media_extraction.contract.md#release-qualification-relevance-r122) |
| `tests/integration/media_search.rs` | [Release relevance](../../tests/integration/media_search.contract.md#release-qualification-relevance-r125) |
| `tests/integration/model_interoperability.rs` | [Release relevance](../../tests/integration/model_interoperability.contract.md#release-qualification-relevance-r125) |
| `tests/integration/multimodal_assets.rs` | [Release relevance](../../tests/integration/multimodal_assets.contract.md#release-qualification-relevance-r125) |
| `tests/integration/multimodal_qualification.rs` | [Release relevance](../../tests/integration/multimodal_qualification.contract.md#release-qualification-relevance-r125) |
| `tests/integration/numeric_extended_profiles.rs` | [Release relevance](../../tests/integration/numeric_extended_profiles.contract.md#release-qualification-relevance-r125) |
| `tests/integration/numeric_roundtrip.rs` | [Release relevance](../../tests/integration/numeric_roundtrip.contract.md#release-qualification-relevance-r122) |
| `tests/integration/offline_scope_and_merge.rs` | [Release relevance](../../tests/integration/offline_scope_and_merge.contract.md#release-qualification-relevance-r122) |
| `tests/integration/operational_interfaces.rs` | [Release relevance](../../tests/integration/operational_interfaces.contract.md#release-qualification-relevance-r125) |
| `tests/integration/outbox_interchange_and_federation.rs` | [Release relevance](../../tests/integration/outbox_interchange_and_federation.contract.md#release-qualification-relevance-r125) |
| `tests/integration/physical_adaptation.rs` | [Release relevance](../../tests/integration/physical_adaptation.contract.md#release-qualification-relevance-r125) |
| `tests/integration/policy_extension_profiles.rs` | [Release relevance](../../tests/integration/policy_extension_profiles.contract.md#release-qualification-relevance-r125) |
| `tests/integration/portability.rs` | [Release relevance](../../tests/integration/portability.contract.md#release-qualification-relevance-r123) |
| `tests/integration/portable_functions.rs` | [Release relevance](../../tests/integration/portable_functions.contract.md#release-qualification-relevance-r125) |
| `tests/integration/protected_media_and_replica_evidence.rs` | [Release relevance](../../tests/integration/protected_media_and_replica_evidence.contract.md#release-qualification-relevance-r125) |
| `tests/integration/repartitioning_maintenance_and_signals.rs` | [Release relevance](../../tests/integration/repartitioning_maintenance_and_signals.contract.md#release-qualification-relevance-r125) |
| `tests/integration/resource_isolation.rs` | [Release relevance](../../tests/integration/resource_isolation.contract.md#release-qualification-relevance-r122) |
| `tests/integration/rounded_symbolic_and_ad.rs` | [Release relevance](../../tests/integration/rounded_symbolic_and_ad.contract.md#release-qualification-relevance-r125) |
| `tests/integration/scientific_descriptors.rs` | [Release relevance](../../tests/integration/scientific_descriptors.contract.md#release-qualification-relevance-r125) |
| `tests/integration/sdk_compatibility.rs` | [Release relevance](../../tests/integration/sdk_compatibility.contract.md#release-qualification-relevance-r125) |
| `tests/integration/sdl_bounded_procedure.rs` | [Release relevance](../../tests/integration/sdl_bounded_procedure.contract.md#release-qualification-relevance-r123) |
| `tests/integration/sdl_conformance.rs` | [Release relevance](../../tests/integration/sdl_conformance.contract.md#release-qualification-relevance-r122) |
| `tests/integration/sdl_editor_and_migration_profiles.rs` | [Release relevance](../../tests/integration/sdl_editor_and_migration_profiles.contract.md#release-qualification-relevance-r125) |
| `tests/integration/security_isolation.rs` | [Release relevance](../../tests/integration/security_isolation.contract.md#release-qualification-relevance-r125) |
| `tests/integration/sparse_views_and_ocr_exports.rs` | [Release relevance](../../tests/integration/sparse_views_and_ocr_exports.contract.md#release-qualification-relevance-r126) |
| `tests/integration/storage_reorganization_and_repair.rs` | [Release relevance](../../tests/integration/storage_reorganization_and_repair.contract.md#release-qualification-relevance-r126) |
| `tests/integration/subscription_restart.rs` | [Release relevance](../../tests/integration/subscription_restart.contract.md#release-qualification-relevance-r123) |
| `tests/integration/temporal_and_spatial_profiles.rs` | [Release relevance](../../tests/integration/temporal_and_spatial_profiles.contract.md#release-qualification-relevance-r126) |
| `tests/integration/transaction_atomicity.rs` | [Release relevance](../../tests/integration/transaction_atomicity.contract.md#release-qualification-relevance-r122) |
| `tests/integration/transaction_boundaries.rs` | [Release relevance](../../tests/integration/transaction_boundaries.contract.md#release-qualification-relevance-r123) |
| `tests/integration/typed_document_patch.rs` | [Release relevance](../../tests/integration/typed_document_patch.contract.md#release-qualification-relevance-r126) |
| `tests/integration/typed_language_effects.rs` | [Release relevance](../../tests/integration/typed_language_effects.contract.md#release-qualification-relevance-r126) |
| `tests/security/authorization.rs` | [Release relevance](../../tests/security/authorization.contract.md#release-qualification-relevance-r126) |
| `tests/security/defensive_assurance.rs` | [Release relevance](../../tests/security/defensive_assurance.contract.md#release-qualification-relevance-r126) |
| `tests/security/malformed_inputs.rs` | [Release relevance](../../tests/security/malformed_inputs.contract.md#release-qualification-relevance-r126) |
| `tests/security/tenant_isolation.rs` | [Release relevance](../../tests/security/tenant_isolation.contract.md#release-qualification-relevance-r123) |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L9: Dependency and authority | Review section |
| Does not own | L9: Dependency and authority | Review section |
| Requirements | L7: literal candidate | Review context |
| Invariants | L20: literal candidate | Review context |
| Dependencies | L1: SamuelDB · Complete release index and dependency boundaries | Review section |
| Data model | L11: literal candidate | Review context |
| Interfaces | L20: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L7: literal candidate | Review context |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L7: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L20: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L7: literal candidate | Review context |
| Serialization | L11: literal candidate | Review context |
| Compatibility | L5: Release qualification | Review section |
| Observability | L11: literal candidate | Review context |
| Testing | L108: tests | Review section |
| Acceptance criteria | L5: Release qualification | Review section |
| Traceability | L1: SamuelDB · Complete release index and dependency boundaries | Review section |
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
| Ownership/dependency | L10–22, Dependency and authority; L12: Consult each owning crate's declared allowlist and the [layer boundaries](../architecture/LAYER_BOUNDARIES.md). For every target and enabled build feature inspect actual dependency graph and direct internal imports, including generated/build/test-time roles. A box in an architecture sketch or an evidence handoff in a contract does not approve a new manifest edge. A term or format owned by another module is consumed as qualified typed evidence through the current allowed seam. | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Documentary clarification only; no new target, dependency, format or qualification. Retain release index as navigation for owner boundaries. Current exact package graph is independently selected in Cargo contract; no activation inferred from dependency ceiling, trace label, fixture presence or prior release. Separate normal/test/host target and archive isolation, including no normal testkit reachability.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [466-r135-complete-implementation-evidence-index.md](466-r135-complete-implementation-evidence-index.md) · [61-release-readiness-and-open-provider-gates.md](61-release-readiness-and-open-provider-gates.md).

**REQ-D132661B9D245D784C0D-R166-01.** MUST block relation-to-dependency inference absent exact trace to selected direct edge, profile and unit kind.

**TEST-D132661B9D245D784C0D-R166-01 (NotRun; verifies REQ-D132661B9D245D784C0D-R166-01).** Proposed NotRun: historical index names archive-format next to backup; a synthetic selected archive-id1 direct edge backup→archive-format fails despite index adjacency.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
