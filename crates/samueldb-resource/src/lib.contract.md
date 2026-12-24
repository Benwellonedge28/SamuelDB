---
document_id: "SDB-DOC-1168436CDFC53669E4DF"
title: "Rust contract: crates/samueldb-resource/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-resource/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-resource/src/lib.contract.md"
implementation_path: "crates/samueldb-resource/src/lib.rs"
parent_contract: "docs/implementation/crates/resource.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1168436CDFC53669E4DF-813FFB0E44","REQ-1168436CDFC53669E4DF-6D2BA34116","REQ-1168436CDFC53669E4DF-R147-01","REQ-1168436CDFC53669E4DF-R147-02","REQ-1168436CDFC53669E4DF-R180-01","REQ-1168436CDFC53669E4DF-R182-01","REQ-1168436CDFC53669E4DF-R195-01","REQ-1168436CDFC53669E4DF-R215-01","REQ-1168436CDFC53669E4DF-R223-01","REQ-1168436CDFC53669E4DF-R245-01"]
test_ids: ["TEST-1168436CDFC53669E4DF-A2E94225D0","TEST-1168436CDFC53669E4DF-55116AEEF9","TEST-1168436CDFC53669E4DF-66BC268FF8","TEST-1168436CDFC53669E4DF-R147-01","TEST-1168436CDFC53669E4DF-R147-02","TEST-1168436CDFC53669E4DF-R180-01","TEST-1168436CDFC53669E4DF-R182-01","TEST-1168436CDFC53669E4DF-R195-01","TEST-1168436CDFC53669E4DF-R215-01","TEST-1168436CDFC53669E4DF-R223-01","TEST-1168436CDFC53669E4DF-R245-01"]
referenced_requirement_ids: ["F02"]
prior_document_sha256: "4ac438ea7909ac13d0456991e4fdaaafae472dbcc91d4175cb77efdb2eae8b6d"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e37f218a2418c3a0e1fbf9c4ed790232bb97e258acc5ed569fd67dd6a6145a34"
paired_requirement_tests: [{"requirement":"REQ-1168436CDFC53669E4DF-R147-01","test":"TEST-1168436CDFC53669E4DF-R147-01","status":"NotRun"},{"requirement":"REQ-1168436CDFC53669E4DF-R147-02","test":"TEST-1168436CDFC53669E4DF-R147-02","status":"NotRun"},{"requirement":"REQ-1168436CDFC53669E4DF-R180-01","test":"TEST-1168436CDFC53669E4DF-R180-01","status":"NotRun"},{"requirement":"REQ-1168436CDFC53669E4DF-R182-01","test":"TEST-1168436CDFC53669E4DF-R182-01","status":"NotRun"},{"requirement":"REQ-1168436CDFC53669E4DF-R195-01","test":"TEST-1168436CDFC53669E4DF-R195-01","status":"NotRun"},{"requirement":"REQ-1168436CDFC53669E4DF-R215-01","test":"TEST-1168436CDFC53669E4DF-R215-01","status":"NotRun"},{"requirement":"REQ-1168436CDFC53669E4DF-R223-01","test":"TEST-1168436CDFC53669E4DF-R223-01","status":"NotRun"},{"requirement":"REQ-1168436CDFC53669E4DF-R245-01","test":"TEST-1168436CDFC53669E4DF-R245-01","status":"Pass"}]
r195_review: {"disposition":"RES0-RANK scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
---

# Rust contract: crates/samueldb-resource/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-resource/src/lib.rs` · **Owner:** [resource authority](../../../docs/implementation/crates/resource.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../../docs/implementation/features/F02.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the resource boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for resource; bind declared sibling modules (accounting, admission, backpressure, budget, estimate, priority, reservation, usage), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Owned harnesses and deterministic assurance (R081)

Expose typed reservation, transfer and refund surfaces without constructors for uncharged admission. Closing an already transferred grant must not double-refund; observational counters alone do not grant admission. Assert the public interface cannot bypass the owning budget through an alternate feature.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#fixtures). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

With total grant 5 units, reserve 4 under parent A and transfer 2 of those to isolated child B; pool remaining stays 1, not 3 or negative. Cancel A while B still owns active buffers, release only A's now-owned units, then release B after drain. Stale close of pre-transfer handle cannot refund B; a valid later admission sees 5 available only after all actual releases. Observe transfer/close authority and balance ledger independent of liveness counters; no public unchecked grant constructor.

## Paired interface R093 · R04

[Integration rule R04](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#r04) · [Counterpart](../../../crates/samueldb-resource/src/reservation.contract.md).

R04 façade paired with resource/src/reservation: expose estimates and verified observations distinctly from owned reservation and validated release transitions. No generic constructor converts informational bytes or copied digest into charge authority. Test cloneable estimate 4 does not decrement grant; a successful reservation for 4 charges once and only then transfers to another owner under exact policy.

## Implementation acceptance R097-ROOT-08

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D08. Acquire authorized capacity 9 and create inert estimate 7. Observing/copying the estimate does not debit the real balance or yield transferable reservation. Actual owned reserve 7 reduces available to 2; close estimate leaves 2, and release owned grant after real consumers drain returns exactly 9. Try to convert published usage evidence to a second grant: public type surface must reject.

## End-to-end schedule R102-T04-1

[Implementation schedule T04](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t04) · [Step 2](../../../crates/samueldb-distributed/src/transaction.contract.md#end-to-end-schedule-r102-t04-2) · [Step 3](../../../crates/samueldb-transaction/src/lib.contract.md#end-to-end-schedule-r102-t04-3). Documentary acceptance only; not executed.

T04 · Step 1 of 3. In a separately qualified DT1 fixture bind one bounded root work account for two declared exact participant spans. Grant permits stage only; for insufficient second-participant capacity stop before new prepare when no operation is staged. Charge already measured work separately and never let an estimate authorize participation.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Use a fixture-owned DT1 root budget ledger with two exact participant spans and distinct columns for stage grants, held capacity and measured work. The resource owner must attach both admissible staging and insufficient-second-span records; the latter permits zero new prepare calls when no operation has staged. Counting an estimate as authority, charging away measured work or advancing to prepare blocks sign-off.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Expose existing checked dimension/accounting interfaces to callers only after profile and current resource policy binding. Preserve independent request, parent and child ownership at each handoff to admission and release; no aggregate counter replaces a qualified hold. This facade cannot invent memory, durability, writer admission or a fallback budget for an unsupported profile.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A current complete reservation can grant checked request-local use under its named profile; an unsupported dimension, invalid scope or missing parent proof refuses without issuing partial capacity. A stale cleanup callback only affects its original ownership, never current grant counts or past consumed work. Fresh admission needs independently current limits and cannot confer write or durability eligibility.

## Master clause reconciliation R120 M39-092

[Pinned master clause M39-092](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2581-L2581) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-092). Reviewed-partial; design only, runtime NotRun.

Expose checked budget and accounting interfaces separately from the code that consumes grants or decides publication. Callers can provide measured scope facts, but cannot finalize accounting by constructing a plausible counter or close another attempt's hold. Compile the narrow facade and its error path before operators use it.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V needs checked typed admission and separate held/consumed evidence throughout the actual owning facade. If cross-scope release or undercharge can appear as success, withhold configuration readiness. Requalify with an independent exact attempt witness and gated optional capacity; no accounting interface constitutes a writer or durable receipt.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

The foundation exposes resource grants and typed dispositions; direct internal error dependency does not entitle resource to import the engine, catalog or provider registry. The caller owns work implications and publication. An unproved or excess dimension blocks admission, and error reporting must not allocate another profile or grant to repair the refusal.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

R135-RES06: Compile a minimal owner using only the admitted resource façade and request a reservation in a synthetic grant. The independently scoped ledger shows one authorized debit and one cleanup only through the owning interface; importing the crate or reading current counters grants no capacity. Retain target closure, call trace and before/after counts rather than using a debug field as authority.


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
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L1: Rust contract: crates/samueldb-resource/src/lib.rs | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-resource/src/lib.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1168436CDFC53669E4DF-813FFB0E44 | 12 | requirement_group |
| REQ-1168436CDFC53669E4DF-6D2BA34116 | 17 | requirement_group |
| TEST-1168436CDFC53669E4DF-A2E94225D0 | 22 | evidence_group |
| TEST-1168436CDFC53669E4DF-55116AEEF9 | 55 | evidence_group |
| TEST-1168436CDFC53669E4DF-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Entry root binds budget, reservation, accounting, estimate, usage, priority, admission and backpressure modules. Export narrow reviewed Grant, Reservation, Scope and WorkUnits semantics; actual Rust symbols are implementation-review inputs.

Controlling sources: [G1-V resources/errors/CV1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../../../docs/implementation/02-core-api-identities.md) · [profile and budget policy](../../../docs/implementation/01-profiles-and-defaults.md) · [G1-V independent fixtures](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [owning crate contract](../../../docs/implementation/crates/resource.md) · [budget boundary](budget.contract.md) · [reservation boundary](reservation.contract.md) · [accounting boundary](accounting.contract.md) · [admission boundary](admission.contract.md) · [estimate boundary](estimate.contract.md) · [priority boundary](priority.contract.md) · [usage boundary](usage.contract.md) · [backpressure boundary](backpressure.contract.md).

### Normative behaviour and paired acceptance

**REQ-1168436CDFC53669E4DF-R147-01.** MUST depend only on error as candidate internal edge; no core/provider/policy/query/observability dependency. Imported crate or reading counters cannot create a grant. Expose only checked constructors and owned transitions; private pool accounting cannot be mutated through public field access.

**TEST-1168436CDFC53669E4DF-R147-01 (NotRun; verifies REQ-1168436CDFC53669E4DF-R147-01).** Inspect minimal target graph and compile synthetic caller using permitted façade; zero hidden providers/mutation on import. Compile-negative attempt to construct a live reservation or set held counters without admission does not create an authorized grant.

**REQ-1168436CDFC53669E4DF-R147-02.** MUST preserve one owner for every resource hold and enforce checked transitions through existing admission/reservation/accounting. All optional profile features require reviewed target closure; cleanup does not acquire a second grant or retry an effect unilaterally.

**TEST-1168436CDFC53669E4DF-R147-02 (NotRun; verifies REQ-1168436CDFC53669E4DF-R147-02).** Reproduce parent capacity 5 with hold 4/transfer 2/cancel A/close B; façade yields balances 1,1,3,5 and stale A close cannot refund B. Compare ledger oracle separately; no unsupported provider entered build.

### Applicability, inherited policy and residual decisions

No global execution runtime, platform allocation, policy authority, database commit or own wire format. Inherit P-SAFE and package declaration.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** Review actual public exports and allocation/synchronization proof under G1-V before D4 signoff or implementation.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.


## Revision 157 — G1-V semantic reconciliation

### Rev157 first-profile module admission register

For the explicit first G1-V library cell, the eligible planned source module set (relative to this crate src directory, with .rs suffix) is: `accounting.rs`, `admission.rs`, `backpressure.rs`, `budget.rs`, `estimate.rs`, `lib.rs`, `reservation.rs`, `usage.rs`. Exclude from this cell: `priority.rs`. Atomic checked dimension reservations, accounting, budget narrowing and exact work estimates; backpressure.rs selected only for the synchronous complete-page admission/refusal rule in R155, no priority scheduling, queued admission or backpressure stream mechanism. This is an owner-constrained proposed module admission set, not an observed module import graph or an instruction to implement an entire shared module. Restrict each included shared module to the stated first-profile branch; expose only the qualified re-exports and keep internal helpers private. Explicitly cfg-exclude other files and non-G1-V code paths from this cell. If an included module requires an excluded module, an unreviewed import or an absent helper, stop before changing the graph and reconcile the owning port; do not remove a required fixture or add a default feature to make the build pass. The actual Rust module/import/target graph, cfgs, compilation and behavioral acceptance remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [resource.md](../../../docs/implementation/crates/resource.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [accounting.contract.md](accounting.contract.md) · [admission.contract.md](admission.contract.md) · [budget.contract.md](budget.contract.md) · [estimate.contract.md](estimate.contract.md) · [reservation.contract.md](reservation.contract.md) · [usage.contract.md](usage.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

### Explicit first-profile custody exports

Expose RequestGrant, RetainedTicket and ChargedBuffer<T> as exact original resource-owner types defined in reservation, with only checked admission, transfer and release interfaces; T denotes owner-supplied backing, not a Resource allocator. No wildcard exports, raw ledger mutators, unchecked constructors or infallible charge-bearing clones. Core may re-export these named owner identities for existing dependent types, catalog, schema and model packages; neither import nor re-export is admission authority. This is a narrowed concrete first-cell surface within the already permitted dependency graph.

Controlling design references: [reservation.contract.md](reservation.contract.md) · [admission.contract.md](admission.contract.md) · [lib.contract.md](../../samueldb-core/src/lib.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `accounting.rs`, `admission.rs`, `backpressure.rs`, `budget.rs`, `estimate.rs`, `lib.rs`, `reservation.rs`, `usage.rs`. Exclude from this cell: `priority.rs`. Role: Original checked grant, RetainedTicket and ChargedBuffer custody, complete-page admission, full physical/canonical work and eventual allocation-record retention preflight, no queued priority or spill. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [accounting.contract.md](accounting.contract.md) · [admission.contract.md](admission.contract.md) · [backpressure.contract.md](backpressure.contract.md) · [budget.contract.md](budget.contract.md) · [estimate.contract.md](estimate.contract.md) · [reservation.contract.md](reservation.contract.md) · [usage.contract.md](usage.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 180 — Proposed native offline fixture build tuple

The explicit U1-F source ceiling contains accounting, admission, backpressure, budget, estimate, lib, reservation and usage; priority is excluded. Backpressure covers only bounded synchronous refusal, not queueing/priorities. Original grant/ticket/accounting identity remains authoritative for U1-F; if planned included files need excluded modules or other branches, stop and reconcile instead of widening. Scoped design proposal and no new D4 or runtime claims.

Controlling design references: [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](../../samueldb-error/src/lib.contract.md).

**REQ-1168436CDFC53669E4DF-R180-01.** Resource U1-F source review MUST require exact authorized ticket custody and the stated module boundary without changing existing owner behavior.

**TEST-1168436CDFC53669E4DF-R180-01 (NotRun; verifies REQ-1168436CDFC53669E4DF-R180-01).** Observe a hypothetical compile trace including priority from the fixture branch; fail scope validation, even if all fixture bytes and expected digests match.


## Revision 182 — U1-F exact per-file implementation handoff

Keep U1-F as a fixture-only consumer of existing Resource roles inside the eight selected source positions. No archive parser, provider, real-path or new feature is exposed by this facade, and no test-only collector reaches the normal offline verifier graph.

Controlling design references: [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [lib.contract.md](../../samueldb-error/src/lib.contract.md) · [reservation.contract.md](reservation.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-1168436CDFC53669E4DF-R182-01.** Resource facade MUST expose only the existing checked grants, reservations, observed usage and bounded policy roles needed in the selected cell; never expose or infer source custody by public wrapper assertion.

**TEST-1168436CDFC53669E4DF-R182-01 (NotRun; verifies REQ-1168436CDFC53669E4DF-R182-01).** static boundary fixture lists exact eight selected Resource positions; attempt reaching test collector or promoting an application-built fake charge/scope witness via re-export must fail. Existing other Resource memberships unchanged.


## Revision 195 — Candidate design closure

In standalone res0-rank feature select this façade and priority.rs only, no other owner resource roles. Return local ranked candidate descriptor from explicitly supplied immutable policy snapshot; no reservation/admission/usage grant types. Existing broader G1-V resource roles unchanged, no scheduler or fallback activated.

Controlling design references: [resource.md](../../../docs/implementation/crates/resource.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [priority.contract.md](priority.contract.md).

**REQ-1168436CDFC53669E4DF-R195-01.** Standalone ranking MUST remain a read-only metadata function with no grant or changed G1-V graph.

**TEST-1168436CDFC53669E4DF-R195-01 (NotRun; verifies REQ-1168436CDFC53669E4DF-R195-01).** Selected feature returns ranked fixture id only; no method to spend/allocate or activate another lane. Independent G1-V graph unchanged.

**Design handoff disposition:** RES0-RANK scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 215 — Resource facade for bounded Q0 primitives

**REQ-1168436CDFC53669E4DF-R215-01.** The G1-V Resource facade MUST reexport the exact Resource-owned SyntheticClock, AttemptLineage and BufferCustody rather than wrappers introducing fresh authority, dependency, storage format or global clock. These values do not constitute Query admission, authorization or result publication.

**TEST-1168436CDFC53669E4DF-R215-01 (NotRun for full acceptance; scoped evidence below).** Local workspace strict Clippy, Core and Resource tests and the existing G1-V named host integration tests passed with the candidate facade. Physical host qualification and actual Q0 result release remain NotRun.

This candidate retains all previous contract text and leaves broader maturity, runtime and provider approval unchanged. No public Q0 path, format, durable profile, dependency or remote change is asserted.


## Revision 223 — Scoped D1C-ID1 foundation candidate

**REQ-1168436CDFC53669E4DF-R223-01.** Both independently selected native contexts use exact existing checked ledger, grants, reservation and charged buffer; only D1C exposes prospective durable append/evidence preflight and move-only submission/evidence custody. This is independent from operation authorization, checkpoint or ID issuance.

**TEST-1168436CDFC53669E4DF-R223-01 (verifies REQ-1168436CDFC53669E4DF-R223-01).** Build selected and default-off/old G1V; prove failed retained admission does not partially reserve. Runtime/host qualification and actual durable transaction acceptance remain NotRun.


## Revision 235 — Local workspace integration

The previously tested exact res0-rank owner cell now has an explicit, default-off manifest selector and private module selection in the local workspace candidate. It provides private immutable priority ranking only; incompatible D1C/G1-V unions refuse (schema-draft1 explicitly inherits the approved G1-V base). Existing runtime/default scope and dependency edges unchanged; no public capability, runtime/provider activation, new dependency or production qualification. Exact graph and tests recorded in the separate verification register.

## Rev245 independently enrolled provider diagnostic accounting
**REQ-1168436CDFC53669E4DF-R245-01.** DiagnosticDrainCharge, DiagnosticDrainExpectation and DiagnosticDrainSettled are exported only by selected historical-diagnostic-drain-fixture. Move-owned exact Resource accounting obligation/result; no production provider closure, physical retention pin, historical authorization or ordinary result authority.
**TEST-1168436CDFC53669E4DF-R245-01 (Pass, local selector).** Selected exact charge/marker regression and marker constructor compile-fail, nonselected import E0432, ordinary profiles unaffected.

## Rev258 — Selected private disposal exports

Export exact private-disposal-fixture escrow, original identity, selected expectation and checked noncopyable receipt only under the default-off existing-resource selector; no default activation, general owner/ledger API change, or writer authority.
