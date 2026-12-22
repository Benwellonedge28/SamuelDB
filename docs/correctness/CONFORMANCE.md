---
document_id: "SDB-DOC-86848D8C28BA6794A514"
title: "Conformance"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/correctness/CONFORMANCE"
contract_level: 5
design_path: "docs/correctness/CONFORMANCE.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-86848D8C28BA6794A514-4421DB0FF9","REQ-86848D8C28BA6794A514-CC14086A9F","REQ-86848D8C28BA6794A514-R166-01"]
test_ids: ["TEST-86848D8C28BA6794A514-3E27B86423","TEST-86848D8C28BA6794A514-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "9b73f6aea5f24bef5a6d2fa5066082ff4b7edef05e8ae7099097b499fb1b1d24"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "63d96c28c97209cf994b129b4f32c248f2fbb531be625219610795bef27a1157"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-86848D8C28BA6794A514-4421DB0FF9","REQ-86848D8C28BA6794A514-CC14086A9F"],"verification":["TEST-86848D8C28BA6794A514-3E27B86423"]}}
paired_requirement_tests: [{"requirement":"REQ-86848D8C28BA6794A514-R166-01","test":"TEST-86848D8C28BA6794A514-R166-01","status":"NotRun"}]
---

# Conformance

**Status:** proposed design.

## Design decision
Publish per-feature test sets with inputs, oracle, failure injection and applicability.

## Operational contract
Attach results to source and artifact digests, configuration and hardware. Record skip/inapplicability explicitly and block required evidence gaps.

## Acceptance evidence
Run a candidate through format, isolation, backup and tenancy gates before declaring profile readiness.

[Parent subsystem contract](../design/15-quality-release.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L12: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L9: literal candidate | Review context |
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
| Traceability | L9: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-86848D8C28BA6794A514-4421DB0FF9 | 5 | requirement_group |
| REQ-86848D8C28BA6794A514-CC14086A9F | 8 | requirement_group |
| TEST-86848D8C28BA6794A514-3E27B86423 | 11 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L6–8, Design decision; L7: Publish per-feature test sets with inputs, oracle, failure injection and applicability.; existing IDs REQ-86848D8C28BA6794A514-4421DB0FF9, REQ-86848D8C28BA6794A514-CC14086A9F | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L12–17, Acceptance evidence; L13: Run a candidate through format, isolation, backup and tenancy gates before declaring profile readiness.; existing IDs TEST-86848D8C28BA6794A514-3E27B86423 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-86848D8C28BA6794A514-4421DB0FF9, REQ-86848D8C28BA6794A514-CC14086A9F and existing verification identifiers TEST-86848D8C28BA6794A514-3E27B86423 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Open evidence-location review: interface, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Documentary clarification only; no new target, dependency, format or qualification. Conformance claim identity must include intended exact graph/profile/target, source/lock and fixture identity, expected independent result, actual observation kind and scope. Separate structure/golden, logical owner, physical provider, archive inspection and release observation. An unrun or blocked required case cannot be N/A or pass. Read-only archive evidence is not current service readiness.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [88-g1v-acceptance-and-release-order.md](../implementation/88-g1v-acceptance-and-release-order.md) · [75-d1c-implementation-gates.md](../implementation/75-d1c-implementation-gates.md) · [95-d1c-h1-exact-target-restore.md](../implementation/95-d1c-h1-exact-target-restore.md) · [466-r135-complete-implementation-evidence-index.md](../implementation/466-r135-complete-implementation-evidence-index.md).

**REQ-86848D8C28BA6794A514-R166-01.** MUST require all independently expected exact-cell evidence classes before asserting conformance; no reuse across cells.

**TEST-86848D8C28BA6794A514-R166-01 (NotRun; verifies REQ-86848D8C28BA6794A514-R166-01).** Proposed NotRun: candidate provides G1-V logical pass and B/H read-only archive pass, with no actual native durability observation. Neither or both qualify missing D1C-ID1 physical result.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
