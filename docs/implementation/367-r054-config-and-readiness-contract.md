---
document_id: "SDB-DOC-6125697CDDA7822E369C"
title: "Effective configuration provenance and initial-open readiness"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/367-r054-config-and-readiness-contract"
contract_level: 3
design_path: "docs/implementation/367-r054-config-and-readiness-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F01","F02","F20","F26","F56"]
prior_document_sha256: "29c4e4d3d5df892e21833fd4f13ddc76687786b1d9947cdeb2771ff02d2fcc2d"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1617d4d849eedbb0f46706b132e655d1776a117ee03348f2abc7d8062b65f96f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Effective configuration provenance and initial-open readiness

**Revision 054 candidate · F01/F02/F20/F26/F56.** Refines [profile defaults](01-profiles-and-defaults.md), [workspace activation](327-r048-workspace-activation-and-authority.md), [config owner](../../crates/samueldb-config/src/config.contract.md), and [builder](../../crates/samueldb-core/src/database_builder.contract.md).

## Layer identity is independent of file syntax

Normalize registered field identity before merge across structured and TOML input. Within one layer reject any duplicate including aliases of the same canonical field; input order never wins. Across layers record selected field origin, inheritance, and independent host caps; no narrower scope may increase rights or capacity. Distinguish absent from explicit zero; zero means no grant for tunables supporting disable, and invalid otherwise. Emit stable diagnostic order by field ID and layer rank without original credential/literal values. A failed overlay leaves existing epoch unchanged. Fixture deployment memory 32, host cap 24 and session 16 give effective 16 and origin session with host cap recorded; accepted explicit zero is not inferred as default 32.

## Ready has a current initial-open witness

At plan construction freeze validated OpenContext including config epoch, deployment scope, incarnation/profile and admitted prerequisites. Stage factory output privately under that context. At Ready publication serialize against config authority and compare still-current epoch and required evidence. A stale/canceled attempt closes provisional handles, releases grants once and publishes no public handle. If startup already produced owned durable evidence, resolve through that authority without deleting it as cleanup. Reopening creates a new explicit plan. Fixture attempt at 9 sees config 10 win before factory completion: no Ready and provisional credit returned, new attempt at 10 required. This treats initial open only; running generation transitions and migration are separate.

An administrative Open never creates an absent store. Explicit Create uses same qualified context plus the independently admitted [CreateAttempt identity](346-r051-wal-checkpoint-contract.md); a lost or stale creation response remains resolvable even when no original builder handle was published. Test absent Open with no mutation, and Create that reaches genesis before config/Ready arbitration: retirement of its provisional handle must not erase durable genesis evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L11: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L11: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L11: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L11: literal candidate | Review context |
| Compatibility | L11: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L11: literal candidate | Review context |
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
