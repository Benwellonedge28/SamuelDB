---
document_id: "SDB-DOC-127A87BA314CD6872CF7"
title: "SamuelDB · First implementation handoff"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 8
package_revision: 162
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/416-r085-first-implementation-handoff"
contract_level: 3
design_path: "docs/implementation/416-r085-first-implementation-handoff.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-127A87BA314CD6872CF7-R155-01","REQ-127A87BA314CD6872CF7-R159-01","REQ-127A87BA314CD6872CF7-R160-01","REQ-127A87BA314CD6872CF7-R162-01"]
test_ids: ["TEST-127A87BA314CD6872CF7-R155-01","TEST-127A87BA314CD6872CF7-R159-01","TEST-127A87BA314CD6872CF7-R160-01","TEST-127A87BA314CD6872CF7-R162-01"]
referenced_requirement_ids: []
prior_document_sha256: "7c67a4e6730cb23466c0b36addb140a8bc445580e2acd2793004b6ea1449f615"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7119f5bcf38fdea688bfe2613b9d416f92a0eb2796b416b373e5b5b0852c0916"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-127A87BA314CD6872CF7-R155-01","test":"TEST-127A87BA314CD6872CF7-R155-01","status":"NotRun"},{"requirement":"REQ-127A87BA314CD6872CF7-R159-01","test":"TEST-127A87BA314CD6872CF7-R159-01","status":"NotRun"},{"requirement":"REQ-127A87BA314CD6872CF7-R160-01","test":"TEST-127A87BA314CD6872CF7-R160-01","status":"NotRun"},{"requirement":"REQ-127A87BA314CD6872CF7-R162-01","test":"TEST-127A87BA314CD6872CF7-R162-01","status":"NotRun"}]
---

# SamuelDB · First implementation handoff

**Revision 085 · design only.** This handoff orders the first build and supplies file-level interfaces, validation order, observation boundaries and acceptance cases. It does not certify existing Rust, a database binary, a production environment, or any runtime capability. A qualified subset is not the full universal platform.

## Build sequence and exit conditions

| Gate | Build slice | Required evidence before advancing |
|---|---|---|
| A · Safe Rust and harness | Establish target/dependency/build closure, scoped test harness, typed failures and resource ownership. | Per-target locked dependency and feature evidence, unsupported builds refused, no unsafe/FFI or unchecked authority constructor. Demonstrate exact disposal of owned grants and no effects from importing public façades. |
| B · Exact values | Implement Integer, Decimal and Rational kernels; scoped typed descriptor and CV1 scalar/row paths before general codec extensions. | Independently checked G1V-N01–N09, plus N10 only for admitted explicit rounding (otherwise documented Unsupported and verified refusal), plus valid/invalid exact frame vectors, checked arithmetic/charge boundaries and no rounding/truncation on refusal. If exact results, envelope completion, or numeric failure ordering diverge, stop here. |
| C · G1-V | Explicit local volatile admission, one writer, coherent root/epoch/frontier publication, catalog create, typed point operations and bounded scans. | LV1–LV8 and relevant integrated fixture evidence at the real embedding boundary. Before/after publication tests show cancellation cannot fabricate rollback or durable success, old readers stay pinned, and an unsupported or wrong-scope request creates no effect. No WAL, filesystem store, listener, default SQL or durable retry. |
| D · D1C | Separately request synthetic mode 2 and independently qualify Safe Rust media, writer ownership and listed bootstrap/WAL/checkpoint dependencies. | Exact D1C V1–V9 semantics and bytes, phase-by-phase crash/barrier outcomes, original scoped epoch-1 receipt lookup and independent disaster/recovery fixture evidence. Without a proven terminal decision or authoritative recovery, fence and refuse readiness; do not substitute volatile mode. No customer data, production proof, protection or replication. |
| E · B1/H1 | Implement archived evidence and isolated restore only after qualified source, broader verification and required format-specific contracts. | Restore test proves declared exact cut and eligible receipts, distinguishes terminal from commit, and refuses missing member or manifest proof. Archive integrity alone is insufficient. Read-only staging is not promotion or ordinary write authority. |
| F · Optional interfaces | Work on SDL, SQL0, W1 and other provider-specific profiles only against their exact prerequisites and explicit enablement. | Golden syntax, semantic scope, transport and authorization matrices as applicable, and explicit refusal of unsupported editions before resource use or dispatch. G1-V/D1C typed API success does not enable SQL, W1, P1R1, or topology changes. |

## Evidence format

The implementer records the exact target and profile, build and dependency-lock identifiers, fixture ID and seed, named phase schedule, observed typed results, canonical byte comparison where relevant, effect count, cleanup and pins/charges, and whether the required hook was exercised. Report each case as **passed**, **failed**, **not exercised**, or **unsupported** with exact scope. A skipped fixture, repository contract presence, or byte-repeatable design ZIP cannot supply runtime evidence.

Use the [G1-V entry model](85-g1v-embedded-api-and-snapshots.md), [initial acceptance cases](88-g1v-acceptance-and-release-order.md), [D1C execution model](72-d1c-transaction-execution.md) and [D1C qualification order](75-d1c-implementation-gates.md) as controlling contracts. See the [architecture](../ARCHITECTURE.md), [Safe Rust rules](52-safe-rust-and-contract-governance.md), [contract index](RUST-CONTRACT-INDEX.md) and [master review](depth-audit/README.md). Existing named profile and byte definitions prevail: this document neither allocates new codes or format bytes nor changes profile semantics.

## Work allocation by file

### root

Scoped admission, transaction state and resource lifetime.

- [`crates/samueldb-composition/src/ports/provider_set.rs`](../../crates/samueldb-composition/src/ports/provider_set.contract.md#implementation-handoff-r085)
- [`crates/samueldb-composition/src/readiness.rs`](../../crates/samueldb-composition/src/readiness.contract.md#implementation-handoff-r085)
- [`crates/samueldb-core/src/capability.rs`](../../crates/samueldb-core/src/capability.contract.md#implementation-handoff-r085)
- [`crates/samueldb-core/src/context.rs`](../../crates/samueldb-core/src/context.contract.md#implementation-handoff-r085)
- [`crates/samueldb-core/src/database.rs`](../../crates/samueldb-core/src/database.contract.md#implementation-handoff-r085)
- [`crates/samueldb-core/src/database_builder.rs`](../../crates/samueldb-core/src/database_builder.contract.md#implementation-handoff-r085)
- [`crates/samueldb-core/src/database_descriptor.rs`](../../crates/samueldb-core/src/database_descriptor.contract.md#implementation-handoff-r085)
- [`crates/samueldb-core/src/lifecycle.rs`](../../crates/samueldb-core/src/lifecycle.contract.md#implementation-handoff-r085)
- [`crates/samueldb-error/src/error_code.rs`](../../crates/samueldb-error/src/error_code.contract.md#implementation-handoff-r085)
- [`crates/samueldb-error/src/result.rs`](../../crates/samueldb-error/src/result.contract.md#implementation-handoff-r085)
- [`crates/samueldb-mvcc/src/conflict.rs`](../../crates/samueldb-mvcc/src/conflict.contract.md#implementation-handoff-r085)
- [`crates/samueldb-mvcc/src/retention.rs`](../../crates/samueldb-mvcc/src/retention.contract.md#implementation-handoff-r085)
- [`crates/samueldb-mvcc/src/snapshot.rs`](../../crates/samueldb-mvcc/src/snapshot.contract.md#implementation-handoff-r085)
- [`crates/samueldb-mvcc/src/version.rs`](../../crates/samueldb-mvcc/src/version.contract.md#implementation-handoff-r085)
- [`crates/samueldb-mvcc/src/visibility.rs`](../../crates/samueldb-mvcc/src/visibility.contract.md#implementation-handoff-r085)
- [`crates/samueldb-resource/src/accounting.rs`](../../crates/samueldb-resource/src/accounting.contract.md#implementation-handoff-r085)
- [`crates/samueldb-resource/src/admission.rs`](../../crates/samueldb-resource/src/admission.contract.md#implementation-handoff-r085)
- [`crates/samueldb-resource/src/backpressure.rs`](../../crates/samueldb-resource/src/backpressure.contract.md#implementation-handoff-r085)
- [`crates/samueldb-resource/src/budget.rs`](../../crates/samueldb-resource/src/budget.contract.md#implementation-handoff-r085)
- [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#implementation-handoff-r085)
- [`crates/samueldb-resource/src/reservation.rs`](../../crates/samueldb-resource/src/reservation.contract.md#implementation-handoff-r085)
- [`crates/samueldb-resource/src/usage.rs`](../../crates/samueldb-resource/src/usage.contract.md#implementation-handoff-r085)
- [`crates/samueldb-transaction/src/closed_scope.rs`](../../crates/samueldb-transaction/src/closed_scope.contract.md#implementation-handoff-r085)
- [`crates/samueldb-transaction/src/commit.rs`](../../crates/samueldb-transaction/src/commit.contract.md#implementation-handoff-r085)
- [`crates/samueldb-transaction/src/durability.rs`](../../crates/samueldb-transaction/src/durability.contract.md#implementation-handoff-r085)
- [`crates/samueldb-transaction/src/isolation.rs`](../../crates/samueldb-transaction/src/isolation.contract.md#implementation-handoff-r085)
- [`crates/samueldb-transaction/src/manager.rs`](../../crates/samueldb-transaction/src/manager.contract.md#implementation-handoff-r085)
- [`crates/samueldb-transaction/src/retry.rs`](../../crates/samueldb-transaction/src/retry.contract.md#implementation-handoff-r085)
- [`crates/samueldb-transaction/src/rollback.rs`](../../crates/samueldb-transaction/src/rollback.contract.md#implementation-handoff-r085)
- [`crates/samueldb-transaction/src/savepoint.rs`](../../crates/samueldb-transaction/src/savepoint.contract.md#implementation-handoff-r085)
- [`crates/samueldb-transaction/src/state.rs`](../../crates/samueldb-transaction/src/state.contract.md#implementation-handoff-r085)
- [`crates/samueldb-transaction/src/transaction.rs`](../../crates/samueldb-transaction/src/transaction.contract.md#implementation-handoff-r085)
- [`crates/samueldb-transaction/src/transaction_id.rs`](../../crates/samueldb-transaction/src/transaction_id.contract.md#implementation-handoff-r085)

### num

Exact type kernels and CV1 codecs.

- [`crates/samueldb-encoding/src/canonical.rs`](../../crates/samueldb-encoding/src/canonical.contract.md#implementation-handoff-r085)
- [`crates/samueldb-encoding/src/composite_encoding.rs`](../../crates/samueldb-encoding/src/composite_encoding.contract.md#implementation-handoff-r085)
- [`crates/samueldb-encoding/src/decoder.rs`](../../crates/samueldb-encoding/src/decoder.contract.md#implementation-handoff-r085)
- [`crates/samueldb-encoding/src/encoder.rs`](../../crates/samueldb-encoding/src/encoder.contract.md#implementation-handoff-r085)
- [`crates/samueldb-encoding/src/numeric_encoding.rs`](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#implementation-handoff-r085)
- [`crates/samueldb-encoding/src/type_encoding.rs`](../../crates/samueldb-encoding/src/type_encoding.contract.md#implementation-handoff-r085)
- [`crates/samueldb-encoding/src/validation.rs`](../../crates/samueldb-encoding/src/validation.contract.md#implementation-handoff-r085)
- [`crates/samueldb-numeric/src/arithmetic.rs`](../../crates/samueldb-numeric/src/arithmetic.contract.md#implementation-handoff-r085)
- [`crates/samueldb-numeric/src/bigdecimal.rs`](../../crates/samueldb-numeric/src/bigdecimal.contract.md#implementation-handoff-r085)
- [`crates/samueldb-numeric/src/bigfloat.rs`](../../crates/samueldb-numeric/src/bigfloat.contract.md#implementation-handoff-r085)
- [`crates/samueldb-numeric/src/bigint.rs`](../../crates/samueldb-numeric/src/bigint.contract.md#implementation-handoff-r085)
- [`crates/samueldb-numeric/src/bigrational.rs`](../../crates/samueldb-numeric/src/bigrational.contract.md#implementation-handoff-r085)
- [`crates/samueldb-numeric/src/comparison.rs`](../../crates/samueldb-numeric/src/comparison.contract.md#implementation-handoff-r085)
- [`crates/samueldb-numeric/src/conversion.rs`](../../crates/samueldb-numeric/src/conversion.contract.md#implementation-handoff-r085)
- [`crates/samueldb-numeric/src/digit_count.rs`](../../crates/samueldb-numeric/src/digit_count.contract.md#implementation-handoff-r085)
- [`crates/samueldb-numeric/src/formatting.rs`](../../crates/samueldb-numeric/src/formatting.contract.md#implementation-handoff-r085)
- [`crates/samueldb-numeric/src/limb.rs`](../../crates/samueldb-numeric/src/limb.contract.md#implementation-handoff-r085)
- [`crates/samueldb-numeric/src/parsing.rs`](../../crates/samueldb-numeric/src/parsing.contract.md#implementation-handoff-r085)
- [`crates/samueldb-numeric/src/precision.rs`](../../crates/samueldb-numeric/src/precision.contract.md#implementation-handoff-r085)
- [`crates/samueldb-numeric/src/rounding.rs`](../../crates/samueldb-numeric/src/rounding.contract.md#implementation-handoff-r085)
- [`crates/samueldb-numeric/src/sign.rs`](../../crates/samueldb-numeric/src/sign.contract.md#implementation-handoff-r085)
- [`crates/samueldb-types/src/optional.rs`](../../crates/samueldb-types/src/optional.contract.md#implementation-handoff-r085)
- [`crates/samueldb-types/src/record.rs`](../../crates/samueldb-types/src/record.contract.md#implementation-handoff-r085)
- [`crates/samueldb-types/src/scalar.rs`](../../crates/samueldb-types/src/scalar.contract.md#implementation-handoff-r085)
- [`crates/samueldb-types/src/type_descriptor.rs`](../../crates/samueldb-types/src/type_descriptor.contract.md#implementation-handoff-r085)
- [`crates/samueldb-types/src/validation.rs`](../../crates/samueldb-types/src/validation.contract.md#implementation-handoff-r085)
- [`crates/samueldb-types/src/value.rs`](../../crates/samueldb-types/src/value.contract.md#implementation-handoff-r085)

### storage

Durability, replay and verified archive boundaries.

- [`crates/samueldb-archive-format/src/ap1/verify/coverage.rs`](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#implementation-handoff-r085)
- [`crates/samueldb-backup/src/archive.rs`](../../crates/samueldb-backup/src/archive.contract.md#implementation-handoff-r085)
- [`crates/samueldb-backup/src/point_in_time.rs`](../../crates/samueldb-backup/src/point_in_time.contract.md#implementation-handoff-r085)
- [`crates/samueldb-backup/src/snapshot.rs`](../../crates/samueldb-backup/src/snapshot.contract.md#implementation-handoff-r085)
- [`crates/samueldb-backup/src/verification.rs`](../../crates/samueldb-backup/src/verification.contract.md#implementation-handoff-r085)
- [`crates/samueldb-checkpoint/src/coordinator.rs`](../../crates/samueldb-checkpoint/src/coordinator.contract.md#implementation-handoff-r085)
- [`crates/samueldb-checkpoint/src/metadata.rs`](../../crates/samueldb-checkpoint/src/metadata.contract.md#implementation-handoff-r085)
- [`crates/samueldb-checkpoint/src/validation.rs`](../../crates/samueldb-checkpoint/src/validation.contract.md#implementation-handoff-r085)
- [`crates/samueldb-recovery/src/analysis.rs`](../../crates/samueldb-recovery/src/analysis.contract.md#implementation-handoff-r085)
- [`crates/samueldb-recovery/src/redo.rs`](../../crates/samueldb-recovery/src/redo.contract.md#implementation-handoff-r085)
- [`crates/samueldb-recovery/src/replay.rs`](../../crates/samueldb-recovery/src/replay.contract.md#implementation-handoff-r085)
- [`crates/samueldb-storage-native/src/checksum.rs`](../../crates/samueldb-storage-native/src/checksum.contract.md#implementation-handoff-r085)
- [`crates/samueldb-storage-native/src/io.rs`](../../crates/samueldb-storage-native/src/io.contract.md#implementation-handoff-r085)
- [`crates/samueldb-storage-native/src/manifest.rs`](../../crates/samueldb-storage-native/src/manifest.contract.md#implementation-handoff-r085)
- [`crates/samueldb-storage-native/src/page.rs`](../../crates/samueldb-storage-native/src/page.contract.md#implementation-handoff-r085)
- [`crates/samueldb-storage-native/src/segment.rs`](../../crates/samueldb-storage-native/src/segment.contract.md#implementation-handoff-r085)
- [`crates/samueldb-wal/src/archive.rs`](../../crates/samueldb-wal/src/archive.contract.md#implementation-handoff-r085)
- [`crates/samueldb-wal/src/flush.rs`](../../crates/samueldb-wal/src/flush.contract.md#implementation-handoff-r085)
- [`crates/samueldb-wal/src/reader.rs`](../../crates/samueldb-wal/src/reader.contract.md#implementation-handoff-r085)
- [`crates/samueldb-wal/src/record.rs`](../../crates/samueldb-wal/src/record.contract.md#implementation-handoff-r085)
- [`crates/samueldb-wal/src/sequence.rs`](../../crates/samueldb-wal/src/sequence.contract.md#implementation-handoff-r085)
- [`crates/samueldb-wal/src/validation.rs`](../../crates/samueldb-wal/src/validation.contract.md#implementation-handoff-r085)
- [`crates/samueldb-wal/src/writer.rs`](../../crates/samueldb-wal/src/writer.contract.md#implementation-handoff-r085)

### query

Catalog, queries and profile-specific parsing.

- [`crates/languages/samueldb-language-api/src/frontend.rs`](../../crates/languages/samueldb-language-api/src/frontend.contract.md#implementation-handoff-r085)
- [`crates/languages/samueldb-language-api/src/request.rs`](../../crates/languages/samueldb-language-api/src/request.contract.md#implementation-handoff-r085)
- [`crates/languages/samueldb-sdl/src/lowering.rs`](../../crates/languages/samueldb-sdl/src/lowering.contract.md#implementation-handoff-r085)
- [`crates/languages/samueldb-sdl/src/parser/statement.rs`](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#implementation-handoff-r085)
- [`crates/samueldb-catalog/src/catalog.rs`](../../crates/samueldb-catalog/src/catalog.contract.md#implementation-handoff-r085)
- [`crates/samueldb-catalog/src/namespace.rs`](../../crates/samueldb-catalog/src/namespace.contract.md#implementation-handoff-r085)
- [`crates/samueldb-catalog/src/object.rs`](../../crates/samueldb-catalog/src/object.contract.md#implementation-handoff-r085)
- [`crates/samueldb-catalog/src/object_id.rs`](../../crates/samueldb-catalog/src/object_id.contract.md#implementation-handoff-r085)
- [`crates/samueldb-catalog/src/transaction.rs`](../../crates/samueldb-catalog/src/transaction.contract.md#implementation-handoff-r085)
- [`crates/samueldb-catalog/src/validation.rs`](../../crates/samueldb-catalog/src/validation.contract.md#implementation-handoff-r085)
- [`crates/samueldb-catalog/src/version.rs`](../../crates/samueldb-catalog/src/version.contract.md#implementation-handoff-r085)
- [`crates/samueldb-index-api/src/index_descriptor.rs`](../../crates/samueldb-index-api/src/index_descriptor.contract.md#implementation-handoff-r085)
- [`crates/samueldb-index-api/src/index_key.rs`](../../crates/samueldb-index-api/src/index_key.contract.md#implementation-handoff-r085)
- [`crates/samueldb-index-api/src/index_scan.rs`](../../crates/samueldb-index-api/src/index_scan.contract.md#implementation-handoff-r085)
- [`crates/samueldb-model/src/key_value/entry.rs`](../../crates/samueldb-model/src/key_value/entry.contract.md#implementation-handoff-r085)
- [`crates/samueldb-model/src/relational/row.rs`](../../crates/samueldb-model/src/relational/row.contract.md#implementation-handoff-r085)
- [`crates/samueldb-query/src/execution/executor.rs`](../../crates/samueldb-query/src/execution/executor.contract.md#implementation-handoff-r085)
- [`crates/samueldb-query/src/execution/filter.rs`](../../crates/samueldb-query/src/execution/filter.contract.md#implementation-handoff-r085)
- [`crates/samueldb-query/src/expression.rs`](../../crates/samueldb-query/src/expression.contract.md#implementation-handoff-r085)
- [`crates/samueldb-query/src/language/sql/ast.rs`](../../crates/samueldb-query/src/language/sql/ast.contract.md#implementation-handoff-r085)
- [`crates/samueldb-query/src/language/sql/lexer.rs`](../../crates/samueldb-query/src/language/sql/lexer.contract.md#implementation-handoff-r085)
- [`crates/samueldb-query/src/language/sql/parser.rs`](../../crates/samueldb-query/src/language/sql/parser.contract.md#implementation-handoff-r085)
- [`crates/samueldb-query/src/language/sql/validation.rs`](../../crates/samueldb-query/src/language/sql/validation.contract.md#implementation-handoff-r085)
- [`crates/samueldb-query/src/parameter.rs`](../../crates/samueldb-query/src/parameter.contract.md#implementation-handoff-r085)
- [`crates/samueldb-query/src/profile.rs`](../../crates/samueldb-query/src/profile.contract.md#implementation-handoff-r085)
- [`crates/samueldb-schema/src/compatibility.rs`](../../crates/samueldb-schema/src/compatibility.contract.md#implementation-handoff-r085)
- [`crates/samueldb-schema/src/field.rs`](../../crates/samueldb-schema/src/field.contract.md#implementation-handoff-r085)
- [`crates/samueldb-schema/src/schema.rs`](../../crates/samueldb-schema/src/schema.contract.md#implementation-handoff-r085)
- [`crates/samueldb-schema/src/validation.rs`](../../crates/samueldb-schema/src/validation.contract.md#implementation-handoff-r085)

### ops

Operational interfaces and scoped transports.

- [`crates/samueldb-cli/src/commands/restore.rs`](../../crates/samueldb-cli/src/commands/restore.contract.md#implementation-handoff-r085)
- [`crates/samueldb-cli/src/commands/status.rs`](../../crates/samueldb-cli/src/commands/status.contract.md#implementation-handoff-r085)
- [`crates/samueldb-cli/src/output.rs`](../../crates/samueldb-cli/src/output.contract.md#implementation-handoff-r085)
- [`crates/samueldb-client/src/connection.rs`](../../crates/samueldb-client/src/connection.contract.md#implementation-handoff-r085)
- [`crates/samueldb-client/src/error.rs`](../../crates/samueldb-client/src/error.contract.md#implementation-handoff-r085)
- [`crates/samueldb-client/src/pool.rs`](../../crates/samueldb-client/src/pool.contract.md#implementation-handoff-r085)
- [`crates/samueldb-client/src/transaction.rs`](../../crates/samueldb-client/src/transaction.contract.md#implementation-handoff-r085)
- [`crates/samueldb-config/src/loader.rs`](../../crates/samueldb-config/src/loader.contract.md#implementation-handoff-r085)
- [`crates/samueldb-config/src/reload.rs`](../../crates/samueldb-config/src/reload.contract.md#implementation-handoff-r085)
- [`crates/samueldb-extension-api/src/lifecycle.rs`](../../crates/samueldb-extension-api/src/lifecycle.contract.md#implementation-handoff-r085)
- [`crates/samueldb-extension-api/src/permission.rs`](../../crates/samueldb-extension-api/src/permission.contract.md#implementation-handoff-r085)
- [`crates/samueldb-extension-api/src/pure_eval.rs`](../../crates/samueldb-extension-api/src/pure_eval.contract.md#implementation-handoff-r085)
- [`crates/samueldb-extension-api/src/pure_validation.rs`](../../crates/samueldb-extension-api/src/pure_validation.contract.md#implementation-handoff-r085)
- [`crates/samueldb-observability/src/metrics.rs`](../../crates/samueldb-observability/src/metrics.contract.md#implementation-handoff-r085)
- [`crates/samueldb-observability/src/redaction.rs`](../../crates/samueldb-observability/src/redaction.contract.md#implementation-handoff-r085)
- [`crates/samueldb-protocol/src/codec.rs`](../../crates/samueldb-protocol/src/codec.contract.md#implementation-handoff-r085)
- [`crates/samueldb-protocol/src/handshake.rs`](../../crates/samueldb-protocol/src/handshake.contract.md#implementation-handoff-r085)
- [`crates/samueldb-protocol/src/message.rs`](../../crates/samueldb-protocol/src/message.contract.md#implementation-handoff-r085)
- [`crates/samueldb-protocol/src/version.rs`](../../crates/samueldb-protocol/src/version.contract.md#implementation-handoff-r085)
- [`crates/samueldb-server/src/admission.rs`](../../crates/samueldb-server/src/admission.contract.md#implementation-handoff-r085)
- [`crates/samueldb-server/src/listener.rs`](../../crates/samueldb-server/src/listener.contract.md#implementation-handoff-r085)
- [`crates/samueldb-server/src/request.rs`](../../crates/samueldb-server/src/request.contract.md#implementation-handoff-r085)
- [`crates/samueldb-server/src/session_manager.rs`](../../crates/samueldb-server/src/session_manager.contract.md#implementation-handoff-r085)
- [`sdks/rust/src/lib.rs`](../../sdks/rust/src/lib.contract.md#implementation-handoff-r085)

### tests

Independent tests, fault schedules and qualification evidence.

- [`crates/samueldb-testkit/src/contract_lint.rs`](../../crates/samueldb-testkit/src/contract_lint.contract.md#implementation-handoff-r085)
- [`crates/samueldb-testkit/src/database.rs`](../../crates/samueldb-testkit/src/database.contract.md#implementation-handoff-r085)
- [`crates/samueldb-testkit/src/fault_injection.rs`](../../crates/samueldb-testkit/src/fault_injection.contract.md#implementation-handoff-r085)
- [`crates/samueldb-testkit/src/fixtures.rs`](../../crates/samueldb-testkit/src/fixtures.contract.md#implementation-handoff-r085)
- [`crates/samueldb-testkit/src/property.rs`](../../crates/samueldb-testkit/src/property.contract.md#implementation-handoff-r085)
- [`crates/samueldb-testkit/src/recovery.rs`](../../crates/samueldb-testkit/src/recovery.contract.md#implementation-handoff-r085)
- [`crates/samueldb-testkit/src/safe_rust_gate.rs`](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#implementation-handoff-r085)
- [`crates/samueldb-testkit/src/storage.rs`](../../crates/samueldb-testkit/src/storage.contract.md#implementation-handoff-r085)
- [`crates/samueldb-testkit/src/transactions.rs`](../../crates/samueldb-testkit/src/transactions.contract.md#implementation-handoff-r085)
- [`fuzz/fuzz_targets/wal_replay.rs`](../../fuzz/fuzz_targets/wal_replay.contract.md#implementation-handoff-r085)
- [`tests/compatibility/schema_versions.rs`](../../tests/compatibility/schema_versions.contract.md#implementation-handoff-r085)
- [`tests/compatibility/storage_formats.rs`](../../tests/compatibility/storage_formats.contract.md#implementation-handoff-r085)
- [`tests/compatibility/w1_scoped_sessions.rs`](../../tests/compatibility/w1_scoped_sessions.contract.md#implementation-handoff-r085)
- [`tests/fault/process_crash.rs`](../../tests/fault/process_crash.contract.md#implementation-handoff-r085)
- [`tests/fault/protected_storage.rs`](../../tests/fault/protected_storage.contract.md#implementation-handoff-r085)
- [`tests/fault/storage_failure.rs`](../../tests/fault/storage_failure.contract.md#implementation-handoff-r085)
- [`tests/integration/composition_profiles.rs`](../../tests/integration/composition_profiles.contract.md#implementation-handoff-r085)
- [`tests/integration/crash_recovery.rs`](../../tests/integration/crash_recovery.contract.md#implementation-handoff-r085)
- [`tests/integration/database_lifecycle.rs`](../../tests/integration/database_lifecycle.contract.md#implementation-handoff-r085)
- [`tests/integration/idempotency_and_delivery_receipts.rs`](../../tests/integration/idempotency_and_delivery_receipts.contract.md#implementation-handoff-r085)
- [`tests/integration/isolation.rs`](../../tests/integration/isolation.contract.md#implementation-handoff-r085)
- [`tests/integration/kv_cas_and_pinned_range.rs`](../../tests/integration/kv_cas_and_pinned_range.contract.md#implementation-handoff-r085)
- [`tests/integration/numeric_roundtrip.rs`](../../tests/integration/numeric_roundtrip.contract.md#implementation-handoff-r085)
- [`tests/integration/resource_isolation.rs`](../../tests/integration/resource_isolation.contract.md#implementation-handoff-r085)
- [`tests/integration/transaction_atomicity.rs`](../../tests/integration/transaction_atomicity.contract.md#implementation-handoff-r085)
- [`tests/integration/transaction_boundaries.rs`](../../tests/integration/transaction_boundaries.contract.md#implementation-handoff-r085)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L18: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L18: literal candidate | Review context |
| Requirements | L18: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L18: literal candidate | Review context |
| Data model | L18: literal candidate | Review context |
| Interfaces | L1: SamuelDB · First implementation handoff | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: SamuelDB · First implementation handoff | Review section |
| Concurrency | L18: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L18: literal candidate | Review context |
| Resource safety | L18: literal candidate | Review context |
| Security | L18: literal candidate | Review context |
| Errors | L18: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L16: Evidence format | Review section |
| Compatibility | L18: literal candidate | Review context |
| Observability | L16: Evidence format | Review section |
| Testing | L16: Evidence format | Review section |
| Acceptance criteria | L16: Evidence format | Review section |
| Traceability | L18: literal candidate | Review context |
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


## Revision 155 — G1-V semantic reconciliation

Gate B is evaluated for the explicitly admitted capability set. Its required numerical reference rows are N01–N09. For N10, either show the admitted optional explicit rounding operation and independent expected flags, or record that the required refusal witness passed while the optional operation itself is Unsupported, never claim rounding conformance from omission. Gate C does not silently broaden the exact-only minimum profile.

Controlling design references: [86-g1v-exact-numeric-kernels.md](86-g1v-exact-numeric-kernels.md) · [88-g1v-acceptance-and-release-order.md](88-g1v-acceptance-and-release-order.md).

**REQ-127A87BA314CD6872CF7-R155-01.** Gate B MUST reject evidence that merges results of exact-only and optional rounding profiles into one qualification record.

**TEST-127A87BA314CD6872CF7-R155-01 (NotRun; verifies REQ-127A87BA314CD6872CF7-R155-01).** NotRun: Supply N01–N09 pass candidates tagged exact-only and N10 pass from a different capability tuple; require evidence bundle mismatch and no rounding qualification for the first tuple.

**Revision history, corrected prior wording:** Independently checked G1V-N01–N10 plus valid/invalid exact frame vectors → Independently checked G1V-N01–N09, plus N10 only for admitted explicit rounding (otherwise documented Unsupported and verified refusal), plus valid/invalid exact frame vectors.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

### Rev156 first-build concrete target order

Gates A–C now use the single first native local G1-V build cell in [root Cargo contract](../../Cargo.toml.contract.md), with x86_64-unknown-linux-gnu host/target, exact internal library/host edge set and independently selected dev-only testkit cell. Gate A checks source/companion activation, graph equality, actual locked Safe Rust toolchain/host/link proof and independent test-target selection. Gate B builds exact numeric and encoding targets and executes N01–N09 and verifies N10 refusal (optional rounding remains Unsupported) through the named numeric integration seam; Gate C invokes the named public embedded host adapter and independent LV1–LV8 fixtures, verifying old/new coherent root witnesses and zero durable/network activity. A–C are still NotRun. Gates D–F are separate future qualifications; no WAL, native durable storage, query/index or network/SQL/SDL edges belong to this cell. A graph or executable sample alone does not release profile support.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](88-g1v-acceptance-and-release-order.md) · [BUILD.md](../ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

### Exact-only G1-V Gate B evidence wording

The Rev156 first native cell is exact-only: N01–N09 require independent mathematical/byte and refusal observations as applicable; N10 records explicit Unsupported for the optional rounding operation and observed refusal before arithmetic/output effects. Do not label N10 a positive rounding conformance case, or count omission as the required refusal witness. The previously specified numeric_roundtrip integration target remains the same. A separately approved optional rounding capability needs its own exact target/profile and paired numerical flags.

Controlling design references: [88-g1v-acceptance-and-release-order.md](88-g1v-acceptance-and-release-order.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [numeric_roundtrip.contract.md](../../tests/integration/numeric_roundtrip.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

### Gate D after the Rev158 G1-V design review
The scoped G1-V design handoff precedes this gate; none of its runtime acceptance evidence has been executed. The durable substrate mode 1 and mode 2 D1C must remain separate candidate selections. D1C's existing C01–C05 tickets require the exact verified mode-2 typed catalog, WAL, scope/receipt, checkpoint and reopen path. C06 isolated archive/restore qualification follows in the independently named B1/H1 gate, not automatically on local restart. The base D1 fixture's passive Intent is a mode-1 documentary example and is specifically not an admitted D1C committed mutation. An end-to-end implementer must not borrow the volatile EnginePort's CommittedVolatile result, local IDs or cleanup semantics as durable authority.

Before Gate D design handoff, reconcile an exact independently reviewed D1C candidate target/member/feature/module/edge matrix and the concrete qualified-provider interface plan, with no widening of the existing G1-V selection. A lossless non-reuse mechanism for logical ObjectID allocation across admitted attempts, reopen and promoted restore remains a separate design decision. A complete valid prefix after interrupted append may support bounded diagnostics; incomplete physical suffix write resumption remains excluded absent a distinct qualified repair/resumption design. If that capability is a requirement of the eventual supported recovery profile, reconcile it explicitly rather than truncating or reviving a stale writer. Keep unselected host/target/media proof, source/lock/compiler facts, physical cuts and runtime acceptance in the later qualification dossier. No new byte format, provider guarantee, or source activation here.

Controlling design references: [55-g2-implementation-baseline.md](55-g2-implementation-baseline.md) · [70-d1c-typed-embedded-profile.md](70-d1c-typed-embedded-profile.md) · [75-d1c-implementation-gates.md](75-d1c-implementation-gates.md) · [88-g1v-acceptance-and-release-order.md](88-g1v-acceptance-and-release-order.md) · [89-d1c-safe-provider-and-fencing.md](89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](90-d1c-genesis-rotation-and-ack.md) · [object_id.contract.md](../../crates/samueldb-catalog/src/object_id.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-127A87BA314CD6872CF7-R159-01.** Gate D MUST distinguish exact reviewed mode-2 typed admission and verified recovery from structural mode-1 byte results, G1-V proof, or later archive qualification.

**TEST-127A87BA314CD6872CF7-R159-01 (NotRun; verifies REQ-127A87BA314CD6872CF7-R159-01).** NotRun: supply all mode-1 hash fixtures plus G1-V result and no D1C graph/non-reuse design or provider witness; Gate D stays blocked even if those separate fixtures pass. After exact design and provider approval, run D1C V1–V9 and crash matrix, without positive Intent or B1/H1 support claims.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Add a distinct D-ID1 gate after graph and typed foundation qualification; do not change historical gate D mode-2 vectors. D1C-ID1 exact native graph in root and host contracts precedes runtime work. Require mode-3 bootstrap/feature selection, standalone reservation and terminal binding, complete allocation-continuity evidence through checkpoint/reopen and isolated restore where separately admitted. Existing G1-V and mode2 evidence remain scoped, mode1 golden-only. No actual Cargo/source/lock or provider qualification in this revision; D4/D5 remain separate.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [70-d1c-typed-embedded-profile.md](70-d1c-typed-embedded-profile.md) · [75-d1c-implementation-gates.md](75-d1c-implementation-gates.md) · [lib.contract.md](../../crates/samueldb-composition/src/lib.contract.md).

**REQ-127A87BA314CD6872CF7-R160-01.** MUST keep D-ID1 gate independently tracked and stop when exact graph, provider, or allocated-prefix evidence is absent.

**TEST-127A87BA314CD6872CF7-R160-01 (NotRun; verifies REQ-127A87BA314CD6872CF7-R160-01).** Proposed NotRun: all prior D gate mode-2 fixture records pass logically but no D-ID1 allocation-continuity result exists; no mode-3 qualification or promotion.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Add E-ID1 as separately selected archive-id1 host after actual mode3 owner qualification; current immutable B1-ID1 and exact read-only H1-ID1 with verified full allocation ledger and expected state/cut evidence. No mode2 rewrite or new writer promotion. Root/host manifests define graph and existing target; preserve prior D-ID1 gate and later protected/interchange/migration scope.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/backup_restore/Cargo.toml.contract.md) · [backup.md](crates/backup.md) · [75-d1c-implementation-gates.md](75-d1c-implementation-gates.md).

**REQ-127A87BA314CD6872CF7-R162-01.** MUST keep E-ID1 acceptance distinct from D1C-ID1 serving qualification and legacy B1/H1, no use of archive structural hash as runtime proof.

**TEST-127A87BA314CD6872CF7-R162-01 (NotRun; verifies REQ-127A87BA314CD6872CF7-R162-01).** Proposed NotRun: D-ID1 logical and recovery result present but no independent archive custody/cut evidence; E-ID1 remains NotRun/Blocked.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
