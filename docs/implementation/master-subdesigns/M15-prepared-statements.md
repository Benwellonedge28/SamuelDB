---
document_id: "SDB-DOC-499A412193636C3FAE71"
title: "M15 subdesign: prepared statements and reusable bindings"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M15-prepared-statements"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M15-prepared-statements.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "dc905dd5d52cba4a18bace2dd1034ac46d3a88ffc48a5c28319212223c58e087"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1c39cb50bd3b7624bdaf6e6c7382ca69926700f28cbe7dce82807c79b2aafa7d"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# M15 subdesign: prepared statements and reusable bindings

**Revision 047:** [Scoped design refinement](../317-r047-query-wire-evolution.md); this takes precedence for its named first profiles only.

**Master source:** §15.2, prepared statements. **Owners:** query/binder, catalog, security, protocol and client. **Release condition:** first typed SQL subset + stable Rust session; remote variant only after qualified W1 and negotiation. Candidate design only. [Safe Rust](../52-safe-rust-and-contract-governance.md) controls all modules. Reuse the planned query parameter/validation/plan modules and protocol routing; no new Rust paths.

## Public operations and state
Prepare(sql_text, dialect_profile, bound_namespace, supplied parameter type hints, caller scope) → opaque prepared ID, parameter descriptors, projected schema, pinned parse/bind fingerprint, source-span error or availability. Execute(prepared_id, typed_values, deadline, operation_identity_if_mutating) → actual bound result stream or ordinary transaction/receipt. Describe shows only authorized shape and capability. Deallocate has a scoped linearization point: after it, new Execute reservations reject; before it, already admitted executions retain their own bounded resources and do not cancel just because the handle is released. States Prepared → Executing instances (zero or more within declared session constraints) → Invalidated/Released. The handle binds template and metadata requirements, not long-lived data visibility; every Execute obtains its ordinary statement/transaction snapshot. The handle contains no SQL text requiring retransmission, native pointers or grants. Treat it as session-, tenant-, dialect- and incarnation-bound. Durable idempotency key is separate; an execute ID is not permission to retry a write.

Parameter descriptors include position/name class and type ID/version, nullability, cardinality class, max admitted bytes, canonical codec, exactness/rounding context and optional explicitly approved cast. V1 first release uses numbered parameters or typed Rust slots; don't mix named/numbered syntax. Ambiguous types must be given by caller or resolved deterministically by declared binder rules, never by first row heuristics. Infer from checked context only. Dollar placeholders inside comments/strings are lexical data, not active parameters. Identifiers, SQL keywords, schema handles and permissions are never supplied by value placeholders. Default no multi-statement mutable string through one prepare.

## Planning, cache and security
Parse into bounded AST, bind against current authorized catalog snapshot and resolve input/output types. Build typed template keyed by deterministic SQL/profile digest, exact types/comparator epochs, namespace, catalog epoch, policy epoch and numeric context. Internal shared template entries may exist only with equivalent scope; do not share handles, parameter values, result sets or unredacted explain artifacts across tenants. Plans do not create standing read rights and cannot be used to prevent reauthorization. At Execute, verify scope, capabilities, parameter count/type/cardinality, all active policy/capability epochs and result schema identity. Default on changed shape/semantic epoch is StalePrepared and requires prepare again; implementation may replan automatically only if the plan preserves exact bound schema, comparator, permissions and required flags, and actual result metadata confirms it. In a pinned transaction, catalog follows declared transactional semantics; policy revalidation remains mandatory. An optimization sensitive to parameter distributions may use generic plan vs bounded custom plan without changing semantics or leaking previous bindings. Cancel/close release reservations and never undo confirmed mutation.

## Failure and acceptance
- Prepare pair of typed decimal and integer parameters, execute with exact scale, large magnitude and null inside approved scope. Neither SQL string substitution nor floating truncation occurs. Unsupported placeholder or ambiguous expected type fails at bind.
- Bind string containing SQL punctuation as a text value and verify ordinary query results. Attempt to bind a table name via parameter or reuse A's handle as tenant B; reject without existence disclosure.
- Rename/policy-revoke or change collation after preparing; execute returns StalePrepared/Denied or documented equivalent replan, never a stale authorized result. Concurrency test release refuses future execute and does not report an active durable transaction aborted.
- Response lost after mutation: resolve with original durable operation key/digest; no second mutation just because prepare can be reused.
 
Reference: [PostgreSQL PREPARE documentation](https://www.postgresql.org/docs/current/sql-prepare.html) describes prior art for plan caching and invalidation; this specification does not promise PostgreSQL syntax or cache semantics.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L8: literal candidate | Review context |
| Scope | L5: literal candidate | Review context |
| Ownership | L8: literal candidate | Review context |
| Does not own | L10: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: literal candidate | Review context |
| Invariants | L10: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L13: literal candidate | Review context |
| Behaviour | L7: Public operations and state | Review section |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L1: M15 subdesign: prepared statements and reusable bindings | Review section |
| Integration | L8: literal candidate | Review context |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L8: literal candidate | Review context |
| Security | L12: Planning, cache and security | Review section |
| Privacy | L13: literal candidate | Review context |
| Errors | L15: Failure and acceptance | Review section |
| Reliability | L15: Failure and acceptance | Review section |
| Recovery | L8: literal candidate | Review context |
| Persistence | L8: literal candidate | Review context |
| Serialization | L10: literal candidate | Review context |
| Compatibility | L10: literal candidate | Review context |
| Extensibility | L10: literal candidate | Review context |
| Configuration | L13: literal candidate | Review context |
| Observability | L8: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L5: literal candidate | Review context |
| Testing | L15: Failure and acceptance | Review section |
| Implementation plan | L13: literal candidate | Review context |
| Acceptance criteria | L15: Failure and acceptance | Review section |
| Traceability | L5: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L15: Failure and acceptance | Review section |
| Open issues | L16: literal candidate | Review context |
| References | L5: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | L16–24, Failure and acceptance; L17: - Prepare pair of typed decimal and integer parameters, execute with exact scale, large magnitude and null inside approved scope. Neither SQL string substitution nor floating truncation occurs. Unsupported placeholder or ambiguous expected type fails at bind. | Review applicability and completeness |
| Acceptance evidence | L16–24, Failure and acceptance; L17: - Prepare pair of typed decimal and integer parameters, execute with exact scale, large magnitude and null inside approved scope. Neither SQL string substitution nor floating truncation occurs. Unsupported placeholder or ambiguous expected type fails at bind. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
