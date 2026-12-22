---
document_id: "SDB-DOC-171BCE56850D24CA0154"
title: "Implementation contract: samueldb-storage-api"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "storage-api"
contract_level: 2
design_path: "docs/implementation/crates/storage-api.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["core","encoding","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-171BCE56850D24CA0154-R150-01","REQ-171BCE56850D24CA0154-R150-02","REQ-171BCE56850D24CA0154-R166-01"]
test_ids: ["TEST-171BCE56850D24CA0154-EFF5EF978D","TEST-171BCE56850D24CA0154-R150-01","TEST-171BCE56850D24CA0154-R150-02","TEST-171BCE56850D24CA0154-R166-01"]
referenced_requirement_ids: ["F03","F09","F49","F50"]
prior_document_sha256: "1014c4a671b969318aeee7b3efe94228ea28fd601e737887ea3798349ef351fa"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "608af7c359d04d9a603696882af75879c668e64dc4a49575652be9e0ed97a2a1"
paired_requirement_tests: [{"requirement":"REQ-171BCE56850D24CA0154-R150-01","test":"TEST-171BCE56850D24CA0154-R150-01","status":"NotRun"},{"requirement":"REQ-171BCE56850D24CA0154-R150-02","test":"TEST-171BCE56850D24CA0154-R150-02","status":"NotRun"},{"requirement":"REQ-171BCE56850D24CA0154-R166-01","test":"TEST-171BCE56850D24CA0154-R166-01","status":"NotRun"}]
---

# Implementation contract: samueldb-storage-api

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** StorePort,WriterFence,ReadRange,StagedObject,ProviderBarrier.
**Behavior:** Specify positioned read/stage/sync/publish/retire with exact capability reports; no commit authority.
**Allowed direct internal dependencies:** [core](core.md), [encoding](encoding.md), [resource](resource.md), [error](error.md).
**Feature work:** [F03](../FEATURE-REGISTER.md#f03), [F09](../FEATURE-REGISTER.md#f09), [F49](../FEATURE-REGISTER.md#f49), [F50](../FEATURE-REGISTER.md#f50).
**Authority contracts:** [03-native-storage-protocol](../03-native-storage-protocol.md), [14-storage-provider-qualification](../14-storage-provider-qualification.md).

## Acceptance and failure handling
Providers share invalid generation, durability mismatch, short read and budget fixtures.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-storage-api/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-storage-api/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-storage-api/src/engine.rs` | **engine:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-storage-api/src/instance.rs` | **instance:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-storage-api/src/transaction.rs` | **transaction:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-storage-api/src/batch.rs` | **batch:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-storage-api/src/iterator.rs` | **iterator:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-storage-api/src/capability.rs` | **capability:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-storage-api/src/config.rs` | **config:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-storage-api/src/error.rs` | **error:** Map owner-specific faults to stable structured error phases and scoped evidence. Preserve retry/unknown distinction. | Inject invalid input and unavailable peer/provider; verify no secret or silent success. |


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
| Dependencies | L8: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L1: Implementation contract: samueldb-storage-api | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L13: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L1: Implementation contract: samueldb-storage-api | Review section |
| Serialization | L8: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L10: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-171BCE56850D24CA0154-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Storage API defines consumer-independent contract over qualified physical providers: positioned read, private stage, sync, publication and retirement evidence with exact role/capability, identity, root, scoped WriterFence and resource grants. Core/composition negotiate active roles, provider performs physical work, MVCC/transaction owner authorizes logical committed visibility and receipt. No concrete backend dependency belongs here.

Controlling and related design paths: [14-storage-provider-qualification.md](../14-storage-provider-qualification.md) · [85-g1v-embedded-api-and-snapshots.md](../85-g1v-embedded-api-and-snapshots.md) · [89-d1c-safe-provider-and-fencing.md](../89-d1c-safe-provider-and-fencing.md) · [351-r052-native-physical-evidence.md](../351-r052-native-physical-evidence.md) · [327-r048-workspace-activation-and-authority.md](../327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../../crates/samueldb-storage-api/Cargo.toml.contract.md) · [engine.contract.md](../../../crates/samueldb-storage-api/src/engine.contract.md) · [capability.contract.md](../../../crates/samueldb-storage-api/src/capability.contract.md) · [media_profile.contract.md](../../../crates/samueldb-storage-api/src/media_profile.contract.md) · [transaction.contract.md](../../../crates/samueldb-storage-api/src/transaction.contract.md) · [instance.contract.md](../../../crates/samueldb-storage-api/src/instance.contract.md) · [iterator.contract.md](../../../crates/samueldb-storage-api/src/iterator.contract.md) · [batch.contract.md](../../../crates/samueldb-storage-api/src/batch.contract.md) · [error.contract.md](../../../crates/samueldb-storage-api/src/error.contract.md) · [config.contract.md](../../../crates/samueldb-storage-api/src/config.contract.md) · [lib.contract.md](../../../crates/samueldb-storage-api/src/lib.contract.md).

### Normative behaviour and paired verification

**REQ-171BCE56850D24CA0154-R150-01.** MUST qualify exact required scope/provider generation, operation semantics and immutable root/read or current writer lease before any effects; volatile and durable classes remain explicit and disjoint. Exact reads never return truncated completion or silently substitute another root; current role must not be inferred from warm readback, locator, checksum or metadata flag.

**TEST-171BCE56850D24CA0154-R150-01 (NotRun; verifies REQ-171BCE56850D24CA0154-R150-01).** Compare three synthetic profiles: G1-V explicit volatile open passes admission only, durability-required on same memory provider refuses before handle or disk/quota effect; separately admitted read-only native route cannot supply writer. Inject 7/8 short read and concurrent newer root with full member: noncompletion, no substitution. Capture exact granted pin and owner counters, not merely success flag.

**REQ-171BCE56850D24CA0154-R150-02.** MUST keep physical staging, exact barrier and publication evidence as separate authority classes, all scoped to exact member/predecessor/fence and release ownership. G1-V owner switches coherent root once after admission; native required barrier must prove exact file and namespace ordering and unresolved terminal submission remains unresolved under original owner. No provider receipt or new attempt from ambiguous local state.

**TEST-171BCE56850D24CA0154-R150-02 (NotRun; verifies REQ-171BCE56850D24CA0154-R150-02).** Begin qualified synthetic G1-V writer and old reader; private stage remains invisible, validated owner publishes new coherent root only once; old reader still sees retained old root and holds its grant. For separately qualified D1C write fixture stage succeeds but parent-directory barrier missing and old fence proof supplied: no durable completion, preserve original outcome resolution where submission possible. No automatic volatile downgrade.

### Applicability and open decisions

Storage API consumes core, encoding, resource, error; no implementation reversal to providers, platform or transaction. G1-V volatile subset excludes disk, WAL and historical receipts. D1/D1C/other storage provider profiles each require named physical qualification and separate runtime conformance. No host/format extension activated.

**Open before D4:** Exact reviewed StorePort signatures and evidence sealing, profile-specific capability registry, stage/refcount/drain synchronization and concrete dependency closure remain unresolved until actual source/fixtures; D4 not certified.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 166 — Architecture and owner boundary reconciliation

Reconciliation only. Preserve existing identifiers, the MSDS schema, selected profiles, source boundaries, proven facts and graph. No design grade, artifact publication, format assignment or runtime qualification follows.

Controlling design references: [63-g2-durable-format-profile.md](../63-g2-durable-format-profile.md) · [89-d1c-safe-provider-and-fencing.md](../89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../90-d1c-genesis-rotation-and-ack.md).

**REQ-171BCE56850D24CA0154-R166-01.** Storage API MUST carry typed physical evidence and exact request/instance/fence custody without inferring terminal transaction outcome. Captured format and detected platform support are not provider qualification or runtime selection.

**TEST-171BCE56850D24CA0154-R166-01 (NotRun; verifies REQ-171BCE56850D24CA0154-R166-01).** NotRun: Return a matching content receipt with no directory proof after possible namespace change; port preserves original unknown and never reports Ready.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
