---
document_id: "SDB-DOC-0E0631EA46BAFB4ADE8E"
title: "SamuelDB · Module prerequisites and build handoffs"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/439-r108-module-prerequisites-and-build-handoffs"
contract_level: 3
design_path: "docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "281fc2ba9337e80bac410b6cb6e377cded340f1ccd3e255243eb124d420c59be"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bf2b2e100353644355b130e7ba6a8fc39351c73fc7694367d6aa634ba0084791"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Module prerequisites and build handoffs

**Revision 108 · design only.** Adds inbound ownership, ordering and downstream handoffs to 140 companion contracts. This is distinct from the [complete scenario and sign-off register](438-r107-complete-signoff-evidence-register.md), whose 669 entries remain valid. No APIs, feature switches, format bytes or workspace dependencies are changed.

## Build in dependency order

Use the [first implementation handoff](416-r085-first-implementation-handoff.md) for controlling stages and the [Safe Rust policy](52-safe-rust-and-contract-governance.md) for target admission. The arrows below show evidence/ownership flow, not new static crate dependencies. The operational direction is supplied by existing injected interfaces, so a consumer never imports a concrete adapter to construct its own authority.

| Slice | Order of handoff | Stop before |
|---|---|---|
| Narrow values | Arithmetic and type owners → canonical typed codec → bounded accepted descriptor/value → private query or engine input. | Semantic coercion, rounded result in an exact profile, out-of-budget output or ambiguous identity. |
| Volatile admission | Restrict request and qualify capabilities → seal current provider set → reserve dimensions and open explicitly local instance → permit scoped operations. | Writer acquisition by quota alone, silent downgrade, hidden persistent side effects. |
| Native concurrency | One admitted writer and independently pinned readers → frozen typed effect → exact owner/fence check → one atomic root publication → return allowed outcome. | Partial publication, mixing roots from different cuts, releasing foreign reservations or replacing a verified newer root. |
| Isolated durability | Independently qualified D1C provider/fence → preflight/program exact synthetic format → verified terminal/barrier/root facts → scoped result or preserved uncertainty. | Unknown proof presented as verified, G1-V substitution, use as production/protected/replicated authority. |
| Optional surfaces | Qualify exact language, protocol, storage or policy capability → lower to common typed plans → authoritative admission and execution → narrowly scoped disclosure or evidence. | Second semantic/transaction authority, using a parser success as authorization, or merging an optional proof into another profile. |
| Verification | Exact known target/build graph + real owner path → independent fixture and gated hooks → bounded reviewer record. | Mock or demonstration success presented as implementation evidence, assuming a missing hook passed, or shipping fault-test control into production. |

When a module is missing an upstream authority, keep it private or unsupported until that authority exists. Do not implement an empty convenience adapter that returns an apparently qualified result, and do not promote staging or verification into publication authority. All runtime checks remain **NotRun**. Review of the pinned master clauses (P099) and final design acceptance (P100) remain open.

## Composition, ownership and native concurrency
- [`crates/samueldb-cdc/src/durable_checkpoint.rs`](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-composition/src/builder.rs`](../../crates/samueldb-composition/src/builder.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-composition/src/ports/provider_set.rs`](../../crates/samueldb-composition/src/ports/provider_set.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-composition/src/readiness.rs`](../../crates/samueldb-composition/src/readiness.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-core/src/database.rs`](../../crates/samueldb-core/src/database.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-core/src/database_builder.rs`](../../crates/samueldb-core/src/database_builder.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-core/src/lifecycle.rs`](../../crates/samueldb-core/src/lifecycle.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-distributed/src/coordinator.rs`](../../crates/samueldb-distributed/src/coordinator.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-mvcc/src/garbage_collection.rs`](../../crates/samueldb-mvcc/src/garbage_collection.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-mvcc/src/snapshot.rs`](../../crates/samueldb-mvcc/src/snapshot.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-mvcc/src/visibility.rs`](../../crates/samueldb-mvcc/src/visibility.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-resource/src/accounting.rs`](../../crates/samueldb-resource/src/accounting.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-resource/src/reservation.rs`](../../crates/samueldb-resource/src/reservation.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-sync/src/reconciliation.rs`](../../crates/samueldb-sync/src/reconciliation.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-transaction/src/commit.rs`](../../crates/samueldb-transaction/src/commit.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-transaction/src/durability.rs`](../../crates/samueldb-transaction/src/durability.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-transaction/src/manager.rs`](../../crates/samueldb-transaction/src/manager.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-transaction/src/retry.rs`](../../crates/samueldb-transaction/src/retry.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-transaction/src/state.rs`](../../crates/samueldb-transaction/src/state.contract.md#build-prerequisites-and-handoff-r108)

## Canonical values and model adapters
- [`crates/samueldb-encoding/src/checksum.rs`](../../crates/samueldb-encoding/src/checksum.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-encoding/src/decoder.rs`](../../crates/samueldb-encoding/src/decoder.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-encoding/src/encoder.rs`](../../crates/samueldb-encoding/src/encoder.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-encoding/src/numeric_encoding.rs`](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-model/src/document/update.rs`](../../crates/samueldb-model/src/document/update.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-model/src/graph/traversal.rs`](../../crates/samueldb-model/src/graph/traversal.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-model/src/key_value/entry.rs`](../../crates/samueldb-model/src/key_value/entry.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-model/src/media/derivation.rs`](../../crates/samueldb-model/src/media/derivation.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-model/src/relational/row.rs`](../../crates/samueldb-model/src/relational/row.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-model/src/tensor/tensor.rs`](../../crates/samueldb-model/src/tensor/tensor.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-model/src/vector/metric.rs`](../../crates/samueldb-model/src/vector/metric.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-numeric/src/bigdecimal.rs`](../../crates/samueldb-numeric/src/bigdecimal.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-numeric/src/bigint.rs`](../../crates/samueldb-numeric/src/bigint.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-numeric/src/bigrational.rs`](../../crates/samueldb-numeric/src/bigrational.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-numeric/src/limb.rs`](../../crates/samueldb-numeric/src/limb.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-types/src/record.rs`](../../crates/samueldb-types/src/record.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-types/src/type_descriptor.rs`](../../crates/samueldb-types/src/type_descriptor.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-types/src/type_id.rs`](../../crates/samueldb-types/src/type_id.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-types/src/value.rs`](../../crates/samueldb-types/src/value.contract.md#build-prerequisites-and-handoff-r108)

## Storage, WAL and recovery
- [`crates/samueldb-archive-format/src/ap1/manifest.rs`](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-archive-format/src/ap1/verify/coverage.rs`](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-backup/src/archive.rs`](../../crates/samueldb-backup/src/archive.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-backup/src/restore.rs`](../../crates/samueldb-backup/src/restore.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-backup/src/snapshot.rs`](../../crates/samueldb-backup/src/snapshot.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-checkpoint/src/coordinator.rs`](../../crates/samueldb-checkpoint/src/coordinator.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-checkpoint/src/metadata.rs`](../../crates/samueldb-checkpoint/src/metadata.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-checkpoint/src/validation.rs`](../../crates/samueldb-checkpoint/src/validation.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-recovery/src/analysis.rs`](../../crates/samueldb-recovery/src/analysis.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-recovery/src/replay.rs`](../../crates/samueldb-recovery/src/replay.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-storage-api/src/capability.rs`](../../crates/samueldb-storage-api/src/capability.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-storage-api/src/lib.rs`](../../crates/samueldb-storage-api/src/lib.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-storage-memory/src/engine.rs`](../../crates/samueldb-storage-memory/src/engine.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-storage-memory/src/store.rs`](../../crates/samueldb-storage-memory/src/store.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-storage-native/src/file.rs`](../../crates/samueldb-storage-native/src/file.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-storage-native/src/manifest.rs`](../../crates/samueldb-storage-native/src/manifest.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-storage-native/src/segment.rs`](../../crates/samueldb-storage-native/src/segment.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-wal/src/flush.rs`](../../crates/samueldb-wal/src/flush.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-wal/src/record.rs`](../../crates/samueldb-wal/src/record.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-wal/src/writer.rs`](../../crates/samueldb-wal/src/writer.contract.md#build-prerequisites-and-handoff-r108)

## Query binding and execution
- [`crates/samueldb-catalog/src/catalog.rs`](../../crates/samueldb-catalog/src/catalog.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-catalog/src/dependency.rs`](../../crates/samueldb-catalog/src/dependency.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-catalog/src/transaction.rs`](../../crates/samueldb-catalog/src/transaction.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-index-api/src/index_descriptor.rs`](../../crates/samueldb-index-api/src/index_descriptor.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-index-api/src/index_error.rs`](../../crates/samueldb-index-api/src/index_error.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-index-api/src/index_provider.rs`](../../crates/samueldb-index-api/src/index_provider.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-query/src/execution/executor.rs`](../../crates/samueldb-query/src/execution/executor.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-query/src/execution/policy_barrier.rs`](../../crates/samueldb-query/src/execution/policy_barrier.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-query/src/execution/spill.rs`](../../crates/samueldb-query/src/execution/spill.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-query/src/lib.rs`](../../crates/samueldb-query/src/lib.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-query/src/logical_plan.rs`](../../crates/samueldb-query/src/logical_plan.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-query/src/optimizer/plan_selection.rs`](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-query/src/optimizer/statistics.rs`](../../crates/samueldb-query/src/optimizer/statistics.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-query/src/parameter.rs`](../../crates/samueldb-query/src/parameter.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-query/src/physical_plan.rs`](../../crates/samueldb-query/src/physical_plan.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-query/src/statement.rs`](../../crates/samueldb-query/src/statement.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-query/src/validation.rs`](../../crates/samueldb-query/src/validation.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-schema/src/compatibility.rs`](../../crates/samueldb-schema/src/compatibility.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-schema/src/migration.rs`](../../crates/samueldb-schema/src/migration.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-schema/src/validation.rs`](../../crates/samueldb-schema/src/validation.contract.md#build-prerequisites-and-handoff-r108)

## Parsing, lowering and language tooling
- [`crates/languages/samueldb-language-api/src/diagnostics.rs`](../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/frontend.rs`](../../crates/languages/samueldb-language-api/src/frontend.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/lib.rs`](../../crates/languages/samueldb-language-api/src/lib.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/request.rs`](../../crates/languages/samueldb-language-api/src/request.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/surface/expression.rs`](../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/surface/graph.rs`](../../crates/languages/samueldb-language-api/src/surface/graph.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/surface/lookup.rs`](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/surface/media.rs`](../../crates/languages/samueldb-language-api/src/surface/media.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/surface/media_search.rs`](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/surface/mod.rs`](../../crates/languages/samueldb-language-api/src/surface/mod.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/surface/policy.rs`](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/surface/spatial.rs`](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/surface/subscription.rs`](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/surface/temporal.rs`](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/surface/tensor_slice.rs`](../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/surface/time_series.rs`](../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/surface/vector_search.rs`](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-language-api/src/surface/write.rs`](../../crates/languages/samueldb-language-api/src/surface/write.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-sdl/src/formatter.rs`](../../crates/languages/samueldb-sdl/src/formatter.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/languages/samueldb-sdl/src/lexer/scanner.rs`](../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#build-prerequisites-and-handoff-r108)

## Security and delivery surfaces
- [`apps/samueldb-archive-verify/src/reader.rs`](../../apps/samueldb-archive-verify/src/reader.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-cli/src/commands/restore.rs`](../../crates/samueldb-cli/src/commands/restore.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-cli/src/output.rs`](../../crates/samueldb-cli/src/output.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-client/src/client.rs`](../../crates/samueldb-client/src/client.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-client/src/transaction.rs`](../../crates/samueldb-client/src/transaction.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-config/src/config.rs`](../../crates/samueldb-config/src/config.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-config/src/validation.rs`](../../crates/samueldb-config/src/validation.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-extension-api/src/manifest.rs`](../../crates/samueldb-extension-api/src/manifest.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-extension-api/src/pure_eval.rs`](../../crates/samueldb-extension-api/src/pure_eval.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-extension-api/src/pure_validation.rs`](../../crates/samueldb-extension-api/src/pure_validation.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-observability/src/redaction.rs`](../../crates/samueldb-observability/src/redaction.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-protocol/src/codec.rs`](../../crates/samueldb-protocol/src/codec.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-protocol/src/handshake.rs`](../../crates/samueldb-protocol/src/handshake.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-security/src/encryption.rs`](../../crates/samueldb-security/src/encryption.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-security/src/policy_admin.rs`](../../crates/samueldb-security/src/policy_admin.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-security/src/policy_fence.rs`](../../crates/samueldb-security/src/policy_fence.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-server/src/admission.rs`](../../crates/samueldb-server/src/admission.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-server/src/request.rs`](../../crates/samueldb-server/src/request.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-server/src/shutdown.rs`](../../crates/samueldb-server/src/shutdown.contract.md#build-prerequisites-and-handoff-r108)
- [`sdks/rust/src/lib.rs`](../../sdks/rust/src/lib.contract.md#build-prerequisites-and-handoff-r108)

## Build and verification fixtures
- [`crates/samueldb-testkit/src/database.rs`](../../crates/samueldb-testkit/src/database.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-testkit/src/fault_injection.rs`](../../crates/samueldb-testkit/src/fault_injection.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-testkit/src/fixtures.rs`](../../crates/samueldb-testkit/src/fixtures.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-testkit/src/recovery.rs`](../../crates/samueldb-testkit/src/recovery.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-testkit/src/safe_rust_gate.rs`](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-testkit/src/storage.rs`](../../crates/samueldb-testkit/src/storage.contract.md#build-prerequisites-and-handoff-r108)
- [`crates/samueldb-testkit/src/transactions.rs`](../../crates/samueldb-testkit/src/transactions.contract.md#build-prerequisites-and-handoff-r108)
- [`examples/embedded/src/main.rs`](../../examples/embedded/src/main.contract.md#build-prerequisites-and-handoff-r108)
- [`fuzz/fuzz_targets/encoding_decode.rs`](../../fuzz/fuzz_targets/encoding_decode.contract.md#build-prerequisites-and-handoff-r108)
- [`fuzz/fuzz_targets/protocol_decode.rs`](../../fuzz/fuzz_targets/protocol_decode.contract.md#build-prerequisites-and-handoff-r108)
- [`fuzz/fuzz_targets/query_parse.rs`](../../fuzz/fuzz_targets/query_parse.contract.md#build-prerequisites-and-handoff-r108)
- [`tests/compatibility/w1_scoped_sessions.rs`](../../tests/compatibility/w1_scoped_sessions.contract.md#build-prerequisites-and-handoff-r108)
- [`tests/fault/distributed_prepared_recovery.rs`](../../tests/fault/distributed_prepared_recovery.contract.md#build-prerequisites-and-handoff-r108)
- [`tests/integration/backup_restore.rs`](../../tests/integration/backup_restore.contract.md#build-prerequisites-and-handoff-r108)
- [`tests/integration/database_lifecycle.rs`](../../tests/integration/database_lifecycle.contract.md#build-prerequisites-and-handoff-r108)
- [`tests/integration/isolation.rs`](../../tests/integration/isolation.contract.md#build-prerequisites-and-handoff-r108)
- [`tests/integration/media_extraction.rs`](../../tests/integration/media_extraction.contract.md#build-prerequisites-and-handoff-r108)
- [`tests/integration/numeric_roundtrip.rs`](../../tests/integration/numeric_roundtrip.contract.md#build-prerequisites-and-handoff-r108)
- [`tests/integration/resource_isolation.rs`](../../tests/integration/resource_isolation.contract.md#build-prerequisites-and-handoff-r108)
- [`tests/integration/transaction_atomicity.rs`](../../tests/integration/transaction_atomicity.contract.md#build-prerequisites-and-handoff-r108)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L20: Composition, ownership and native concurrency | Review section |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Dependencies | L1: SamuelDB · Module prerequisites and build handoffs | Review section |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L1: SamuelDB · Module prerequisites and build handoffs | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: SamuelDB · Module prerequisites and build handoffs | Review section |
| Concurrency | L20: Composition, ownership and native concurrency | Review section |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L130: Security and delivery surfaces | Review section |
| Errors | L18: literal candidate | Review context |
| Recovery | L64: Storage, WAL and recovery | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L18: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L152: Build and verification fixtures | Review section |
| Acceptance criteria | L18: literal candidate | Review context |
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
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
