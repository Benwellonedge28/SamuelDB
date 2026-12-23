---
document_id: "SDB-DOC-86737589B4151D055095"
title: "Rust contract: crates/samueldb-resource/src/admission.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 15
package_revision: 215
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-resource/src/admission.rs"
contract_level: 4
design_path: "crates/samueldb-resource/src/admission.contract.md"
implementation_path: "crates/samueldb-resource/src/admission.rs"
parent_contract: "docs/implementation/crates/resource.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-86737589B4151D055095-9E73E878F3","REQ-86737589B4151D055095-53D0C7ED15","REQ-86737589B4151D055095-R147-01","REQ-86737589B4151D055095-R147-02","REQ-86737589B4151D055095-R155-01","REQ-86737589B4151D055095-R156-01","REQ-86737589B4151D055095-R157-01","REQ-86737589B4151D055095-R157-02","REQ-86737589B4151D055095-R161-01","REQ-86737589B4151D055095-R162-01","REQ-86737589B4151D055095-R164-01","REQ-86737589B4151D055095-R166-01","REQ-86737589B4151D055095-R171-01","REQ-86737589B4151D055095-R172-01","REQ-86737589B4151D055095-R175-01","REQ-86737589B4151D055095-R182-01","REQ-86737589B4151D055095-R190-01","REQ-86737589B4151D055095-R215-01"]
test_ids: ["TEST-86737589B4151D055095-2B1D6194EB","TEST-86737589B4151D055095-26D6E1D23B","TEST-86737589B4151D055095-R147-01","TEST-86737589B4151D055095-R147-02","TEST-86737589B4151D055095-R155-01","TEST-86737589B4151D055095-R156-01","TEST-86737589B4151D055095-R157-01","TEST-86737589B4151D055095-R157-02","TEST-86737589B4151D055095-R161-01","TEST-86737589B4151D055095-R162-01","TEST-86737589B4151D055095-R164-01","TEST-86737589B4151D055095-R166-01","TEST-86737589B4151D055095-R171-01","TEST-86737589B4151D055095-R172-01","TEST-86737589B4151D055095-R175-01","TEST-86737589B4151D055095-R182-01","TEST-86737589B4151D055095-R190-01","TEST-86737589B4151D055095-R215-01"]
referenced_requirement_ids: ["F02","F05","P050","P099"]
prior_document_sha256: "58cc37009613b4ba2ba43b58e8b91efa921b3ee7f3018b41e5b401e924b02479"
source_revision: "Rev145"
coverage_status: "Q0-ORDER1 proposal; baseline unchanged"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f6bfac1ce7f97b54e52038b8139b99f75e5463d4da75695aa1921e2a186563b8"
paired_requirement_tests: [{"requirement":"REQ-86737589B4151D055095-R147-01","test":"TEST-86737589B4151D055095-R147-01","status":"NotRun"},{"requirement":"REQ-86737589B4151D055095-R147-02","test":"TEST-86737589B4151D055095-R147-02","status":"NotRun"},{"requirement":"REQ-86737589B4151D055095-R155-01","test":"TEST-86737589B4151D055095-R155-01","status":"NotRun"},{"requirement":"REQ-86737589B4151D055095-R156-01","test":"TEST-86737589B4151D055095-R156-01","status":"NotRun"},{"requirement":"REQ-86737589B4151D055095-R157-01","test":"TEST-86737589B4151D055095-R157-01","status":"NotRun"},{"requirement":"REQ-86737589B4151D055095-R157-02","test":"TEST-86737589B4151D055095-R157-02","status":"NotRun"},{"requirement":"REQ-86737589B4151D055095-R161-01","test":"TEST-86737589B4151D055095-R161-01","status":"NotRun"},{"requirement":"REQ-86737589B4151D055095-R162-01","test":"TEST-86737589B4151D055095-R162-01","status":"NotRun"},{"requirement":"REQ-86737589B4151D055095-R164-01","test":"TEST-86737589B4151D055095-R164-01","status":"NotRun"},{"requirement":"REQ-86737589B4151D055095-R166-01","test":"TEST-86737589B4151D055095-R166-01","status":"NotRun"},{"requirement":"REQ-86737589B4151D055095-R171-01","test":"TEST-86737589B4151D055095-R171-01","status":"NotRun"},{"requirement":"REQ-86737589B4151D055095-R172-01","test":"TEST-86737589B4151D055095-R172-01","status":"NotRun"},{"requirement":"REQ-86737589B4151D055095-R175-01","test":"TEST-86737589B4151D055095-R175-01","status":"NotRun"},{"requirement":"REQ-86737589B4151D055095-R182-01","test":"TEST-86737589B4151D055095-R182-01","status":"NotRun"},{"requirement":"REQ-86737589B4151D055095-R190-01","test":"TEST-86737589B4151D055095-R190-01","status":"NotRun"},{"requirement":"REQ-86737589B4151D055095-R215-01","test":"TEST-86737589B4151D055095-R215-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-resource/src/admission.rs

**Revision 045 P050:** [Candidate refinement](../../../docs/implementation/288-p050-tenant-resource-abuse-controls.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-resource/src/admission.rs` · **Owner:** [resource authority](../../../docs/implementation/crates/resource.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../../docs/implementation/features/F02.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Requested profile, required resources and current epoch yield an admitted scoped grant or classified refusal.

This file operates inside the resource boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate scope and current policy, then atomically reserve all dimensions, leaving separately reserved recovery capacity unavailable to normal clients.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Invalid epoch, cancellation or exhausted dimension leaves no partially admitted operation or grant.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Fill the client queue and confirm a qualifying recovery request still receives its protected capacity.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V all-or-none grant (R060)

Pin exact approved scope, policy generation, profile, grant identity and monotonic deadline. Admit a checked nonnegative vector under one owner decision by comparing each parent and child dimension with cap minus current held/resident usage. Unsupported profile/stale scope refuses before expensive decoding; thresholds are granted resource policy, not semantic limits. Check overflow before using host width. Failure in any dimension writes no partial counters; invalid scope reveals no protected resource inventory. No G1-V grants for recovery/WAL or other capabilities. Fixture parent memory/output caps 10/4; request 6/5 refuses untouched, then 6/4 succeeds. Concurrent memory requests 6 and 6 cannot both hold under 10. Replayed cleanup cannot give another request extra room.

## Native worker admission (R063)

Design operation AcquireWorker(parent grant, operation/ordinal/generation, exact resource vector) atomically validates scope, deadline, active generation and every aggregate/child limit. Reserve worker slot, bounded execution/scratch, output transfer and necessary pin before spawn. Parent remains alive until all child leases resolve; a spawn failure returns only its unused provisional grant once. No detached work, hidden retry/job queue or unapproved serial substitution. If new admission races drain, result is either a registered in-generation worker included by drain or a no-effect refusal. Fixture capacity 2, third request refused with zero job allocation; failure to spawn one returns one reservation, not two.

## Generation-bound cancellation and effect resolution (R075)

On cancellation before engine handoff release only the reserved-but-untransferred grant. After handoff exact owner retains debits until verified drain, disposal or qualified transfer. Detached work and transport ACK alone cannot reduce usage.

## Cache generation and waiter ownership (R078)

Before joining a cache fill validate exact tenant/authority/artifact key, current authorization view and resource group. Followers reserve separate response/pin allowance; queue refusal leaves the ordinary authoritative read eligible, if qualified. Never use a shared flight to borrow another caller's grant.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M05-028](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-028), [M05-029](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-029), [M05-030](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-030), [M05-031](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-031), [M05-032](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-032), [M05-033](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-033), [M05-034](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-034), [M05-035](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-035), [M05-036](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-036), [M05-037](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-037), [M57-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-003).

On resource refusal preserve exact requested semantics and never deliver capped output as full success. Validate optional approximate or bounded editions explicitly before work; no adaptive switch to rounding, record omission, smaller graph scope or partial commit on exhaustion. Trigger refusal at the last required decoded field and verify no valid-looking partial typed output.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: authorized operation basis, estimate or approved incremental plan and active parent grant. Output: one scoped reservation or typed pre-effect refusal. Compare enclosing frame shape and observed cost first; do not decode expensive inner content when budget refuses. Successful G1-V publication requires successor root plus retained predecessor capacity. Fixture one-short grant fails without inspecting hidden inner bytes or changing root/generation.

## Paired interface R090 · F05

[Integration rule F05](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f05) · [Counterpart](../../../crates/samueldb-transaction/src/manager.contract.md).

F05 producer for transaction/src/manager: return exactly one scoped admission reservation with owned category counters and generation or typed refusal, not transaction authority. Reserve before instantiating a writer; passing resource tests cannot mint additional writer. Fixture budget fits two stages individually but a second concurrent G1-V writer still must not admit.

## Implementation acceptance R096-ROOT-09

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C09. Under one parent grant 14, attempt independent child reservations of 8 each at same pre-effect gate. Only one can acquire 8; losing attempt cannot borrow from published root or count as zero-cost success. Return first reservation under valid release and reattempt losing request with fresh admission; observe two independent authorizations without exceeding the parent cumulatively at any instant.

## End-to-end schedule R099-T03-1

[Implementation schedule T03](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t03) · [Step 2](../../../crates/samueldb-transaction/src/manager.contract.md#end-to-end-schedule-r099-t03-2) · [Step 3](../../../crates/samueldb-transaction/src/state.contract.md#end-to-end-schedule-r099-t03-3). Documentary acceptance only; not executed.

T03 · Step 1 of 3. Fixture local G1-V sole writer, capacity 10 and two requested privately scoped stages A and B, each needs 4. Budget permits each independently but is not writer arbitration. Hold isolated provisional grants while fixing exact scope and safe release path; don't treat a successful quota admission as a write permit.

## G1-V first-build evidence R102

[First-build evidence gate](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

Derive a positive and calibrated one-unit-short reservation branch from explicit synthetic grant dimensions rather than measured allocation timing. Under shortage require typed resource refusal prior to candidate publication, with no writer/root acquisition beyond already-owned scope; on a separate qualified retry record requested, effective and actually reserved units. Unknown budget math or overflow must fail closed, never become zero estimated cost or implicit partial success.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Take the requested dimensions and current qualified profile/policy from their owners before creating any scoped grant. Reserve all required dimensions as a single admission or fail with no partial capacity, then return only the request's bounded grant to its caller. Quota success is not a write lease; the transaction manager still arbitrates a writer independently.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

When all required dimensions and current scope qualify, bind the all-or-none scoped grant; if the last dimension fails after tentative checks, unwind those tentative holds before refusal. If cancellation is delayed until a successor owns a different grant, the stale cancellation affects only the retired attempt. New budget acquisition permits a fresh request at that boundary, never a writer lease or replay of durable effects.

## Master clause reconciliation R119 M36-005

[Pinned master clause M36-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2357-L2357) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m36-005). Reviewed-partial; design only, runtime NotRun.

The resource owner validates all dimensions under current scope and returns an all-or-none bounded grant; it does not choose a physical plan or rewrite a query to fit. One exceeded dimension refuses without preserving tentative grants or hiding uncaptured charges. Eligibility to reserve capacity confers no engine transaction or role authority.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

G1-V cannot ship without rollback of tentative holds when any configured dimension denies admission, observed alongside private effect count and exact scope. Resource success never proves writer entitlement. If an exhausted dimension is silently replaced by a fallback or forces partial public effect, leave profile unqualified rather than hiding the requested bound.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Resource's direct internal dependency is shared error, not query or transaction. Accept the caller's typed dimensions and applicable scope evidence; return a bounded grant or refusal, not an execution plan, isolation choice or native writer lease. Reject an unproved dimension before effects; moving optimization or lock arbitration into admission would create a second authority.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-RS18: Supply a syntactically valid request with insufficient tenant grant to begin expensive work, then an identical request with adequate owner-authorized grant. Compare provider/work hooks and reservation ledger: refused path emits no effect or escalation; success charges only the valid scope. A capability-present result alone never grants admission.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-RES-001

**Parent plus child budget.**

- **Input and exact expected result:** In a synthetic policy a parent has 96 free bytes and the child requests 64 then a sibling requests 40 while the first still owns 64. The distinct first request can reserve; the second cannot while only 32 remain. Independently count the two admission decisions.
- **Scope, failure and reviewer evidence:** Treat fixture byte budgets as physical admission, never a numeric digit limit. Retain parent and child debit traces; denied admission does not consume sibling or global grant.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L105: Dependency and authority boundary R126 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L81: Build prerequisites and handoff R108 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L51: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L1: Rust contract: crates/samueldb-resource/src/admission.rs | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L87: Failure decisions R112 | Review section |
| Serialization | L55: literal candidate | Review context |
| Compatibility | L99: Release qualification relevance R122 | Review section |
| Observability | L75: G1-V first-build evidence R102 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-resource/src/admission.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-86737589B4151D055095-9E73E878F3 | 14 | requirement_group |
| REQ-86737589B4151D055095-53D0C7ED15 | 19 | requirement_group |
| TEST-86737589B4151D055095-2B1D6194EB | 24 | evidence_group |
| TEST-86737589B4151D055095-26D6E1D23B | 111 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Input: requested operation/profile, caller-supplied authorized scope, effective budget/epoch, cancellation/deadline and required dimensions. Output: admitted Grant plus owned holds or explicit no-admission result.

Controlling sources: [G1-V resources/errors/CV1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../../../docs/implementation/02-core-api-identities.md) · [profile and budget policy](../../../docs/implementation/01-profiles-and-defaults.md) · [G1-V independent fixtures](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [owning crate contract](../../../docs/implementation/crates/resource.md) · [budget boundary](budget.contract.md) · [reservation boundary](reservation.contract.md) · [priority boundary](priority.contract.md) · [backpressure boundary](backpressure.contract.md).

### Normative behaviour and paired acceptance

**REQ-86737589B4151D055095-R147-01.** MUST validate scope/required profile and cancellation before consuming protected payload; check observable envelope and reserve all dimensions atomically before materializing input. Distinguish denied/unsupported, Deadline/cancel and ResourceExhausted. Never infer invalid inner bytes when reserve refuses.

**TEST-86737589B4151D055095-R147-01 (NotRun; verifies REQ-86737589B4151D055095-R147-01).** Given denied scope and oversized payload, deny before inspecting bytes. Given valid scope and valid envelope whose declared length exceeds budget, ResourceExhausted and zero partial reservation. Cancellation before reserve leaves no grant.

**REQ-86737589B4151D055095-R147-02.** MUST preserve protected recovery/security grant lane and verify currently authorized policy separately from priority. Ordinary work cannot consume reserved maintenance capacity; qualifying recovery still needs its own scope and limits. Recheck current grant/cancel at publication by owning operation, not by implicit grant renewal.

**TEST-86737589B4151D055095-R147-02 (NotRun; verifies REQ-86737589B4151D055095-R147-02).** Client lane cap 8, maintenance lane cap 2; clients fill 8 and request 1 more. Last client refused; an authorized maintenance request 2 may succeed, unauthorized maintenance request denied. Compare independent lane counters; no cross-lane spill.

### Applicability, inherited policy and residual decisions

Admission does not grant auth, writer fence, transaction durability, schema permission or actual physical allocation; it consumes authoritative scope evidence.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** Precise policy of maintained lanes and backpressure timing must be qualified for profile, not hard-coded globally.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.


## Revision 155 — G1-V semantic reconciliation

G1-V all-or-none admission is limited to the admitted local volatile operation family. The general maintenance/recovery lane and its R147-02 fixture apply only under an independently qualified profile admitting those effects; G1-V has no WAL, protected custody, persistent recovery or background maintenance authority. Idle capacity or a reserved lane cannot convert a required later capability to an admitted volatile operation. No such provider or recovery resource should be opened to classify an unsupported G1-V request.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [capability.contract.md](../../samueldb-core/src/capability.contract.md).

**REQ-86737589B4151D055095-R155-01.** G1-V admission MUST reject a required WAL/recovery/protected capability even if all requested resource dimensions fit and another profile's maintenance lane has idle quota.

**TEST-86737589B4151D055095-R155-01 (NotRun; verifies REQ-86737589B4151D055095-R155-01).** NotRun: Set available local memory 16 and a synthetic unused maintenance allowance 2 without qualification of that lane for G1-V. Request durable recovery with one unit of work and sufficient memory; assert unsupported, unchanged held counters, no WAL/recovery/key provider opens. Separately admit a valid local operation within its own scope; no capacity transferred from maintenance.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

Use budget's exact checked u64 dimensions and injected monotonic nanosecond clock. Grant admission validates native precedence from error_code before payload: trusted scope/profile, clock, cancellation then lifetime/deadline, charged observable header and exact extent proof, conservative body/work reservation. Construct all-or-none parent/child held capacity and exact private reservation identity under resource owner; no caller-constructed or duplicate charge-bearing grant. Before an admitted allocation reserve approved conservative logical capacity, then verify actual capacity where observable; excess cannot publish and remains owned/charged until disposed. No promise of physically catchable host OOM. Recovery/maintenance and hosted auth remain disabled. A resource grant is not writer ownership; transaction manager must arbitrate exclusive writer separately.

Controlling design references: [budget.contract.md](budget.contract.md) · [reservation.contract.md](reservation.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [manager.contract.md](../../samueldb-transaction/src/manager.contract.md).

**REQ-86737589B4151D055095-R156-01.** A grant MUST reserve all dimensions atomically under checked owner accounting before allocation and never be mintable from copied public shape or from a quota observation.

**TEST-86737589B4151D055095-R156-01 (NotRun; verifies REQ-86737589B4151D055095-R156-01).** NotRun: With memory 8 and output 4, admit request 6/4 once, then duplicate recorded grant label externally or request another 3/1; reject with no owner capability and held vector unchanged. Revoke/drop original and observe exact restoration once. Pre-allocation spy confirms no allocation without reserved capacity.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

The pre-held conservative logical capacity reservation, exact private allocation identity and observed actual returned capacity are distinct. A try_reserve_exact result with observable capacity beyond pre-held bound is unqualified private excess, not an enlarged authorized grant or a claim that the extra capacity was already granted. Record measured excess separately; immediately refuse adoption/use or publication of the allocation, keep the reserved ticket and actual owned allocation protected pending disposal, and acknowledge grant return only after disposal. Do not allocate additional compensating storage or silently broaden budget to report success. Any true transient host allocation/allocator overhead beyond logical reservation cannot be called a guaranteed physical cap; the profile promises no publication beyond admitted logical measured capacity and no premature release. Provider's final mutex installation transfers the same prequalified nonduplicable root capacity ticket, prepared-stage owner to current-slot owner; no second charge, new allocation or unlock/re-reserve race at switch, no refund before actual detachment/disposal. Scope/capacity kind/identity mismatch refuses before switch; existing owner ticket stays with old stage for proven cleanup.

Controlling design references: [reservation.contract.md](reservation.contract.md) · [accounting.contract.md](accounting.contract.md) · [store.contract.md](../../samueldb-storage-memory/src/store.contract.md) · [engine.contract.md](../../samueldb-storage-memory/src/engine.contract.md).

**REQ-86737589B4151D055095-R157-01.** Measured private excess capacity MUST be separately recorded and refused, without expanding the admitted grant or refunding the held reservation before disposal.

**TEST-86737589B4151D055095-R157-01 (NotRun; verifies REQ-86737589B4151D055095-R157-01).** NotRun — Fixture allocator reports capacity 17 after approved logical bound 16. The object is neither used nor installed; record held 16 and refused measured 17, retain original ticket until deallocation, then refund once. Existing live root accounting unchanged.

**REQ-86737589B4151D055095-R157-02.** An installed root MUST take over exactly the already qualified reservation ticket, not release and reacquire credits or duplicate grant ownership at final swap.

**TEST-86737589B4151D055095-R157-02 (NotRun; verifies REQ-86737589B4151D055095-R157-02).** NotRun — Prepare candidate with ticket T and capacity 32, exhaust all remaining budget, then fully qualified switch; T moves to new current slot once with no additional reserve. Inject same-size different ticket T2 and reject before switch, preserving T.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

This applies only to the D1C-ID1 mode3 draft; existing G1-V and mode1/2 behaviour, graph, bytes, IDs and authority remain unchanged. Local injected fixtures are design evidence only.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md).

**REQ-86737589B4151D055095-R161-01.** Admission MUST require both prospective evidence dimensions and transient append dimensions before submission; a failure in either MUST NOT silently borrow from the other or create an admitted reservation.

**TEST-86737589B4151D055095-R161-01 (NotRun; verifies REQ-86737589B4151D055095-R161-01).** NotRun: Supply capacity for frame buffer and I/O but deny retained count budget; no provider write, issued ID, or retained charge. Previously held independent reservation remains untouched.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 candidate only, read-only synthetic scope. Preserve mode2, G1-V and source ID1 profiles, bytes, IDs, ownership and independently scoped authority. No new runtime/physical qualification.

Controlling design references: [76-d1c-backup-cut-and-publication.md](../../../docs/implementation/76-d1c-backup-cut-and-publication.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-86737589B4151D055095-R162-01.** Capture MUST reserve admitted read/pin inventory and bounded staging/verification resources separately, refusing before output when required coverage cannot be held without dropping evidence.

**TEST-86737589B4151D055095-R162-01 (NotRun; verifies REQ-86737589B4151D055095-R162-01).** NotRun: With intact source archive cut and available buffers, deny source member-pin admission. Report typed resource refusal and no written capsule or released existing pin.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

Separate opt-in G1-V typed reference query only; existing G1-V API and selectors are unchanged. Admission MUST account input validation, bounded traversal and private result staging within the scoped query budget; no spill, unbounded continuation or partial output when budget is exhausted. No executable code or production activation.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-86737589B4151D055095-R164-01.** Admission MUST account input validation, bounded traversal and private result staging within the scoped query budget; no spill, unbounded continuation or partial output when budget is exhausted.

**TEST-86737589B4151D055095-R164-01 (NotRun; verifies REQ-86737589B4151D055095-R164-01).** Set budget enough to read two of three rows but not finish/retain output; return ResourceExhausted with zero result rows, no spill and release all transient reservations.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 166 — Architecture and owner boundary reconciliation

G1-V-Q0 scoped design: use the original move-only Resource RequestGrant as the query attempt budget. Before access, reserve attempt registration separately from transient candidate traversal/predicate work and separately from the final owned result backing. The registration charge lasts through finish/abort even if scan-child custody drains first. Admit increments to bounded result backing before allocation/copy, without deciding whether the query may disclose. A reservation belongs to one exact attempt and cannot be made reusable by expiry, closing its sibling scan, or matching an amount on another reservation. If parent budget cannot cover the attempt and retained result simultaneously, refuse; no spill, larger untracked backing or visible partial result. No additional path, provider or alloc API is selected.

Controlling design references: [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [reservation.contract.md](reservation.contract.md).

**REQ-86737589B4151D055095-R166-01.** Admission MUST reject charge borrowing from an unrelated attempt or closed scan and keep the original registration charge through final transfer or cleanup.

**TEST-86737589B4151D055095-R166-01 (NotRun; verifies REQ-86737589B4151D055095-R166-01).** NotRun: hold original Attempt A and scan S, allocate charge R under A, drain S then try to consume equal-valued charge from B. Finish refuses foreign B; A retains only its own result and attempt metadata until the authorized finish or abort.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Restricted proposed typed one-source global reduction using original Q0 and sole Core final gate. No new authority, grouping, HAVING, spill, remote, join, SQL adapter, format or runtime activation claimed here. AGG0 does not admit filters or policy transformation operators; immutable local row visibility and deny-before-scan still apply.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [budget.contract.md](budget.contract.md) · [reservation.contract.md](reservation.contract.md) · [accounting.contract.md](accounting.contract.md).

**REQ-86737589B4151D055095-R171-01.** Global typed reduction admission MUST bind one registered Q0 attempt and reserve work and backing separately for private fixed selection of accumulators, reached typed value copies, arithmetic/comparison scratch and one completed result envelope. A valid empty-input identity still needs a real authorized scan and funded one-row output; do not borrow an unrelated grant, spill, or treat zero effective capacity as zero rows.

**TEST-86737589B4151D055095-R171-01 (NotRun; verifies REQ-86737589B4151D055095-R171-01).** NotRun: Grant supports complete scan and no remaining output reservation for typed empty source: typed resource refusal, no emitted zero/NULL row. A fresh properly funded attempt yields one admitted row; no spill callback occurs.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Proposed agg0-grouped/GROUP0 only: one admitted local typed nullable Integer grouping field; CountRows, CountField and SumInteger semantics belong to Query. Full exact ascending Integer groups then typed Null, one original scoped Q0 result only. No WHERE, spill, parallelism, SQL text, AUTH1/provider activation, index, formats or source changes.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [budget.contract.md](budget.contract.md) · [estimate.contract.md](estimate.contract.md) · [reservation.contract.md](reservation.contract.md) · [accounting.contract.md](accounting.contract.md).

**REQ-86737589B4151D055095-R172-01.** GROUP0 admission MUST bind one registered original Q0 attempt and reserve the checked next group entry, owned exact Integer key or typed-null slot, accumulators, per-insert old/new container overlap, scratch/read work, and pending final order/output backing before growth becomes visible to private reducer state. Accept allocation only after measured capacity is checked against the held ticket; excess allocation remains private, cannot enlarge the grant, and may refuse the whole attempt. No arbitrary group-count cap, spill or retry as global aggregate.

**TEST-86737589B4151D055095-R172-01 (NotRun; verifies REQ-86737589B4151D055095-R172-01).** NotRun: An input requires a new key and container growth; allocation reports capacity above held retention despite requested capacity fitting. Reject the whole aggregate, preserve original accounting through disposal and emit no earlier group, context, or partial set.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 175 — Immutable source admission for U1-F

Admit the synthetic factory, actual requested mode, independently supplied expected roles, measured source backing and next work unit as different checks. No larger copy is allowed on the basis of declared span. Ineligible source class or refused grant may not be retried implicitly via live filesystem, unrelated snapshots, a digest-only result or zero-sized default.

Controlling design references: [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [budget.contract.md](budget.contract.md) · [reservation.contract.md](reservation.contract.md) · [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md).

**REQ-86737589B4151D055095-R175-01.** U1-F admission MUST refuse unbounded copy, unproven source class and late substitutions rather than moving requests to another source.

**TEST-86737589B4151D055095-R175-01 (NotRun; verifies REQ-86737589B4151D055095-R175-01).** Use a valid synthetic inventory whose declared backing would fit but underlying allocation capacity exceeds the admitted host grant. Return bounded refusal with original source ownership intact.


## Revision 182 — U1-F exact per-file implementation handoff

U1-F admission combines already explicit fixture selection, external scope/role expectation, trusted synthetic source custody and the scoped request for Resource. The Resource grant bounds access but cannot prove the selected format, source generation or archive validity. Do not derive any of those from a manifest, path or adequate budget.

Controlling design references: [main.contract.md](../../../apps/samueldb-archive-verify/src/main.contract.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [budget.contract.md](budget.contract.md) · [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-86737589B4151D055095-R182-01.** Admission MUST refuse absent or wrong-attempt authorized source identity or unavailable grant before recording resource authority, allowing parser dispatch, or creating a held ticket.

**TEST-86737589B4151D055095-R182-01 (NotRun; verifies REQ-86737589B4151D055095-R182-01).** same exact synthetic bytes under two independent source owners; present one admitted grant with the other owner. Refuse without reading bytes and without charging an unrelated grant.


## Revision 190 — Proposed Q0-ORDER1 measured logical backing

Pre-hold separate original entitlement for stage, value children, permutation buffers, projection metadata and result children, plus original work/attempt obligations. A subreservation of a held pool reduces that pool available balance; do not duplicate parent charge or treat reserved-but-unassigned balance as actual allocation. Before each child allocation check owner-local extent and bound against the remaining pool and settle actual observable capacity before adoption. Returned excess is private unadmitted backing, never a larger acquired grant. Only unused confirmed entitlement and disposed backing return once.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [memory.contract.md](../../samueldb-platform/src/memory.contract.md) · [accounting.contract.md](accounting.contract.md) · [reservation.contract.md](reservation.contract.md) · [budget.contract.md](budget.contract.md).

**REQ-86737589B4151D055095-R190-01.** Admission MUST avoid double spending held capacity and must not silently enlarge the original order attempt grant.

**TEST-86737589B4151D055095-R190-01 (NotRun; verifies REQ-86737589B4151D055095-R190-01).** O-42: reserve child pool 12 logical units and adopt children measured 5,7; additional child of 1 refuses despite identical key/value content.


## Revision 215 — Shared synthetic cell

**REQ-86737589B4151D055095-R215-01.** Resource MUST own the explicit synthetic clock cell that can be borrowed by independently bound owners without sampling a detached timestamp. Preserve existing u64::MAX unavailable sentinel; Acquire/Release atomic access is bounded and nonallocating. ClockState compares actual observations at the existing owner decision boundary and refuses regression, unavailability and exact deadline. No qualification of physical host clock is implied.

**TEST-86737589B4151D055095-R215-01 (NotRun for full acceptance; scoped evidence below).** Local admission::tests::shared_synthetic_clock_reads_latest_observation passed; actual new observation 8 from a scoped thread was read by original alias and rejected at exact deadline, then unavailable/fenced remained unavailable. Real platform clock qualification and exact Transaction→Core owner-bound clock accessor NotRun.

This candidate retains all previous contract text and leaves broader maturity, runtime and provider approval unchanged. No public Q0 path, format, durable profile, dependency or remote change is asserted.
