---
document_id: "SDB-DOC-5CC0D4C549F2583741E8"
title: "M20: Secret references, custody and admission"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M20-secrets-custody-and-admission"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M20-secrets-custody-and-admission.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-5CC0D4C549F2583741E8-ECEDE2880D"]
referenced_requirement_ids: []
prior_document_sha256: "ad00ea854fffefa80a81e89f7ab819e6cdb73e92db9a8e05aa442ba9c596a709"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ae56bd93753cc6b0805df1f5bb2684a1679337a6725eedf88586a7ad015fa879"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-5CC0D4C549F2583741E8-ECEDE2880D"]}}
---

# M20: Secret references, custody and admission

**Revision 047:** [Scoped design refinement](../316-r047-security-and-artifact-admission.md); this takes precedence for its named first profiles only.

**Design proposal; G3 protected provider profile.** Spread neither credentials nor decryption authority across the storage/query stack. Reuse existing security, platform and authorization ports; Safe Rust only. See [crypto profile](../09-security-and-crypto-profile.md) and [key custody](../../security/KEY_MANAGEMENT.md).

## Records and flow
Configuration contains secret reference, approved scope/role, purpose, provider/version, expected generation and safe availability class; never credential material. Admitted provider resolves the reference only inside the authorized holder, returning a scoped operation-capable lease rather than a general read interface wherever possible. Manage lifecycle Registered → Verified → Active → Renewing or Rotating → Draining → Revoked/Expired. Validate signed provider qualification and purpose on use; no arbitrary secret paths, fallbacks to raw values, product logs, public metrics dimensions, diagnostics or bundle inclusion. Distinguish encryption key version identifiers needed for restore from authentication credentials; rotation requires verifying new material, atomic routing by generation and qualified old-material retention or revocation, with failure that preserves security without automatically widening permission. A connected handle never grants other uses; bound resource lifetime and clean staging. Do not promise zeroization beyond reviewed provider guarantees.

## Acceptance
Attempt unauthorized scope and missing provider during startup: fail closed with safe reason. Rotate while authorized read lease drains, verify new admissions require current generation and restore may touch only qualified prior key scope. Inject secret-shaped token into provider error/exceptions and verify no raw value appears in diagnostic, metrics, trace or audit. Restart midway through rotation and recover from versioned custody evidence, not a plaintext or implicit fallback.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: literal candidate | Review context |
| Scope | L5: literal candidate | Review context |
| Ownership | L5: literal candidate | Review context |
| Does not own | L8: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: literal candidate | Review context |
| Invariants | L8: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L11: literal candidate | Review context |
| Interfaces | L8: literal candidate | Review context |
| Behaviour | L8: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L8: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L8: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Privacy | L8: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Reliability | L8: literal candidate | Review context |
| Recovery | L11: literal candidate | Review context |
| Persistence | L5: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Extensibility | L5: literal candidate | Review context |
| Configuration | L5: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L5: literal candidate | Review context |
| Testing | L10: Acceptance | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L10: Acceptance | Review section |
| Traceability | L11: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L8: literal candidate | Review context |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L1: M20: Secret references, custody and admission | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-5CC0D4C549F2583741E8-ECEDE2880D | 10 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L11–14, Acceptance; L12: Attempt unauthorized scope and missing provider during startup: fail closed with safe reason. Rotate while authorized read lease drains, verify new admissions require current generation and restore may touch only qualified prior key scope. Inject secret-shaped token into provider error/exceptions and verify no raw value appears in diagnostic, metrics, trace or audit. Restart midway through rotation and recover from versioned custody evidence, not a plaintext or implicit fallback.; existing IDs TEST-5CC0D4C549F2583741E8-ECEDE2880D | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
