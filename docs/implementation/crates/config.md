---
document_id: "SDB-DOC-E956C6EA98A4FF049751"
title: "Implementation contract: samueldb-config"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-assessed"
component: "config"
contract_level: 2
design_path: "docs/implementation/crates/config.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["core","resource","registry","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-E956C6EA98A4FF049751-R153-01","REQ-E956C6EA98A4FF049751-R153-02"]
test_ids: ["TEST-E956C6EA98A4FF049751-EFF5EF978D","TEST-E956C6EA98A4FF049751-R153-01","TEST-E956C6EA98A4FF049751-R153-02"]
referenced_requirement_ids: ["F02"]
prior_document_sha256: "41e498f8a4f166123c4ab1998279d7f9b56b76a6940f71c6c0ae8e7717be3a3d"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3118fc121f7b150b1730ad6a4cd40ce64dcaf21dd60d966c47f9597da955f596"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-E956C6EA98A4FF049751-EFF5EF978D"],"dependency":["TEST-E956C6EA98A4FF049751-EFF5EF978D"],"failure":["TEST-E956C6EA98A4FF049751-EFF5EF978D"],"verification":["TEST-E956C6EA98A4FF049751-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-E956C6EA98A4FF049751-R153-01","test":"TEST-E956C6EA98A4FF049751-R153-01","status":"NotRun"},{"requirement":"REQ-E956C6EA98A4FF049751-R153-02","test":"TEST-E956C6EA98A4FF049751-R153-02","status":"NotRun"}]
---

# Implementation contract: samueldb-config

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** EffectiveProfile,HostLimits,ConfigEpoch,Overrides.
**Behavior:** Validate typed profile, pin/redact effective fields and budget provenance; env runtime may narrow not silently weaken.
**Allowed direct internal dependencies:** [core](core.md), [resource](resource.md), [registry](registry.md), [error](error.md).
**Feature work:** [F02](../FEATURE-REGISTER.md#f02).
**Authority contracts:** [01-profiles-and-defaults](../01-profiles-and-defaults.md).

## Acceptance and failure handling
Duplicate/unsupported setting fails; new epoch does not mutate active transactional semantics.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-config/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-config/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-config/src/config.rs` | **config:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-config/src/loader.rs` | **loader:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-config/src/validation.rs` | **validation:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-config/src/defaults.rs` | **defaults:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-config/src/reload.rs` | **reload:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | L7: literal candidate | Review context |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L7: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | L7: literal candidate | Review context |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Extensibility | L14: literal candidate | Review context |
| Configuration | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L13: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-E956C6EA98A4FF049751-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `resource`, `registry`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** EffectiveProfile,HostLimits,ConfigEpoch,Overrides.; existing IDs TEST-E956C6EA98A4FF049751-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** EffectiveProfile,HostLimits,ConfigEpoch,Overrides.; existing IDs TEST-E956C6EA98A4FF049751-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Duplicate/unsupported setting fails; new epoch does not mutate active transactional semantics.; existing IDs TEST-E956C6EA98A4FF049751-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Duplicate/unsupported setting fails; new epoch does not mutate active transactional semantics.; existing IDs TEST-E956C6EA98A4FF049751-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Profile and admitted typed overrides -> immutable candidate, validation evidence and admitted effective config generation.

Controlling and related design paths: [Cargo.toml.contract.md](../../../crates/samueldb-config/Cargo.toml.contract.md) · [config.contract.md](../../../crates/samueldb-config/src/config.contract.md) · [reload.contract.md](../../../crates/samueldb-config/src/reload.contract.md).

### Normative behaviour and paired acceptance

**REQ-E956C6EA98A4FF049751-R153-01.** The crate MUST enforce authority precedence and preserve typed provenance for each effective field.

**TEST-E956C6EA98A4FF049751-R153-01 (NotRun; verifies REQ-E956C6EA98A4FF049751-R153-01).** NotRun: Supply two competing explicit overrides at same authority with no resolution; deny rather than derive effective values from input order.

**REQ-E956C6EA98A4FF049751-R153-02.** The crate MUST publish only validated generation changes and MUST preserve already admitted semantics under old epoch.

**TEST-E956C6EA98A4FF049751-R153-02 (NotRun; verifies REQ-E956C6EA98A4FF049751-R153-02).** NotRun: Admit a request on generation 4, publish generation 5, and observe original request retains its initial policy/accounting; newly admitted uses 5.

### Applicability and remaining decisions

Config owns effective policy inputs, not registry/provider selection, migration, storage or transaction authority.

**Open before D4:** Concrete schema, CAS mechanism and admitted profile defaults remain implementation evidence requirements.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
