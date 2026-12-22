---
document_id: "SDB-DOC-75656FEE6565D429F6A7"
title: "AUTH1: scoped permission and policy decisions"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/172-auth1-permission-and-policy-decision"
contract_level: 3
design_path: "docs/implementation/172-auth1-permission-and-policy-decision.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F21","F23"]
prior_document_sha256: "bbf9afe22851465bcd3c4b1a2eb1debd5b4e7413c4a1b066dedb05418576e53b"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ce2ca3ef5716b2e4553527e96366923a55466949b129203cd98eea610f78996b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# AUTH1: scoped permission and policy decisions

**Revision 079:** [Verified claim provenance](../../crates/samueldb-security/src/principal.contract.md) and [typed dependency freshness](../../crates/samueldb-security/src/policy_expression.contract.md) guard ABAC decisions and reclassification.

**Revision 054:** [Scoped design refinement](365-r054-secure-listener-contract.md); applies only to the named candidate profiles.

**Revision 047:** [Scoped design refinement](316-r047-security-and-artifact-admission.md); this takes precedence for its named first profiles only.

**First proposed local, single-authority profile for F21/F23.** Reuse verified PrincipalContext, catalog identities, stored schema and transaction authority. AUTH1 defines policy evaluation and lifecycle, not a credential verifier, remote authorization service, new query language or network-access feature. Operators may configure policy through an independently authenticated administrative interface; native SDL policy syntax and delegated federation are separately gated. [NIST SP 800-162](https://csrc.nist.gov/pubs/sp/800/162/upd2/final) provides ABAC vocabulary; SamuelDB's combining algorithm is its own contract.

## Records

| Logical record | Fields and validation |
|---|---|
| Principal binding | StoreID, tenant, issuer/subject, credential/session generation, audience, expiry and signed or local-authority attribute provenance. Resolved server-side; never trust a claimed tenant, role, policy epoch or principal supplied as query data. |
| Role edge | Tenant, authority-issued role ID and member role ID; the committed graph must be acyclic and tenant-confined. Resolve transitive closure as a set, in stable ID order, using the same pinned generation. Detect cycles before publish; no partial closure on exhaustion. |
| Policy set | Tenant, monotonic generation, evaluator version, declared operations, attribute schemas including source/limits, finite statement set with opaque IDs, exact content digest. All writes go through existing transactional metadata, not a provider cache. |
| Rule | Effect Permit/Deny; explicit action class and resource-ID selector; optional role constraints and deterministic typed predicate; optionally named projection rights. Initial profile rejects ambiguous wildcards and policies that reference unregistered schema IDs or unsupported comparators. |
| Decision grant | Private handle binding plan signature, verified principal/session, scope, writer or reader identity, allowed actions, field-use and row checks, full policy generation and relevant fact-version evidence, expiry and shared resource grant. No serialized bearer grant in cursors or receipts. |

Action classes include resource discovery, row visibility, raw projection, masked projection, raw predicate/ordering/grouping/join/aggregation, rank use, mutation old/new images, receipt lookup, policy changes and end-output publication. A grant for one does not imply another. Bind every operation to a tenant and exact authority-issued resource; no global administrator bypass. Stage administrative changes under a grant from the **old** policy generation; an edit may not silently grant itself power or evade schema validation. Publish with compare-and-set against current generation and record sanitized evidence. Scope bootstrap to explicit provisioning authority; no first-user or recovery superuser policy.

## Evaluation

Coarse action/scope and role applicability are evaluated first. Only verified role and attribute facts may be used. The registered predicate subset uses exact typed equality, order for approved total domains, explicit Exists/IsNull, AND, OR and NOT, with no casts, runtime extensions, external lookups, clock read, or SQL truth coercion. Bind environment facts (such as an admitted time fact) at the Authority boundary. Missing provenance, mismatched type, unavailable required values or stale lookup produce Unknown where referenced; an explicit Exists can return false for a deliberately registered optional attribute proven absent. Keep Missing, Null, False, Unknown and unauthorized disclosure distinct.

Use strong three-valued logic over True, False and Unknown (NOT Unknown=Unknown; AND false dominates; OR true dominates), with semantic short circuits permitted only after deterministic typed validity/scope checking. On matching scope/action, any True deny wins; an Unknown deny fails closed for that action, even if a Permit is true. A Permit only counts when True. No true permit means Deny. Resolve policies at atomic requested capabilities; no opportunistic union of alternate masks or predicates. A failed authority lookup is Unavailable, never an implicit False or empty authorized collection. External denial details remain nondisclosing; operational diagnostics are separate and scoped.

When building an authorized principal grant, record the authoritative input versions that can invalidate it (roles, membership, rules, attribute provider versions, current schema, expiry). Treat version mismatch and loss of lookup evidence as stale before publication, even when a new evaluation would likely reach the same result. Do not fall back to an older policy bundle, and distinguish expired facts from explicit absence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: AUTH1: scoped permission and policy decisions | Review section |
| Ownership | L9: literal candidate | Review context |
| Does not own | L27: literal candidate | Review context |
| Requirements | L25: literal candidate | Review context |
| Invariants | L27: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L25: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L27: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L21: literal candidate | Review context |
| Resource safety | L21: literal candidate | Review context |
| Security | L1: AUTH1: scoped permission and policy decisions | Review section |
| Errors | L27: literal candidate | Review context |
| Recovery | L21: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | L21: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L21: literal candidate | Review context |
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
