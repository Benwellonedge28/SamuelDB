---
document_id: "SDB-DOC-A123449092C617C22737"
title: "Scope-bound discovery, pending authentication and inert extension output"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/348-r051-tenant-extension-boundaries"
contract_level: 3
design_path: "docs/implementation/348-r051-tenant-extension-boundaries.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F21","F23","F24","F53"]
prior_document_sha256: "06c1d53caae4fc09416e0c9270a9bdb1d51f5f7b99712b3cc32f2afa51d33eac"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8209bea7c3c844443c5741faad02da0ce5b3c62d2dbb8f97e46388d31b9f7c4b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Scope-bound discovery, pending authentication and inert extension output

**Revision 054:** [Scoped design refinement](365-r054-secure-listener-contract.md); applies only to the named candidate profiles.

**Revision 051 defensive candidate · F21/F23/F24/F53.** Refines [tenant isolation](../security/TENANT_ISOLATION.md), [W1 negotiation](184-w1-capability-negotiation.md), [authenticated session](185-w1-authenticated-session-binding.md) and [extension isolation](287-p049-untrusted-extension-isolation.md).

## Filter before page shape is observable

First discovery profile is one authenticated tenant with no global tenant enumeration. Verify current membership before catalog read and filter by discovery grant before ordering, counts and cursor eligibility. An opaque authority-issued cursor binds tenant/principal, policy epoch, normalized query/filter and pinned snapshot. Treat unknown, stale and foreign token with same scoped refusal. Prefer no total count unless separately authorized. Fixture hidden object between two visible IDs has no effect on pages/continuations of one result each. Revoked scope cannot resume.

## One bounded pre-session verifier

A connection admits one bounded Authenticate and one in-flight verifier. Pending ownership binds connection incarnation and generation, negotiated evidence and configured deadline. No application frames are dispatched before binding. Invalid phase, duplicate authenticate or cancellation retires the generation, fences further application work and closes safely. Successful verification activates only by CAS on the exact live pending generation; dispose late results and return reserved resources once. Fixture delayed verifier response after disconnect and numerical request-ID reuse cannot bind either connection, dispatch work or refund twice.

## Treat pure output as data, never dispatch

First interpreter profile returns closed typed values; it cannot emit authority-bearing values, credentials, callable handles or host-effect requests. A structured value shaped like an action is still data, never triggers lookup, callback or mutation. Charge invocation, tenant and parent host reservation atomically and release once for success/refusal/cancel. A consumer choosing to take action later must separately request and authorize a first-party host operation. Fixture {action:Delete,resource:X} causes no lookup or mutation; canceled result exposes no value or leaked credit.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: Scope-bound discovery, pending authentication and inert extension output | Review section |
| Ownership | L9: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L17: literal candidate | Review context |
| Invariants | L17: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L17: literal candidate | Review context |
| Interfaces | L13: literal candidate | Review context |
| Behaviour | L13: literal candidate | Review context |
| Integration | L17: literal candidate | Review context |
| Concurrency | L9: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L9: literal candidate | Review context |
| Resource safety | L17: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | L9: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Testing | L9: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L13: literal candidate | Review context |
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
