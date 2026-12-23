---
document_id: "SDB-DOC-766CBA6FDADB16E72CF2"
title: "Rust contract: crates/samueldb-transaction/src/closed_scope.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-transaction/src/closed_scope.rs"
contract_level: 4
design_path: "crates/samueldb-transaction/src/closed_scope.contract.md"
implementation_path: "crates/samueldb-transaction/src/closed_scope.rs"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-766CBA6FDADB16E72CF2-813FFB0E44","REQ-766CBA6FDADB16E72CF2-6D2BA34116","REQ-766CBA6FDADB16E72CF2-R150-01","REQ-766CBA6FDADB16E72CF2-R150-02","REQ-766CBA6FDADB16E72CF2-R159-01","REQ-766CBA6FDADB16E72CF2-R160-01","REQ-766CBA6FDADB16E72CF2-R224-01"]
test_ids: ["TEST-766CBA6FDADB16E72CF2-A2E94225D0","TEST-766CBA6FDADB16E72CF2-55116AEEF9","TEST-766CBA6FDADB16E72CF2-66BC268FF8","TEST-766CBA6FDADB16E72CF2-R150-01","TEST-766CBA6FDADB16E72CF2-R150-02","TEST-766CBA6FDADB16E72CF2-R159-01","TEST-766CBA6FDADB16E72CF2-R160-01","TEST-766CBA6FDADB16E72CF2-R224-01"]
referenced_requirement_ids: ["F76"]
prior_document_sha256: "14d20ac49830b200e42544116025b261268cc59de4417599745f355909279fd0"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "346dc5f931879fd5a88de9f79391bce2625e03c57aba9c3f75c1ffe3cd12895b"
paired_requirement_tests: [{"requirement":"REQ-766CBA6FDADB16E72CF2-R150-01","test":"TEST-766CBA6FDADB16E72CF2-R150-01","status":"NotRun"},{"requirement":"REQ-766CBA6FDADB16E72CF2-R150-02","test":"TEST-766CBA6FDADB16E72CF2-R150-02","status":"NotRun"},{"requirement":"REQ-766CBA6FDADB16E72CF2-R159-01","test":"TEST-766CBA6FDADB16E72CF2-R159-01","status":"NotRun"},{"requirement":"REQ-766CBA6FDADB16E72CF2-R160-01","test":"TEST-766CBA6FDADB16E72CF2-R160-01","status":"NotRun"},{"requirement":"REQ-766CBA6FDADB16E72CF2-R224-01","test":"TEST-766CBA6FDADB16E72CF2-R224-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-transaction/src/closed_scope.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-transaction/src/closed_scope.rs` · **Owner:** [transaction authority](../../../docs/implementation/crates/transaction.md) · **Origin:** [49-audit-work-packages](../../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F76](../../../docs/implementation/features/F76.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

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

## Transaction ownership, identities and staged resource lifetimes (R081)

Keep scope closure distinct from proof of whether a previously admitted request executed. For an authorized lookup, return an existing disposition only with matching original scope and digest; never create a new admission after closure. A lost reply and later scope closure cannot establish NotAdmitted. A request missing original evidence remains subject to the qualified resolver, not a retry under the successor scope.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: retired owner scope, original operation correlation and current lookup authorization. Output: scoped original evidence if retained or qualified refusal. First reject new execution, then evaluate lookup separately; a closed writer session cannot manufacture NotAdmitted for an accepted unresolved operation. G1-V closed handles have no durable outcome lookup, while authorized D1C epoch-1 lookup uses original intent rather than reconstructing state.

## Paired interface R089 · T05

[Integration rule T05](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t05) · [Counterpart](../../../crates/samueldb-transaction/src/rollback.contract.md).

T05 consumer of samueldb-transaction/src/rollback: revoke future execution on the closed scope while keeping authorized original lookup semantics. Do not interpret cleanup-complete as abort or absent receipt as NotAdmitted. Fixture terminal response lost then scope closed; query under permitted resolver either recovers original terminal or retains qualified unknown, with no duplicate effect and no reopened old handle.

## Implementation acceptance R095-ROOT-13

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-13. In synthetic D1C disconnect after possible commit of K and close authority for new operations; request authorized original resolution. If receipt proof is absent, retain unresolved rather than returning no admission. Positive restored eligible receipt reveals original known outcome with no second write. Unauthorized same-key query can refuse with no existence disclosure; reopening write scope is not a prerequisite for separately approved lookup.

## End-to-end schedule R101-T09-2

[Implementation schedule T09](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t09) · [Step 1](../../../crates/samueldb-sync/src/conflict.contract.md#end-to-end-schedule-r101-t09-1) · [Step 3](../../../crates/samueldb-core/src/lifecycle.contract.md#end-to-end-schedule-r101-t09-3). Documentary acceptance only; not executed.

T09 · Step 2 of 3. Re-evaluate permission, writer fence, original scoped ID and exact canonical bytes before accepting any proposal. Pause after binding, then change the writer fence; old preparation cannot publish. A matching authorized current attempt uses the single qualified decision authority and never treats local candidate state as terminal.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

In R101-T09 pin exact canonical intent, original scoped ID and writer fence, then make the old binding stale before authorization of a pending offline proposal. Use independent publication/decision observers to verify zero new effects and no state of a different attempt consumed. Matching current requests may resolve only their own durable result; an old fence does not imply known abort.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

For original-effect handling, consume identity and intent proof from the qualified transaction/receipt owners and current permission and writer fence from their owners. Compare exact scope and decide whether a request can reach original lookup or private stage before dispatch. A refusal cannot expose a hidden original receipt, and an unknown outcome cannot be rerouted as a new operation.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

For completed-scope handling, matching original intent and current authority allow scoped original resolution, not mutation of recorded effect. Changed operations or stale writer permission refuse without reading or changing unrelated terminal evidence. If the prior result remains ambiguous, preserve its identity and holdings; a fresh operation must be separately authorized and must not be used to resolve the old one.

## Master clause reconciliation R118 M14-019

[Pinned master clause M14-019](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L717-L717) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-019). Reviewed-partial; design only, runtime NotRun.

A close boundary can retire only resources of the exact original attempt. Known no-effect private cancellation and unresolved possible publication are distinct: retain the latter's protected lookup evidence, and return verified terminal evidence only under current authority. Do not create a new attempt, reopen a closed fence or rewrite original outcome to reconcile a stale caller.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Synthetic D1C or later qualified closed-scope effect handling must recheck current permission, writer fence, original canonical bytes and terminal lookup; no native volatile durable token. If missing proof is hidden by an apparently clean new operation, block release. Resolve only exact original authority and retain any unresolved durable evidence while stopped.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Close or resolve a scoped attempt using resident transaction state and approved authority facts, with permitted resource, security, WAL or MVCC evidence only. Offline coordinator or transport completion cannot supply a terminal fact, and adding direct sync/stream dependencies would invert ownership. If exact disposition is unknown, retain original evidence rather than manufacturing local completion.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet CLOSED-SCOPE-RESOLVE-ONLY, NotRun: under synthetic D1C same original operation/epoch, lose terminal reply, close admission and query with currently authorized original lookup scope. Independent terminal evidence yields original result only if actually proved; variant with missing proof stays unresolved. Reviewer captures no reopened writer, no new keyed operation or false NotAdmitted from closure, and scoped cleanup versus retained original proof.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L1: Rust contract: crates/samueldb-transaction/src/closed_scope.rs | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L53: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | L53: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L27: Transaction ownership, identities and staged resource lifetimes (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-766CBA6FDADB16E72CF2-813FFB0E44 | 12 | requirement_group |
| REQ-766CBA6FDADB16E72CF2-6D2BA34116 | 17 | requirement_group |
| TEST-766CBA6FDADB16E72CF2-A2E94225D0 | 22 | evidence_group |
| TEST-766CBA6FDADB16E72CF2-55116AEEF9 | 55 | evidence_group |
| TEST-766CBA6FDADB16E72CF2-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Owns post-close execution rejection and separate authorized original-effect lookup coordination for retired writer scope; consumes exact closure/attempt identity and actual owner outcome proof.

Controlling and related design paths: [transaction.md](../../../docs/implementation/crates/transaction.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [retry.contract.md](retry.contract.md) · [rollback.contract.md](rollback.contract.md).

### Normative behaviour and paired verification

**REQ-766CBA6FDADB16E72CF2-R150-01.** MUST close admission without implying no business effect. Closure invalidates local handles and future execution; does not extinguish separately authorized original durable lookup. G1-V closed handle never yields durable status.

**TEST-766CBA6FDADB16E72CF2-R150-01 (NotRun; verifies REQ-766CBA6FDADB16E72CF2-R150-01).** D1C accepted effect loses terminal reply, close writer scope; old handle cannot stage. Current authorized original lookup K,D returns matching retained terminal only on proof, or unresolved; closure alone yields neither abort nor NotAdmitted. G1-V close then use stale local handle: refuse before owner lookup.

**REQ-766CBA6FDADB16E72CF2-R150-02.** MUST verify current lookup authorization, original scope/epoch/digest and actual retained evidence, refusing wrong-scope or changed-effect lookup before disclosure. Never reopen old writer, mutate record during resolve or synthesize missing proof.

**TEST-766CBA6FDADB16E72CF2-R150-02 (NotRun; verifies REQ-766CBA6FDADB16E72CF2-R150-02).** After D1C close, request authorized resolver with same display key but changed digest and separate unauthorized tenant. Compare refusal and zero hidden receipt inspection; matching original proof returns exact decision with no new admission/terminal. Missing original proof remains unknown.

### Applicability and open decisions

No transport/session owner or external effects; durable lookup only under qualified profile, closure remains local lifecycle.

**Open before D4:** Exact resolver interface, retired receipt retention mapping and access revocation/crash tests pending.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Closed writer vs retained historic lookup.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-766CBA6FDADB16E72CF2-R159-01.** Closing a D1C writer MUST invalidate only the local handle; authorized durable Resolve MUST use retained original identity and never reopen that handle.

**TEST-766CBA6FDADB16E72CF2-R159-01 (NotRun; verifies REQ-766CBA6FDADB16E72CF2-R159-01).** NotRun: Close W after P03; W rejects use while same original authorized operation still resolves from independently proved retained receipt. Wrong scope returns no disclosure.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Retired handles cannot mint/reopen original reservation. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-766CBA6FDADB16E72CF2-R160-01.** Mode3 Close MUST invalidate only the local handle, retaining relevant original scoped lookup/evidence and burn. Reserve-only historical readers must not disclose unrelated target or synthesize retry permission; concrete current authorization still gates lookup.

**TEST-766CBA6FDADB16E72CF2-R160-01 (NotRun; verifies REQ-766CBA6FDADB16E72CF2-R160-01).** NotRun: Close attempted creator after complete proved reserve2, retry exact scope returns unresolved; rejected foreign scope cannot observe existence; W handle reuse yields no second append.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev224 — D1C-ID1 transaction replay and stage prerequisite

**REQ-766CBA6FDADB16E72CF2-R224-01.** Candidate historical retired-window check on exact independent tenant/client/kind and inclusive epoch fence. No old handle reopening, no new execution, no current authorization or external disclosure.

**TEST-766CBA6FDADB16E72CF2-R224-01 (verifies REQ-766CBA6FDADB16E72CF2-R224-01).** Candidate checkpoint retirement prevents fresh plan in closed window; exact identity and foreign scope checked by retry owner. Exact local scoped evidence recorded separately; whole-provider and production qualification remain NotRun.
