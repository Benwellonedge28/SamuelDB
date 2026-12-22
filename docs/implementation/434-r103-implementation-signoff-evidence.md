---
document_id: "SDB-DOC-519F297F11DB9FE53DDB"
title: "SamuelDB · Implementation sign-off evidence, first wave"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/434-r103-implementation-signoff-evidence"
contract_level: 3
design_path: "docs/implementation/434-r103-implementation-signoff-evidence.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-519F297F11DB9FE53DDB-2A747FFF56"]
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "79b4a76b60be5c9ddbcc77ce7a4c29905dbaedf1ce1e6730d59aa3bf531c1642"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8afcb5cacb2e24103911e73ad9496595e74089e27dab8e3ebeab84588355dd50"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Implementation sign-off evidence, first wave

**Revision 103 · design only.** Specifies reproducible sign-off evidence for 120 active companions, in six lanes. The 18 earlier volatile first-build addenda remain separate and unchanged in substance. This is a review protocol, not a runtime API, storage format, feature activation, test run or pass claim.

## How to sign off

1. **Pin the subject.** Identify the exact planned file, named profile, target triple, Safe Rust build and resolved graph, approved settings, fixture revision and input/cut identity. Keep portable logical identity distinct from physical copies, transient attempts and writer incarnations.
2. **Prove the boundary was reached.** Record the actual intercepted or independently observed owner boundary on the production path, with enough causal ordering to reproduce it without elapsed-time assumptions. Include both the stable positive and the controlled refusal/interruption. Do not substitute a typed public error for proof of zero effects.
3. **Compare independently.** Keep the input, independent expected result, implementation observation, outcome/receipt and actual effect or coverage checks distinct. Compare held resources and usage separately. For ambiguity distinguish known absent, known committed and unknown: interruption can hide a terminal decision, so a second call or a log alone is not an oracle.
4. **Retain only safe evidence.** Use bounded de-identified fixture IDs, digests and counters. No secrets, raw private claims, unredacted rows, or privileged debug injection in production. Redaction must not make it impossible for the authorized reviewer to reproduce what was actually observed.
5. **Issue a scoped verdict.** Pass is allowed only for the exact target and all required evidence, Fail for observed contradiction, Incomplete for unavailable hooks/artifacts or incomparable evidence, Unsupported only for an explicitly excluded capability, and NotRun for this documentary package. Missing evidence is never a pass, and another profile's pass cannot be borrowed.

For each supported release candidate, keep a bounded, reviewable record listing the accepted evidence IDs and blockers, the producing owner, the independent oracle or reviewer, and reasons for each verdict. Do not upgrade the first volatile G1-V target to a durable, protected or networked profile. Compare with the [all-file schedule register](433-r102-complete-end-to-end-coverage-and-first-build.md), [acceptance inventory](428-r097-complete-acceptance-inventory.md), and [Safe Rust boundaries](52-safe-rust-and-contract-governance.md). P099 master depth and P100 final readiness remain open.

## Core ownership and native concurrency
- [`crates/samueldb-cdc/src/cursor.rs`](../../crates/samueldb-cdc/src/cursor.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-cdc/src/retention.rs`](../../crates/samueldb-cdc/src/retention.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-composition/src/profile/negotiation.rs`](../../crates/samueldb-composition/src/profile/negotiation.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-composition/src/readiness.rs`](../../crates/samueldb-composition/src/readiness.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-core/src/context.rs`](../../crates/samueldb-core/src/context.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-core/src/database_descriptor.rs`](../../crates/samueldb-core/src/database_descriptor.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-core/src/identity.rs`](../../crates/samueldb-core/src/identity.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-distributed/src/query.rs`](../../crates/samueldb-distributed/src/query.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-distributed/src/transaction.rs`](../../crates/samueldb-distributed/src/transaction.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-mvcc/src/garbage_collection.rs`](../../crates/samueldb-mvcc/src/garbage_collection.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-mvcc/src/visibility.rs`](../../crates/samueldb-mvcc/src/visibility.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-replication/src/repair.rs`](../../crates/samueldb-replication/src/repair.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-replication/src/verification.rs`](../../crates/samueldb-replication/src/verification.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-resource/src/backpressure.rs`](../../crates/samueldb-resource/src/backpressure.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-sync/src/reconciliation.rs`](../../crates/samueldb-sync/src/reconciliation.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-transaction/src/deadlock.rs`](../../crates/samueldb-transaction/src/deadlock.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-transaction/src/isolation.rs`](../../crates/samueldb-transaction/src/isolation.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-transaction/src/manager.rs`](../../crates/samueldb-transaction/src/manager.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-transaction/src/savepoint.rs`](../../crates/samueldb-transaction/src/savepoint.contract.md#implementation-sign-off-evidence-r103)

## Exact values and model evidence
- [`crates/samueldb-encoding/src/decoder.rs`](../../crates/samueldb-encoding/src/decoder.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-encoding/src/encoder.rs`](../../crates/samueldb-encoding/src/encoder.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-encoding/src/numeric_encoding.rs`](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-encoding/src/validation.rs`](../../crates/samueldb-encoding/src/validation.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-model/src/key_value/entry.rs`](../../crates/samueldb-model/src/key_value/entry.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-model/src/media/selector.rs`](../../crates/samueldb-model/src/media/selector.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-model/src/relational/row.rs`](../../crates/samueldb-model/src/relational/row.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-model/src/vector/metric.rs`](../../crates/samueldb-model/src/vector/metric.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-numeric/src/bigdecimal.rs`](../../crates/samueldb-numeric/src/bigdecimal.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-numeric/src/bigint.rs`](../../crates/samueldb-numeric/src/bigint.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-numeric/src/bigrational.rs`](../../crates/samueldb-numeric/src/bigrational.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-numeric/src/conversion.rs`](../../crates/samueldb-numeric/src/conversion.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-numeric/src/digit_count.rs`](../../crates/samueldb-numeric/src/digit_count.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-numeric/src/expression.rs`](../../crates/samueldb-numeric/src/expression.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-numeric/src/parsing.rs`](../../crates/samueldb-numeric/src/parsing.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-numeric/src/rounding.rs`](../../crates/samueldb-numeric/src/rounding.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-types/src/optional.rs`](../../crates/samueldb-types/src/optional.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-types/src/record.rs`](../../crates/samueldb-types/src/record.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-types/src/scalar.rs`](../../crates/samueldb-types/src/scalar.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-types/src/validation.rs`](../../crates/samueldb-types/src/validation.contract.md#implementation-sign-off-evidence-r103)

## Physical custody and recoverability
- [`crates/samueldb-archive-format/src/ap1/member.rs`](../../crates/samueldb-archive-format/src/ap1/member.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-archive-format/src/ap1/verify/coverage.rs`](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-backup/src/archive.rs`](../../crates/samueldb-backup/src/archive.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-backup/src/point_in_time.rs`](../../crates/samueldb-backup/src/point_in_time.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-backup/src/restore.rs`](../../crates/samueldb-backup/src/restore.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-backup/src/snapshot.rs`](../../crates/samueldb-backup/src/snapshot.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-checkpoint/src/coordinator.rs`](../../crates/samueldb-checkpoint/src/coordinator.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-checkpoint/src/validation.rs`](../../crates/samueldb-checkpoint/src/validation.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-recovery/src/analysis.rs`](../../crates/samueldb-recovery/src/analysis.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-recovery/src/recovery_state.rs`](../../crates/samueldb-recovery/src/recovery_state.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-recovery/src/replay.rs`](../../crates/samueldb-recovery/src/replay.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-storage-native/src/free_space.rs`](../../crates/samueldb-storage-native/src/free_space.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-storage-native/src/io.rs`](../../crates/samueldb-storage-native/src/io.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-storage-native/src/manifest.rs`](../../crates/samueldb-storage-native/src/manifest.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-storage-native/src/protected_frame.rs`](../../crates/samueldb-storage-native/src/protected_frame.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-wal/src/flush.rs`](../../crates/samueldb-wal/src/flush.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-wal/src/reader.rs`](../../crates/samueldb-wal/src/reader.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-wal/src/record.rs`](../../crates/samueldb-wal/src/record.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-wal/src/validation.rs`](../../crates/samueldb-wal/src/validation.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-wal/src/writer.rs`](../../crates/samueldb-wal/src/writer.contract.md#implementation-sign-off-evidence-r103)

## Binding and execution evidence
- [`crates/languages/samueldb-sdl/src/parser/statement.rs`](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-adaptive/src/controllers.rs`](../../crates/samueldb-adaptive/src/controllers.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-catalog/src/validation.rs`](../../crates/samueldb-catalog/src/validation.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-index-api/src/index_provider.rs`](../../crates/samueldb-index-api/src/index_provider.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-index-api/src/index_scan.rs`](../../crates/samueldb-index-api/src/index_scan.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-query/src/execution/aggregation.rs`](../../crates/samueldb-query/src/execution/aggregation.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-query/src/execution/executor.rs`](../../crates/samueldb-query/src/execution/executor.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-query/src/execution/graph_match.rs`](../../crates/samueldb-query/src/execution/graph_match.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-query/src/execution/historical.rs`](../../crates/samueldb-query/src/execution/historical.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-query/src/execution/join.rs`](../../crates/samueldb-query/src/execution/join.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-query/src/execution/recursive.rs`](../../crates/samueldb-query/src/execution/recursive.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-query/src/execution/sort.rs`](../../crates/samueldb-query/src/execution/sort.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-query/src/execution/spatial_filter.rs`](../../crates/samueldb-query/src/execution/spatial_filter.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-query/src/execution/spill.rs`](../../crates/samueldb-query/src/execution/spill.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-query/src/execution/time_buckets.rs`](../../crates/samueldb-query/src/execution/time_buckets.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-query/src/federation.rs`](../../crates/samueldb-query/src/federation.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-query/src/logical_plan.rs`](../../crates/samueldb-query/src/logical_plan.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-query/src/optimizer/plan_selection.rs`](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-query/src/parameter.rs`](../../crates/samueldb-query/src/parameter.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-schema/src/validation.rs`](../../crates/samueldb-schema/src/validation.contract.md#implementation-sign-off-evidence-r103)

## Operating and security evidence
- [`apps/samueldb-archive-verify/src/reader.rs`](../../apps/samueldb-archive-verify/src/reader.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-cli/src/commands/restore.rs`](../../crates/samueldb-cli/src/commands/restore.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-cli/src/output.rs`](../../crates/samueldb-cli/src/output.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-client/src/client.rs`](../../crates/samueldb-client/src/client.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-client/src/connection.rs`](../../crates/samueldb-client/src/connection.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-client/src/transaction.rs`](../../crates/samueldb-client/src/transaction.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-config/src/loader.rs`](../../crates/samueldb-config/src/loader.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-config/src/reload.rs`](../../crates/samueldb-config/src/reload.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-extension-api/src/portable_function.rs`](../../crates/samueldb-extension-api/src/portable_function.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-extension-api/src/pure_eval.rs`](../../crates/samueldb-extension-api/src/pure_eval.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-observability/src/metrics.rs`](../../crates/samueldb-observability/src/metrics.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-observability/src/redaction.rs`](../../crates/samueldb-observability/src/redaction.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-protocol/src/codec.rs`](../../crates/samueldb-protocol/src/codec.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-protocol/src/handshake.rs`](../../crates/samueldb-protocol/src/handshake.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-security/src/policy_admin.rs`](../../crates/samueldb-security/src/policy_admin.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-security/src/policy_fence.rs`](../../crates/samueldb-security/src/policy_fence.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-server/src/admission.rs`](../../crates/samueldb-server/src/admission.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-server/src/request.rs`](../../crates/samueldb-server/src/request.contract.md#implementation-sign-off-evidence-r103)
- [`crates/samueldb-server/src/shutdown.rs`](../../crates/samueldb-server/src/shutdown.contract.md#implementation-sign-off-evidence-r103)
- [`sdks/rust/src/lib.rs`](../../sdks/rust/src/lib.contract.md#implementation-sign-off-evidence-r103)

## Independent observation and test evidence
- [`examples/arbitrary_precision/src/main.rs`](../../examples/arbitrary_precision/src/main.contract.md#implementation-sign-off-evidence-r103)
- [`examples/embedded/src/main.rs`](../../examples/embedded/src/main.contract.md#implementation-sign-off-evidence-r103)
- [`fuzz/fuzz_targets/encoding_decode.rs`](../../fuzz/fuzz_targets/encoding_decode.contract.md#implementation-sign-off-evidence-r103)
- [`fuzz/fuzz_targets/wal_replay.rs`](../../fuzz/fuzz_targets/wal_replay.contract.md#implementation-sign-off-evidence-r103)
- [`tests/compatibility/driver_protocol.rs`](../../tests/compatibility/driver_protocol.contract.md#implementation-sign-off-evidence-r103)
- [`tests/compatibility/extension_versions.rs`](../../tests/compatibility/extension_versions.contract.md#implementation-sign-off-evidence-r103)
- [`tests/compatibility/protected_bootstrap_metadata.rs`](../../tests/compatibility/protected_bootstrap_metadata.contract.md#implementation-sign-off-evidence-r103)
- [`tests/fault/offline_reconnect_disposition.rs`](../../tests/fault/offline_reconnect_disposition.contract.md#implementation-sign-off-evidence-r103)
- [`tests/fault/online_index_cutover.rs`](../../tests/fault/online_index_cutover.contract.md#implementation-sign-off-evidence-r103)
- [`tests/fault/process_crash.rs`](../../tests/fault/process_crash.contract.md#implementation-sign-off-evidence-r103)
- [`tests/integration/archive_format_parity.rs`](../../tests/integration/archive_format_parity.contract.md#implementation-sign-off-evidence-r103)
- [`tests/integration/backup_restore.rs`](../../tests/integration/backup_restore.contract.md#implementation-sign-off-evidence-r103)
- [`tests/integration/frontier_and_membership.rs`](../../tests/integration/frontier_and_membership.contract.md#implementation-sign-off-evidence-r103)
- [`tests/integration/media_extraction.rs`](../../tests/integration/media_extraction.contract.md#implementation-sign-off-evidence-r103)
- [`tests/integration/numeric_roundtrip.rs`](../../tests/integration/numeric_roundtrip.contract.md#implementation-sign-off-evidence-r103)
- [`tests/integration/offline_scope_and_merge.rs`](../../tests/integration/offline_scope_and_merge.contract.md#implementation-sign-off-evidence-r103)
- [`tests/integration/policy_extension_profiles.rs`](../../tests/integration/policy_extension_profiles.contract.md#implementation-sign-off-evidence-r103)
- [`tests/integration/resource_isolation.rs`](../../tests/integration/resource_isolation.contract.md#implementation-sign-off-evidence-r103)
- [`tests/integration/subscription_restart.rs`](../../tests/integration/subscription_restart.contract.md#implementation-sign-off-evidence-r103)
- [`tests/integration/temporal_and_spatial_profiles.rs`](../../tests/integration/temporal_and_spatial_profiles.contract.md#implementation-sign-off-evidence-r103)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L15: Core ownership and native concurrency | Review section |
| Does not own | L10: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Invariants | L10: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L15: Core ownership and native concurrency | Review section |
| Scalability | L10: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L7: literal candidate | Review context |
| Security | L103: Operating and security evidence | Review section |
| Errors | L8: literal candidate | Review context |
| Recovery | L8: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | L1: SamuelDB · Implementation sign-off evidence, first wave | Review section |
| Testing | L1: SamuelDB · Implementation sign-off evidence, first wave | Review section |
| Acceptance criteria | L1: SamuelDB · Implementation sign-off evidence, first wave | Review section |
| Traceability | L10: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-519F297F11DB9FE53DDB-2A747FFF56 | 1 | evidence_group |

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
