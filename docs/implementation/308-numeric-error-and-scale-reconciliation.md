---
document_id: "SDB-DOC-1F385A7E6CDBA195BAAE"
title: "Exact numeric error and scale reconciliation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/308-numeric-error-and-scale-reconciliation"
contract_level: 3
design_path: "docs/implementation/308-numeric-error-and-scale-reconciliation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F05","F06","F07","F08","F45","F50"]
prior_document_sha256: "73d8f0441bb99f485ec0fc8754d7085f341229b2b88a368d7cdd23f5ffa52152"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4f18d28dfebbd562cc7fafa9b254f9e61c70590cfa11a0d3a2f6c314219e70c1"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Exact numeric error and scale reconciliation

**Revision 071:** The [strict text parser](../../crates/samueldb-numeric/src/parsing.contract.md), [formatter](../../crates/samueldb-numeric/src/formatting.contract.md) and [exact conversion](../../crates/samueldb-numeric/src/conversion.contract.md) specify optional NUMTEXT1 and DECINT1, without changing CV1, presentation metadata or G1-V.

**Candidate decisions · F05/F06/F07/F08/F45/F50.** [Numeric owner](../../crates/samueldb-numeric/src/conversion.contract.md) · [G1-V kernels](86-g1v-exact-numeric-kernels.md) · [comparison](251-p009-cross-type-numeric-comparison.md) · [accelerator](268-p010-precision-hardware-parity.md).

The accelerator fixture used DivisionByZero as if it were a distinct transport code. For named exact division or fraction construction, use the G1-V InvalidValue code with numeric reason division_by_zero. Provider receipts compare stable codes and structured reasons, not diagnostics. A different top-level code requires separate versioning. Apply handle, scope and required-profile validation first, then validate envelope and reserve resources; inspect canonical typed operands and reject zero before expensive calculation. No device result may publish when the reference refuses.

Canonical decimals use coefficient times 10 to an arbitrary signed exponent; remove trailing factors of ten and normalize zero to exponent zero. Presentation scale is optional exact signed metadata outside comparison and core CV1 equality. A scale-based SDK converts arithmetic scale by exact exponent sign inversion, but never reconstructs declared display scale from normalized bytes. Explicit cross-type comparison does not grant casts or map-key equivalence. No persisted decimal is rewritten by adoption; old adapters outside the required profile refuse lossless conversion.

Fixtures: 3/0 becomes InvalidValue with reason division_by_zero even if a device emits success; 12.3450 preserves presentation scale 4 with coefficient 12345 and exponent −3. Remaining gaps include broader BigFloat behavior and qualified resource/error parity across providers.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L5: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L11: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L1: Exact numeric error and scale reconciliation | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
