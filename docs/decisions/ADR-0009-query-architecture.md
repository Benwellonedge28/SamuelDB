---
document_id: "SDB-DOC-6E1EB87C4C6BA2BA2D31"
title: "ADR-0009: One typed logical IR"
document_type: "architecture-decision"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/decisions/ADR-0009-query-architecture"
contract_level: 1
design_path: "docs/decisions/ADR-0009-query-architecture.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6E1EB87C4C6BA2BA2D31-R166-01"]
test_ids: ["TEST-6E1EB87C4C6BA2BA2D31-1E71C31223","TEST-6E1EB87C4C6BA2BA2D31-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "71672e53b0ad3686fc59d1b78f1ef831df7f42e9dda13b0e7a4e3d919e8e0061"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "437ec295c078d8fb2df82990ea0e9ab3f526a5ab283e6fb9f495883d3cf8ca6f"
coverage_review: {"role":"architecture-decision","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-6E1EB87C4C6BA2BA2D31-1E71C31223"]}}
paired_requirement_tests: [{"requirement":"REQ-6E1EB87C4C6BA2BA2D31-R166-01","test":"TEST-6E1EB87C4C6BA2BA2D31-R166-01","status":"NotRun"}]
---

# ADR-0009: One typed logical IR

**Status:** proposed for review; not yet accepted.

## Decision
Have SQL and later query languages lower to one typed, policy-aware IR.

## Alternatives considered
Separate engines duplicate semantics and make model joins fragile.

## Consequences and reversal cost
Adapters must publish dialect gaps; plan cache keys bind version/context.

## Acceptance
Review the [parent contract](../design/06-query-index.md), identify its target profile and record evidence for its acceptance gate before implementation claims. Changes that alter committed semantics or compatibility need a superseding ADR.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L15: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L12: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L15: literal candidate | Review context |
| Traceability | L15: literal candidate | Review context |
| Acceptance criteria | L14: Acceptance | Review section |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-6E1EB87C4C6BA2BA2D31-1E71C31223 | 14 | evidence_group |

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
| Acceptance evidence | L15–18, Acceptance; L16: Review the [parent contract](../design/06-query-index.md), identify its target profile and record evidence for its acceptance gate before implementation claims. Changes that alter committed semantics or compatibility need a superseding ADR.; existing IDs TEST-6E1EB87C4C6BA2BA2D31-1E71C31223 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Reconciliation only. Preserve existing identifiers, the MSDS schema, selected profiles, source boundaries, proven facts and graph. No design grade, artifact publication, format assignment or runtime qualification follows.

Controlling design references: [322-r048-query-index-contract.md](../implementation/322-r048-query-index-contract.md) · [357-r053-query-depth-contract.md](../implementation/357-r053-query-depth-contract.md).

**REQ-6E1EB87C4C6BA2BA2D31-R166-01.** For the first local typed G1-V read, selection MUST be one relation Scan, optional bound Filter and explicitly ordered Project under a single qualified cut. Optional index requires independent candidate coverage/order/error parity and a pre-execution alternative only; general joins, spill and optimizer maturity remain separate.

**TEST-6E1EB87C4C6BA2BA2D31-R166-01 (NotRun; verifies REQ-6E1EB87C4C6BA2BA2D31-R166-01).** NotRun: Pass one admissible typed plan and one two-relation input; refuse the latter before scan. Inject failure after an index scan starts and confirm no fallback/partial result.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
