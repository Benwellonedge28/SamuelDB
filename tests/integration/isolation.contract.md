---
document_id: "SDB-DOC-E00055B767A07668619B"
title: "Rust contract: tests/integration/isolation.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 17
package_revision: 221
status: "draft"
implementation_status: "not-started"
component: "tests/integration/isolation.rs"
contract_level: 5
design_path: "tests/integration/isolation.contract.md"
implementation_path: "tests/integration/isolation.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E00055B767A07668619B-813FFB0E44","REQ-E00055B767A07668619B-6D2BA34116","REQ-E00055B767A07668619B-R150-01","REQ-E00055B767A07668619B-R150-02","REQ-E00055B767A07668619B-R158-01","REQ-E00055B767A07668619B-R160-01","REQ-E00055B767A07668619B-R164-01","REQ-E00055B767A07668619B-R167-01","REQ-E00055B767A07668619B-R168-01","REQ-E00055B767A07668619B-R170-01","REQ-E00055B767A07668619B-R171-01","REQ-E00055B767A07668619B-R172-01","REQ-E00055B767A07668619B-R193-01","REQ-E00055B767A07668619B-R194-01","REQ-E00055B767A07668619B-R195-01","REQ-E00055B767A07668619B-R218-01","REQ-E00055B767A07668619B-R219-01","REQ-E00055B767A07668619B-R220-GROUP-01","REQ-E00055B767A07668619B-R221-01"]
test_ids: ["TEST-E00055B767A07668619B-A2E94225D0","TEST-E00055B767A07668619B-7014960348","TEST-E00055B767A07668619B-92A28466EA","TEST-E00055B767A07668619B-R150-01","TEST-E00055B767A07668619B-R150-02","TEST-E00055B767A07668619B-R158-01","TEST-E00055B767A07668619B-R160-01","TEST-E00055B767A07668619B-R164-01","TEST-E00055B767A07668619B-R167-01","TEST-E00055B767A07668619B-R168-01","TEST-E00055B767A07668619B-R170-01","TEST-E00055B767A07668619B-R171-01","TEST-E00055B767A07668619B-R172-01","TEST-E00055B767A07668619B-R193-01","TEST-E00055B767A07668619B-R194-01","TEST-E00055B767A07668619B-R195-01","TEST-E00055B767A07668619B-R218-01","TEST-E00055B767A07668619B-R219-01","TEST-E00055B767A07668619B-R220-GROUP-01","TEST-E00055B767A07668619B-R221-01"]
referenced_requirement_ids: ["F12","F13","F76","P099"]
prior_document_sha256: "9de44b870c61e7789c0d65760624fc9528015cd8f32b77651d10b933bfd8ba61"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d03d31b41d1648ade3c92a3d5c33db62a30de04541f18875c7cc56920fc2fa70"
paired_requirement_tests: [{"requirement":"REQ-E00055B767A07668619B-R150-01","test":"TEST-E00055B767A07668619B-R150-01","status":"NotRun"},{"requirement":"REQ-E00055B767A07668619B-R150-02","test":"TEST-E00055B767A07668619B-R150-02","status":"NotRun"},{"requirement":"REQ-E00055B767A07668619B-R158-01","test":"TEST-E00055B767A07668619B-R158-01","status":"NotRun"},{"requirement":"REQ-E00055B767A07668619B-R160-01","test":"TEST-E00055B767A07668619B-R160-01","status":"NotRun"},{"requirement":"REQ-E00055B767A07668619B-R164-01","test":"TEST-E00055B767A07668619B-R164-01","status":"NotRun"},{"requirement":"REQ-E00055B767A07668619B-R167-01","test":"TEST-E00055B767A07668619B-R167-01","status":"NotRun"},{"requirement":"REQ-E00055B767A07668619B-R168-01","test":"TEST-E00055B767A07668619B-R168-01","status":"NotRun"},{"requirement":"REQ-E00055B767A07668619B-R170-01","test":"TEST-E00055B767A07668619B-R170-01","status":"NotRun"},{"requirement":"REQ-E00055B767A07668619B-R171-01","test":"TEST-E00055B767A07668619B-R171-01","status":"NotRun"},{"requirement":"REQ-E00055B767A07668619B-R172-01","test":"TEST-E00055B767A07668619B-R172-01","status":"NotRun"},{"requirement":"REQ-E00055B767A07668619B-R193-01","test":"TEST-E00055B767A07668619B-R193-01","status":"NotRun"},{"requirement":"REQ-E00055B767A07668619B-R194-01","test":"TEST-E00055B767A07668619B-R194-01","status":"NotRun"},{"requirement":"REQ-E00055B767A07668619B-R195-01","test":"TEST-E00055B767A07668619B-R195-01","status":"NotRun"},{"requirement":"REQ-E00055B767A07668619B-R218-01","test":"TEST-E00055B767A07668619B-R218-01","status":"NotRun"},{"requirement":"REQ-E00055B767A07668619B-R219-01","test":"TEST-E00055B767A07668619B-R219-01","status":"NotRun"},{"requirement":"REQ-E00055B767A07668619B-R220-GROUP-01","test":"TEST-E00055B767A07668619B-R220-GROUP-01","status":"NotRun"},{"requirement":"REQ-E00055B767A07668619B-R221-01","test":"TEST-E00055B767A07668619B-R221-01","status":"Pass"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified selected serializable isolation and snapshot visibility semantics."}
r194_review: {"disposition":"D4 scoped documentary handoff for inherited G1-V and Q0 read verification only; runtime NotRun","remaining_gate":"Broader roles remain outside this scoped D4: Generic serializable, distributed reads, unapproved operator compositions and remaining query scopes. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute."}
approved_design_scopes: ["G1-V and Q0 read verification: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/integration/isolation.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/integration/isolation.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F12](../../docs/implementation/features/F12.md), [F13](../../docs/implementation/features/F13.md), [F76](../../docs/implementation/features/F76.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Isolation history oracle, optimistic and qualified locking modes: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Write skew and empty-predicate phantom fail legal serialization; read-your-writes and long snapshot are explicit.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Native concurrency acceptance (R061)

Use explicit safe synchronization phase hooks, not sleeps. Baseline G1-V/D1C: pause W in private staging or qualified persistence, let independent R0 traverse its pinned old version, release W, require R1 sees new complete state while R0 still sees old. Second writer must be rejected in a one-writer profile, not queued invisibly as a different operation. Concurrent-writer candidate: stage two disjoint updates from the same cut, prove simultaneous private staging and both may serialize without lost effects; then overlap writes to same key, at most one commits from unchanged base. Test serializable write skew, empty-range phantom (insert 25 into [20,30)), and journal-pin expiry: fail unsafe decision before terminal. Force lost reply only after independently proven durability and resolve same identity exactly once. Target-specific type/thread traits only advertise when compile/runtime evidence exists.

## Fenced shared-to-exclusive lock conversion (R076)

Two roots retain shared locks and request X on the same key. Existing deterministic victim order chooses one, and survivor gets X only after known release. A sole holder does not create a self-cycle. No premature visibility caused by releasing S during upgrade.

## Independent integration oracles (R082)

Hold an eligible stable snapshot over two writes of the same row, then compare old reader, fresh reader and any admitted snapshot-consistent cursor independently. An admitted weaker isolation mode cannot be labeled serializable. Register exact history order in fixture rather than relying on thread sleep.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M42-011](../../docs/implementation/414-r083-master-clause-contract-audit.md#m42-011), [M50-005](../../docs/implementation/414-r083-master-clause-contract-audit.md#m50-005).

Hold a long reader at cut S where k=1, then publish k=2 and k=3 and request authorized cleanup. Before pin expiry the reader still sees 1 or explicitly refuses if separately revoked; it must not drift to latest. At expiry it cannot resume with the prior pin. After all children drain, verify the accounting charge returns once and old history is still retained where independent recovery or governance pins require it.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M36-016](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m36-016), [M38-010](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m38-010), [M39-014](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-014).

Bind independently admitted typed predicates through distinct frontend adapters to the same descriptor and compare MVCC visibility at identical verified cut. Language spelling may differ but identical bound semantics cannot select different versions. MVCC must not interpret source-language syntax; an unavailable historic cut refuses rather than rebinding the adapter to latest.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

In LV3 pin A immediately before kth writer switches root and B after switch. Store exact wide key 9007199254740993, price 12.30; A sees Missing, B sees normalized Decimal 12.3, writer sees Staged until publication. Advance again and prove A unchanged. Report barrier ordering, each snapshot's frontier/catalog epoch, and exact typed payloads.

## Paired interface R091 · L04

[Integration rule L04](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l04) · [Counterpart](../../tests/integration/kv_cas_and_pinned_range.contract.md).

L04 snapshot half paired with KV continuation: pin C with b=1,c=2; then replace c=3 and delete b at C+1. Old authorized reader retains original tuples and cut, while expired pin cannot restart at latest or return successful empty. Emit old/new cut, data and pin lifetime.

## Paired interface R093 · V01

[Integration rule V01](../../docs/implementation/424-r093-complete-cross-module-handoff.md#v01) · [Counterpart](../../examples/relational/src/main.contract.md).

V01 snapshot oracle half: gate readers R1 before and R2 after LV3 root swap on authoritative embedded typed route, not relation parser. Independent reference records exact frontiers 1 and 2 with shared catalog epoch 1, and the old row set empty while the new set contains exact Integer 9007199254740993 and Decimal 12.3. Expiry of R1 yields refusal rather than silently returning R2 contents. Emit typed row identity and admitted snapshot evidence separately.

## Implementation acceptance R094-TESTS-06

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A06 condition: G1-V genesis visible to R0, items DDL candidate publishes frontier 1 epoch 1, R1 can admit items. Interrupt R0's pending pages at session close before using same logical label to create R2. No R0 release to R2; R2 observes new epoch only under fresh owning pin. Return preexisting unsupported/not-bindable R0 scope outcome versus fresh admitted R2, with exactly-once release of R0 charge after child drain.

## End-to-end schedule R098-V01-3

[Implementation schedule V01](../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#v01) · [Step 1](../../crates/samueldb-testkit/src/database.contract.md#end-to-end-schedule-r098-v01-1) · [Step 2](../../crates/samueldb-testkit/src/fault_injection.contract.md#end-to-end-schedule-r098-v01-2). Documentary acceptance only; not executed.

V01 independent observable: at matched hook compare old reader, new reader and independent J scope. Old R remains empty; pre-switch cancellation produces no new value/frontier; post-switch cancellation yields exact tuple at frontier 2 and CommittedVolatile. J never rebinds borrowed I handle and its pin count remains unchanged on refusal. Emit read cuts, typed observations, scope denials and zero durable receipts.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R098-V01-3 pair fixed G1-V build with old reader I at prior cut, separate store J and matched pre/post-switch cancellation hooks. Compare exact wide typed tuple only at I frontier 2, old view untouched, and J cannot borrow I's handle. Absence of either exact root-switch or pin-count observer is Incomplete, not proof derived from empty unauthorized output.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Wire to samueldb-storage-memory/src/snapshot.rs pin acquisition and samueldb-mvcc/src/visibility.rs where the admitted implementation consumes it; use the existing LV2/LV3 reference cuts from testkit/fixtures rather than synthesizing a second MVCC policy. Sequence old pin→writer publication→fresh pin and let first-build reviewer consume exact cut evidence. Missing current cut or counted retention hook blocks qualified isolation evidence, not a reason to add a public pin setter.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R098-V01-3: cancellation before root switch and foreign I-handle at J each refuse without frontier/pin increase; reached pair skew or change under old pinned reader is Fail. Missing old/new cut or publication hook makes Incomplete, not volatile readiness. Preserve fixture and exact typed tuple oracle, release counted readers only after child drain, rerun fresh in-process identities under same profile.

## Master clause reconciliation R117 M42-010

[Pinned master clause M42-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2849-L2849) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m42-010). Reviewed-partial; design only, runtime NotRun.

Snapshot fixture owner admits R0 at genesis, R1 after catalog create and R2 after data publication; independently verify R0 cannot bind items, R1 binds empty relation and R2 sees exact typed tuple. Race reuse of R1's continuation under R2: qualified failure must not silently select latest. Capture incarnation/frontier/catalog epoch and observation per reader; merely counting distinct rows does not establish snapshot visibility.

## Release qualification relevance R122

[Named release boundaries](../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Required G1-V counted immutable snapshots and exclusive writer semantics with independent LV2/LV3/LV6 evidence. Without observed old cut, fresh cut, changed-overlay/foreign-cursor refusal or last drain, prohibit local isolation signoff; no live-fallback cursor. Concurrent writer LOCAL-OCC1, lock conversions and distributed serializability are later modes requiring their own capability and evidence.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use G1-V read pin and acquire/close observations from samueldb-storage-memory/src/snapshot.rs, with separately qualified policy semantics in samueldb-mvcc/src/visibility.rs if selected. Independent expected old/new rows are not scopes or handles. Missing admissible original cut cannot use latest or read backing store directly to make expected data pass; unobserved last-pin cleanup leaves Incomplete.

## Implementation evidence packet R131

[Packet instructions and review order](../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK10 independent snapshots: R0 pins genesis before create, R1 pins after relation creation and before put, then R2 pins after put at frontier 2. Compare no relation in R0 scope, empty authorized relation in R1 and exact wide-key row only in R2. Retain acquisition order, typed result and admitted epochs without using mutable current catalog as expected historical oracle. Process discard creates fresh genesis, not time travel. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L111: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L87: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L1: Rust contract: tests/integration/isolation.rs | Review section |
| Concurrency | L1: Rust contract: tests/integration/isolation.rs | Review section |
| Scalability | L13: literal candidate | Review context |
| Determinism | L33: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L93: Failure decisions R115 | Review section |
| Serialization | L23: literal candidate | Review context |
| Compatibility | L31: Fenced shared-to-exclusive lock conversion (R076) | Review section |
| Observability | L81: Implementation sign-off evidence R106 | Review section |
| Testing | L1: Rust contract: tests/integration/isolation.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L39: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E00055B767A07668619B-813FFB0E44 | 12 | requirement_group |
| REQ-E00055B767A07668619B-6D2BA34116 | 17 | requirement_group |
| TEST-E00055B767A07668619B-A2E94225D0 | 22 | evidence_group |
| TEST-E00055B767A07668619B-7014960348 | 81 | evidence_group |
| TEST-E00055B767A07668619B-92A28466EA | 117 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

History oracle supplies bounded deterministic schedule of admitted readers/writers and exact comparator keys. Record snapshots, read sets/intervals, live writer decisions and resource/pin evidence against independent history; it does not impose isolation semantics itself.

Controlling and related design paths: [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [87-g1v-resources-errors-and-cv1.md](../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [403-r062-native-concurrent-writer-profile.md](../../docs/implementation/403-r062-native-concurrent-writer-profile.md) · [02-core-api-identities.md](../../docs/implementation/02-core-api-identities.md) · [conflict.contract.md](../../crates/samueldb-mvcc/src/conflict.contract.md) · [visibility.contract.md](../../crates/samueldb-mvcc/src/visibility.contract.md) · [isolation.contract.md](../../crates/samueldb-transaction/src/isolation.contract.md).

### Normative behaviour and paired verification

**REQ-E00055B767A07668619B-R150-01.** MUST show base G1-V one active serializable writer and concurrent immutable readers; a required stronger or different isolation cannot silently degrade. Reader cut acquired with catalog epoch and frontier together; staged writes visible only to same writer.

**TEST-E00055B767A07668619B-R150-01 (NotRun; verifies REQ-E00055B767A07668619B-R150-01).** R0 pins root after CreateKV, W begins and stages Put key 27; W2 Busy. R0 not found. W publishes, R1 sees 27 while R0 not found. Request concurrent writer or snapshot write isolation in G1-V; explicit refusal, unchanged owner handles.

**REQ-E00055B767A07668619B-R150-02.** MUST exercise LOCAL-OCC1 only after separate profile admission, comparing complete interval evidence, including negative/limited reads, to independent conflict oracle. Same final values or net absence do not prove no intervening conflict.

**TEST-E00055B767A07668619B-R150-02 (NotRun; verifies REQ-E00055B767A07668619B-R150-02).** At S, scan [20,30) LIMIT 1 yields 27 then close cursor; W1 stages disjoint write, W2 inserts 24 before W1 validation. W1 conflicts under complete journal. Control W2 inserts 30: that exact bound alone not conflict. Same key absent→present→absent between S,H still conflicts. No durable outcome inferred absent proof.

### Applicability and open decisions

Testkit owns history and evidence, not allocator, MVCC retention, coordinator or lock arbitration. LOCAL-OCC1 optional and must not change base semantics.

**Open before D4:** Requires actual transaction implementation, profile-target activation, independent history oracle and deterministic fault scheduler; NotRun.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

### Completed page versus discarded response
Use the typed comparator and complete-page grant exercised by LV6. A staged private page is not a public result; the observer must establish its final release/linearization relative to the same instance close or scope fence. Without a completed-page witness preceding the fence, refuse and discard private output, do not return a prefix or advance cursor. For an already complete page, retain the previously linearized result; its continuation does not authorize a new operation once fenced. Avoid timing assertions based on sleeps.

Controlling design references: [iterator.contract.md](../../crates/samueldb-storage-api/src/iterator.contract.md) · [backpressure.contract.md](../../crates/samueldb-resource/src/backpressure.contract.md) · [store.contract.md](../../crates/samueldb-storage-memory/src/store.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-E00055B767A07668619B-R158-01.** An isolation fixture MUST distinguish private page production from authorized complete-page release at the fence.

**TEST-E00055B767A07668619B-R158-01 (NotRun; verifies REQ-E00055B767A07668619B-R158-01).** NotRun: hold Scan [-1,256] at its final page release barrier with selected keys -1,2,256 and capacity two. Fence first; assert private page discarded and no cursor. In a distinct run release page [-1,2] first, then fence; verify original page remains valid evidence, continuation refusal and no newer rows.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Mode3 single writer with standalone allocation reserve and immutable read cuts. Reservation alone never moves catalog/frontier and writer remains exclusive; a pinned reader cannot see a proposed uncommitted descriptor. This is a distinct planned mode3 verification branch using existing named source target and actual public adapter; existing G1-V and mode2 observations remain independently scoped.

Controlling design references: [67-g2-durable-golden-vectors.md](../../docs/implementation/67-g2-durable-golden-vectors.md) · [70-d1c-typed-embedded-profile.md](../../docs/implementation/70-d1c-typed-embedded-profile.md) · [75-d1c-implementation-gates.md](../../docs/implementation/75-d1c-implementation-gates.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-E00055B767A07668619B-R160-01.** ID1 isolation fixture MUST preserve independent H and logical frontier/epoch and reject a second writer until first decision/fence is settled.

**TEST-E00055B767A07668619B-R160-01 (NotRun; verifies REQ-E00055B767A07668619B-R160-01).** NotRun: hold genesis reader, qualify reservation ID2 and pause before terminal; H2/F0/E0. Old reader sees no items, contender Busy, later commit advances only F/E once; prior pin unchanged.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

Scope: proposed G1-V typed native reference-only read qualification, no actual engine evidence. Legacy SQL0/SDL0 and non-reference providers remain separate. No new target, file, dependency, or default feature.

Controlling design references: [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [100-sql0-goldens-and-conformance.md](../../docs/implementation/100-sql0-goldens-and-conformance.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-E00055B767A07668619B-R164-01.** MUST keep scan, predicate, projection and complete release tied to the original coherent snapshot, retaining the authorized pin through result assembly. No implicit read restart on stale advisory evidence.

**TEST-E00055B767A07668619B-R164-01 (NotRun; verifies REQ-E00055B767A07668619B-R164-01).** NotRun: Pin S1 with ID 2 and replace it at S2. Typed read under S1 returns original qualifier/value; a stale alternate candidate cannot return S2.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V-Q0 prospective design only. Do not change selected source paths, features, graph, API authority, formats, or earlier cells. Use the already declared isolation integration target under distinct Q0 invocation exact host. Independent expected snapshot keys/projections and owner ordering captured separately from Query output. Test gate before/after transfer using deterministic eligible owner observation points outside the lock. No addition of runtime fixture hooks, no counterfeit proof or mock adapter qualification; absence of authorized hook is Blocked/NotRun, not complete. Retain separately selected G1-V and ID1 branches.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [policy_barrier.contract.md](../../crates/samueldb-query/src/execution/policy_barrier.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md).

**REQ-E00055B767A07668619B-R167-01.** MUST observe both gate orders relative to live local scope and prove no partial output / wrong cut in the refusal case.

**TEST-E00055B767A07668619B-R167-01 (NotRun; verifies REQ-E00055B767A07668619B-R167-01).** Proposed NotRun: original read S1 with two eligible rows; allow qualified Last/Drained. Scope fence before gate yields zero visible rows, transfer first yields only S1 projection and no later scope effect. Wrong root same values is a negative control.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Prospective SQL0-Q0 / sql0-q0 only, distinct opt-in adapter over the existing qualified Q0 borrowed read. No change to earlier SQL0 vectors or native Q0 scope, no independent source/transaction/provider authority, activation or runtime result. Use only an independently selected existing eligible verification target under explicit SQL0-Q0; no new target from this contract. Compare native typed Q0 and admitted textual projection at the identical authorized read cut, with independently authored AST/expected typed rows and actual owner observations separate. Unsupported/malformed text or descriptor refusal leaves original Read untouched and starts no new scan/read. Action at final scope fence uses existing sanctioned owner ordering, not caller mutable End while borrowed capability is live.

Controlling design references: [100-sql0-goldens-and-conformance.md](../../docs/implementation/100-sql0-goldens-and-conformance.md) · [07-query-runtime-and-indexes.md](../../docs/implementation/07-query-runtime-and-indexes.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md).

**REQ-E00055B767A07668619B-R168-01.** MUST prove parsed frontend does not obtain a second read, alter the pinned relation descriptor or bypass final Q0 owner gate.

**TEST-E00055B767A07668619B-R168-01 (NotRun; verifies REQ-E00055B767A07668619B-R168-01).** Proposed NotRun: keep read S1 pinned while described later S2 has newer row, use text and matching native independent expectations against S1; text referring to other relation refuses before scan. Fence before transfer exposes zero result even when source fields already buffered.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate proposed SQL-J1-local / sqlj1-local reference candidate only. Preserve legacy SQL-J1 and original J/JN case IDs, SQL0-Q0, SDL-Q0 and one-relation Q0 graph and semantics. No runtime/source or fixture execution evidence; no new target or dependency. Use an existing isolation fixture target only if separately approved for exact sqlj1-local host cell. Independently record stable parent/cut and distinct left/right role/iteration proof even on same-object alias self-join. Publish later right row via authorized synthetic writer and rerun only in separately admitted new Read; earlier in-flight right iterations remain pinned to old cut. Final local owner gate orders transfer and scope fence; no counterfeit role or ordinary mutable End under an active borrowed port.

Controlling design references: [104-sqlj1-goldens-and-qualification.md](../../docs/implementation/104-sqlj1-goldens-and-qualification.md) · [101-sqlj1-dialect-and-binding.md](../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md).

**REQ-E00055B767A07668619B-R170-01.** MUST prove same parent/immutable cut and distinct logical role identity for all right reopens before final transfer.

**TEST-E00055B767A07668619B-R170-01 (NotRun; verifies REQ-E00055B767A07668619B-R170-01).** Proposed NotRun: under S1 observe LJ-Cut plus same-object LJ-Self controls; new right ID9 absent. Substitute same-byte right evidence from a previous iteration or alternate identity and require refusal without prefix.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Proposed typed G1-V-AGG0 / agg0-global only, one already authorized immutable volatile relation and existing owner read/transfer boundary. No syntax, WHERE, grouping, sort, DISTINCT, index, alternate plan, spill or parallel reduction. Preserve existing Q0, SQL/SDL/join, earlier formats and profile qualification; no new target, runtime enablement or actual qualified fixture. Use an existing integration fixture only when separately selected for agg0-global. Admit one exact authorized original snapshot, independently seed/output AGG-R1, and publish a later authorized record on a separate owner scope before final source advance. Original result excludes later record; no reopen, inferred missing data, authorization bypass or automatic scalar result on partial evidence. Demand complete source, drain and current final scope independently of small output size. Frontend/advisory-index/join cases remain distinct.

Controlling design references: [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [aggregation.contract.md](../../crates/samueldb-query/src/execution/aggregation.contract.md) · [07-query-runtime-and-indexes.md](../../docs/implementation/07-query-runtime-and-indexes.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-E00055B767A07668619B-R171-01.** MUST bind all requested aggregates to one complete original authorized source and final owner order, without reading later committed rows.

**TEST-E00055B767A07668619B-R171-01 (NotRun; verifies REQ-E00055B767A07668619B-R171-01).** Proposed NotRun: at already pinned [3,Null] expected [SUM=3,COUNT*=2,COUNT(x)=1,SUM=3]; later write x=9. Original result remains unchanged; unsupported source or scope fence before gate yields no row.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Proposed local typed GROUP0 / agg0-grouped only; one authorized original immutable G1-V relation and one exact nullable BigInteger grouping key. No SQL/SDL text, WHERE, HAVING, caller ORDER/sort, alternate comparator, parallelism, index, spill, or more than one grouping key. Key ordering is intrinsic output semantics, not an admitted sort operation. Preserve agg0-global, Q0 and other earlier profiles; no new target/format or actual evidence. Only if existing verification target independently selected, observe grouped request pinned to one complete owner cut. A later authorized writer may add a smaller signed key and another NULL row; old group rows, key order and counts remain bound to original cut, no newer provider snapshot or false empty. Final scope invalidation uses existing owner gate and can withhold result after complete private groups; no caller-visible prefix or replacement Read.

Controlling design references: [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [aggregation.contract.md](../../crates/samueldb-query/src/execution/aggregation.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-E00055B767A07668619B-R172-01.** MUST observe exact original scope and no borrowed Read rebind from a later head, even where newer group keys would change order.

**TEST-E00055B767A07668619B-R172-01 (NotRun; verifies REQ-E00055B767A07668619B-R172-01).** Proposed NotRun: use G0-EXACT at C1, publish new smaller key and NULL row at C2 before last page; old result remains exact C1. In fence-first variant result absent despite valid private C1 vectors.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Record full read/write sets and an independent legal serial-order oracle; transaction success is not enough. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F12.md](../../docs/implementation/features/F12.md) · [F13.md](../../docs/implementation/features/F13.md) · [F76.md](../../docs/implementation/features/F76.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md).

**REQ-E00055B767A07668619B-R193-01.** Two transactions with dependency cycle MUST not both report accepted serializable outcomes.

**TEST-E00055B767A07668619B-R193-01 (NotRun; verifies REQ-E00055B767A07668619B-R193-01).** Initial a=b=1; T1 reads b=1 then sets a=0, T2 reads a=1 then sets b=0. Assert no two successful serializable commits yielding a=b=0. Compare each own-write view and outside snapshot independently before final publication. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified selected serializable isolation and snapshot visibility semantics..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

Under g1-v run LV3/LV4/LV6: single writer, immutable reader cut and scoped cursor. Under separate q0-reference select only its exact typed one-read Scan/Filter/Project case, with original pinned cut and independent transfer/cancel evidence. SQL0-Q0, SQL-J1, AGG0 and GROUP0 use existing distinct selected branches; no combined selector or broad serializable isolation guarantee. Existing package target is samueldb-example-embedded, explicit integration name isolation, manifest-relative ../../tests/integration/isolation.rs. No new member, target or direct edge is introduced: reuse the exact per-feature graph in the root and host manifest, the existing verification-only dev dependencies testkit and encoding, zero build edges, no default/all-features. In this target only the named case branch is selected under its corresponding already approved profile; unrelated optional cases remain excluded or explicitly Unsupported as their controlling contracts require. Public owner API is the exercised entry; never private owner state mutation. Capture expected and observed evidence separately, record actual source/lock/target/config/feature hashes and exact graph before any future run. Missing observation is incomplete, not pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [executor.contract.md](../../crates/samueldb-query/src/execution/executor.contract.md).

**REQ-E00055B767A07668619B-R194-01.** An admitted read MUST retain its original immutable cut and prevent stale or cross-scope cursor or row publication.

**TEST-E00055B767A07668619B-R194-01 (NotRun; verifies REQ-E00055B767A07668619B-R194-01).** NotRun: create rows Integer keys -1,2,256; page capacity 2 has [-1,2] then [256]; use cursor with foreign Read or changed write overlay and require refusal. In separate q0-reference S1 with exact eligible rows [-1,2] then newer S2 row 3, verify projected S1 results only at successful transfer; scope fence before transfer yields zero rows, transfer first preserves only S1. In each, independent key table, original root identity, writer contention/ownership and gate trace; no later root substitution.

**Design handoff disposition:** D4 scoped documentary handoff for inherited G1-V and Q0 read verification only; runtime NotRun.

**Remaining gate:** Broader roles remain outside this scoped D4: Generic serializable, distributed reads, unapproved operator compositions and remaining query scopes. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion tests/integration/isolation.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): G1-V and Q0 read verification. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-E00055B767A07668619B-R195-01.** Preserve the approved role boundary for G1-V and Q0 read verification; do not use its documented handoff to widen the component or assert execution.

**TEST-E00055B767A07668619B-R195-01 (NotRun; verifies REQ-E00055B767A07668619B-R195-01).** RV195-APPROVAL-isolation.contract.md: verify this exact role against Rev194 scope membership G1-V and Q0 read verification; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 218 — local SQL0-Q0 implementation candidate

Under the existing isolation target and explicit sql0-q0 selector, test a real local registered Q0 adapter using the four R168 independently authored seed rows at a fixed pinned read. SQ0-A checks precedence and exact ordered integer/text projection; SQ0-B checks rational typed parameter and reversed projection; SQ0-C requires fully drained empty result for comparison to NULL. Historical cut excludes the wide key. Refusal tests compare malformed, valid out-of-profile, unauthorized field, absent name, exact-type mismatch and short budget; no partial result or lost charges. A synthetic test-only pre-transfer observer binds real Q0 EOF/drain to a cancellation race on the same Read; successor uses the original retained read, not a new owner. No provider replacement, no new host graph or target.

**REQ-E00055B767A07668619B-R218-01.** MUST preserve the exact R168 local bridge and original independent header scope.

**TEST-E00055B767A07668619B-R218-01 (NotRun; verifies REQ-E00055B767A07668619B-R218-01).** Run actual_sql0_exact_goldens_projection_and_historical_cut, actual_sql0_refusals_are_atomic_and_hidden_names_indistinguishable, and actual_sql0_cancel_after_complete_drain_refuses_and_restores_custody in the existing isolation target. Assert exact typed order and values, native refusal codes, resource restoration, terminal cancellation after actual prepared candidate, successor and authoritative original close. Detailed evidence recorded separately.

**Independent local evidence (Pass, three actual new named tests):** native locked offline SQL0-Q0 isolation target passed all 5 named tests (2 prior + 3 SQL0-Q0). All SQ0-A/B/C ordered values matched independent expectations, plus exact normalized decimal/text quoted-name and typed nullable-argument checks, old pin without wide key, valid later other relation name and absent relation equal outward denial, hidden/absent field equal code/phase/disposition, wrong expected stable relation and foreign parser-ledger refusal. Short original grant typed error/refusal wins before member reservation; valid request at same extent fails ResourceExhausted; all exact held custody restored. Predispatch and actual after-complete-drain cancellation refuse, preserve original borrowed Read for subsequent full result, and leave exact held charges unchanged. Ordinary G1-V/Q0 each passed both prior isolation cases. Other profiles and hosted CI remain NotRun.


## Revision 219 — approved exact typed global aggregate local candidate

Under explicit agg0-global the existing isolation target assembles the exact distinct registered aggregate adapter, real immutable relation and private original scan/gate. Tests seed rows through original typed host and use independent typed expected output for count and exact arithmetic, including empty/all-null/old cut/current cut, repeated reducers and 2^100 cancellation to exact zero. Check separate aggregate permission facts, projection-only denial, aggregate-only ordinary projection denial, hidden/absent field and object refusal, wrong sum domain, short preflight grant, actual mid-page and after-drain cancellation, result-first transfer custody and unavailable/regressing clock or pending close refusing after drain. No test creates an alternate evaluator/provider/source or receives raw candidate rows outside the gate. Existing G1-V/Q0/SQL isolation remains distinct.

**REQ-E00055B767A07668619B-R219-01.** MUST preserve original independently approved owner boundaries and establish exact local R171 behavior only.

**TEST-E00055B767A07668619B-R219-01 (NotRun; verifies REQ-E00055B767A07668619B-R219-01).** Run the nine actual_agg0_* named tests in this existing test source under explicit agg0-global, assert owner-specific exact values/descriptors/authorization/resource/cancellation and current gate effects, independently observe original read continuation or close only after release. Actual results recorded separately.

**Local observed evidence (Pass, nine actual named AGG0 tests):** all 11 selected isolation tests passed (including two earlier baseline cases). Golden empty/all-null/historical/live results, repeated SUM and position descriptors, ±2^100 exact zero plus Decimal CountField, every explicit permission refusal before insufficient physical-member grant, actual ordinary Q0 against aggregate-only policy denied, hidden fields/hidden existing relation vs absent equal refusal, invalid Sum type, short budget and same-read continuation; genuine predispatch, live-page, after-drain cancellation, transfer-first receiver custody through read End/Close, unavailable/regressing clock or pending Close before sole gate; wrong static reviewed wrapper class both directions denied with zero outstanding leases and exact hold restoration. Independent calibrated work exhaustion immediately below passing budget after observed actual first nonterminal page returned ResourceExhausted and no result; exact subsequent grant succeeded with held custody restored. This late-work observation does not identify which later individual allocation failed, and standalone specific descriptor/accumulator failure controls remain separately qualified; broader implementation/hosted status NotRun.


## Revision 220 — Separate native GROUP candidate

**REQ-E00055B767A07668619B-R220-GROUP-01.** Five distinct GROUP0 tests under explicit opt-in preserve separate Security field/disclosure authority and original pinned source. Test exact sorted numeric and NULL-last groups, group table full versus repeated key update, wide key/sum, permission matrix, matched hidden/absent capacity and cancellation schedules; complete output only through inherited gate.

**TEST-E00055B767A07668619B-R220-GROUP-01 (scoped executed evidence; full inherited acceptance remains NotRun; verifies REQ-E00055B767A07668619B-R220-GROUP-01).** Five actual new GROUP0 tests plus two inherited passed; observed 351 exact hidden/absent error/work/refund pairs and real mid-source, pre-transfer cancellation and transfer-won custody.

Prior design and broad maturity remain unchanged.


## Revision 221 — actual local SQL-J1 selected host

**REQ-E00055B767A07668619B-R221-01.** The actual sqlj1-local tests MUST build the real matching Registry/Core/Security/Transaction/Query/Memory graph, create the documented two typed relations and explicit role rights, compare exact stable left/right-PK order, ON residual separately from WHERE, qualified descriptor/NULL provenance, original pinned snapshot across a writer during physical scan, self-join distinct roles, typed parameter and projection-only, refusal of wrong relation/role, broader clauses, incompatible domains and short grants. Resource testing MUST keep identical held amounts and work/error observations across denied two distinct hidden versus two distinct absent field spellings; four cancellation schedules must retain original ownership, discard private results before transfer or accept actual transfer-won only once. No mock authority, hosted status, or unimplemented wider SQL claims.

**TEST-E00055B767A07668619B-R221-01 (Pass; verifies REQ-E00055B767A07668619B-R221-01; scoped synthetic local runtime only).** Six actual isolation tests passed: actual_sqlj1_lj1_to_lj6_exact_order_null_extension_and_same_cut, actual_sqlj1_self_join_different_roles_and_replay_refusal, actual_sqlj1_role_denials_even_empty_left_and_broader_refusal, actual_sqlj1_cancellation_keeps_one_original_transfer_and_restores_backing, actual_sqlj1_typed_slot_projection_and_budget_refusals, actual_sqlj1_distinct_hidden_absent_pairs_keep_equal_budget_and_custody. Equal error/consumed WorkUnits and checked held restoration verified across 702 matched budget pairs; real newer right row was committed while previous source open but became visible only to new read; selected complete local source fixture evidence only. Historical broader statuses remain unchanged.


## Revision 237 — exact selected native implementation handoff

Relocate the existing complete SQL-J1-local-only verification module without changing its six actual test bodies to exact approved model_interoperability integration target. Other isolation modules remain byte-preserved; execute both chosen targets separately, never count moved checks twice.

**REQ-R237-TESTS-INTEGRATION-ISOLATION-RS-01.** Preserve the scoped owner obligation above, fail closed on mismatched supplied identity or graph, and do not promote fixture evidence to live authority.

**TEST-R237-TESTS-INTEGRATION-ISOLATION-RS-01 (NotRun pending independent release qualification).** Validate exact selected graph and real local scoped fixture output; verify incompatible selection or input refuses without authoritative result. Actual selected native execution evidence is tracked separately from design status.
