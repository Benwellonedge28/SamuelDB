---
document_id: "SDB-DOC-B2A63E443BB1E6BE878F"
title: "Implementation contract: samueldb-catalog"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 149
status: "draft"
implementation_status: "not-assessed"
component: "catalog"
contract_level: 2
design_path: "docs/implementation/crates/catalog.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["core","schema","types","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-B2A63E443BB1E6BE878F-R149-01","REQ-B2A63E443BB1E6BE878F-R149-02"]
test_ids: ["TEST-B2A63E443BB1E6BE878F-EFF5EF978D","TEST-B2A63E443BB1E6BE878F-R149-01","TEST-B2A63E443BB1E6BE878F-R149-02"]
referenced_requirement_ids: ["F14","F37"]
prior_document_sha256: "274b5daaa883c832c53f3c51fde9d582e5fb3ceb00d424b75a897a990ecf8f03"
source_revision: "Rev145"
coverage_status: "R149 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "343ad1e2a21a3cf10bf5da961848a75286b0849dc05ce1f7d94c85a3b200fe60"
paired_requirement_tests: [{"requirement":"REQ-B2A63E443BB1E6BE878F-R149-01","test":"TEST-B2A63E443BB1E6BE878F-R149-01","status":"NotRun"},{"requirement":"REQ-B2A63E443BB1E6BE878F-R149-02","test":"TEST-B2A63E443BB1E6BE878F-R149-02","status":"NotRun"}]
---

# Implementation contract: samueldb-catalog

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** CatalogSnapshot,ObjectDescriptor,CatalogDelta,SchemaEpoch.
**Behavior:** Accept version-bound proposals and apply only validated transaction decision under new epoch; own ID and name maps.
**Allowed direct internal dependencies:** [core](core.md), [schema](schema.md), [types](types.md), [error](error.md).
**Feature work:** [F14](../FEATURE-REGISTER.md#f14), [F37](../FEATURE-REGISTER.md#f37).
**Authority contracts:** [06-catalog-schema-and-constraints](../06-catalog-schema-and-constraints.md).

## Acceptance and failure handling
Stale epoch declines, rename retains identity, pin old schema while new version is published.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-catalog/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-catalog/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-catalog/src/catalog.rs` | **catalog:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-catalog/src/namespace.rs` | **namespace:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-catalog/src/object.rs` | **object:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-catalog/src/object_id.rs` | **object id:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-catalog/src/metadata.rs` | **metadata:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-catalog/src/dependency.rs` | **dependency:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-catalog/src/version.rs` | **version:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-catalog/src/transaction.rs` | **transaction:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-catalog/src/validation.rs` | **validation:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |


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
| Data model | L8: literal candidate | Review context |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L13: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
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
| TEST-B2A63E443BB1E6BE878F-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Catalog owns authoritative logical descriptor/ID/name/dependency maps and version-bound proposal-validation plus owner-decision consumption. It exposes CatalogSnapshot/ObjectDescriptor/CatalogDelta/SchemaEpoch, with complete authorized root/frontier/epoch scope, and keeps old immutable descriptors retained for eligible pins. Direct internal dependency ceiling core/schema/types/error; transaction/coordinator receives proposals and returns admitted decision evidence through existing boundary.

Controlling and related design paths: [06-catalog-schema-and-constraints.md](../06-catalog-schema-and-constraints.md) · [71-d1c-catalog-records.md](../71-d1c-catalog-records.md) · [85-g1v-embedded-api-and-snapshots.md](../85-g1v-embedded-api-and-snapshots.md) · [407-r065-d1c-catalog-receipt-reconciliation.md](../407-r065-d1c-catalog-receipt-reconciliation.md) · [Cargo.toml.contract.md](../../../crates/samueldb-catalog/Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-catalog/src/lib.contract.md) · [catalog.contract.md](../../../crates/samueldb-catalog/src/catalog.contract.md) · [transaction.contract.md](../../../crates/samueldb-catalog/src/transaction.contract.md) · [validation.contract.md](../../../crates/samueldb-catalog/src/validation.contract.md).

### Normative behaviour and paired verification

**REQ-B2A63E443BB1E6BE878F-R149-01.** MUST maintain one coherent catalog root and paired data frontier/catalog epoch, exact namespace/object/field identities, logical descriptor and dependency completeness. Stage authorized candidates privately and publish only upon matching serialized coordinator outcome, preserving old readers; no reverse dependency on transaction, storage or query implementation.

**TEST-B2A63E443BB1E6BE878F-R149-01 (NotRun; verifies REQ-B2A63E443BB1E6BE878F-R149-01).** NotRun: independent typed G1-V schedule genesis R0=(root0,0,0); admitted CreateRelation forms private O then switch yields R1=(root1,1,1); old reader cannot bind O, fresh reader can. Row-only commit advances frontier to 2 but epoch remains 1. Reject mixed root/epoch and stale create while leaving prior authoritative state and valid pins.

**REQ-B2A63E443BB1E6BE878F-R149-02.** MUST preserve distinct first-profile constraints: G1-V volatile logical create only, D1C mode 2 immutable descriptor v1 and reserved catalog target with verified owner terminal/receipt recovery evidence. For separately admitted evolution, qualify compatibility/dependencies before atomically changing metadata and keep stable IDs on rename; unknown plans or missing required catalog records block publication/readiness, not convenient repair or capability downgrade.

**TEST-B2A63E443BB1E6BE878F-R149-02 (NotRun; verifies REQ-B2A63E443BB1E6BE878F-R149-02).** NotRun: D1C base epoch 2 with valid authoritative descriptor/receipt chain and later live row verifies semantic witness, missing epoch/duplicate identity/mismatched terminal basis refuses. G1-V/D1C rename attempts refuse as unsupported; only separately qualified rename profile tests prior/current binding with same O. All cases compare read-pin, decision and mutation counts; never emit durable receipt in G1-V.

### Applicability and open decisions

No independently authoritative transaction decision, raw physical recovery, SQL parser, provider selection, policy/type semantics or production cryptographic qualification. Broader features remain separately gated.

**Open before D4:** Open: reviewed concrete APIs, synchronization/retention, locked allowed-edge target closure, D1C mode 2 end-to-end recovery acceptance and profile-specific evolution tests. No D4 claim.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
