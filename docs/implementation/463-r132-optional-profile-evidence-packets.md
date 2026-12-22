---
document_id: "SDB-DOC-1A9E36672E234BAD20BA"
title: "SamuelDB · Optional-profile evidence packets"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/463-r132-optional-profile-evidence-packets"
contract_level: 3
design_path: "docs/implementation/463-r132-optional-profile-evidence-packets.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "28701cb50f184a8eed54444717f76e3c850e6492952c9dbc4bc7e83c0d6836e4"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "335064f34a6ea3ba8180c41e83ad28f3493515c69569ca966eacfe3e207822d0"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Optional-profile evidence packets

**Revision 132 · design only.** 145 new worksheets extend implementation validation beyond the first local build. They do not grant profile activation or runtime support. Every worksheet remains **NotRun**. See [first-build review and artifact format](462-r131-first-build-evidence-packets.md#review-and-acceptance); the G1-V gate is unchanged.

## Review and acceptance

1. **Record the exact opt-in tuple.** Capture the owner, capability and version; runtime target and dependency closure; admitted policy/context; provider class; and typed input, coordinate or cut. Keep selectively disabled profiles in a separate run. Any fallback must be explicitly authorized by the relevant contract; an approximation, stale read, weaker consistency or older snapshot cannot silently satisfy an exact request.
2. **Verify the relevant decision at its owner.** For streaming distinguish emission, ACK, a confirmed durable checkpoint and the next resume scope. For offline reconciliation distinguish staged local effect, authorization, owner disposition and durable checkpoint. For replicas distinguish received, persisted, committed and applied; check whether evidence proves the requested result before promotion. For policy capture denied dispatch and whether output was already externally visible. Branch and crash fixtures must include pre- and post-boundary observations, not just a returned label.
3. **Use an independent oracle and a negative control.** Record expected bytes, arithmetic, case table, fixed event order or immutable cut from outside the implementation under test. Include the smallest changed input that should fail. A provider stub can test handling of a response; it does not prove the production provider, platform or durability contract.
4. **Separate inspection from activation.** AP1 logical inspection does not authorize physical restore; B1 custody and recovery have distinct proof; P1R1 remains read/verify only. An SDK or language adapter cannot claim more than its engine/authorization/provider. For media or scientific data, valid representation alone does not authorize inference or execution.
5. **Record the unresolved path.** Keep accepted evidence, refusal, pending authority, unsupported capability and unrun cases separate. For a lost or ambiguous publication confirmation, preserve exact original scope for verified resolution; never convert an unconfirmed event into success or unconditional fresh retry. This packet does not change the pinned master audit states.

### Required reviewer handoff

| Area | Evidence to retain | What the evidence does not prove |
|---|---|---|
| Scoped data models and queries | Descriptor, exact fixture oracle, canonical or sorted output, and blocked disposition | Unrelated dimension, topology, inference, index or approximation capability |
| Language and interfaces | Selected profile and edition, typed dispatch or refusal, diagnostic span or result | Capability in a disabled adapter, authorization delegated to parser, or durable success inferred from response framing |
| Sync, delivery and replication | Same-scope history, ordered transitions, authoritative terminal receipt where required, and progress facts kept separate | Exactly-once external observation, cross-group authority, or new leader selected by archived metadata |
| Physical and protected operations | Exact source authority, trusted roots, custody and readback or restore evidence as applicable | Write activation, verified RPO/RTO without a drill, or healthy restore inferred from copied bytes |

Together with Revision 131, 296 distinct planned companion paths have evidence-packet worksheets in this pass. All older contracts remain intact. Conformance execution and the full design acceptance gate remain open.

## Per-file worksheets

### Subscriptions, offline settlement and replication (18)

- [`crates/samueldb-cdc/src/change_feed.rs`](../../crates/samueldb-cdc/src/change_feed.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-cdc/src/change_record.rs`](../../crates/samueldb-cdc/src/change_record.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-cdc/src/checkpoint_format.rs`](../../crates/samueldb-cdc/src/checkpoint_format.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-cdc/src/durable_checkpoint.rs`](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-cdc/src/retention.rs`](../../crates/samueldb-cdc/src/retention.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-replication/src/acknowledgement.rs`](../../crates/samueldb-replication/src/acknowledgement.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-replication/src/apply.rs`](../../crates/samueldb-replication/src/apply.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-replication/src/lag.rs`](../../crates/samueldb-replication/src/lag.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-replication/src/repair.rs`](../../crates/samueldb-replication/src/repair.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-replication/src/verification.rs`](../../crates/samueldb-replication/src/verification.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-stream/src/checkpoint.rs`](../../crates/samueldb-stream/src/checkpoint.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-stream/src/delivery.rs`](../../crates/samueldb-stream/src/delivery.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-stream/src/restart_resume.rs`](../../crates/samueldb-stream/src/restart_resume.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-stream/src/subscriber.rs`](../../crates/samueldb-stream/src/subscriber.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-sync/src/checkpoint.rs`](../../crates/samueldb-sync/src/checkpoint.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-sync/src/offline.rs`](../../crates/samueldb-sync/src/offline.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-sync/src/reconciliation.rs`](../../crates/samueldb-sync/src/reconciliation.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-sync/src/schema_sync.rs`](../../crates/samueldb-sync/src/schema_sync.contract.md#implementation-evidence-packet-r132)

### Exact numerical and specialized data models (21)

- [`crates/samueldb-model/src/interoperability.rs`](../../crates/samueldb-model/src/interoperability.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-model/src/media/review.rs`](../../crates/samueldb-model/src/media/review.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-model/src/scientific/dataset.rs`](../../crates/samueldb-model/src/scientific/dataset.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-model/src/scientific/measurement.rs`](../../crates/samueldb-model/src/scientific/measurement.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-model/src/scientific/provenance.rs`](../../crates/samueldb-model/src/scientific/provenance.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-model/src/spatial/geometry.rs`](../../crates/samueldb-model/src/spatial/geometry.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-model/src/spatial/topology.rs`](../../crates/samueldb-model/src/spatial/topology.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-model/src/spatial_topology.rs`](../../crates/samueldb-model/src/spatial_topology.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-model/src/tensor/dimension.rs`](../../crates/samueldb-model/src/tensor/dimension.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-model/src/tensor/shape.rs`](../../crates/samueldb-model/src/tensor/shape.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-model/src/tensor/sparsity.rs`](../../crates/samueldb-model/src/tensor/sparsity.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-model/src/tensor/tensor.rs`](../../crates/samueldb-model/src/tensor/tensor.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-model/src/timeseries/timestamp.rs`](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-model/src/timeseries/window.rs`](../../crates/samueldb-model/src/timeseries/window.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-numeric/src/bigfloat.rs`](../../crates/samueldb-numeric/src/bigfloat.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-numeric/src/complex.rs`](../../crates/samueldb-numeric/src/complex.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-numeric/src/expression.rs`](../../crates/samueldb-numeric/src/expression.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-numeric/src/interval.rs`](../../crates/samueldb-numeric/src/interval.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-numeric/src/measurement_context.rs`](../../crates/samueldb-numeric/src/measurement_context.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-numeric/src/symbolic.rs`](../../crates/samueldb-numeric/src/symbolic.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-numeric/src/units.rs`](../../crates/samueldb-numeric/src/units.contract.md#implementation-evidence-packet-r132)

### Scoped queries, optimization and index eligibility (20)

- [`crates/samueldb-index-btree/src/lib.rs`](../../crates/samueldb-index-btree/src/lib.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-index-hash/src/lib.rs`](../../crates/samueldb-index-hash/src/lib.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-index-inverted/src/lib.rs`](../../crates/samueldb-index-inverted/src/lib.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-index-spatial/src/lib.rs`](../../crates/samueldb-index-spatial/src/lib.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-query/src/execution/graph_match.rs`](../../crates/samueldb-query/src/execution/graph_match.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-query/src/execution/historical.rs`](../../crates/samueldb-query/src/execution/historical.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-query/src/execution/incremental_view.rs`](../../crates/samueldb-query/src/execution/incremental_view.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-query/src/execution/join.rs`](../../crates/samueldb-query/src/execution/join.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-query/src/execution/media_read.rs`](../../crates/samueldb-query/src/execution/media_read.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-query/src/execution/media_search.rs`](../../crates/samueldb-query/src/execution/media_search.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-query/src/execution/recursive.rs`](../../crates/samueldb-query/src/execution/recursive.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-query/src/execution/sort.rs`](../../crates/samueldb-query/src/execution/sort.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-query/src/execution/spatial_filter.rs`](../../crates/samueldb-query/src/execution/spatial_filter.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-query/src/execution/spatial_join.rs`](../../crates/samueldb-query/src/execution/spatial_join.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-query/src/execution/subscription_filter.rs`](../../crates/samueldb-query/src/execution/subscription_filter.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-query/src/execution/tensor_slice.rs`](../../crates/samueldb-query/src/execution/tensor_slice.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-query/src/execution/time_buckets.rs`](../../crates/samueldb-query/src/execution/time_buckets.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-query/src/federation.rs`](../../crates/samueldb-query/src/federation.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-query/src/retrieval.rs`](../../crates/samueldb-query/src/retrieval.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-schema/src/constraint.rs`](../../crates/samueldb-schema/src/constraint.contract.md#implementation-evidence-packet-r132)

### Policy, protected read and client protocols (20)

- [`crates/samueldb-cli/src/commands/status.rs`](../../crates/samueldb-cli/src/commands/status.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-cli/src/commands/user.rs`](../../crates/samueldb-cli/src/commands/user.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-client/src/connection.rs`](../../crates/samueldb-client/src/connection.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-observability/src/redaction.rs`](../../crates/samueldb-observability/src/redaction.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-protocol/src/codec.rs`](../../crates/samueldb-protocol/src/codec.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-protocol/src/framing.rs`](../../crates/samueldb-protocol/src/framing.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-protocol/src/message.rs`](../../crates/samueldb-protocol/src/message.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-protocol/src/negotiation.rs`](../../crates/samueldb-protocol/src/negotiation.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-security/src/key_management.rs`](../../crates/samueldb-security/src/key_management.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-security/src/key_registry.rs`](../../crates/samueldb-security/src/key_registry.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-security/src/masking.rs`](../../crates/samueldb-security/src/masking.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-security/src/policy.rs`](../../crates/samueldb-security/src/policy.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-security/src/policy_admin.rs`](../../crates/samueldb-security/src/policy_admin.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-security/src/policy_expression.rs`](../../crates/samueldb-security/src/policy_expression.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-security/src/policy_fence.rs`](../../crates/samueldb-security/src/policy_fence.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-security/src/share_grant.rs`](../../crates/samueldb-security/src/share_grant.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-server/src/admission.rs`](../../crates/samueldb-server/src/admission.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-server/src/listener.rs`](../../crates/samueldb-server/src/listener.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-server/src/request.rs`](../../crates/samueldb-server/src/request.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-server/src/session_manager.rs`](../../crates/samueldb-server/src/session_manager.contract.md#implementation-evidence-packet-r132)

### Independent verification harnesses (22)

- [`fuzz/fuzz_targets/protocol_decode.rs`](../../fuzz/fuzz_targets/protocol_decode.contract.md#implementation-evidence-packet-r132)
- [`fuzz/fuzz_targets/query_parse.rs`](../../fuzz/fuzz_targets/query_parse.contract.md#implementation-evidence-packet-r132)
- [`fuzz/fuzz_targets/schema_parse.rs`](../../fuzz/fuzz_targets/schema_parse.contract.md#implementation-evidence-packet-r132)
- [`fuzz/fuzz_targets/wal_replay.rs`](../../fuzz/fuzz_targets/wal_replay.contract.md#implementation-evidence-packet-r132)
- [`tests/compatibility/extension_versions.rs`](../../tests/compatibility/extension_versions.contract.md#implementation-evidence-packet-r132)
- [`tests/compatibility/opaque_outcome_adapters.rs`](../../tests/compatibility/opaque_outcome_adapters.contract.md#implementation-evidence-packet-r132)
- [`tests/compatibility/protected_bootstrap_metadata.rs`](../../tests/compatibility/protected_bootstrap_metadata.contract.md#implementation-evidence-packet-r132)
- [`tests/compatibility/storage_formats.rs`](../../tests/compatibility/storage_formats.contract.md#implementation-evidence-packet-r132)
- [`tests/fault/network_partition.rs`](../../tests/fault/network_partition.contract.md#implementation-evidence-packet-r132)
- [`tests/fault/offline_reconnect_disposition.rs`](../../tests/fault/offline_reconnect_disposition.contract.md#implementation-evidence-packet-r132)
- [`tests/fault/online_index_cutover.rs`](../../tests/fault/online_index_cutover.contract.md#implementation-evidence-packet-r132)
- [`tests/fault/replica_failure.rs`](../../tests/fault/replica_failure.contract.md#implementation-evidence-packet-r132)
- [`tests/fault/storage_failure.rs`](../../tests/fault/storage_failure.contract.md#implementation-evidence-packet-r132)
- [`tests/integration/distributed_faults.rs`](../../tests/integration/distributed_faults.contract.md#implementation-evidence-packet-r132)
- [`tests/integration/hardware_recovery.rs`](../../tests/integration/hardware_recovery.contract.md#implementation-evidence-packet-r132)
- [`tests/integration/media_extraction.rs`](../../tests/integration/media_extraction.contract.md#implementation-evidence-packet-r132)
- [`tests/integration/media_search.rs`](../../tests/integration/media_search.contract.md#implementation-evidence-packet-r132)
- [`tests/integration/multimodal_assets.rs`](../../tests/integration/multimodal_assets.contract.md#implementation-evidence-packet-r132)
- [`tests/integration/scientific_descriptors.rs`](../../tests/integration/scientific_descriptors.contract.md#implementation-evidence-packet-r132)
- [`tests/integration/sdk_compatibility.rs`](../../tests/integration/sdk_compatibility.contract.md#implementation-evidence-packet-r132)
- [`tests/integration/subscription_restart.rs`](../../tests/integration/subscription_restart.contract.md#implementation-evidence-packet-r132)
- [`tests/integration/typed_document_patch.rs`](../../tests/integration/typed_document_patch.contract.md#implementation-evidence-packet-r132)

### Archive, backup, recovery and protected custody (22)

- [`apps/samueldb-archive-verify/src/main.rs`](../../apps/samueldb-archive-verify/src/main.contract.md#implementation-evidence-packet-r132)
- [`apps/samueldb-archive-verify/src/reader.rs`](../../apps/samueldb-archive-verify/src/reader.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-archive-format/src/ap1/manifest.rs`](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-archive-format/src/ap1/member.rs`](../../crates/samueldb-archive-format/src/ap1/member.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-archive-format/src/ap1/mod.rs`](../../crates/samueldb-archive-format/src/ap1/mod.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-archive-format/src/ap1/verify/coverage.rs`](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-archive-format/src/ap1/verify/mod.rs`](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-archive-format/src/error.rs`](../../crates/samueldb-archive-format/src/error.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-backup/src/archive.rs`](../../crates/samueldb-backup/src/archive.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-backup/src/backup.rs`](../../crates/samueldb-backup/src/backup.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-backup/src/incremental.rs`](../../crates/samueldb-backup/src/incremental.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-backup/src/lib.rs`](../../crates/samueldb-backup/src/lib.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-backup/src/point_in_time.rs`](../../crates/samueldb-backup/src/point_in_time.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-backup/src/protected_cut.rs`](../../crates/samueldb-backup/src/protected_cut.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-backup/src/restore.rs`](../../crates/samueldb-backup/src/restore.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-backup/src/snapshot.rs`](../../crates/samueldb-backup/src/snapshot.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-backup/src/verification.rs`](../../crates/samueldb-backup/src/verification.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-checkpoint/src/checkpoint.rs`](../../crates/samueldb-checkpoint/src/checkpoint.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-checkpoint/src/lib.rs`](../../crates/samueldb-checkpoint/src/lib.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-recovery/src/protected_authority.rs`](../../crates/samueldb-recovery/src/protected_authority.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-recovery/src/scrub.rs`](../../crates/samueldb-recovery/src/scrub.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-wal/src/archive.rs`](../../crates/samueldb-wal/src/archive.contract.md#implementation-evidence-packet-r132)

### Versioned language and compatibility (22)

- [`crates/languages/samueldb-language-api/src/diagnostics.rs`](../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-language-api/src/lib.rs`](../../crates/languages/samueldb-language-api/src/lib.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-language-api/src/request.rs`](../../crates/languages/samueldb-language-api/src/request.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-language-api/src/surface/expression.rs`](../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-language-api/src/surface/mod.rs`](../../crates/languages/samueldb-language-api/src/surface/mod.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-sdl/src/ast/mod.rs`](../../crates/languages/samueldb-sdl/src/ast/mod.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-sdl/src/ast/statement.rs`](../../crates/languages/samueldb-sdl/src/ast/statement.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-sdl/src/ast/write.rs`](../../crates/languages/samueldb-sdl/src/ast/write.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-sdl/src/lexer/mod.rs`](../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-sdl/src/lexer/scanner.rs`](../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-sdl/src/lib.rs`](../../crates/languages/samueldb-sdl/src/lib.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-sdl/src/lowering.rs`](../../crates/languages/samueldb-sdl/src/lowering.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-sdl/src/lowering/write.rs`](../../crates/languages/samueldb-sdl/src/lowering/write.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-sdl/src/parser/expression.rs`](../../crates/languages/samueldb-sdl/src/parser/expression.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-sdl/src/parser/graph.rs`](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-sdl/src/parser/key_lookup.rs`](../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-sdl/src/parser/media_read.rs`](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-sdl/src/parser/mod.rs`](../../crates/languages/samueldb-sdl/src/parser/mod.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-sdl/src/parser/spatial.rs`](../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-sdl/src/parser/subscription.rs`](../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md#implementation-evidence-packet-r132)
- [`crates/languages/samueldb-sdl/src/parser/tensor_slice.rs`](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#implementation-evidence-packet-r132)
- [`crates/samueldb-query/src/language/sql/ast.rs`](../../crates/samueldb-query/src/language/sql/ast.contract.md#implementation-evidence-packet-r132)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L71: Scoped queries, optimization and index eligibility (20) | Review section |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | L7: literal candidate | Review context |
| Data model | L47: Exact numerical and specialized data models (21) | Review section |
| Interfaces | L13: Required reviewer handoff | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L13: Required reviewer handoff | Review section |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L94: Policy, protected read and client protocols (20) | Review section |
| Errors | L11: literal candidate | Review context |
| Recovery | L142: Archive, backup, recovery and protected custody (22) | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L167: Versioned language and compatibility (22) | Review section |
| Observability | L1: SamuelDB · Optional-profile evidence packets | Review section |
| Testing | L1: SamuelDB · Optional-profile evidence packets | Review section |
| Acceptance criteria | L1: SamuelDB · Optional-profile evidence packets | Review section |
| Traceability | L71: Scoped queries, optimization and index eligibility (20) | Review section |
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
| Acceptance evidence | L6–13, Review and acceptance; L8: 1. **Record the exact opt-in tuple.** Capture the owner, capability and version; runtime target and dependency closure; admitted policy/context; provider class; and typed input, coordinate or cut. Keep selectively disabled profiles in a separate run. Any fallback must be explicitly authorized by the relevant contract; an approximation, stale read, weaker consistency or older snapshot cannot silently satisfy an exact request. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
