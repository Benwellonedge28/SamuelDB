---
document_id: "SDB-DOC-F0109285DAB1D49554F4"
title: "ADR-0015: Independent compatibility tracks"
document_type: "architecture-decision"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/decisions/ADR-0015-compatibility-policy"
contract_level: 1
design_path: "docs/decisions/ADR-0015-compatibility-policy.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F0109285DAB1D49554F4-R166-01"]
test_ids: ["TEST-F0109285DAB1D49554F4-1E71C31223","TEST-F0109285DAB1D49554F4-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "f4d78244524e648bda9a696685584edc8469bfc0ec3f6d1bee97114205c1c3f9"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e76db531d30134b4e7def9f1bec58438cedf3035f6b1bde06306d2835542623a"
coverage_review: {"role":"architecture-decision","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-F0109285DAB1D49554F4-1E71C31223"]}}
paired_requirement_tests: [{"requirement":"REQ-F0109285DAB1D49554F4-R166-01","test":"TEST-F0109285DAB1D49554F4-R166-01","status":"NotRun"}]
---

# ADR-0015: Independent compatibility tracks

**Status:** proposed for review; not yet accepted.

## Decision
Version physical files, logical exports, query, wire and extension ABI separately.

## Alternatives considered
One global version hides incompatible migrations and forces upgrades unnecessarily.

## Consequences and reversal cost
Maintain old/new golden matrix and block irreversible changes without a tested export strategy.

## Acceptance
Review the [parent contract](../design/16-roadmap-compatibility.md), identify its target profile and record evidence for its acceptance gate before implementation claims. Changes that alter committed semantics or compatibility need a superseding ADR.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L15: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| TEST-F0109285DAB1D49554F4-1E71C31223 | 14 | evidence_group |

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
| Acceptance evidence | L15–18, Acceptance; L16: Review the [parent contract](../design/16-roadmap-compatibility.md), identify its target profile and record evidence for its acceptance gate before implementation claims. Changes that alter committed semantics or compatibility need a superseding ADR.; existing IDs TEST-F0109285DAB1D49554F4-1E71C31223 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Reconciliation only. Preserve existing identifiers, the MSDS schema, selected profiles, source boundaries, proven facts and graph. No design grade, artifact publication, format assignment or runtime qualification follows.

Controlling design references: [63-g2-durable-format-profile.md](../implementation/63-g2-durable-format-profile.md) · [78-d1c-backup-state-and-receipts.md](../implementation/78-d1c-backup-state-and-receipts.md).

**REQ-F0109285DAB1D49554F4-R166-01.** Compatibility MUST select version, required flags and admitted source mode together before interpreting a candidate archive or its cut. Unqualified cross-mode conversion and mode-based weak fallback are forbidden.

**TEST-F0109285DAB1D49554F4-R166-01 (NotRun; verifies REQ-F0109285DAB1D49554F4-R166-01).** NotRun: Offer B1 version1.0/flags0 to a B1-ID1 expectation: fail before output, leaving intact old member bytes and the legacy reader's independent fixture.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
