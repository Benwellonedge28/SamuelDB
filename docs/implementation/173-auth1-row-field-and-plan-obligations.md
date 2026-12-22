---
document_id: "SDB-DOC-54ED03B7D37A2813BA74"
title: "AUTH1: row filters, field rights and query obligations"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/173-auth1-row-field-and-plan-obligations"
contract_level: 3
design_path: "docs/implementation/173-auth1-row-field-and-plan-obligations.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "e5944ffeb058ce0d6eb77d3fbaeb8629222cec9fcf9bc589367fb544d9d7adf1"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6565dee8129a9ab28a6ae00bfb0fb207dc59bacab8efb5c533bced0b8fd9831e"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# AUTH1: row filters, field rights and query obligations

Pipeline: authenticated scope → bind coarse resource and field-use rights → privileged row security evaluation → materialize authorized rows and branch-specific values → user predicates/operators → result admission fence. Enforcement on an adapter or optimizer hint alone is not enough. Query consumes scoped security plans; security does not take ownership of schema, join execution, catalog, numeric semantics or writes.

- Bind every field reference to one use, and require all uses along the actual plan. SELECT of a masked field returns an explicitly tagged Masked value, never raw or ordinary Null/Missing. Initial mask catalogue allows a constant typed marker only; content-dependent masking, hidden subfield lengths or masking inferred from dynamic functions require separately qualified profiles. Masked scalar references are unsupported in filter, join, order, grouping, aggregation and search in AUTH1. Separately authorized **raw** usage must be explicitly planned and cannot be smuggled in by sorting the nominal mask.
- Row checks run inside approved security evaluators on trusted row attributes, not on a caller projection. No user UDF, error expression, user-visible trace or candidate stats may observe a row before the check. An authorized scan can omit denied rows and return only facts about current authorized rows; it must not present physical total counts or qualify itself as a physical inventory. If the necessary authority is unavailable, refuse the whole operation rather than treating the tenant as empty.
- COUNT(*) is defined over the authorized row set for the admitted operation and additionally requires aggregate authorization. COUNT(field) requires the field's aggregate use permission. For joins, enforce both input visibility boundaries and join-key operation rights before adding null-extended results; never use an invisible row to suppress the null extension or to alter observed order. Constraint or inferential side-channel errors from restricted rows are normalized in this initial profile. No blanket confidentiality proof for inference from information already authorized, timing, shared-resource behavior, or application-side joins.
- Indexes and caches may speed evaluation only when a profile proves equivalent scoped coverage and current obligations at every logical observation. Failing proof, evaluate under the local security barrier or refuse. No pushdown that runs user expressions, projects explanations, or introduces side effects before required policy. Query EXPLAIN exposes only approved structural information, never a restricted histogram, rows examined, private costs, identity of denied namespaces or policy reasons.
- Inserts check proposed row; updates and deletes check old row visibility and mutation scope, and updates check proposed image independently. A proposed image never escapes classification, tenant or policy constraints just because old data was visible. For a direct explicit target, missing and invisible use the same outward refusal; abort the requested transaction. A scanned mutation constructs its target set only after the row visibility barrier, then fails atomically on any denied old/new image of that admitted set. Invisible rows cannot change its public count or trigger a distinguishable error. No hidden partial success. Bind implicit cascades/triggers only if each consequent mutation is already supported and expressly authorized, otherwise refuse. Public row counts, constraint conflicts and effects remain scoped.
- Export, administrative inspection, storage materialization, MEDIAQ1 ranking and old snapshot queries require their own operator-specific rights and current revalidation. Restored roles are audit history, not current authority. Mask or scope does not grant decryption; P1R1 custody and AUTH1 are independent prerequisites.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L6: literal candidate | Review context |
| Does not own | L5: literal candidate | Review context |
| Requirements | L5: literal candidate | Review context |
| Invariants | L5: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L6: literal candidate | Review context |
| Integration | L6: literal candidate | Review context |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L3: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L5: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Observability | L6: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L6: literal candidate | Review context |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
