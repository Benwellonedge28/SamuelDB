---
document_id: "SDB-DOC-2D875ADF7C50A4930385"
title: "Rust contract: crates/samueldb-query/src/cancellation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 217
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/cancellation.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/cancellation.contract.md"
implementation_path: "crates/samueldb-query/src/cancellation.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2D875ADF7C50A4930385-813FFB0E44","REQ-2D875ADF7C50A4930385-6D2BA34116","REQ-2D875ADF7C50A4930385-R153-01","REQ-2D875ADF7C50A4930385-R153-02","REQ-2D875ADF7C50A4930385-R164-01","REQ-2D875ADF7C50A4930385-R165-01","REQ-2D875ADF7C50A4930385-R167-01","REQ-2D875ADF7C50A4930385-R187-01","REQ-2D875ADF7C50A4930385-R192-01","REQ-2D875ADF7C50A4930385-R194-01","REQ-2D875ADF7C50A4930385-R216-01","REQ-2D875ADF7C50A4930385-R217-01"]
test_ids: ["TEST-2D875ADF7C50A4930385-A2E94225D0","TEST-2D875ADF7C50A4930385-82B97136A0","TEST-2D875ADF7C50A4930385-D4C24235AF","TEST-2D875ADF7C50A4930385-R153-01","TEST-2D875ADF7C50A4930385-R153-02","TEST-2D875ADF7C50A4930385-R164-01","TEST-2D875ADF7C50A4930385-R165-01","TEST-2D875ADF7C50A4930385-R167-01","TEST-2D875ADF7C50A4930385-R187-01","TEST-2D875ADF7C50A4930385-R192-01","TEST-2D875ADF7C50A4930385-R194-01","TEST-2D875ADF7C50A4930385-R216-01","TEST-2D875ADF7C50A4930385-R217-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "0028e9381fa2e879870f330306c34a28f085e956bef1e6c007fdbbe118c50c7e"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0e4444ba3c32dc9c7e886bb6d1718ae1c9d1b3383ad58e2c744634f954adb046"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-2D875ADF7C50A4930385-813FFB0E44","REQ-2D875ADF7C50A4930385-6D2BA34116"],"dependency":["TEST-2D875ADF7C50A4930385-D4C24235AF"],"verification":["TEST-2D875ADF7C50A4930385-D4C24235AF"]}}
paired_requirement_tests: [{"requirement":"REQ-2D875ADF7C50A4930385-R153-01","test":"TEST-2D875ADF7C50A4930385-R153-01","status":"NotRun"},{"requirement":"REQ-2D875ADF7C50A4930385-R153-02","test":"TEST-2D875ADF7C50A4930385-R153-02","status":"NotRun"},{"requirement":"REQ-2D875ADF7C50A4930385-R164-01","test":"TEST-2D875ADF7C50A4930385-R164-01","status":"NotRun"},{"requirement":"REQ-2D875ADF7C50A4930385-R165-01","test":"TEST-2D875ADF7C50A4930385-R165-01","status":"NotRun"},{"requirement":"REQ-2D875ADF7C50A4930385-R167-01","test":"TEST-2D875ADF7C50A4930385-R167-01","status":"NotRun"},{"requirement":"REQ-2D875ADF7C50A4930385-R187-01","test":"TEST-2D875ADF7C50A4930385-R187-01","status":"NotRun"},{"requirement":"REQ-2D875ADF7C50A4930385-R192-01","test":"TEST-2D875ADF7C50A4930385-R192-01","status":"NotRun"},{"requirement":"REQ-2D875ADF7C50A4930385-R194-01","test":"TEST-2D875ADF7C50A4930385-R194-01","status":"NotRun"},{"requirement":"REQ-2D875ADF7C50A4930385-R216-01","test":"TEST-2D875ADF7C50A4930385-R216-01","status":"Pass"},{"requirement":"REQ-2D875ADF7C50A4930385-R217-01","test":"TEST-2D875ADF7C50A4930385-R217-01","status":"Pass"}]
approved_design_scopes: ["Q0-ORDER1: D4 scoped; runtime NotRun"]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r216_evidence: {"scope":"explicit local q0-reference selected source","status":"Pass","broader_maturity":"unchanged"}
---

# Rust contract: crates/samueldb-query/src/cancellation.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/cancellation.rs` · **Owner:** [query authority](../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../docs/implementation/features/F17.md), [F59](../../../docs/implementation/features/F59.md), [F62](../../../docs/implementation/features/F62.md), [F66](../../../docs/implementation/features/F66.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped active handle and deadline/policy epoch → ordered cancellation or valid terminal state

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Stop admission or owned work, release resources and preserve durable outcomes

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Cancellation may remain incomplete or draining until the generation is quiescent. An unknown effect outcome comes from the original effect authority, not this query task.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Lost response after commit is not reported as abort
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Structured cancellation of private query workers (R063)

Query owner compares scope/generation and switches admission/publication to draining under one short state transition. Signal workers cooperatively, then join or observe quiescence outside the authority lock. Old results cannot enter successor generations, but cleanup remains accepted for exact grant ownership. Noninterruptible I/O at deadline gives incomplete/pending, no force-kill/drop-as-success and no early refund of buffer/pin. Cancellation classifies only query/task work. It does not manufacture aborted transaction evidence when terminal may exist.

## Generation-bound cancellation and effect resolution (R075)

Route cooperative stop only to the matching engine-owned request generation. Compare generation at worker drain and output release; cancellation cannot retract already admitted frames. Late/duplicate signals neither allocate a second stop nor refund holds before physical resource release.

## Exact observations and bounded native execution (R082)

Distinguish cancellation acceptance from proof of quiescence, and order both against the exact generation's output admission. Stop new child scheduling once draining, accept matching child cleanup under the old generation, and finish cleanup outside the publication lock. Fixture: cancel after the first explicitly streaming frame cannot retract it, and a duplicate old-generation request cannot stop a successor or release its reservations.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ScopedStopRequest and ActiveAttemptGeneration; output matched drain transition or stale/no-effect result. Compare identity under owner transition, prohibit new publication when cancel wins, signal children once, and observe lease return outside authority lock. No early cleanup claim for blocked I/O. Fixture: duplicate STOP for g1 is idempotent; late g1 STOP after g2 started cannot stop or clear g2.

## Paired interface R091 · J09

[Integration rule J09](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j09) · [Counterpart](../../../crates/samueldb-query/src/execution/operator.contract.md).

J09 producer for execution/operator. Compare request scope/generation, then transition to drain once and signal via cooperative owner; report completion only after worker/resource quiescence and never reclassify a decided transaction. Fixture: stop for retired generation is stale and cannot signal or clear successor's publication lease.

## Implementation acceptance R095-QUERY-19

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B19 wrong-generation stop. Admit owner generation g2 with private blocked reader; replay valid g1 cancellation after g1 completed. Old signal is stale, no g2 mutation. In control send correct g2 stop, drain cooperation and hold bytes/pin while I/O noninterruptible; report incomplete until proof. Record owner transition and actual release separately, never reinterpret eventual transaction evidence as abort.

## End-to-end schedule R098-Q03-3

[Implementation schedule Q03](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q03) · [Step 1](../../../crates/samueldb-query/src/execution/spill.contract.md#end-to-end-schedule-r098-q03-1) · [Step 2](../../../crates/samueldb-query/src/execution/sort.contract.md#end-to-end-schedule-r098-q03-2). Documentary acceptance only; not executed.

Q03/3 gate ordering. Run deterministic cancel-before-release after sort staging: no published page/cursor and release only after worker/custody confirms cleanup. Reverse ordering under authorized gate: exactly one admitted result may arrive and cancellation cannot retract it. Evidence separates attempt generation, sealed output gate and disposed-not-pending scratch without reporting a stopped durable transaction.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Capture ordered attempt generation, owned stop reservation, private release event and independently measured resource returns for cancel-first versus release-first fixture. Reference event schedule permits no ordinary cursor/result in first and no recall of admitted bytes in second. Late stop affecting successor, forced refund while I/O still held, or cancellation inventing abort proof blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Receive explicit scoped stop, owner-generation identity and existing resource/transaction outcome evidence; cancellation owner transitions private attempt to drain, signals cooperative children and reports returned ownership separately from publication status. Uncertain or mismatched generation stops delivery/refund for that attempt, never kills successor work, publishes partial output or invents durable transaction abort. Keep transport implementation outside module.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Matching current attempt cancellation transitions admission to drain and cooperatively signals exact owned children; report cleanup only after leases return. Stale/successor mismatch or cancel following authorized release must not claw back prior admitted output or force-abort committed write. Retry same-generation cleanup/authorized observation only while ownership valid; no duplicate stop allocations or premature release during blocked I/O.

## Master clause reconciliation R117 M39-153

[Pinned master clause M39-153](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2658-L2658) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m39-153). Reviewed-partial; design only, runtime NotRun.

Make the final owner/generation check occur in the same decision lane that admits the stop request, not at capture of a reusable handle. A delayed stop for an already replaced task can consume no resource grant in the successor and cannot perform cleanup by public job label. Cleanup after obsolete completion remains permitted only for the exact lease owner; visibility of already admitted data and durable decisions is unaffected.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

The shared scoped cancellation discipline is relevant to G1-V typed operations, with LV5 proving effects before vs after volatile root publication and actual lease return; this query cancellation module is needed only for separately enabled query executor profiles. Require generation/fence tests before offering query cancellation. Until qualified retain correct baseline typed cancellation only; no forced refund, invented durable abort or recalled read envelope.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Receive scoped attempt ownership and actual returned-resource evidence through allowed resource/transaction contracts; use injected cooperative controls rather than direct host scheduler or higher runtime dependency. Transaction owner remains sole issuer of durable decisions and publication owner owns gated data release. Mismatch/held I/O returns stale/refused or pending cleanup, not fabricated abort or forced refund.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Execute the optional protected-sort cancellation fixture twice with deterministic owner barriers: cancel before authorized release yields no ordinary row/cursor; release before cancel admits exactly original bounded envelope and no recall claim. Independent event-order model checks scoped generation, one stop and actual retained custody release. Capture charge ledger and stale stop against successor as no effect, no invented durable abort.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L103: literal candidate | Review context |
| Determinism | L61: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L75: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R125 | Review section |
| Observability | L63: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-2D875ADF7C50A4930385-813FFB0E44 | 12 | requirement_group |
| REQ-2D875ADF7C50A4930385-6D2BA34116 | 17 | requirement_group |
| TEST-2D875ADF7C50A4930385-A2E94225D0 | 22 | evidence_group |
| TEST-2D875ADF7C50A4930385-82B97136A0 | 63 | evidence_group |
| TEST-2D875ADF7C50A4930385-D4C24235AF | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R086; L44: Input ScopedStopRequest and ActiveAttemptGeneration; output matched drain transition or stale/no-effect result. Compare identity under owner transition, prohibit new publication when cancel wins, signal children once, and observe lease return outside authority lock. No early cleanup claim for blocked I/O. Fixture: duplicate STOP for g1 is idempotent; late g1 STOP after g2 started cannot stop or clear g2. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Stop admission or owned work, release resources and preserve durable outcomes; existing IDs REQ-2D875ADF7C50A4930385-813FFB0E44, REQ-2D875ADF7C50A4930385-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R129; L98: Receive scoped attempt ownership and actual returned-resource evidence through allowed resource/transaction contracts; use injected cooperative controls rather than direct host scheduler or higher runtime dependency. Transaction owner remains sole issuer of durable decisions and publication owner owns gated data release. Mismatch/held I/O returns stale/refused or pending cleanup, not fabricated abort or forced refund.; existing IDs TEST-2D875ADF7C50A4930385-D4C24235AF | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R114; L80: Matching current attempt cancellation transitions admission to drain and cooperatively signals exact owned children; report cleanup only after leases return. Stale/successor mismatch or cancel following authorized release must not claw back prior admitted output or force-abort committed write. Retry same-generation cleanup/authorized observation only while ownership valid; no duplicate stop allocations or premature release during blocked I/O. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R133; L104: Execute the optional protected-sort cancellation fixture twice with deterministic owner barriers: cancel before authorized release yields no ordinary row/cursor; release before cancel admits exactly original bounded envelope and no recall claim. Independent event-order model checks scoped generation, one stop and actual retained custody release. Capture charge ledger and stale stop against successor as no effect, no invented durable abort.; existing IDs TEST-2D875ADF7C50A4930385-D4C24235AF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-2D875ADF7C50A4930385-813FFB0E44, REQ-2D875ADF7C50A4930385-6D2BA34116 and existing verification identifiers TEST-2D875ADF7C50A4930385-D4C24235AF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Active scoped handle plus deadline or epoch → cancellation/draining or valid terminal disposition.

Controlling and related design paths: [query.md](../../../docs/implementation/crates/query.md) · [executor.contract.md](execution/executor.contract.md) · [pipeline.contract.md](execution/pipeline.contract.md).

### Normative behaviour and paired acceptance

**REQ-2D875ADF7C50A4930385-R153-01.** MUST stop admission after cancellation without declaring quiescence while owned tasks remain

**TEST-2D875ADF7C50A4930385-R153-01 (NotRun; verifies REQ-2D875ADF7C50A4930385-R153-01).** NotRun: Cancel after one operator starts and delay its completion; observe Draining, no second admission, then terminal cleanup after task joins.

**REQ-2D875ADF7C50A4930385-R153-02.** MUST preserve authoritative durable outcome independently from query cancellation

**TEST-2D875ADF7C50A4930385-R153-02 (NotRun; verifies REQ-2D875ADF7C50A4930385-R153-02).** NotRun: Commit a separately qualified mutation then cancel its response; verify original operation outcome remains resolvable with original identity, not reclassified as abort.

### Applicability and remaining decisions

Query work cancellation, not transaction authority or transport receipt.

**Open before D4:** Join and cleanup evidence for actual task ownership remains unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Applies only to the selected first G1-V Rust typed one-relation read candidate; no other language/optimizer, format, graph or execution-path semantics are activated.

Controlling design references: [347-r051-query-engine-contract.md](../../../docs/implementation/347-r051-query-engine-contract.md).

**REQ-2D875ADF7C50A4930385-R164-01.** Cancellation MUST stop new reads or output transfer and release only owned drained resources. No partial buffer becomes an ordinary complete result; publication needs the associated snapshot/completion proof and actual result charge on the same admitted operation.

**TEST-2D875ADF7C50A4930385-R164-01 (NotRun; verifies REQ-2D875ADF7C50A4930385-R164-01).** NotRun: Cancel a synthetic scan after first buffered row but before qualifying final EOF and transfer; neither complete output nor cursor appears, and owned charges drain exactly once.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 165 — Parallel owner-contract reconciliation

Stage cancellation and parent End race with the transaction-owned publication boundary. Use first explicit owner disposition, not wall-clock inference or Query-owned privilege. Terminal successful transfer is not later revoked retroactively; pending/ambiguous drain is not success.

Controlling design references: [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [executor.contract.md](execution/executor.contract.md).

**REQ-2D875ADF7C50A4930385-R165-01.** Cancellation MUST preserve exactly one decision at the owner gate and avoid canceling or closing the borrowed Read as a side effect of Q0 failure.

**TEST-2D875ADF7C50A4930385-R165-01 (NotRun; verifies REQ-2D875ADF7C50A4930385-R165-01).** NotRun: Cancel exactly after owner closes scan and before result transfer: no result and borrowed Read untouched. Inject cancel after successful transfer: one original result and no second disposition.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V-Q0 prospective design only. Do not change selected source paths, features, graph, API authority, formats, or earlier cells. Use observable owner ordering, not thread timing: before accepted transfer cancellation refuses disclosure and leaves only actual outstanding cleanup charged; after transfer cancellation cannot retract delivery or reclaim receiver custody. Caller abandonment after accepted move is recipient-side disposal; do not claim successful API delivery merely because the move committed. The observer may report the transfer/cleanup sequence separately. No caller mutable End invoked through a live borrowed handle; use supported owner-scope invalidation or lifecycle ordering.

Controlling design references: [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [resource_isolation.contract.md](../../../tests/integration/resource_isolation.contract.md).

**REQ-2D875ADF7C50A4930385-R167-01.** MUST never refund the same ticket from both cancellation and receiver disposal; transfer and caller observation remain separate.

**TEST-2D875ADF7C50A4930385-R167-01 (NotRun; verifies REQ-2D875ADF7C50A4930385-R167-01).** Proposed NotRun: pause an admitted observer after move but before receiver delivery; cancel then dispose destination. One transfer event, zero fabricated API success if dropped, one recipient refund, no source refund and no re-read.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 187 — Proposed Q0-ORDER1 owner handoff and resource isolation

Apply prior Q0 owner-ordered terminal fence to the proposed sort. Between funded batches observe accepted cancellation at the supported owner boundary; no new work after the next admitted checkpoint, and no new output after cancel wins final gate. An in-flight bounded action must relinquish any private result and drain. A cancel request alone is not a linearized owner decision. On transfer-first only recipient disposal refunds output; never close the borrowed Read automatically.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [sort.contract.md](execution/sort.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-2D875ADF7C50A4930385-R187-01.** Order attempt cancellation MUST honor owner ordering, complete cleanup and preserve the parent Read.

**TEST-2D875ADF7C50A4930385-R187-01 (NotRun; verifies REQ-2D875ADF7C50A4930385-R187-01).** O-15: cancel after private materialization but before gate, then independent control cancel after gate; first no returned rows, second one move with receiver release only.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

The approved Q0-ORDER1 cell reuses this existing selected source role under the original Q0 typed local boundary plus its specific Rev186–191 obligations where applicable. No change to the earlier qualified profiles, role dependencies or ownership. Review applies to this narrow ordered cell only; actual source/graph and runtime evidence NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [sort.contract.md](execution/sort.contract.md).

**REQ-2D875ADF7C50A4930385-R192-01.** The selected source role MUST preserve its approved Q0-ORDER1 scope without changing independent baseline behavior.

**TEST-2D875ADF7C50A4930385-R192-01 (NotRun; verifies REQ-2D875ADF7C50A4930385-R192-01).** O-56: review selected source role against Doc361 and manifest; wider behavior or a hidden unapproved path fails scoped qualification, even when expected ordered rows agree.


## Revision 194 — Scoped design closure

Poll parse/bind private work; no known-canceled dispatch; after point submission sole Core native gate orders cancel/fence and transfer. Query cleanup cannot revoke moved result.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [validation.contract.md](validation.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-2D875ADF7C50A4930385-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-2D875ADF7C50A4930385-R194-01 (NotRun; verifies REQ-2D875ADF7C50A4930385-R194-01).** Cancel pre-dispatch: zero point calls; cancel-before-owner transfer: no ordinary result; transfer first remains owned.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## R216 — Owner-approved immutable local Q0 static binding

**REQ-2D875ADF7C50A4930385-R216-01.** On scalar/row/evaluation/resource/owner cancellation refusal, explicitly dispose only Query private staged rows by canonical Transaction nested cleanup. No caller Read End, independent provider close, refund of unproved source drain or partial result; preserve error when cleanup succeeds, fail if cleanup unavailable. Owner determines actual race ordering.

**TEST-2D875ADF7C50A4930385-R216-01 (Pass; verifies REQ-2D875ADF7C50A4930385-R216-01).** cancellation::tests::cancel_private_rows_discards_nested_actual_tickets passed with two charged nested Text rows, retained metadata/row envelope release and original Cancelled error, zero held resources after grant release. Actual live before/after move races remain separate.

The exact static evaluator design was owner approved; document-level historical statuses and unsupported optional profiles remain unchanged. No release, hosted CI or global runtime qualification follows merely from selected local build.

## Revision 217 — approved exact independent Q0 cancellation

**REQ-2D875ADF7C50A4930385-R217-01.** Query MUST retain private result disposal only; the pre-registered move-only execution ticket and independent cancellation-only handle belong exclusively to Core. A cancellation wins only at the exact original attempt gate. Query polls the statically bound Transaction scanner at cooperative checkpoints and explicitly disposes its original nested private projection/row backing upon refusal. Never reinterpret a cancel as parent Read close, source drain proof, durable abort or recipient recall; no additional Query API or dependency.

**TEST-2D875ADF7C50A4930385-R217-01 (Pass; verifies REQ-2D875ADF7C50A4930385-R217-01, selected synthetic scope only).** Actual Query unit owner_checkpoint_refusal_discards_detached_projection and actual host actual_q0_cancel_during_native_member_scan_drains_and_preserves_parent: first private nonterminal page consumed and settled while exact physical inventory remains open, cancel wins, no result, exact held restoration, same Read successor [42,43]. Actual actual_q0_transfer_wins_before_late_cancel_preserves_recipient_custody verifies no recall or cancellation-side result refund. No claim of preemptive interruption within a physical copy/provider operation or hosted qualification.
