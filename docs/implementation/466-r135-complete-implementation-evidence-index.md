---
document_id: "SDB-DOC-7712FD33CB39E2CC6D29"
title: "SamuelDB · Complete implementation evidence index"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/466-r135-complete-implementation-evidence-index"
contract_level: 3
design_path: "docs/implementation/466-r135-complete-implementation-evidence-index.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7712FD33CB39E2CC6D29-R166-01"]
test_ids: ["TEST-7712FD33CB39E2CC6D29-R166-01"]
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "499c726a0ea20784cb0092aac82444143bbbab2e93a1bba4b57378f5dab220b4"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cc1122710cfb3c65065a9fe3eb0a1f0fb91b21b95130246217a59b0a645de75e"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-7712FD33CB39E2CC6D29-R166-01","test":"TEST-7712FD33CB39E2CC6D29-R166-01","status":"NotRun"}]
---

# SamuelDB · Complete implementation evidence index

**Revision 135 · design only.** The last 52 worksheets complete the evidence-packet pass for all **669 active planned Rust paths**. Each worksheet identifies a testable fixture, an independently expected result and evidence a reviewer should retain. An entry describes a future verification obligation, not existing source, a test result, release approval or production readiness. The retired native C path remains trace-only.

## Review and acceptance

### Reviewer guide: from worksheet to a decision on a claim

Treat worksheet coverage as inventory. A reviewer accepts evidence for a named claim at one profile/target tuple, not for a crate, platform or release in general. A completed worksheet can still be **NotRun**.

#### Review sequence

1. **G1-V first: prove the negative capability perimeter before trusting positive results.** Match the resolved build and fixture identities to packets A–C in [the first-build order](462-r131-first-build-evidence-packets.md#review-and-acceptance). Compare the rejected durable-open and explicit volatile-open branches from the same candidate. If the denied branch touches a provider, takes a reservation or starts a listener, close review of that first-build claim before examining successful rows. After admission, check exact numerical/codec oracles and then review LV1–LV8 by matching the observed owner transition to each old/new reader. A caller result is not the root-switch witness. For a cancelled or underfunded attempt, look for both unchanged visible state and the charge/pin trace; neither can stand in for the other.
2. **D1C separately: identify the highest milestone actually proved.** Review the [crash evidence matrix](91-d1c-crash-evidence-matrix.md) using an independently authenticated expected root/terminal and an owner-qualified synthetic provider. For each attempt ask, in order: was there an admitted terminal attempt; which exact physical extent did the barrier cover; what authoritative decision and read state can be reconstructed; what did this caller actually receive? Reject any promotion from readability alone or from a lower root when the verified current root is incomplete. Compare clones of original evidence so a repaired image cannot overwrite the failing precondition. A synthetic carrier/provider result does not fill an actual host durability or disaster-recovery result.
3. **Later profiles: check their required parent claim, then the new boundary.** Start from the exact opt-in in [optional-profile packets](463-r132-optional-profile-evidence-packets.md#review-and-acceptance), not a chapter title or profile name match. Require the additional witness for the feature actually claimed: current authorization at media release; same-cut source completion for federation; durable cursor advancement for STREAM2; qualified archive/target authority before restore or promotion. In each case test the smallest permitted alternative and the nearest denied or unproved variant. Capability checks, syntax recognition and byte-level validation may frame the experiment but cannot supply the added witness.

#### Minimum proof and how to classify what is missing

A reviewable submission shows **(1)** exact owner, build/target/dependency/profile and fixture identities, **(2)** an expected result independent of the code under test, **(3)** the reached positive and negative gates with actual owner state, caller observations and resource/evidence custody, and **(4)** the claim and limits attested by its reviewer. Reuse a fixture across files only by attaching the distinct observed witness each claim needs. When evidence conflicts, identify the earliest divergence in the same attempt and preserve the original relevant bytes, trace and scope; resolve ambiguous publication with its original authority, not a fresh write.

These are **review labels**, not SamuelDB error codes or current audit-status changes:

| Label | When to use it |
|---|---|
| **NotRun** | The worksheet or demonstration is described, but no actual target run was submitted. |
| **Incomplete** | An attempted run lacks a necessary artifact or did not reach the named gate; there is no sound comparison for that claim. A missing observer is not evidence of zero effects. |
| **Unsupported** | The exact scoped capability was not admitted. An observed, correctly enforced refusal can support the exclusion control, not the positive profile. |
| **Fail** | A reached, attributable observation contradicts the expected state, result or restriction. A correctly observed refusal in a negative control is not a failure. |
| **Pass** | A reviewer accepted the actual independent witness for the exact named case and tuple, including intended positive completion or expected refusal. It does not qualify adjacent cases or a wider release. |

The design currently assigns no runtime passes. These review labels neither close P099/P100 nor activate any profile.

#### Four-field sample: completed illustrative record, no run

| Field | Example value |
|---|---|
| Claim / tuple | Synthetic documentary LV2–LV3, G1-V only; illustrative target `demo-A`, no implementation build attached. |
| Independent reference | Old reader at relation-create cut (1,1) sees no row; new reader at (2,1) should see exact Integer 9007199254740993 with Decimal 12.3. No durable receipt is expected. |
| Evidence attachment | Hand-constructed expected event table only. Actual target trace, comparator observation, and provider invocation logs are absent. |
| Review disposition | **NotRun**. All four record fields are complete, but this sample is not an executed observation, accepted proof, or release signoff. |

The [first-build schedule](462-r131-first-build-evidence-packets.md#review-and-acceptance), [optional qualification rules](463-r132-optional-profile-evidence-packets.md#review-and-acceptance), [build handoffs](443-r112-complete-build-handoffs-and-failure-decisions.md#all-active-file-build-handoffs), [failure decisions](447-r116-complete-failure-decision-register.md#all-active-file-failure-decisions) and [authority boundaries](461-r130-complete-dependency-and-authority-register.md#all-active-file-dependency-boundaries) remain controlling for their scopes. Runtime and actual Safe Rust/Cargo closure inspection remain **NotRun**, and P099 full master depth and P100 final design acceptance remain open.

## Final 52 worksheets

### Core identity, façade and resources (8)

- [`crates/samueldb-core/src/identity.rs`](../../crates/samueldb-core/src/identity.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-core/src/lib.rs`](../../crates/samueldb-core/src/lib.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-core/src/prelude.rs`](../../crates/samueldb-core/src/prelude.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-core/src/version.rs`](../../crates/samueldb-core/src/version.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-resource/src/estimate.rs`](../../crates/samueldb-resource/src/estimate.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-resource/src/lib.rs`](../../crates/samueldb-resource/src/lib.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-resource/src/priority.rs`](../../crates/samueldb-resource/src/priority.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-resource/src/usage.rs`](../../crates/samueldb-resource/src/usage.contract.md#implementation-evidence-packet-r135)

### Adaptive recommendation and governing checks (15)

- [`crates/samueldb-adaptive/src/anomaly.rs`](../../crates/samueldb-adaptive/src/anomaly.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-adaptive/src/cache_advisor.rs`](../../crates/samueldb-adaptive/src/cache_advisor.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-adaptive/src/compression_advisor.rs`](../../crates/samueldb-adaptive/src/compression_advisor.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-adaptive/src/controllers.rs`](../../crates/samueldb-adaptive/src/controllers.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-adaptive/src/index_advisor.rs`](../../crates/samueldb-adaptive/src/index_advisor.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-adaptive/src/intelligence.rs`](../../crates/samueldb-adaptive/src/intelligence.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-adaptive/src/lib.rs`](../../crates/samueldb-adaptive/src/lib.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-adaptive/src/observation.rs`](../../crates/samueldb-adaptive/src/observation.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-adaptive/src/partition_advisor.rs`](../../crates/samueldb-adaptive/src/partition_advisor.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-adaptive/src/policy.rs`](../../crates/samueldb-adaptive/src/policy.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-adaptive/src/prediction.rs`](../../crates/samueldb-adaptive/src/prediction.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-adaptive/src/recommendation.rs`](../../crates/samueldb-adaptive/src/recommendation.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-adaptive/src/rollback.rs`](../../crates/samueldb-adaptive/src/rollback.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-adaptive/src/storage_advisor.rs`](../../crates/samueldb-adaptive/src/storage_advisor.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-adaptive/src/workload.rs`](../../crates/samueldb-adaptive/src/workload.contract.md#implementation-evidence-packet-r135)

### Migration and portable transitions (10)

- [`crates/samueldb-migration/src/branch_merge.rs`](../../crates/samueldb-migration/src/branch_merge.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-migration/src/compatibility.rs`](../../crates/samueldb-migration/src/compatibility.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-migration/src/executor.rs`](../../crates/samueldb-migration/src/executor.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-migration/src/lib.rs`](../../crates/samueldb-migration/src/lib.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-migration/src/mapping_plan.rs`](../../crates/samueldb-migration/src/mapping_plan.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-migration/src/migration.rs`](../../crates/samueldb-migration/src/migration.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-migration/src/planner.rs`](../../crates/samueldb-migration/src/planner.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-migration/src/portable_archive.rs`](../../crates/samueldb-migration/src/portable_archive.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-migration/src/rollback.rs`](../../crates/samueldb-migration/src/rollback.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-migration/src/validator.rs`](../../crates/samueldb-migration/src/validator.contract.md#implementation-evidence-packet-r135)

### Transaction and version maintenance (11)

- [`crates/samueldb-mvcc/src/branch_base.rs`](../../crates/samueldb-mvcc/src/branch_base.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-mvcc/src/garbage_collection.rs`](../../crates/samueldb-mvcc/src/garbage_collection.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-mvcc/src/lib.rs`](../../crates/samueldb-mvcc/src/lib.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-mvcc/src/vacuum.rs`](../../crates/samueldb-mvcc/src/vacuum.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-transaction/src/closed_scope.rs`](../../crates/samueldb-transaction/src/closed_scope.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-transaction/src/deadlock.rs`](../../crates/samueldb-transaction/src/deadlock.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-transaction/src/job_receipts.rs`](../../crates/samueldb-transaction/src/job_receipts.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-transaction/src/lib.rs`](../../crates/samueldb-transaction/src/lib.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-transaction/src/retry.rs`](../../crates/samueldb-transaction/src/retry.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-transaction/src/savepoint.rs`](../../crates/samueldb-transaction/src/savepoint.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-transaction/src/transaction.rs`](../../crates/samueldb-transaction/src/transaction.contract.md#implementation-evidence-packet-r135)

### Operator and policy surfaces (8)

- [`crates/samueldb-cli/src/commands/backup.rs`](../../crates/samueldb-cli/src/commands/backup.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-cli/src/commands/cluster.rs`](../../crates/samueldb-cli/src/commands/cluster.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-cli/src/commands/restore.rs`](../../crates/samueldb-cli/src/commands/restore.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-registry/src/discovery.rs`](../../crates/samueldb-registry/src/discovery.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-security/src/permission.rs`](../../crates/samueldb-security/src/permission.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-security/src/retention.rs`](../../crates/samueldb-security/src/retention.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-server/src/lib.rs`](../../crates/samueldb-server/src/lib.contract.md#implementation-evidence-packet-r135)
- [`crates/samueldb-server/src/server.rs`](../../crates/samueldb-server/src/server.contract.md#implementation-evidence-packet-r135)

## All active file evidence worksheets

| Planned Rust file | Implementation evidence worksheet |
|---|---|
| `apps/samueldb-admin/src/main.rs` | [Worksheet](../../apps/samueldb-admin/src/main.contract.md#implementation-evidence-packet-r134) |
| `apps/samueldb-admin/src/workflow_runner.rs` | [Worksheet](../../apps/samueldb-admin/src/workflow_runner.contract.md#implementation-evidence-packet-r133) |
| `apps/samueldb-archive-verify/src/main.rs` | [Worksheet](../../apps/samueldb-archive-verify/src/main.contract.md#implementation-evidence-packet-r132) |
| `apps/samueldb-archive-verify/src/reader.rs` | [Worksheet](../../apps/samueldb-archive-verify/src/reader.contract.md#implementation-evidence-packet-r132) |
| `apps/samueldb-server/src/main.rs` | [Worksheet](../../apps/samueldb-server/src/main.contract.md#implementation-evidence-packet-r134) |
| `crates/languages/samueldb-language-api/src/diagnostics.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-language-api/src/frontend.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/frontend.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-language-api/src/lib.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/lib.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-language-api/src/request.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/request.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-language-api/src/surface/expression.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-language-api/src/surface/graph.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/surface/graph.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-language-api/src/surface/lookup.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-language-api/src/surface/media.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/surface/media.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-language-api/src/surface/media_search.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/surface/media_search.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-language-api/src/surface/mod.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/surface/mod.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-language-api/src/surface/policy.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-language-api/src/surface/spatial.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-language-api/src/surface/subscription.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/surface/subscription.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-language-api/src/surface/temporal.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-language-api/src/surface/tensor_slice.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/surface/tensor_slice.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-language-api/src/surface/time_series.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/surface/time_series.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-language-api/src/surface/vector_search.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/surface/vector_search.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-language-api/src/surface/write.rs` | [Worksheet](../../crates/languages/samueldb-language-api/src/surface/write.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-sdl/src/ast/mod.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/ast/mod.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-sdl/src/ast/statement.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/ast/statement.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-sdl/src/ast/write.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/ast/write.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-sdl/src/formatter.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/formatter.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-sdl/src/lexer/mod.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-sdl/src/lexer/scanner.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-sdl/src/lib.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/lib.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-sdl/src/lowering.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/lowering.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-sdl/src/lowering/write.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/lowering/write.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-sdl/src/parser/document_read.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-sdl/src/parser/expression.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/parser/expression.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-sdl/src/parser/graph.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/parser/graph.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-sdl/src/parser/key_lookup.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-sdl/src/parser/media_read.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-sdl/src/parser/media_search.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/parser/media_search.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-sdl/src/parser/mod.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/parser/mod.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-sdl/src/parser/policy.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/parser/policy.contract.md#implementation-evidence-packet-r131) |
| `crates/languages/samueldb-sdl/src/parser/spatial.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/parser/spatial.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-sdl/src/parser/statement.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#implementation-evidence-packet-r133) |
| `crates/languages/samueldb-sdl/src/parser/subscription.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/parser/subscription.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-sdl/src/parser/temporal.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#implementation-evidence-packet-r133) |
| `crates/languages/samueldb-sdl/src/parser/tensor_slice.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#implementation-evidence-packet-r132) |
| `crates/languages/samueldb-sdl/src/parser/time_series.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/parser/time_series.contract.md#implementation-evidence-packet-r133) |
| `crates/languages/samueldb-sdl/src/parser/vector_search.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#implementation-evidence-packet-r133) |
| `crates/languages/samueldb-sdl/src/parser/write.rs` | [Worksheet](../../crates/languages/samueldb-sdl/src/parser/write.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-adaptive/src/anomaly.rs` | [Worksheet](../../crates/samueldb-adaptive/src/anomaly.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-adaptive/src/cache_advisor.rs` | [Worksheet](../../crates/samueldb-adaptive/src/cache_advisor.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-adaptive/src/compression_advisor.rs` | [Worksheet](../../crates/samueldb-adaptive/src/compression_advisor.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-adaptive/src/controllers.rs` | [Worksheet](../../crates/samueldb-adaptive/src/controllers.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-adaptive/src/index_advisor.rs` | [Worksheet](../../crates/samueldb-adaptive/src/index_advisor.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-adaptive/src/intelligence.rs` | [Worksheet](../../crates/samueldb-adaptive/src/intelligence.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-adaptive/src/lib.rs` | [Worksheet](../../crates/samueldb-adaptive/src/lib.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-adaptive/src/observation.rs` | [Worksheet](../../crates/samueldb-adaptive/src/observation.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-adaptive/src/partition_advisor.rs` | [Worksheet](../../crates/samueldb-adaptive/src/partition_advisor.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-adaptive/src/policy.rs` | [Worksheet](../../crates/samueldb-adaptive/src/policy.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-adaptive/src/prediction.rs` | [Worksheet](../../crates/samueldb-adaptive/src/prediction.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-adaptive/src/recommendation.rs` | [Worksheet](../../crates/samueldb-adaptive/src/recommendation.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-adaptive/src/rollback.rs` | [Worksheet](../../crates/samueldb-adaptive/src/rollback.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-adaptive/src/storage_advisor.rs` | [Worksheet](../../crates/samueldb-adaptive/src/storage_advisor.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-adaptive/src/workload.rs` | [Worksheet](../../crates/samueldb-adaptive/src/workload.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-archive-format/src/ap1/manifest.rs` | [Worksheet](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-archive-format/src/ap1/member.rs` | [Worksheet](../../crates/samueldb-archive-format/src/ap1/member.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-archive-format/src/ap1/mod.rs` | [Worksheet](../../crates/samueldb-archive-format/src/ap1/mod.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-archive-format/src/ap1/verify/coverage.rs` | [Worksheet](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-archive-format/src/ap1/verify/mod.rs` | [Worksheet](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-archive-format/src/error.rs` | [Worksheet](../../crates/samueldb-archive-format/src/error.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-archive-format/src/lib.rs` | [Worksheet](../../crates/samueldb-archive-format/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-backup/src/archive.rs` | [Worksheet](../../crates/samueldb-backup/src/archive.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-backup/src/backup.rs` | [Worksheet](../../crates/samueldb-backup/src/backup.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-backup/src/distributed_cut.rs` | [Worksheet](../../crates/samueldb-backup/src/distributed_cut.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-backup/src/incremental.rs` | [Worksheet](../../crates/samueldb-backup/src/incremental.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-backup/src/lib.rs` | [Worksheet](../../crates/samueldb-backup/src/lib.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-backup/src/point_in_time.rs` | [Worksheet](../../crates/samueldb-backup/src/point_in_time.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-backup/src/protected_cut.rs` | [Worksheet](../../crates/samueldb-backup/src/protected_cut.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-backup/src/restore.rs` | [Worksheet](../../crates/samueldb-backup/src/restore.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-backup/src/snapshot.rs` | [Worksheet](../../crates/samueldb-backup/src/snapshot.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-backup/src/verification.rs` | [Worksheet](../../crates/samueldb-backup/src/verification.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-catalog/src/catalog.rs` | [Worksheet](../../crates/samueldb-catalog/src/catalog.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-catalog/src/dependency.rs` | [Worksheet](../../crates/samueldb-catalog/src/dependency.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-catalog/src/lib.rs` | [Worksheet](../../crates/samueldb-catalog/src/lib.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-catalog/src/metadata.rs` | [Worksheet](../../crates/samueldb-catalog/src/metadata.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-catalog/src/namespace.rs` | [Worksheet](../../crates/samueldb-catalog/src/namespace.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-catalog/src/object.rs` | [Worksheet](../../crates/samueldb-catalog/src/object.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-catalog/src/object_id.rs` | [Worksheet](../../crates/samueldb-catalog/src/object_id.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-catalog/src/transaction.rs` | [Worksheet](../../crates/samueldb-catalog/src/transaction.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-catalog/src/validation.rs` | [Worksheet](../../crates/samueldb-catalog/src/validation.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-catalog/src/version.rs` | [Worksheet](../../crates/samueldb-catalog/src/version.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-cdc/src/change_feed.rs` | [Worksheet](../../crates/samueldb-cdc/src/change_feed.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-cdc/src/change_record.rs` | [Worksheet](../../crates/samueldb-cdc/src/change_record.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-cdc/src/checkpoint_format.rs` | [Worksheet](../../crates/samueldb-cdc/src/checkpoint_format.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-cdc/src/cursor.rs` | [Worksheet](../../crates/samueldb-cdc/src/cursor.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-cdc/src/durable_checkpoint.rs` | [Worksheet](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-cdc/src/lib.rs` | [Worksheet](../../crates/samueldb-cdc/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-cdc/src/retention.rs` | [Worksheet](../../crates/samueldb-cdc/src/retention.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-checkpoint/src/checkpoint.rs` | [Worksheet](../../crates/samueldb-checkpoint/src/checkpoint.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-checkpoint/src/coordinator.rs` | [Worksheet](../../crates/samueldb-checkpoint/src/coordinator.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-checkpoint/src/lib.rs` | [Worksheet](../../crates/samueldb-checkpoint/src/lib.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-checkpoint/src/metadata.rs` | [Worksheet](../../crates/samueldb-checkpoint/src/metadata.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-checkpoint/src/validation.rs` | [Worksheet](../../crates/samueldb-checkpoint/src/validation.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-cli/src/commands/backup.rs` | [Worksheet](../../crates/samueldb-cli/src/commands/backup.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-cli/src/commands/cluster.rs` | [Worksheet](../../crates/samueldb-cli/src/commands/cluster.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-cli/src/commands/database.rs` | [Worksheet](../../crates/samueldb-cli/src/commands/database.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-cli/src/commands/diagnostics.rs` | [Worksheet](../../crates/samueldb-cli/src/commands/diagnostics.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-cli/src/commands/mod.rs` | [Worksheet](../../crates/samueldb-cli/src/commands/mod.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-cli/src/commands/query.rs` | [Worksheet](../../crates/samueldb-cli/src/commands/query.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-cli/src/commands/restore.rs` | [Worksheet](../../crates/samueldb-cli/src/commands/restore.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-cli/src/commands/schema.rs` | [Worksheet](../../crates/samueldb-cli/src/commands/schema.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-cli/src/commands/status.rs` | [Worksheet](../../crates/samueldb-cli/src/commands/status.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-cli/src/commands/user.rs` | [Worksheet](../../crates/samueldb-cli/src/commands/user.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-cli/src/lib.rs` | [Worksheet](../../crates/samueldb-cli/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-cli/src/main.rs` | [Worksheet](../../crates/samueldb-cli/src/main.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-cli/src/output.rs` | [Worksheet](../../crates/samueldb-cli/src/output.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-client/src/client.rs` | [Worksheet](../../crates/samueldb-client/src/client.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-client/src/connection.rs` | [Worksheet](../../crates/samueldb-client/src/connection.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-client/src/error.rs` | [Worksheet](../../crates/samueldb-client/src/error.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-client/src/foreign_source.rs` | [Worksheet](../../crates/samueldb-client/src/foreign_source.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-client/src/lib.rs` | [Worksheet](../../crates/samueldb-client/src/lib.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-client/src/pool.rs` | [Worksheet](../../crates/samueldb-client/src/pool.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-client/src/transaction.rs` | [Worksheet](../../crates/samueldb-client/src/transaction.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-cluster/src/discovery.rs` | [Worksheet](../../crates/samueldb-cluster/src/discovery.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-cluster/src/health.rs` | [Worksheet](../../crates/samueldb-cluster/src/health.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-cluster/src/lib.rs` | [Worksheet](../../crates/samueldb-cluster/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-cluster/src/membership.rs` | [Worksheet](../../crates/samueldb-cluster/src/membership.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-cluster/src/node.rs` | [Worksheet](../../crates/samueldb-cluster/src/node.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-cluster/src/placement.rs` | [Worksheet](../../crates/samueldb-cluster/src/placement.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-cluster/src/rebalancing.rs` | [Worksheet](../../crates/samueldb-cluster/src/rebalancing.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-cluster/src/topology.rs` | [Worksheet](../../crates/samueldb-cluster/src/topology.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-composition/src/builder.rs` | [Worksheet](../../crates/samueldb-composition/src/builder.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-composition/src/lib.rs` | [Worksheet](../../crates/samueldb-composition/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-composition/src/ports/mod.rs` | [Worksheet](../../crates/samueldb-composition/src/ports/mod.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-composition/src/ports/provider_set.rs` | [Worksheet](../../crates/samueldb-composition/src/ports/provider_set.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-composition/src/profile/mod.rs` | [Worksheet](../../crates/samueldb-composition/src/profile/mod.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-composition/src/profile/negotiation.rs` | [Worksheet](../../crates/samueldb-composition/src/profile/negotiation.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-composition/src/readiness.rs` | [Worksheet](../../crates/samueldb-composition/src/readiness.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-config/src/config.rs` | [Worksheet](../../crates/samueldb-config/src/config.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-config/src/defaults.rs` | [Worksheet](../../crates/samueldb-config/src/defaults.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-config/src/lib.rs` | [Worksheet](../../crates/samueldb-config/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-config/src/loader.rs` | [Worksheet](../../crates/samueldb-config/src/loader.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-config/src/reload.rs` | [Worksheet](../../crates/samueldb-config/src/reload.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-config/src/validation.rs` | [Worksheet](../../crates/samueldb-config/src/validation.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-core/src/capability.rs` | [Worksheet](../../crates/samueldb-core/src/capability.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-core/src/context.rs` | [Worksheet](../../crates/samueldb-core/src/context.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-core/src/database.rs` | [Worksheet](../../crates/samueldb-core/src/database.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-core/src/database_builder.rs` | [Worksheet](../../crates/samueldb-core/src/database_builder.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-core/src/database_descriptor.rs` | [Worksheet](../../crates/samueldb-core/src/database_descriptor.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-core/src/database_id.rs` | [Worksheet](../../crates/samueldb-core/src/database_id.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-core/src/identity.rs` | [Worksheet](../../crates/samueldb-core/src/identity.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-core/src/lib.rs` | [Worksheet](../../crates/samueldb-core/src/lib.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-core/src/lifecycle.rs` | [Worksheet](../../crates/samueldb-core/src/lifecycle.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-core/src/prelude.rs` | [Worksheet](../../crates/samueldb-core/src/prelude.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-core/src/version.rs` | [Worksheet](../../crates/samueldb-core/src/version.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-distributed/src/consensus.rs` | [Worksheet](../../crates/samueldb-distributed/src/consensus.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-distributed/src/coordinator.rs` | [Worksheet](../../crates/samueldb-distributed/src/coordinator.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-distributed/src/lib.rs` | [Worksheet](../../crates/samueldb-distributed/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-distributed/src/partition.rs` | [Worksheet](../../crates/samueldb-distributed/src/partition.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-distributed/src/query.rs` | [Worksheet](../../crates/samueldb-distributed/src/query.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-distributed/src/rebalance.rs` | [Worksheet](../../crates/samueldb-distributed/src/rebalance.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-distributed/src/recovery.rs` | [Worksheet](../../crates/samueldb-distributed/src/recovery.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-distributed/src/routing.rs` | [Worksheet](../../crates/samueldb-distributed/src/routing.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-distributed/src/shard.rs` | [Worksheet](../../crates/samueldb-distributed/src/shard.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-distributed/src/transaction.rs` | [Worksheet](../../crates/samueldb-distributed/src/transaction.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-encoding/src/canonical.rs` | [Worksheet](../../crates/samueldb-encoding/src/canonical.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-encoding/src/checksum.rs` | [Worksheet](../../crates/samueldb-encoding/src/checksum.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-encoding/src/compatibility.rs` | [Worksheet](../../crates/samueldb-encoding/src/compatibility.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-encoding/src/composite_encoding.rs` | [Worksheet](../../crates/samueldb-encoding/src/composite_encoding.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-encoding/src/decoder.rs` | [Worksheet](../../crates/samueldb-encoding/src/decoder.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-encoding/src/encoder.rs` | [Worksheet](../../crates/samueldb-encoding/src/encoder.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-encoding/src/format_version.rs` | [Worksheet](../../crates/samueldb-encoding/src/format_version.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-encoding/src/interchange.rs` | [Worksheet](../../crates/samueldb-encoding/src/interchange.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-encoding/src/lib.rs` | [Worksheet](../../crates/samueldb-encoding/src/lib.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-encoding/src/numeric_encoding.rs` | [Worksheet](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-encoding/src/type_encoding.rs` | [Worksheet](../../crates/samueldb-encoding/src/type_encoding.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-encoding/src/validation.rs` | [Worksheet](../../crates/samueldb-encoding/src/validation.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-error/src/diagnostic.rs` | [Worksheet](../../crates/samueldb-error/src/diagnostic.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-error/src/error.rs` | [Worksheet](../../crates/samueldb-error/src/error.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-error/src/error_category.rs` | [Worksheet](../../crates/samueldb-error/src/error_category.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-error/src/error_code.rs` | [Worksheet](../../crates/samueldb-error/src/error_code.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-error/src/error_context.rs` | [Worksheet](../../crates/samueldb-error/src/error_context.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-error/src/lib.rs` | [Worksheet](../../crates/samueldb-error/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-error/src/result.rs` | [Worksheet](../../crates/samueldb-error/src/result.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-extension-api/src/capability.rs` | [Worksheet](../../crates/samueldb-extension-api/src/capability.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-extension-api/src/compatibility.rs` | [Worksheet](../../crates/samueldb-extension-api/src/compatibility.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-extension-api/src/extension.rs` | [Worksheet](../../crates/samueldb-extension-api/src/extension.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-extension-api/src/lib.rs` | [Worksheet](../../crates/samueldb-extension-api/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-extension-api/src/lifecycle.rs` | [Worksheet](../../crates/samueldb-extension-api/src/lifecycle.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-extension-api/src/manifest.rs` | [Worksheet](../../crates/samueldb-extension-api/src/manifest.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-extension-api/src/permission.rs` | [Worksheet](../../crates/samueldb-extension-api/src/permission.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-extension-api/src/portable_function.rs` | [Worksheet](../../crates/samueldb-extension-api/src/portable_function.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-extension-api/src/pure_eval.rs` | [Worksheet](../../crates/samueldb-extension-api/src/pure_eval.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-extension-api/src/pure_validation.rs` | [Worksheet](../../crates/samueldb-extension-api/src/pure_validation.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-extension-api/src/version.rs` | [Worksheet](../../crates/samueldb-extension-api/src/version.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-governance/src/classification.rs` | [Worksheet](../../crates/samueldb-governance/src/classification.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-governance/src/evidence_scope.rs` | [Worksheet](../../crates/samueldb-governance/src/evidence_scope.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-governance/src/lib.rs` | [Worksheet](../../crates/samueldb-governance/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-governance/src/lineage.rs` | [Worksheet](../../crates/samueldb-governance/src/lineage.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-governance/src/private_releases.rs` | [Worksheet](../../crates/samueldb-governance/src/private_releases.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-governance/src/provenance.rs` | [Worksheet](../../crates/samueldb-governance/src/provenance.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-governance/src/quality.rs` | [Worksheet](../../crates/samueldb-governance/src/quality.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-governance/src/residency.rs` | [Worksheet](../../crates/samueldb-governance/src/residency.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-governance/src/retention.rs` | [Worksheet](../../crates/samueldb-governance/src/retention.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-index-api/src/index.rs` | [Worksheet](../../crates/samueldb-index-api/src/index.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-index-api/src/index_descriptor.rs` | [Worksheet](../../crates/samueldb-index-api/src/index_descriptor.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-index-api/src/index_error.rs` | [Worksheet](../../crates/samueldb-index-api/src/index_error.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-index-api/src/index_key.rs` | [Worksheet](../../crates/samueldb-index-api/src/index_key.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-index-api/src/index_provider.rs` | [Worksheet](../../crates/samueldb-index-api/src/index_provider.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-index-api/src/index_scan.rs` | [Worksheet](../../crates/samueldb-index-api/src/index_scan.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-index-api/src/lib.rs` | [Worksheet](../../crates/samueldb-index-api/src/lib.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-index-btree/src/lib.rs` | [Worksheet](../../crates/samueldb-index-btree/src/lib.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-index-hash/src/lib.rs` | [Worksheet](../../crates/samueldb-index-hash/src/lib.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-index-inverted/src/lib.rs` | [Worksheet](../../crates/samueldb-index-inverted/src/lib.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-index-spatial/src/lib.rs` | [Worksheet](../../crates/samueldb-index-spatial/src/lib.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-index-vector/src/lib.rs` | [Worksheet](../../crates/samueldb-index-vector/src/lib.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-ingestion/src/bulk.rs` | [Worksheet](../../crates/samueldb-ingestion/src/bulk.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-ingestion/src/import.rs` | [Worksheet](../../crates/samueldb-ingestion/src/import.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-ingestion/src/lib.rs` | [Worksheet](../../crates/samueldb-ingestion/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-ingestion/src/media_extract_job.rs` | [Worksheet](../../crates/samueldb-ingestion/src/media_extract_job.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-ingestion/src/media_stage.rs` | [Worksheet](../../crates/samueldb-ingestion/src/media_stage.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-ingestion/src/pipeline.rs` | [Worksheet](../../crates/samueldb-ingestion/src/pipeline.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-ingestion/src/source.rs` | [Worksheet](../../crates/samueldb-ingestion/src/source.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-ingestion/src/validation.rs` | [Worksheet](../../crates/samueldb-ingestion/src/validation.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-migration/src/branch_merge.rs` | [Worksheet](../../crates/samueldb-migration/src/branch_merge.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-migration/src/compatibility.rs` | [Worksheet](../../crates/samueldb-migration/src/compatibility.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-migration/src/executor.rs` | [Worksheet](../../crates/samueldb-migration/src/executor.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-migration/src/lib.rs` | [Worksheet](../../crates/samueldb-migration/src/lib.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-migration/src/mapping_plan.rs` | [Worksheet](../../crates/samueldb-migration/src/mapping_plan.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-migration/src/migration.rs` | [Worksheet](../../crates/samueldb-migration/src/migration.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-migration/src/planner.rs` | [Worksheet](../../crates/samueldb-migration/src/planner.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-migration/src/portable_archive.rs` | [Worksheet](../../crates/samueldb-migration/src/portable_archive.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-migration/src/rollback.rs` | [Worksheet](../../crates/samueldb-migration/src/rollback.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-migration/src/validator.rs` | [Worksheet](../../crates/samueldb-migration/src/validator.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-model/src/adapter.rs` | [Worksheet](../../crates/samueldb-model/src/adapter.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/digital_twin.rs` | [Worksheet](../../crates/samueldb-model/src/digital_twin.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/document/document.rs` | [Worksheet](../../crates/samueldb-model/src/document/document.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/document/mod.rs` | [Worksheet](../../crates/samueldb-model/src/document/mod.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/document/path.rs` | [Worksheet](../../crates/samueldb-model/src/document/path.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/document/update.rs` | [Worksheet](../../crates/samueldb-model/src/document/update.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-model/src/domain_event.rs` | [Worksheet](../../crates/samueldb-model/src/domain_event.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/embedding_space.rs` | [Worksheet](../../crates/samueldb-model/src/embedding_space.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/event/event.rs` | [Worksheet](../../crates/samueldb-model/src/event/event.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-model/src/event/event_metadata.rs` | [Worksheet](../../crates/samueldb-model/src/event/event_metadata.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-model/src/event/mod.rs` | [Worksheet](../../crates/samueldb-model/src/event/mod.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/graph/edge.rs` | [Worksheet](../../crates/samueldb-model/src/graph/edge.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/graph/mod.rs` | [Worksheet](../../crates/samueldb-model/src/graph/mod.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/graph/node.rs` | [Worksheet](../../crates/samueldb-model/src/graph/node.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/graph/path.rs` | [Worksheet](../../crates/samueldb-model/src/graph/path.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-model/src/graph/traversal.rs` | [Worksheet](../../crates/samueldb-model/src/graph/traversal.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/interoperability.rs` | [Worksheet](../../crates/samueldb-model/src/interoperability.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-model/src/key_value/entry.rs` | [Worksheet](../../crates/samueldb-model/src/key_value/entry.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-model/src/key_value/mod.rs` | [Worksheet](../../crates/samueldb-model/src/key_value/mod.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/key_value/namespace.rs` | [Worksheet](../../crates/samueldb-model/src/key_value/namespace.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/lib.rs` | [Worksheet](../../crates/samueldb-model/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/media/asset.rs` | [Worksheet](../../crates/samueldb-model/src/media/asset.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/media/derivation.rs` | [Worksheet](../../crates/samueldb-model/src/media/derivation.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/media/extraction_result.rs` | [Worksheet](../../crates/samueldb-model/src/media/extraction_result.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-model/src/media/mod.rs` | [Worksheet](../../crates/samueldb-model/src/media/mod.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/media/review.rs` | [Worksheet](../../crates/samueldb-model/src/media/review.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-model/src/media/revision.rs` | [Worksheet](../../crates/samueldb-model/src/media/revision.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/media/selector.rs` | [Worksheet](../../crates/samueldb-model/src/media/selector.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/model.rs` | [Worksheet](../../crates/samueldb-model/src/model.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/model_descriptor.rs` | [Worksheet](../../crates/samueldb-model/src/model_descriptor.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/model_id.rs` | [Worksheet](../../crates/samueldb-model/src/model_id.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/relational/column.rs` | [Worksheet](../../crates/samueldb-model/src/relational/column.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/relational/constraint.rs` | [Worksheet](../../crates/samueldb-model/src/relational/constraint.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/relational/mod.rs` | [Worksheet](../../crates/samueldb-model/src/relational/mod.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/relational/row.rs` | [Worksheet](../../crates/samueldb-model/src/relational/row.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-model/src/relational/table.rs` | [Worksheet](../../crates/samueldb-model/src/relational/table.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/relational/view.rs` | [Worksheet](../../crates/samueldb-model/src/relational/view.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-model/src/scientific/dataset.rs` | [Worksheet](../../crates/samueldb-model/src/scientific/dataset.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-model/src/scientific/measurement.rs` | [Worksheet](../../crates/samueldb-model/src/scientific/measurement.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-model/src/scientific/mod.rs` | [Worksheet](../../crates/samueldb-model/src/scientific/mod.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/scientific/provenance.rs` | [Worksheet](../../crates/samueldb-model/src/scientific/provenance.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-model/src/spatial/coordinate.rs` | [Worksheet](../../crates/samueldb-model/src/spatial/coordinate.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/spatial/geometry.rs` | [Worksheet](../../crates/samueldb-model/src/spatial/geometry.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-model/src/spatial/mod.rs` | [Worksheet](../../crates/samueldb-model/src/spatial/mod.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/spatial/topology.rs` | [Worksheet](../../crates/samueldb-model/src/spatial/topology.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-model/src/spatial_topology.rs` | [Worksheet](../../crates/samueldb-model/src/spatial_topology.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-model/src/temporal_relationship.rs` | [Worksheet](../../crates/samueldb-model/src/temporal_relationship.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/tensor/dimension.rs` | [Worksheet](../../crates/samueldb-model/src/tensor/dimension.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-model/src/tensor/mod.rs` | [Worksheet](../../crates/samueldb-model/src/tensor/mod.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/tensor/shape.rs` | [Worksheet](../../crates/samueldb-model/src/tensor/shape.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-model/src/tensor/sparsity.rs` | [Worksheet](../../crates/samueldb-model/src/tensor/sparsity.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-model/src/tensor/tensor.rs` | [Worksheet](../../crates/samueldb-model/src/tensor/tensor.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-model/src/timeseries/mod.rs` | [Worksheet](../../crates/samueldb-model/src/timeseries/mod.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/timeseries/sample.rs` | [Worksheet](../../crates/samueldb-model/src/timeseries/sample.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/timeseries/timestamp.rs` | [Worksheet](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-model/src/timeseries/window.rs` | [Worksheet](../../crates/samueldb-model/src/timeseries/window.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-model/src/vector/embedding.rs` | [Worksheet](../../crates/samueldb-model/src/vector/embedding.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-model/src/vector/metric.rs` | [Worksheet](../../crates/samueldb-model/src/vector/metric.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-model/src/vector/mod.rs` | [Worksheet](../../crates/samueldb-model/src/vector/mod.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-model/src/vector/vector.rs` | [Worksheet](../../crates/samueldb-model/src/vector/vector.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-mvcc/src/branch_base.rs` | [Worksheet](../../crates/samueldb-mvcc/src/branch_base.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-mvcc/src/conflict.rs` | [Worksheet](../../crates/samueldb-mvcc/src/conflict.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-mvcc/src/garbage_collection.rs` | [Worksheet](../../crates/samueldb-mvcc/src/garbage_collection.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-mvcc/src/lib.rs` | [Worksheet](../../crates/samueldb-mvcc/src/lib.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-mvcc/src/retention.rs` | [Worksheet](../../crates/samueldb-mvcc/src/retention.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-mvcc/src/snapshot.rs` | [Worksheet](../../crates/samueldb-mvcc/src/snapshot.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-mvcc/src/vacuum.rs` | [Worksheet](../../crates/samueldb-mvcc/src/vacuum.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-mvcc/src/version.rs` | [Worksheet](../../crates/samueldb-mvcc/src/version.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-mvcc/src/visibility.rs` | [Worksheet](../../crates/samueldb-mvcc/src/visibility.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-numeric/src/arithmetic.rs` | [Worksheet](../../crates/samueldb-numeric/src/arithmetic.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-numeric/src/bigdecimal.rs` | [Worksheet](../../crates/samueldb-numeric/src/bigdecimal.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-numeric/src/bigfloat.rs` | [Worksheet](../../crates/samueldb-numeric/src/bigfloat.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-numeric/src/bigint.rs` | [Worksheet](../../crates/samueldb-numeric/src/bigint.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-numeric/src/bigrational.rs` | [Worksheet](../../crates/samueldb-numeric/src/bigrational.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-numeric/src/comparison.rs` | [Worksheet](../../crates/samueldb-numeric/src/comparison.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-numeric/src/complex.rs` | [Worksheet](../../crates/samueldb-numeric/src/complex.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-numeric/src/conversion.rs` | [Worksheet](../../crates/samueldb-numeric/src/conversion.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-numeric/src/digit_count.rs` | [Worksheet](../../crates/samueldb-numeric/src/digit_count.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-numeric/src/expression.rs` | [Worksheet](../../crates/samueldb-numeric/src/expression.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-numeric/src/formatting.rs` | [Worksheet](../../crates/samueldb-numeric/src/formatting.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-numeric/src/interval.rs` | [Worksheet](../../crates/samueldb-numeric/src/interval.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-numeric/src/lib.rs` | [Worksheet](../../crates/samueldb-numeric/src/lib.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-numeric/src/limb.rs` | [Worksheet](../../crates/samueldb-numeric/src/limb.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-numeric/src/measurement_context.rs` | [Worksheet](../../crates/samueldb-numeric/src/measurement_context.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-numeric/src/parsing.rs` | [Worksheet](../../crates/samueldb-numeric/src/parsing.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-numeric/src/precision.rs` | [Worksheet](../../crates/samueldb-numeric/src/precision.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-numeric/src/rounding.rs` | [Worksheet](../../crates/samueldb-numeric/src/rounding.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-numeric/src/sign.rs` | [Worksheet](../../crates/samueldb-numeric/src/sign.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-numeric/src/symbolic.rs` | [Worksheet](../../crates/samueldb-numeric/src/symbolic.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-numeric/src/units.rs` | [Worksheet](../../crates/samueldb-numeric/src/units.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-observability/src/diagnostics.rs` | [Worksheet](../../crates/samueldb-observability/src/diagnostics.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-observability/src/health.rs` | [Worksheet](../../crates/samueldb-observability/src/health.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-observability/src/lib.rs` | [Worksheet](../../crates/samueldb-observability/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-observability/src/logging.rs` | [Worksheet](../../crates/samueldb-observability/src/logging.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-observability/src/metrics.rs` | [Worksheet](../../crates/samueldb-observability/src/metrics.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-observability/src/redaction.rs` | [Worksheet](../../crates/samueldb-observability/src/redaction.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-observability/src/tracing.rs` | [Worksheet](../../crates/samueldb-observability/src/tracing.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-platform/src/accelerator.rs` | [Worksheet](../../crates/samueldb-platform/src/accelerator.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-platform/src/capabilities.rs` | [Worksheet](../../crates/samueldb-platform/src/capabilities.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-platform/src/filesystem.rs` | [Worksheet](../../crates/samueldb-platform/src/filesystem.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-platform/src/lib.rs` | [Worksheet](../../crates/samueldb-platform/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-platform/src/memory.rs` | [Worksheet](../../crates/samueldb-platform/src/memory.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-platform/src/memory_provider.rs` | [Worksheet](../../crates/samueldb-platform/src/memory_provider.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-platform/src/network.rs` | [Worksheet](../../crates/samueldb-platform/src/network.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-platform/src/platform.rs` | [Worksheet](../../crates/samueldb-platform/src/platform.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-platform/src/processor.rs` | [Worksheet](../../crates/samueldb-platform/src/processor.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-platform/src/provider.rs` | [Worksheet](../../crates/samueldb-platform/src/provider.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-protocol/src/codec.rs` | [Worksheet](../../crates/samueldb-protocol/src/codec.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-protocol/src/error.rs` | [Worksheet](../../crates/samueldb-protocol/src/error.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-protocol/src/framing.rs` | [Worksheet](../../crates/samueldb-protocol/src/framing.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-protocol/src/handshake.rs` | [Worksheet](../../crates/samueldb-protocol/src/handshake.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-protocol/src/lib.rs` | [Worksheet](../../crates/samueldb-protocol/src/lib.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-protocol/src/message.rs` | [Worksheet](../../crates/samueldb-protocol/src/message.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-protocol/src/negotiation.rs` | [Worksheet](../../crates/samueldb-protocol/src/negotiation.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-protocol/src/version.rs` | [Worksheet](../../crates/samueldb-protocol/src/version.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-query/src/cancellation.rs` | [Worksheet](../../crates/samueldb-query/src/cancellation.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/execution/aggregation.rs` | [Worksheet](../../crates/samueldb-query/src/execution/aggregation.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/execution/distributed.rs` | [Worksheet](../../crates/samueldb-query/src/execution/distributed.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/execution/document_path.rs` | [Worksheet](../../crates/samueldb-query/src/execution/document_path.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/execution/exact_nearest.rs` | [Worksheet](../../crates/samueldb-query/src/execution/exact_nearest.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-query/src/execution/executor.rs` | [Worksheet](../../crates/samueldb-query/src/execution/executor.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-query/src/execution/filter.rs` | [Worksheet](../../crates/samueldb-query/src/execution/filter.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/execution/graph_match.rs` | [Worksheet](../../crates/samueldb-query/src/execution/graph_match.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-query/src/execution/historical.rs` | [Worksheet](../../crates/samueldb-query/src/execution/historical.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-query/src/execution/incremental_view.rs` | [Worksheet](../../crates/samueldb-query/src/execution/incremental_view.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-query/src/execution/join.rs` | [Worksheet](../../crates/samueldb-query/src/execution/join.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-query/src/execution/media_read.rs` | [Worksheet](../../crates/samueldb-query/src/execution/media_read.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-query/src/execution/media_search.rs` | [Worksheet](../../crates/samueldb-query/src/execution/media_search.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-query/src/execution/mod.rs` | [Worksheet](../../crates/samueldb-query/src/execution/mod.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/execution/operator.rs` | [Worksheet](../../crates/samueldb-query/src/execution/operator.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/execution/pipeline.rs` | [Worksheet](../../crates/samueldb-query/src/execution/pipeline.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/execution/policy_barrier.rs` | [Worksheet](../../crates/samueldb-query/src/execution/policy_barrier.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-query/src/execution/recursive.rs` | [Worksheet](../../crates/samueldb-query/src/execution/recursive.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-query/src/execution/sort.rs` | [Worksheet](../../crates/samueldb-query/src/execution/sort.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-query/src/execution/spatial_filter.rs` | [Worksheet](../../crates/samueldb-query/src/execution/spatial_filter.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-query/src/execution/spatial_join.rs` | [Worksheet](../../crates/samueldb-query/src/execution/spatial_join.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-query/src/execution/spill.rs` | [Worksheet](../../crates/samueldb-query/src/execution/spill.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/execution/subscription_filter.rs` | [Worksheet](../../crates/samueldb-query/src/execution/subscription_filter.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-query/src/execution/tensor_slice.rs` | [Worksheet](../../crates/samueldb-query/src/execution/tensor_slice.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-query/src/execution/time_buckets.rs` | [Worksheet](../../crates/samueldb-query/src/execution/time_buckets.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-query/src/explain.rs` | [Worksheet](../../crates/samueldb-query/src/explain.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/expression.rs` | [Worksheet](../../crates/samueldb-query/src/expression.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/federation.rs` | [Worksheet](../../crates/samueldb-query/src/federation.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-query/src/language/document/mod.rs` | [Worksheet](../../crates/samueldb-query/src/language/document/mod.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/language/graph/mod.rs` | [Worksheet](../../crates/samueldb-query/src/language/graph/mod.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/language/mod.rs` | [Worksheet](../../crates/samueldb-query/src/language/mod.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/language/sql/ast.rs` | [Worksheet](../../crates/samueldb-query/src/language/sql/ast.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-query/src/language/sql/lexer.rs` | [Worksheet](../../crates/samueldb-query/src/language/sql/lexer.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-query/src/language/sql/mod.rs` | [Worksheet](../../crates/samueldb-query/src/language/sql/mod.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-query/src/language/sql/parser.rs` | [Worksheet](../../crates/samueldb-query/src/language/sql/parser.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-query/src/language/sql/validation.rs` | [Worksheet](../../crates/samueldb-query/src/language/sql/validation.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-query/src/language/timeseries/mod.rs` | [Worksheet](../../crates/samueldb-query/src/language/timeseries/mod.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/language/vector/mod.rs` | [Worksheet](../../crates/samueldb-query/src/language/vector/mod.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/lib.rs` | [Worksheet](../../crates/samueldb-query/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-query/src/logical_plan.rs` | [Worksheet](../../crates/samueldb-query/src/logical_plan.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/optimizer/cost.rs` | [Worksheet](../../crates/samueldb-query/src/optimizer/cost.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-query/src/optimizer/mod.rs` | [Worksheet](../../crates/samueldb-query/src/optimizer/mod.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-query/src/optimizer/plan_selection.rs` | [Worksheet](../../crates/samueldb-query/src/optimizer/plan_selection.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-query/src/optimizer/rules.rs` | [Worksheet](../../crates/samueldb-query/src/optimizer/rules.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-query/src/optimizer/statistics.rs` | [Worksheet](../../crates/samueldb-query/src/optimizer/statistics.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-query/src/parameter.rs` | [Worksheet](../../crates/samueldb-query/src/parameter.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-query/src/physical_plan.rs` | [Worksheet](../../crates/samueldb-query/src/physical_plan.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-query/src/profile.rs` | [Worksheet](../../crates/samueldb-query/src/profile.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-query/src/reproducibility.rs` | [Worksheet](../../crates/samueldb-query/src/reproducibility.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-query/src/retrieval.rs` | [Worksheet](../../crates/samueldb-query/src/retrieval.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-query/src/statement.rs` | [Worksheet](../../crates/samueldb-query/src/statement.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-query/src/validation.rs` | [Worksheet](../../crates/samueldb-query/src/validation.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-recovery/src/analysis.rs` | [Worksheet](../../crates/samueldb-recovery/src/analysis.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-recovery/src/lib.rs` | [Worksheet](../../crates/samueldb-recovery/src/lib.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-recovery/src/protected_authority.rs` | [Worksheet](../../crates/samueldb-recovery/src/protected_authority.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-recovery/src/recovery_state.rs` | [Worksheet](../../crates/samueldb-recovery/src/recovery_state.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-recovery/src/redo.rs` | [Worksheet](../../crates/samueldb-recovery/src/redo.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-recovery/src/replay.rs` | [Worksheet](../../crates/samueldb-recovery/src/replay.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-recovery/src/scrub.rs` | [Worksheet](../../crates/samueldb-recovery/src/scrub.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-recovery/src/undo.rs` | [Worksheet](../../crates/samueldb-recovery/src/undo.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-recovery/src/validation.rs` | [Worksheet](../../crates/samueldb-recovery/src/validation.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-registry/src/compatibility.rs` | [Worksheet](../../crates/samueldb-registry/src/compatibility.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-registry/src/descriptor.rs` | [Worksheet](../../crates/samueldb-registry/src/descriptor.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-registry/src/discovery.rs` | [Worksheet](../../crates/samueldb-registry/src/discovery.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-registry/src/lib.rs` | [Worksheet](../../crates/samueldb-registry/src/lib.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-registry/src/negotiation.rs` | [Worksheet](../../crates/samueldb-registry/src/negotiation.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-registry/src/provider.rs` | [Worksheet](../../crates/samueldb-registry/src/provider.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-registry/src/registration.rs` | [Worksheet](../../crates/samueldb-registry/src/registration.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-registry/src/registry.rs` | [Worksheet](../../crates/samueldb-registry/src/registry.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-replication/src/acknowledgement.rs` | [Worksheet](../../crates/samueldb-replication/src/acknowledgement.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-replication/src/apply.rs` | [Worksheet](../../crates/samueldb-replication/src/apply.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-replication/src/lag.rs` | [Worksheet](../../crates/samueldb-replication/src/lag.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-replication/src/lib.rs` | [Worksheet](../../crates/samueldb-replication/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-replication/src/repair.rs` | [Worksheet](../../crates/samueldb-replication/src/repair.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-replication/src/replica.rs` | [Worksheet](../../crates/samueldb-replication/src/replica.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-replication/src/stream.rs` | [Worksheet](../../crates/samueldb-replication/src/stream.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-replication/src/verification.rs` | [Worksheet](../../crates/samueldb-replication/src/verification.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-resource/src/accounting.rs` | [Worksheet](../../crates/samueldb-resource/src/accounting.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-resource/src/admission.rs` | [Worksheet](../../crates/samueldb-resource/src/admission.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-resource/src/backpressure.rs` | [Worksheet](../../crates/samueldb-resource/src/backpressure.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-resource/src/budget.rs` | [Worksheet](../../crates/samueldb-resource/src/budget.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-resource/src/estimate.rs` | [Worksheet](../../crates/samueldb-resource/src/estimate.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-resource/src/lib.rs` | [Worksheet](../../crates/samueldb-resource/src/lib.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-resource/src/priority.rs` | [Worksheet](../../crates/samueldb-resource/src/priority.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-resource/src/reservation.rs` | [Worksheet](../../crates/samueldb-resource/src/reservation.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-resource/src/usage.rs` | [Worksheet](../../crates/samueldb-resource/src/usage.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-schema/src/compatibility.rs` | [Worksheet](../../crates/samueldb-schema/src/compatibility.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-schema/src/constraint.rs` | [Worksheet](../../crates/samueldb-schema/src/constraint.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-schema/src/evolution.rs` | [Worksheet](../../crates/samueldb-schema/src/evolution.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-schema/src/field.rs` | [Worksheet](../../crates/samueldb-schema/src/field.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-schema/src/lib.rs` | [Worksheet](../../crates/samueldb-schema/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-schema/src/migration.rs` | [Worksheet](../../crates/samueldb-schema/src/migration.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-schema/src/schema.rs` | [Worksheet](../../crates/samueldb-schema/src/schema.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-schema/src/schema_id.rs` | [Worksheet](../../crates/samueldb-schema/src/schema_id.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-schema/src/schema_version.rs` | [Worksheet](../../crates/samueldb-schema/src/schema_version.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-schema/src/validation.rs` | [Worksheet](../../crates/samueldb-schema/src/validation.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-security/src/audit.rs` | [Worksheet](../../crates/samueldb-security/src/audit.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-security/src/authorization.rs` | [Worksheet](../../crates/samueldb-security/src/authorization.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-security/src/classification.rs` | [Worksheet](../../crates/samueldb-security/src/classification.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-security/src/encryption.rs` | [Worksheet](../../crates/samueldb-security/src/encryption.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-security/src/key_management.rs` | [Worksheet](../../crates/samueldb-security/src/key_management.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-security/src/key_registry.rs` | [Worksheet](../../crates/samueldb-security/src/key_registry.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-security/src/lib.rs` | [Worksheet](../../crates/samueldb-security/src/lib.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-security/src/masking.rs` | [Worksheet](../../crates/samueldb-security/src/masking.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-security/src/permission.rs` | [Worksheet](../../crates/samueldb-security/src/permission.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-security/src/policy.rs` | [Worksheet](../../crates/samueldb-security/src/policy.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-security/src/policy_admin.rs` | [Worksheet](../../crates/samueldb-security/src/policy_admin.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-security/src/policy_expression.rs` | [Worksheet](../../crates/samueldb-security/src/policy_expression.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-security/src/policy_fence.rs` | [Worksheet](../../crates/samueldb-security/src/policy_fence.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-security/src/principal.rs` | [Worksheet](../../crates/samueldb-security/src/principal.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-security/src/privacy.rs` | [Worksheet](../../crates/samueldb-security/src/privacy.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-security/src/retention.rs` | [Worksheet](../../crates/samueldb-security/src/retention.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-security/src/share_grant.rs` | [Worksheet](../../crates/samueldb-security/src/share_grant.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-server/src/admission.rs` | [Worksheet](../../crates/samueldb-server/src/admission.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-server/src/connection.rs` | [Worksheet](../../crates/samueldb-server/src/connection.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-server/src/lib.rs` | [Worksheet](../../crates/samueldb-server/src/lib.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-server/src/listener.rs` | [Worksheet](../../crates/samueldb-server/src/listener.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-server/src/request.rs` | [Worksheet](../../crates/samueldb-server/src/request.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-server/src/server.rs` | [Worksheet](../../crates/samueldb-server/src/server.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-server/src/session.rs` | [Worksheet](../../crates/samueldb-server/src/session.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-server/src/session_manager.rs` | [Worksheet](../../crates/samueldb-server/src/session_manager.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-server/src/shutdown.rs` | [Worksheet](../../crates/samueldb-server/src/shutdown.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-api/src/batch.rs` | [Worksheet](../../crates/samueldb-storage-api/src/batch.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-api/src/capability.rs` | [Worksheet](../../crates/samueldb-storage-api/src/capability.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-api/src/config.rs` | [Worksheet](../../crates/samueldb-storage-api/src/config.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-api/src/engine.rs` | [Worksheet](../../crates/samueldb-storage-api/src/engine.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-storage-api/src/error.rs` | [Worksheet](../../crates/samueldb-storage-api/src/error.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-api/src/instance.rs` | [Worksheet](../../crates/samueldb-storage-api/src/instance.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-api/src/iterator.rs` | [Worksheet](../../crates/samueldb-storage-api/src/iterator.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-api/src/lib.rs` | [Worksheet](../../crates/samueldb-storage-api/src/lib.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-api/src/media_profile.rs` | [Worksheet](../../crates/samueldb-storage-api/src/media_profile.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-api/src/transaction.rs` | [Worksheet](../../crates/samueldb-storage-api/src/transaction.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-btree/src/cursor.rs` | [Worksheet](../../crates/samueldb-storage-btree/src/cursor.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-btree/src/engine.rs` | [Worksheet](../../crates/samueldb-storage-btree/src/engine.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-storage-btree/src/lib.rs` | [Worksheet](../../crates/samueldb-storage-btree/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-btree/src/node.rs` | [Worksheet](../../crates/samueldb-storage-btree/src/node.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-btree/src/page.rs` | [Worksheet](../../crates/samueldb-storage-btree/src/page.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-btree/src/tree.rs` | [Worksheet](../../crates/samueldb-storage-btree/src/tree.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-columnar/src/chunk.rs` | [Worksheet](../../crates/samueldb-storage-columnar/src/chunk.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-columnar/src/column.rs` | [Worksheet](../../crates/samueldb-storage-columnar/src/column.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-columnar/src/encoding.rs` | [Worksheet](../../crates/samueldb-storage-columnar/src/encoding.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-columnar/src/engine.rs` | [Worksheet](../../crates/samueldb-storage-columnar/src/engine.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-columnar/src/lib.rs` | [Worksheet](../../crates/samueldb-storage-columnar/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-columnar/src/segment.rs` | [Worksheet](../../crates/samueldb-storage-columnar/src/segment.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-lsm/src/bloom.rs` | [Worksheet](../../crates/samueldb-storage-lsm/src/bloom.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-lsm/src/compaction.rs` | [Worksheet](../../crates/samueldb-storage-lsm/src/compaction.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-lsm/src/engine.rs` | [Worksheet](../../crates/samueldb-storage-lsm/src/engine.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-lsm/src/lib.rs` | [Worksheet](../../crates/samueldb-storage-lsm/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-lsm/src/manifest.rs` | [Worksheet](../../crates/samueldb-storage-lsm/src/manifest.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-lsm/src/memtable.rs` | [Worksheet](../../crates/samueldb-storage-lsm/src/memtable.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-lsm/src/run.rs` | [Worksheet](../../crates/samueldb-storage-lsm/src/run.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-storage-memory/src/engine.rs` | [Worksheet](../../crates/samueldb-storage-memory/src/engine.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-storage-memory/src/lib.rs` | [Worksheet](../../crates/samueldb-storage-memory/src/lib.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-memory/src/snapshot.rs` | [Worksheet](../../crates/samueldb-storage-memory/src/snapshot.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-memory/src/store.rs` | [Worksheet](../../crates/samueldb-storage-memory/src/store.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-native/src/allocator.rs` | [Worksheet](../../crates/samueldb-storage-native/src/allocator.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-native/src/checksum.rs` | [Worksheet](../../crates/samueldb-storage-native/src/checksum.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-storage-native/src/file.rs` | [Worksheet](../../crates/samueldb-storage-native/src/file.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-storage-native/src/free_space.rs` | [Worksheet](../../crates/samueldb-storage-native/src/free_space.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-storage-native/src/io.rs` | [Worksheet](../../crates/samueldb-storage-native/src/io.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-storage-native/src/lib.rs` | [Worksheet](../../crates/samueldb-storage-native/src/lib.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-native/src/manifest.rs` | [Worksheet](../../crates/samueldb-storage-native/src/manifest.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-storage-native/src/page.rs` | [Worksheet](../../crates/samueldb-storage-native/src/page.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-native/src/page_id.rs` | [Worksheet](../../crates/samueldb-storage-native/src/page_id.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-native/src/protected_frame.rs` | [Worksheet](../../crates/samueldb-storage-native/src/protected_frame.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-storage-native/src/recovery.rs` | [Worksheet](../../crates/samueldb-storage-native/src/recovery.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-storage-native/src/segment.rs` | [Worksheet](../../crates/samueldb-storage-native/src/segment.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-stream/src/checkpoint.rs` | [Worksheet](../../crates/samueldb-stream/src/checkpoint.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-stream/src/delivery.rs` | [Worksheet](../../crates/samueldb-stream/src/delivery.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-stream/src/lib.rs` | [Worksheet](../../crates/samueldb-stream/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-stream/src/publisher.rs` | [Worksheet](../../crates/samueldb-stream/src/publisher.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-stream/src/restart_resume.rs` | [Worksheet](../../crates/samueldb-stream/src/restart_resume.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-stream/src/stream.rs` | [Worksheet](../../crates/samueldb-stream/src/stream.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-stream/src/subscriber.rs` | [Worksheet](../../crates/samueldb-stream/src/subscriber.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-sync/src/change.rs` | [Worksheet](../../crates/samueldb-sync/src/change.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-sync/src/checkpoint.rs` | [Worksheet](../../crates/samueldb-sync/src/checkpoint.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-sync/src/conflict.rs` | [Worksheet](../../crates/samueldb-sync/src/conflict.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-sync/src/lib.rs` | [Worksheet](../../crates/samueldb-sync/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-sync/src/offline.rs` | [Worksheet](../../crates/samueldb-sync/src/offline.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-sync/src/reconciliation.rs` | [Worksheet](../../crates/samueldb-sync/src/reconciliation.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-sync/src/schema_sync.rs` | [Worksheet](../../crates/samueldb-sync/src/schema_sync.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-sync/src/synchronizer.rs` | [Worksheet](../../crates/samueldb-sync/src/synchronizer.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-testkit/src/contract_lint.rs` | [Worksheet](../../crates/samueldb-testkit/src/contract_lint.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-testkit/src/database.rs` | [Worksheet](../../crates/samueldb-testkit/src/database.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-testkit/src/fault_injection.rs` | [Worksheet](../../crates/samueldb-testkit/src/fault_injection.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-testkit/src/fixtures.rs` | [Worksheet](../../crates/samueldb-testkit/src/fixtures.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-testkit/src/lib.rs` | [Worksheet](../../crates/samueldb-testkit/src/lib.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-testkit/src/property.rs` | [Worksheet](../../crates/samueldb-testkit/src/property.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-testkit/src/recovery.rs` | [Worksheet](../../crates/samueldb-testkit/src/recovery.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-testkit/src/safe_rust_gate.rs` | [Worksheet](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-testkit/src/storage.rs` | [Worksheet](../../crates/samueldb-testkit/src/storage.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-testkit/src/transactions.rs` | [Worksheet](../../crates/samueldb-testkit/src/transactions.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-transaction/src/closed_scope.rs` | [Worksheet](../../crates/samueldb-transaction/src/closed_scope.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-transaction/src/commit.rs` | [Worksheet](../../crates/samueldb-transaction/src/commit.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-transaction/src/deadlock.rs` | [Worksheet](../../crates/samueldb-transaction/src/deadlock.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-transaction/src/durability.rs` | [Worksheet](../../crates/samueldb-transaction/src/durability.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-transaction/src/isolation.rs` | [Worksheet](../../crates/samueldb-transaction/src/isolation.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-transaction/src/job_receipts.rs` | [Worksheet](../../crates/samueldb-transaction/src/job_receipts.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-transaction/src/lib.rs` | [Worksheet](../../crates/samueldb-transaction/src/lib.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-transaction/src/manager.rs` | [Worksheet](../../crates/samueldb-transaction/src/manager.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-transaction/src/retry.rs` | [Worksheet](../../crates/samueldb-transaction/src/retry.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-transaction/src/rollback.rs` | [Worksheet](../../crates/samueldb-transaction/src/rollback.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-transaction/src/savepoint.rs` | [Worksheet](../../crates/samueldb-transaction/src/savepoint.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-transaction/src/state.rs` | [Worksheet](../../crates/samueldb-transaction/src/state.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-transaction/src/transaction.rs` | [Worksheet](../../crates/samueldb-transaction/src/transaction.contract.md#implementation-evidence-packet-r135) |
| `crates/samueldb-transaction/src/transaction_id.rs` | [Worksheet](../../crates/samueldb-transaction/src/transaction_id.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-types/src/array.rs` | [Worksheet](../../crates/samueldb-types/src/array.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-types/src/composite.rs` | [Worksheet](../../crates/samueldb-types/src/composite.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-types/src/extension.rs` | [Worksheet](../../crates/samueldb-types/src/extension.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-types/src/lib.rs` | [Worksheet](../../crates/samueldb-types/src/lib.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-types/src/map.rs` | [Worksheet](../../crates/samueldb-types/src/map.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-types/src/optional.rs` | [Worksheet](../../crates/samueldb-types/src/optional.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-types/src/record.rs` | [Worksheet](../../crates/samueldb-types/src/record.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-types/src/reference.rs` | [Worksheet](../../crates/samueldb-types/src/reference.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-types/src/scalar.rs` | [Worksheet](../../crates/samueldb-types/src/scalar.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-types/src/temporal_context.rs` | [Worksheet](../../crates/samueldb-types/src/temporal_context.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-types/src/type_descriptor.rs` | [Worksheet](../../crates/samueldb-types/src/type_descriptor.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-types/src/type_id.rs` | [Worksheet](../../crates/samueldb-types/src/type_id.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-types/src/type_version.rs` | [Worksheet](../../crates/samueldb-types/src/type_version.contract.md#implementation-evidence-packet-r134) |
| `crates/samueldb-types/src/validation.rs` | [Worksheet](../../crates/samueldb-types/src/validation.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-types/src/value.rs` | [Worksheet](../../crates/samueldb-types/src/value.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-wal/src/archive.rs` | [Worksheet](../../crates/samueldb-wal/src/archive.contract.md#implementation-evidence-packet-r132) |
| `crates/samueldb-wal/src/flush.rs` | [Worksheet](../../crates/samueldb-wal/src/flush.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-wal/src/lib.rs` | [Worksheet](../../crates/samueldb-wal/src/lib.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-wal/src/log.rs` | [Worksheet](../../crates/samueldb-wal/src/log.contract.md#implementation-evidence-packet-r133) |
| `crates/samueldb-wal/src/reader.rs` | [Worksheet](../../crates/samueldb-wal/src/reader.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-wal/src/record.rs` | [Worksheet](../../crates/samueldb-wal/src/record.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-wal/src/sequence.rs` | [Worksheet](../../crates/samueldb-wal/src/sequence.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-wal/src/validation.rs` | [Worksheet](../../crates/samueldb-wal/src/validation.contract.md#implementation-evidence-packet-r131) |
| `crates/samueldb-wal/src/writer.rs` | [Worksheet](../../crates/samueldb-wal/src/writer.contract.md#implementation-evidence-packet-r131) |
| `examples/arbitrary_precision/src/main.rs` | [Worksheet](../../examples/arbitrary_precision/src/main.contract.md#implementation-evidence-packet-r133) |
| `examples/backup_restore/src/main.rs` | [Worksheet](../../examples/backup_restore/src/main.contract.md#implementation-evidence-packet-r134) |
| `examples/distributed/src/main.rs` | [Worksheet](../../examples/distributed/src/main.contract.md#implementation-evidence-packet-r134) |
| `examples/document/src/main.rs` | [Worksheet](../../examples/document/src/main.contract.md#implementation-evidence-packet-r133) |
| `examples/embedded/src/main.rs` | [Worksheet](../../examples/embedded/src/main.contract.md#implementation-evidence-packet-r131) |
| `examples/graph/src/main.rs` | [Worksheet](../../examples/graph/src/main.contract.md#implementation-evidence-packet-r133) |
| `examples/relational/src/main.rs` | [Worksheet](../../examples/relational/src/main.contract.md#implementation-evidence-packet-r131) |
| `examples/transactions/src/main.rs` | [Worksheet](../../examples/transactions/src/main.contract.md#implementation-evidence-packet-r133) |
| `examples/vector/src/main.rs` | [Worksheet](../../examples/vector/src/main.contract.md#implementation-evidence-packet-r134) |
| `fuzz/fuzz_targets/encoding_decode.rs` | [Worksheet](../../fuzz/fuzz_targets/encoding_decode.contract.md#implementation-evidence-packet-r131) |
| `fuzz/fuzz_targets/numeric_parse.rs` | [Worksheet](../../fuzz/fuzz_targets/numeric_parse.contract.md#implementation-evidence-packet-r133) |
| `fuzz/fuzz_targets/protocol_decode.rs` | [Worksheet](../../fuzz/fuzz_targets/protocol_decode.contract.md#implementation-evidence-packet-r132) |
| `fuzz/fuzz_targets/query_parse.rs` | [Worksheet](../../fuzz/fuzz_targets/query_parse.contract.md#implementation-evidence-packet-r132) |
| `fuzz/fuzz_targets/schema_parse.rs` | [Worksheet](../../fuzz/fuzz_targets/schema_parse.contract.md#implementation-evidence-packet-r132) |
| `fuzz/fuzz_targets/wal_replay.rs` | [Worksheet](../../fuzz/fuzz_targets/wal_replay.contract.md#implementation-evidence-packet-r132) |
| `sdks/rust/src/lib.rs` | [Worksheet](../../sdks/rust/src/lib.contract.md#implementation-evidence-packet-r131) |
| `tests/compatibility/driver_protocol.rs` | [Worksheet](../../tests/compatibility/driver_protocol.contract.md#implementation-evidence-packet-r133) |
| `tests/compatibility/extension_versions.rs` | [Worksheet](../../tests/compatibility/extension_versions.contract.md#implementation-evidence-packet-r132) |
| `tests/compatibility/opaque_outcome_adapters.rs` | [Worksheet](../../tests/compatibility/opaque_outcome_adapters.contract.md#implementation-evidence-packet-r132) |
| `tests/compatibility/protected_bootstrap_metadata.rs` | [Worksheet](../../tests/compatibility/protected_bootstrap_metadata.contract.md#implementation-evidence-packet-r132) |
| `tests/compatibility/schema_versions.rs` | [Worksheet](../../tests/compatibility/schema_versions.contract.md#implementation-evidence-packet-r133) |
| `tests/compatibility/storage_formats.rs` | [Worksheet](../../tests/compatibility/storage_formats.contract.md#implementation-evidence-packet-r132) |
| `tests/compatibility/w1_scoped_sessions.rs` | [Worksheet](../../tests/compatibility/w1_scoped_sessions.contract.md#implementation-evidence-packet-r131) |
| `tests/fault/distributed_prepared_recovery.rs` | [Worksheet](../../tests/fault/distributed_prepared_recovery.contract.md#implementation-evidence-packet-r133) |
| `tests/fault/live_authorization.rs` | [Worksheet](../../tests/fault/live_authorization.contract.md#implementation-evidence-packet-r133) |
| `tests/fault/network_partition.rs` | [Worksheet](../../tests/fault/network_partition.contract.md#implementation-evidence-packet-r132) |
| `tests/fault/offline_grant_expiry.rs` | [Worksheet](../../tests/fault/offline_grant_expiry.contract.md#implementation-evidence-packet-r133) |
| `tests/fault/offline_reconnect_disposition.rs` | [Worksheet](../../tests/fault/offline_reconnect_disposition.contract.md#implementation-evidence-packet-r132) |
| `tests/fault/online_index_cutover.rs` | [Worksheet](../../tests/fault/online_index_cutover.contract.md#implementation-evidence-packet-r132) |
| `tests/fault/process_crash.rs` | [Worksheet](../../tests/fault/process_crash.contract.md#implementation-evidence-packet-r131) |
| `tests/fault/protected_storage.rs` | [Worksheet](../../tests/fault/protected_storage.contract.md#implementation-evidence-packet-r133) |
| `tests/fault/replica_failure.rs` | [Worksheet](../../tests/fault/replica_failure.contract.md#implementation-evidence-packet-r132) |
| `tests/fault/serializable_predicate_fences.rs` | [Worksheet](../../tests/fault/serializable_predicate_fences.contract.md#implementation-evidence-packet-r133) |
| `tests/fault/storage_failure.rs` | [Worksheet](../../tests/fault/storage_failure.contract.md#implementation-evidence-packet-r132) |
| `tests/integration/adaptive_shadow_and_rollback.rs` | [Worksheet](../../tests/integration/adaptive_shadow_and_rollback.contract.md#implementation-evidence-packet-r133) |
| `tests/integration/advanced_feature_contracts.rs` | [Worksheet](../../tests/integration/advanced_feature_contracts.contract.md#implementation-evidence-packet-r133) |
| `tests/integration/archive_format_parity.rs` | [Worksheet](../../tests/integration/archive_format_parity.contract.md#implementation-evidence-packet-r133) |
| `tests/integration/backup_restore.rs` | [Worksheet](../../tests/integration/backup_restore.contract.md#implementation-evidence-packet-r131) |
| `tests/integration/composition_profiles.rs` | [Worksheet](../../tests/integration/composition_profiles.contract.md#implementation-evidence-packet-r133) |
| `tests/integration/crash_recovery.rs` | [Worksheet](../../tests/integration/crash_recovery.contract.md#implementation-evidence-packet-r133) |
| `tests/integration/database_lifecycle.rs` | [Worksheet](../../tests/integration/database_lifecycle.contract.md#implementation-evidence-packet-r131) |
| `tests/integration/distributed_consistency.rs` | [Worksheet](../../tests/integration/distributed_consistency.contract.md#implementation-evidence-packet-r131) |
| `tests/integration/distributed_faults.rs` | [Worksheet](../../tests/integration/distributed_faults.contract.md#implementation-evidence-packet-r132) |
| `tests/integration/document_graph_authority.rs` | [Worksheet](../../tests/integration/document_graph_authority.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/exact_intervals_and_units.rs` | [Worksheet](../../tests/integration/exact_intervals_and_units.contract.md#implementation-evidence-packet-r133) |
| `tests/integration/exact_units_and_comparison.rs` | [Worksheet](../../tests/integration/exact_units_and_comparison.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/external_read_language_profiles.rs` | [Worksheet](../../tests/integration/external_read_language_profiles.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/federation.rs` | [Worksheet](../../tests/integration/federation.contract.md#implementation-evidence-packet-r133) |
| `tests/integration/forecast_explain_rebuild.rs` | [Worksheet](../../tests/integration/forecast_explain_rebuild.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/frontier_and_membership.rs` | [Worksheet](../../tests/integration/frontier_and_membership.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/governance_authority.rs` | [Worksheet](../../tests/integration/governance_authority.contract.md#implementation-evidence-packet-r133) |
| `tests/integration/hardware_recovery.rs` | [Worksheet](../../tests/integration/hardware_recovery.contract.md#implementation-evidence-packet-r132) |
| `tests/integration/idempotency_and_delivery_receipts.rs` | [Worksheet](../../tests/integration/idempotency_and_delivery_receipts.contract.md#implementation-evidence-packet-r133) |
| `tests/integration/isolation.rs` | [Worksheet](../../tests/integration/isolation.contract.md#implementation-evidence-packet-r131) |
| `tests/integration/kv_cas_and_pinned_range.rs` | [Worksheet](../../tests/integration/kv_cas_and_pinned_range.contract.md#implementation-evidence-packet-r133) |
| `tests/integration/media_extraction.rs` | [Worksheet](../../tests/integration/media_extraction.contract.md#implementation-evidence-packet-r132) |
| `tests/integration/media_search.rs` | [Worksheet](../../tests/integration/media_search.contract.md#implementation-evidence-packet-r132) |
| `tests/integration/model_interoperability.rs` | [Worksheet](../../tests/integration/model_interoperability.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/multimodal_assets.rs` | [Worksheet](../../tests/integration/multimodal_assets.contract.md#implementation-evidence-packet-r132) |
| `tests/integration/multimodal_qualification.rs` | [Worksheet](../../tests/integration/multimodal_qualification.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/numeric_extended_profiles.rs` | [Worksheet](../../tests/integration/numeric_extended_profiles.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/numeric_roundtrip.rs` | [Worksheet](../../tests/integration/numeric_roundtrip.contract.md#implementation-evidence-packet-r131) |
| `tests/integration/offline_scope_and_merge.rs` | [Worksheet](../../tests/integration/offline_scope_and_merge.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/operational_interfaces.rs` | [Worksheet](../../tests/integration/operational_interfaces.contract.md#implementation-evidence-packet-r133) |
| `tests/integration/outbox_interchange_and_federation.rs` | [Worksheet](../../tests/integration/outbox_interchange_and_federation.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/physical_adaptation.rs` | [Worksheet](../../tests/integration/physical_adaptation.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/policy_extension_profiles.rs` | [Worksheet](../../tests/integration/policy_extension_profiles.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/portability.rs` | [Worksheet](../../tests/integration/portability.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/portable_functions.rs` | [Worksheet](../../tests/integration/portable_functions.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/protected_media_and_replica_evidence.rs` | [Worksheet](../../tests/integration/protected_media_and_replica_evidence.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/repartitioning_maintenance_and_signals.rs` | [Worksheet](../../tests/integration/repartitioning_maintenance_and_signals.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/resource_isolation.rs` | [Worksheet](../../tests/integration/resource_isolation.contract.md#implementation-evidence-packet-r131) |
| `tests/integration/rounded_symbolic_and_ad.rs` | [Worksheet](../../tests/integration/rounded_symbolic_and_ad.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/scientific_descriptors.rs` | [Worksheet](../../tests/integration/scientific_descriptors.contract.md#implementation-evidence-packet-r132) |
| `tests/integration/sdk_compatibility.rs` | [Worksheet](../../tests/integration/sdk_compatibility.contract.md#implementation-evidence-packet-r132) |
| `tests/integration/sdl_bounded_procedure.rs` | [Worksheet](../../tests/integration/sdl_bounded_procedure.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/sdl_conformance.rs` | [Worksheet](../../tests/integration/sdl_conformance.contract.md#implementation-evidence-packet-r131) |
| `tests/integration/sdl_editor_and_migration_profiles.rs` | [Worksheet](../../tests/integration/sdl_editor_and_migration_profiles.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/security_isolation.rs` | [Worksheet](../../tests/integration/security_isolation.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/sparse_views_and_ocr_exports.rs` | [Worksheet](../../tests/integration/sparse_views_and_ocr_exports.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/storage_reorganization_and_repair.rs` | [Worksheet](../../tests/integration/storage_reorganization_and_repair.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/subscription_restart.rs` | [Worksheet](../../tests/integration/subscription_restart.contract.md#implementation-evidence-packet-r132) |
| `tests/integration/temporal_and_spatial_profiles.rs` | [Worksheet](../../tests/integration/temporal_and_spatial_profiles.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/transaction_atomicity.rs` | [Worksheet](../../tests/integration/transaction_atomicity.contract.md#implementation-evidence-packet-r131) |
| `tests/integration/transaction_boundaries.rs` | [Worksheet](../../tests/integration/transaction_boundaries.contract.md#implementation-evidence-packet-r134) |
| `tests/integration/typed_document_patch.rs` | [Worksheet](../../tests/integration/typed_document_patch.contract.md#implementation-evidence-packet-r132) |
| `tests/integration/typed_language_effects.rs` | [Worksheet](../../tests/integration/typed_language_effects.contract.md#implementation-evidence-packet-r134) |
| `tests/security/authorization.rs` | [Worksheet](../../tests/security/authorization.contract.md#implementation-evidence-packet-r134) |
| `tests/security/defensive_assurance.rs` | [Worksheet](../../tests/security/defensive_assurance.contract.md#implementation-evidence-packet-r133) |
| `tests/security/malformed_inputs.rs` | [Worksheet](../../tests/security/malformed_inputs.contract.md#implementation-evidence-packet-r134) |
| `tests/security/tenant_isolation.rs` | [Worksheet](../../tests/security/tenant_isolation.contract.md#implementation-evidence-packet-r134) |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L19: literal candidate | Review context |
| Ownership | L13: literal candidate | Review context |
| Does not own | L14: literal candidate | Review context |
| Requirements | L15: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L19: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L75: Migration and portable transitions (10) | Review section |
| Behaviour | L14: literal candidate | Review context |
| Integration | L13: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L46: Core identity, façade and resources (8) | Review section |
| Security | L102: Operator and policy surfaces (8) | Review section |
| Errors | L14: literal candidate | Review context |
| Recovery | L14: literal candidate | Review context |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L88: Transaction and version maintenance (11) | Review section |
| Observability | L1: SamuelDB · Complete implementation evidence index | Review section |
| Testing | L1: SamuelDB · Complete implementation evidence index | Review section |
| Acceptance criteria | L1: SamuelDB · Complete implementation evidence index | Review section |
| Traceability | L1: SamuelDB · Complete implementation evidence index | Review section |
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


## Revision 166 — Architecture and owner boundary reconciliation

Documentary clarification only; no new target, dependency, format or qualification. Extend the reviewer reading order with exact distinct current records for G1-V, D1C-ID1, and archive-id1; keep later protected/optional profiles held. Every worksheet remains navigation until the reviewer joins exact selected cell, source/fixture identity, independent expectation and actual observation. Reject a prior same-label row if profile, target, physical provider or authorized cut differs. Preserve original 669-path inventory as historical scope, not current runtime certification.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [88-g1v-acceptance-and-release-order.md](88-g1v-acceptance-and-release-order.md) · [75-d1c-implementation-gates.md](75-d1c-implementation-gates.md) · [95-d1c-h1-exact-target-restore.md](95-d1c-h1-exact-target-restore.md) · [92-d1c-provider-qualification-dossier.md](92-d1c-provider-qualification-dossier.md).

**REQ-7712FD33CB39E2CC6D29-R166-01.** MUST distinguish historical evidence worksheet coverage and current exact-cell accepted evidence.

**TEST-7712FD33CB39E2CC6D29-R166-01 (NotRun; verifies REQ-7712FD33CB39E2CC6D29-R166-01).** Proposed NotRun: attach an R135 worksheet and a later same-name archive observation with a conflicting expected cut; no current accepted entry or readiness claim.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
