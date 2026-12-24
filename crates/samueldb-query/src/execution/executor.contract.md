---
document_id: "SDB-DOC-D4BCB38F7E97111A9646"
title: "Rust contract: crates/samueldb-query/src/execution/executor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 20
package_revision: 221
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-query/src/execution/executor.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/executor.contract.md"
implementation_path: "crates/samueldb-query/src/execution/executor.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D4BCB38F7E97111A9646-9E73E878F3","REQ-D4BCB38F7E97111A9646-53D0C7ED15","REQ-D4BCB38F7E97111A9646-R153-01","REQ-D4BCB38F7E97111A9646-R153-02","REQ-D4BCB38F7E97111A9646-R164-01","REQ-D4BCB38F7E97111A9646-R165-01","REQ-D4BCB38F7E97111A9646-R166-01","REQ-D4BCB38F7E97111A9646-R167-01","REQ-D4BCB38F7E97111A9646-R170-01","REQ-D4BCB38F7E97111A9646-R171-01","REQ-D4BCB38F7E97111A9646-R172-01","REQ-D4BCB38F7E97111A9646-R186-01","REQ-D4BCB38F7E97111A9646-R188-01","REQ-D4BCB38F7E97111A9646-R192-01","REQ-D4BCB38F7E97111A9646-R194-01","REQ-D4BCB38F7E97111A9646-R216-01","REQ-D4BCB38F7E97111A9646-R218-01","REQ-D4BCB38F7E97111A9646-R219-01","REQ-D4BCB38F7E97111A9646-R219-AGG-01","REQ-D4BCB38F7E97111A9646-R220-01","REQ-D4BCB38F7E97111A9646-R220-02","REQ-D4BCB38F7E97111A9646-R221-JOIN-01","REQ-D4BCB38F7E97111A9646-R221-01"]
test_ids: ["TEST-D4BCB38F7E97111A9646-2B1D6194EB","TEST-D4BCB38F7E97111A9646-0719D03BE4","TEST-D4BCB38F7E97111A9646-12CF22F625","TEST-D4BCB38F7E97111A9646-R153-01","TEST-D4BCB38F7E97111A9646-R153-02","TEST-D4BCB38F7E97111A9646-R164-01","TEST-D4BCB38F7E97111A9646-R165-01","TEST-D4BCB38F7E97111A9646-R166-01","TEST-D4BCB38F7E97111A9646-R167-01","TEST-D4BCB38F7E97111A9646-R170-01","TEST-D4BCB38F7E97111A9646-R171-01","TEST-D4BCB38F7E97111A9646-R172-01","TEST-D4BCB38F7E97111A9646-R186-01","TEST-D4BCB38F7E97111A9646-R188-01","TEST-D4BCB38F7E97111A9646-R192-01","TEST-D4BCB38F7E97111A9646-R194-01","TEST-D4BCB38F7E97111A9646-R216-01","TEST-D4BCB38F7E97111A9646-R218-01","TEST-D4BCB38F7E97111A9646-R219-01","TEST-D4BCB38F7E97111A9646-R219-AGG-01","TEST-D4BCB38F7E97111A9646-R220-01","TEST-D4BCB38F7E97111A9646-R220-02","TEST-D4BCB38F7E97111A9646-R221-JOIN-01","TEST-D4BCB38F7E97111A9646-R221-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "9cc20b3ab0819de12b340059dc60ef6cc711e4420e88950b0237835cacf8b740"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7ba3e9c1200a37e8adf5ee6e3f2da7f6f7e2164d291b99504e0f29ff9af48aec"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-D4BCB38F7E97111A9646-9E73E878F3","REQ-D4BCB38F7E97111A9646-53D0C7ED15"],"dependency":["TEST-D4BCB38F7E97111A9646-12CF22F625"],"verification":["TEST-D4BCB38F7E97111A9646-12CF22F625"]}}
paired_requirement_tests: [{"requirement":"REQ-D4BCB38F7E97111A9646-R153-01","test":"TEST-D4BCB38F7E97111A9646-R153-01","status":"NotRun"},{"requirement":"REQ-D4BCB38F7E97111A9646-R153-02","test":"TEST-D4BCB38F7E97111A9646-R153-02","status":"NotRun"},{"requirement":"REQ-D4BCB38F7E97111A9646-R164-01","test":"TEST-D4BCB38F7E97111A9646-R164-01","status":"NotRun"},{"requirement":"REQ-D4BCB38F7E97111A9646-R165-01","test":"TEST-D4BCB38F7E97111A9646-R165-01","status":"NotRun"},{"requirement":"REQ-D4BCB38F7E97111A9646-R166-01","test":"TEST-D4BCB38F7E97111A9646-R166-01","status":"NotRun"},{"requirement":"REQ-D4BCB38F7E97111A9646-R167-01","test":"TEST-D4BCB38F7E97111A9646-R167-01","status":"NotRun"},{"requirement":"REQ-D4BCB38F7E97111A9646-R170-01","test":"TEST-D4BCB38F7E97111A9646-R170-01","status":"NotRun"},{"requirement":"REQ-D4BCB38F7E97111A9646-R171-01","test":"TEST-D4BCB38F7E97111A9646-R171-01","status":"NotRun"},{"requirement":"REQ-D4BCB38F7E97111A9646-R172-01","test":"TEST-D4BCB38F7E97111A9646-R172-01","status":"NotRun"},{"requirement":"REQ-D4BCB38F7E97111A9646-R186-01","test":"TEST-D4BCB38F7E97111A9646-R186-01","status":"NotRun"},{"requirement":"REQ-D4BCB38F7E97111A9646-R188-01","test":"TEST-D4BCB38F7E97111A9646-R188-01","status":"NotRun"},{"requirement":"REQ-D4BCB38F7E97111A9646-R192-01","test":"TEST-D4BCB38F7E97111A9646-R192-01","status":"NotRun"},{"requirement":"REQ-D4BCB38F7E97111A9646-R194-01","test":"TEST-D4BCB38F7E97111A9646-R194-01","status":"NotRun"},{"requirement":"REQ-D4BCB38F7E97111A9646-R216-01","test":"TEST-D4BCB38F7E97111A9646-R216-01","status":"Pass"},{"requirement":"REQ-D4BCB38F7E97111A9646-R218-01","test":"TEST-D4BCB38F7E97111A9646-R218-01","status":"NotRun"},{"requirement":"REQ-D4BCB38F7E97111A9646-R219-01","test":"TEST-D4BCB38F7E97111A9646-R219-01","status":"Pass"},{"requirement":"REQ-D4BCB38F7E97111A9646-R219-AGG-01","test":"TEST-D4BCB38F7E97111A9646-R219-AGG-01","status":"NotRun"},{"requirement":"REQ-D4BCB38F7E97111A9646-R220-01","test":"TEST-D4BCB38F7E97111A9646-R220-01","status":"NotRun"},{"requirement":"REQ-D4BCB38F7E97111A9646-R220-02","test":"TEST-D4BCB38F7E97111A9646-R220-02","status":"Pass"},{"requirement":"REQ-D4BCB38F7E97111A9646-R221-JOIN-01","test":"TEST-D4BCB38F7E97111A9646-R221-JOIN-01","status":"Pass"},{"requirement":"REQ-D4BCB38F7E97111A9646-R221-01","test":"TEST-D4BCB38F7E97111A9646-R221-01","status":"NotRun"}]
approved_design_scopes: ["Q0-ORDER1: D4 scoped; runtime NotRun"]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r216_evidence: {"scope":"explicit local q0-reference selected source","status":"Pass","broader_maturity":"unchanged"}
r218_prior_document_sha256: "807f51d2f5fec10530d922c8d3e042f32af3b2a93e6fdc6c0d5fa25d97b215f3"
---

# Rust contract: crates/samueldb-query/src/execution/executor.rs

**SQL0 seam:** Use authorized typed primary-key scan, then filtering and result count. Failed or canceled SQL0 never reports completed partial rows. [SQL0 design](../../../../docs/implementation/99-sql0-reference-plan-and-results.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/execution/executor.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../docs/implementation/features/F17.md), [F59](../../../../docs/implementation/features/F59.md), [F62](../../../../docs/implementation/features/F62.md), [F66](../../../../docs/implementation/features/F66.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Admitted plan, authenticated snapshot and child reservation → bounded typed batch stream with terminal disposition.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Pull qualified operators under captured context, reauthorize at declared boundaries and release cursor, pin and spill on close.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Cancellation or expiry after partial output returns non-complete status, while committed mutation outcome remains independently resolvable.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Revoke before batch two in an ordered query; deliver no further data, release all reservations and do not report a completed result.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## PAR-LOCAL-EXEC1 (R062 candidate)

Optional native, read-only same-snapshot execution. PrepareParts(bound scan, exact snapshot pin, parent grant) enumerates disjoint typed half-open key ranges with stable ordinal, one authoritative underlying manifest and nonoverlapping budget subleases before assigning workers. FinishPart binds ordinal, plan generation, snapshot, scope and owned private bounded buffer with completion witness. Verified identical terminal replay is harmless; conflicting, missing or canceled part prevents ordinary completion and returns leases once. Coordinator alone authorizes publication after full required coverage. First profile scopes to no row-dependent fallible expressions unless a qualified serial reference is selected; parallel failure timing cannot replace serial error semantics. Fixture workers finish 2,0 then 1 cancels with partial data: no completed output, caller’s independent pin remains scoped.

## Result visibility for qualified external runs (R064)

Observe complete coverage before ordinary output, even if enough provisional rows are already buffered. Acquire required final-buffer grant before dispatch or other irreversible scratch scheduling. Engine owner only certifies release after new run graph verification, current policy and exact operation generation; workers deliver sealed private run references only. Consumer does not issue readable partial success on a missing required run, late storage failure, insufficient final buffer or closed scope. If separate output-paging lane is qualified, it uses already sealed result under exact cursor binding, not producer progress. Fixture run1 contains top k, required run2 fails: zero ordinary result rows/cursor, retain physical charges until proven cleanup.

## JPAR1 exact parallel equijoin (R065)

This coordinator owns the role validation envelope and logical failure outcome, not the first worker to finish. Stage atomically; require the frozen partition and NULL-lane closure inventory, exact output order, current policy, and active attempt before emitting success or applying LIMIT. Empty validated left and LIMIT 0 do not open right data. Any opt-in eager tail-validation rule must be explicit and must not alter ordinary SQL-J1 reference error coverage.

## Commit-aligned online index cutover (R070)

Before public release check pinned exact integrity and current policy generation. Quarantine discards private candidates; any separately admitted stream with rows already emitted terminates incomplete instead of splicing a new plan. Reclamation is unrelated to release authorization.

## Endpoint-version temporal range joins (R073)

Before sealing verify all three history feeds cover the exact authorized cut and all required version paths. Missing history refuses whole query; policy change vetoes release without leaking hidden interval existence. Do not convert endpoint omission or provider resolve failure into an apparently complete negative result.

## Complete federated observations (R074)

Buffer exact FED-OBS1 results privately under scoped grants. Complete only when every required source provides matching current terminal proof and authorized refinement/release can succeed. Discard partial aggregates and join output on one terminal gap. Do not synthesize LEFT unmatched rows from downstream timeout or failed source.

## Exact binary SQL set operations (R077)

Require verified EOF for both role streams, even empty L, under one read cut. Stage all output privately; exhaustion, cancellation, missing required input or changed scope prevents ordinary completion. Release both source grants after their actual cleanup, not at a partial result.

## Cache generation and waiter ownership (R078)

Treat cache hit/fill as nonauthoritative immutable candidate. Obtain authorized coherent artifact pin and stage an exact result; recheck original scope at release. If cache invalidates, retry only qualified same-cut baseline before output. Never turn cache resource metrics into completion proof.

## Implementation handoff R085

[Build order and qualification evidence](../../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input OneShotSql0UIR, CoherentReadPin and BufferGrant; output complete typed result or no rows. Confirm rights/profile, scan ascending primary key, apply WHERE then projection then result limit, publish private buffer only after live fence. Release scan cursor/reservations on success and refusal; retain caller-owned transaction. Fixture: FALSE row at lower key doesn't consume LIMIT 1; failure before required completion yields no ordinary prefix.

## Paired interface R091 · J11

[Integration rule J11](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j11) · [Counterpart](../../../../crates/samueldb-query/src/profile.contract.md).

J11 consumer of query/profile. Verify intact eligibility against actual plan, read cut, provider and publication scope before execution; on expired or mixed basis discard query-owned resources, leave caller read pin alone. Fixture: a valid SQL0 read under one pin produces a complete typed envelope; same witness replayed under new source or profile fails rather than rebinding.

## Implementation acceptance R094-QUERY-13

[Evidence protocol and card register](../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A13 WHERE before result cap. SQL0 typed snapshot keys 1,2,3 with flags FALSE, TRUE, TRUE; query admitted WHERE flag LIMIT 1 releases only id 2 in ASC order. Inject provider failure on mandatory page before id 2 and record no released rows, cursor or success marker. Caller still owns its valid read transaction; only query-owned private buffers and attempt leases are retired.

## End-to-end schedule R101-Q06-3

[Implementation schedule Q06](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q06) · [Step 1](../../../../crates/samueldb-index-inverted/src/lib.contract.md#end-to-end-schedule-r101-q06-1) · [Step 2](../../../../crates/samueldb-query/src/optimizer/rules.contract.md#end-to-end-schedule-r101-q06-2). Documentary acceptance only; not executed.

Q06 role 3. Execute reference or independently qualified candidate path under identical pinned authorization, releasing approved refined rows only after ordinary complete proof. Fixture duplicate term-bearing rows remain two occurrences if qualified result mode; corruption/missing proof after partial staging returns no completed prefix. Retire own resources, keep application transaction ownership. Does not advertise full-text support in SQL0.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Record admission identity, qualified optimizer decision, ordered result occurrences, output-gate order and query-owned lease return against the actual supported profile. Compare approved inverted rewrite to authoritative same-cut reference with duplicates preserved and no SQL0 expansion. Wrong analyzer/partial candidate proof must force existing fallback or refusal; accepting a subset as complete or closing caller read pin blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Depend on the admitted query plan, transaction-owned pin, policy publication context and existing index/resource abstractions only. Execute through those bound roles in a private attempt, verify completion proof, and release bounded read envelope through its separate authorized gate; effects still belong to transaction owner. Failure retires only executor-owned buffers/leases. If typed cut/coverage/lease is unavailable, do not call concrete provider or open a new transaction to compensate.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A fully covered bounded result within original scope can be sealed and admitted once by live gate. Missing mandatory source proof or deadline before publication returns explicit failure, closes own cursor/grants and discards buffered rows; caller retains its valid transaction pin. Retry only an independently authorized same-cut plan before ordinary release or new explicit read, not returning partial Limit prefix or upgrading to latest.

## Master clause reconciliation R119 M39-152

[Pinned master clause M39-152](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2657-L2657) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m39-152). Reviewed-partial; design only, runtime NotRun.

Caller retains owned read pin throughout bounded query; executor owns only stage buffers, owned cursor/lease and final private envelope. Mandatory child terminal/coverage and live bind ownership must match before result publication. Scope drift triggers refusal and exactly owned cleanup, not another transaction acquisition or treating an empty producer buffer as proved completion.

## Release qualification relevance R122

[Named release boundaries](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later optional query execution (e.g. opted-in SQL0), distinct from first G1-V typed primary-key Get/Scan owner. SQL0 needs independent reference order/EOF/rights/cancel/complete envelope witnesses under same typed source, no implicit result stream. Failed proof refuses QuerySql0 while leaving authorized typed results unaffected; executor cannot replace baseline ownership or silently open new transaction.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume typed query plan, owner-provided transaction pin, scoped security and resource grants through already permitted dependencies, executing privately. Concrete provider implementation and gate authority remain outside executor; no raw backing-store reach-through or mutable catalog restart when candidate fails. If proof/lease unavailable close only attempt-owned work, preserve caller pin and refuse without publishing provisional rows.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Later optional SQL0 qualified execution uses authorized rows (1,FALSE),(2,TRUE),(3,TRUE) with key ascending/filter then LIMIT 1; independent evaluator yields id 2. Interrupt mandatory scan before that match and require no successful result prefix or stale cursor. Record actual typed query release order and returned query-owned grants, leaving caller's snapshot intact, without treating this fixture as G1-V release prerequisite.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-014

**Signed integer reference order.**

- **Input and exact expected result:** For separately enabled SQL0 valid query over Integer PK rows [2^60+1,−2^60−1,2^60,0], positive filter id>0 and LIMIT 1 return 2^60, not 2^60+1. Reference compare exact numeric order then filter then result cap. Baseline G1-V Scan yields typed order only and no SQL semantics
- **Scope, failure and reviewer evidence:** Provider fault or auth failure before required id releases no ordinary prefix, and wrong key comparator refuses. Record full exact output key and executor-owned cursor cleanup distinct from caller pin.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L115: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L91: Build prerequisites and handoff R108 | Review section |
| Data model | L3: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L61: Implementation handoff R085 | Review section |
| Concurrency | L37: JPAR1 exact parallel equijoin (R065) | Review section |
| Scalability | L10: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L97: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L45: Endpoint-version temporal range joins (R073) | Review section |
| Observability | L85: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L41: Commit-aligned online index cutover (R070) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D4BCB38F7E97111A9646-9E73E878F3 | 14 | requirement_group |
| REQ-D4BCB38F7E97111A9646-53D0C7ED15 | 19 | requirement_group |
| TEST-D4BCB38F7E97111A9646-2B1D6194EB | 24 | evidence_group |
| TEST-D4BCB38F7E97111A9646-0719D03BE4 | 85 | evidence_group |
| TEST-D4BCB38F7E97111A9646-12CF22F625 | 121 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L62–67, Implementation handoff R085; L66: Input OneShotSql0UIR, CoherentReadPin and BufferGrant; output complete typed result or no rows. Confirm rights/profile, scan ascending primary key, apply WHERE then projection then result limit, publish private buffer only after live fence. Release scan cursor/reservations on success and refusal; retain caller-owned transaction. Fixture: FALSE row at lower key doesn't consume LIMIT 1; failure before required completion yields no ordinary prefix. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Pull qualified operators under captured context, reauthorize at declared boundaries and release cursor, pin and spill on close.; existing IDs REQ-D4BCB38F7E97111A9646-9E73E878F3, REQ-D4BCB38F7E97111A9646-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L116–121, Dependency and authority boundary R128; L120: Consume typed query plan, owner-provided transaction pin, scoped security and resource grants through already permitted dependencies, executing privately. Concrete provider implementation and gate authority remain outside executor; no raw backing-store reach-through or mutable catalog restart when candidate fails. If proof/lease unavailable close only attempt-owned work, preserve caller pin and refuse without publishing provisional rows.; existing IDs TEST-D4BCB38F7E97111A9646-12CF22F625 | Review applicability and completeness |
| Failure/recovery | L98–103, Failure decisions R115; L102: A fully covered bounded result within original scope can be sealed and admitted once by live gate. Missing mandatory source proof or deadline before publication returns explicit failure, closes own cursor/grants and discards buffered rows; caller retains its valid transaction pin. Retry only an independently authorized same-cut plan before ordinary release or new explicit read, not returning partial Limit prefix or upgrading to latest. | Review applicability and completeness |
| Acceptance evidence | L122–127, Implementation evidence packet R131; L126: Later optional SQL0 qualified execution uses authorized rows (1,FALSE),(2,TRUE),(3,TRUE) with key ascending/filter then LIMIT 1; independent evaluator yields id 2. Interrupt mandatory scan before that match and require no successful result prefix or stale cursor. Record actual typed query release order and returned query-owned grants, leaving caller's snapshot intact, without treating this fixture as G1-V release prerequisite.; existing IDs TEST-D4BCB38F7E97111A9646-12CF22F625 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D4BCB38F7E97111A9646-9E73E878F3, REQ-D4BCB38F7E97111A9646-53D0C7ED15 and existing verification identifiers TEST-D4BCB38F7E97111A9646-12CF22F625 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Admitted physical plan and authenticated snapshot/reservation → bounded typed stream and terminal result.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [operator.contract.md](operator.contract.md) · [spill.contract.md](spill.contract.md) · [cancellation.contract.md](../cancellation.contract.md).

### Normative behaviour and paired acceptance

**REQ-D4BCB38F7E97111A9646-R153-01.** MUST reauthorize declared release boundaries and avoid reporting normal completion after cancellation

**TEST-D4BCB38F7E97111A9646-R153-01 (NotRun; verifies REQ-D4BCB38F7E97111A9646-R153-01).** NotRun: Deliver first qualified batch, cancel before next; assert no completed status, release cursor and pin on close.

**REQ-D4BCB38F7E97111A9646-R153-02.** MUST keep actual transaction outcome independent of read/response failure

**TEST-D4BCB38F7E97111A9646-R153-02 (NotRun; verifies REQ-D4BCB38F7E97111A9646-R153-02).** NotRun: Lose response after independently committed effect and close executor; assert cleanup without treating response failure as aborted commit.

### Applicability and remaining decisions

Qualified executor; not a durable transaction or original receipt authority.

**Open before D4:** Real cursor/spill release and authorization boundary tests remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Proposed input: private admitted typed executable plan, original pinned read transaction/descriptor scope, scoped read authority and child resource/cancellation context. Output is one owned complete ordered projection batch or typed refusal, not a publicly visible prefix. Reference scan supplies point/range order from the owner; this executor never sorts or silently changes a snapshot. Explicit closure of any execution-owned cursor/child leases precedes publication; borrowed caller transaction remains the caller’s responsibility.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [347-r051-query-engine-contract.md](../../../../docs/implementation/347-r051-query-engine-contract.md) · [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [pipeline.contract.md](pipeline.contract.md).

**REQ-D4BCB38F7E97111A9646-R164-01.** The executor MUST retain one pinned snapshot and discard all privately staged rows on cancellation, stage failure, incomplete coverage, failed owned cleanup or loss of authority before the final successful handoff. Zero rows is success only with qualified complete scan and closure.

**TEST-D4BCB38F7E97111A9646-R164-01 (NotRun; verifies REQ-D4BCB38F7E97111A9646-R164-01).** NotRun: Capture rows at snapshot S while S+1 later adds a row. Cancel after staging the first S row, get no batch and release owned child resources; then retry as a fresh request explicitly at S and verify only rows visible at S in the complete owned result.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 165 — Parallel owner-contract reconciliation

For Q0, apply Rev164 Transaction owner bridge precisely: executor borrows already admitted Read, holds only private attempt and scan child. Transfer is transaction-owned and consumes attempt only at the final gate. Finishing successful scan does not close the attempt; borrowed parent is never ended here.

Controlling design references: [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [pipeline.contract.md](pipeline.contract.md).

**REQ-D4BCB38F7E97111A9646-R165-01.** Executor MUST close/drain the scan child while retaining the registered output attempt through final owner transfer, and MUST leave ambiguous cleanup owned by that owner, returning no successful batch.

**TEST-D4BCB38F7E97111A9646-R165-01 (NotRun; verifies REQ-D4BCB38F7E97111A9646-R165-01).** NotRun: Close scan A then End parent before finish; no rows and release tracked once. Reverse race and finish wins: exactly one charged result. Inject ambiguous close: no output, no second close that drops accounting.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 166 — Architecture and owner boundary reconciliation

Consume only Transaction Last plus separately successful Close evidence. Move Resource-owned private CompleteRead to Finish after scan child closes, with parent attempt still retained. On denial or lost disposition do not retry a consumed result or inspect current data; maintain owner cleanup and no public prefix.

Controlling design references: [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [database.contract.md](../../../samueldb-core/src/database.contract.md) · [budget.contract.md](../../../samueldb-resource/src/budget.contract.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md).

**REQ-D4BCB38F7E97111A9646-R166-01.** Executor MUST efficiently handle empty filtered More, incomplete source, and wrong-attempt evidence without conflating them; no result or fabricated physical positions.

**TEST-D4BCB38F7E97111A9646-R166-01 (NotRun; verifies REQ-D4BCB38F7E97111A9646-R166-01).** NotRun: Filtered-away page is More then final page is Last followed by successful Close: one qualified output. Replace Last with absence or Close with failure: no batch and attempt disposed once.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V-Q0 prospective design only. Do not change selected source paths, features, graph, API authority, formats, or earlier cells. Drive Last and Close exactly once using the single Transaction attempt. Genuine zero-match complete output requires Last, positive exact drain, current scope and charged retained metadata just like nonempty output; empty More, repeated Last, missing/mismatched/repeated Drained or consumed attempt never substitutes for these. An ambiguous drain leaves private owner obligation, no output or fresh read. Owner transfer serialized once; Query has no retry route or special-case success. No direct cleanup of parent.

Controlling design references: [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [database.contract.md](../../../samueldb-core/src/database.contract.md) · [reservation.contract.md](../../../samueldb-resource/src/reservation.contract.md) · [pipeline.contract.md](pipeline.contract.md) · [isolation.contract.md](../../../../tests/integration/isolation.contract.md).

**REQ-D4BCB38F7E97111A9646-R167-01.** MUST produce complete empty output only from qualified exact completion, drain and originally charged transfer; refuse duplicative or missing evidence.

**TEST-D4BCB38F7E97111A9646-R167-01 (NotRun; verifies REQ-D4BCB38F7E97111A9646-R167-01).** Proposed NotRun: all rows rejected, owner Last + Drained transfers one complete empty result including charged metadata. Alternate schedules repeat Last, lose drain, or re-present already consumed attempt; require no extra output/refund and retain pending ownership until actual discharge.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

For selected local join use one joined attempt on caller-owned borrowed Read, not composing two public Q0 calls or independently pinning roles. Record owner-issued left exhaustive/drained and each demanded right exhaustive/drained identity, scoped to same attempt and current left occurrence. Close only owned children; finish receives complete charged batch once under original owner fence. Existing Q0 entry untouched.

Controlling design references: [102-sqlj1-join-execution-and-order.md](../../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [pipeline.contract.md](pipeline.contract.md).

**REQ-D4BCB38F7E97111A9646-R170-01.** Executor MUST withhold result if any demanded child lacks exact owner EOF or drain, recorded roles differ in scope, or original parent/policy/cancel gate cannot transfer one paid result.

**TEST-D4BCB38F7E97111A9646-R170-01 (NotRun; verifies REQ-D4BCB38F7E97111A9646-R170-01).** NotRun: Give matching data at two different snapshots with identical cut numbers but different identities. Reject before scan. At same cut close all scan children then end parent before transfer; no output, no duplicate close, parent lifecycle remains owner-controlled.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

First aggregation uses existing checked Q0 single-Read port and one private owner attempt, full exact scan and one final release, not public RowStream or a separate per-expression attempt. Q0 regular typed projection is unchanged. Scan fields are bound before opening, primary-key coverage witnessed; an initial or final grant, extent, cancellation or scope failure never becomes empty aggregate success.

Controlling design references: [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [aggregation.contract.md](aggregation.contract.md) · [pipeline.contract.md](pipeline.contract.md).

**REQ-D4BCB38F7E97111A9646-R171-01.** Executor MUST preserve one original snapshot, accept only owner exhaustion and checked scan drain, then transfer one charged complete result under existing parent/policy/attempt fence. Never end borrowed Read.

**TEST-D4BCB38F7E97111A9646-R171-01 (NotRun; verifies REQ-D4BCB38F7E97111A9646-R171-01).** NotRun: Snapshot S lacks a later inserted row. Scan S across multiple pages, ensure exact count at S. End original parent after child drains and before finish; no zero, Null or staged result, cleanup once.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Borrow one authorized immutable read; bind group/order use (group key and source PK coverage), CountRows/cardinality and exact reducer fields under one typed attempt. Reuse Q0 generic Transfer with separate CompleteGroupedAggregate. Only exact complete owner scan witness and drain precede finish, control no parent close. Distinguish GROUP0 from AGG0 identical single group values.

Controlling design references: [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [aggregation.contract.md](aggregation.contract.md).

**REQ-D4BCB38F7E97111A9646-R172-01.** Executor MUST pass one complete group result into the original live owner fence and never emit a partial group/prefix or convert a canceled/denied read into empty-group success.

**TEST-D4BCB38F7E97111A9646-R172-01 (NotRun; verifies REQ-D4BCB38F7E97111A9646-R172-01).** NotRun: Finish at original cut after complete empty scan gives zero groups. With same planned empty scan, revoke before final transfer or inject close failure: typed refusal, not zero-group success.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 186 — Proposed Q0-ORDER1 exact local ranking

Stage privately until original EOF/drain, complete projection and final Core gate. Clean up old sort keys and indices as separate obligations; retain final projection backing only if transfer is permitted. An accepted cancel or parent closure before the gate suppresses publication; a later request does not reclaim successfully moved output. Any interrupted scan or insufficient grant flows through existing refusal and release owners, not an ordinary zero-row result.

Controlling design references: [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [sort.contract.md](sort.contract.md) · [physical_plan.contract.md](../physical_plan.contract.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [reservation.contract.md](../../../samueldb-resource/src/reservation.contract.md).

**REQ-D4BCB38F7E97111A9646-R186-01.** The executor MUST NOT treat complete private permutation or apparent emptiness as authority to return rows.

**TEST-D4BCB38F7E97111A9646-R186-01 (NotRun; verifies REQ-D4BCB38F7E97111A9646-R186-01).** O-05: close the original read after sort but before final transfer; no result, no copied provider handle and exact release once.


## Revision 188 — Proposed Q0-ORDER1 bounded permutation and evidence

Materialization reads final complete permutation, copies each already admitted projected tuple once into output backing, and checks exact initialized count. Output does not retain original stage keys, ordinals or source pointer. Release staging and permutation scratch outside gate after copies finish. Failure in a final copy must discard partial output and preserve exact cleanup; no partial successful array or callback to consumer.

Controlling design references: [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [sort.contract.md](sort.contract.md) · [reservation.contract.md](../../../samueldb-resource/src/reservation.contract.md) · [accounting.contract.md](../../../samueldb-resource/src/accounting.contract.md).

**REQ-D4BCB38F7E97111A9646-R188-01.** Executor MUST materialize only projection values from complete final permutation before attempting the single owner transfer.

**TEST-D4BCB38F7E97111A9646-R188-01 (NotRun; verifies REQ-D4BCB38F7E97111A9646-R188-01).** O-23: duplicate projected labels remain duplicate; hidden ranks not returned. A failure copying final tuple prevents publication of earlier initialized tuples.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

The approved Q0-ORDER1 cell reuses this existing selected source role under the original Q0 typed local boundary plus its specific Rev186–191 obligations where applicable. No change to the earlier qualified profiles, role dependencies or ownership. Review applies to this narrow ordered cell only; actual source/graph and runtime evidence NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [sort.contract.md](sort.contract.md).

**REQ-D4BCB38F7E97111A9646-R192-01.** The selected source role MUST preserve its approved Q0-ORDER1 scope without changing independent baseline behavior.

**TEST-D4BCB38F7E97111A9646-R192-01 (NotRun; verifies REQ-D4BCB38F7E97111A9646-R192-01).** O-56: review selected source role against Doc361 and manifest; wider behavior or a hidden unapproved path fails scoped qualification, even when expected ordered rows agree.


## Revision 194 — Scoped design closure

Shared Q0-reference module selected but idle in K1: no Query scan executor or query-owned attempt. Native point handler owned by Transaction.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [validation.contract.md](../validation.contract.md) · [database.contract.md](../../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../../samueldb-model/src/model.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-D4BCB38F7E97111A9646-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-D4BCB38F7E97111A9646-R194-01 (NotRun; verifies REQ-D4BCB38F7E97111A9646-R194-01).** Valid K1 yields zero Query executor calls, exactly one private native Get.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## R216 — Owner-approved immutable local Q0 static binding

**REQ-D4BCB38F7E97111A9646-R216-01.** Implement immutable stateless Q0ReferenceExecutor as Transaction-owned Q0Evaluator; no Core direct edge or public owner authority. The trusted static adapter alone admits the original restricted scanner and can seal candidate after exhaustive physical drain. Collect all syntactic role IDs. Following actual field-use preauthorization, the fixed validate hook MUST bind the complete typed AST, parameters and exact original immutable owner layout before Transaction mark_scan_started, physical ObjectData begin_members or inventory_len. Once the owner starts the original one scanner, execute rederives only local borrowed structural state from the same immutable request/layout (neither a lookup nor a second scan), then explicitly settles own derived binding/manifest before returning private staging. Cleanup failure must reject result; Core alone transfers.

**TEST-D4BCB38F7E97111A9646-R216-01 (Pass; verifies REQ-D4BCB38F7E97111A9646-R216-01).** Observed actual q0_real_owner_exact_order_pinned_cut_and_independent_charged_attempts and actual_q0_released_value_retains_charge_after_close_and_original_read_end through registered statically linked adapter + actual owner gate. Close-first and post-drain-close/clock controls refuse without result. The latter owner gates are implemented outside Query; not a claim that Query publishes. Additional actual host q0_invalid_typed_predicate_precedes_member_resource_refusal confirms type failure precedence before the configured member-budget failure on otherwise equivalent attempts; direct provider access count was not instrumented.

The exact static evaluator design was owner approved; document-level historical statuses and unsupported optional profiles remain unchanged. No release, hosted CI or global runtime qualification follows merely from selected local build.


## Revision 218 — exact local SQL0-Q0 owner binding

**REQ-D4BCB38F7E97111A9646-R218-01.** The one fixed Q0ReferenceExecutor uses owner-lent exact metadata for inert SQL name binding only after object authorization. Parsed syntax and grant-owner checks happen before scope access; complete predicate/projection field roles are authorized before typed parameter/literal validation. The same existing native logical-plan validation and scan pipeline is reused, not a second parser/evaluator/scan or a result transfer gate. Operation-local SQL scratch is settled before the derived candidate passes to Transaction; failure disposes the unpublished nested row result. Native Q0 uses prior early structural manifest admission.

**TEST-D4BCB38F7E97111A9646-R218-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Selected Query all-target Clippy with sql0-q0 and q0-reference passed; concrete SQL host tests execute exact scalar comparisons and prior cancellation path, while wider runtime qualification NotRun.

No new package edges, Core gate, provider activation, runtime release, durable/wire format or general query compatibility is granted by this scoped safe-Rust candidate. Prior clauses and design maturity outside this exact profile remain unchanged.


## Revision 219 — owner-approved untrusted neutral SDL0 ingress

**REQ-D4BCB38F7E97111A9646-R219-01.** The same statically selected Q0ReferenceExecutor MUST check neutral preflight, resolve one expected pinned descriptor, return complete projection and syntax-deduplicated predicate roles for actual Security, and only then materialize temporary typed Statement under original attempt grant. Use existing native validate/execute and sole Core final gate; explicitly release all charged scratch and dispose candidate if settlement fails. No alternate executor, provider, snapshot, authority source or manual cancellation release.

**TEST-D4BCB38F7E97111A9646-R219-01 (Pass; verifies REQ-D4BCB38F7E97111A9646-R219-01, selected local scope only).** Actual host SDL local numeric/parameter/cut tests, atomic private refusal and all four cancellation schedules passed. Query SDL and SQL-only tests/Clippy passed. No durable/remote or broader SDL capability qualified.

No broader design maturity, hosted CI, durable/remote execution or source publication follows from this scoped evidence.


## Revision 219 — typed AGG0 approved owner interface

**REQ-D4BCB38F7E97111A9646-R219-AGG-01.** Agg0ReferenceExecutor implements the approved Q0AggregateEvaluator static role, not a new Core/provider path. It consumes the aggregate-specific narrow scanner, unique authorized operand inventory and exact lineage comparison marker. It derives typed bindings from the pinned owner layout before any member access, executes one scan and stages charged CompleteAggregate while Transaction performs actual EOF/drain/clock and original seal. Output validation checks exact synthetic width/type/position and nested lineage; checked disposal precedes ticket settlement. Ordinary Q0 evaluator and its SQL0 adaptation are unchanged.

**TEST-D4BCB38F7E97111A9646-R219-AGG-01 (NotRun; verifies REQ-D4BCB38F7E97111A9646-R219-AGG-01).** Actual native aggregate host with page limit one, denial before scan, original cancellation before/during/after drain, snapshot isolation and exact custody. No standalone Query test can qualify those owner gates.

This is the narrow approved typed local global aggregate cell. Broader GROUP0, parallel, spill, SQL/SDL aggregate, durable and hosted evidence remain separate.


## Revision 220 — exact GROUP0 narrow typed owner handoff

**REQ-D4BCB38F7E97111A9646-R220-01.** Group0ReferenceExecutor implements Q0GroupedEvaluator with separately owned Group0Prepared. The typed grouped table is measured and charged before Transaction opens source, on already-authorized original lineage. The prepared value is consumed once or checked-disposed if source-open refuses. Execute reads one narrow grouped scanner (key and authorized operand roles, never physical count), settles lending rows before checkpoints, stages a disjoint CompleteGroupedAggregate. Only original Transaction proves scan exhaustion/drain and current clock and only original Core gate transfers. Output verification confirms full ordered synthetic schema, strictly ascending keys with Null last, exact count/SUM domains and every nested charge lineage; checked disposal outside gate.

**TEST-D4BCB38F7E97111A9646-R220-01 (NotRun; verifies REQ-D4BCB38F7E97111A9646-R220-01; scoped).** Actual grouped host original cut, capacity failures without a prefix, denial before scan, empty qualified result vs cancellation before/after drain, and final one-shot release/custody must pass. Query kernel evidence alone is not owner qualification.

Broader grouped SQL/SDL, window, sorting, spill, remote/durable, parallel and hosted CI/release remain separately gated.


## Revision 220 — selected Q0-ORDER1 fixed measured permutation implementation

**REQ-D4BCB38F7E97111A9646-R220-02.** Order1ReferenceExecutor MUST keep the original static Transaction-registered read route; validate actual Integer ranking field and existing native predicate/projection after complete owner admission. Reserve measured fixed stage and separate index and output entitlements before begin_members; collect one owner stream, explicitly settle every lending row, then return opaque private OrderStage. Only original Transaction after exact EOF and confirmed drain invokes materialize with check-only current scope; no new source or transfer. Explicit cleanup on every refusal and only full projection-only charged output can reach original Core gate.

**TEST-D4BCB38F7E97111A9646-R220-02 (Pass; verifies REQ-D4BCB38F7E97111A9646-R220-02, selected Query scope only).** Selected compile and all-target Clippy passed with existing Transaction prepare_stage/stage/materialize trait. Four private exact sort fixtures passed; actual scan, drain, live cancel and final transfer remain separately observed via host.

No wider ordering capability, durable/remote provider, hosted CI or repository publication follows from this evidence. Prior broad historical maturity/runtime status unchanged.


## Revision 221 — exact local SQL-J1 owner integration

**REQ-D4BCB38F7E97111A9646-R221-JOIN-01.** SqlJ1ReferenceExecutor implements exact Q0JoinEvaluator. It checks complete syntax/ledger/input extent before metadata, maps explicitly selected two pinned descriptors to disjoint role inventories; Security preauthorizes both roles and every equality/residual/WHERE/projection use before typed validation and any scan. Query consumes original owner narrow join scanner and its exact right EOF/drain ordinal before LEFT extension. A disjoint typed CompleteJoin is verified for synthetic role-aware labels/domain and nested exact lineage; result path uses original one-attempt Core gate and checked disposal outside it. No data-row streaming or caller callback.

**TEST-D4BCB38F7E97111A9646-R221-JOIN-01 (Pass; verifies REQ-D4BCB38F7E97111A9646-R221-JOIN-01; local scope).** Actual registered host verifies reversed equality orientation, same-object two aliases, INNER/LEFT and ON vs WHERE, empty-left both-role authority, old-cut right replay and cancellation/no-prefix after scan/drain. Query-local unit evidence is not proof of those owner gates.

Actual selected host actual_sqlj1_lj1_to_lj6_exact_order_null_extension_and_same_cut, actual_sqlj1_self_join_different_roles_and_replay_refusal, actual_sqlj1_cancellation_keeps_one_original_transfer_and_restores_backing, actual_sqlj1_role_denials_even_empty_left_and_broader_refusal pass. Native synthetic embedded same-cut self-join passes. No broader durable, ORDER/LIMIT or hosted qualifier.

Broader SQL-J1 ORDER/LIMIT, cross model, remote/durable, optimizer, partial outputs and hosted publication/CI remain separately gated.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-D4BCB38F7E97111A9646-R221-01.** K1ReferenceExecutor implements separate static K1Evaluator with inert expected ID, independent preflight and owner-issued opaque handle/descriptor typed key binding only. Transaction owns original pinned descriptor lookup, native point and drain; Core owns sole charged result delivery. Query executes zero Q0 scanners or intermediate native Get. Existing projection/aggregate/order executors remain exactly independent.

**TEST-D4BCB38F7E97111A9646-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


## Rev236 — exact selected fixture source

**REQ-D4BCB38F7E97111A9646-R236-01.** In selected fixture builds actual live Q0 preflight, resolve, validate and execute paths independently refuse. Existing normal Q0 behavior and shared source set retained. Existing actual provider, authorization and release scopes held independently.

**TEST-D4BCB38F7E97111A9646-R236-01 (NotRun in design; verifies REQ-D4BCB38F7E97111A9646-R236-01).** Selected local graph and complete positive/negative fixture controls with native work/resource evidence separately recorded; no hosted or live runtime qualification.
