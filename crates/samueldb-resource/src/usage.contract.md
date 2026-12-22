---
document_id: "SDB-DOC-6E4688F39486ABD593A5"
title: "Rust contract: crates/samueldb-resource/src/usage.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 190
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-resource/src/usage.rs"
contract_level: 4
design_path: "crates/samueldb-resource/src/usage.contract.md"
implementation_path: "crates/samueldb-resource/src/usage.rs"
parent_contract: "docs/implementation/crates/resource.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6E4688F39486ABD593A5-813FFB0E44","REQ-6E4688F39486ABD593A5-6D2BA34116","REQ-6E4688F39486ABD593A5-R147-01","REQ-6E4688F39486ABD593A5-R147-02","REQ-6E4688F39486ABD593A5-R158-01","REQ-6E4688F39486ABD593A5-R182-01","REQ-6E4688F39486ABD593A5-R190-01"]
test_ids: ["TEST-6E4688F39486ABD593A5-A2E94225D0","TEST-6E4688F39486ABD593A5-55116AEEF9","TEST-6E4688F39486ABD593A5-66BC268FF8","TEST-6E4688F39486ABD593A5-R147-01","TEST-6E4688F39486ABD593A5-R147-02","TEST-6E4688F39486ABD593A5-R158-01","TEST-6E4688F39486ABD593A5-R182-01","TEST-6E4688F39486ABD593A5-R190-01"]
referenced_requirement_ids: ["F02"]
prior_document_sha256: "f0303467421df8fcb3fb1c280af0f5a4d6c355466bd13d40f40e0e5ff0366ffd"
source_revision: "Rev145"
coverage_status: "Q0-ORDER1 proposal; baseline unchanged"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "753bb247b4017e5838366f2b04e44dd349a963c2eecdf2999bc35d3cda7b49da"
paired_requirement_tests: [{"requirement":"REQ-6E4688F39486ABD593A5-R147-01","test":"TEST-6E4688F39486ABD593A5-R147-01","status":"NotRun"},{"requirement":"REQ-6E4688F39486ABD593A5-R147-02","test":"TEST-6E4688F39486ABD593A5-R147-02","status":"NotRun"},{"requirement":"REQ-6E4688F39486ABD593A5-R158-01","test":"TEST-6E4688F39486ABD593A5-R158-01","status":"NotRun"},{"requirement":"REQ-6E4688F39486ABD593A5-R182-01","test":"TEST-6E4688F39486ABD593A5-R182-01","status":"NotRun"},{"requirement":"REQ-6E4688F39486ABD593A5-R190-01","test":"TEST-6E4688F39486ABD593A5-R190-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-resource/src/usage.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-resource/src/usage.rs` · **Owner:** [resource authority](../../../docs/implementation/crates/resource.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../../docs/implementation/features/F02.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped reservation measurements yield immutable redacted counters partitioned by dimension and approved owner.

This file operates inside the resource boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Publish measured usage only for the permitted scope, without claiming that reservation size is consumed work or identifying foreign load.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unauthorized queries return a safe refusal before counters are computed for disclosure.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Two tenants reserve different amounts; inspecting tenant A exposes its measured charge and no inferable tenant B total.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Cache generation and waiter ownership (R078)

Distinguish estimated candidate size, actual live immutable bytes, unpublished or obsolete pinned bytes, and retired cleanup debt. Statistics do not release capacity. Disconnected/wrong-authority entry renders unavailable even if its last measured byte count is zero.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: authorized scope, accounting generation and sampled/latched owner observations. Output: projected measurements with coherent scope and known/unavailable state. Disclose retained/staged categories without identifying hidden specific resources. Cross publication fixture sees either fully coherent usage if latched or explicitly marked independently sampled measurements; a missing counter isn't zero or evidence of free capacity.

## Paired interface R091 · M04

[Integration rule M04](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m04) · [Counterpart](../../../crates/samueldb-resource/src/estimate.contract.md).

M04 consumer of resource/src/estimate: expose estimates and actual owner-counter observations independently at their exact scope/cut, never charge or free bytes from projected demand. Fixture estimates differ for two qualified execution plans; identical actual held grants remain charged equally until their real ownership changes. Unknown observation is neither zero nor authorization to reclaim.

## Implementation acceptance R095-ROOT-11

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-11. Split owned grant charges into scratch 2 and retained 3 in known fixture. Freeze authorized observation generation, release scratch and keep retained lease. Report reserved/retained evidence separately with new observation generation; unknown third-party class is unavailable, not zero. Alternate independently sampled readings must not be presented as one artificially coherent usage snapshot.

## End-to-end schedule R101-T08-3

[Implementation schedule T08](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t08) · [Step 1](../../../crates/samueldb-resource/src/estimate.contract.md#end-to-end-schedule-r101-t08-1) · [Step 2](../../../crates/samueldb-distributed/src/query.contract.md#end-to-end-schedule-r101-t08-2). Documentary acceptance only; not executed.

T08 · Step 3 of 3. Control second fragment yields two valid rows: return four logical rows, retaining measured execution cost separately from current held capacity. On incompatible cut release only this attempt's retained buffers; record measured work already incurred, do not rewrite telemetry as zero or return a partial successful result.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Compare T08 with an independent two-plus-two result and resource ledger: the valid cut yields four rows; the incompatible cut yields no successful rows, returns only that attempt's held buffers, and retains work already measured. The usage owner must record both held and measured dimensions before and after refusal. Partial success, erased telemetry or release of an unrelated hold blocks sign-off.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Collect measured usage from the live scoped operation grant and check dimension arithmetic before exposing bounded summaries to accounting or observations. Preserve separate consumed and currently held quantities when the attempt closes. Partial resource measurements cannot assert successful undercharge or remove another attempt's usage, and telemetry cannot stand in for released resources.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

When a measured delta belongs to the live scoped attempt, admit checked counters and preserve consumed work after releasing held space. An oversized or stale delta must not wrap, lower the measured total or become an undercharged success. Close only ownership actually held; rerun measurement only with exact source and identity, not by treating discarded telemetry as no work.

## Master clause reconciliation R117 M14-032

[Pinned master clause M14-032](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L735-L735) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-032). Reviewed-partial; design only, runtime NotRun.

Attribute retained bytes and active duration independently to exact snapshot ownership. Compare held capacity with its chargeable source usage and report pressure through bounded authorized diagnostics, not raw rows. Resource refusal may stop new snapshots, but cannot reclaim retained roots from a valid current borrower simply to recover budget.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

For the selected G1-V scan/writer path, actual measured consumed work survives disposal of holds. If missing measurements yield successful output under a claimed bound, stop qualification; retrospectively refunding all apparent use is not proof. Requalify through same-target resource-owner observations and keep larger optional fan-in profile claims separate.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Accept measured charge and actual ownership from admitted effect paths as bounded inputs. No direct query, WAL, storage, or observability dependency is needed to self-measure business effects or update external telemetry. Missing exact scope or counters blocks claim of fully accounted success; release preserves recorded consumption separately.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

R135-RES08: Sample synthetic tenants A and B while A releases its only outstanding reservation. Independently sum each tenant's owning debits and releases; A's live usage falls once and B stays unchanged. A report scoped to A must not expose B's bytes, labels or failures. Retain the redacted sample and ledger trace while proving the usage report creates neither debit nor grant.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-RES-006

**Retained vs scratch.**

- **Input and exact expected result:** Stage one wide value, then release transient conversion work. The synthetic ledger charges one retained staged value plus no live conversion scratch; after the last owning pin on an abandoned old root releases, the corresponding retained bytes can be refunded exactly once.
- **Scope, failure and reviewer evidence:** Retain labelled phases and meter source; no exact working set or benchmark is implied by a synthetic accounting fixture. Unqualified introspection must not expose values.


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
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L65: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L1: Rust contract: crates/samueldb-resource/src/usage.rs | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-resource/src/usage.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-6E4688F39486ABD593A5-813FFB0E44 | 12 | requirement_group |
| REQ-6E4688F39486ABD593A5-6D2BA34116 | 17 | requirement_group |
| TEST-6E4688F39486ABD593A5-A2E94225D0 | 22 | evidence_group |
| TEST-6E4688F39486ABD593A5-55116AEEF9 | 55 | evidence_group |
| TEST-6E4688F39486ABD593A5-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Input: scoped telemetry request plus coherent accounting generation or explicitly sampled per-owner observations. Output: immutable permitted dimension/provenance snapshot; absent/missing measurement has Unknown, not zero.

Controlling sources: [G1-V resources/errors/CV1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../../../docs/implementation/02-core-api-identities.md) · [profile and budget policy](../../../docs/implementation/01-profiles-and-defaults.md) · [G1-V independent fixtures](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [owning crate contract](../../../docs/implementation/crates/resource.md) · [accounting boundary](accounting.contract.md) · [reservation boundary](reservation.contract.md) · [admission boundary](admission.contract.md).

### Normative behaviour and paired acceptance

**REQ-6E4688F39486ABD593A5-R147-01.** MUST authorize scope before projecting counters; use exact checked facts, differentiate held/retained/consumed, and mark independently sampled observations as such rather than synthesizing a coherent total. Never include foreign tenant values, names or inferred global remainder.

**TEST-6E4688F39486ABD593A5-R147-01 (NotRun; verifies REQ-6E4688F39486ABD593A5-R147-01).** A held=6/consumed=3, B held=8/consumed=7; A viewer observes only A authorized fields. A measured zero versus unavailable remain distinct; no global remaining derived from B. Query with denied scope emits no private counter.

**REQ-6E4688F39486ABD593A5-R147-02.** MUST leave accounting unchanged; stale deltas or overflow do not reduce valid counters. On scope generation change retry only permitted projection, never recompute absent facts as zero or mutate grant. Snapshot cannot prove actual free capacity or authorize more work.

**TEST-6E4688F39486ABD593A5-R147-02 (NotRun; verifies REQ-6E4688F39486ABD593A5-R147-02).** A releases 6 during view: either latched old held=6 or new held=0 with same generation-consistent associated values, or explicitly independent samples; consumed=3 persists. B unaffected. Repeated reads issue zero debits/releases.

### Applicability, inherited policy and residual decisions

No observability sink, external metrics export, persistent usage billing, authorization policy or scheduling decision. Use current scoped projection only.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** Qualified coherent collection mechanism, field allowlist and telemetry retention require owner review; no invented throughput/SLA.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.


## Revision 158 — G1-V semantic reconciliation

### Private unqualified allocation evidence

If a backing allocation has measured excess beyond its admitted ticket, retain separately scoped exceptional observation for the exact owner and authorized diagnostic reviewer. Do not aggregate excess into held/admitted/reusable capacity or disclose it to an unrelated scope. In a coherent snapshot, distinguish original admitted ticket and consumed work from observed private allocation measured size; absent measurement stays unknown and cannot be converted to zero. This is not a new public metric or wire schema. After proven disposal the original hold changes by its admitted amount only; retained observation remains historical evidence where allowed.

Controlling design references: [accounting.contract.md](accounting.contract.md) · [admission.contract.md](admission.contract.md) · [diagnostic.contract.md](../../samueldb-error/src/diagnostic.contract.md).

**REQ-6E4688F39486ABD593A5-R158-01.** MUST keep private measured excess out of available/admitted capacity counters and disclose exceptional evidence only to the exact authorized audience.

**TEST-6E4688F39486ABD593A5-R158-01 (NotRun; verifies REQ-6E4688F39486ABD593A5-R158-01).** NotRun: record held 8 and measured private 10 for scope A, request usage under B and assert no foreign observation; authorized A review observes distinct 8/10, then disposal returns 8 once and does not add 2 to available.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 182 — U1-F exact per-file implementation handoff

Expose approved measured phase counters under the original attempt and bounded scope; actual inspected bytes, reserved bytes and terminal delivery are independent. Partial counters can accompany protected internal diagnostics but cannot qualify coverage, reveal member names/amounts or override unresolved terminal custody.

Controlling design references: [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [accounting.contract.md](accounting.contract.md) · [reservation.contract.md](reservation.contract.md) · [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-6E4688F39486ABD593A5-R182-01.** Usage MUST distinguish measured value, withheld value and not-run work without producing public partial proof, and retain exact attempt lineage independently of delivery.

**TEST-6E4688F39486ABD593A5-R182-01 (NotRun; verifies REQ-6E4688F39486ABD593A5-R182-01).** first phase inspects four bytes then canceled before hashing; report permitted four inspected only as incomplete telemetry, hashing NotRun (not verified zero) and no member label. Failure to deliver the redacted report leaves accounting facts unchanged.


## Revision 190 — Proposed Q0-ORDER1 measured logical backing

For scoped review report logical held entitlement, actual adopted backing, private excess, reached work and confirmed release separately. Reserved does not equal resident and measured capacity does not equal physical host memory consumption. Treat unknown/unavailable observation as such, not zero. Do not disclose key/row data or unauthorized memory usage across attempts.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [accounting.contract.md](accounting.contract.md) · [memory.contract.md](../../samueldb-platform/src/memory.contract.md) · [reservation.contract.md](reservation.contract.md).

**REQ-6E4688F39486ABD593A5-R190-01.** Usage MUST distinguish held capacity and private excess from physical process memory and unknown observations.

**TEST-6E4688F39486ABD593A5-R190-01 (NotRun; verifies REQ-6E4688F39486ABD593A5-R190-01).** O-48: privately observe excess while release pending; review retains held and excess separately, no inferred execution completion or global memory cap.
