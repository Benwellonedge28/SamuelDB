---
document_id: "SDB-DOC-7E4D0788284E83FA82FC"
title: "Rust contract: tests/integration/crash_recovery.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 195
status: "draft"
implementation_status: "not-started"
component: "tests/integration/crash_recovery.rs"
contract_level: 5
design_path: "tests/integration/crash_recovery.contract.md"
implementation_path: "tests/integration/crash_recovery.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7E4D0788284E83FA82FC-9E73E878F3","REQ-7E4D0788284E83FA82FC-53D0C7ED15","REQ-7E4D0788284E83FA82FC-R151-01","REQ-7E4D0788284E83FA82FC-R151-02","REQ-7E4D0788284E83FA82FC-R160-01","REQ-7E4D0788284E83FA82FC-R193-01","REQ-7E4D0788284E83FA82FC-R194-01","REQ-7E4D0788284E83FA82FC-R195-01"]
test_ids: ["TEST-7E4D0788284E83FA82FC-2B1D6194EB","TEST-7E4D0788284E83FA82FC-1E152B39DD","TEST-7E4D0788284E83FA82FC-D8BB04BFBD","TEST-7E4D0788284E83FA82FC-R151-01","TEST-7E4D0788284E83FA82FC-R151-02","TEST-7E4D0788284E83FA82FC-R160-01","TEST-7E4D0788284E83FA82FC-R193-01","TEST-7E4D0788284E83FA82FC-R194-01","TEST-7E4D0788284E83FA82FC-R195-01"]
referenced_requirement_ids: ["F09","F11","F13","P099"]
prior_document_sha256: "e73625aa40b312be153d119fddc5bef163ae997ec3ff099749932729a0529f32"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "81d62786be45fdbe70eab8a4b86aa9f1d10b726cb14263b84c065e367f97cb80"
paired_requirement_tests: [{"requirement":"REQ-7E4D0788284E83FA82FC-R151-01","test":"TEST-7E4D0788284E83FA82FC-R151-01","status":"NotRun"},{"requirement":"REQ-7E4D0788284E83FA82FC-R151-02","test":"TEST-7E4D0788284E83FA82FC-R151-02","status":"NotRun"},{"requirement":"REQ-7E4D0788284E83FA82FC-R160-01","test":"TEST-7E4D0788284E83FA82FC-R160-01","status":"NotRun"},{"requirement":"REQ-7E4D0788284E83FA82FC-R193-01","test":"TEST-7E4D0788284E83FA82FC-R193-01","status":"NotRun"},{"requirement":"REQ-7E4D0788284E83FA82FC-R194-01","test":"TEST-7E4D0788284E83FA82FC-R194-01","status":"NotRun"},{"requirement":"REQ-7E4D0788284E83FA82FC-R195-01","test":"TEST-7E4D0788284E83FA82FC-R195-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"D1C exact recovery and writer qualification, independent crash harness."}
r194_review: {"disposition":"D4 scoped documentary handoff for inherited D1C-ID1 reserve-only recovery verification only; runtime NotRun","remaining_gate":"Broader roles remain outside this scoped D4: Wider host crash/provider qualification, B1/H1 recovery, mode1/2 and unsupported formats. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute."}
approved_design_scopes: ["D1C-ID1 reserve-only recovery verification: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/integration/crash_recovery.rs

**D1C seam:** D1C acceptance compares typed rows, catalog epoch and entitled receipts across a controlled cut schedule. Required semantic corruption refuses readiness even with recomputed physical checksums; model-provider evidence is not physical qualification. [D1C specification](../../docs/implementation/75-d1c-implementation-gates.md).

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/integration/crash_recovery.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../docs/implementation/features/F09.md), [F11](../../docs/implementation/features/F11.md), [F13](../../docs/implementation/features/F13.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Qualified engine boot and unknown outcome test: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Replay same complete committed prefix twice, surface same receipt, data/WAL exact and no redispatch.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## D1C recovery parity acceptance (R061)

Freeze independent expected typed catalog, rows, epoch, logical commit frontier, physical fence/terminal cursor and scoped outcomes before fixture faults. Reopen same physical image twice in separately controlled run copies; verify exactly one application of each validated effect and stable receipt, respecting scope. Cover durable catalog Create whose response is lost followed by torn row work; the restored catalog change appears once and never conflates older catalog with newer row. Include sealed abort-only continuation: outcome advances physical coverage only, not data cursor. Check historical map/receipt equality at the same adopted cut, not just row count. Structural bytes or success responses alone are insufficient.

## Restart receipt evidence (R069)

At unchanged logical c20 append abort B after prior commit receipt A, then omit B from new outcome inventory claiming B coverage. Refuse publish and cleanup. Repeat swapping locator at same count. After valid publish retain any source object still reachable by another eligible slot or backup.

## Interrupted exact range import (R073)

Commit import [0,2) and lose the reply; Resolve returns original receipt and no second effect. Missing [2,4) plus duplicate [0,2) must not qualify completion even if counts sum to four. Put effect outside assigned range key interval or change mapping after staging: that range must not apply. Cancel after one range preserves its applied disposition without claiming rollback.

## Historical admission and cleanup fencing (R074)

Race an eligible old-cut pin with an advancing history floor. If admitted first, omitted extents must stay reachable for it; if floor commits first, new pin refuses explicitly. Expire its parent with child read in flight: no reclamation until actual drain. Lose reclaim reply and reuse locator name at a new generation: must neither recycle credit nor delete the new object.

## Independent integration oracles (R082)

Take one immutable before-fault fixture and replay independent clones twice through authorized recovery. At the same verified cut compare authoritative rows, transaction dispositions and original receipt coordinates, not byte identity of transient files. Remove one required complete prefix object and require refusal rather than a smaller proven-looking result.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M42-012](../../docs/implementation/414-r083-master-clause-contract-audit.md#m42-012), [M50-005](../../docs/implementation/414-r083-master-clause-contract-audit.md#m50-005).

Use qualified crash-profile runs with the same staged multi-effect mutation at predecision and postbarrier cuts. Recovered scopes must show none or all according to verified terminal proof; a partial disposition or double advancement fails even if latest rows appear coherent. Treat unknown provenance and no authorized recovery as explicit unavailable, not as measured data loss of zero.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M14-039](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-039), [M14-041](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-041), [M14-045](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-045), [M36-015](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m36-015), [M36-018](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m36-018), [M38-011](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m38-011), [M38-012](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m38-012), [M39-013](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-013).

Inject qualified D1C failure before and after the checkpoint slot barrier around a commit and later abort sharing its logical position. Independently compare exact applied rows and both scoped outcomes on reopen; a passing row image with missing abort receipt fails. Do not presume pruning from the existence of a structurally healthy candidate checkpoint.

Check physical WAL recognition against a frozen qualified frame registry, and reconstruction against independent expected terminal decisions for that profile. Recovery consumes verified durable frames without owning new tags; WAL records typed transaction evidence without evaluating application business rules. A mismatched recovery interpretation yields refusal even if business totals happen to coincide.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Drive D1C steps A–G from published V2–V9. Verify frontier/catalog pairs (1,1),(2,1),(3,2),(4,2), B resolution unchanged from position 2, and F definitive aborted with no logical advance. After restart compare independently expected current rows, typed catalogue and authorized B/F outcomes; pre-restart reader R is rejected. Emit exact mode, trusted cut, logical coordinates and typed outcomes.

## Paired interface R090 · E04

[Integration rule E04](../../docs/implementation/421-r090-paired-interface-boundary-review.md#e04) · [Counterpart](../../fuzz/fuzz_targets/wal_replay.contract.md).

E04 authority half paired with wal_replay: work from structural verdict plus independently recorded selected-root and barrier evidence. Proven valid B becomes one recovered effect with original receipt position, while structurally valid but uncertain persistence must not claim definitive durability without verified recovery proof. Required incomplete history refuses readiness; exercise independently known old-authority control. Emit frame, custody, selected cut and logical receipt independently.

## Implementation acceptance R095-TESTS-13

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B13 setup: D1C Step F durable abort exists with unchanged frontier 4. Crash after qualified checkpoint barrier while old read pin/outcome retention remain. Recover authorized F receipt even though current rows and frontier match earlier view; missing F required history refuses Ready. Invalidate old process-local handle and defer prior recovery-anchor cleanup under independent pins. Emit outcome vs data position independently.

## End-to-end schedule R098-V02-3

[Implementation schedule V02](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v02) · [Step 1](../../crates/samueldb-testkit/src/recovery.contract.md#end-to-end-schedule-r098-v02-1) · [Step 2](../../tests/fault/process_crash.contract.md#end-to-end-schedule-r098-v02-2). Documentary acceptance only; not executed.

V02 independent observable: compare baseline and each cut's authoritative B data, exact receipt identity, readiness and old-handle rejection separately. Known committed branch yields one effect at position 2 even without original reply; absent uncommitted prebarrier branch yields no effect and no affirmative historical absence claim. Required-history defect keeps ordinary serving closed. Emit verified barriers separately from parse validity.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R098-V02-3 sign-off retain same qualified D1C target and clone digests, independently known B receipt and logical position 2, old-handle proof, and outcome after matching named cuts. Prebarrier absence does not establish historical NotAdmitted; known-success branch missing required member cannot Ready. Missing observed cut, recovery barrier or authoritative receipt check is Incomplete, not partial success.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Wire same qualified D1C provider registry through samueldb-recovery/src/replay.rs and samueldb-recovery/src/recovery_state.rs after documented testkit immutable crash images and independent B/F expected outcome identities exist. Verify original root/custody, then reapply or refuse, then observe caller-visible scope. Release readiness consumes logical outcome and proof separately; absent recovery barrier or expected-cut observer blocks exact recovery, not upgrade from volatile restart.

## Failure decisions R114

[Effect, cleanup and retry rules](../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R098-V02-3: verified complete B recovers one original decision, incomplete required history refuses Ready and absent prebarrier B cannot prove historical non-admission. A reached contradictory disposition, duplicate effect or ordinary serving on failure is Fail; missing barrier/cut/binding observation leaves Incomplete. Retain independent ledger/images, release transient handles and rerun same qualified cloned store.

## Master clause reconciliation R119 M41-009

[Pinned master clause M41-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2831-L2831) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m41-009). Reviewed-partial; design only, runtime NotRun.

Recovery fixture owner starts with independent exact committed data plus an admitted abort-only original outcome, then removes required abort coverage while keeping visible rows. Compare ordinary readiness against original externally pinned authority, and require refusal despite row parity. Positive intact clone restores scope-authorized abort and commit independently; recovery reads existing decisions, never reruns Apply or infers unknown historical absence.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later exact D1C recovery execution proof, distinct synthetic cut practice from qualified host/provider outcomes. Recovery owner needs original expected terminal/receipt, authoritative selected root and scoped validation before ordinary Read/Write readiness. Missing evidence fences unresolved scope without restart replay of logical effects or previous-root fallback. Requalify under changed barrier/provider/current authority; G1-V process loss always discards volatile instance.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Qualified recovery observations enter samueldb-recovery/src/validation.rs before samueldb-recovery/src/recovery_state.rs adjudicates current readiness. Harness supplies immutable expected ledger and synthetic test cut only, never directly rewrites existing terminal position or restores canonical values into live scope to force parity. Missing proof retains quarantine/unresolved readiness and marks the unobserved case Incomplete, not successful older-state replay.

## Implementation evidence packet R133

[Evidence and remaining work](../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP18 terminal coverage worksheet: D1C after proven B barrier before original reply reopens clone and resolves exact position-2 receipt with one effect; independently known acknowledged history without required member refuses Ready despite readable predecessor. Record exact authority witness, clone evidence digests, observed recovered status and unchanged original source. This is a designed synthetic crash fixture, not verified power loss. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L117: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L93: Build prerequisites and handoff R110 | Review section |
| Data model | L3: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L1: Rust contract: tests/integration/crash_recovery.rs | Review section |
| Concurrency | L41: Historical admission and cleanup fencing (R074) | Review section |
| Scalability | L15: literal candidate | Review context |
| Determinism | L121: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L1: Rust contract: tests/integration/crash_recovery.rs | Review section |
| Serialization | L97: literal candidate | Review context |
| Compatibility | L111: Release qualification relevance R124 | Review section |
| Observability | L33: Restart receipt evidence (R069) | Review section |
| Testing | L1: Rust contract: tests/integration/crash_recovery.rs | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L49: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-7E4D0788284E83FA82FC-9E73E878F3 | 14 | requirement_group |
| REQ-7E4D0788284E83FA82FC-53D0C7ED15 | 19 | requirement_group |
| TEST-7E4D0788284E83FA82FC-2B1D6194EB | 24 | evidence_group |
| TEST-7E4D0788284E83FA82FC-1E152B39DD | 87 | evidence_group |
| TEST-7E4D0788284E83FA82FC-D8BB04BFBD | 123 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Testkit drives fresh verified D1C reopen from known checkpoint and required WAL extent with an independent model of catalog epoch, rows, committed position and scoped receipts. No test-generated repair changes selected authority.

Controlling and related design paths: [91-d1c-crash-evidence-matrix.md](../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [70-d1c-typed-embedded-profile.md](../../docs/implementation/70-d1c-typed-embedded-profile.md) · [71-d1c-catalog-records.md](../../docs/implementation/71-d1c-catalog-records.md) · [89-d1c-safe-provider-and-fencing.md](../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [02-core-api-identities.md](../../docs/implementation/02-core-api-identities.md) · [407-r065-d1c-catalog-receipt-reconciliation.md](../../docs/implementation/407-r065-d1c-catalog-receipt-reconciliation.md) · [validation.contract.md](../../crates/samueldb-checkpoint/src/validation.contract.md).

### Normative behaviour and paired verification

**REQ-7E4D0788284E83FA82FC-R151-01.** MUST validate manifest-selected catalog and rows jointly plus complete gap-free terminal chain before ordinary admission. Correct physical checksums are necessary but not semantic proof. Never recreate missing authoritative object or infer valid receipt from row bytes.

**TEST-7E4D0788284E83FA82FC-R151-01 (NotRun; verifies REQ-7E4D0788284E83FA82FC-R151-01).** Checkpoint where descriptor D1 epoch1 created pos1, D2 epoch2 pos4, rows D1@2/D2@5, frontier5. Corrupt D2 to epoch3 or row at same pos4, recompute framing CRC. Recovery ordinary readiness refuses despite valid CRC; original bytes preserved. Positive exact valid cut and one subsequent qualified commit yields matching independent model once.

**REQ-7E4D0788284E83FA82FC-R151-02.** MUST resolve original authorized receipt across restart only when terminal/provenance coverage and actual re-established barrier justify it; a complete-looking old checkpoint with missing acknowledged newer data cannot be served as current.

**TEST-7E4D0788284E83FA82FC-R151-02 (NotRun; verifies REQ-7E4D0788284E83FA82FC-R151-02).** Known acknowledged commit C at pos6 is lost from selected required chain after reopen; refuse Ready and do not serve older pos5 as current. For complete record with uncertain prior reply, reestablish proof then original key/digest resolves exact pos6 once; changed digest and wrong scope refuse. Compare independent catalog/row/effect counts.

### Applicability and open decisions

Model is independent verification not provider or authoritative replay; no automatic rollback, repair or backup promotion.

**Open before D4:** Actual provider and crash fixture qualification, real byte-level/receipt verification and replay evidence remain NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Mode3 complete verified reservation vs partial physical tail and reserve-only checkpoint; no recovery readiness by max-live IDs. Use named synthetic ID1 assembly and independent physical record/slot oracle; separately process kill vs physical power-loss evidence. This is a distinct planned mode3 verification branch using existing named source target and actual public adapter; existing G1-V and mode2 observations remain independently scoped.

Controlling design references: [67-g2-durable-golden-vectors.md](../../docs/implementation/67-g2-durable-golden-vectors.md) · [70-d1c-typed-embedded-profile.md](../../docs/implementation/70-d1c-typed-embedded-profile.md) · [75-d1c-implementation-gates.md](../../docs/implementation/75-d1c-implementation-gates.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-7E4D0788284E83FA82FC-R160-01.** ID1 crash fixture MUST recover complete reachable standalone reservation once and refuse ordinary writable readiness on ambiguous/missing allocation coverage.

**TEST-7E4D0788284E83FA82FC-R160-01 (NotRun; verifies REQ-7E4D0788284E83FA82FC-R160-01).** NotRun: cut after exact reservation barrier, before terminal; recover H2 with empty catalog and unknown original attempt. Missing entry or partial active frame fences no writable readiness; no inferred abort.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 193 — Remaining source-companion contract reconciliation

Independent history records terminal committed prefix, root and receipt identity rather than relying on recovery's own scan output. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [75-d1c-implementation-gates.md](../../docs/implementation/75-d1c-implementation-gates.md) · [F09.md](../../docs/implementation/features/F09.md) · [F11.md](../../docs/implementation/features/F11.md) · [F13.md](../../docs/implementation/features/F13.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md).

**REQ-7E4D0788284E83FA82FC-R193-01.** Replay of one exact committed prefix MUST be idempotent, not redispatch effects.

**TEST-7E4D0788284E83FA82FC-R193-01 (NotRun; verifies REQ-7E4D0788284E83FA82FC-R193-01).** Fixture root r0, terminal committed write x=7, uncommitted stage y=9; recover twice from same sealed prefix. Independent oracle root has x=7 only and same original receipt; count one logical effect, not two. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** D1C exact recovery and writer qualification, independent crash harness..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

Select only the explicitly declared crash_recovery mode3 target with d1c-id1 defaults off, root R161 exact encoding-owned digest source; no G1-V/F1 public profile mixture or direct digest edge. Use actual qualified barriers in future, never a synthetic response as proof of persistence. Independent original operation/ledger/high-water/cut oracle frozen before interrupt. Existing package target is samueldb-example-embedded, explicit integration name crash_recovery, manifest-relative ../../tests/integration/crash_recovery.rs. No new member, target or direct edge is introduced: reuse the exact per-feature graph in the root and host manifest, the existing verification-only dev dependencies testkit and encoding, zero build edges, no default/all-features. In this target only the named case branch is selected under its corresponding already approved profile; unrelated optional cases remain excluded or explicitly Unsupported as their controlling contracts require. Public owner API is the exercised entry; never private owner state mutation. Capture expected and observed evidence separately, record actual source/lock/target/config/feature hashes and exact graph before any future run. Missing observation is incomplete, not pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [75-d1c-implementation-gates.md](../../docs/implementation/75-d1c-implementation-gates.md) · [91-d1c-crash-evidence-matrix.md](../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [92-d1c-provider-qualification-dossier.md](../../docs/implementation/92-d1c-provider-qualification-dossier.md) · [replay.contract.md](../../crates/samueldb-recovery/src/replay.contract.md).

**REQ-7E4D0788284E83FA82FC-R194-01.** Reserve-only recovery MUST preserve the original burned ID and unknown original attempt without guessing terminal decision or publishing catalog effect.

**TEST-7E4D0788284E83FA82FC-R194-01 (NotRun; verifies REQ-7E4D0788284E83FA82FC-R194-01).** NotRun: start H1/F0/E0, issue ID2 only after verified reservation barrier; interrupt before terminal. Reopen same StoreID using represented mode3 requirement, verify H2/F0/E0, empty catalog, original attempt unresolved, no ID2 reuse. Remove reserved ledger entry or truncate required frame in separate sealed fault fixture, require no writer-ready result and no inferred abort. Capture observed barrier and exact authenticated original identity independently.

**Design handoff disposition:** D4 scoped documentary handoff for inherited D1C-ID1 reserve-only recovery verification only; runtime NotRun.

**Remaining gate:** Broader roles remain outside this scoped D4: Wider host crash/provider qualification, B1/H1 recovery, mode1/2 and unsupported formats. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion tests/integration/crash_recovery.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): D1C-ID1 reserve-only recovery verification. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-7E4D0788284E83FA82FC-R195-01.** Preserve the approved role boundary for D1C-ID1 reserve-only recovery verification; do not use its documented handoff to widen the component or assert execution.

**TEST-7E4D0788284E83FA82FC-R195-01 (NotRun; verifies REQ-7E4D0788284E83FA82FC-R195-01).** RV195-APPROVAL-crash_recovery.contract.md: verify this exact role against Rev194 scope membership D1C-ID1 reserve-only recovery verification; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.

## Revision 238 — Exact private reserve-only native verification candidate

The selected `d1c-crash-recovery-verify` test target owns disposable local native fixture construction with the earlier approved private D1C owner composition and exact independently frozen ID1 vectors. Initial checked genesis H1/F0/E0 stages original operation key A and digest D without a committed effect. The actual Native/WAL reservation coordinator reaches its checked private reservation barrier, then a fresh fence on the retained original fixture root supplies actual read-only Native ReopenInspection bytes. Checkpoint materialization independently verifies the original ID2 allocation and H2/F0/E0 with one unknown and no committed or aborted outcome. Recovery terminal-complete replay refuses this exact unknown; no ordinary ready flag, public receipt, new ID admission or writable root is obtained.

The independent destructive-fault tests truncate only freshly created disposable originals to header-only or a partial required frame after the original checked reserve boundary and before fresh Native inspection. They keep the original independently required H2 cut and require refusal, without inferring abort or treating a smaller observed high-water as current. These are deliberate local corruption controls, not physical crash injection or power-loss evidence. Resource cleanup and selected fixture bytes must be checked.

This file also owns the private test-only shared fixture helper used by the separately selected process_crash controller. That controller selects this exact registered file as its one private nested attachment, with no ordinary source activation, and with the two recovery test entries excluded in the process selector. Both test scopes remain distinct; union refuses. Actual local evidence separately records the exact selected source paths and each observed boundary.

**REQ-7E4D0788284E83FA82FC-R238-01.** The actual reserve-only fixture MUST preserve the precise independently expected original ID2 and unknown outcome across Native reinspection, refuse missing or partial original reservation coverage, and never confer ordinary writer or receipt authority.

**TEST-7E4D0788284E83FA82FC-R238-01 (NotRun in contract; actual execution evidence recorded separately).** Verify actual retained-root reserve-only reinspection and separate header-only/partial-original controls with H2 demanded; observe unknown, zero effects, no writer admission, and exact cleanup. Verify separate source selections with no duplicate test entry.

Remaining gate: fresh cross-process Native root identity and semantic adoption, no ID reuse after actual resumed owner, full public D1C reopen/resolve, physical power-loss qualification and independent media/provider qualification remain explicitly held.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.


## Revision 239 — Shared private fixture interruption extension

The process-only selected nested helper adds original partial-append and readable-no-barrier cuts using the exact selected Native owner hooks; the callback marks and parks inside the original synchronous owner invocation until parent SIGKILL, without any marker sync or file barrier. The partial observed bytes are compared against the independently frozen original prefix; a torn scan cannot qualify selected materialization. The full readable reserve structural history remains ID2 unknown and is not authenticated prior barrier evidence or authoritative burned-ID readiness. In the explicit callback-return control, the actual original coordinator must report uncertainty, retain original owner charges/fence, no reserved candidate or catalog, and refuse reacquiring the poisoned root; separately disposable scratch and independent observation ledger settle. Ordinary two retained-root recovery tests and their original feature graph remain unchanged.

**REQ-7E4D0788284E83FA82FC-R239-01.** Preserve the stated isolated original process verification boundaries and refuse unqualified runtime or receipt promotion.

**TEST-7E4D0788284E83FA82FC-R239-01 (NotRun in contract; actual local verification recorded separately).** Selected process private attachment runs real original callback boundary and callback-return controls; normal crash_recovery target still runs exactly two existing tests and cannot select process hook.


## Revision 240 — Reusable private parent identity setup only

The existing shared process/recovery fixture may derive a unique disposable parent pathname independently of creating it. Process-only controller delegates exclusive parent creation to the selected Platform read-only parent owner, enabling live original directory/member capture before actual SIGKILL. Recovery-only tests retain their exact earlier fresh fixture path and actual Native retained-root verification. No duplicate test entries or ordinary provider activation.

**REQ-7E4D0788284E83FA82FC-R240-01.** Preserve the stated exact non-adopting selected read-only fixture boundary, refuse unqualified identity/content changes and confer no production provider or writable authority.

**TEST-7E4D0788284E83FA82FC-R240-01 (NotRun in contract; actual local evidence recorded separately).** Independent process and recovery selectors retain exact two registered source paths in process, one in recovery; run both, including prior missing/partial controls.
