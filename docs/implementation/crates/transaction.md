---
document_id: "SDB-DOC-182E6F0387B8C56D77DA"
title: "Implementation contract: samueldb-transaction"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 150
status: "draft"
implementation_status: "not-assessed"
component: "transaction"
contract_level: 2
design_path: "docs/implementation/crates/transaction.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["wal","mvcc","catalog","schema","model","security","storage-api","index-api","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-182E6F0387B8C56D77DA-R150-01","REQ-182E6F0387B8C56D77DA-R150-02"]
test_ids: ["TEST-182E6F0387B8C56D77DA-EFF5EF978D","TEST-182E6F0387B8C56D77DA-R150-01","TEST-182E6F0387B8C56D77DA-R150-02"]
referenced_requirement_ids: ["F04","F12","F13","F14","F16","F33","F34"]
prior_document_sha256: "877b4a9eb6cbea26f8576803922c6cc4ec5c03cb4180200b3c026b889de4210e"
source_revision: "Rev145"
coverage_status: "R150 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6fac852d8350f40ee3eee5924d1d18c6908c0ee4bd34c0d9d60c3970ae2ae699"
paired_requirement_tests: [{"requirement":"REQ-182E6F0387B8C56D77DA-R150-01","test":"TEST-182E6F0387B8C56D77DA-R150-01","status":"NotRun"},{"requirement":"REQ-182E6F0387B8C56D77DA-R150-02","test":"TEST-182E6F0387B8C56D77DA-R150-02","status":"NotRun"}]
---

# Implementation contract: samueldb-transaction

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** Transaction,CommitCoordinator,CommitReceipt,OutcomeLookup.
**Behavior:** Validate scopes and dependencies under serialized decision; attribute WAL marker and publish exact one outcome/frontier.
**Allowed direct internal dependencies:** [wal](wal.md), [mvcc](mvcc.md), [catalog](catalog.md), [schema](schema.md), [model](model.md), [security](security.md), [storage-api](storage-api.md), [index-api](index-api.md), [core](core.md), [resource](resource.md), [error](error.md).
**Feature work:** [F04](../FEATURE-REGISTER.md#f04), [F12](../FEATURE-REGISTER.md#f12), [F13](../FEATURE-REGISTER.md#f13), [F14](../FEATURE-REGISTER.md#f14), [F16](../FEATURE-REGISTER.md#f16), [F33](../FEATURE-REGISTER.md#f33), [F34](../FEATURE-REGISTER.md#f34).
**Authority contracts:** [02-core-api-identities](../02-core-api-identities.md), [04-wal-and-local-commit](../04-wal-and-local-commit.md).

## Acceptance and failure handling
Write skew, phantom, uncertain barrier and expiry fence; no commit claim manufactured by retries.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-transaction/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-transaction/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-transaction/src/transaction.rs` | **transaction:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-transaction/src/transaction_id.rs` | **transaction id:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-transaction/src/state.rs` | Typed transaction phase + checked event -> allowed next phase; reject transitions out of durable commit to abort. | Recording uncertain path routes to recovery, not continued admission. |
| `crates/samueldb-transaction/src/manager.rs` | **manager:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-transaction/src/isolation.rs` | Read dependency set + published change frontier -> exact validation or SerializationError. | Empty predicates still conflict when a new matching row appears; write skew rejected. |
| `crates/samueldb-transaction/src/commit.rs` | Validated staging and expected epochs -> WAL decision/barrier + authorized frontier receipt. | Cut after sync/before publication gives committed replay, never reapply business action. |
| `crates/samueldb-transaction/src/rollback.rs` | **rollback:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-transaction/src/savepoint.rs` | Transaction staged frontier -> savepoint; rollback discards staged suffix and conservatively retains reads. | Parent abort leaves child invisible and no audit side-effect outside parent. |
| `crates/samueldb-transaction/src/deadlock.rs` | **deadlock:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-transaction/src/retry.rs` | Authorized operation scope, generation and digest -> original receipt/status or typed mismatch/refusal. | Retired window refuses new execution; reused key different digest conflicts. |
| `crates/samueldb-transaction/src/durability.rs` | **durability:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L7: literal candidate | Review context |
| Data model | L8: literal candidate | Review context |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L8: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | L7: literal candidate | Review context |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-182E6F0387B8C56D77DA-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Owns admitted logical transaction collection and serialized decision coordination; consumes current scoped evidence from core/resource/schema/model/catalog/security and MVCC; routes through qualified storage API/WAL/index policy as applicable. No second provider/recovery authority.

Controlling and related design paths: [85-g1v-embedded-api-and-snapshots.md](../85-g1v-embedded-api-and-snapshots.md) · [72-d1c-transaction-execution.md](../72-d1c-transaction-execution.md) · [56-terminal-outcome-and-wal-decision-format.md](../56-terminal-outcome-and-wal-decision-format.md) · [403-r062-native-concurrent-writer-profile.md](../403-r062-native-concurrent-writer-profile.md) · [transaction.contract.md](../../../crates/samueldb-transaction/src/transaction.contract.md) · [manager.contract.md](../../../crates/samueldb-transaction/src/manager.contract.md) · [commit.contract.md](../../../crates/samueldb-transaction/src/commit.contract.md) · [state.contract.md](../../../crates/samueldb-transaction/src/state.contract.md) · [isolation.contract.md](../../../crates/samueldb-transaction/src/isolation.contract.md) · [retry.contract.md](../../../crates/samueldb-transaction/src/retry.contract.md).

### Normative behaviour and paired verification

**REQ-182E6F0387B8C56D77DA-R150-01.** MUST baseline G1-V explicitly volatile one writer; validate frozen nonempty private stage, expected current authority, pre-reserved coherent root; one publication together with frontier/catalog and known volatile outcome. D1C separately qualified one-writer durable profile proves exact terminal/barrier before publication and preserves unresolved fence; no speculative abort or replay-as-fresh.

**TEST-182E6F0387B8C56D77DA-R150-01 (NotRun; verifies REQ-182E6F0387B8C56D77DA-R150-01).** Integrated G1-V LV2–LV5: create-only commit (frontier/catalog 1/1), row-only commit (2/1), old pin unchanged; mixed/invalid/empty stage refuses. Cancel before switch leaves old cut, after switch returns known volatile success. Separate D1C barrier ambiguity yields unresolved/fenced and recovery applies matching exact original effects once.

**REQ-182E6F0387B8C56D77DA-R150-02.** MUST keep transaction identity, original durable operation kind/window/digest, scoped lookup and role cleanup distinct. Optional LOCAL-OCC1 private writers require one validated decision lane and complete read/journal witnesses; SAVE-RES1, LOCK-VICTIM1, job receipts stay individually qualified; no baseline fallback or new direct dependency beyond named ceiling.

**TEST-182E6F0387B8C56D77DA-R150-02 (NotRun; verifies REQ-182E6F0387B8C56D77DA-R150-02).** Optional A LIMIT scan with predicate [20,30), B inserts 24 before A decision: A refused; missing journal refuses before marker. Savepoint and lock victim paths independently test survivor witness/stale graph, job hole stops at unresolved expected unit. Repeat baseline request for unsupported optional operation -> no effect or grant. Durable exact same-key replay retrieves original only under proof.

### Applicability and open decisions

Allowed direct dependencies remain wal/mvcc/catalog/schema/model/security/storage-api/index-api/core/resource/error; state, receipt and publication semantics remain profile scoped. No persistence claim from provider bytes alone, no app hardcoding.

**Open before D4:** Full exact Rust interface and all implementation/qualification, crash, concurrency and independent history acceptance remain NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
