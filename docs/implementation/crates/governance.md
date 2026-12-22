---
document_id: "SDB-DOC-5956028EDFFBC51FBD57"
title: "Implementation contract: samueldb-governance"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-assessed"
component: "governance"
contract_level: 2
design_path: "docs/implementation/crates/governance.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["core","types","security","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-5956028EDFFBC51FBD57-R153-01","REQ-5956028EDFFBC51FBD57-R153-02"]
test_ids: ["TEST-5956028EDFFBC51FBD57-EFF5EF978D","TEST-5956028EDFFBC51FBD57-R153-01","TEST-5956028EDFFBC51FBD57-R153-02"]
referenced_requirement_ids: ["F21","F23","F28","F32","F37","F49","F51"]
prior_document_sha256: "df97745e70dd8a914acbce3800d1de22acba2a384f363aa64f68e0640dc33435"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f7ff8dcfc7a95eb9ca411d60068274ea7873d729c2907c46aeb9f19f2d462113"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["TEST-5956028EDFFBC51FBD57-EFF5EF978D"],"dependency":["TEST-5956028EDFFBC51FBD57-EFF5EF978D"],"failure":["TEST-5956028EDFFBC51FBD57-EFF5EF978D"],"verification":["TEST-5956028EDFFBC51FBD57-EFF5EF978D"]}}
paired_requirement_tests: [{"requirement":"REQ-5956028EDFFBC51FBD57-R153-01","test":"TEST-5956028EDFFBC51FBD57-R153-01","status":"NotRun"},{"requirement":"REQ-5956028EDFFBC51FBD57-R153-02","test":"TEST-5956028EDFFBC51FBD57-R153-02","status":"NotRun"}]
---

# Implementation contract: samueldb-governance

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** Classification,RetentionRule,ResidencyRule,AuditAnchor,Hold.
**Behavior:** Evaluate versioned retention, placement and purposes; defer allow/deny enforcement to security and write effects to tx.
**Allowed direct internal dependencies:** [core](core.md), [types](types.md), [security](security.md), [error](error.md).
**Feature work:** [F21](../FEATURE-REGISTER.md#f21), [F23](../FEATURE-REGISTER.md#f23), [F28](../FEATURE-REGISTER.md#f28), [F32](../FEATURE-REGISTER.md#f32), [F37](../FEATURE-REGISTER.md#f37), [F49](../FEATURE-REGISTER.md#f49), [F51](../FEATURE-REGISTER.md#f51).
**Authority contracts:** [15-adaptive-governance-and-integrity](../15-adaptive-governance-and-integrity.md).

## Acceptance and failure handling
Legal hold protects copy graph; backups after deletion honestly report what remains.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-governance/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-governance/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-governance/src/lineage.rs` | **lineage:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-governance/src/provenance.rs` | **provenance:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-governance/src/quality.rs` | **quality:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-governance/src/classification.rs` | **classification:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-governance/src/retention.rs` | **retention:** Bind named policy or value to authenticated tenant, operation and epoch. Reject absent conditions and redact diagnostics at outward boundary. | Wrong tenant, denied policy and revoked state never expose a success or private metadata. |
| `crates/samueldb-governance/src/residency.rs` | **residency:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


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
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L1: Implementation contract: samueldb-governance | Review section |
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
| TEST-5956028EDFFBC51FBD57-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `types`, `security`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** Classification,RetentionRule,ResidencyRule,AuditAnchor,Hold.; existing IDs TEST-5956028EDFFBC51FBD57-EFF5EF978D | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L6–12, Inputs, outputs and ownership; L7: **Export surfaces:** Classification,RetentionRule,ResidencyRule,AuditAnchor,Hold.; existing IDs TEST-5956028EDFFBC51FBD57-EFF5EF978D | Review applicability and completeness |
| Failure/recovery | L13–16, Acceptance and failure handling; L14: Legal hold protects copy graph; backups after deletion honestly report what remains.; existing IDs TEST-5956028EDFFBC51FBD57-EFF5EF978D | Review applicability and completeness |
| Acceptance evidence | L13–16, Acceptance and failure handling; L14: Legal hold protects copy graph; backups after deletion honestly report what remains.; existing IDs TEST-5956028EDFFBC51FBD57-EFF5EF978D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Governance evaluates versioned classification, retention, placement, purpose and evidence scope over authorized typed facts. It hands scoped evidence and eligibility to appropriate security/reclamation authorities, but neither enforces allow/deny in their place nor executes transaction writes.

Controlling and related design paths: [retention.contract.md](../../../crates/samueldb-governance/src/retention.contract.md) · [residency.contract.md](../../../crates/samueldb-governance/src/residency.contract.md) · [classification.contract.md](../../../crates/samueldb-governance/src/classification.contract.md) · [evidence_scope.contract.md](../../../crates/samueldb-governance/src/evidence_scope.contract.md) · [15-adaptive-governance-and-integrity.md](../15-adaptive-governance-and-integrity.md).

### Normative behaviour and paired acceptance

**REQ-5956028EDFFBC51FBD57-R153-01.** Governance MUST account for held and pinned copies across the current copy graph before returning reclamation eligibility; uncertain coverage MUST NOT establish complete erasure.

**TEST-5956028EDFFBC51FBD57-R153-01 (NotRun; verifies REQ-5956028EDFFBC51FBD57-R153-01).** NotRun: Expire primary object R, hold an archival copy and retain a backup pin, then request reclamation. Assert held/pinned copies are not eligible and residual report does not claim complete deletion. Release hold while retaining backup pin and confirm independent pin still excludes backup.

**REQ-5956028EDFFBC51FBD57-R153-02.** Placement applicability MUST cover the data path and handling route rather than only final destination; governance MUST return no eligibility when an intermediate location is prohibited.

**TEST-5956028EDFFBC51FBD57-R153-02 (NotRun; verifies REQ-5956028EDFFBC51FBD57-R153-02).** NotRun: Allow final region A and protected storage there, but prohibit intermediate relay B and its key-processing route. Assert no placement allowance, no downstream transfer handle, and no transaction effect attributed to governance.

### Applicability and remaining decisions

Evaluation derives decision evidence; security performs enforcement and physical owners produce receipts for write/reclamation effects. AuditAnchor or classification evidence is not transaction commit proof.

**Open before D4:** Applicable retention and residency policy definitions, authoritative source/hold coverage, physical disposal interfaces and actual runtime evidence remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
