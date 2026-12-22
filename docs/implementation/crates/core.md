---
document_id: "SDB-DOC-012A970124B3509DD427"
title: "Implementation contract: samueldb-core"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 156
status: "draft"
implementation_status: "not-assessed"
component: "core"
contract_level: 2
design_path: "docs/implementation/crates/core.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["error","resource","registry"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-012A970124B3509DD427-R149-01","REQ-012A970124B3509DD427-R149-02","REQ-012A970124B3509DD427-R156-01"]
test_ids: ["TEST-012A970124B3509DD427-EFF5EF978D","TEST-012A970124B3509DD427-R149-01","TEST-012A970124B3509DD427-R149-02","TEST-012A970124B3509DD427-R156-01"]
referenced_requirement_ids: ["F01","F04","F20"]
prior_document_sha256: "2c717984aaa3c8c5211ee44e27c769cb48605c1ff01f0c5dd09436c0a570922a"
source_revision: "Rev145"
coverage_status: "R156 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6724c36c1706046f60b1ab0d4dc6564110d1cffb182e06cbe355e93d24695c83"
paired_requirement_tests: [{"requirement":"REQ-012A970124B3509DD427-R149-01","test":"TEST-012A970124B3509DD427-R149-01","status":"NotRun"},{"requirement":"REQ-012A970124B3509DD427-R149-02","test":"TEST-012A970124B3509DD427-R149-02","status":"NotRun"},{"requirement":"REQ-012A970124B3509DD427-R156-01","test":"TEST-012A970124B3509DD427-R156-01","status":"NotRun"}]
---

# Implementation contract: samueldb-core

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** DatabaseId,SnapshotId,OpenContext,EnginePort,DatabaseHandle.
**Behavior:** Constrain identity, scope and lifecycle. Compose through injected EnginePort; core must not depend on transaction/storage implementation.
**Allowed direct internal dependencies:** [error](error.md), [resource](resource.md), [registry](registry.md).
**Feature work:** [F01](../FEATURE-REGISTER.md#f01), [F04](../FEATURE-REGISTER.md#f04), [F20](../FEATURE-REGISTER.md#f20).
**Authority contracts:** [02-core-api-identities](../02-core-api-identities.md).

## Acceptance and failure handling
Attempt cross-store handle, fail required capability, and drain uncertain decision before switch.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-core/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-core/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-core/src/database.rs` | OpenContext, EnginePort and profile -> scoped DatabaseHandle; verify required capabilities before any new write authority. | Open wrong identity, unsupported durability and existing locked writer. |
| `crates/samueldb-core/src/database_builder.rs` | Caller selections and host limits -> validated typed OpenContext; normalize/validate only, no I/O or global registry changes. | Duplicate config and mismatched mandatory capability. |
| `crates/samueldb-core/src/database_descriptor.rs` | **database descriptor:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-core/src/database_id.rs` | **database id:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-core/src/context.rs` | **context:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-core/src/version.rs` | **version:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-core/src/capability.rs` | Requested features and provider evidence -> explicit negotiated effective capability/version. | Required missing refuses; weaker choice only explicit caller opt-in. |
| `crates/samueldb-core/src/identity.rs` | **identity:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-core/src/lifecycle.rs` | **lifecycle:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-core/src/prelude.rs` | **prelude:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | L7: literal candidate | Review context |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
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
| Design decisions | L13: literal candidate | Review context |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-012A970124B3509DD427-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Core owns typed identity, scope, qualified capability negotiation and lifecycle; an embedding host injects owner-qualified EnginePort. Error/resource/registry direct ceiling only. DatabaseId/SnapshotId/OpenContext/DatabaseHandle express authority boundaries without core becoming a transaction, storage, catalog, security or configuration implementation owner.

Controlling and related design paths: [85-g1v-embedded-api-and-snapshots.md](../85-g1v-embedded-api-and-snapshots.md) · [02-core-api-identities.md](../02-core-api-identities.md) · [87-g1v-resources-errors-and-cv1.md](../87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../88-g1v-acceptance-and-release-order.md) · [349-r051-first-implementation-handoff.md](../349-r051-first-implementation-handoff.md) · [database.contract.md](../../../crates/samueldb-core/src/database.contract.md) · [capability.contract.md](../../../crates/samueldb-core/src/capability.contract.md) · [context.contract.md](../../../crates/samueldb-core/src/context.contract.md) · [lifecycle.contract.md](../../../crates/samueldb-core/src/lifecycle.contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-core/Cargo.toml.contract.md).

### Normative behaviour and paired verification

**REQ-012A970124B3509DD427-R149-01.** MUST enforce complete explicit profile/identity/qualification checks before any provider opens or handle is published. G1-V admits one synthetic tenant per process-local volatile database instance, namespace main with fresh incarnation, coherent genesis and no durable receipt/network/SQL/SDL; unsupported mandatory guarantee refuses, optional absence explicit.

**TEST-012A970124B3509DD427-R149-01 (NotRun; verifies REQ-012A970124B3509DD427-R149-01).** Combined LV1 and independent instance fixture: failed durability-required open has zero port/root/grant hooks; explicit local open yields (0,0), independently re-open same config creates different incarnation; old handle/foreign typed scope refuse before key lookup. Capture request/effective table and hook counts.

**REQ-012A970124B3509DD427-R149-02.** MUST route coherent immutable read basis and writer result via injected owner port; scope and current generation precede protected lookup, no new admission after drain fence. Cancellation/timeout cannot reverse verified owner decision or create a new effect; G1-V root publication is known volatile, never durable, and prior admitted pins remain until owner cleanup.

**TEST-012A970124B3509DD427-R149-02 (NotRun; verifies REQ-012A970124B3509DD427-R149-02).** Integrated LV2/LV3/LV5/LV8: observe genesis, schema cut (1,1), data cut (2,1), retained old snapshot and private staged value; cancel before publication leaves prior root, after swap retains known outcome. Close fences later admission and fresh instance starts genesis, stale handles unusable. Record independent owner root-switch and pin/grant counters, no receipt/history claim.

### Applicability and open decisions

G1-V is the narrow first slice. Durable, credential-bearing/network, SQL/SDL, real external issuer and historical resolution remain distinct future profiles with owner qualification; configuration parsing and deployment not added to core.

**Open before D4:** Exact Rust signatures, sealing/privacy, host/port evidence, activation records and all runtime/compile/fault tests require review. No D4 maturity promotion from these proposed acceptance cases.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

Keep Core's direct dependency ceiling exactly error/resource/registry. Concrete core→types/model/transaction is cyclic because each already depends on Core, and importing storage-api/storage-memory would invert approved direction. Moving canonical value authority into Core or passing arbitrary raw byte requests through public embedded semantic API would duplicate/weaken approved model/type ownership. Reject. Adopt statically generic EnginePort with owner-selected associated request/result/token types. Existing transaction owner implements reusable generic adapter against injected storage-api; host only assembles admitted static bindings. Registry-issued qualified port encloses exact borrowed adapter; Core validates its own scoped context and private invocation permits. Composition not prerequisite. Resolved build graph and LV1–LV8 runtime remain separate NotRun evidence.

Controlling design references: [database.contract.md](../../../crates/samueldb-core/src/database.contract.md) · [lib.contract.md](../../../crates/samueldb-core/src/lib.contract.md) · [types.md](types.md) · [model.md](model.md) · [transaction.md](transaction.md) · [storage-api.md](storage-api.md) · [storage-memory.md](storage-memory.md).

**REQ-012A970124B3509DD427-R156-01.** Core MUST preserve existing dependency ceiling and obtain typed operations through reusable transaction owner adapter rather than direct provider/type imports.

**TEST-012A970124B3509DD427-R156-01 (NotRun; verifies REQ-012A970124B3509DD427-R156-01).** NotRun: inspect resolved normal/dev/build graph and reject core→types/model/transaction/storage edges; control compiles generic adapter in transaction owner and binds StorageMemory through StoragePort in host.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.
