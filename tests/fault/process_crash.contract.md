---
document_id: "SDB-DOC-5DC56B71087C481E97C8"
title: "Rust contract: tests/fault/process_crash.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "tests/fault/process_crash.rs"
contract_level: 5
design_path: "tests/fault/process_crash.contract.md"
implementation_path: "tests/fault/process_crash.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5DC56B71087C481E97C8-9E73E878F3","REQ-5DC56B71087C481E97C8-53D0C7ED15","REQ-5DC56B71087C481E97C8-R151-01","REQ-5DC56B71087C481E97C8-R151-02","REQ-5DC56B71087C481E97C8-R159-01","REQ-5DC56B71087C481E97C8-R165-01","REQ-5DC56B71087C481E97C8-R193-01","REQ-5DC56B71087C481E97C8-R195-01","REQ-5DC56B71087C481E97C8-R196-01"]
test_ids: ["TEST-5DC56B71087C481E97C8-2B1D6194EB","TEST-5DC56B71087C481E97C8-F1B43DFE62","TEST-5DC56B71087C481E97C8-FB90353C69","TEST-5DC56B71087C481E97C8-R151-01","TEST-5DC56B71087C481E97C8-R151-02","TEST-5DC56B71087C481E97C8-R159-01","TEST-5DC56B71087C481E97C8-R165-01","TEST-5DC56B71087C481E97C8-R193-01","TEST-5DC56B71087C481E97C8-R195-01","TEST-5DC56B71087C481E97C8-R196-01"]
referenced_requirement_ids: ["F11","F13","F19","P099"]
prior_document_sha256: "03f57105296b34e81e47cbad905f1debc501dd1da39303820d65ae3ee9e51f57"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cc313bcd40a2e9e3ed10116d6665ebd9728ab1a47f7cd9b2236c02e5b6968718"
paired_requirement_tests: [{"requirement":"REQ-5DC56B71087C481E97C8-R151-01","test":"TEST-5DC56B71087C481E97C8-R151-01","status":"NotRun"},{"requirement":"REQ-5DC56B71087C481E97C8-R151-02","test":"TEST-5DC56B71087C481E97C8-R151-02","status":"NotRun"},{"requirement":"REQ-5DC56B71087C481E97C8-R159-01","test":"TEST-5DC56B71087C481E97C8-R159-01","status":"NotRun"},{"requirement":"REQ-5DC56B71087C481E97C8-R165-01","test":"TEST-5DC56B71087C481E97C8-R165-01","status":"NotRun"},{"requirement":"REQ-5DC56B71087C481E97C8-R193-01","test":"TEST-5DC56B71087C481E97C8-R193-01","status":"NotRun"},{"requirement":"REQ-5DC56B71087C481E97C8-R195-01","test":"TEST-5DC56B71087C481E97C8-R195-01","status":"NotRun"},{"requirement":"REQ-5DC56B71087C481E97C8-R196-01","test":"TEST-5DC56B71087C481E97C8-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified D1/D1C exact host writer, barrier, crash/reopen and original ID resolution."}
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"Actual host/provider fault schedule, wider durable profiles and remote operation fault tolerance"}
approved_design_scopes: ["VERIFY-EMBEDDED-d1c-id1: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/fault/process_crash.rs

**Revision 019 D1C seam:** Reopen from fresh process state and keep logical model, process failure and physical power loss evidence separate. Distinguish unreadable required bytes from readable bytes with unknown persistence. [Provider behavior](../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/fault/process_crash.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F11](../../docs/implementation/features/F11.md), [F13](../../docs/implementation/features/F13.md), [F19](../../docs/implementation/features/F19.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Barrier-specific deterministic process-stop harness: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Crash before/after sync with separate expected visible commits and resolve same request key after response loss.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## D1C named cut-point observations (R061)

Request one admitted durable fixture write. Independently arm cuts before terminal submission, after short terminal write, after complete terminal/pre-barrier, after exact barrier/pre-root, and after publication/pre-reply. On restart discard process cache, use new authorized open under correct writer fence and separately check physical bytes, durable outcome, MVCC state and caller response. A verified pre-admission refusal may prove NotAdmitted only on positive no-admission evidence; short attempted writes and uncertain barriers may be unknown and never produce premature success. Cuts after the barrier must recover the original proven complete decision exactly once; an externally known acknowledgement with required missing bytes must quarantine. Test root and required metadata barriers too, not just WAL readability. Preserve failing source image for diagnosis. Simulated process-kill results are not real power-loss qualification.

## Restart receipt evidence (R069)

Kill before both local journal barriers and after verified MayDispatch but before enqueue. Assert no restart auto-Apply. Inject server commit followed by local terminal cache failure and torn journal state. Preserve single durable effect without assuming NotSent from older readable slot.

## Executable examples and independent proof boundaries (R081)

Compare a fully persisted terminal outcome to ambiguous transport delivery in isolated fault cases. Use authority evidence rather than receipt delivery to determine replay. A process crash fixture is not power-loss qualification, and a lost response is not proof of no admission.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M42-012](../../docs/implementation/414-r083-master-clause-contract-audit.md#m42-012).

For D1C synthetic qualified durable mode, independently persist a ledger of caller-visible acknowledged receipt identities outside the crashed process. After restart compare the same known committed operation's visible version and exact receipt coordinates to that ledger. If committed evidence the ledger requires is absent, recovery must refuse/quarantine rather than emit a smaller successful restored cut. Process kill supplies no physical power-loss proof.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Run P03 twice over B: first branch survives complete bytes and gains independently verified recovery barrier; second branch has provably absent uncommitted suffix. Caller initially UnknownOutcome in both. First resolves original committed once; second has no new effect but must not claim NotAdmitted from absence alone. Emit pre/post-barrier evidence, terminal coordinates and explicit unresolved statuses.

## Paired interface R089 · V03

[Integration rule V03](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v03) · [Counterpart](../../crates/samueldb-testkit/src/storage.contract.md).

V03 recovery half paired with testkit/storage: restart before namespace barrier and verified next authority; no W8 durable append may have been acknowledged. Positive clone crosses qualified namespace and authority gates before requesting next write, and may report success only after its own proven terminal barrier. With missing required object after trusted advanced authority, refuse ordinary readiness; do not fallback to G7. Emit verified read/append eligibility independently of readable bytes.

## Paired interface R093 · V05

[Integration rule V05](../../docs/implementation/424-r093-complete-cross-module-handoff.md#v05) · [Counterpart](../../tests/compatibility/storage_formats.contract.md).

V05 reopen half: reconstruct published B fixture after verified durable terminal but before reply, using exact Mode 2 metadata and independently known selected root. Matching complete authority recovers position 2 once; a valid metadata vector with incomplete required history refuses readiness instead. Report parse/mode result, exact barrier/reachability and original authorized outcome separately from caller response.

## Implementation acceptance R094-TESTS-09

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A09 condition: qualified synthetic D1C mode 2, trace B complete frame submitted but exact reported sync uncertain. Cut before normal publication; reopen via separate proven surviving complete terminal + recovery barrier branch and absent uncommitted branch. First original effect once, second no B effect without NotAdmitted inference. Preserve original images when needed, clear ephemeral old handles; emit barrier/authority/receipt tuples and UnknownOutcome or exact authorized resolution.

## End-to-end schedule R098-V02-2

[Implementation schedule V02](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v02) · [Step 1](../../crates/samueldb-testkit/src/recovery.contract.md#end-to-end-schedule-r098-v02-1) · [Step 3](../../tests/integration/crash_recovery.contract.md#end-to-end-schedule-r098-v02-3). Documentary acceptance only; not executed.

V02 controlled interruption: discard process handles at named cut and reopen cloned images only with qualified owner. Before known barrier caller is UnknownOutcome; surviving validated exact bytes require new qualified durability proof before resolution. Postbarrier recovery must apply once and keep original receipt; missing required member under successful authority refuses Ready. Do not modify preserved candidate images or fabricate historical NotAdmitted.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R098-V02 keep clone digests, same qualified synthetic D1C provider/build tuple, original operation/receipt proof and monotonic opening-generation evidence. Independent oracle checks exactly one effect postbarrier, unresolved initial response on uncertain barrier, and no Ready when required physical history is absent. A missed or unordered phase hook makes Incomplete; no process simulation can stand for power-loss qualification.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Stay outside G1-V target; require samueldb-wal/src/flush.rs and samueldb-recovery/src/replay.rs plus qualified synthetic provider and fixed expected receipt ledger. Arm named in-test phase after fixture admission, clone durable image at controlled cut and reopen through approved authority only after old process observer state drains. Recovery readiness consumes observed barrier, old-generation fence and original receipt separately; missing cut or exact provider behavior blocks qualification rather than collapsing unknown.

## Failure decisions R112

[Design review rules](../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

For R098-V02-2, absent reached barrier/crash hook is Incomplete; if the controlled precise postbarrier cut is reached and original effect/receipt is lost or duplicated, record Fail. Unsupported provider mode stays outside run. Seal untouched crash images and original ledger, and replay independently on clones only after matching owner/cut evidence, never repair original fault media to make the verdict pass.

## Master clause reconciliation R117 M41-004

[Pinned master clause M41-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2826-L2826) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m41-004). Reviewed-partial; design only, runtime NotRun.

Crash fixture owner varies short terminal writes at byte zero, middle and one octet before full frame while holding original independently known authority/cut. Reopen each cloned image with process state lost; an incomplete candidate never supplies a new known terminal, and independently required acknowledged history missing bytes blocks readiness. Retain original images and record any earlier positive reservation separately from incomplete terminal classification.

## Release qualification relevance R122

[Named release boundaries](../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later D1C durability/recovery gate, not required for G1-V. Require specifically admitted durable provider/barrier/fence and original expected receipt/phase ledger across synthetic pre/post interruption cases. Without such evidence refuse D1C recovery qualification or keep UnknownOutcome where applicable, not ready on readable bytes. Volatile restart testimony can only prove old instance state is not recoverable.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use exact synthetic images and approved phase hooks for samueldb-wal/src/flush.rs and samueldb-recovery/src/replay.rs; no live store handles or writable proof input. Crash runner can isolate cloned process state but cannot upgrade a readable terminal or reset authority to an older slot. Missing reached barrier/member proof leaves UnknownOutcome or Incomplete consistent with current evidence, with original clone preserved.

## Implementation evidence packet R131

[Packet instructions and review order](../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK18 later durable fault packet: divide named B branches into complete-before-uncertain barrier and complete-after-known barrier, with independently observed recovery proof. Keep B exact receipt/data once when verified; known acknowledged branch missing required bytes refuses ordinary ready. Preserve clones, reached gate proofs and initial response recording separately; no simulated process fault qualifies real physical power loss. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L107: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L83: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L15: literal candidate | Review context |
| Determinism | L10: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L89: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L101: Release qualification relevance R122 | Review section |
| Observability | L33: Restart receipt evidence (R069) | Review section |
| Testing | L1: Rust contract: tests/fault/process_crash.rs | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L41: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-5DC56B71087C481E97C8-9E73E878F3 | 14 | requirement_group |
| REQ-5DC56B71087C481E97C8-53D0C7ED15 | 19 | requirement_group |
| TEST-5DC56B71087C481E97C8-2B1D6194EB | 24 | evidence_group |
| TEST-5DC56B71087C481E97C8-F1B43DFE62 | 77 | evidence_group |
| TEST-5DC56B71087C481E97C8-FB90353C69 | 113 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Controlled synthetic crash harness captures independent before/after durable identity, exact terminal bytes/barrier evidence, acknowledged receipt and fresh-process recovery state. Process failure and actual power loss are separate evidence classes.

Controlling and related design paths: [91-d1c-crash-evidence-matrix.md](../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [70-d1c-typed-embedded-profile.md](../../docs/implementation/70-d1c-typed-embedded-profile.md) · [71-d1c-catalog-records.md](../../docs/implementation/71-d1c-catalog-records.md) · [89-d1c-safe-provider-and-fencing.md](../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [02-core-api-identities.md](../../docs/implementation/02-core-api-identities.md) · [recovery_state.contract.md](../../crates/samueldb-recovery/src/recovery_state.contract.md) · [flush.contract.md](../../crates/samueldb-wal/src/flush.contract.md).

### Normative behaviour and paired verification

**REQ-5DC56B71087C481E97C8-R151-01.** MUST inject at distinct terminal boundaries P01–P04 and restart using fresh process state. Complete readable bytes without verified barrier do not establish durable success. Required bytes corrupt/missing prevent Ready; previously acknowledged effect never reclassified abort.

**TEST-5DC56B71087C481E97C8-R151-01 (NotRun; verifies REQ-5DC56B71087C481E97C8-R151-01).** For P01 stop before terminal invocation and prove no invocation/accepted admission as required; P02 short terminal write, P03 full readable record with sync uncertainty, P04 verified barrier before reply. Expected preterminal known no effect only if proved, admitted P02/P03 unresolved, P04 recovery resolves original commit exactly once if required evidence survives. Track bytes, actual barrier, replay count, response separately.

**REQ-5DC56B71087C481E97C8-R151-02.** MUST verify exclusive writer and original scope at fresh reopen. A crashed owner with outstanding I/O cannot be replaced until provider fences prior I/O. Volatile process death is fresh genesis, not a recovery receipt.

**TEST-5DC56B71087C481E97C8-R151-02 (NotRun; verifies REQ-5DC56B71087C481E97C8-R151-02).** Race two qualified process opens at same root and terminate first during pending I/O (P11); second receives no write authority until proof old I/O cannot mutate root. Reopen correct incarnation/identity only, stale handle or wrong scope refuses. Repeat volatile profile as separate fixture with no persisted state.

### Applicability and open decisions

No actual host fault claim from synthetic enumeration; no filesystem, transaction decision, or writer authority in testkit.

**Open before D4:** Requires independently qualified OS/filesystem/provider, controlled process and power-loss tools, exact corpus/receipt and observable barrier evidence; all executable tests NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Process crash fixture MUST NOT stand in for storage power-loss qualification. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [91-d1c-crash-evidence-matrix.md](../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [57-restart-checkpoint-and-durability-evidence.md](../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md).

**REQ-5DC56B71087C481E97C8-R159-01.** Process crash fixture MUST NOT stand in for storage power-loss qualification.

**TEST-5DC56B71087C481E97C8-R159-01 (NotRun; verifies REQ-5DC56B71087C481E97C8-R159-01).** Runner kills process with clean retained cached bytes; record process-only evidence and media qualification NotRun.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 165 — Parallel owner-contract reconciliation

Conditional presentation/test contract only. Existing G1-V, D1C-ID1, archive-id1 and protected/remote gates remain unchanged; no new CLI/server/SDK/test selection. Prospective mode3 specific interruption fixture distinguishes accepted reservation-only burn, confirmed terminal, and unverified response/required coverage. Named fault target is not currently selected; use synthetic expected observations and separately qualified actual provider run if later admitted. No physical test or tool executed here.

Controlling design references: [75-d1c-implementation-gates.md](../../docs/implementation/75-d1c-implementation-gates.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [fault_injection.contract.md](../../crates/samueldb-testkit/src/fault_injection.contract.md).

**REQ-5DC56B71087C481E97C8-R165-01.** MUST record allocation-only evidence independently of logical/terminal result and original identity across modeled interruption.

**TEST-5DC56B71087C481E97C8-R165-01 (NotRun; verifies REQ-5DC56B71087C481E97C8-R165-01).** Proposed NotRun: expected reservation witness for ID 2 survives interrupted result, no terminal; compare to observed abstract state that omits burn and reject qualification even with equal rows.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Use frozen original operation identity and the named durable profile fault matrix; distinguish crash boundary from lost transport reply. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [91-d1c-crash-evidence-matrix.md](../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [F11.md](../../docs/implementation/features/F11.md) · [F13.md](../../docs/implementation/features/F13.md) · [F19.md](../../docs/implementation/features/F19.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [416-r085-first-implementation-handoff.md](../../docs/implementation/416-r085-first-implementation-handoff.md).

**REQ-5DC56B71087C481E97C8-R193-01.** Postdecision crash recovery MUST resolve exactly the original operation; predecision no-effect is asserted only where original evidence proves it.

**TEST-5DC56B71087C481E97C8-R193-01 (NotRun; verifies REQ-5DC56B71087C481E97C8-R193-01).** Run crash before durable decision and after durable decision but before reply, compare reopened exact old/new records and decision witness. Replay original resolution twice; no duplicate operation receipt or fake abort on uncertainty. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified D1/D1C exact host writer, barrier, crash/reopen and original ID resolution..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Run Doc91 five mode3 interruption schedules on same sealed starting fixture per independent reset. Process termination/restart and storage barrier are observed events, not mocked success. Host public durable open/read/resolve, never forge owner record. Both original K and candidate locator pinned before fault; no real data. New explicit verification target proposal in existing samueldb-example-embedded manifest: target process_crash, exact relative path ../../tests/fault/process_crash.rs, existing selector d1c-id1 defaults off; use only exact corresponding host normal and test graph from current root/host records (dev testkit and encoding, zero build, no extra owner edges), explicit selected test name; unrelated automatic discovery and mixed profiles excluded. Test invokes public owner and separately frozen oracle; no private-state access. Root/host manifest amendment for this exact target must be explicitly approved.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [91-d1c-crash-evidence-matrix.md](../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [92-d1c-provider-qualification-dossier.md](../../docs/implementation/92-d1c-provider-qualification-dossier.md) · [crash_recovery.contract.md](../integration/crash_recovery.contract.md).

**REQ-5DC56B71087C481E97C8-R195-01.** Crash verification MUST separate known no-submission, burned reservation, unknown decision and resolved terminal outcome; lost reply never authorizes a new operation identity.

**TEST-5DC56B71087C481E97C8-R195-01 (NotRun; verifies REQ-5DC56B71087C481E97C8-R195-01).** NotRun: at H1/F0/E0 cut before reserve; during partial write; after readable reserve with lost barrier; after verified ID2 barrier before TxBegin; after terminal barrier before reply. Independent expected proofs per Doc91: no-submission alone NotAdmitted, proven reserve H2 retained, uncertain terminal unresolved until owner resolve, original terminal receipt exactly once. Record actual barrier, restart mode/StoreID and visible frontier.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** Actual host/provider fault schedule, wider durable profiles and remote operation fault tolerance.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion tests/fault/process_crash.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): VERIFY-EMBEDDED-d1c-id1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-5DC56B71087C481E97C8-R196-01.** Preserve exact approved role tests/fault/process_crash.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-5DC56B71087C481E97C8-R196-01 (NotRun; verifies REQ-5DC56B71087C481E97C8-R196-01).** RV196-APPROVAL: compare exact tests/fault/process_crash.contract.md membership and scope VERIFY-EMBEDDED-d1c-id1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 238 — Actual process interruption candidate

Select `d1c-process-crash-verify` independently and only as the declared process_crash integration target. Its one private test-only fixture attachment is the existing registered `../integration/crash_recovery.rs` helper. The helper's separately selected recovery tests are absent; process/recovery selector union is refused. No ordinary runtime source, new owner edge or provider authority is introduced. The child entry is explicitly ignored in ordinary test enumeration and invoked only by the parent with the exact private fixture path and named cut.

The parent provisions three independently isolated disposable fixture parents. A child using the existing actual private Core/Native/WAL coordinator reaches the named boundary before reserve, after checked original reserve barrier, or after checked private terminal commit before public reply. It marks that boundary and waits. The parent kills the still-live child, requires actual signal 9, rereads exact original selected bytes independently, compares frozen Store.meta/CURRENT.A/manifest and verifies exact typed allocation and terminal history twice. H1/F0/E0 means no reservation submitted; H2/F0/E0 confirms the precise original ID2 burned with unknown disposition; H2/F1/E1 confirms one private exact typed commit and no duplicate effect. No branch publishes or guesses a public original-operation receipt.

Actual process readback uses independently read original file bytes and exact selected history checks because the Platform fixture root cannot currently be safely reconstructed across separate process lifetimes as an inspection-only owner. This is process-death and structural read-only recovery evidence only, not actual cross-process Native fence re-adoption, ordinary writer qualification, new operation permission or physical power-loss durability.

**REQ-5DC56B71087C481E97C8-R238-01.** Parent MUST observe actual termination and exact original selected bytes at the three explicitly implemented interruption boundaries, with no fabricated terminal receipt or power-loss claim.

**TEST-5DC56B71087C481E97C8-R238-01 (NotRun in contract; actual execution evidence recorded separately).** Require a real child killed after each independently named reachable owner boundary; validate signal, unchanged selected bytes, original identity and history twice, no duplicate committed effect. Verify private child entry is excluded from normal execution and only the parent explicitly schedules it.

Remaining gate: two additional original Doc91 schedules (during partial submission and after readable reserve but lost barrier) require an independently reviewed real owner interruption hook; the separate disposable byte-truncation controls are not those schedules. Fresh cross-process Native inspection-only root reconstruction, actual public resolution and receipt, continued writer fencing and physical power-loss qualification remain held.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.


## Revision 239 — All five actual process interruption boundaries executed by selected controller

The exact controller now observes five independently provisioned original child invocations: before reserve; during an original Platform write loop after 80 of 163 required reservation bytes; full 163 readable original bytes with file sync not yet invoked; checked reserve barrier; checked terminal barrier before public reply. Partial and lost-barrier children park inside their original provider invocation, and the parent verifies actual SIGKILL then independently rereads exact selected namespace bytes and compares expected original bytes/history twice. Partial is torn/incomplete and cannot certify H1/H2, abort, ID reuse or current authority. For full readable prebarrier, structural history is ID2 unknown but prior barrier/burn acknowledgement remains unproved. Callback-return controls must leave original uncertain, no adopted root and no catalog/terminal result. This completes the local five-schedule process controller but NOT fresh cross-process Native re-adoption, true media/power-loss evidence, public receipt/resolve or writable recovery.

**REQ-5DC56B71087C481E97C8-R239-01.** Preserve the stated isolated original process verification boundaries and refuse unqualified runtime or receipt promotion.

**TEST-5DC56B71087C481E97C8-R239-01 (NotRun in contract; actual local verification recorded separately).** Run all five actual child process schedules and assert signal 9 plus exact independent readback; actual partial bytes and missing barrier cannot qualify an ordinary result, full fixture history checked twice, original callback-return failure fences root and retained custody. Keep one ignored child entry invoked explicitly by controller only.

### Integrated regression correction

The five subprocess schedules and same-process callback-return checks MUST share a test-only parent-process gate. The integrated default-thread test run observed advisory-lock Busy during initial acquisition while another test was spawning a child. Serialize only these independent fixture operations to prevent transient fork inheritance of an open lock description before exec; never retry, ignore or weaken an actual Native lock refusal. The ignored child entry does not acquire this parent gate. Subsequent evidence must include repeated normal-thread selected Cargo test runs. No production lock behavior or authority changes.


## Revision 240 — Actual cross-process original shared-lock read-only observation

All five actual SIGKILL schedules now acquire an independent descriptor-backed read-only capture of the exclusive disposable namespace while the original live child writer still holds the anchor. Record exact member identities/absence before killing the still-live original child, require Busy before termination, verify actual signal 9, acquire shared lock on captured anchor only after death, and reject late capture with no live original. Verify shared lock excludes a competing exclusive lock probe until all retained observations are released. Actual Native genesis-only readback checks independently known expected Store.meta/CURRENT/man/active bytes and owner structural history twice. Partial submission remains incomplete and no current H1/H2 inferred; readable no-barrier remains structural ID2 unknown, not a durable acknowledgment. Actual disposable negative cases: replaced anchor and root, byte-identical member replacement before first read, newly present formerly absent CURRENT.B, hardlink, wrong expected Store.meta and same-inode changed active content after capture/read. No synchronized readback, MediaTuple, provider-qualified re-open or writer admission. General post-crash current authority, ordinary public resolution, durable receipt, cross-process writable adoption, actual power-loss/unsupported media remain held. The parent exclusively owns and cleans its private fixture; temporary bytes are charged and independent accounting ends with zero held.

**REQ-5DC56B71087C481E97C8-R240-01.** Preserve the stated exact non-adopting selected read-only fixture boundary, refuse unqualified identity/content changes and confer no production provider or writable authority.

**TEST-5DC56B71087C481E97C8-R240-01 (NotRun in contract; actual local evidence recorded separately).** Run the five actual process cuts plus callback-return and all seven retained identity/content negatives; verify before-death Busy, after-death shared-lock exclusion and release, exact bytes/history and zero independent held charge, ordinary recovery tests unchanged.
