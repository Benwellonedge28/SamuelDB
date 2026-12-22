---
document_id: "SDB-DOC-9D0EE3ACFA09BEEB51F4"
title: "Rust contract: crates/samueldb-resource/src/budget.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 12
package_revision: 186
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-resource/src/budget.rs"
contract_level: 4
design_path: "crates/samueldb-resource/src/budget.contract.md"
implementation_path: "crates/samueldb-resource/src/budget.rs"
parent_contract: "docs/implementation/crates/resource.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9D0EE3ACFA09BEEB51F4-813FFB0E44","REQ-9D0EE3ACFA09BEEB51F4-6D2BA34116","REQ-9D0EE3ACFA09BEEB51F4-R147-01","REQ-9D0EE3ACFA09BEEB51F4-R147-02","REQ-9D0EE3ACFA09BEEB51F4-R156-01","REQ-9D0EE3ACFA09BEEB51F4-R156-02","REQ-9D0EE3ACFA09BEEB51F4-R162-01","REQ-9D0EE3ACFA09BEEB51F4-R164-01","REQ-9D0EE3ACFA09BEEB51F4-R166-01","REQ-9D0EE3ACFA09BEEB51F4-R171-01","REQ-9D0EE3ACFA09BEEB51F4-R172-01","REQ-9D0EE3ACFA09BEEB51F4-R175-01","REQ-9D0EE3ACFA09BEEB51F4-R182-01","REQ-9D0EE3ACFA09BEEB51F4-R183-01","REQ-9D0EE3ACFA09BEEB51F4-R186-01"]
test_ids: ["TEST-9D0EE3ACFA09BEEB51F4-A2E94225D0","TEST-9D0EE3ACFA09BEEB51F4-1865E8E7DD","TEST-9D0EE3ACFA09BEEB51F4-D7459C4D65","TEST-9D0EE3ACFA09BEEB51F4-R147-01","TEST-9D0EE3ACFA09BEEB51F4-R147-02","TEST-9D0EE3ACFA09BEEB51F4-R156-01","TEST-9D0EE3ACFA09BEEB51F4-R156-02","TEST-9D0EE3ACFA09BEEB51F4-R162-01","TEST-9D0EE3ACFA09BEEB51F4-R164-01","TEST-9D0EE3ACFA09BEEB51F4-R166-01","TEST-9D0EE3ACFA09BEEB51F4-R171-01","TEST-9D0EE3ACFA09BEEB51F4-R172-01","TEST-9D0EE3ACFA09BEEB51F4-R175-01","TEST-9D0EE3ACFA09BEEB51F4-R182-01","TEST-9D0EE3ACFA09BEEB51F4-R183-01","TEST-9D0EE3ACFA09BEEB51F4-R186-01"]
referenced_requirement_ids: ["F02","F03","P099"]
prior_document_sha256: "7247e91d6c58d66b2d5adfdfcbf003d66523c9ddc17b24d2ebae639e10b5b9d3"
source_revision: "Rev145"
coverage_status: "Q0-ORDER1 proposal; baseline unchanged"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0efb054cf0a228075db72e0e101a5610e613a4f3c3941b8293e1b074299f19aa"
paired_requirement_tests: [{"requirement":"REQ-9D0EE3ACFA09BEEB51F4-R147-01","test":"TEST-9D0EE3ACFA09BEEB51F4-R147-01","status":"NotRun"},{"requirement":"REQ-9D0EE3ACFA09BEEB51F4-R147-02","test":"TEST-9D0EE3ACFA09BEEB51F4-R147-02","status":"NotRun"},{"requirement":"REQ-9D0EE3ACFA09BEEB51F4-R156-01","test":"TEST-9D0EE3ACFA09BEEB51F4-R156-01","status":"NotRun"},{"requirement":"REQ-9D0EE3ACFA09BEEB51F4-R156-02","test":"TEST-9D0EE3ACFA09BEEB51F4-R156-02","status":"NotRun"},{"requirement":"REQ-9D0EE3ACFA09BEEB51F4-R162-01","test":"TEST-9D0EE3ACFA09BEEB51F4-R162-01","status":"NotRun"},{"requirement":"REQ-9D0EE3ACFA09BEEB51F4-R164-01","test":"TEST-9D0EE3ACFA09BEEB51F4-R164-01","status":"NotRun"},{"requirement":"REQ-9D0EE3ACFA09BEEB51F4-R166-01","test":"TEST-9D0EE3ACFA09BEEB51F4-R166-01","status":"NotRun"},{"requirement":"REQ-9D0EE3ACFA09BEEB51F4-R171-01","test":"TEST-9D0EE3ACFA09BEEB51F4-R171-01","status":"NotRun"},{"requirement":"REQ-9D0EE3ACFA09BEEB51F4-R172-01","test":"TEST-9D0EE3ACFA09BEEB51F4-R172-01","status":"NotRun"},{"requirement":"REQ-9D0EE3ACFA09BEEB51F4-R175-01","test":"TEST-9D0EE3ACFA09BEEB51F4-R175-01","status":"NotRun"},{"requirement":"REQ-9D0EE3ACFA09BEEB51F4-R182-01","test":"TEST-9D0EE3ACFA09BEEB51F4-R182-01","status":"NotRun"},{"requirement":"REQ-9D0EE3ACFA09BEEB51F4-R183-01","test":"TEST-9D0EE3ACFA09BEEB51F4-R183-01","status":"NotRun"},{"requirement":"REQ-9D0EE3ACFA09BEEB51F4-R186-01","test":"TEST-9D0EE3ACFA09BEEB51F4-R186-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-resource/src/budget.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-resource/src/budget.rs` · **Owner:** [resource authority](../../../docs/implementation/crates/resource.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../../docs/implementation/features/F02.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Validated profile limits and restricted child requests yield versioned effective dimension ceilings.

This file operates inside the resource boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep memory, rows, work, I/O, wall duration and retained or spill bytes independently checked before applying per-scope restrictions.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Overflow, negative inputs or an unsupported widening refuse budget construction rather than wrap or saturate.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A 16-MiB parent with a 24-MiB child request never admits 24 MiB, while a spill cap is still independently applied.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## R063 complete-output fan-in reserves coordinator first

For qualified bounded complete parallel results charge disjoint worker scratch/private-output and coordinator merge/terminal envelopes under one effective parent grant. Coordinator reservation cannot be borrowed. Transfer ownership of completed output once under resource authority, without temporary double-charge or uncharged interval. No worker waits for mandatory extra quota while holding resources needed to assemble or close query. Refuse before dispatch if all simultaneously held state cannot fit; use spill or serial only as independently eligible explicit plans. Example grant 100 and two workers 40 each plus coordinator 30 refuses, not deadlock at 20 free; grant 110 admits, and completion-order reversal must leave exact same bytes and final zero temporary holdings.

## Cache generation and waiter ownership (R078)

Cache and fallback read budgets are authenticated and explicit. Exhausted cache eligibility may select independently qualified reference before output; resource exhaustion while computing a result cannot return a cached prefix. Charge both attempts' actual work if fallback is allowed.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M01-019](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-019), [M05-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-003), [M05-004](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-004), [M05-005](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-005), [M05-006](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-006), [M05-007](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-007), [M05-008](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-008), [M05-009](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-009), [M05-010](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-010), [M05-022](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-022).

Interpret budgets as configured execution bounds, not type-theoretic maxima. Meter digit/limb/byte/cardinality/rank costs in appropriate units before narrowing and check overflow and budget exhaustion independently. A valid rational or tensor descriptor that exceeds the selected capacity fails without truncating denominator or dimensions and can qualify under another explicitly admitted grant.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: configured typed parent caps and nonnegative requested quantities over named categories. Output: effective caps/provenance, with no allocation rights yet. Normalize checked units and reject overflow before comparing. A huge numerical exponent costs descriptor magnitude unless an operation requires expansion; a policy denial cannot be bypassed by reclassifying payload as scratch work. Test exact same input with one-byte-smaller output limit against a complete reference run.

## Paired interface R090 · F03

[Integration rule F03](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f03) · [Counterpart](../../../crates/samueldb-platform/src/memory_provider.contract.md).

F03 producer for platform/src/memory_provider: issue bounded capacity policy/availability observation covering authorized owner, layout class and charge category, independent of actual allocation. Fixture finite bytes but unsupported mapped durability yields no authorized mapped reserve. Integer-fit request outside cap cannot leak an allocation attempt.

## Implementation acceptance R096-ROOT-10

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C10. Plan one exact controlled receipt needing 5 retained and 3 scratch simultaneously under effective limit 7. Refuse before output authority even if finished output would fit; with limit 8 reserve, produce allowed result and return scratch independently. Compare checked preallocation versus inferred arithmetic overflow in the same scope; never adjust values or choose approximation as budget recovery.

## End-to-end schedule R100-T01-1

[Implementation schedule T01](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t01) · [Step 2](../../../crates/samueldb-resource/src/backpressure.contract.md#end-to-end-schedule-r100-t01-2) · [Step 3](../../../crates/samueldb-resource/src/accounting.contract.md#end-to-end-schedule-r100-t01-3). Documentary acceptance only; not executed.

T01 · Step 1 of 3. Admit a qualified bounded scan under a parent with 8 held work units and at most two rows of downstream credit; reserve independent resource dimensions. Record cost 2 per produced row before any transmission. Attempt a third row after both credits have been consumed; spare work units are not row credit.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Replay R100-T01 with 8 work units and 2 row credits. Include reservation snapshots by resource dimension before offering, after two rows and at terminal cancellation. The sink independently counts exactly two admissions: a third output with spare work allowance is Fail even if the producer refunds everything. Single aggregate counter is insufficient proof.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Normalize independently checked ceilings from the profile and current owner policy before assigning sub-operations their constrained envelope. Account rows, memory, work, I/O and spill separately, then hand only independently bounded dimensions to reservation. No parent or other scope can be widened, and spare work cannot purchase row credit implicitly.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Under the same current profile, an explicit child envelope that fits all parent dimensions can proceed to reservation. Negative, invalid or widening requests refuse before stage and leave parent capacity and counters intact. Spare work allowance cannot satisfy a row/IO credit deficit, and retry must present a separately valid envelope before charging or sending anything.

## Master clause reconciliation R120 M39-039

[Pinned master clause M39-039](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2514-L2514) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-039). Reviewed-partial; design only, runtime NotRun.

Represent each dimension with independently checked units and current owner restrictions. When a child ceiling is validated, preserve the parent's remaining work, memory and retained-byte values separately, and reject any wide, negative or unknown interpretation before grant. No sum across dimensions can cover a missing requirement from another resource.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V admission requires concrete dimension checks before granting operation work and must refuse a widened child budget without partial holds. If consumption of one dimension silently pays another or budgets coerce an exact result, stop that profile's release. No independent resource setting can enable a stronger profile or convert an estimated allowance into a grant.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Resource has only shared error as a direct internal dependency; accept checked policy/limit inputs instead of importing config, server or security implementations. It bounds work and capacity without deciding exact numeric semantics or query routing. Incompatible units, unproved scope or widening refuses before any grant is published.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-RS15: For a declared finite byte grant test exact fit and one byte above the available amount; separately feed a sum that cannot be represented in the selected counter. Independent integer oracle requires explicit refusal on excess or overflow before allocation, no wrapping, and retained state unchanged. Record that representability edges are not arbitrary semantic data limits.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-RES-002

**Finite counter no wrap.**

- **Input and exact expected result:** In an injected finite-width accounting fixture an unsigned maximum M has 1 byte remaining after a live reservation of M−1; another operation asks for 2. Exact independent addition requires refusal before saturation or wrapped arithmetic, irrespective of numeric input size.
- **Scope, failure and reviewer evidence:** Record the original limit, debit and unchanged new totals. Platforms without the specified test hook must not claim this injection ran; no host integer range becomes a new numerical semantic rule.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L4: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L1: Rust contract: crates/samueldb-resource/src/budget.rs | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L89: Release qualification relevance R123 | Review section |
| Observability | L65: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-resource/src/budget.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-9D0EE3ACFA09BEEB51F4-813FFB0E44 | 12 | requirement_group |
| REQ-9D0EE3ACFA09BEEB51F4-6D2BA34116 | 17 | requirement_group |
| TEST-9D0EE3ACFA09BEEB51F4-A2E94225D0 | 22 | evidence_group |
| TEST-9D0EE3ACFA09BEEB51F4-1865E8E7DD | 65 | evidence_group |
| TEST-9D0EE3ACFA09BEEB51F4-D7459C4D65 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Input: reviewed profile limits, scoped child request, dimension units, policy epoch and deadline. Output: immutable effective ceilings and admitted request shape or typed refusal. Treat unknown capacity separately from explicit zero; physical bytes and work units are not exchangeable.

Controlling sources: [G1-V resources/errors/CV1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../../../docs/implementation/02-core-api-identities.md) · [profile and budget policy](../../../docs/implementation/01-profiles-and-defaults.md) · [G1-V independent fixtures](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [owning crate contract](../../../docs/implementation/crates/resource.md) · [admission boundary](admission.contract.md) · [reservation boundary](reservation.contract.md) · [accounting boundary](accounting.contract.md).

### Normative behaviour and paired acceptance

**REQ-9D0EE3ACFA09BEEB51F4-R147-01.** MUST validate every requested dimension with checked representation, unit and current scope; later restriction narrows, not widens. Compare each dimension independently; an omitted required dimension or unsupported unit cannot be assumed unlimited. Requested greater than parent refuses rather than silently enlarging.

**TEST-9D0EE3ACFA09BEEB51F4-R147-01 (NotRun; verifies REQ-9D0EE3ACFA09BEEB51F4-R147-01).** Parent memory 16 MiB, spill 2 MiB; request memory 24 MiB and spill 1 MiB: no admitted widening. Explicit memory 0 remains zero, missing memory with mandatory dimension refuses; memory 8 MiB / spill 3 MiB also refuses.

**REQ-9D0EE3ACFA09BEEB51F4-R147-02.** MUST preserve pinned effective epoch and deadline in the admitted budget. Config changes affect future admissions or explicit permitted termination; must not retroactively edit a reservation or create hidden holds. This constructor is pure and not allocation.

**TEST-9D0EE3ACFA09BEEB51F4-R147-02 (NotRun; verifies REQ-9D0EE3ACFA09BEEB51F4-R147-02).** Admit epoch 7 under ceiling 16, publish policy epoch 8 limit 8; old grant keeps pinned contract or explicit owner termination; fresh epoch-7 request refused, epoch-8 request observes 8. Count holds unchanged on construction/refusal.

### Applicability, inherited policy and residual decisions

No semantic cap on logical sizes; finite physical budget values are checked representation policy. Actual reservation, OS allocation and root decision belong elsewhere.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** Exact counter representation and duration clock adapter require qualified host review; no fixed unlimited sentinel.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.


## Revision 156 — G1-V semantic reconciliation

First profile concrete resource representation: native checked unsigned u64 logical quantities with distinct dimension units (memory/retained/input/output byte counts, buffered row/count units, work/limb units, nesting depth and duration ticks); dimensions cannot pay one another. No all-ones sentinel or implicit unlimited dimension. Convert host allocation lengths/counts to usize with checked conversion and check arithmetic before conversion/allocation; representation exhaustion refuses ResourceExhausted, not a semantic value rejection. Time domain is an explicitly injected profile-local monotonic u64 nanosecond tick source (not wall date or ambient credential/network time). Capture checked relative duration and add to current tick with checked addition; finite supplied operation deadline and transaction-age deadline where applicable, effective bound at their earlier instant. Refuse if representation fails (ResourceExhausted before effects). Equal tick and deadline counts as expired; a backward/unavailable sample is Unavailable and fences affected attempt/handle before new publication. Store last accepted monotonic sample under owning scoped clock state, not independently per task; later checks use same clock domain. Test time through scripted injected tick source, not sleep. Counters are representational limits on selected host and not database semantic limits, and no scheduler/maintenance capabilities enabled. Final publication uses a current sample from one prequalified bounded nonallocating local clock-read primitive under the publication boundary, not an arbitrary provider callback or stale cached tick. The adapter cannot allocate, acquire unrelated locks, spawn, reenter the gate, issue external I/O, or mutate authority. Deterministic tests supply a preallocated local scripted tick witness. A host adapter unable to prove this property blocks the profile; do not weaken the deadline check. All failures from this final sample are pre-switch.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md) · [admission.contract.md](admission.contract.md) · [accounting.contract.md](accounting.contract.md).

**REQ-9D0EE3ACFA09BEEB51F4-R156-01.** G1-V native budget and monotonic deadlines MUST reject overflow before allocation and use exact checked tick comparison at safe points.

**TEST-9D0EE3ACFA09BEEB51F4-R156-01 (NotRun; verifies REQ-9D0EE3ACFA09BEEB51F4-R156-01).** NotRun: Supply injected tick 100ns and duration 10ns; safe checkpoint at 109 admits, at 110 refuses Deadline given live transaction and no cancel. Supply previously 110 then 109 in same clock domain, assert Unavailable without new publication. Supply tick u64::MAX-1 and duration 2; assert ResourceExhausted, no saturated deadline or hold. Request capacity not convertible to simulated narrower usize, assert typed resource refusal and zero allocation.

**REQ-9D0EE3ACFA09BEEB51F4-R156-02.** Final G1-V deadline check MUST observe current qualified clock evidence at the final safe checkpoint without an external callback or stale sample.

**TEST-9D0EE3ACFA09BEEB51F4-R156-02 (NotRun; verifies REQ-9D0EE3ACFA09BEEB51F4-R156-02).** NotRun: Stage valid successor with clock initial 109 and deadline 110, pause before final gate, inject current 110 into bounded local clock witness, resume. Assert Deadline, old root/frontier, no post-switch allocation/callback and returned private holds; second fresh attempt with eligible sample below deadline can publish.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 candidate only, read-only synthetic scope. Preserve mode2, G1-V and source ID1 profiles, bytes, IDs, ownership and independently scoped authority. No new runtime/physical qualification.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [76-d1c-backup-cut-and-publication.md](../../../docs/implementation/76-d1c-backup-cut-and-publication.md).

**REQ-9D0EE3ACFA09BEEB51F4-R162-01.** Budget MUST check record count, extent length and work dimensions before allocation and at owner safe checkpoints; refusing an exhausted budget MUST NOT truncate the allocation ledger or advertise complete output.

**TEST-9D0EE3ACFA09BEEB51F4-R162-01 (NotRun; verifies REQ-9D0EE3ACFA09BEEB51F4-R162-01).** NotRun: Allow the first of two retained allocation entries, deny remaining budget and require typed incomplete/refused staging, with no publication or pruning of the second entry.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

Separate opt-in G1-V typed reference query only; existing G1-V API and selectors are unchanged. Budget MUST preserve independent read work and retained output charges and release all private staging on late failure or cancellation. No executable code or production activation.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-9D0EE3ACFA09BEEB51F4-R164-01.** Budget MUST preserve independent read work and retained output charges and release all private staging on late failure or cancellation.

**TEST-9D0EE3ACFA09BEEB51F4-R164-01 (NotRun; verifies REQ-9D0EE3ACFA09BEEB51F4-R164-01).** After complete staged evaluation cancel before publication; no result is delivered, all candidate bytes and budget reservations are released, existing lease rules remain unchanged.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 166 — Architecture and owner boundary reconciliation

First Q0 uses explicit work budget and independently tracked live backing. Comparer and projection, including comparisons that produce UNKNOWN or false and emit nothing, consume work as performed; a short-circuited subtree consumes no comparison work. Internal batch reuse may release backing only after the cursor/consumer actually releases that backing. Neither no-match outcomes nor success allow dropping result column metadata charges. Keep scope/cancellation status independent from estimates; resource refusal has no user-visible prefix.

Controlling design references: [executor.contract.md](../../samueldb-query/src/execution/executor.contract.md) · [admission.contract.md](admission.contract.md) · [reservation.contract.md](reservation.contract.md).

**REQ-9D0EE3ACFA09BEEB51F4-R166-01.** Budget MUST account successful and failed reached computations separately from the result-retention charge, and refund only actually released live backing.

**TEST-9D0EE3ACFA09BEEB51F4-R166-01 (NotRun; verifies REQ-9D0EE3ACFA09BEEB51F4-R166-01).** NotRun: use a budget adequate for output but insufficient for required comparisons on a no-match relation. Fail with no complete empty result; under adequate work budget, exactly one complete empty result transfers with charged column metadata.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Restricted proposed typed one-source global reduction using original Q0 and sole Core final gate. No new authority, grouping, HAVING, spill, remote, join, SQL adapter, format or runtime activation claimed here. AGG0 does not admit filters or policy transformation operators; immutable local row visibility and deny-before-scan still apply.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [admission.contract.md](admission.contract.md) · [reservation.contract.md](reservation.contract.md) · [accounting.contract.md](accounting.contract.md).

**REQ-9D0EE3ACFA09BEEB51F4-R171-01.** Reducer budget MUST account actual visited rows, reached predicates, operand reduction work, checked arbitrary-precision size/work and old/new accumulator overlap plus result retention. On failure/cancellation refund only released live private backing, not consumed work. Do not cap numerical meaning, narrow to host count, approximate, spill or publish a subset.

**TEST-9D0EE3ACFA09BEEB51F4-R171-01 (NotRun; verifies REQ-9D0EE3ACFA09BEEB51F4-R171-01).** NotRun: With admitted Int operands construct partial sum requiring another limb; charge reached work, fail replacement scratch and return no aggregate row. Dispose both held buffers and refund only exact released backing once.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Proposed agg0-grouped/GROUP0 only: one admitted local typed nullable Integer grouping field; CountRows, CountField and SumInteger semantics belong to Query. Full exact ascending Integer groups then typed Null, one original scoped Q0 result only. No WHERE, spill, parallelism, SQL text, AUTH1/provider activation, index, formats or source changes.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [admission.contract.md](admission.contract.md) · [reservation.contract.md](reservation.contract.md) · [accounting.contract.md](accounting.contract.md).

**REQ-9D0EE3ACFA09BEEB51F4-R172-01.** GROUP0 budget MUST charge consumed row visits, checked signed Integer comparator work and limb copies, accumulator state and updates, growth overlap, and final order validation/materialization plus exact envelope retention. Null last is a semantic ordering already required elsewhere, not permission to emit the Null bucket or prefix early. Failed release or cutoff refunds only backing actually disposed; do not refund reached work.

**TEST-9D0EE3ACFA09BEEB51F4-R172-01 (NotRun; verifies REQ-9D0EE3ACFA09BEEB51F4-R172-01).** NotRun: Form groups for -1 and Null then charge growth and final ordering of another large key. Inject resource failure after all physical rows were read but before final output completion: no ordered prefix, no Null bucket disclosure, exact measured backing refunded only after disposal.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 175 — Immutable source admission for U1-F

Charge capture backing and used work separately, including full actual capacity of name, inventory and payload allocations, sort/comparison scratch, parse framing and digest work, and any private prepared report. Staging-to-sealed move carries existing measured tickets without double refund or uncharged interval. Denial must precede work or acquisition of ungranted backing. Unused reserved capacity may be released according to the existing owner rule; already consumed work is not refunded on failed verdict.

Controlling design references: [admission.contract.md](admission.contract.md) · [reservation.contract.md](reservation.contract.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-9D0EE3ACFA09BEEB51F4-R175-01.** Required U1-F work and measured backing MUST be admitted and settled separately; a final refusal MUST NOT create a complete report or refund used work.

**TEST-9D0EE3ACFA09BEEB51F4-R175-01 (NotRun; verifies REQ-9D0EE3ACFA09BEEB51F4-R175-01).** Give exact golden bytes enough backed capacity but deny the next digest work unit after a prior successful prefix. Keep reached work charged, return no structural success, release only actually disposed backing.


## Revision 182 — U1-F exact per-file implementation handoff

Bind effective child ceilings to the immutable original request and caller-admitted deterministic fixture deadline source (never manifest time). Input bytes, work, nesting and charged output resources remain different dimensions. Test a complete available span that exceeds this attempt’s read budget separately from genuinely short complete span; only the latter may supply data-invalid evidence.

Controlling design references: [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [reservation.contract.md](reservation.contract.md) · [admission.contract.md](admission.contract.md) · [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-9D0EE3ACFA09BEEB51F4-R182-01.** Budget MUST check representability and authorized dimension before inspection; stale or exceeded deadline is not incomplete archive evidence and cannot be overruled by spare memory or work units.

**TEST-9D0EE3ACFA09BEEB51F4-R182-01 (NotRun; verifies REQ-9D0EE3ACFA09BEEB51F4-R182-01).** synthetic complete five-byte member with four-byte read grant and spare memory refuses before fifth byte (Indeterminate); four actual bytes in qualified whole source for declared five under sufficient grant can report Invalid.


## Revision 183 — U1-F deterministic structural decision order

Use separate admitted work observations for outer scanning, selected nested shape checks, bounded expectation and inventory comparison, original frame scan and stored-byte digest. Do not treat already-checked outer bounding as scrutiny of the nested payload; a budget stop before nested semantic inspection leaves those facts unknown. No destination reservation or report capacity can substitute for needed input work.

Controlling design references: [manifest.contract.md](../../samueldb-archive-format/src/ap1/manifest.contract.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [coverage.contract.md](../../samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [reservation.contract.md](reservation.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-9D0EE3ACFA09BEEB51F4-R183-01.** U1-F budget rules MUST charge each actually reached pass and distinguish skipped bounded bodies from inspected, conclusively invalid nested fields.

**TEST-9D0EE3ACFA09BEEB51F4-R183-01 (NotRun; verifies REQ-9D0EE3ACFA09BEEB51F4-R183-01).** P-07: outer spans accounted and selected header confirmed; deny nested-tag inspection. Return Indeterminate, without promoting actual shape knowledge from its locator.


## Revision 186 — Proposed Q0-ORDER1 exact local ranking

O1 candidate accounting covers owned key digits and projected row backing, independently funded sort indices, comparison work in the exact Integer cost model, and output construction prior to transfer. Do not assume the rank comparison costs a single fixed machine word. Check representability and granted resources separately. Resource owns accounting and charge transfer, not comparator policy. No empty/singleton shortcut may bypass source proof or output authorization.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [sort.contract.md](../../samueldb-query/src/execution/sort.contract.md) · [reservation.contract.md](reservation.contract.md) · [executor.contract.md](../../samueldb-query/src/execution/executor.contract.md).

**REQ-9D0EE3ACFA09BEEB51F4-R186-01.** Q0-ORDER1 MUST refuse underfunded memory or work instead of spilling, truncating or weakening exact comparisons.

**TEST-9D0EE3ACFA09BEEB51F4-R186-01 (NotRun; verifies REQ-9D0EE3ACFA09BEEB51F4-R186-01).** O-06: admit staging but deny second index buffer on three admitted rows; refuse whole sort and settle the staging charges.
