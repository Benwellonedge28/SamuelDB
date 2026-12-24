---
document_id: "SDB-DOC-D8020F8B8AAEA0492A10"
title: "Rust contract: tests/integration/transaction_atomicity.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 214
status: "draft"
implementation_status: "not-started"
component: "tests/integration/transaction_atomicity.rs"
contract_level: 5
design_path: "tests/integration/transaction_atomicity.contract.md"
implementation_path: "tests/integration/transaction_atomicity.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D8020F8B8AAEA0492A10-813FFB0E44","REQ-D8020F8B8AAEA0492A10-6D2BA34116","REQ-D8020F8B8AAEA0492A10-R150-01","REQ-D8020F8B8AAEA0492A10-R150-02","REQ-D8020F8B8AAEA0492A10-R158-01","REQ-D8020F8B8AAEA0492A10-R160-01","REQ-D8020F8B8AAEA0492A10-R193-01","REQ-D8020F8B8AAEA0492A10-R194-01","REQ-D8020F8B8AAEA0492A10-R195-01","REQ-D8020F8B8AAEA0492A10-R214-01","REQ-D8020F8B8AAEA0492A10-R214-02","REQ-D8020F8B8AAEA0492A10-R214-03"]
test_ids: ["TEST-D8020F8B8AAEA0492A10-A2E94225D0","TEST-D8020F8B8AAEA0492A10-B707C7B799","TEST-D8020F8B8AAEA0492A10-R150-01","TEST-D8020F8B8AAEA0492A10-R150-02","TEST-D8020F8B8AAEA0492A10-R158-01","TEST-D8020F8B8AAEA0492A10-R160-01","TEST-D8020F8B8AAEA0492A10-R193-01","TEST-D8020F8B8AAEA0492A10-R194-01","TEST-D8020F8B8AAEA0492A10-R195-01","TEST-D8020F8B8AAEA0492A10-R214-01","TEST-D8020F8B8AAEA0492A10-R214-02","TEST-D8020F8B8AAEA0492A10-R214-03"]
referenced_requirement_ids: ["F11","F12","F13","F15","P099"]
prior_document_sha256: "1a6143bd6bfcdd7fd6602188eeab2d2eb537ef038303f150aba7166e5b416dfa"
source_revision: "Rev145"
coverage_status: "R214 actual native G1-V LV5 named integration race and stale/foreign control Pass; wider profiles NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1c5ddb7bff73246cea48fa2887ac13a6c6274689bfe8d6a50e1c7f719d1b8b06"
paired_requirement_tests: [{"requirement":"REQ-D8020F8B8AAEA0492A10-R150-01","test":"TEST-D8020F8B8AAEA0492A10-R150-01","status":"NotRun"},{"requirement":"REQ-D8020F8B8AAEA0492A10-R150-02","test":"TEST-D8020F8B8AAEA0492A10-R150-02","status":"NotRun"},{"requirement":"REQ-D8020F8B8AAEA0492A10-R158-01","test":"TEST-D8020F8B8AAEA0492A10-R158-01","status":"NotRun"},{"requirement":"REQ-D8020F8B8AAEA0492A10-R160-01","test":"TEST-D8020F8B8AAEA0492A10-R160-01","status":"NotRun"},{"requirement":"REQ-D8020F8B8AAEA0492A10-R193-01","test":"TEST-D8020F8B8AAEA0492A10-R193-01","status":"NotRun"},{"requirement":"REQ-D8020F8B8AAEA0492A10-R194-01","test":"TEST-D8020F8B8AAEA0492A10-R194-01","status":"NotRun"},{"requirement":"REQ-D8020F8B8AAEA0492A10-R195-01","test":"TEST-D8020F8B8AAEA0492A10-R195-01","status":"NotRun"},{"requirement":"REQ-D8020F8B8AAEA0492A10-R214-01","test":"TEST-D8020F8B8AAEA0492A10-R214-01","status":"Pass"},{"requirement":"REQ-D8020F8B8AAEA0492A10-R214-02","test":"TEST-D8020F8B8AAEA0492A10-R214-02","status":"Pass"},{"requirement":"REQ-D8020F8B8AAEA0492A10-R214-03","test":"TEST-D8020F8B8AAEA0492A10-R214-03","status":"Pass"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified selected transaction and durable outbox/visibility profile."}
r194_review: {"disposition":"D4 scoped documentary handoff for inherited G1-V volatile publication verification only; runtime NotRun","remaining_gate":"Broader roles remain outside this scoped D4: Durable terminal receipts, outbox/participant coordination and broader savepoint contracts. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute."}
approved_design_scopes: ["G1-V volatile publication verification: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/integration/transaction_atomicity.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/integration/transaction_atomicity.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F11](../../docs/implementation/features/F11.md), [F12](../../docs/implementation/features/F12.md), [F13](../../docs/implementation/features/F13.md), [F15](../../docs/implementation/features/F15.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Commit rollback/savepoint and multieffect fixture: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** All staged records+intents visible after one durable decision or no effect; child rollback doesn't publish.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V commit fixtures (R060)

Drive actual typed embedded public API through synthetic approved scope. Stage a valid K then malformed M; before commit old reader sees neither; after publication new reader sees only K, and original reader stays pinned. Create metadata alone then write separately; attempt DDL plus data in one stage must refuse. Run insert/delete of absent K in one transaction and require empty-effective-batch prepublication refusal; the writer is consumed, frontier unchanged, fresh writer can begin. Contrast byte-identical full Put: under G1-V it is one admitted write, not automatic no-op. Explicitly test cancellation on both sides of root switch; only latter returns known CommittedVolatile. No receipt or call to WAL in any case.

## Independent integration oracles (R082)

For a qualified transaction profile, stage parent writes A=1 and B=1, roll back child A=2, then vary publication fault side. Independent reader at each admitted cut sees neither write or both, never A=2. Volatile outcome requires no durable-receipt claim.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M42-001](../../docs/implementation/414-r083-master-clause-contract-audit.md#m42-001), [M50-005](../../docs/implementation/414-r083-master-clause-contract-audit.md#m50-005).

Publish two effects under one decision, losing the response only after the allowed terminal milestone. Side-by-side profiles separate volatile publication from recoverable decision: the volatile result must not contain a durable receipt, while a qualified durable resolver returns original terminal identity under current scope. Use reader observations and receipt observations independently.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M32-001](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m32-001), [M32-002](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m32-002), [M32-003](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m32-003).

For an admitted profile enumerate transaction transitions as a finite labelled sequence with predicates for staged state, decision, applied visibility and response release. Check every bounded prefix: applied write implies an admitted preceding decision; a definitive abort and a commit never both exist for one identity. Remove the terminal-publication guard in the independent model and require finding a counterexample. Unknown/unexpanded state is Incomplete, not tested runtime readiness.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

At fresh G1-V frontier 1, stage Put K then a separately malformed stage M. Hold before root swap and require committed visibility of neither; after explicit successful publication only K at frontier 2. In separate run cancel before switch and prove zero frontier/receipt advance, then cancel after switch and require CommittedVolatile. Emit reader and caller observations separately.

## Paired interface R089 · V02

[Integration rule V02](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v02) · [Counterpart](../../crates/samueldb-testkit/src/transactions.contract.md).

V02 public outcome half paired with testkit/transactions: cancel before switch yields old pair and no new frontier; cancel after switch yields CommittedVolatile and exact pair (1,2), with neither A-only nor B-only visible. Preserve old pinned observer in both runs. Emit before/after reads, terminal surface and zero durable receipts; successful latest observation does not establish durable recovery.

## Implementation acceptance R094-TESTS-08

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A08 condition: same G1-V write bundle A=3 and B=4 tested on two copies at frontier 1. Interrupt first before root switch, second after switch before consumer receives result. Old/new exact pair is target oracle; post-switch CommittedVolatile remains known on local result path. Clean only owned candidate state with no WAL effect, zero retained staging after drain. Emit frontier, ordered visibility observations and typed response independently.

## End-to-end schedule R101-V08-3

[Implementation schedule V08](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v08) · [Step 1](../../crates/samueldb-testkit/src/fixtures.contract.md#end-to-end-schedule-r101-v08-1) · [Step 2](../../tests/integration/subscription_restart.contract.md#end-to-end-schedule-r101-v08-2). Documentary acceptance only; not executed.

V08 independent observable: underlying transaction authorized exact row changes count one independent of Q's two allowed delivery attempts; only fresh complete ACK advances checkpoint once. Refused extent or stale ACK never implies cancellation/abort of original committed data. Report authoritative row outcome, source receipt and subscriber progress independently; release only scoped staging and never claim exactly-once transport. NotRun.

## G1-V first-build evidence R102

[First-build evidence gate](../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

At common prepared root R stage K1 and K2 under single G1-V writer, then assert no ordinary reader observes one without the other across named pre/post switch gates. Independently inject undergrant and cancel-before controls and compare complete old root, no frontier change and accounted cleanup; after authoritative root swap require known CommittedVolatile with exactly one frontier increment. Store raw fixture/reference and observed proof separately, status NotRun until implementation.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Wire owner samueldb-transaction/src/commit.rs and samueldb-storage-memory/src/store.rs under explicit admitted G1-V and the mapped LV preparation fixtures before running matched hooks. Sequence private ownership, final fence, coherent swap, then independent old/new reads and caller status. Release reviewer consumes one-switch/zero-WAL evidence; missing swap/cleanup observer blocks this case, not permission for harness-origin result mutation.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R101-V08-3: source transaction publishes once, while qualified STREAM2 may redeliver stable batch after lost ACK; reached duplicate underlying effect or cursor progress from stale ACK is Fail. Missing authoritative source decision or checkpoint witness is Incomplete. Preserve source receipt and immutable extent identity, close obsolete session only; rerun isolated exact source and subscriber checkpoint, never replay a live write.

## Master clause reconciliation R118 M42-002

[Pinned master clause M42-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2841-L2841) · [Reconciliation register](../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m42-002). Reviewed-partial; design only, runtime NotRun.

Use one volatile G1-V candidate with two committed mutations, one ordinary Put and one Delete of a previously visible key, so incorrect partial application can manifest as both old and new keys or neither. At one coherent root swap independently compare every admitted old/fresh reader against old-set/new-set oracle; no mixed set. Separate same request under grant failure/cancellation before swap, and record no stage or frontier leak rather than trusting terminal status alone.

## Release qualification relevance R122

[Named release boundaries](../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Required G1-V subset: exact same-instance single-writer staging, independent old/new readers, checked reservation prior to coherent root switch and cancel before/after publish. A missing reached observation blocks the local atomicity claim; no successful partial root or synthetic durable result is acceptable. Separately qualified D1C/STREAM2 branches in this companion cannot be required evidence for or inferred from a passing G1-V row.

## Dependency and authority boundary R130

[Complete boundary register](../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Capture test-only root/cut observations against actual owner sequencing in samueldb-transaction/src/commit.rs and samueldb-storage-memory/src/store.rs, using independent value oracle and matched scopes. Runner cannot isolate old reader by manually swapping store root or rolling back known authoritative decision. Missing phase/swap observation yields Incomplete and draft cleanup only; no invented Committed/Abort evidence.

## Implementation evidence packet R131

[Packet instructions and review order](../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK11 old/new oracle: existing k1=1, k2 absent; stage deleting k1 and writing k2=2 under one writer. Ordinary readers at qualified cut see either old-only k1 or new-only k2, never both or neither near swap. Pre-swap cancellation and undergrant preserve old set; post-swap known volatile outcome stays valid. Archive gate trace, exact charge release and zero durability authority separately. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-013

**Wide row atomic.**

- **Input and exact expected result:** G1-V independent before/after row oracle uses old {K↦2^128−1} and successor {K↦2^128,X↦−2^128}. Scope a private checked successor build and sample readers at pre/post switch only; no mixed state may emerge from incomplete BigInt cost analysis.
- **Scope, failure and reviewer evidence:** If budget refuses before publish, only old state remains and typed ResourceExhausted stays separate from arithmetic invalidity; after observed swap result volatile only. Retain per-op reservations and one root swap proof, no wall-clock benchmark. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L1: Rust contract: tests/integration/transaction_atomicity.rs | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L83: Failure decisions R116 | Review section |
| Serialization | L81: literal candidate | Review context |
| Compatibility | L95: Release qualification relevance R122 | Review section |
| Observability | L71: G1-V first-build evidence R102 | Review section |
| Testing | L1: Rust contract: tests/integration/transaction_atomicity.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D8020F8B8AAEA0492A10-813FFB0E44 | 12 | requirement_group |
| REQ-D8020F8B8AAEA0492A10-6D2BA34116 | 17 | requirement_group |
| TEST-D8020F8B8AAEA0492A10-A2E94225D0 | 22 | evidence_group |
| TEST-D8020F8B8AAEA0492A10-B707C7B799 | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Testkit observes independently authoritative writer ownership, immutable root/frontier/catalog cut, complete staged effects and terminal outcome. Inject deterministic barriers at preparation and final publication, not based on sleep.

Controlling and related design paths: [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [87-g1v-resources-errors-and-cv1.md](../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [403-r062-native-concurrent-writer-profile.md](../../docs/implementation/403-r062-native-concurrent-writer-profile.md) · [02-core-api-identities.md](../../docs/implementation/02-core-api-identities.md) · [commit.contract.md](../../crates/samueldb-transaction/src/commit.contract.md) · [engine.contract.md](../../crates/samueldb-storage-memory/src/engine.contract.md).

### Normative behaviour and paired verification

**REQ-D8020F8B8AAEA0492A10-R150-01.** MUST prove G1-V atomic publication of all staged data effects in one root switch under exclusive writer and pre-reserved resources. No reader observes half publication. Create-only metadata transaction has independent publication; do not stage mixed DDL/data or empty effective writes.

**TEST-D8020F8B8AAEA0492A10-R150-01 (NotRun; verifies REQ-D8020F8B8AAEA0492A10-R150-01).** Create KV in transaction at frontier 1/epoch 1. Writer stages keys 1→10 and 2→20; old reader sees neither. Inject refusal constructing successor: frontier 1, neither row, prior root untouched. Retry with admitted writer and adequate grant, publish exactly once to frontier 2/epoch 1; new reader sees both, prior reader neither.

**REQ-D8020F8B8AAEA0492A10-R150-02.** MUST isolate stage error from full abort/cancel. Invalid stage preserves previous valid staged effects and generation; observed cancellation before final gate discards unpublished effects and releases writer; after switch result remains CommittedVolatile. Savepoints and durable receipts are separate profiles, not inferred.

**TEST-D8020F8B8AAEA0492A10-R150-02 (NotRun; verifies REQ-D8020F8B8AAEA0492A10-R150-02).** Stage valid Put(1,10), invalid wrong exact value for key 2; private first survives, no visible effect; observe cancel before final check and verify both absent, writer freed. Second attempt publishes then signal cancel, known volatile result retained and both visible. G1-V savepoint request refuses without change.

### Applicability and open decisions

Harness does not choose commit or physical durability; no WAL, historical receipt or G2 qualification implied.

**Open before D4:** Actual native synchronization/barrier injection, Safe Rust proof and runtime owner observations remain NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

### Prepared physical candidate and terminal outcome
Trace candidate payload identity and the submitting writer instance/base; private preparation is not publication. Inject a failure at the final publication gate after a complete candidate exists; verify the physical candidate's disposition exactly once and the terminal admitted writer's cleanup under the transaction decision, not via an independently issued abort receipt. A pre-admission foreign token refusal cannot consume a valid writer. Actual publication success returns the original CommittedVolatile regardless of a subsequently delivered cancellation; no exported retry-resolution operation.

Controlling design references: [batch.contract.md](../../crates/samueldb-storage-api/src/batch.contract.md) · [transaction.contract.md](../../crates/samueldb-storage-api/src/transaction.contract.md) · [commit.contract.md](../../crates/samueldb-transaction/src/commit.contract.md) · [store.contract.md](../../crates/samueldb-storage-memory/src/store.contract.md).

**REQ-D8020F8B8AAEA0492A10-R158-01.** The atomicity harness MUST verify owner-bound prepared-payload consumption, terminal writer disposition and exact publication witness independently.

**TEST-D8020F8B8AAEA0492A10-R158-01 (NotRun; verifies REQ-D8020F8B8AAEA0492A10-R158-01).** NotRun: stage two valid effects under W, attempt Commit with foreign writer token and assert W unchanged; prepare W candidate, witness cancellation at final gate, verify no frontier/root change, W terminal and candidate charge disposed once. A new admitted W2 publishes both effects exactly once and receives original known volatile success.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Mode3 reserve and terminal barrier are distinct; proof of first not proof of second. Observe exact scoped reserve-only, abort-only and commit publication across separately injected barriers. This is a distinct planned mode3 verification branch using existing named source target and actual public adapter; existing G1-V and mode2 observations remain independently scoped.

Controlling design references: [67-g2-durable-golden-vectors.md](../../docs/implementation/67-g2-durable-golden-vectors.md) · [70-d1c-typed-embedded-profile.md](../../docs/implementation/70-d1c-typed-embedded-profile.md) · [75-d1c-implementation-gates.md](../../docs/implementation/75-d1c-implementation-gates.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-D8020F8B8AAEA0492A10-R160-01.** ID1 atomicity fixture MUST distinguish permanent allocation burn from coherent descriptor/epoch and terminal outcome publication.

**TEST-D8020F8B8AAEA0492A10-R160-01 (NotRun; verifies REQ-D8020F8B8AAEA0492A10-R160-01).** NotRun: reserve ID2 then crash before TxBegin; H2/E0/F0, no receipt. In a new independent scenario reserve ID3 then verify original durable abort, no frontier increment and no ID reuse.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 193 — Remaining source-companion contract reconciliation

Observe root decision and each participant through independent external snapshots; internal staged state is not public. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F11.md](../../docs/implementation/features/F11.md) · [F12.md](../../docs/implementation/features/F12.md) · [F13.md](../../docs/implementation/features/F13.md) · [F15.md](../../docs/implementation/features/F15.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md).

**REQ-D8020F8B8AAEA0492A10-R193-01.** No child or participant staging MUST be independently visible as committed root outcome.

**TEST-D8020F8B8AAEA0492A10-R193-01 (NotRun; verifies REQ-D8020F8B8AAEA0492A10-R193-01).** Stage x=7 and outbox event E; inject failure before root decision so neither visible; admitted known commit makes both visible under exact one root identity. Independently count one logical event despite lost response/replay. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified selected transaction and durable outbox/visibility profile..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

Use LV4 and LV5 and R158 two-effect schedule only under g1-v. Observe actual single publication root and no product effect through test observer. D1C-ID1 reserved identity/durable abort branch remains separately selected; no outbox or multi-provider guarantee in this initial cell. Existing package target is samueldb-example-embedded, explicit integration name transaction_atomicity, manifest-relative ../../tests/integration/transaction_atomicity.rs. No new member, target or direct edge is introduced: reuse the exact per-feature graph in the root and host manifest, the existing verification-only dev dependencies testkit and encoding, zero build edges, no default/all-features. In this target only the named case branch is selected under its corresponding already approved profile; unrelated optional cases remain excluded or explicitly Unsupported as their controlling contracts require. Public owner API is the exercised entry; never private owner state mutation. Capture expected and observed evidence separately, record actual source/lock/target/config/feature hashes and exact graph before any future run. Missing observation is incomplete, not pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [state.contract.md](../../crates/samueldb-transaction/src/state.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md).

**REQ-D8020F8B8AAEA0492A10-R194-01.** Volatile coherent root publication MUST expose all staged candidate effects together or none, and terminal success cannot be recast as durable.

**TEST-D8020F8B8AAEA0492A10-R194-01 (NotRun; verifies REQ-D8020F8B8AAEA0492A10-R194-01).** NotRun: stage x=7,y=9 as two eligible effects under W, second writer Busy; foreign Commit leaves W unchanged. Cancel before final check yields unchanged root/frontier and exact disposition of scratch. New W2 independently admitted publishes x,y together once (one frontier increment), cancellation after root switch cannot erase known volatile success. Capture external pre/post reader snapshots and gate event, not aggregate status.

**Design handoff disposition:** D4 scoped documentary handoff for inherited G1-V volatile publication verification only; runtime NotRun.

**Remaining gate:** Broader roles remain outside this scoped D4: Durable terminal receipts, outbox/participant coordination and broader savepoint contracts. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion tests/integration/transaction_atomicity.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): G1-V volatile publication verification. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-D8020F8B8AAEA0492A10-R195-01.** Preserve the approved role boundary for G1-V volatile publication verification; do not use its documented handoff to widen the component or assert execution.

**TEST-D8020F8B8AAEA0492A10-R195-01 (NotRun; verifies REQ-D8020F8B8AAEA0492A10-R195-01).** RV195-APPROVAL-transaction_atomicity.contract.md: verify this exact role against Rev194 scope membership G1-V volatile publication verification; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 214 — Owner-approved LV5 actual volatile cancellation race

The previously named `transaction_atomicity` test target now exercises both independently observed orders at the existing real single-writer MemoryStore publication gate, using ordinary Core WriteTxn calls and the selected real VolatileAdapter, Registry, Resource, Catalog, Types and Storage provider. Explicit host-owned one-shot synthetic observer is configured only for this fixture; prior production constructors remain unchanged. Real prepared and installed root coordinates are captured outside the publication mutex, and the original WriterCancel capability is invoked from an independent scoped control thread. The harness uses a configured ten-second operational observer wait bound; timeout is a failed/incomplete observation, not a passed case or a semantic database limit. No fake adapter, mock commit receipt, hidden state mutation, remote/durable path or new feature/dependency/target.

**REQ-D8020F8B8AAEA0492A10-R214-01.** Harness MUST observe cancellation ordered before actual publication and independently after actual publication, verify exact candidate cleanup and no root/frontier/epoch advance on cancellation-first, and retain precisely one known CommittedVolatile receipt on publication-first. Both orders MUST use exact original writer cancellation, one physical publication gate and independently read old/current typed values after the corresponding outcome.

**TEST-D8020F8B8AAEA0492A10-R214-01 (Pass; verifies REQ-D8020F8B8AAEA0492A10-R214-01).** Actual `lv5_cancel_before_actual_swap_and_after_actual_swap`: seed two committed KV values (1,2) at F2/E1, pin an old reader, stage (7,9) and verify second writer Busy. Before actual gate transfer, observer supplies prepared root, base root, writer and child coordinates with proposed F3/E1 and control acknowledges AppliedBeforePublication. Commit returns Cancelled; duplicate Commit refuses; explicit terminal drain restores independent MemoryBytes/RetainedBytes held snapshots. Old and newly acquired reader retain exactly (1,2) at committed position 2. A new writer on the same provider prepares (7,9). Observer confirms real installed F3/E1 and same original base root as the canceled attempt, but distinct candidate, writer and child identities; the controller then receives PublicationAlreadyWon. Commit retains its exact one known CommittedVolatile F3/E1 receipt with original database ID/scope revision; duplicate Commit refuses. Existing old and after-cancellation readers stay at (1,2)/position 2, independently acquired final reader sees (7,9)/position 3. Exact reader/writer drain and Close release the original counted lease. No claim of arbitrary external observer authority or durable receipt.

**REQ-D8020F8B8AAEA0492A10-R214-02.** A cancellation control issued for one exact original writer child MUST NOT retarget an equal-label foreign root, a later writer reusing an operational book slot, or issue an additional duplicate control.

**TEST-D8020F8B8AAEA0492A10-R214-02 (Pass; verifies REQ-D8020F8B8AAEA0492A10-R214-02).** Actual `lv5_control_never_retargets_foreign_or_reused_writer`: two independent actual Registry/MemoryStore roots use one Resource owner and equal inert host labels/opening ordinals; same-instance identity is false. The original left cancellation applies before publication while the right writer independently commits value 9 and retains F2/E1. Duplicate control issuance refuses Denied, terminal issuance refuses, left commit returns Cancelled, and left current data remains absent. Obtain a new control, abort its original writer, admit replacement and stage value 11. Stale control refuses Denied, replacement commits F2/E1, and independent current reads verify left value 11, right value 9. Both roots drain and close exactly.

Actual selected run: `cargo test --offline --locked -p samueldb-example-embedded --features g1-v --test transaction_atomicity` (5/5 tests passed, including two earlier atomicity fixtures). `cargo clippy --offline --locked -p samueldb-example-embedded --features g1-v --test transaction_atomicity -- -D warnings` passed. The actual two-order test was repeated ten additional times with the selected compiled named test binary, each passing. Scoped native volatile LV5 only; earlier durable, outbox, extended savepoint and distributed cases remain separate NotRun. Earlier design status statements are historical. Prior document SHA-256: `3a5ec8525670912cb71bf3e1705d68297508f6ee56d83ec487a0fd873fd02ed8`.


**REQ-D8020F8B8AAEA0492A10-R214-03.** An already cancellation-acknowledged writer MUST refuse otherwise valid Put and Delete requests without staging/publishing their effects. Its terminal disposal MUST restore exact original private resource obligations and release writer admission for a later independent valid operation.

**TEST-D8020F8B8AAEA0492A10-R214-03 (Pass; verifies REQ-D8020F8B8AAEA0492A10-R214-03).** Actual `lv5_cancelled_writer_refuses_put_and_delete_before_stage`: after original row value 10 commits at F2/E1, two independently admitted writers each receive AppliedBeforePublication and then attempt otherwise valid replacement Put(1,20) or Delete(1). Both return Cancelled, subsequent Commit returns Denied, explicit terminal disposal restores held MemoryBytes and RetainedBytes. A fresh reader retains 10 at committed position 2; an independent later writer commits key 2/value 42 exactly once at F3/E1. Latest reader sees original 10 at position 2 and 42 at position 3; old pin sees no key 2, and both writer/reader/registry cleanup complete. This is an already-cancelled entry control, not a claim that the exact final staging checkpoint race itself was dynamically paused or observed.
