---
document_id: "SDB-DOC-564E43B98CD385504C1E"
title: "SamuelDB · Complete build handoffs and failure decisions"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions"
contract_level: 3
design_path: "docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "b1718dfc50bd7020b55a673fa06ed6205b14d2a64dda0dbe0bd15b74964db7fa"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f3735d41eb3683b08efedac9a018d3683d37d200d5a4f18c92ad6933855a4e23"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Complete build handoffs and failure decisions

**Revision 112 · design only.** The last 40 files now have build prerequisites and handoffs. Every one of the 669 active planned Rust paths has a scenario role, sign-off criterion and build handoff, with the retired in-process C path trace-only. 72 other active companions receive explicit failure decisions. Nothing here adds behavior, an enum, a storage format, profile activation or implementation code. All runtime cases remain **NotRun**.

## Implementation order

Build the foundation, explicitly local volatile G1-V, then independently qualified synthetic D1C only if the corresponding upstream evidence exists; defer optional and production profiles to their own qualified entry gates. Current owners remain the same. Use the [release evidence register](438-r107-complete-signoff-evidence-register.md), [first implementation handoff](416-r085-first-implementation-handoff.md), [Safe Rust rules](52-safe-rust-and-contract-governance.md), and the [G1-V acceptance order](88-g1v-acceptance-and-release-order.md). Work can be parallelized on private contracts and independent fixtures, but no downstream use is considered qualified without proof from the exact upstream owner and target.

The handoff index below resolves existing per-file notes across all five handoff batches. A linked owner contract does not imply runtime execution. A failure on an optional target does not change the first target's profile. P099 master clause depth and P100 final design acceptance remain open.

## Failure decisions

| Observed evidence | Allowed disposition and next action |
|---|---|
| Explicitly unsupported target or scope | Refuse before effects. Never substitute another engine, language, consistency or authorization. A separately requested supported case is a new request, not fallback. |
| Known pre-effect refusal or cancellation | Release only the private resources and exact owner holds acquired by that attempt. Retry is a fresh admission under current scope if permitted; it is not proof the earlier case committed or was durable. |
| Known original terminal decision | Preserve original decision, identity and authoritative evidence. Return only through currently authorized scoped resolution; do not manufacture a second effect or reclassify based on client error. |
| Effect or terminal decision uncertain | Preserve relevant owner protections and the original effect identity, report typed uncertainty where applicable, and resolve using the real original authority. Never choose presumed abort or blanket blind retry. |
| Unavailable or incomparable physical/source evidence | Keep verified earlier data and authority; stop publication, promotion or reclaim. Verify closed scope before any separate cleanup. Readable bytes or equal digests alone are insufficient. |
| Sign-off checkpoint not observed | NotRun if never attempted; Incomplete if attempted but required proof/callback/observer is unavailable. Fail when an observed result contradicts required behavior. Only named unsupported scope qualifies as Unsupported. |

These choices are scoped observations, not new public status identifiers. Observe private cleanup separately from visible effect and issued outcome, and follow the exact companion for pre-/post-publication boundaries.

### First failure-decision wave

#### root
- [`crates/samueldb-core/src/database.rs`](../../crates/samueldb-core/src/database.contract.md#failure-decisions-r112)
- [`crates/samueldb-core/src/lifecycle.rs`](../../crates/samueldb-core/src/lifecycle.contract.md#failure-decisions-r112)
- [`crates/samueldb-distributed/src/coordinator.rs`](../../crates/samueldb-distributed/src/coordinator.contract.md#failure-decisions-r112)
- [`crates/samueldb-mvcc/src/snapshot.rs`](../../crates/samueldb-mvcc/src/snapshot.contract.md#failure-decisions-r112)
- [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#failure-decisions-r112)
- [`crates/samueldb-stream/src/checkpoint.rs`](../../crates/samueldb-stream/src/checkpoint.contract.md#failure-decisions-r112)
- [`crates/samueldb-sync/src/reconciliation.rs`](../../crates/samueldb-sync/src/reconciliation.contract.md#failure-decisions-r112)
- [`crates/samueldb-transaction/src/commit.rs`](../../crates/samueldb-transaction/src/commit.contract.md#failure-decisions-r112)
- [`crates/samueldb-transaction/src/manager.rs`](../../crates/samueldb-transaction/src/manager.contract.md#failure-decisions-r112)
- [`crates/samueldb-transaction/src/retry.rs`](../../crates/samueldb-transaction/src/retry.contract.md#failure-decisions-r112)

#### model
- [`crates/samueldb-encoding/src/decoder.rs`](../../crates/samueldb-encoding/src/decoder.contract.md#failure-decisions-r112)
- [`crates/samueldb-encoding/src/format_version.rs`](../../crates/samueldb-encoding/src/format_version.contract.md#failure-decisions-r112)
- [`crates/samueldb-model/src/document/update.rs`](../../crates/samueldb-model/src/document/update.contract.md#failure-decisions-r112)
- [`crates/samueldb-model/src/media/review.rs`](../../crates/samueldb-model/src/media/review.contract.md#failure-decisions-r112)
- [`crates/samueldb-model/src/tensor/sparsity.rs`](../../crates/samueldb-model/src/tensor/sparsity.contract.md#failure-decisions-r112)
- [`crates/samueldb-model/src/timeseries/window.rs`](../../crates/samueldb-model/src/timeseries/window.contract.md#failure-decisions-r112)
- [`crates/samueldb-numeric/src/arithmetic.rs`](../../crates/samueldb-numeric/src/arithmetic.contract.md#failure-decisions-r112)
- [`crates/samueldb-numeric/src/conversion.rs`](../../crates/samueldb-numeric/src/conversion.contract.md#failure-decisions-r112)
- [`crates/samueldb-types/src/extension.rs`](../../crates/samueldb-types/src/extension.contract.md#failure-decisions-r112)
- [`crates/samueldb-types/src/optional.rs`](../../crates/samueldb-types/src/optional.contract.md#failure-decisions-r112)

#### storage
- [`crates/samueldb-archive-format/src/ap1/verify/coverage.rs`](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#failure-decisions-r112)
- [`crates/samueldb-backup/src/archive.rs`](../../crates/samueldb-backup/src/archive.contract.md#failure-decisions-r112)
- [`crates/samueldb-backup/src/restore.rs`](../../crates/samueldb-backup/src/restore.contract.md#failure-decisions-r112)
- [`crates/samueldb-checkpoint/src/coordinator.rs`](../../crates/samueldb-checkpoint/src/coordinator.contract.md#failure-decisions-r112)
- [`crates/samueldb-recovery/src/replay.rs`](../../crates/samueldb-recovery/src/replay.contract.md#failure-decisions-r112)
- [`crates/samueldb-recovery/src/undo.rs`](../../crates/samueldb-recovery/src/undo.contract.md#failure-decisions-r112)
- [`crates/samueldb-storage-api/src/transaction.rs`](../../crates/samueldb-storage-api/src/transaction.contract.md#failure-decisions-r112)
- [`crates/samueldb-storage-native/src/free_space.rs`](../../crates/samueldb-storage-native/src/free_space.contract.md#failure-decisions-r112)
- [`crates/samueldb-storage-native/src/io.rs`](../../crates/samueldb-storage-native/src/io.contract.md#failure-decisions-r112)
- [`crates/samueldb-storage-native/src/manifest.rs`](../../crates/samueldb-storage-native/src/manifest.contract.md#failure-decisions-r112)
- [`crates/samueldb-wal/src/flush.rs`](../../crates/samueldb-wal/src/flush.contract.md#failure-decisions-r112)
- [`crates/samueldb-wal/src/writer.rs`](../../crates/samueldb-wal/src/writer.contract.md#failure-decisions-r112)

#### query
- [`crates/samueldb-adaptive/src/controllers.rs`](../../crates/samueldb-adaptive/src/controllers.contract.md#failure-decisions-r112)
- [`crates/samueldb-adaptive/src/rollback.rs`](../../crates/samueldb-adaptive/src/rollback.contract.md#failure-decisions-r112)
- [`crates/samueldb-catalog/src/transaction.rs`](../../crates/samueldb-catalog/src/transaction.contract.md#failure-decisions-r112)
- [`crates/samueldb-index-api/src/index_scan.rs`](../../crates/samueldb-index-api/src/index_scan.contract.md#failure-decisions-r112)
- [`crates/samueldb-query/src/execution/filter.rs`](../../crates/samueldb-query/src/execution/filter.contract.md#failure-decisions-r112)
- [`crates/samueldb-query/src/execution/join.rs`](../../crates/samueldb-query/src/execution/join.contract.md#failure-decisions-r112)
- [`crates/samueldb-query/src/execution/policy_barrier.rs`](../../crates/samueldb-query/src/execution/policy_barrier.contract.md#failure-decisions-r112)
- [`crates/samueldb-query/src/execution/spill.rs`](../../crates/samueldb-query/src/execution/spill.contract.md#failure-decisions-r112)
- [`crates/samueldb-query/src/federation.rs`](../../crates/samueldb-query/src/federation.contract.md#failure-decisions-r112)
- [`crates/samueldb-schema/src/validation.rs`](../../crates/samueldb-schema/src/validation.contract.md#failure-decisions-r112)

#### language
- [`crates/languages/samueldb-language-api/src/diagnostics.rs`](../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#failure-decisions-r112)
- [`crates/languages/samueldb-language-api/src/frontend.rs`](../../crates/languages/samueldb-language-api/src/frontend.contract.md#failure-decisions-r112)
- [`crates/languages/samueldb-language-api/src/surface/lookup.rs`](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#failure-decisions-r112)
- [`crates/languages/samueldb-language-api/src/surface/media.rs`](../../crates/languages/samueldb-language-api/src/surface/media.contract.md#failure-decisions-r112)
- [`crates/languages/samueldb-language-api/src/surface/policy.rs`](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#failure-decisions-r112)
- [`crates/languages/samueldb-language-api/src/surface/subscription.rs`](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#failure-decisions-r112)
- [`crates/languages/samueldb-language-api/src/surface/temporal.rs`](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#failure-decisions-r112)
- [`crates/languages/samueldb-language-api/src/surface/vector_search.rs`](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#failure-decisions-r112)
- [`crates/languages/samueldb-sdl/src/formatter.rs`](../../crates/languages/samueldb-sdl/src/formatter.contract.md#failure-decisions-r112)
- [`crates/languages/samueldb-sdl/src/parser/write.rs`](../../crates/languages/samueldb-sdl/src/parser/write.contract.md#failure-decisions-r112)

#### ops
- [`crates/samueldb-cli/src/commands/restore.rs`](../../crates/samueldb-cli/src/commands/restore.contract.md#failure-decisions-r112)
- [`crates/samueldb-client/src/transaction.rs`](../../crates/samueldb-client/src/transaction.contract.md#failure-decisions-r112)
- [`crates/samueldb-config/src/reload.rs`](../../crates/samueldb-config/src/reload.contract.md#failure-decisions-r112)
- [`crates/samueldb-extension-api/src/pure_eval.rs`](../../crates/samueldb-extension-api/src/pure_eval.contract.md#failure-decisions-r112)
- [`crates/samueldb-governance/src/private_releases.rs`](../../crates/samueldb-governance/src/private_releases.contract.md#failure-decisions-r112)
- [`crates/samueldb-protocol/src/framing.rs`](../../crates/samueldb-protocol/src/framing.contract.md#failure-decisions-r112)
- [`crates/samueldb-registry/src/provider.rs`](../../crates/samueldb-registry/src/provider.contract.md#failure-decisions-r112)
- [`crates/samueldb-security/src/encryption.rs`](../../crates/samueldb-security/src/encryption.contract.md#failure-decisions-r112)
- [`crates/samueldb-security/src/policy_fence.rs`](../../crates/samueldb-security/src/policy_fence.contract.md#failure-decisions-r112)
- [`crates/samueldb-server/src/request.rs`](../../crates/samueldb-server/src/request.contract.md#failure-decisions-r112)

#### tests
- [`crates/samueldb-testkit/src/fault_injection.rs`](../../crates/samueldb-testkit/src/fault_injection.contract.md#failure-decisions-r112)
- [`crates/samueldb-testkit/src/safe_rust_gate.rs`](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#failure-decisions-r112)
- [`fuzz/fuzz_targets/query_parse.rs`](../../fuzz/fuzz_targets/query_parse.contract.md#failure-decisions-r112)
- [`fuzz/fuzz_targets/wal_replay.rs`](../../fuzz/fuzz_targets/wal_replay.contract.md#failure-decisions-r112)
- [`tests/fault/offline_reconnect_disposition.rs`](../../tests/fault/offline_reconnect_disposition.contract.md#failure-decisions-r112)
- [`tests/fault/process_crash.rs`](../../tests/fault/process_crash.contract.md#failure-decisions-r112)
- [`tests/integration/backup_restore.rs`](../../tests/integration/backup_restore.contract.md#failure-decisions-r112)
- [`tests/integration/numeric_roundtrip.rs`](../../tests/integration/numeric_roundtrip.contract.md#failure-decisions-r112)
- [`tests/integration/physical_adaptation.rs`](../../tests/integration/physical_adaptation.contract.md#failure-decisions-r112)
- [`tests/integration/subscription_restart.rs`](../../tests/integration/subscription_restart.contract.md#failure-decisions-r112)

## All active file build handoffs

| Planned Rust source | Prerequisite and handoff |
|---|---|
| `apps/samueldb-admin/src/main.rs` | [Build handoff](../../apps/samueldb-admin/src/main.contract.md#build-prerequisites-and-handoff-r110) |
| `apps/samueldb-admin/src/workflow_runner.rs` | [Build handoff](../../apps/samueldb-admin/src/workflow_runner.contract.md#build-prerequisites-and-handoff-r110) |
| `apps/samueldb-archive-verify/src/main.rs` | [Build handoff](../../apps/samueldb-archive-verify/src/main.contract.md#build-prerequisites-and-handoff-r110) |
| `apps/samueldb-archive-verify/src/reader.rs` | [Build handoff](../../apps/samueldb-archive-verify/src/reader.contract.md#build-prerequisites-and-handoff-r108) |
| `apps/samueldb-server/src/main.rs` | [Build handoff](../../apps/samueldb-server/src/main.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-language-api/src/diagnostics.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/frontend.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/frontend.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/lib.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/lib.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/request.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/request.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/surface/expression.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/surface/graph.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/surface/graph.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/surface/lookup.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/surface/media.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/surface/media.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/surface/media_search.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/surface/mod.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/surface/mod.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/surface/policy.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/surface/spatial.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/surface/subscription.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/surface/temporal.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/surface/tensor_slice.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/surface/time_series.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/surface/vector_search.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-language-api/src/surface/write.rs` | [Build handoff](../../crates/languages/samueldb-language-api/src/surface/write.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-sdl/src/ast/mod.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/ast/mod.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/ast/statement.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/ast/statement.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/ast/write.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/ast/write.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/formatter.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/formatter.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-sdl/src/lexer/mod.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/lexer/scanner.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/languages/samueldb-sdl/src/lib.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/lib.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/lowering.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/lowering.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/lowering/write.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/lowering/write.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/parser/document_read.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/parser/expression.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/parser/expression.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/parser/graph.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/parser/key_lookup.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/parser/media_read.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/parser/media_search.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/parser/mod.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/parser/mod.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/parser/policy.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/parser/policy.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/parser/spatial.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/parser/statement.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/parser/subscription.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/parser/temporal.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/parser/tensor_slice.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/parser/time_series.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/parser/vector_search.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/languages/samueldb-sdl/src/parser/write.rs` | [Build handoff](../../crates/languages/samueldb-sdl/src/parser/write.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-adaptive/src/anomaly.rs` | [Build handoff](../../crates/samueldb-adaptive/src/anomaly.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-adaptive/src/cache_advisor.rs` | [Build handoff](../../crates/samueldb-adaptive/src/cache_advisor.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-adaptive/src/compression_advisor.rs` | [Build handoff](../../crates/samueldb-adaptive/src/compression_advisor.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-adaptive/src/controllers.rs` | [Build handoff](../../crates/samueldb-adaptive/src/controllers.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-adaptive/src/index_advisor.rs` | [Build handoff](../../crates/samueldb-adaptive/src/index_advisor.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-adaptive/src/intelligence.rs` | [Build handoff](../../crates/samueldb-adaptive/src/intelligence.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-adaptive/src/lib.rs` | [Build handoff](../../crates/samueldb-adaptive/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-adaptive/src/observation.rs` | [Build handoff](../../crates/samueldb-adaptive/src/observation.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-adaptive/src/partition_advisor.rs` | [Build handoff](../../crates/samueldb-adaptive/src/partition_advisor.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-adaptive/src/policy.rs` | [Build handoff](../../crates/samueldb-adaptive/src/policy.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-adaptive/src/prediction.rs` | [Build handoff](../../crates/samueldb-adaptive/src/prediction.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-adaptive/src/recommendation.rs` | [Build handoff](../../crates/samueldb-adaptive/src/recommendation.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-adaptive/src/rollback.rs` | [Build handoff](../../crates/samueldb-adaptive/src/rollback.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-adaptive/src/storage_advisor.rs` | [Build handoff](../../crates/samueldb-adaptive/src/storage_advisor.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-adaptive/src/workload.rs` | [Build handoff](../../crates/samueldb-adaptive/src/workload.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-archive-format/src/ap1/manifest.rs` | [Build handoff](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-archive-format/src/ap1/member.rs` | [Build handoff](../../crates/samueldb-archive-format/src/ap1/member.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-archive-format/src/ap1/mod.rs` | [Build handoff](../../crates/samueldb-archive-format/src/ap1/mod.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-archive-format/src/ap1/verify/coverage.rs` | [Build handoff](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-archive-format/src/ap1/verify/mod.rs` | [Build handoff](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-archive-format/src/error.rs` | [Build handoff](../../crates/samueldb-archive-format/src/error.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-archive-format/src/lib.rs` | [Build handoff](../../crates/samueldb-archive-format/src/lib.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-backup/src/archive.rs` | [Build handoff](../../crates/samueldb-backup/src/archive.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-backup/src/backup.rs` | [Build handoff](../../crates/samueldb-backup/src/backup.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-backup/src/distributed_cut.rs` | [Build handoff](../../crates/samueldb-backup/src/distributed_cut.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-backup/src/incremental.rs` | [Build handoff](../../crates/samueldb-backup/src/incremental.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-backup/src/lib.rs` | [Build handoff](../../crates/samueldb-backup/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-backup/src/point_in_time.rs` | [Build handoff](../../crates/samueldb-backup/src/point_in_time.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-backup/src/protected_cut.rs` | [Build handoff](../../crates/samueldb-backup/src/protected_cut.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-backup/src/restore.rs` | [Build handoff](../../crates/samueldb-backup/src/restore.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-backup/src/snapshot.rs` | [Build handoff](../../crates/samueldb-backup/src/snapshot.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-backup/src/verification.rs` | [Build handoff](../../crates/samueldb-backup/src/verification.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-catalog/src/catalog.rs` | [Build handoff](../../crates/samueldb-catalog/src/catalog.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-catalog/src/dependency.rs` | [Build handoff](../../crates/samueldb-catalog/src/dependency.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-catalog/src/lib.rs` | [Build handoff](../../crates/samueldb-catalog/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-catalog/src/metadata.rs` | [Build handoff](../../crates/samueldb-catalog/src/metadata.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-catalog/src/namespace.rs` | [Build handoff](../../crates/samueldb-catalog/src/namespace.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-catalog/src/object.rs` | [Build handoff](../../crates/samueldb-catalog/src/object.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-catalog/src/object_id.rs` | [Build handoff](../../crates/samueldb-catalog/src/object_id.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-catalog/src/transaction.rs` | [Build handoff](../../crates/samueldb-catalog/src/transaction.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-catalog/src/validation.rs` | [Build handoff](../../crates/samueldb-catalog/src/validation.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-catalog/src/version.rs` | [Build handoff](../../crates/samueldb-catalog/src/version.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-cdc/src/change_feed.rs` | [Build handoff](../../crates/samueldb-cdc/src/change_feed.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-cdc/src/change_record.rs` | [Build handoff](../../crates/samueldb-cdc/src/change_record.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-cdc/src/checkpoint_format.rs` | [Build handoff](../../crates/samueldb-cdc/src/checkpoint_format.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-cdc/src/cursor.rs` | [Build handoff](../../crates/samueldb-cdc/src/cursor.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-cdc/src/durable_checkpoint.rs` | [Build handoff](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-cdc/src/lib.rs` | [Build handoff](../../crates/samueldb-cdc/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-cdc/src/retention.rs` | [Build handoff](../../crates/samueldb-cdc/src/retention.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-checkpoint/src/checkpoint.rs` | [Build handoff](../../crates/samueldb-checkpoint/src/checkpoint.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-checkpoint/src/coordinator.rs` | [Build handoff](../../crates/samueldb-checkpoint/src/coordinator.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-checkpoint/src/lib.rs` | [Build handoff](../../crates/samueldb-checkpoint/src/lib.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-checkpoint/src/metadata.rs` | [Build handoff](../../crates/samueldb-checkpoint/src/metadata.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-checkpoint/src/validation.rs` | [Build handoff](../../crates/samueldb-checkpoint/src/validation.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-cli/src/commands/backup.rs` | [Build handoff](../../crates/samueldb-cli/src/commands/backup.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-cli/src/commands/cluster.rs` | [Build handoff](../../crates/samueldb-cli/src/commands/cluster.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-cli/src/commands/database.rs` | [Build handoff](../../crates/samueldb-cli/src/commands/database.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-cli/src/commands/diagnostics.rs` | [Build handoff](../../crates/samueldb-cli/src/commands/diagnostics.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-cli/src/commands/mod.rs` | [Build handoff](../../crates/samueldb-cli/src/commands/mod.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-cli/src/commands/query.rs` | [Build handoff](../../crates/samueldb-cli/src/commands/query.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-cli/src/commands/restore.rs` | [Build handoff](../../crates/samueldb-cli/src/commands/restore.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-cli/src/commands/schema.rs` | [Build handoff](../../crates/samueldb-cli/src/commands/schema.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-cli/src/commands/status.rs` | [Build handoff](../../crates/samueldb-cli/src/commands/status.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-cli/src/commands/user.rs` | [Build handoff](../../crates/samueldb-cli/src/commands/user.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-cli/src/lib.rs` | [Build handoff](../../crates/samueldb-cli/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-cli/src/main.rs` | [Build handoff](../../crates/samueldb-cli/src/main.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-cli/src/output.rs` | [Build handoff](../../crates/samueldb-cli/src/output.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-client/src/client.rs` | [Build handoff](../../crates/samueldb-client/src/client.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-client/src/connection.rs` | [Build handoff](../../crates/samueldb-client/src/connection.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-client/src/error.rs` | [Build handoff](../../crates/samueldb-client/src/error.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-client/src/foreign_source.rs` | [Build handoff](../../crates/samueldb-client/src/foreign_source.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-client/src/lib.rs` | [Build handoff](../../crates/samueldb-client/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-client/src/pool.rs` | [Build handoff](../../crates/samueldb-client/src/pool.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-client/src/transaction.rs` | [Build handoff](../../crates/samueldb-client/src/transaction.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-cluster/src/discovery.rs` | [Build handoff](../../crates/samueldb-cluster/src/discovery.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-cluster/src/health.rs` | [Build handoff](../../crates/samueldb-cluster/src/health.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-cluster/src/lib.rs` | [Build handoff](../../crates/samueldb-cluster/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-cluster/src/membership.rs` | [Build handoff](../../crates/samueldb-cluster/src/membership.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-cluster/src/node.rs` | [Build handoff](../../crates/samueldb-cluster/src/node.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-cluster/src/placement.rs` | [Build handoff](../../crates/samueldb-cluster/src/placement.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-cluster/src/rebalancing.rs` | [Build handoff](../../crates/samueldb-cluster/src/rebalancing.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-cluster/src/topology.rs` | [Build handoff](../../crates/samueldb-cluster/src/topology.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-composition/src/builder.rs` | [Build handoff](../../crates/samueldb-composition/src/builder.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-composition/src/lib.rs` | [Build handoff](../../crates/samueldb-composition/src/lib.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-composition/src/ports/mod.rs` | [Build handoff](../../crates/samueldb-composition/src/ports/mod.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-composition/src/ports/provider_set.rs` | [Build handoff](../../crates/samueldb-composition/src/ports/provider_set.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-composition/src/profile/mod.rs` | [Build handoff](../../crates/samueldb-composition/src/profile/mod.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-composition/src/profile/negotiation.rs` | [Build handoff](../../crates/samueldb-composition/src/profile/negotiation.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-composition/src/readiness.rs` | [Build handoff](../../crates/samueldb-composition/src/readiness.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-config/src/config.rs` | [Build handoff](../../crates/samueldb-config/src/config.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-config/src/defaults.rs` | [Build handoff](../../crates/samueldb-config/src/defaults.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-config/src/lib.rs` | [Build handoff](../../crates/samueldb-config/src/lib.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-config/src/loader.rs` | [Build handoff](../../crates/samueldb-config/src/loader.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-config/src/reload.rs` | [Build handoff](../../crates/samueldb-config/src/reload.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-config/src/validation.rs` | [Build handoff](../../crates/samueldb-config/src/validation.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-core/src/capability.rs` | [Build handoff](../../crates/samueldb-core/src/capability.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-core/src/context.rs` | [Build handoff](../../crates/samueldb-core/src/context.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-core/src/database.rs` | [Build handoff](../../crates/samueldb-core/src/database.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-core/src/database_builder.rs` | [Build handoff](../../crates/samueldb-core/src/database_builder.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-core/src/database_descriptor.rs` | [Build handoff](../../crates/samueldb-core/src/database_descriptor.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-core/src/database_id.rs` | [Build handoff](../../crates/samueldb-core/src/database_id.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-core/src/identity.rs` | [Build handoff](../../crates/samueldb-core/src/identity.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-core/src/lib.rs` | [Build handoff](../../crates/samueldb-core/src/lib.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-core/src/lifecycle.rs` | [Build handoff](../../crates/samueldb-core/src/lifecycle.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-core/src/prelude.rs` | [Build handoff](../../crates/samueldb-core/src/prelude.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-core/src/version.rs` | [Build handoff](../../crates/samueldb-core/src/version.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-distributed/src/consensus.rs` | [Build handoff](../../crates/samueldb-distributed/src/consensus.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-distributed/src/coordinator.rs` | [Build handoff](../../crates/samueldb-distributed/src/coordinator.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-distributed/src/lib.rs` | [Build handoff](../../crates/samueldb-distributed/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-distributed/src/partition.rs` | [Build handoff](../../crates/samueldb-distributed/src/partition.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-distributed/src/query.rs` | [Build handoff](../../crates/samueldb-distributed/src/query.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-distributed/src/rebalance.rs` | [Build handoff](../../crates/samueldb-distributed/src/rebalance.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-distributed/src/recovery.rs` | [Build handoff](../../crates/samueldb-distributed/src/recovery.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-distributed/src/routing.rs` | [Build handoff](../../crates/samueldb-distributed/src/routing.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-distributed/src/shard.rs` | [Build handoff](../../crates/samueldb-distributed/src/shard.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-distributed/src/transaction.rs` | [Build handoff](../../crates/samueldb-distributed/src/transaction.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-encoding/src/canonical.rs` | [Build handoff](../../crates/samueldb-encoding/src/canonical.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-encoding/src/checksum.rs` | [Build handoff](../../crates/samueldb-encoding/src/checksum.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-encoding/src/compatibility.rs` | [Build handoff](../../crates/samueldb-encoding/src/compatibility.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-encoding/src/composite_encoding.rs` | [Build handoff](../../crates/samueldb-encoding/src/composite_encoding.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-encoding/src/decoder.rs` | [Build handoff](../../crates/samueldb-encoding/src/decoder.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-encoding/src/encoder.rs` | [Build handoff](../../crates/samueldb-encoding/src/encoder.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-encoding/src/format_version.rs` | [Build handoff](../../crates/samueldb-encoding/src/format_version.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-encoding/src/interchange.rs` | [Build handoff](../../crates/samueldb-encoding/src/interchange.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-encoding/src/lib.rs` | [Build handoff](../../crates/samueldb-encoding/src/lib.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-encoding/src/numeric_encoding.rs` | [Build handoff](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-encoding/src/type_encoding.rs` | [Build handoff](../../crates/samueldb-encoding/src/type_encoding.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-encoding/src/validation.rs` | [Build handoff](../../crates/samueldb-encoding/src/validation.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-error/src/diagnostic.rs` | [Build handoff](../../crates/samueldb-error/src/diagnostic.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-error/src/error.rs` | [Build handoff](../../crates/samueldb-error/src/error.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-error/src/error_category.rs` | [Build handoff](../../crates/samueldb-error/src/error_category.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-error/src/error_code.rs` | [Build handoff](../../crates/samueldb-error/src/error_code.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-error/src/error_context.rs` | [Build handoff](../../crates/samueldb-error/src/error_context.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-error/src/lib.rs` | [Build handoff](../../crates/samueldb-error/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-error/src/result.rs` | [Build handoff](../../crates/samueldb-error/src/result.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-extension-api/src/capability.rs` | [Build handoff](../../crates/samueldb-extension-api/src/capability.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-extension-api/src/compatibility.rs` | [Build handoff](../../crates/samueldb-extension-api/src/compatibility.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-extension-api/src/extension.rs` | [Build handoff](../../crates/samueldb-extension-api/src/extension.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-extension-api/src/lib.rs` | [Build handoff](../../crates/samueldb-extension-api/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-extension-api/src/lifecycle.rs` | [Build handoff](../../crates/samueldb-extension-api/src/lifecycle.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-extension-api/src/manifest.rs` | [Build handoff](../../crates/samueldb-extension-api/src/manifest.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-extension-api/src/permission.rs` | [Build handoff](../../crates/samueldb-extension-api/src/permission.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-extension-api/src/portable_function.rs` | [Build handoff](../../crates/samueldb-extension-api/src/portable_function.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-extension-api/src/pure_eval.rs` | [Build handoff](../../crates/samueldb-extension-api/src/pure_eval.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-extension-api/src/pure_validation.rs` | [Build handoff](../../crates/samueldb-extension-api/src/pure_validation.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-extension-api/src/version.rs` | [Build handoff](../../crates/samueldb-extension-api/src/version.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-governance/src/classification.rs` | [Build handoff](../../crates/samueldb-governance/src/classification.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-governance/src/evidence_scope.rs` | [Build handoff](../../crates/samueldb-governance/src/evidence_scope.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-governance/src/lib.rs` | [Build handoff](../../crates/samueldb-governance/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-governance/src/lineage.rs` | [Build handoff](../../crates/samueldb-governance/src/lineage.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-governance/src/private_releases.rs` | [Build handoff](../../crates/samueldb-governance/src/private_releases.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-governance/src/provenance.rs` | [Build handoff](../../crates/samueldb-governance/src/provenance.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-governance/src/quality.rs` | [Build handoff](../../crates/samueldb-governance/src/quality.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-governance/src/residency.rs` | [Build handoff](../../crates/samueldb-governance/src/residency.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-governance/src/retention.rs` | [Build handoff](../../crates/samueldb-governance/src/retention.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-index-api/src/index.rs` | [Build handoff](../../crates/samueldb-index-api/src/index.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-index-api/src/index_descriptor.rs` | [Build handoff](../../crates/samueldb-index-api/src/index_descriptor.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-index-api/src/index_error.rs` | [Build handoff](../../crates/samueldb-index-api/src/index_error.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-index-api/src/index_key.rs` | [Build handoff](../../crates/samueldb-index-api/src/index_key.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-index-api/src/index_provider.rs` | [Build handoff](../../crates/samueldb-index-api/src/index_provider.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-index-api/src/index_scan.rs` | [Build handoff](../../crates/samueldb-index-api/src/index_scan.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-index-api/src/lib.rs` | [Build handoff](../../crates/samueldb-index-api/src/lib.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-index-btree/src/lib.rs` | [Build handoff](../../crates/samueldb-index-btree/src/lib.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-index-hash/src/lib.rs` | [Build handoff](../../crates/samueldb-index-hash/src/lib.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-index-inverted/src/lib.rs` | [Build handoff](../../crates/samueldb-index-inverted/src/lib.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-index-spatial/src/lib.rs` | [Build handoff](../../crates/samueldb-index-spatial/src/lib.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-index-vector/src/lib.rs` | [Build handoff](../../crates/samueldb-index-vector/src/lib.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-ingestion/src/bulk.rs` | [Build handoff](../../crates/samueldb-ingestion/src/bulk.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-ingestion/src/import.rs` | [Build handoff](../../crates/samueldb-ingestion/src/import.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-ingestion/src/lib.rs` | [Build handoff](../../crates/samueldb-ingestion/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-ingestion/src/media_extract_job.rs` | [Build handoff](../../crates/samueldb-ingestion/src/media_extract_job.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-ingestion/src/media_stage.rs` | [Build handoff](../../crates/samueldb-ingestion/src/media_stage.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-ingestion/src/pipeline.rs` | [Build handoff](../../crates/samueldb-ingestion/src/pipeline.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-ingestion/src/source.rs` | [Build handoff](../../crates/samueldb-ingestion/src/source.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-ingestion/src/validation.rs` | [Build handoff](../../crates/samueldb-ingestion/src/validation.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-migration/src/branch_merge.rs` | [Build handoff](../../crates/samueldb-migration/src/branch_merge.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-migration/src/compatibility.rs` | [Build handoff](../../crates/samueldb-migration/src/compatibility.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-migration/src/executor.rs` | [Build handoff](../../crates/samueldb-migration/src/executor.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-migration/src/lib.rs` | [Build handoff](../../crates/samueldb-migration/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-migration/src/mapping_plan.rs` | [Build handoff](../../crates/samueldb-migration/src/mapping_plan.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-migration/src/migration.rs` | [Build handoff](../../crates/samueldb-migration/src/migration.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-migration/src/planner.rs` | [Build handoff](../../crates/samueldb-migration/src/planner.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-migration/src/portable_archive.rs` | [Build handoff](../../crates/samueldb-migration/src/portable_archive.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-migration/src/rollback.rs` | [Build handoff](../../crates/samueldb-migration/src/rollback.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-migration/src/validator.rs` | [Build handoff](../../crates/samueldb-migration/src/validator.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/adapter.rs` | [Build handoff](../../crates/samueldb-model/src/adapter.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/digital_twin.rs` | [Build handoff](../../crates/samueldb-model/src/digital_twin.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/document/document.rs` | [Build handoff](../../crates/samueldb-model/src/document/document.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/document/mod.rs` | [Build handoff](../../crates/samueldb-model/src/document/mod.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/document/path.rs` | [Build handoff](../../crates/samueldb-model/src/document/path.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/document/update.rs` | [Build handoff](../../crates/samueldb-model/src/document/update.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-model/src/domain_event.rs` | [Build handoff](../../crates/samueldb-model/src/domain_event.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/embedding_space.rs` | [Build handoff](../../crates/samueldb-model/src/embedding_space.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-model/src/event/event.rs` | [Build handoff](../../crates/samueldb-model/src/event/event.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-model/src/event/event_metadata.rs` | [Build handoff](../../crates/samueldb-model/src/event/event_metadata.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-model/src/event/mod.rs` | [Build handoff](../../crates/samueldb-model/src/event/mod.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/graph/edge.rs` | [Build handoff](../../crates/samueldb-model/src/graph/edge.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/graph/mod.rs` | [Build handoff](../../crates/samueldb-model/src/graph/mod.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/graph/node.rs` | [Build handoff](../../crates/samueldb-model/src/graph/node.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/graph/path.rs` | [Build handoff](../../crates/samueldb-model/src/graph/path.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-model/src/graph/traversal.rs` | [Build handoff](../../crates/samueldb-model/src/graph/traversal.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-model/src/interoperability.rs` | [Build handoff](../../crates/samueldb-model/src/interoperability.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/key_value/entry.rs` | [Build handoff](../../crates/samueldb-model/src/key_value/entry.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-model/src/key_value/mod.rs` | [Build handoff](../../crates/samueldb-model/src/key_value/mod.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/key_value/namespace.rs` | [Build handoff](../../crates/samueldb-model/src/key_value/namespace.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/lib.rs` | [Build handoff](../../crates/samueldb-model/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/media/asset.rs` | [Build handoff](../../crates/samueldb-model/src/media/asset.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/media/derivation.rs` | [Build handoff](../../crates/samueldb-model/src/media/derivation.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-model/src/media/extraction_result.rs` | [Build handoff](../../crates/samueldb-model/src/media/extraction_result.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-model/src/media/mod.rs` | [Build handoff](../../crates/samueldb-model/src/media/mod.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/media/review.rs` | [Build handoff](../../crates/samueldb-model/src/media/review.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-model/src/media/revision.rs` | [Build handoff](../../crates/samueldb-model/src/media/revision.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-model/src/media/selector.rs` | [Build handoff](../../crates/samueldb-model/src/media/selector.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-model/src/model.rs` | [Build handoff](../../crates/samueldb-model/src/model.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/model_descriptor.rs` | [Build handoff](../../crates/samueldb-model/src/model_descriptor.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/model_id.rs` | [Build handoff](../../crates/samueldb-model/src/model_id.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/relational/column.rs` | [Build handoff](../../crates/samueldb-model/src/relational/column.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/relational/constraint.rs` | [Build handoff](../../crates/samueldb-model/src/relational/constraint.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/relational/mod.rs` | [Build handoff](../../crates/samueldb-model/src/relational/mod.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-model/src/relational/row.rs` | [Build handoff](../../crates/samueldb-model/src/relational/row.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-model/src/relational/table.rs` | [Build handoff](../../crates/samueldb-model/src/relational/table.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-model/src/relational/view.rs` | [Build handoff](../../crates/samueldb-model/src/relational/view.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-model/src/scientific/dataset.rs` | [Build handoff](../../crates/samueldb-model/src/scientific/dataset.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-model/src/scientific/measurement.rs` | [Build handoff](../../crates/samueldb-model/src/scientific/measurement.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-model/src/scientific/mod.rs` | [Build handoff](../../crates/samueldb-model/src/scientific/mod.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-model/src/scientific/provenance.rs` | [Build handoff](../../crates/samueldb-model/src/scientific/provenance.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-model/src/spatial/coordinate.rs` | [Build handoff](../../crates/samueldb-model/src/spatial/coordinate.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-model/src/spatial/geometry.rs` | [Build handoff](../../crates/samueldb-model/src/spatial/geometry.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-model/src/spatial/mod.rs` | [Build handoff](../../crates/samueldb-model/src/spatial/mod.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-model/src/spatial/topology.rs` | [Build handoff](../../crates/samueldb-model/src/spatial/topology.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-model/src/spatial_topology.rs` | [Build handoff](../../crates/samueldb-model/src/spatial_topology.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-model/src/temporal_relationship.rs` | [Build handoff](../../crates/samueldb-model/src/temporal_relationship.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-model/src/tensor/dimension.rs` | [Build handoff](../../crates/samueldb-model/src/tensor/dimension.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-model/src/tensor/mod.rs` | [Build handoff](../../crates/samueldb-model/src/tensor/mod.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-model/src/tensor/shape.rs` | [Build handoff](../../crates/samueldb-model/src/tensor/shape.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-model/src/tensor/sparsity.rs` | [Build handoff](../../crates/samueldb-model/src/tensor/sparsity.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-model/src/tensor/tensor.rs` | [Build handoff](../../crates/samueldb-model/src/tensor/tensor.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-model/src/timeseries/mod.rs` | [Build handoff](../../crates/samueldb-model/src/timeseries/mod.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-model/src/timeseries/sample.rs` | [Build handoff](../../crates/samueldb-model/src/timeseries/sample.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-model/src/timeseries/timestamp.rs` | [Build handoff](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-model/src/timeseries/window.rs` | [Build handoff](../../crates/samueldb-model/src/timeseries/window.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-model/src/vector/embedding.rs` | [Build handoff](../../crates/samueldb-model/src/vector/embedding.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-model/src/vector/metric.rs` | [Build handoff](../../crates/samueldb-model/src/vector/metric.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-model/src/vector/mod.rs` | [Build handoff](../../crates/samueldb-model/src/vector/mod.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-model/src/vector/vector.rs` | [Build handoff](../../crates/samueldb-model/src/vector/vector.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-mvcc/src/branch_base.rs` | [Build handoff](../../crates/samueldb-mvcc/src/branch_base.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-mvcc/src/conflict.rs` | [Build handoff](../../crates/samueldb-mvcc/src/conflict.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-mvcc/src/garbage_collection.rs` | [Build handoff](../../crates/samueldb-mvcc/src/garbage_collection.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-mvcc/src/lib.rs` | [Build handoff](../../crates/samueldb-mvcc/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-mvcc/src/retention.rs` | [Build handoff](../../crates/samueldb-mvcc/src/retention.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-mvcc/src/snapshot.rs` | [Build handoff](../../crates/samueldb-mvcc/src/snapshot.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-mvcc/src/vacuum.rs` | [Build handoff](../../crates/samueldb-mvcc/src/vacuum.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-mvcc/src/version.rs` | [Build handoff](../../crates/samueldb-mvcc/src/version.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-mvcc/src/visibility.rs` | [Build handoff](../../crates/samueldb-mvcc/src/visibility.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-numeric/src/arithmetic.rs` | [Build handoff](../../crates/samueldb-numeric/src/arithmetic.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-numeric/src/bigdecimal.rs` | [Build handoff](../../crates/samueldb-numeric/src/bigdecimal.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-numeric/src/bigfloat.rs` | [Build handoff](../../crates/samueldb-numeric/src/bigfloat.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-numeric/src/bigint.rs` | [Build handoff](../../crates/samueldb-numeric/src/bigint.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-numeric/src/bigrational.rs` | [Build handoff](../../crates/samueldb-numeric/src/bigrational.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-numeric/src/comparison.rs` | [Build handoff](../../crates/samueldb-numeric/src/comparison.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-numeric/src/complex.rs` | [Build handoff](../../crates/samueldb-numeric/src/complex.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-numeric/src/conversion.rs` | [Build handoff](../../crates/samueldb-numeric/src/conversion.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-numeric/src/digit_count.rs` | [Build handoff](../../crates/samueldb-numeric/src/digit_count.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-numeric/src/expression.rs` | [Build handoff](../../crates/samueldb-numeric/src/expression.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-numeric/src/formatting.rs` | [Build handoff](../../crates/samueldb-numeric/src/formatting.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-numeric/src/interval.rs` | [Build handoff](../../crates/samueldb-numeric/src/interval.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-numeric/src/lib.rs` | [Build handoff](../../crates/samueldb-numeric/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-numeric/src/limb.rs` | [Build handoff](../../crates/samueldb-numeric/src/limb.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-numeric/src/measurement_context.rs` | [Build handoff](../../crates/samueldb-numeric/src/measurement_context.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-numeric/src/parsing.rs` | [Build handoff](../../crates/samueldb-numeric/src/parsing.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-numeric/src/precision.rs` | [Build handoff](../../crates/samueldb-numeric/src/precision.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-numeric/src/rounding.rs` | [Build handoff](../../crates/samueldb-numeric/src/rounding.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-numeric/src/sign.rs` | [Build handoff](../../crates/samueldb-numeric/src/sign.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-numeric/src/symbolic.rs` | [Build handoff](../../crates/samueldb-numeric/src/symbolic.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-numeric/src/units.rs` | [Build handoff](../../crates/samueldb-numeric/src/units.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-observability/src/diagnostics.rs` | [Build handoff](../../crates/samueldb-observability/src/diagnostics.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-observability/src/health.rs` | [Build handoff](../../crates/samueldb-observability/src/health.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-observability/src/lib.rs` | [Build handoff](../../crates/samueldb-observability/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-observability/src/logging.rs` | [Build handoff](../../crates/samueldb-observability/src/logging.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-observability/src/metrics.rs` | [Build handoff](../../crates/samueldb-observability/src/metrics.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-observability/src/redaction.rs` | [Build handoff](../../crates/samueldb-observability/src/redaction.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-observability/src/tracing.rs` | [Build handoff](../../crates/samueldb-observability/src/tracing.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-platform/src/accelerator.rs` | [Build handoff](../../crates/samueldb-platform/src/accelerator.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-platform/src/capabilities.rs` | [Build handoff](../../crates/samueldb-platform/src/capabilities.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-platform/src/filesystem.rs` | [Build handoff](../../crates/samueldb-platform/src/filesystem.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-platform/src/lib.rs` | [Build handoff](../../crates/samueldb-platform/src/lib.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-platform/src/memory.rs` | [Build handoff](../../crates/samueldb-platform/src/memory.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-platform/src/memory_provider.rs` | [Build handoff](../../crates/samueldb-platform/src/memory_provider.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-platform/src/network.rs` | [Build handoff](../../crates/samueldb-platform/src/network.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-platform/src/platform.rs` | [Build handoff](../../crates/samueldb-platform/src/platform.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-platform/src/processor.rs` | [Build handoff](../../crates/samueldb-platform/src/processor.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-platform/src/provider.rs` | [Build handoff](../../crates/samueldb-platform/src/provider.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-protocol/src/codec.rs` | [Build handoff](../../crates/samueldb-protocol/src/codec.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-protocol/src/error.rs` | [Build handoff](../../crates/samueldb-protocol/src/error.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-protocol/src/framing.rs` | [Build handoff](../../crates/samueldb-protocol/src/framing.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-protocol/src/handshake.rs` | [Build handoff](../../crates/samueldb-protocol/src/handshake.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-protocol/src/lib.rs` | [Build handoff](../../crates/samueldb-protocol/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-protocol/src/message.rs` | [Build handoff](../../crates/samueldb-protocol/src/message.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-protocol/src/negotiation.rs` | [Build handoff](../../crates/samueldb-protocol/src/negotiation.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-protocol/src/version.rs` | [Build handoff](../../crates/samueldb-protocol/src/version.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-query/src/cancellation.rs` | [Build handoff](../../crates/samueldb-query/src/cancellation.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-query/src/execution/aggregation.rs` | [Build handoff](../../crates/samueldb-query/src/execution/aggregation.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-query/src/execution/distributed.rs` | [Build handoff](../../crates/samueldb-query/src/execution/distributed.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/execution/document_path.rs` | [Build handoff](../../crates/samueldb-query/src/execution/document_path.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/execution/exact_nearest.rs` | [Build handoff](../../crates/samueldb-query/src/execution/exact_nearest.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-query/src/execution/executor.rs` | [Build handoff](../../crates/samueldb-query/src/execution/executor.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-query/src/execution/filter.rs` | [Build handoff](../../crates/samueldb-query/src/execution/filter.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-query/src/execution/graph_match.rs` | [Build handoff](../../crates/samueldb-query/src/execution/graph_match.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/execution/historical.rs` | [Build handoff](../../crates/samueldb-query/src/execution/historical.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-query/src/execution/incremental_view.rs` | [Build handoff](../../crates/samueldb-query/src/execution/incremental_view.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/execution/join.rs` | [Build handoff](../../crates/samueldb-query/src/execution/join.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-query/src/execution/media_read.rs` | [Build handoff](../../crates/samueldb-query/src/execution/media_read.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-query/src/execution/media_search.rs` | [Build handoff](../../crates/samueldb-query/src/execution/media_search.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/execution/mod.rs` | [Build handoff](../../crates/samueldb-query/src/execution/mod.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/execution/operator.rs` | [Build handoff](../../crates/samueldb-query/src/execution/operator.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/execution/pipeline.rs` | [Build handoff](../../crates/samueldb-query/src/execution/pipeline.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-query/src/execution/policy_barrier.rs` | [Build handoff](../../crates/samueldb-query/src/execution/policy_barrier.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-query/src/execution/recursive.rs` | [Build handoff](../../crates/samueldb-query/src/execution/recursive.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-query/src/execution/sort.rs` | [Build handoff](../../crates/samueldb-query/src/execution/sort.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/execution/spatial_filter.rs` | [Build handoff](../../crates/samueldb-query/src/execution/spatial_filter.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/execution/spatial_join.rs` | [Build handoff](../../crates/samueldb-query/src/execution/spatial_join.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/execution/spill.rs` | [Build handoff](../../crates/samueldb-query/src/execution/spill.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-query/src/execution/subscription_filter.rs` | [Build handoff](../../crates/samueldb-query/src/execution/subscription_filter.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-query/src/execution/tensor_slice.rs` | [Build handoff](../../crates/samueldb-query/src/execution/tensor_slice.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-query/src/execution/time_buckets.rs` | [Build handoff](../../crates/samueldb-query/src/execution/time_buckets.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-query/src/explain.rs` | [Build handoff](../../crates/samueldb-query/src/explain.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-query/src/expression.rs` | [Build handoff](../../crates/samueldb-query/src/expression.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/federation.rs` | [Build handoff](../../crates/samueldb-query/src/federation.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/language/document/mod.rs` | [Build handoff](../../crates/samueldb-query/src/language/document/mod.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/language/graph/mod.rs` | [Build handoff](../../crates/samueldb-query/src/language/graph/mod.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/language/mod.rs` | [Build handoff](../../crates/samueldb-query/src/language/mod.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/language/sql/ast.rs` | [Build handoff](../../crates/samueldb-query/src/language/sql/ast.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/language/sql/lexer.rs` | [Build handoff](../../crates/samueldb-query/src/language/sql/lexer.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/language/sql/mod.rs` | [Build handoff](../../crates/samueldb-query/src/language/sql/mod.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/language/sql/parser.rs` | [Build handoff](../../crates/samueldb-query/src/language/sql/parser.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/language/sql/validation.rs` | [Build handoff](../../crates/samueldb-query/src/language/sql/validation.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/language/timeseries/mod.rs` | [Build handoff](../../crates/samueldb-query/src/language/timeseries/mod.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/language/vector/mod.rs` | [Build handoff](../../crates/samueldb-query/src/language/vector/mod.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-query/src/lib.rs` | [Build handoff](../../crates/samueldb-query/src/lib.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-query/src/logical_plan.rs` | [Build handoff](../../crates/samueldb-query/src/logical_plan.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-query/src/optimizer/cost.rs` | [Build handoff](../../crates/samueldb-query/src/optimizer/cost.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-query/src/optimizer/mod.rs` | [Build handoff](../../crates/samueldb-query/src/optimizer/mod.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-query/src/optimizer/plan_selection.rs` | [Build handoff](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-query/src/optimizer/rules.rs` | [Build handoff](../../crates/samueldb-query/src/optimizer/rules.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-query/src/optimizer/statistics.rs` | [Build handoff](../../crates/samueldb-query/src/optimizer/statistics.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-query/src/parameter.rs` | [Build handoff](../../crates/samueldb-query/src/parameter.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-query/src/physical_plan.rs` | [Build handoff](../../crates/samueldb-query/src/physical_plan.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-query/src/profile.rs` | [Build handoff](../../crates/samueldb-query/src/profile.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-query/src/reproducibility.rs` | [Build handoff](../../crates/samueldb-query/src/reproducibility.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-query/src/retrieval.rs` | [Build handoff](../../crates/samueldb-query/src/retrieval.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-query/src/statement.rs` | [Build handoff](../../crates/samueldb-query/src/statement.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-query/src/validation.rs` | [Build handoff](../../crates/samueldb-query/src/validation.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-recovery/src/analysis.rs` | [Build handoff](../../crates/samueldb-recovery/src/analysis.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-recovery/src/lib.rs` | [Build handoff](../../crates/samueldb-recovery/src/lib.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-recovery/src/protected_authority.rs` | [Build handoff](../../crates/samueldb-recovery/src/protected_authority.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-recovery/src/recovery_state.rs` | [Build handoff](../../crates/samueldb-recovery/src/recovery_state.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-recovery/src/redo.rs` | [Build handoff](../../crates/samueldb-recovery/src/redo.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-recovery/src/replay.rs` | [Build handoff](../../crates/samueldb-recovery/src/replay.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-recovery/src/scrub.rs` | [Build handoff](../../crates/samueldb-recovery/src/scrub.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-recovery/src/undo.rs` | [Build handoff](../../crates/samueldb-recovery/src/undo.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-recovery/src/validation.rs` | [Build handoff](../../crates/samueldb-recovery/src/validation.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-registry/src/compatibility.rs` | [Build handoff](../../crates/samueldb-registry/src/compatibility.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-registry/src/descriptor.rs` | [Build handoff](../../crates/samueldb-registry/src/descriptor.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-registry/src/discovery.rs` | [Build handoff](../../crates/samueldb-registry/src/discovery.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-registry/src/lib.rs` | [Build handoff](../../crates/samueldb-registry/src/lib.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-registry/src/negotiation.rs` | [Build handoff](../../crates/samueldb-registry/src/negotiation.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-registry/src/provider.rs` | [Build handoff](../../crates/samueldb-registry/src/provider.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-registry/src/registration.rs` | [Build handoff](../../crates/samueldb-registry/src/registration.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-registry/src/registry.rs` | [Build handoff](../../crates/samueldb-registry/src/registry.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-replication/src/acknowledgement.rs` | [Build handoff](../../crates/samueldb-replication/src/acknowledgement.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-replication/src/apply.rs` | [Build handoff](../../crates/samueldb-replication/src/apply.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-replication/src/lag.rs` | [Build handoff](../../crates/samueldb-replication/src/lag.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-replication/src/lib.rs` | [Build handoff](../../crates/samueldb-replication/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-replication/src/repair.rs` | [Build handoff](../../crates/samueldb-replication/src/repair.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-replication/src/replica.rs` | [Build handoff](../../crates/samueldb-replication/src/replica.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-replication/src/stream.rs` | [Build handoff](../../crates/samueldb-replication/src/stream.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-replication/src/verification.rs` | [Build handoff](../../crates/samueldb-replication/src/verification.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-resource/src/accounting.rs` | [Build handoff](../../crates/samueldb-resource/src/accounting.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-resource/src/admission.rs` | [Build handoff](../../crates/samueldb-resource/src/admission.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-resource/src/backpressure.rs` | [Build handoff](../../crates/samueldb-resource/src/backpressure.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-resource/src/budget.rs` | [Build handoff](../../crates/samueldb-resource/src/budget.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-resource/src/estimate.rs` | [Build handoff](../../crates/samueldb-resource/src/estimate.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-resource/src/lib.rs` | [Build handoff](../../crates/samueldb-resource/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-resource/src/priority.rs` | [Build handoff](../../crates/samueldb-resource/src/priority.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-resource/src/reservation.rs` | [Build handoff](../../crates/samueldb-resource/src/reservation.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-resource/src/usage.rs` | [Build handoff](../../crates/samueldb-resource/src/usage.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-schema/src/compatibility.rs` | [Build handoff](../../crates/samueldb-schema/src/compatibility.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-schema/src/constraint.rs` | [Build handoff](../../crates/samueldb-schema/src/constraint.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-schema/src/evolution.rs` | [Build handoff](../../crates/samueldb-schema/src/evolution.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-schema/src/field.rs` | [Build handoff](../../crates/samueldb-schema/src/field.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-schema/src/lib.rs` | [Build handoff](../../crates/samueldb-schema/src/lib.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-schema/src/migration.rs` | [Build handoff](../../crates/samueldb-schema/src/migration.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-schema/src/schema.rs` | [Build handoff](../../crates/samueldb-schema/src/schema.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-schema/src/schema_id.rs` | [Build handoff](../../crates/samueldb-schema/src/schema_id.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-schema/src/schema_version.rs` | [Build handoff](../../crates/samueldb-schema/src/schema_version.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-schema/src/validation.rs` | [Build handoff](../../crates/samueldb-schema/src/validation.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-security/src/audit.rs` | [Build handoff](../../crates/samueldb-security/src/audit.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-security/src/authorization.rs` | [Build handoff](../../crates/samueldb-security/src/authorization.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-security/src/classification.rs` | [Build handoff](../../crates/samueldb-security/src/classification.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-security/src/encryption.rs` | [Build handoff](../../crates/samueldb-security/src/encryption.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-security/src/key_management.rs` | [Build handoff](../../crates/samueldb-security/src/key_management.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-security/src/key_registry.rs` | [Build handoff](../../crates/samueldb-security/src/key_registry.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-security/src/lib.rs` | [Build handoff](../../crates/samueldb-security/src/lib.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-security/src/masking.rs` | [Build handoff](../../crates/samueldb-security/src/masking.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-security/src/permission.rs` | [Build handoff](../../crates/samueldb-security/src/permission.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-security/src/policy.rs` | [Build handoff](../../crates/samueldb-security/src/policy.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-security/src/policy_admin.rs` | [Build handoff](../../crates/samueldb-security/src/policy_admin.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-security/src/policy_expression.rs` | [Build handoff](../../crates/samueldb-security/src/policy_expression.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-security/src/policy_fence.rs` | [Build handoff](../../crates/samueldb-security/src/policy_fence.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-security/src/principal.rs` | [Build handoff](../../crates/samueldb-security/src/principal.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-security/src/privacy.rs` | [Build handoff](../../crates/samueldb-security/src/privacy.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-security/src/retention.rs` | [Build handoff](../../crates/samueldb-security/src/retention.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-security/src/share_grant.rs` | [Build handoff](../../crates/samueldb-security/src/share_grant.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-server/src/admission.rs` | [Build handoff](../../crates/samueldb-server/src/admission.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-server/src/connection.rs` | [Build handoff](../../crates/samueldb-server/src/connection.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-server/src/lib.rs` | [Build handoff](../../crates/samueldb-server/src/lib.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-server/src/listener.rs` | [Build handoff](../../crates/samueldb-server/src/listener.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-server/src/request.rs` | [Build handoff](../../crates/samueldb-server/src/request.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-server/src/server.rs` | [Build handoff](../../crates/samueldb-server/src/server.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-server/src/session.rs` | [Build handoff](../../crates/samueldb-server/src/session.contract.md#build-prerequisites-and-handoff-r112) |
| `crates/samueldb-server/src/session_manager.rs` | [Build handoff](../../crates/samueldb-server/src/session_manager.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-server/src/shutdown.rs` | [Build handoff](../../crates/samueldb-server/src/shutdown.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-storage-api/src/batch.rs` | [Build handoff](../../crates/samueldb-storage-api/src/batch.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-api/src/capability.rs` | [Build handoff](../../crates/samueldb-storage-api/src/capability.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-storage-api/src/config.rs` | [Build handoff](../../crates/samueldb-storage-api/src/config.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-storage-api/src/engine.rs` | [Build handoff](../../crates/samueldb-storage-api/src/engine.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-storage-api/src/error.rs` | [Build handoff](../../crates/samueldb-storage-api/src/error.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-storage-api/src/instance.rs` | [Build handoff](../../crates/samueldb-storage-api/src/instance.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-api/src/iterator.rs` | [Build handoff](../../crates/samueldb-storage-api/src/iterator.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-api/src/lib.rs` | [Build handoff](../../crates/samueldb-storage-api/src/lib.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-storage-api/src/media_profile.rs` | [Build handoff](../../crates/samueldb-storage-api/src/media_profile.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-storage-api/src/transaction.rs` | [Build handoff](../../crates/samueldb-storage-api/src/transaction.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-storage-btree/src/cursor.rs` | [Build handoff](../../crates/samueldb-storage-btree/src/cursor.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-storage-btree/src/engine.rs` | [Build handoff](../../crates/samueldb-storage-btree/src/engine.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-storage-btree/src/lib.rs` | [Build handoff](../../crates/samueldb-storage-btree/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-storage-btree/src/node.rs` | [Build handoff](../../crates/samueldb-storage-btree/src/node.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-btree/src/page.rs` | [Build handoff](../../crates/samueldb-storage-btree/src/page.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-btree/src/tree.rs` | [Build handoff](../../crates/samueldb-storage-btree/src/tree.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-columnar/src/chunk.rs` | [Build handoff](../../crates/samueldb-storage-columnar/src/chunk.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-columnar/src/column.rs` | [Build handoff](../../crates/samueldb-storage-columnar/src/column.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-columnar/src/encoding.rs` | [Build handoff](../../crates/samueldb-storage-columnar/src/encoding.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-columnar/src/engine.rs` | [Build handoff](../../crates/samueldb-storage-columnar/src/engine.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-storage-columnar/src/lib.rs` | [Build handoff](../../crates/samueldb-storage-columnar/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-storage-columnar/src/segment.rs` | [Build handoff](../../crates/samueldb-storage-columnar/src/segment.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-storage-lsm/src/bloom.rs` | [Build handoff](../../crates/samueldb-storage-lsm/src/bloom.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-storage-lsm/src/compaction.rs` | [Build handoff](../../crates/samueldb-storage-lsm/src/compaction.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-lsm/src/engine.rs` | [Build handoff](../../crates/samueldb-storage-lsm/src/engine.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-storage-lsm/src/lib.rs` | [Build handoff](../../crates/samueldb-storage-lsm/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-storage-lsm/src/manifest.rs` | [Build handoff](../../crates/samueldb-storage-lsm/src/manifest.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-storage-lsm/src/memtable.rs` | [Build handoff](../../crates/samueldb-storage-lsm/src/memtable.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-lsm/src/run.rs` | [Build handoff](../../crates/samueldb-storage-lsm/src/run.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-memory/src/engine.rs` | [Build handoff](../../crates/samueldb-storage-memory/src/engine.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-storage-memory/src/lib.rs` | [Build handoff](../../crates/samueldb-storage-memory/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-storage-memory/src/snapshot.rs` | [Build handoff](../../crates/samueldb-storage-memory/src/snapshot.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-memory/src/store.rs` | [Build handoff](../../crates/samueldb-storage-memory/src/store.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-storage-native/src/allocator.rs` | [Build handoff](../../crates/samueldb-storage-native/src/allocator.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-native/src/checksum.rs` | [Build handoff](../../crates/samueldb-storage-native/src/checksum.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-storage-native/src/file.rs` | [Build handoff](../../crates/samueldb-storage-native/src/file.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-storage-native/src/free_space.rs` | [Build handoff](../../crates/samueldb-storage-native/src/free_space.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-storage-native/src/io.rs` | [Build handoff](../../crates/samueldb-storage-native/src/io.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-storage-native/src/lib.rs` | [Build handoff](../../crates/samueldb-storage-native/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-storage-native/src/manifest.rs` | [Build handoff](../../crates/samueldb-storage-native/src/manifest.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-storage-native/src/page.rs` | [Build handoff](../../crates/samueldb-storage-native/src/page.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-native/src/page_id.rs` | [Build handoff](../../crates/samueldb-storage-native/src/page_id.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-native/src/protected_frame.rs` | [Build handoff](../../crates/samueldb-storage-native/src/protected_frame.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-storage-native/src/recovery.rs` | [Build handoff](../../crates/samueldb-storage-native/src/recovery.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-storage-native/src/segment.rs` | [Build handoff](../../crates/samueldb-storage-native/src/segment.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-stream/src/checkpoint.rs` | [Build handoff](../../crates/samueldb-stream/src/checkpoint.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-stream/src/delivery.rs` | [Build handoff](../../crates/samueldb-stream/src/delivery.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-stream/src/lib.rs` | [Build handoff](../../crates/samueldb-stream/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-stream/src/publisher.rs` | [Build handoff](../../crates/samueldb-stream/src/publisher.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-stream/src/restart_resume.rs` | [Build handoff](../../crates/samueldb-stream/src/restart_resume.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-stream/src/stream.rs` | [Build handoff](../../crates/samueldb-stream/src/stream.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-stream/src/subscriber.rs` | [Build handoff](../../crates/samueldb-stream/src/subscriber.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-sync/src/change.rs` | [Build handoff](../../crates/samueldb-sync/src/change.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-sync/src/checkpoint.rs` | [Build handoff](../../crates/samueldb-sync/src/checkpoint.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-sync/src/conflict.rs` | [Build handoff](../../crates/samueldb-sync/src/conflict.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-sync/src/lib.rs` | [Build handoff](../../crates/samueldb-sync/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-sync/src/offline.rs` | [Build handoff](../../crates/samueldb-sync/src/offline.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-sync/src/reconciliation.rs` | [Build handoff](../../crates/samueldb-sync/src/reconciliation.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-sync/src/schema_sync.rs` | [Build handoff](../../crates/samueldb-sync/src/schema_sync.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-sync/src/synchronizer.rs` | [Build handoff](../../crates/samueldb-sync/src/synchronizer.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-testkit/src/contract_lint.rs` | [Build handoff](../../crates/samueldb-testkit/src/contract_lint.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-testkit/src/database.rs` | [Build handoff](../../crates/samueldb-testkit/src/database.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-testkit/src/fault_injection.rs` | [Build handoff](../../crates/samueldb-testkit/src/fault_injection.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-testkit/src/fixtures.rs` | [Build handoff](../../crates/samueldb-testkit/src/fixtures.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-testkit/src/lib.rs` | [Build handoff](../../crates/samueldb-testkit/src/lib.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-testkit/src/property.rs` | [Build handoff](../../crates/samueldb-testkit/src/property.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-testkit/src/recovery.rs` | [Build handoff](../../crates/samueldb-testkit/src/recovery.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-testkit/src/safe_rust_gate.rs` | [Build handoff](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-testkit/src/storage.rs` | [Build handoff](../../crates/samueldb-testkit/src/storage.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-testkit/src/transactions.rs` | [Build handoff](../../crates/samueldb-testkit/src/transactions.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-transaction/src/closed_scope.rs` | [Build handoff](../../crates/samueldb-transaction/src/closed_scope.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-transaction/src/commit.rs` | [Build handoff](../../crates/samueldb-transaction/src/commit.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-transaction/src/deadlock.rs` | [Build handoff](../../crates/samueldb-transaction/src/deadlock.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-transaction/src/durability.rs` | [Build handoff](../../crates/samueldb-transaction/src/durability.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-transaction/src/isolation.rs` | [Build handoff](../../crates/samueldb-transaction/src/isolation.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-transaction/src/job_receipts.rs` | [Build handoff](../../crates/samueldb-transaction/src/job_receipts.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-transaction/src/lib.rs` | [Build handoff](../../crates/samueldb-transaction/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-transaction/src/manager.rs` | [Build handoff](../../crates/samueldb-transaction/src/manager.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-transaction/src/retry.rs` | [Build handoff](../../crates/samueldb-transaction/src/retry.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-transaction/src/rollback.rs` | [Build handoff](../../crates/samueldb-transaction/src/rollback.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-transaction/src/savepoint.rs` | [Build handoff](../../crates/samueldb-transaction/src/savepoint.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-transaction/src/state.rs` | [Build handoff](../../crates/samueldb-transaction/src/state.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-transaction/src/transaction.rs` | [Build handoff](../../crates/samueldb-transaction/src/transaction.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-transaction/src/transaction_id.rs` | [Build handoff](../../crates/samueldb-transaction/src/transaction_id.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-types/src/array.rs` | [Build handoff](../../crates/samueldb-types/src/array.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-types/src/composite.rs` | [Build handoff](../../crates/samueldb-types/src/composite.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-types/src/extension.rs` | [Build handoff](../../crates/samueldb-types/src/extension.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-types/src/lib.rs` | [Build handoff](../../crates/samueldb-types/src/lib.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-types/src/map.rs` | [Build handoff](../../crates/samueldb-types/src/map.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-types/src/optional.rs` | [Build handoff](../../crates/samueldb-types/src/optional.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-types/src/record.rs` | [Build handoff](../../crates/samueldb-types/src/record.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-types/src/reference.rs` | [Build handoff](../../crates/samueldb-types/src/reference.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-types/src/scalar.rs` | [Build handoff](../../crates/samueldb-types/src/scalar.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-types/src/temporal_context.rs` | [Build handoff](../../crates/samueldb-types/src/temporal_context.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-types/src/type_descriptor.rs` | [Build handoff](../../crates/samueldb-types/src/type_descriptor.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-types/src/type_id.rs` | [Build handoff](../../crates/samueldb-types/src/type_id.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-types/src/type_version.rs` | [Build handoff](../../crates/samueldb-types/src/type_version.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-types/src/validation.rs` | [Build handoff](../../crates/samueldb-types/src/validation.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-types/src/value.rs` | [Build handoff](../../crates/samueldb-types/src/value.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-wal/src/archive.rs` | [Build handoff](../../crates/samueldb-wal/src/archive.contract.md#build-prerequisites-and-handoff-r109) |
| `crates/samueldb-wal/src/flush.rs` | [Build handoff](../../crates/samueldb-wal/src/flush.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-wal/src/lib.rs` | [Build handoff](../../crates/samueldb-wal/src/lib.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-wal/src/log.rs` | [Build handoff](../../crates/samueldb-wal/src/log.contract.md#build-prerequisites-and-handoff-r111) |
| `crates/samueldb-wal/src/reader.rs` | [Build handoff](../../crates/samueldb-wal/src/reader.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-wal/src/record.rs` | [Build handoff](../../crates/samueldb-wal/src/record.contract.md#build-prerequisites-and-handoff-r108) |
| `crates/samueldb-wal/src/sequence.rs` | [Build handoff](../../crates/samueldb-wal/src/sequence.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-wal/src/validation.rs` | [Build handoff](../../crates/samueldb-wal/src/validation.contract.md#build-prerequisites-and-handoff-r110) |
| `crates/samueldb-wal/src/writer.rs` | [Build handoff](../../crates/samueldb-wal/src/writer.contract.md#build-prerequisites-and-handoff-r108) |
| `examples/arbitrary_precision/src/main.rs` | [Build handoff](../../examples/arbitrary_precision/src/main.contract.md#build-prerequisites-and-handoff-r110) |
| `examples/backup_restore/src/main.rs` | [Build handoff](../../examples/backup_restore/src/main.contract.md#build-prerequisites-and-handoff-r109) |
| `examples/distributed/src/main.rs` | [Build handoff](../../examples/distributed/src/main.contract.md#build-prerequisites-and-handoff-r110) |
| `examples/document/src/main.rs` | [Build handoff](../../examples/document/src/main.contract.md#build-prerequisites-and-handoff-r110) |
| `examples/embedded/src/main.rs` | [Build handoff](../../examples/embedded/src/main.contract.md#build-prerequisites-and-handoff-r108) |
| `examples/graph/src/main.rs` | [Build handoff](../../examples/graph/src/main.contract.md#build-prerequisites-and-handoff-r110) |
| `examples/relational/src/main.rs` | [Build handoff](../../examples/relational/src/main.contract.md#build-prerequisites-and-handoff-r110) |
| `examples/transactions/src/main.rs` | [Build handoff](../../examples/transactions/src/main.contract.md#build-prerequisites-and-handoff-r110) |
| `examples/vector/src/main.rs` | [Build handoff](../../examples/vector/src/main.contract.md#build-prerequisites-and-handoff-r109) |
| `fuzz/fuzz_targets/encoding_decode.rs` | [Build handoff](../../fuzz/fuzz_targets/encoding_decode.contract.md#build-prerequisites-and-handoff-r108) |
| `fuzz/fuzz_targets/numeric_parse.rs` | [Build handoff](../../fuzz/fuzz_targets/numeric_parse.contract.md#build-prerequisites-and-handoff-r110) |
| `fuzz/fuzz_targets/protocol_decode.rs` | [Build handoff](../../fuzz/fuzz_targets/protocol_decode.contract.md#build-prerequisites-and-handoff-r108) |
| `fuzz/fuzz_targets/query_parse.rs` | [Build handoff](../../fuzz/fuzz_targets/query_parse.contract.md#build-prerequisites-and-handoff-r108) |
| `fuzz/fuzz_targets/schema_parse.rs` | [Build handoff](../../fuzz/fuzz_targets/schema_parse.contract.md#build-prerequisites-and-handoff-r109) |
| `fuzz/fuzz_targets/wal_replay.rs` | [Build handoff](../../fuzz/fuzz_targets/wal_replay.contract.md#build-prerequisites-and-handoff-r109) |
| `sdks/rust/src/lib.rs` | [Build handoff](../../sdks/rust/src/lib.contract.md#build-prerequisites-and-handoff-r108) |
| `tests/compatibility/driver_protocol.rs` | [Build handoff](../../tests/compatibility/driver_protocol.contract.md#build-prerequisites-and-handoff-r110) |
| `tests/compatibility/extension_versions.rs` | [Build handoff](../../tests/compatibility/extension_versions.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/compatibility/opaque_outcome_adapters.rs` | [Build handoff](../../tests/compatibility/opaque_outcome_adapters.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/compatibility/protected_bootstrap_metadata.rs` | [Build handoff](../../tests/compatibility/protected_bootstrap_metadata.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/compatibility/schema_versions.rs` | [Build handoff](../../tests/compatibility/schema_versions.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/compatibility/storage_formats.rs` | [Build handoff](../../tests/compatibility/storage_formats.contract.md#build-prerequisites-and-handoff-r110) |
| `tests/compatibility/w1_scoped_sessions.rs` | [Build handoff](../../tests/compatibility/w1_scoped_sessions.contract.md#build-prerequisites-and-handoff-r108) |
| `tests/fault/distributed_prepared_recovery.rs` | [Build handoff](../../tests/fault/distributed_prepared_recovery.contract.md#build-prerequisites-and-handoff-r108) |
| `tests/fault/live_authorization.rs` | [Build handoff](../../tests/fault/live_authorization.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/fault/network_partition.rs` | [Build handoff](../../tests/fault/network_partition.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/fault/offline_grant_expiry.rs` | [Build handoff](../../tests/fault/offline_grant_expiry.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/fault/offline_reconnect_disposition.rs` | [Build handoff](../../tests/fault/offline_reconnect_disposition.contract.md#build-prerequisites-and-handoff-r110) |
| `tests/fault/online_index_cutover.rs` | [Build handoff](../../tests/fault/online_index_cutover.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/fault/process_crash.rs` | [Build handoff](../../tests/fault/process_crash.contract.md#build-prerequisites-and-handoff-r110) |
| `tests/fault/protected_storage.rs` | [Build handoff](../../tests/fault/protected_storage.contract.md#build-prerequisites-and-handoff-r110) |
| `tests/fault/replica_failure.rs` | [Build handoff](../../tests/fault/replica_failure.contract.md#build-prerequisites-and-handoff-r110) |
| `tests/fault/serializable_predicate_fences.rs` | [Build handoff](../../tests/fault/serializable_predicate_fences.contract.md#build-prerequisites-and-handoff-r110) |
| `tests/fault/storage_failure.rs` | [Build handoff](../../tests/fault/storage_failure.contract.md#build-prerequisites-and-handoff-r110) |
| `tests/integration/adaptive_shadow_and_rollback.rs` | [Build handoff](../../tests/integration/adaptive_shadow_and_rollback.contract.md#build-prerequisites-and-handoff-r110) |
| `tests/integration/advanced_feature_contracts.rs` | [Build handoff](../../tests/integration/advanced_feature_contracts.contract.md#build-prerequisites-and-handoff-r110) |
| `tests/integration/archive_format_parity.rs` | [Build handoff](../../tests/integration/archive_format_parity.contract.md#build-prerequisites-and-handoff-r110) |
| `tests/integration/backup_restore.rs` | [Build handoff](../../tests/integration/backup_restore.contract.md#build-prerequisites-and-handoff-r108) |
| `tests/integration/composition_profiles.rs` | [Build handoff](../../tests/integration/composition_profiles.contract.md#build-prerequisites-and-handoff-r110) |
| `tests/integration/crash_recovery.rs` | [Build handoff](../../tests/integration/crash_recovery.contract.md#build-prerequisites-and-handoff-r110) |
| `tests/integration/database_lifecycle.rs` | [Build handoff](../../tests/integration/database_lifecycle.contract.md#build-prerequisites-and-handoff-r108) |
| `tests/integration/distributed_consistency.rs` | [Build handoff](../../tests/integration/distributed_consistency.contract.md#build-prerequisites-and-handoff-r110) |
| `tests/integration/distributed_faults.rs` | [Build handoff](../../tests/integration/distributed_faults.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/document_graph_authority.rs` | [Build handoff](../../tests/integration/document_graph_authority.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/integration/exact_intervals_and_units.rs` | [Build handoff](../../tests/integration/exact_intervals_and_units.contract.md#build-prerequisites-and-handoff-r110) |
| `tests/integration/exact_units_and_comparison.rs` | [Build handoff](../../tests/integration/exact_units_and_comparison.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/integration/external_read_language_profiles.rs` | [Build handoff](../../tests/integration/external_read_language_profiles.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/federation.rs` | [Build handoff](../../tests/integration/federation.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/forecast_explain_rebuild.rs` | [Build handoff](../../tests/integration/forecast_explain_rebuild.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/frontier_and_membership.rs` | [Build handoff](../../tests/integration/frontier_and_membership.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/governance_authority.rs` | [Build handoff](../../tests/integration/governance_authority.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/hardware_recovery.rs` | [Build handoff](../../tests/integration/hardware_recovery.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/idempotency_and_delivery_receipts.rs` | [Build handoff](../../tests/integration/idempotency_and_delivery_receipts.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/integration/isolation.rs` | [Build handoff](../../tests/integration/isolation.contract.md#build-prerequisites-and-handoff-r108) |
| `tests/integration/kv_cas_and_pinned_range.rs` | [Build handoff](../../tests/integration/kv_cas_and_pinned_range.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/media_extraction.rs` | [Build handoff](../../tests/integration/media_extraction.contract.md#build-prerequisites-and-handoff-r108) |
| `tests/integration/media_search.rs` | [Build handoff](../../tests/integration/media_search.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/integration/model_interoperability.rs` | [Build handoff](../../tests/integration/model_interoperability.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/multimodal_assets.rs` | [Build handoff](../../tests/integration/multimodal_assets.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/multimodal_qualification.rs` | [Build handoff](../../tests/integration/multimodal_qualification.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/numeric_extended_profiles.rs` | [Build handoff](../../tests/integration/numeric_extended_profiles.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/numeric_roundtrip.rs` | [Build handoff](../../tests/integration/numeric_roundtrip.contract.md#build-prerequisites-and-handoff-r108) |
| `tests/integration/offline_scope_and_merge.rs` | [Build handoff](../../tests/integration/offline_scope_and_merge.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/operational_interfaces.rs` | [Build handoff](../../tests/integration/operational_interfaces.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/outbox_interchange_and_federation.rs` | [Build handoff](../../tests/integration/outbox_interchange_and_federation.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/physical_adaptation.rs` | [Build handoff](../../tests/integration/physical_adaptation.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/integration/policy_extension_profiles.rs` | [Build handoff](../../tests/integration/policy_extension_profiles.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/portability.rs` | [Build handoff](../../tests/integration/portability.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/integration/portable_functions.rs` | [Build handoff](../../tests/integration/portable_functions.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/protected_media_and_replica_evidence.rs` | [Build handoff](../../tests/integration/protected_media_and_replica_evidence.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/repartitioning_maintenance_and_signals.rs` | [Build handoff](../../tests/integration/repartitioning_maintenance_and_signals.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/resource_isolation.rs` | [Build handoff](../../tests/integration/resource_isolation.contract.md#build-prerequisites-and-handoff-r108) |
| `tests/integration/rounded_symbolic_and_ad.rs` | [Build handoff](../../tests/integration/rounded_symbolic_and_ad.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/scientific_descriptors.rs` | [Build handoff](../../tests/integration/scientific_descriptors.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/sdk_compatibility.rs` | [Build handoff](../../tests/integration/sdk_compatibility.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/sdl_bounded_procedure.rs` | [Build handoff](../../tests/integration/sdl_bounded_procedure.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/integration/sdl_conformance.rs` | [Build handoff](../../tests/integration/sdl_conformance.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/sdl_editor_and_migration_profiles.rs` | [Build handoff](../../tests/integration/sdl_editor_and_migration_profiles.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/security_isolation.rs` | [Build handoff](../../tests/integration/security_isolation.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/sparse_views_and_ocr_exports.rs` | [Build handoff](../../tests/integration/sparse_views_and_ocr_exports.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/integration/storage_reorganization_and_repair.rs` | [Build handoff](../../tests/integration/storage_reorganization_and_repair.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/subscription_restart.rs` | [Build handoff](../../tests/integration/subscription_restart.contract.md#build-prerequisites-and-handoff-r109) |
| `tests/integration/temporal_and_spatial_profiles.rs` | [Build handoff](../../tests/integration/temporal_and_spatial_profiles.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/transaction_atomicity.rs` | [Build handoff](../../tests/integration/transaction_atomicity.contract.md#build-prerequisites-and-handoff-r108) |
| `tests/integration/transaction_boundaries.rs` | [Build handoff](../../tests/integration/transaction_boundaries.contract.md#build-prerequisites-and-handoff-r111) |
| `tests/integration/typed_document_patch.rs` | [Build handoff](../../tests/integration/typed_document_patch.contract.md#build-prerequisites-and-handoff-r112) |
| `tests/integration/typed_language_effects.rs` | [Build handoff](../../tests/integration/typed_language_effects.contract.md#build-prerequisites-and-handoff-r112) |
| `tests/security/authorization.rs` | [Build handoff](../../tests/security/authorization.contract.md#build-prerequisites-and-handoff-r112) |
| `tests/security/defensive_assurance.rs` | [Build handoff](../../tests/security/defensive_assurance.contract.md#build-prerequisites-and-handoff-r112) |
| `tests/security/malformed_inputs.rs` | [Build handoff](../../tests/security/malformed_inputs.contract.md#build-prerequisites-and-handoff-r112) |
| `tests/security/tenant_isolation.rs` | [Build handoff](../../tests/security/tenant_isolation.contract.md#build-prerequisites-and-handoff-r112) |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L1: SamuelDB · Complete build handoffs and failure decisions | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: SamuelDB · Complete build handoffs and failure decisions | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L22: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L1: SamuelDB · Complete build handoffs and failure decisions | Review section |
| Recovery | L1: SamuelDB · Complete build handoffs and failure decisions | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L100: tests | Review section |
| Acceptance criteria | L7: literal candidate | Review context |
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
| Failure/recovery | L12–24, Failure decisions; L14: &#124; Observed evidence &#124; Allowed disposition and next action &#124; | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
