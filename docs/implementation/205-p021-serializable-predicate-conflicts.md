---
document_id: "SDB-DOC-7C414B5415C80D80BFD8"
title: "P021: local serializable predicate validation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/205-p021-serializable-predicate-conflicts"
contract_level: 3
design_path: "docs/implementation/205-p021-serializable-predicate-conflicts.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F13","P021"]
prior_document_sha256: "ffc429bfb786cf6ebce5f805db7943ee45f62a5a2352fdcdf9677f900a279ec9"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bf085ddee322f608b50e7ed9db575bd873187396129dd4c7bde5a4a90750c87f"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# P021: local serializable predicate validation

**Revision 062:** [Exact admission, validation and retry](403-r062-native-concurrent-writer-profile.md); separately named optional profile, no baseline D1C capability change.

**Revision 047:** [Scoped design refinement](315-r047-transaction-recovery-contract.md); this takes precedence for its named first profiles only.

**Restricted F13 candidate.** One fenced commit coordinator and one MVCC snapshot per transaction. Record all result-relevant typed point, range, or conservative whole-object dependencies; no remote read, untracked UDF effect or distributed serializability claim. If whole-object provenance also cannot be proved, refuse Serializable.

A read fence records tenant, exact object/schema/comparator generation, snapshot S and typed footprint. Record absence as well as presence, entire predicates including empty ranges and gaps, order/limit dependencies and constraint reads. LIMIT does not shrink scope absent explicit equivalent-proof rules. Savepoint rollback may discard writes, but must retain proof-relevant read dependencies. The committed change journal covers old and new keys for row changes, including non-key writes affecting results and metadata schema changes. A read of catalog-backed constraints also fences affected metadata. Pin retained evidence under declared budget and duration; expired pins and unavailable coverage refuse rather than assume no conflicting change.

At serialized decision under the writer fence, freeze private staging, recheck scope, epochs and ordinary write-write/constraint obligations. Compare complete changes in (S,current frontier] against read footprints. Old OR new range intersection conflicts, including key movement in/out. Intersections on typed half-open ranges use exact registered comparators. If safe, admit authoritative WAL decision. If conflicting or unprovable before any decision, return SerializationRetry (or explicit unavailable/budget reason) and require fresh cut. If a prior decision becomes ambiguous, resolve original scoped operation; never turn unknown durability into a safe retry or false abort. Denied/hidden row effects cannot produce unscoped failure detail.

Acceptance: empty [20,30) and insert 25 conflicts; insert 30 alone does not. 19→21, 29→30 and result-affecting in-range non-key changes conflict. In a disjoint-write guard test at most one overlapping read/write transaction commits write skew. Independently enumerate legal serial histories for small fixtures. Missing journal or changing comparator rejects before marker. Lost durable success returns original outcome when authorized.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | L7: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L9: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L9: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L9: literal candidate | Review context |
| Testing | L13: literal candidate | Review context |
| Acceptance criteria | L13: literal candidate | Review context |
| Traceability | L9: literal candidate | Review context |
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
