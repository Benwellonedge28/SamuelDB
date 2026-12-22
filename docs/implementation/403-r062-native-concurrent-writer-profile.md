---
document_id: "SDB-DOC-6DF73742CF87B500C0D1"
title: "Native local concurrent writers: admission, validation and retry"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/403-r062-native-concurrent-writer-profile"
contract_level: 3
design_path: "docs/implementation/403-r062-native-concurrent-writer-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P021"]
prior_document_sha256: "de783de216c922ad600cb4e46f39959a37abd96d1552391b2e5d05bb6c86b1c5"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "88ad3c78551e2277f5c8c676d2642e90f73b2e824e414e33c80cdba9fa2ec8ba"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Native local concurrent writers: admission, validation and retry

**Revision 063:** [Bounded native worker lifecycle](404-r063-native-worker-lifecycle-and-reduction.md) defines resource and result publication proofs; writer decision and retry authority remain unchanged.

**Revision 062 · design only.** Candidate `LOCAL-OCC1` sharpens the optional concurrent-write design from [native engine concurrency](402-r061-native-engine-concurrency.md) and [P021](205-p021-serializable-predicate-conflicts.md). It uses Safe Rust ownership and engine-local synchronization on a qualified target. The base embedded profiles keep one active writer and independent concurrent readers. No wire ID, persistent format bit or code is assigned here.

## Supported first lane

One store incarnation, one catalog/type/comparison authority, one commit/durability domain and bounded exact typed row/KV writes. Multiple uniquely mutable writer handles may hold private overlays concurrently. Each handle binds admitted snapshot S, current authority/descriptor generations and grants; it reads its own overlay plus base snapshot. It never sees another writer's private state. DDL, user-defined external effects, cross-shard writes and unsupported dependency discovery refuse in this lane. An admitted DDL operation elsewhere must share the commit authority and make incompatible outstanding bindings fail before a new terminal.

| Operation phase | Engine-owned contract |
|---|---|
| Begin and stage | Negotiate exact concurrent-write guarantee and safe host support. Reserve pin and per-writer private grant; no implicit scheduling to the one-writer profile. Validate against exact pinned catalog. For every write, including blind Put, capture original key-version/absence evidence from S. Repeated same-key stages change only the final private intent, never original witness. |
| Read and scan | Register complete result-relevant dependency before exposing rows, empty result, cursor or completion. Exact point and half-open ranges include absent keys, predicate/order/limit dependencies and constraints. If narrower scope is unprovable, bind explicit conservative whole-object fence within budget or refuse. Cancel or close of an observed cursor does not forget source evidence. |
| Seal and queue | Seal owned immutable intent, original scope/digest and full evidence. Enqueue on bounded native coordinator under grant; time and queue order determine who may attempt first, not default isolation or winner by timer. Recheck generation and cancellation before exchanging staged budget for decision lease. |
| Validate and decide | One decision lane captures authoritative current H. Under exact same writer/authority ordering compare base versions and required old/new key effects in complete gap-free journal (S,H]. Validate current catalog, policy, uniqueness and other admitted typed constraints under full result-relevant scope. Missing evidence refuses; an absence→presence→absence sequence is still conflict if its interval touches a required key. |
| Persist and publish | Freeze regenerated physical append evidence for accepted effect without changing original logical operation identity. The decision lease prevents a different writer advancing H between validation and terminal admission; no shared root guard is held across I/O. Publish coherent data/catalog/frontier and matching scoped outcome only from verified terminal proof. Release/persist validation footprint as required, return original receipt on resolved replay. |

## Proof life and visibility

Record exact journal store/incarnation and generation, half-open frontier proof S-exclusive/H-inclusive, comparator/descriptor fingerprint and immutable lease/coverage. Keep it alive through terminal admission, with final ownership/policy check; older generation or missing journal cannot be grandfathered. Transaction predicate reads conservatively retain original dependencies after closing/canceling a cursor, including any retained evidence across a separately qualified savepoint. Lack of a scan result is not evidence of no read. Pinned reader acquisition uses a short root boundary; serialized decision order does not serialize all data preparation or old-reader traversal.

## Outcomes and deterministic acceptance

- Work before terminal with verified proof of no effect may return a precise resource/conflict/canceled refusal and explicit retry advice. Obtain a fresh snapshot for a fresh attempt; original key/digest may only be used within the existing retry rules. After an invoked terminal write or ambiguous barrier, fence authority and resolve original identity; do not automatically submit a new mutation or report abort.
- Two private writers on disjoint keys can both succeed. On same key both starting at absent v0, only one commits; if an intervening operation inserts then erases the key, same-value/absence comparison is insufficient to admit the older write.
- A scan of [20,30) ORDER BY key LIMIT 1 emits 27; cursor closes, transaction stages disjoint write. Concurrent insertion 24 still conflicts at validation even though 24 was not observed. Insertion at 30 alone does not cross that bound.
- At validated S→H pause, compact/revoke required journal evidence before final seal, or swap descriptors with same visible name. Refuse stale proof without terminal; if terminal won race, original Resolve is required. No ordering depends on host timestamps, server/SDK ability to serialize calls, or unsafe traits.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L9: literal candidate | Review context |
| Data model | L9: literal candidate | Review context |
| Interfaces | L7: Supported first lane | Review section |
| Behaviour | L25: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L1: Native local concurrent writers: admission, validation and retry | Review section |
| Scalability | L9: literal candidate | Review context |
| Determinism | L28: literal candidate | Review context |
| Resource safety | L25: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L9: literal candidate | Review context |
| Recovery | L1: Native local concurrent writers: admission, validation and retry | Review section |
| Serialization | L21: literal candidate | Review context |
| Compatibility | L9: literal candidate | Review context |
| Observability | L21: literal candidate | Review context |
| Testing | L23: Outcomes and deterministic acceptance | Review section |
| Acceptance criteria | L23: Outcomes and deterministic acceptance | Review section |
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
| Acceptance evidence | L24–31, Outcomes and deterministic acceptance; L26: - Work before terminal with verified proof of no effect may return a precise resource/conflict/canceled refusal and explicit retry advice. Obtain a fresh snapshot for a fresh attempt; original key/digest may only be used within the existing retry rules. After an invoked terminal write or ambiguous barrier, fence authority and resolve original identity; do not automatically submit a new mutation or report abort. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
