---
document_id: "SDB-DOC-264C3E0E411F1E1D9E52"
title: "Read-only federated data and source-aware queries"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/23-read-only-federation"
contract_level: 3
design_path: "docs/implementation/23-read-only-federation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F62"]
prior_document_sha256: "6cf0b797f74bd58eb117f9752973f483943a9b2061fd71558a5cb237efbb30e7"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d8874d0b9d3aca5df0690fe76cb22a53a352df5abe9c3c98f8cea2d78a9487ad"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Read-only federated data and source-aware queries

**Revision 057:** [Scoped design refinement](386-r057-cluster-operator-contract.md); applies only to the named candidate profiles.
**Feature F62. Gate G6 after qualified query, client and policy APIs.** All connectors behind registry/approved extension providers; query owns one intermediate plan and authorization. This is a read-only v1 feature, independent of distributed commit. [PostgreSQL foreign data wrappers](https://www.postgresql.org/docs/current/postgres-fdw.html) are a useful pushdown reference, not a claim that SamuelDB inherits their transaction semantics.

## Source contracts and capabilities
Define ForeignSourceDescriptor{source_id, tenant, connector_version, endpoint_allowlist_ref, approved_secret_ref, source_schema_fingerprint, privacy/residency constraints, projection_policy, snapshot_class, trust_class, max remote resource grants}. No embedded credential literal in a user query or plan. Connector operations: Describe(authorized_handle), OpenRead(snapshot_requirements,projection), Fetch(scope_token,credits), Cancel(scope_token), Close(scope_token). Qualified v1 adapters are allowlisted PostgreSQL read roles and local whitelisted typed files (e.g., signed SamuelDB logical export); no generic network URL, SQL text injection, shell queries, or unapproved remote write. Files pin immutable manifest or a scoped verified content digest; source changing mid-read invalidates the capability.

Snapshot classes: VerifiedImmutable, StableSourceSnapshot, LabeledBestEffort, Unavailable. Each returns source ID, schema/projection, snapshot token digest, optional source observed time with semantics and expiry, authorized rejected fields if policy permits, and supported type/coercion/order/filter capabilities. One remote snapshot does not imply a globally coherent instant with local snapshots or another source. An operator may request RepeatablePerSource, which requires stable snapshots on every source, or AllowLabeledBestEffort only explicitly. A demand for global serializable/atomic coverage rejects in v1. No remote transaction prepares, DDL, scratch writes or mutations as query optimizations.

## Planning, enforcement and output
Bind explicit source scope and remote/local policy before opening connections; deny by default and apply trusted source privileges plus local projection/row policy. Push down only typed operations proven equivalent for declared precision, null/absent, collation, timezone, rounding, restricted projections and comparator, then locally refine candidate predicate when needed. Prefer authorized read-only parameterized plans. Do not send arbitrary local values, private join predicates, source secrets or filter exemplars to a remote system unless approved egress, purpose and scope permit those values; safe default fetches bounded authorized projections and joins locally. Use query budgets for connect, bytes, remote calls, rows and spill; memory/disk controls apply as for local query. Treat remote errors/data as untrusted structured inputs; do not log credentials or raw rows.

Result envelope: plan fingerprint, completeness exact/explicit-partial, per-source proof positions, consistency class, effective scope, typed results and warnings. Default fail entire query if a required source is down/changed, frontier expired, or any critical mapping is approximate; already streamed rows are provisional until terminal complete. Explicit exploratory partial mode may return observed rows with missing-source list and mandatory Incomplete marker; do not silently pick different snapshots or insert null/zero for missing results. Sources are closed on cancellation, and results cannot become authoritative financial facts without separate audited import. Caches are opt-in and bound by source snapshot/tenant policy epoch and freshness; revoke/purge on connector change, scope or version change.

**Acceptance U-62:** join local exact-decimal rows with a read-only PostgreSQL projection and independently verified file. Test incompatible collation prevents unsafe pushdown, unauthorized predicate/data does not leave local scope, denied credential/malformed returned data, cancellation releases leases, lost source produces terminal failure or expressly labeled partial, and a write/cross-source atomic request refuses before any outbound action.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L4: literal candidate | Review context |
| Ownership | L4: literal candidate | Review context |
| Does not own | L14: literal candidate | Review context |
| Requirements | L14: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L12: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L9: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | L4: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L14: literal candidate | Review context |
| Observability | L12: literal candidate | Review context |
| Testing | L16: literal candidate | Review context |
| Acceptance criteria | L16: literal candidate | Review context |
| Traceability | L1: Read-only federated data and source-aware queries | Review section |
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
