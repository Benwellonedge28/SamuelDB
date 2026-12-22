---
document_id: "SDB-DOC-78CF9A9894BD2BF9340A"
title: "ADR-0007: Transaction decisions backed by WAL"
document_type: "architecture-decision"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/decisions/ADR-0007-transaction-model"
contract_level: 1
design_path: "docs/decisions/ADR-0007-transaction-model.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-78CF9A9894BD2BF9340A-8BFE7C591F"]
referenced_requirement_ids: []
prior_document_sha256: "8a2c2a39b154a77495185d67004644ba2124d431f01fe42235627328ec0b98c6"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "76faa769d5840f3830ec8b69ce59ce70c61b9e516f49b1605d9a7d573e914103"
coverage_review: {"role":"architecture-decision","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-78CF9A9894BD2BF9340A-8BFE7C591F"]}}
---

# ADR-0007: Transaction decisions backed by WAL

**Revision 061:** [Native concurrency and publication boundaries](../implementation/402-r061-native-engine-concurrency.md) are scoped profiles, not a current runtime guarantee.

**Status:** proposed for review; not yet accepted.

## Decision
Use one write-validation/publication coordinator first and durable commit receipts.

## Alternatives considered
Peer writes into multiple stores lack a single atomic boundary; eventual commits alter requested guarantees.

## Consequences and reversal cost
Ambiguous outcomes require lookup and scoped replay keys; concurrent coordinator redesign remains possible.

## Acceptance
Review the [parent contract](../design/05-transactions-recovery.md), identify its target profile and record evidence for its acceptance gate before implementation claims. Changes that alter committed semantics or compatibility need a superseding ADR.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L17: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L17: literal candidate | Review context |
| Traceability | L17: literal candidate | Review context |
| Acceptance criteria | L16: Acceptance | Review section |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-78CF9A9894BD2BF9340A-8BFE7C591F | 16 | evidence_group |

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
| Acceptance evidence | L17–20, Acceptance; L18: Review the [parent contract](../design/05-transactions-recovery.md), identify its target profile and record evidence for its acceptance gate before implementation claims. Changes that alter committed semantics or compatibility need a superseding ADR.; existing IDs TEST-78CF9A9894BD2BF9340A-8BFE7C591F | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
