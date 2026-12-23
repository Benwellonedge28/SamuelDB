---
document_id: "SDB-DOC-F300D79BF969F3AB2977"
title: "Rust contract: crates/samueldb-resource/src/priority.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-resource/src/priority.rs"
contract_level: 4
design_path: "crates/samueldb-resource/src/priority.contract.md"
implementation_path: "crates/samueldb-resource/src/priority.rs"
parent_contract: "docs/implementation/crates/resource.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F300D79BF969F3AB2977-813FFB0E44","REQ-F300D79BF969F3AB2977-6D2BA34116","REQ-F300D79BF969F3AB2977-R147-01","REQ-F300D79BF969F3AB2977-R147-02","REQ-F300D79BF969F3AB2977-R193-01","REQ-F300D79BF969F3AB2977-R195-01","REQ-F300D79BF969F3AB2977-R196-01"]
test_ids: ["TEST-F300D79BF969F3AB2977-A2E94225D0","TEST-F300D79BF969F3AB2977-E3641F06A0","TEST-F300D79BF969F3AB2977-66BC268FF8","TEST-F300D79BF969F3AB2977-R147-01","TEST-F300D79BF969F3AB2977-R147-02","TEST-F300D79BF969F3AB2977-R193-01","TEST-F300D79BF969F3AB2977-R195-01","TEST-F300D79BF969F3AB2977-R196-01"]
referenced_requirement_ids: ["F02"]
prior_document_sha256: "898213fe33231e4d76ff3ab660cbde78f80d91f070b738e8ebc384b1299f13fa"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "52e9dd203671e079ba16c53126d0119b97f05ce7d7e18efc3ec3d5e8114c3445"
paired_requirement_tests: [{"requirement":"REQ-F300D79BF969F3AB2977-R147-01","test":"TEST-F300D79BF969F3AB2977-R147-01","status":"NotRun"},{"requirement":"REQ-F300D79BF969F3AB2977-R147-02","test":"TEST-F300D79BF969F3AB2977-R147-02","status":"NotRun"},{"requirement":"REQ-F300D79BF969F3AB2977-R193-01","test":"TEST-F300D79BF969F3AB2977-R193-01","status":"NotRun"},{"requirement":"REQ-F300D79BF969F3AB2977-R195-01","test":"TEST-F300D79BF969F3AB2977-R195-01","status":"NotRun"},{"requirement":"REQ-F300D79BF969F3AB2977-R196-01","test":"TEST-F300D79BF969F3AB2977-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact policy ordering, checked enqueue identity and fairness/starvation contract."}
r195_review: {"disposition":"RES0-RANK scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["RES0-RANK: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-resource/src/priority.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-resource/src/priority.rs` · **Owner:** [resource authority](../../../docs/implementation/crates/resource.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../../docs/implementation/features/F02.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Policy-scoped class and queue state → fair ordering metadata

This file operates inside the resource boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bound priority, keep security/recovery grants reserved; inability to order does not permit starvation bypass

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PolicyDenied or BudgetExceeded outside allowed class

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Under flood, admitted recovery work keeps its explicitly reserved lane
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Owned harnesses and deterministic assurance (R081)

Compute ordering only after eligibility, bounded charges and tenant admission. Priority selects among eligible waiters without bypassing policy or reserved recovery capacity; use documented age/fairness rules stable under the chosen scheduler. An oversized high-priority request cannot block every smaller qualified request indefinitely or take protected reservations.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

PickEligibleWaiter accepts current per-scope grants, bounded eligible queue and admitted scheduler policy. Reject stale/canceled offers before comparing priority; reserve under active policy and resource ownership, with deterministic tie according to the qualified rule. High-priority oversized request may be skipped with typed inability, never consume protected maintenance capacity. An outdated grant-return notification cannot free resources held by a later operation.

## Paired interface R092 · R07

[Integration rule R07](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r07) · [Counterpart](../../../crates/samueldb-transaction/src/lib.contract.md).

R07 producer for transaction/src/lib: present eligible ordering and owned reservation class only after actual scoped admission and current budget. Priority class cannot override authority, grant isolation rights or stall bounded smaller work indefinitely. Fixture high-priority blocked request may not start by borrowing a different tenant's current capacity.

## Implementation acceptance R097-ROOT-09

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D09. Queue three deterministic eligible-order candidates: blocked high priority requiring 8 with capacity 4, admitted medium requiring 4, then authorized reserved maintenance in its own lane. The high-priority offer must not consume maintenance capacity or bypass eligibility. On cancellation after current offer replaced, discard only stale offer and record exact remaining credits; test arbitration count, not wall-clock fairness.

## End-to-end schedule R099-T04-1

[Implementation schedule T04](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t04) · [Step 2](../../../crates/samueldb-transaction/src/deadlock.contract.md#end-to-end-schedule-r099-t04-2) · [Step 3](../../../crates/samueldb-transaction/src/rollback.contract.md#end-to-end-schedule-r099-t04-3). Documentary acceptance only; not executed.

T04 · Step 1 of 3. Under separately qualified lock-based optional profile, schedule eligible A/B with distinct granted stages and one wait on a required lock each. B appears higher priority but has no bypass permission. Freeze exact wait-edge inputs and stable scopes; pressure scheduling cannot nominate an authority-backed victim or release either grant.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R099-T04 record A and B queue positions, per-owner grants and unchanged wait edges before priority scoring. Pair stable eligible ranking with attempted higher-priority bypass. Inspect actual admission and victim selections independently; rank orders eligible work only. A changed ranked position cannot itself acquire a lock, cancel another owner or refund a live grant.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Take current eligible queue entries and valid per-class policy, then rank within that bounded envelope. Return scheduling advice to the actual queue owner before any admissions; existing grants and independently established current lock/wait authority stay unchanged. A high priority score cannot acquire another scope's resources or pick a deadlock victim on its own.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Current eligible entries may be ranked, but ranking alone never changes owner holds or participant decisions. A stale policy generation or out-of-scope queue entry cannot be advanced to actual execution through its score. Discard invalid ranking work only, leave live grants and wait edges alone, and recompute under current admission and policy from the proper owners.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Scheduling priority may order the already eligible bounded queue, but cannot reopen cancelled work or bypass ownership/grant checks. Qualified lock-based extensions take independent wait facts from their owners; priority is not victim authority. Keep promotions reversible before effect and do not release a lower-priority attempt's already-owned resources.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Optional lock-aware or distributed scheduling may rank eligible work only after separate concurrency qualification. An unqualified ranking cannot choose a victim or bypass valid ownership; test actual queue and lock-grant observations rather than score ordering alone. Suspend automatic priority action if privilege/cleanup cannot be proved; G1-V one-writer remains its own contract.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use local approved resource policy and typed error to rank qualifying work without taking direct transaction/lock, query or stream dependencies. The real gate owner decides lock victim, writer or demand, not the scheduler. A stale queue or policy reference leaves ownership unchanged; priority cannot restore a consumed grant.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

R135-RES07: Schedule a higher-priority request from a tenant with no admissible reservation and a lower-priority request with a valid reservation. The manually derived eligibility matrix excludes the first rather than using priority to exceed quota or override policy. Collect enqueue, eligibility and dispatch records and compare ordering only among scoped, eligible requests under the configured policy.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-RES-007

**No quota bypass.**

- **Input and exact expected result:** Give a high-priority numeric expansion request only 31 units against an independently established minimum of 32 for the chosen test schedule; a normal-priority exact compare using an admitted reservation remains eligible. Priority cannot convert the denied expansion into a feasible one.
- **Scope, failure and reviewer evidence:** Capture charge and queue classification independently from execution order. This is a synthetic policy budget, not a fixed implementation limit.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L1: Rust contract: crates/samueldb-resource/src/priority.rs | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-resource/src/priority.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F300D79BF969F3AB2977-813FFB0E44 | 12 | requirement_group |
| REQ-F300D79BF969F3AB2977-6D2BA34116 | 17 | requirement_group |
| TEST-F300D79BF969F3AB2977-A2E94225D0 | 22 | evidence_group |
| TEST-F300D79BF969F3AB2977-E3641F06A0 | 55 | evidence_group |
| TEST-F300D79BF969F3AB2977-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Input: currently eligible scoped waiters, scheduler policy/epoch, bounded ordering fields and protected-lane membership. Output: deterministic eligible order or typed no eligible choice; ranking is not a grant.

Controlling sources: [G1-V resources/errors/CV1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../../../docs/implementation/02-core-api-identities.md) · [profile and budget policy](../../../docs/implementation/01-profiles-and-defaults.md) · [G1-V independent fixtures](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [owning crate contract](../../../docs/implementation/crates/resource.md) · [admission boundary](admission.contract.md) · [budget boundary](budget.contract.md) · [backpressure boundary](backpressure.contract.md).

### Normative behaviour and paired acceptance

**REQ-F300D79BF969F3AB2977-R147-01.** MUST exclude stale, canceled, out-of-scope or resource-ineligible entries before ranking. Policy may choose bounded priority and separately authorized protected lanes; equal-ranked eligible entries use stable supplied enqueue ordering under the qualified rule. Do not let client score borrow reserved capacity.

**TEST-F300D79BF969F3AB2977-R147-01 (NotRun; verifies REQ-F300D79BF969F3AB2977-R147-01).** High-priority A lacks grant; lower B has current valid grant; recovery R has protected lane under authorized scope. A excluded despite score. Equal-ranked B/C with stable order select same tie winner given same input, regardless of map iteration.

**REQ-F300D79BF969F3AB2977-R147-02.** MUST revalidate epoch/eligibility at admission because ranking does not allocate. If chosen candidate becomes stale or cannot reserve, remove/reconsider only that candidate under current policy. Do not reclaim active capacity or choose transaction deadlock victims.

**TEST-F300D79BF969F3AB2977-R147-02 (NotRun; verifies REQ-F300D79BF969F3AB2977-R147-02).** Rank B then revoke its grant before dispatch: reserve fails without affecting C or active holds; recompute with current epoch. Duplicate delayed callback for B cannot free unrelated capacity.

### Applicability, inherited policy and residual decisions

No writer/lock-victim authority, transaction publication, scheduler runtime, or durable queue. Only eligibility/ranking metadata.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** Default scheduling discipline and starvation SLA remain policy choices to qualify; do not imply a quantified fairness guarantee without matching evidence.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.


## Revision 193 — Remaining source-companion contract reconciliation

Rank only currently eligible candidates under supplied policy snapshot and checked stable enqueue ordering; one selected candidate is still a proposal until Resource admission confirms its grant. If reservation fails, do not consume sibling candidate credits or silently treat it as admitted; revisit current eligibility under named policy.

Controlling design references: [resource.md](../../../docs/implementation/crates/resource.md) · [metrics.contract.md](../../samueldb-observability/src/metrics.contract.md) · [capability.contract.md](../../samueldb-extension-api/src/capability.contract.md).

**REQ-F300D79BF969F3AB2977-R193-01.** Ranking and reservation must remain separate state transitions.

**TEST-F300D79BF969F3AB2977-R193-01 (NotRun; verifies REQ-F300D79BF969F3AB2977-R193-01).** A has higher rank but expired grant, B lower with eligible grant. Exclude A before ranking; if B loses reservation race no work starts, no quota transfer from A.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact policy ordering, checked enqueue identity and fairness/starvation contract..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### RES0-RANK selected local contract

Own pure candidate filtering and rank comparison over borrowed immutable slice, exact policy scope/epoch/requested lane; cancelled/uneligible or different lane ignored before identifiers participate. Precheck checked n+n(n-1)/2 work; validate duplicate eligible ids/sequence by pair scan, then choose highest policy rank and earliest stable sequence, no caller input-order tie. None on empty eligible set. No grant or scheduler action, no starvation/SLA.

Controlling design references: [resource.md](../../../docs/implementation/crates/resource.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [01-profiles-and-defaults.md](../../../docs/implementation/01-profiles-and-defaults.md) · [lib.contract.md](lib.contract.md).

**REQ-F300D79BF969F3AB2977-R195-01.** The selected candidate MUST be currently eligible in requested lane and ordered by supplied rank then earliest unique sequence; ranking never reserves.

**TEST-F300D79BF969F3AB2977-R195-01 (NotRun; verifies REQ-F300D79BF969F3AB2977-R195-01).** Ordinary flood rank99, Recovery A rank3 seq8, Recovery B rank3 seq7, cancelled rank100: Recovery selection B, ordinary not consume reserved lane. Duplicate eligible seq rejects; one-short allowance rejects before reads; permuting entries gives B.

**Design handoff disposition:** RES0-RANK scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-resource/src/priority.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): RES0-RANK. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [resource.md](../../../docs/implementation/crates/resource.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F300D79BF969F3AB2977-R196-01.** Preserve exact approved role crates/samueldb-resource/src/priority.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-F300D79BF969F3AB2977-R196-01 (NotRun; verifies REQ-F300D79BF969F3AB2977-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-resource/src/priority.contract.md membership and scope RES0-RANK with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Selected isolated implementation candidate

RES0-RANK selected local immutable lane rank prechecks exact checked n+n(n−1)/2 work before entry reads. Cancelled, ineligible, stale or foreign scope/lane members are filtered. Eligible nonzero IDs and unique enqueue sequence protect deterministic highest rank/earliest sequence. No reservation, actual queue, starvation or scheduler effect. Two executed scoped tests include 2,000 independent order/eligibility comparisons and duplicate/one-short controls; zero edges, strict Clippy and incompatible selection refusal.

Actual candidate evidence is recorded separately. All earlier approved roles and full production NotRun status are preserved. The scratch selector and build evidence remain separately recorded, not active workspace or runtime admission.
