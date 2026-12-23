---
document_id: "SDB-DOC-65998ABDD3A0A5436E74"
title: "Rust contract: crates/samueldb-transaction/src/job_receipts.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 222
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-transaction/src/job_receipts.rs"
contract_level: 4
design_path: "crates/samueldb-transaction/src/job_receipts.contract.md"
implementation_path: "crates/samueldb-transaction/src/job_receipts.rs"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-65998ABDD3A0A5436E74-813FFB0E44","REQ-65998ABDD3A0A5436E74-6D2BA34116","REQ-65998ABDD3A0A5436E74-R150-01","REQ-65998ABDD3A0A5436E74-R150-02","REQ-65998ABDD3A0A5436E74-R193-01","REQ-65998ABDD3A0A5436E74-R196-01","REQ-65998ABDD3A0A5436E74-R197-01","REQ-65998ABDD3A0A5436E74-R222-01"]
test_ids: ["TEST-65998ABDD3A0A5436E74-A2E94225D0","TEST-65998ABDD3A0A5436E74-9F652EF53E","TEST-65998ABDD3A0A5436E74-B5AB666FA2","TEST-65998ABDD3A0A5436E74-R150-01","TEST-65998ABDD3A0A5436E74-R150-02","TEST-65998ABDD3A0A5436E74-R193-01","TEST-65998ABDD3A0A5436E74-R196-01","TEST-65998ABDD3A0A5436E74-R197-01","TEST-65998ABDD3A0A5436E74-R222-01"]
referenced_requirement_ids: ["F67","P099"]
prior_document_sha256: "2a7b59bafcf307dc8bf83ae57ba94ea1006bd0f52d51f45f612a556ce2447772"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f51a65a892afd35e610b30287e903b2d38fe85883d13ea2c1fabb6a71f1f74ee"
paired_requirement_tests: [{"requirement":"REQ-65998ABDD3A0A5436E74-R150-01","test":"TEST-65998ABDD3A0A5436E74-R150-01","status":"NotRun"},{"requirement":"REQ-65998ABDD3A0A5436E74-R150-02","test":"TEST-65998ABDD3A0A5436E74-R150-02","status":"NotRun"},{"requirement":"REQ-65998ABDD3A0A5436E74-R193-01","test":"TEST-65998ABDD3A0A5436E74-R193-01","status":"NotRun"},{"requirement":"REQ-65998ABDD3A0A5436E74-R196-01","test":"TEST-65998ABDD3A0A5436E74-R196-01","status":"NotRun"},{"requirement":"REQ-65998ABDD3A0A5436E74-R197-01","test":"TEST-65998ABDD3A0A5436E74-R197-01","status":"NotRun"},{"requirement":"REQ-65998ABDD3A0A5436E74-R222-01","test":"TEST-65998ABDD3A0A5436E74-R222-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact persistent job inventory/receipt authority and import-mode profile composition still held."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure transaction decision-plan fixture pending scope approval. Real lock authority, durable receipts, root transaction/owner lease arbitration and actual resource release stay held."}
approved_design_scopes: ["TX-PLAN-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-transaction/src/job_receipts.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-transaction/src/job_receipts.rs` · **Owner:** [transaction authority](../../../docs/implementation/crates/transaction.md) · **Origin:** [35-advanced-features-work-packages](../../../docs/implementation/35-advanced-features-work-packages.md).  
**Feature obligations:** [F67](../../../docs/implementation/features/F67.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped stable operation identity, source epoch and staged state → typed disposition or scoped evidence

This file operates inside the transaction boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate dedupe, current permission and writer/fence; record once through authoritative layer, never infer external effects

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Conflict, Denied or UnknownOutcome when proof missing

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Replay same operation after lost reply returns original decision; different digest conflicts
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Interrupted exact range import (R073)

Publish each RangeApplied receipt in the same decision as its own effects under exact job generation/range coordinate and digest. On terminal finalization reconcile the independently sealed expected range inventory and bind its ordered receipt digest. Unknown original outcome blocks new effects; same-key mismatched range digest refuses.

## Redacted signed evidence without private linkage (R077)

An outward audit projection identity is not effect idempotency identity and must not be used to resolve a write without exact authorized original scope. Signature validates projection fields only; retain distinct private transaction receipts with their original proof bindings.

## Transaction ownership, identities and staged resource lifetimes (R081)

Associate terminal receipt with original job unit and exact effect coordinate before advancing external job progress. A receipt for item 3 cannot fill a hole at item 2, and a plausible result value without receipt is not completion. A denied caller cannot enumerate another unit's receipts by testing keys. Do not reinterpret external acknowledgments as transaction evidence.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-018](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-018), [M14-060](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-060).

Expose projected transaction history and operations receipt views separately from current data or administration logs. A denied receipt or locally expired correlation can prevent disclosure without revising historical disposition. Test two operations that leave the same rows, one an abort and one a no-op commit; rows cannot serve as history proof.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#fixtures). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Seal an ordered approved job inventory of three ranges under one generation. Publish receipts 1 and 3 but let receipt 2's effect outcome remain unknown; later job terminal and contiguous prefix cannot advance across 2. Lookup 2 with its original authorized digest either returns exact recorded decision or preserves uncertainty; digest-swapped retry has no new effect. Qualified completion binds ordered range receipt digests only after all exact expected coordinates are proved, distinct from UI progress and owner transaction identity.

## Paired interface R089 · T06

[Integration rule T06](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t06) · [Counterpart](../../../crates/samueldb-transaction/src/retry.contract.md).

T06 consumer of samueldb-transaction/src/retry: resolve the exact original receipt under current authorized rights, retaining original source scope, effect digest and operation kind separately from source/display metadata. Under eligible D1C/optional job profile compare original typed effect proof, not live row bytes. Identical receipts on delivery retry must not advance any effect or create a newly minted target scope.

## Implementation acceptance R096-ROOT-14

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#root). This card is proposed; implementation and runtime observation remain unverified.

RG-C14. An exact qualified import seals original receipt K; scope A originally commits, user loses reply, and independently authorized reader resolves current access elsewhere. Receipt recovery must preserve original identity and durable disposition, not renew cause or print a new remote effect. Under same canonical bytes but changed import publication mode, refuse intent conflict before any staged changes. A redacted receipt still cannot verify another store's effect.

## End-to-end schedule R101-T03-3

[Implementation schedule T03](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t03) · [Step 1](../../../crates/samueldb-core/src/database_id.contract.md#end-to-end-schedule-r101-t03-1) · [Step 2](../../../crates/samueldb-transaction/src/transaction_id.contract.md#end-to-end-schedule-r101-t03-2). Documentary acceptance only; not executed.

T03 · Step 3 of 3. The matching retry after lost reply observes the original receipt via the authoritative scoped lookup, with total publication count one. Same X with differing intent refuses; if neither original decision nor its absence is proved, preserve uncertainty. Retire only per-attempt transport and lookup resources, never original evidence.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

In R101-T03 drop the first outward reply only after the fixture independently witnesses original publication and then retry with the same scoped ID. Save exact intent equality, original terminal receipt identity and owner effect count. Replay must not produce another material effect; a divergent request or unqualified lookup cannot expose the original result, and ambiguous state remains unresolved.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Only wire once the qualified operation owner can provide stable terminal evidence and the current lookup scope can be checked. Bind original intent, store and writer incarnation before returning a matching immutable receipt to a lawful caller. Transport completion or missing receipt proof returns scoped unresolved status, not newly applied effects or authoritative absence.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A verified exact scoped terminal outcome returns the original receipt once per lookup, with no new effect. If matching request bytes are proved but the original decision evidence is unavailable, keep uncertainty and needed durable proofs; a different intent, expired authority or cross-store token never authorizes disclosure. Reattempt only the authorized original lookup, not an automatic new job.

## Master clause reconciliation R117 M14-062

[Pinned master clause M14-062](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L779-L779) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-062). Reviewed-partial; design only, runtime NotRun.

For authorized receipt lookup keep observed terminal outcome, amount of confirmed effect and original durable evidence distinct from response delivery. Unknown must survive a lost reply or uncertain lookup without being counted as a proved abort or a second write. Known original abort and proved original commit both need exact authorized scope to disclose.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

G1-V makes no durable job receipt claim. An independently qualified synthetic D1C or explicitly admitted later receipt path requires exact immutable scoped intent and authoritative terminal disposition at lookup after interruption. If receipt coverage, current authorization or original identity is ambiguous, keep effect uncertainty and refuse new success; byte-valid receipt from another scope never passes.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use the transaction owner's scoped verified outcomes plus qualified WAL and security/core evidence where applicable. Do not import clients, CDC or replication to build a more convenient receipt from delivery/applied symptoms; result lookup belongs to original owner. If matching terminal proof is missing, preserve uncertainty and withhold any new commit or abort evidence.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet OPTIONAL-IMPORT-RECEIPT-HOLE, NotRun: named exact-range job context with covered unit 1, unresolved unit 2 and matching canonical receipt for unit 3. Independent ledger expects progress stop at unresolved unit 2, no new unit derived from published audit projection or visible rows. Reviewer retains precise unit scope/digest/outcome and retired scratch only; control verified contiguous receipt evidence advances eligible cursor once. Does not activate import in initial G1-V/D1C.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L99: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L75: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L45: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L61: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L81: Failure decisions R114 | Review section |
| Serialization | L61: literal candidate | Review context |
| Compatibility | L93: Release qualification relevance R124 | Review section |
| Observability | L31: Redacted signed evidence without private linkage (R077) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: Transaction ownership, identities and staged resource lifetimes (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-65998ABDD3A0A5436E74-813FFB0E44 | 12 | requirement_group |
| REQ-65998ABDD3A0A5436E74-6D2BA34116 | 17 | requirement_group |
| TEST-65998ABDD3A0A5436E74-A2E94225D0 | 22 | evidence_group |
| TEST-65998ABDD3A0A5436E74-9F652EF53E | 69 | evidence_group |
| TEST-65998ABDD3A0A5436E74-B5AB666FA2 | 105 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Optional authorized job effect receipt aggregation over immutable expected ordered range inventory, source/generation and independently proved original transaction effects. Progress and terminal coverage are derived only from verified exact unit receipts, not UI status.

Controlling and related design paths: [transaction.md](../../../docs/implementation/crates/transaction.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [264-p088-import-replay-and-receipts.md](../../../docs/implementation/264-p088-import-replay-and-receipts.md) · [333-r049-operator-job-contract.md](../../../docs/implementation/333-r049-operator-job-contract.md) · [retry.contract.md](retry.contract.md) · [closed_scope.contract.md](closed_scope.contract.md).

### Normative behaviour and paired verification

**REQ-65998ABDD3A0A5436E74-R150-01.** MUST preserve contiguous expected-coordinate coverage and exact matching scoped unit identity/digest; out-of-order successful receipts do not advance past missing or unknown unit. Completion requires all exact expected receipts in correct order under approved job generation, not visible rows or receipt count.

**TEST-65998ABDD3A0A5436E74-R150-01 (NotRun; verifies REQ-65998ABDD3A0A5436E74-R150-01).** Optional import expected ranges 1,2,3; verified 1 and 3 but uncertain 2. Progress remains contiguous 1 and completion unavailable; exact original receipt for 2 later proves all three, advance coverage once. Duplicate receipt for 3 does not increase coverage.

**REQ-65998ABDD3A0A5436E74-R150-02.** MUST resolve actual original authorized unit receipt via retry owner before deriving job progress. Digest/epoch swapped unit or foreign job generation refuses without new effects. Matching redelivery preserves original known or unknown disposition; no automatic replacement job/operation on uncertainty.

**TEST-65998ABDD3A0A5436E74-R150-02 (NotRun; verifies REQ-65998ABDD3A0A5436E74-R150-02).** Replay unit 2 same key/digest after reply loss: original proof resolves or remains uncertain. Try changed digest and same label from different source generation: neither fills hole or creates new unit. Capture no new terminal counts, scratch disposal distinct from coverage.

### Applicability and open decisions

Import/job receipt pipeline separately qualified; G1-V and initial D1C do not enable optional job completion. Job receipt does not own import policy, external effects or WAL format.

**Open before D4:** Exact inventory evidence, optional import receipt replay and hole/retirement tests need qualification; all runtime NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

Define progress as size of the maximal contiguous prefix of the admitted expected unit inventory for which independently resolved original receipts match job identity, source epoch, coordinate and payload mapping. Maintain out-of-order matching receipts privately; duplicate same receipt is inert and any conflicting authoritative fact halts progress. Advance prefix only from owner evidence, not worker order.

For finite inventoried contiguous coordinates use a private checked prefix length p initialized to 0, not the coordinate value. While p < actual admitted inventory length and receipt at inventory[p] is resolved and matches all bindings, advance via checked successor; otherwise stop. Zero inventory, where independently admitted by owner, is complete by inventory closure not implicit receipt. A conflict at an already credited coordinate invalidates completion eligibility for the affected job; it does not decrement and replay committed mutations.

Controlling design references: [transaction.md](../../../docs/implementation/crates/transaction.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [bulk.contract.md](../../samueldb-ingestion/src/bulk.contract.md) · [import.contract.md](../../samueldb-ingestion/src/import.contract.md).

**REQ-65998ABDD3A0A5436E74-R193-01.** Job receipt progress MUST advance monotonically only by newly resolved contiguous exact unit receipts and MUST NOT count duplicate receipt delivery as a new unit. Prefix calculation MUST use admitted inventory positions and checked progression, not arithmetic on opaque coordinate values.

**TEST-65998ABDD3A0A5436E74-R193-01 (NotRun; verifies REQ-65998ABDD3A0A5436E74-R193-01).** Expected units 1,2,3,4; arrive receipts 3,1,4,3 duplicate, then 2. Prefix evolves 0,1,1,1,4; confirm four units exactly once. If second receipt arrives from another job generation, prefix stays 1 and no completion. Inventory uses opaque ordered labels U,Q,Z (not numeric), receipts Q,Z then U: p is 0,0,3, no sorting labels or creating U+1.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact persistent job inventory/receipt authority and import-mode profile composition still held..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Admit exact immutable job identity/generation, expected ordered finite unique unit identities and exact coordinate/digest/extent tuples independently supplied; scoped synthetic owner receipt observations contain original operation ID, exact job/unit identity and terminal receipt status Confirmed/Unknown/Refused. No inference from worker label/count. For each observed receipt, match exact required identity by bounded lookup, reject foreign tuple; duplicate identical receipt inert, conflicting authoritative receipt for same unit blocks overall completion (retain prior owner fact, no effect retry). Prehold measured one state slot per expected unit, record confirmed positive only from independently supplied owner evidence. Compute checked p=0 while p<N and slot[p] Confirmed exact: p++; stop at first hole/unknown/refused. Positive progress p and completion iff p=N and original inventory/receipt observation closure; zero units closed inventory complete. Late out-of-order exact receipt fills hole in freshly reconciled same-identity fixture, no new dispatch or durable owner record. No arithmetic on opaque coordinates. Resource/cancel/work denial never advances unobserved.

Controlling design references: [transaction.md](../../../docs/implementation/crates/transaction.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md).

**REQ-65998ABDD3A0A5436E74-R196-01.** Job receipt plan MUST positively calculate exact contiguous confirmed prefix under fully bound independent owner observations without duplicate credit or inferred durable effects.

**TEST-65998ABDD3A0A5436E74-R196-01 (NotRun; verifies REQ-65998ABDD3A0A5436E74-R196-01).** TP-03: expected A,B,C,D, receipts C,A,D,C duplicate,B → prefix 0,1,1,1,4; B from wrong generation no completion. Conflicting terminal proof blocks complete even if earlier p credited. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure transaction decision-plan fixture pending scope approval. Real lock authority, durable receipts, root transaction/owner lease arbitration and actual resource release stay held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-transaction/src/job_receipts.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): TX-PLAN-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [transaction.md](../../../docs/implementation/crates/transaction.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-65998ABDD3A0A5436E74-R197-01.** Preserve exact approved role crates/samueldb-transaction/src/job_receipts.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-65998ABDD3A0A5436E74-R197-01 (NotRun; verifies REQ-65998ABDD3A0A5436E74-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-transaction/src/job_receipts.contract.md membership and scope TX-PLAN-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev222 — selected TX-PLAN-V1 implementation

**REQ-65998ABDD3A0A5436E74-R222-01.** Exact job/generation and independently ordered unique unit/original operation/coordinate/digest/extent inventory; receipt operation and embedded unit tuple MUST both match the independently supplied expected original operation. One charged observation slot per required unit; exact duplicate inert, foreign tuple refusal, conflict preserves prior fact privately but excludes the disputed slot from contiguous prefix and blocks completion (no independently qualified prior credited prefix exists in this synthetic API). Contiguous prefix counts only original exact Confirmed slots; full inventory and observation closure needed for completion. Borrowed cancellation is checked before observation and final result; no unobserved progress. No dispatch, WAL or owner receipt authority.

**TEST-65998ABDD3A0A5436E74-R222-01 (verifies REQ-65998ABDD3A0A5436E74-R222-01).** TP-03: C/A/D/C/B yields 0/1/1/1/4 prefix; conflicting terminal receipt stops prefix at the disputed slot and blocks complete; wrong generation, foreign operation, and altered embedded unit operation refuse. Actual local execution evidence is tracked separately; whole-program and production acceptance remain NotRun.
