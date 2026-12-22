---
document_id: "SDB-DOC-29C5C18F0C80F6F460DD"
title: "Failure Model"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/correctness/FAILURE_MODEL"
contract_level: 5
design_path: "docs/correctness/FAILURE_MODEL.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-29C5C18F0C80F6F460DD-4421DB0FF9","REQ-29C5C18F0C80F6F460DD-CC14086A9F","REQ-29C5C18F0C80F6F460DD-R166-01"]
test_ids: ["TEST-29C5C18F0C80F6F460DD-3E27B86423","TEST-29C5C18F0C80F6F460DD-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "b59602575c961478db20ffd72fc7312930c588e315c68b4fb4d15e9490cc7ae4"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dd95d6b168e0b2dfafc8ea8ff7eea865bfdc2dab4f7a2cc768377ee79895a51a"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-29C5C18F0C80F6F460DD-4421DB0FF9","REQ-29C5C18F0C80F6F460DD-CC14086A9F"],"verification":["TEST-29C5C18F0C80F6F460DD-3E27B86423"]}}
paired_requirement_tests: [{"requirement":"REQ-29C5C18F0C80F6F460DD-R166-01","test":"TEST-29C5C18F0C80F6F460DD-R166-01","status":"NotRun"}]
---

# Failure Model

**Status:** proposed design.

## Design decision
Separate process termination, OS/power crash, media corruption, partition, actor compromise and unsupported filesystem assumptions.

## Operational contract
Define which faults are tolerated, what must fail closed and which require backup restoration. Byzantine consensus is outside the initial profile.

## Acceptance evidence
Execute fault matrix at named barriers and compare recovery/availability to explicit expected outcomes.

[Parent subsystem contract](../design/15-quality-release.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L9: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L9: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L8: Operational contract | Review section |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L1: Failure Model | Review section |
| Testing | L11: Acceptance evidence | Review section |
| Acceptance criteria | L11: Acceptance evidence | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-29C5C18F0C80F6F460DD-4421DB0FF9 | 5 | requirement_group |
| REQ-29C5C18F0C80F6F460DD-CC14086A9F | 8 | requirement_group |
| TEST-29C5C18F0C80F6F460DD-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L6–8, Design decision; L7: Separate process termination, OS/power crash, media corruption, partition, actor compromise and unsupported filesystem assumptions.; existing IDs REQ-29C5C18F0C80F6F460DD-4421DB0FF9, REQ-29C5C18F0C80F6F460DD-CC14086A9F | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–17, Acceptance evidence; L13: Execute fault matrix at named barriers and compare recovery/availability to explicit expected outcomes.; existing IDs TEST-29C5C18F0C80F6F460DD-3E27B86423 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-29C5C18F0C80F6F460DD-4421DB0FF9, REQ-29C5C18F0C80F6F460DD-CC14086A9F and existing verification identifiers TEST-29C5C18F0C80F6F460DD-3E27B86423 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: interface, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Documentary clarification only; no new target, dependency, format or qualification. Model volatility, qualified native reservation-before-terminal history, archive inspection and proposed protected evidence as different fault domains. Interruption after possibly accepted mode3 reservation may not assert clean nonadmission, abort or permit a replacement identity. Process loss, media failure and unqualified authority observation are separate; retain original scoped unknown and required predecessor evidence.

Controlling design references: [75-d1c-implementation-gates.md](../implementation/75-d1c-implementation-gates.md) · [92-d1c-provider-qualification-dossier.md](../implementation/92-d1c-provider-qualification-dossier.md) · [fault_injection.contract.md](../../crates/samueldb-testkit/src/fault_injection.contract.md).

**REQ-29C5C18F0C80F6F460DD-R166-01.** MUST distinguish qualified known failure, unknown accepted reservation and verified durable terminal by owner evidence.

**TEST-29C5C18F0C80F6F460DD-R166-01 (NotRun; verifies REQ-29C5C18F0C80F6F460DD-R166-01).** Proposed NotRun: supply abstract possible-reservation observation but no barrier or authoritative resolution; model keeps UnknownOutcome and does not issue a new ID or prior-safe abort.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
