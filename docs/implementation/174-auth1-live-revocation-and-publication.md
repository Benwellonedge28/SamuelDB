---
document_id: "SDB-DOC-5A161A783D36240E1A90"
title: "AUTH1: live revocation, atomic effects and streams"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/174-auth1-live-revocation-and-publication"
contract_level: 3
design_path: "docs/implementation/174-auth1-live-revocation-and-publication.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "285450318795c6f8c2c299d69dc7247cccadd01538b59925f5eaba03fb4c9167"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "30d13f15781222f19261571e60a1586dc5ce0a6991afb69e400961b382fa4e67"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# AUTH1: live revocation, atomic effects and streams

**One qualified local authority.** Serialize policy evolution and output admission using the same current epoch/fact fences so there is no check-then-publish interval. Snapshots may preserve data history, not historical access rights. The starting edition invalidates conservatively: any governing version or verified expiry change invalidates the admitted plan, even if policy would currently emit the same results.

| Boundary | Ordered behavior on revocation |
|---|---|
| Bounded query/read | Produce private bounded envelope, then atomically compare grant/current epoch, fact versions, credential expiry and cancellation at publication into an authorized transport queue. If revocation orders first, discard all buffered rows, not just newly denied rows. Release lock before network flush. Output admitted before revocation may still arrive; already admitted bytes cannot be recalled. Transport must limit already admitted queued bytes, and may drop undelivered batches only if its protocol reports that explicitly. |
| Streaming/CDC | Repeat fence for every fully formed batch with grant, cursor state and scoped queue credit. Revocation-first denies next batch. Admission-first permits only that batch; stop or require independent new authorization before later batches. Do not grant the stream lifetime under a one-time decision. Cursor records a verified delivered frontier, not a reusable access capability. |
| Mutation | Use the current internal transaction decision gate for epoch+scope validation at the serialization point, not a separate preflight check. If revoke wins, abort before committing effects. If commit wins, preserve its durable result. Never relabel a committed operation because the client lost rights before reading its receipt. |
| Receipt lookup | Bind original operation ID to tenant, original request scope, and independent current disclosure right. Pending, denied and unknown use the route's non-disclosing behavior; no retry of original effect based only on inability to read it. |
| Policy update | Commit successor and increment non-wrapping generation together; block if storage/role/claim fences cannot prove current ordering. If a policy-authority decision becomes indeterminate, refuse further admissions until resolved by authoritative receipt or known recovery policy. |

Implementation must supply a precise serialization mechanism: for a qualified single-process deployment, security and the transaction coordinator share the tenant publication fence; a publication gate either admits a private immutable envelope in one bounded critical section or refuses. For durable writes serialize final authorization with the durable decision (including P1R1 protected root publication where enabled); policy publication may not leapfrog a reserved decision that is still unknown. Use a qualified serialized decision lane, not an unbounded user callback while a lock is held. An unknown I/O outcome freezes the affected fence until the known decision can safely release it. Never continue competing effects under a guessed decision. Bound waiting/queue capacity; on exhaustion fail closed. A crash restarts with trusted current policy, durable known decisions and no cached grants.

Track plan/schema, policy, role/facts, expiry, cancellation, and store identity in the gate. Epoch advances on any governing state change, including regrant; no ABA revalidation. A grant elsewhere cannot repair a mismatched fact version or an expired local clock basis. Return typed invalid input, denied, authorization unavailable, stale/reauthentication, cancelled, or documented indeterminate classes. Keep adapter mapping nondisclosing and avoid public logs containing rule IDs, hidden counts or credentials. Distinguish advisory current-time estimates from verified expiry evidence. Distributed lease/fencing protocols and physical timing protection are not in this initial profile.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L3: literal candidate | Review context |
| Does not own | L13: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L15: literal candidate | Review context |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | L3: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L13: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L3: literal candidate | Review context |
| Compatibility | L3: literal candidate | Review context |
| Observability | L15: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L15: literal candidate | Review context |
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
