---
document_id: "SDB-DOC-544811EAD474585E8EBA"
title: "Native worker lifecycle, bounded memory and exact reduction"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/404-r063-native-worker-lifecycle-and-reduction"
contract_level: 3
design_path: "docs/implementation/404-r063-native-worker-lifecycle-and-reduction.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-544811EAD474585E8EBA-45849332FA"]
referenced_requirement_ids: []
prior_document_sha256: "feb34194f0551e8d60d0d4eb3cb0f320c9d994a6ec6399284f794b4e0a0631ae"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b862ca265fb495226a3c704e9d1e9450cbf42162ef1f1e723902947b021a0b3d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-544811EAD474585E8EBA-45849332FA"]}}
---

# Native worker lifecycle, bounded memory and exact reduction

**Revision 064:** [Protected parallel sort spill](405-r064-protected-parallel-sort-spill.md) defines ephemeral artifact and actual cleanup guards; it is separately opted in and is not generic memory fallback.

**Revision 063 · design only.** Refines [native engine concurrency](402-r061-native-engine-concurrency.md) and [local writer and query qualifications](403-r062-native-concurrent-writer-profile.md). This is a Safe Rust design for existing core, resource, platform and query seams, not a new runtime crate, server dependency or async requirement. Baseline admission and durability guarantees do not change.

## Supervise the operation; workers own no authority

An engine owner creates one TaskScope bound to authenticated scope, operation incarnation, pinned snapshot/catalog/policy, explicit execution profile and parent multi-resource grant. Worker jobs are immutable isolated inputs identified by scope, worker ordinal and nonreusable generation; they can return private completion evidence only. Query coordinator alone can publish results. An SDK, platform scheduler, worker callback, queue order, thread identity or hostname cannot authorize data visibility or a terminal commit. Check native worker support and Safe Rust closure *before* admitting a parallel-required request. A separately selected serial profile may proceed; no implicit downgrade. Prefer safe ownership/immutable shared state and platform-qualified worker supervision; no unsafe Send/Sync, unbounded spawn or executor callbacks inside the owner lock.

Admission/Stop/final-publication arbitration is a short engine state transition. Reserve all required worker/control limits before assignment, including private and merge buffers when complete output is promised. Release that state lock before join, wait, blocking I/O, async wait or custom callback. A worker may enqueue only its bounded private evidence within the already held grant; it must not wait for additional mandatory downstream credits while retaining resources the coordinator needs to release it. If required worst-case scope cannot be reserved or proven for this first profile, refuse parallel execution before external output, or negotiate an independently permitted serial profile.

## Cancellation does not release live memory

Switch Running→Draining at one owner gate: refuse new jobs/publication, signal cooperative cancellation, strip or quarantine private results for retired generations. Observe acknowledged worker quiescence and transfer or release charged buffers, pins and leases exactly once. If a worker persists after deadline, return incomplete/cleanup pending, keep outstanding grant/accounting and supervision; do not detach it as “Closed” or reuse its generation. Treat worker panic, provider unavailability, and explicit caller cancel as separate safe control outcomes; never infer transaction abort from worker failure after durability may have occurred. Existing writer fences and Resolve continue to own that outcome. Previously qualified independent reads do not become stronger because a task drained.

## Exact aggregate completion

The optional first reduction profile starts after range coverage, authorized row selection and grouping semantics are bound. Each part returns exact counts, accumulator and scoped evidence for one expected ordinal, not a client result. Verify one complete part per distinct planned range before publish. Combine exact eligible sufficient statistics under approved budgets without rounding or scheduling-dependent error choices. Fraction/decimal conversion and rounding, if actually required by requested result profile, happen once after reduction; reject unsupported approximate domains or unqualified fallible expressions. Empty/all-null and actual zero remain distinct. Reclaim staged parts only after their ownership transfers. Full candidate rules live in the affected query/numeric companions.

## Acceptance matrix

- Cancel while workers 2 and 0 finish, keep worker 1 blocked with a charged buffer. No output commits; only released charges are reusable. Final accounting returns once after the supervisor observes worker 1 exit. A late generation-1 result cannot reach generation 2.
- Bound memory so merge+worker private totals cannot fit. Refuse before workers can wait for extra credit while holding their leases. A request with adequate grant completes in either finish order; two absent or conflicting part witnesses never form a complete result.
- Partition exact values, including Null, negative, canceling and wide-exponent terms; reverse completion order and compare canonical output, group representative and typed rejection to qualified reference. If an expression's first reference failure cannot be proven independent of scheduling, do not run that parallel path.
- On targets without qualified native worker/thread support, parallel-required admission refuses before task creation. This is not a hard semantic concurrency cap or permission to hide an external worker/backend behind a local-looking API.

These are implementation and verification obligations, not runtime results.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L7: Supervise the operation; workers own no authority | Review section |
| Does not own | L7: Supervise the operation; workers own no authority | Review section |
| Requirements | L9: literal candidate | Review context |
| Invariants | L11: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L25: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L7: Supervise the operation; workers own no authority | Review section |
| Integration | L11: literal candidate | Review context |
| Concurrency | L9: literal candidate | Review context |
| Scalability | L9: literal candidate | Review context |
| Determinism | L25: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | L19: literal candidate | Review context |
| Recovery | L15: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | L9: literal candidate | Review context |
| Testing | L21: Acceptance matrix | Review section |
| Acceptance criteria | L21: Acceptance matrix | Review section |
| Traceability | L9: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-544811EAD474585E8EBA-45849332FA | 21 | evidence_group |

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
| Acceptance evidence | L22–31, Acceptance matrix; L24: - Cancel while workers 2 and 0 finish, keep worker 1 blocked with a charged buffer. No output commits; only released charges are reusable. Final accounting returns once after the supervisor observes worker 1 exit. A late generation-1 result cannot reach generation 2.; existing IDs TEST-544811EAD474585E8EBA-45849332FA | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
