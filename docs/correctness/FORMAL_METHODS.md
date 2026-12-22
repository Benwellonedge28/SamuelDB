---
document_id: "SDB-DOC-F632262CE50C8D6814F0"
title: "Formal Methods"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/correctness/FORMAL_METHODS"
contract_level: 5
design_path: "docs/correctness/FORMAL_METHODS.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F632262CE50C8D6814F0-4421DB0FF9","REQ-F632262CE50C8D6814F0-CC14086A9F"]
test_ids: ["TEST-F632262CE50C8D6814F0-3E27B86423"]
referenced_requirement_ids: []
prior_document_sha256: "98bcab0466e3ba09d9af726076166e34b1a39cb4281315821536bdc25cbb76a9"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "31ed4cdb28e8598e5a8919ec14bf5634f1ee4c02e7f8dd3a79d8e6c979c35efc"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F632262CE50C8D6814F0-4421DB0FF9","REQ-F632262CE50C8D6814F0-CC14086A9F"],"verification":["TEST-F632262CE50C8D6814F0-3E27B86423"]}}
---

# Formal Methods

**Status:** proposed design.

## Design decision
Model WAL/checkpoint recovery and transaction visibility first, then consensus and reconfiguration.

## Operational contract
Document state, actions, fairness assumptions and boundedness. Keep trace mappings from model events to implementation and reproducible seeds.

## Acceptance evidence
Include a model counterexample fixture to demonstrate checker coverage; verify claims separately against the executable system later.

[Parent subsystem contract](../design/15-quality-release.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L8: Operational contract | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L11: Acceptance evidence | Review section |
| Acceptance criteria | L11: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F632262CE50C8D6814F0-4421DB0FF9 | 5 | requirement_group |
| REQ-F632262CE50C8D6814F0-CC14086A9F | 8 | requirement_group |
| TEST-F632262CE50C8D6814F0-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L6–8, Design decision; L7: Model WAL/checkpoint recovery and transaction visibility first, then consensus and reconfiguration.; existing IDs REQ-F632262CE50C8D6814F0-4421DB0FF9, REQ-F632262CE50C8D6814F0-CC14086A9F | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–17, Acceptance evidence; L13: Include a model counterexample fixture to demonstrate checker coverage; verify claims separately against the executable system later.; existing IDs TEST-F632262CE50C8D6814F0-3E27B86423 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F632262CE50C8D6814F0-4421DB0FF9, REQ-F632262CE50C8D6814F0-CC14086A9F and existing verification identifiers TEST-F632262CE50C8D6814F0-3E27B86423 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: interface, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
