---
document_id: "SDB-DOC-801D97CC745A83F994DC"
title: "Implementation contract: samueldb-registry"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "registry"
contract_level: 2
design_path: "docs/implementation/crates/registry.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["error","resource"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-801D97CC745A83F994DC-R149-01","REQ-801D97CC745A83F994DC-R149-02","REQ-801D97CC745A83F994DC-R196-01"]
test_ids: ["TEST-801D97CC745A83F994DC-EFF5EF978D","TEST-801D97CC745A83F994DC-R149-01","TEST-801D97CC745A83F994DC-R149-02","TEST-801D97CC745A83F994DC-R196-01"]
referenced_requirement_ids: ["F01","F53"]
prior_document_sha256: "eedbd6eaf9e03defffec0de5a1a2580f4b0eabd8083858709b664446855ae6ab"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c9b8aacf174d678f17d6c26dbf6242027cdd4aa1672031817bec0f3036cae90c"
paired_requirement_tests: [{"requirement":"REQ-801D97CC745A83F994DC-R149-01","test":"TEST-801D97CC745A83F994DC-R149-01","status":"NotRun"},{"requirement":"REQ-801D97CC745A83F994DC-R149-02","test":"TEST-801D97CC745A83F994DC-R149-02","status":"NotRun"},{"requirement":"REQ-801D97CC745A83F994DC-R196-01","test":"TEST-801D97CC745A83F994DC-R196-01","status":"NotRun"}]
r196_review: {"disposition":"REG0-OBSERVATION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
---

# Implementation contract: samueldb-registry

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** FeatureId,ProviderDescriptor,InstallPlan,NegotiatedCapabilities.
**Behavior:** Validate IDs, versions, trust and requested effects; stage and activate uniquely without provider work during inspection.
**Allowed direct internal dependencies:** [error](error.md), [resource](resource.md).
**Feature work:** [F01](../FEATURE-REGISTER.md#f01), [F53](../FEATURE-REGISTER.md#f53).
**Authority contracts:** [01-profiles-and-defaults](../01-profiles-and-defaults.md), [16-extensions-foreign-interfaces](../16-extensions-foreign-interfaces.md).

## Acceptance and failure handling
Missing mandatory capability rejects; duplicate ID cannot take over semantics; retiring descriptor remains pinned.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-registry/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-registry/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-registry/src/registry.rs` | **registry:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-registry/src/registration.rs` | **registration:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-registry/src/provider.rs` | **provider:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-registry/src/descriptor.rs` | **descriptor:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-registry/src/discovery.rs` | **discovery:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-registry/src/negotiation.rs` | **negotiation:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-registry/src/compatibility.rs` | **compatibility:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L13: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | L13: literal candidate | Review context |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L7: literal candidate | Review context |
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
| TEST-801D97CC745A83F994DC-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Registry owns immutable feature/provider descriptor validation, compatibility and whole-tuple negotiation, independent-evidence stage plans, explicit activation and versioned scoped lookup/retirement. Provider loan is owner-mediated; direct dependency ceiling only error/resource. Catalog owns persisted type/version identity; security approves scope/effect; resource accounts capacity; concrete provider/transaction owns effects.

Controlling and related design paths: [Cargo.toml.contract.md](../../../crates/samueldb-registry/Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-registry/src/lib.contract.md) · [descriptor.contract.md](../../../crates/samueldb-registry/src/descriptor.contract.md) · [discovery.contract.md](../../../crates/samueldb-registry/src/discovery.contract.md) · [compatibility.contract.md](../../../crates/samueldb-registry/src/compatibility.contract.md) · [negotiation.contract.md](../../../crates/samueldb-registry/src/negotiation.contract.md) · [registration.contract.md](../../../crates/samueldb-registry/src/registration.contract.md) · [registry.contract.md](../../../crates/samueldb-registry/src/registry.contract.md) · [provider.contract.md](../../../crates/samueldb-registry/src/provider.contract.md) · [16-extensions-foreign-interfaces.md](../16-extensions-foreign-interfaces.md) · [01-profiles-and-defaults.md](../01-profiles-and-defaults.md) · [85-g1v-embedded-api-and-snapshots.md](../85-g1v-embedded-api-and-snapshots.md) · [52-safe-rust-and-contract-governance.md](../52-safe-rust-and-contract-governance.md) · [14-storage-provider-qualification.md](../14-storage-provider-qualification.md) · [182-pure-extension-registration-and-revocation.md](../182-pure-extension-registration-and-revocation.md).

### Normative behaviour and paired verification

**REQ-801D97CC745A83F994DC-R149-01.** MUST preserve the chain descriptor/observation → inert plan or compatibility offer → explicitly authorized active binding → separately qualified scoped port; never collapse inspection, successful parse, trust evidence or selected feature into activation or execution authority. Current exact generation/digest, coherent required tuple and profile/mode are mandatory at each applicable boundary.

**TEST-801D97CC745A83F994DC-R149-01 (NotRun; verifies REQ-801D97CC745A83F994DC-R149-01).** End-to-end synthetic test: a valid static memory descriptor and owner qualification can supply explicit volatile G1-V only; unresolved optional discovery or staged durable provider cannot supply a required capability. Inject changed digest, wrong mode, stale offer and split mandatory tuple in separate controls; refusal before port with zero code/WAL/network starts.

**REQ-801D97CC745A83F994DC-R149-02.** MUST uphold unique binding and bounded lifecycle transitions: applicable activation publish is atomic expected-predecessor with explicit approval, losing/stale plan has no active effect, existing permitted pins preserve exact prior evidence and retirement respects owner dependency requirements. An ambiguous response requires scoped authoritative resolution, not guessed success or repeated activation.

**TEST-801D97CC745A83F994DC-R149-02 (NotRun; verifies REQ-801D97CC745A83F994DC-R149-02).** Use independent activation/loan/pin counters for an optional-profile simulation: stage A/B at E, authorize competing CAS, winner only at E+1; an old scoped eligible pin sees its immutable prior evidence, new loans use E+1. Add incompatible same-ID/digest substitution and required stored-dependency retirement controls; all refused without rewriting history or issuing second activation.

### Applicability and open decisions

Baseline G1-V consumes explicitly approved injected memory provider evidence and volatile capabilities. No dynamic runtime registration, persisted registry format, network discovery, W1 or untrusted extension execution supported without named independent gates. No new direct imports to core/catalog/security/types/provider executors to bypass supplied authority.

**Open before D4:** D4 blockers include reviewed public interfaces, exact immutable identity/feature/profile schema, qualified trust and compatibility evidence, current-generation/pin/retirement protocol and concrete approved manifest closure. Actual implementation, conformance, integration schedules and runtime evidence remain NotRun.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 196 — Candidate design closure

### REG0-OBSERVATION — normalize verified-source discovery metadata

Registry discovery already consumes qualified identity context and returns inert observation. Standalone private normalization of owner-supplied verified observation, not a discoverer/network/identity verifier. Expected Context {issuer:u128, scope:u128, current_generation:u64, current_observation_tick:u64}; observation {issuer,scope,generation, candidate_id:u128, locator:[u8;16], observed_tick:u64, valid_through:u64, origin_verified:Option<bool>}. All identity labels nonzero; locator fixed opaque fixture bytes, not IP/path/URL, no connection method. Compare exact issuer/scope/generation first; origin_verified=None/false refuses; temporal bounds observed<=current<=valid_through and observed<=valid_through with checked comparisons; stale/future refuse, no clock read. Return exact inert private record retaining candidate ID, locator, generation, observed/expiry, scoped issuer evidence. No name/locator equality identity coalescing: two candidate IDs at same locator yield distinct observations. No trust inferred from caller text, qualified source supplying evidence separate; module does not certify origin cryptography. Input fixed scalar, no heap/network/discovery enrollment or authority grant. No public source claims, wire serialization or persistence. Actual live scanner/issuer provider and external receipt freshness remain separate.


Separate explicit default-off reg0-observation design-only cell. Select exactly existing source positions discovery.rs, lib.rs. Zero added normal/dev/build package dependency edges, external deps, macro/build scripts or foreign linkage; only safe core/std scalar/borrowed-memory operations within this cell, same-source tests. Native x86_64-unknown-linux-gnu, edition2021 resolver2, proposed Rust/Cargo 1.97.1 baseline of previous selected cells. No implicit all-features union, no actual manifest/lock/build or activation.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../../crates/samueldb-registry/Cargo.toml.contract.md) · [discovery.contract.md](../../../crates/samueldb-registry/src/discovery.contract.md) · [lib.contract.md](../../../crates/samueldb-registry/src/lib.contract.md) · [01-profiles-and-defaults.md](../01-profiles-and-defaults.md) · [16-extensions-foreign-interfaces.md](../16-extensions-foreign-interfaces.md).

**REQ-801D97CC745A83F994DC-R196-01.** REG0-OBSERVATION owner MUST preserve exact private owner-input/output semantics and scope specified here; no effect authority inferred.

**TEST-801D97CC745A83F994DC-R196-01 (NotRun; verifies REQ-801D97CC745A83F994DC-R196-01).** REG0-OWNER: two valid distinct candidate IDs at same locator remain distinct; stale/unverified never eligible, no provider or write handle.

**Design handoff disposition:** REG0-OBSERVATION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
