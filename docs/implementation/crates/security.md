---
document_id: "SDB-DOC-823AEA93FF389A6B555F"
title: "Implementation contract: samueldb-security"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "security"
contract_level: 2
design_path: "docs/implementation/crates/security.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["core","types","resource","platform","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-823AEA93FF389A6B555F-R153-01","REQ-823AEA93FF389A6B555F-R153-02","REQ-823AEA93FF389A6B555F-R166-01"]
test_ids: ["TEST-823AEA93FF389A6B555F-EFF5EF978D","TEST-823AEA93FF389A6B555F-R153-01","TEST-823AEA93FF389A6B555F-R153-02","TEST-823AEA93FF389A6B555F-R166-01"]
referenced_requirement_ids: ["F21","F22","F23","F28","F51","F53"]
prior_document_sha256: "25d273f1b83973096b80aab2b96731daf7cb59924587cd34b8d1da0f1cb8941a"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "418ac56f495981c419d1cfc2aa542ced950a088e2bd2c2da6f132244115901fc"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-823AEA93FF389A6B555F-EFF5EF978D"],"dependency":["TEST-823AEA93FF389A6B555F-EFF5EF978D"],"failure":["TEST-823AEA93FF389A6B555F-EFF5EF978D"],"verification":["TEST-823AEA93FF389A6B555F-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-823AEA93FF389A6B555F-R153-01","test":"TEST-823AEA93FF389A6B555F-R153-01","status":"NotRun"},{"requirement":"REQ-823AEA93FF389A6B555F-R153-02","test":"TEST-823AEA93FF389A6B555F-R153-02","status":"NotRun"},{"requirement":"REQ-823AEA93FF389A6B555F-R166-01","test":"TEST-823AEA93FF389A6B555F-R166-01","status":"NotRun"}]
---

# Implementation contract: samueldb-security

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** PrincipalContext,AuthorizationDecision,KeyCustodian,AuthenticatedEnvelope.
**Behavior:** Authenticate injected verified identities, evaluate scoped policy and provide cryptography/key ports. Never own catalog or commit.
**Allowed direct internal dependencies:** [core](core.md), [types](types.md), [resource](resource.md), [platform](platform.md), [error](error.md).
**Feature work:** [F21](../FEATURE-REGISTER.md#f21), [F22](../FEATURE-REGISTER.md#f22), [F23](../FEATURE-REGISTER.md#f23), [F28](../FEATURE-REGISTER.md#f28), [F51](../FEATURE-REGISTER.md#f51), [F53](../FEATURE-REGISTER.md#f53).
**Authority contracts:** [09-security-and-crypto-profile](../09-security-and-crypto-profile.md).

## Acceptance and failure handling
Policy epoch, denies before storage publication, and no reused crypto namespace at restart.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-security/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-security/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-security/src/principal.rs` | **principal:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-security/src/permission.rs` | **permission:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-security/src/policy.rs` | **policy:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-security/src/authorization.rs` | Verified principal, trusted action/resource and policy epoch -> deny/permit plus checked row/field obligations. | Unknown attributes deny, deny precedence, revoked/expired caller loses further batches. |
| `crates/samueldb-security/src/encryption.rs` | P1 authorized object key + immutable AAD/ordinal -> ciphertext or verified plaintext; no typed parsing first. | Bad tag/AAD, wrong scope, fresh physical key after interrupted writer. |
| `crates/samueldb-security/src/key_management.rs` | KeyCustodian commands -> scoped wrapping/rewrap claims and retired-use decisions. | Missing backup key fails readiness; no fallback prod test key. |
| `crates/samueldb-security/src/classification.rs` | **classification:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-security/src/masking.rs` | **masking:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-security/src/privacy.rs` | **privacy:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-security/src/retention.rs` | **retention:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-security/src/audit.rs` | **audit:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | L10: literal candidate | Review context |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L1: Implementation contract: samueldb-security | Review section |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L10: literal candidate | Review context |
| Extensibility | L14: literal candidate | Review context |
| Configuration | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L7: literal candidate | Review context |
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
| TEST-823AEA93FF389A6B555F-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `types`, `resource`, `platform`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** PrincipalContext,AuthorizationDecision,KeyCustodian,AuthenticatedEnvelope.; existing IDs TEST-823AEA93FF389A6B555F-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** PrincipalContext,AuthorizationDecision,KeyCustodian,AuthenticatedEnvelope.; existing IDs TEST-823AEA93FF389A6B555F-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Policy epoch, denies before storage publication, and no reused crypto namespace at restart.; existing IDs TEST-823AEA93FF389A6B555F-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Policy epoch, denies before storage publication, and no reused crypto namespace at restart.; existing IDs TEST-823AEA93FF389A6B555F-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

The security crate authenticates injected verified identities and exposes scoped principal/authorization evidence and opaque cryptography/custody ports. It does not own catalog, storage mutation or transaction commit. Integrate principal binding, policy predicates and decision, publication fence and authorized owner use.

Controlling and related design paths: [principal.contract.md](../../../crates/samueldb-security/src/principal.contract.md) · [authorization.contract.md](../../../crates/samueldb-security/src/authorization.contract.md) · [policy_fence.contract.md](../../../crates/samueldb-security/src/policy_fence.contract.md) · [encryption.contract.md](../../../crates/samueldb-security/src/encryption.contract.md) · [09-security-and-crypto-profile.md](../09-security-and-crypto-profile.md).

### Normative behaviour and paired acceptance

**REQ-823AEA93FF389A6B555F-R153-01.** Security MUST enforce current subject/object/action/tenant policy at both admission and protected release; an earlier authenticated principal alone MUST NOT establish continuing authorization.

**TEST-823AEA93FF389A6B555F-R153-01 (NotRun; verifies REQ-823AEA93FF389A6B555F-R153-01).** NotRun: Authenticate tenant T, allow read of object X and stage a protected batch, then revoke the applicable policy before publication. Assert the security release fence yields zero stale bytes or existence-sensitive details, and the storage owner observes no unauthorized write.

**REQ-823AEA93FF389A6B555F-R153-02.** Security MUST NOT expose decrypted value or parse its protected typed payload before authentication of exact profile and context with approved custody evidence.

**TEST-823AEA93FF389A6B555F-R153-02 (NotRun; verifies REQ-823AEA93FF389A6B555F-R153-02).** NotRun: Verify protected P1 envelope with incorrect AAD/context under otherwise available exact key; assert typed security failure, no decoder invocation, no plaintext and key/scratch resources released. A valid envelope under correct context is a separate positive control.

### Applicability and remaining decisions

Crate boundary combines verified identity, policy, release and crypto ports. Catalog and transaction evidence remain with their owners; direct dependency ceiling remains the declared one.

**Open before D4:** Exact protection suite, qualified providers, operational activation, runtime epoch arbitration and actual Safe Rust closure need independent evidence. No profile activation or D4 claim.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Reconciliation only. Preserve existing identifiers, the MSDS schema, selected profiles, source boundaries, proven facts and graph. No design grade, artifact publication, format assignment or runtime qualification follows.

Controlling design references: [169-p1r1-key-registry-and-rotation.md](../169-p1r1-key-registry-and-rotation.md) · [170-p1r1-authority-backup-and-restore.md](../170-p1r1-authority-backup-and-restore.md) · [354-r052-protected-custody-evidence.md](../354-r052-protected-custody-evidence.md).

**REQ-823AEA93FF389A6B555F-R166-01.** Security ownership MUST require its independent qualified provider, purpose-scoped custody and current freshness. A verified ID1 lineage, historic read-only cut or provider timeout MUST NOT create protected access, writable promotion, or proof of destruction.

**TEST-823AEA93FF389A6B555F-R166-01 (NotRun; verifies REQ-823AEA93FF389A6B555F-R166-01).** NotRun: Supply complete ID1 allocation lineage and no protected freshness; refuse release. Supply isolated report of unresolved provider destruction; preserve pending status, no erasure claim.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
