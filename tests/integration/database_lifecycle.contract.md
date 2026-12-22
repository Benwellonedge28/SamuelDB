---
document_id: "SDB-DOC-9D01315AEE2A1553FDA7"
title: "Rust contract: tests/integration/database_lifecycle.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 195
status: "draft"
implementation_status: "not-started"
component: "tests/integration/database_lifecycle.rs"
contract_level: 5
design_path: "tests/integration/database_lifecycle.contract.md"
implementation_path: "tests/integration/database_lifecycle.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9D01315AEE2A1553FDA7-813FFB0E44","REQ-9D01315AEE2A1553FDA7-6D2BA34116","REQ-9D01315AEE2A1553FDA7-R149-01","REQ-9D01315AEE2A1553FDA7-R149-02","REQ-9D01315AEE2A1553FDA7-R158-01","REQ-9D01315AEE2A1553FDA7-R160-01","REQ-9D01315AEE2A1553FDA7-R193-01","REQ-9D01315AEE2A1553FDA7-R194-01","REQ-9D01315AEE2A1553FDA7-R195-01"]
test_ids: ["TEST-9D01315AEE2A1553FDA7-A2E94225D0","TEST-9D01315AEE2A1553FDA7-DD3503CFD1","TEST-9D01315AEE2A1553FDA7-R149-01","TEST-9D01315AEE2A1553FDA7-R149-02","TEST-9D01315AEE2A1553FDA7-R158-01","TEST-9D01315AEE2A1553FDA7-R160-01","TEST-9D01315AEE2A1553FDA7-R193-01","TEST-9D01315AEE2A1553FDA7-R194-01","TEST-9D01315AEE2A1553FDA7-R195-01"]
referenced_requirement_ids: ["F01","F03","F20","P099"]
prior_document_sha256: "b925f1ea4aa00488a6daeaee457c6fca88bc8c3dc4eca39261465178b243868f"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3d2d10cce8b76f1c494c790799cfb4d6d198a19e25ff336eafb022dd29ba3d0a"
paired_requirement_tests: [{"requirement":"REQ-9D01315AEE2A1553FDA7-R149-01","test":"TEST-9D01315AEE2A1553FDA7-R149-01","status":"NotRun"},{"requirement":"REQ-9D01315AEE2A1553FDA7-R149-02","test":"TEST-9D01315AEE2A1553FDA7-R149-02","status":"NotRun"},{"requirement":"REQ-9D01315AEE2A1553FDA7-R158-01","test":"TEST-9D01315AEE2A1553FDA7-R158-01","status":"NotRun"},{"requirement":"REQ-9D01315AEE2A1553FDA7-R160-01","test":"TEST-9D01315AEE2A1553FDA7-R160-01","status":"NotRun"},{"requirement":"REQ-9D01315AEE2A1553FDA7-R193-01","test":"TEST-9D01315AEE2A1553FDA7-R193-01","status":"NotRun"},{"requirement":"REQ-9D01315AEE2A1553FDA7-R194-01","test":"TEST-9D01315AEE2A1553FDA7-R194-01","status":"NotRun"},{"requirement":"REQ-9D01315AEE2A1553FDA7-R195-01","test":"TEST-9D01315AEE2A1553FDA7-R195-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified chosen lifecycle profile and actual target handle ownership."}
r194_review: {"disposition":"D4 scoped documentary handoff for inherited G1-V lifecycle verification only; runtime NotRun","remaining_gate":"Broader roles remain outside this scoped D4: D1C-ID1 and every other closure branch remain independently qualified. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute."}
approved_design_scopes: ["G1-V lifecycle verification: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/integration/database_lifecycle.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/integration/database_lifecycle.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../docs/implementation/features/F01.md), [F03](../../docs/implementation/features/F03.md), [F20](../../docs/implementation/features/F20.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Public embedded/native lifecycle caller: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Open cold and negotiate before ready, reject durable volatile, enforce close and foreign/stale handle safety.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V implementation fixture: deterministic lifecycle schedules

**Revision 060 acceptance contract.** This fixture runs solely against the explicitly volatile, in-process profile. The test adapter controls an injected monotonic clock, an allocation/grant observer and scheduling pauses at private stage, immediately before root publication and immediately after root publication. Never expose those hooks as production admission controls. Use deterministic event traces with semantic result tags; a timed sleep, raw thread scheduling result, or elapsed benchmark is not proof.

| Case | Controlled event order | Required assertion |
|---|---|---|
| LV-G0 no accidental durable path | Request durable-only, then separately admit explicit volatile profile | First attempt fails with no handle, storage-open call, receipt or residual reservation; second instance starts empty at frontier/catalog 0. |
| LV-G1 fail a staged edit | Begin one writer, stage valid row A, reject malformed row B, inspect writer, commit | A remains visible only to its writer until root publication; invalid B appears nowhere. One resulting root/frontier step. |
| LV-G2 cancel before/after switch | Deliver cancel before the final monotonic publication check, then in another run after authoritative root switch | First run has no new frontier and no residual writer/scratch; second returns original CommittedVolatile coordinate. Neither yields any durable outcome tag. |
| LV-G3 pinned old root | Pin R0, commit W, pin R1, close R0 then R1 | R0 always sees its old coherent root/catalog. R1 sees the new one only. Accounting releases old retained bytes exactly after the last blocker releases; no cursor survives transaction end. |
| LV-G4 fail on independent allocation | Force next-root reservation refusal with real reader pin already charged | No publication, existing readers unchanged, failed commit consumes writer and frees private charges. New writer can admit after clean release. |
| LV-G5 stale access scope | Close owning database; open a fresh explicit volatile instance; replay old handles/cursor | No old identity reuses the slot, even with identical names or keys. New store remains empty and scoped refusals reveal no object existence. |

Measure observer state separately from logical rows and outcome. Include deterministic named pre/post cancellation traces in the test report; record unsupported/manual or unrun tests explicitly rather than assigning a pass. See [G1-V design vectors](../../docs/implementation/88-g1v-acceptance-and-release-order.md) for the independent value witnesses.

## Independent integration oracles (R082)

Hold admitted reader at generation G, start draining, and attempt a new reader after admission closes. Require no new grant, no rebound old handle, and exactly-once release after old child terminates. Reopen with fresh instance identity; old volatile handle must not read replacement state.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M35-001](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m35-001), [M39-008](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-008), [M39-031](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-031), [M39-032](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-032), [M39-037](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-037), [M39-005](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-005), [M39-009](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-009), [M39-247](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-247).

For proposed architecture inventory read exact active core lib.rs/version.rs rows and matching sibling companions as required; tree normalization cannot silently collapse distinct path segments or treat trace-only Rust rows as active. Inventory fixture with omitted file refuses 'complete inventory'; Markdown plan still must not be counted as implemented workspace. Run deployment-preflight reference using the README-supported profile and glossary-defined readiness/durability terms. Template requesting unsupported persistent mode cannot rewrite the UI/readiness message to imply durable operations or silently choose volatile mode. Only qualified exact template, provider and target combination may be declared emitted deployment evidence.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Drive LV1 unsupported durability then construct a fresh G1-V handle without implicit fallback. A no-files provider sentinel fails if the first request reads or modifies persistence or if volatile open uses durable namespace. Emit requested/admitted profiles, storage calls zero, genesis frontier 0, and scope-bound handle/pin accounting.

## Paired interface R091 · L11

[Integration rule L11](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l11) · [Counterpart](../../tests/integration/transaction_boundaries.contract.md).

L11 host half paired with transaction_boundaries: stage W's k=1 in G1-V then start drain and cancel before root switch. Admission rejects fresh writers; old cut unchanged, cleanup returns owned charges after drain. Recreate fresh instance; stale W cannot bind local labels to new authority. Emit grant and instance/cut observations independently.

## Implementation acceptance R094-TESTS-04

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A04 condition: only local G1-V is qualified and host requests exact durable mode before any instance exists. Interrupt at profile selector before constructor. Refuse without provider initialization, pin, WAL file or reservation; release any request-scoped data. Explicit independent volatile request may create fresh genesis. Emit attempted/selected profiles, typed Unsupported and zero provider invocation, never durable fallback.

## End-to-end schedule R100-V01-3

[Implementation schedule V01](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v01) · [Step 1](../../examples/embedded/src/main.contract.md#end-to-end-schedule-r100-v01-1) · [Step 2](../../tests/integration/resource_isolation.contract.md#end-to-end-schedule-r100-v01-2). Documentary acceptance only; not executed.

V01 independent observable: P can still read original authorized genesis while failed attempts produce no K and no new frontier; successful post-drain retry returns only CommittedVolatile and K=7 to fresh reader. A new independent instance with same display name cannot reuse P. Verify exact charge release, no durable receipts and qualified G1-V-only results independently. Scenario NotRun.

## G1-V first-build evidence R102

[First-build evidence gate](../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

Run LV1–LV8 against the exact qualified target and publish independent fixture/actual evidence for supported profile, same-instance isolation, previous pin retention, writer exclusivity and known terminal after post-switch cancellation. Add unavailability controls for D1C, SQL/SDL optional adapters or network mode under narrow pilot configuration. Record closed-instance negative and zero file/WAL/network/receipt access; documentary estimates or Incomplete phase hooks are not acceptance.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Depend on actual owner samueldb-core/src/lifecycle.rs for admission close→drain→invalidation and on samueldb-storage-memory/src/snapshot.rs for counted retained child ownership in the G1-V runner. Bootstrap with approved synthetic profile fixture, then release lifecycle/events to the first-build matrix and compare fresh-instance controls. No implicit persistent store; missing close/last-borrow observation blocks lifecycle coverage without changing the public API.

## Failure decisions R114

[Effect, cleanup and retry rules](../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R100-V01-3: before final retained pin drains, one-short grant refusal leaves old root and frontier; after exact release control admits separate successful volatile retry. Reached stale handle admission, premature refund or durable receipt is Fail. Missing cut/refund event leaves Incomplete. Retain fixture identity and release counts, properly join children and rerun fresh volatile instance instead of reusing old tokens.

## Master clause reconciliation R119 M41-011

[Pinned master clause M41-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2833-L2833) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m41-011). Reviewed-partial; design only, runtime NotRun.

Reopen verification distinguishes fresh G1-V instance from qualified durable D1C reopen. Reuse same display path/label but vary immutable store incarnation; old read token cannot reconstruct a root, and fresh volatile genesis is not durable recovery. In a separately qualified durable control reopen exact winning authority and independently verify typed state without promoting an older reachable predecessor. Emit scope/mode/root and handle lifetime separately.

## Release qualification relevance R122

[Named release boundaries](../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Required for explicit G1-V open, rejected durable-required request with zero provider side effects, new-incarnation genesis, and closing/draining/invalidating local handles. Missing first-build LV1–LV8 evidence retains NotRun/Incomplete, not automatic launch readiness. Advertise only named volatile local capabilities; no implicit server, historical persistence, SQL/SDL edition or cross-process reopening activation.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Observe G1-V core admission, drain and scope invalidation via samueldb-core/src/lifecycle.rs and database-owned public handles. Test runner may count pin/grant release through approved telemetry but cannot secretly remove child references or reuse a stale raw identity to make close pass. Missing actual drain/last-child witness blocks lifecycle evidence; do not fall back to reopening persistent state.

## Implementation evidence packet R131

[Packet instructions and review order](../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK09 profile/open packet: request mandatory durable open against local volatile-only ports and require pre-handle/pre-reservation refusal with zero durable, network and listener counters. New independent explicit volatile request admits at genesis. Retain requested/admitted profile IDs, effective closure, constructor and provider call counts and pre/post root tuple. Passing unsupported request does not mean D1C was tested. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L106: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L82: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L1: Rust contract: tests/integration/database_lifecycle.rs | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L40: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L88: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L100: Release qualification relevance R122 | Review section |
| Observability | L76: G1-V first-build evidence R102 | Review section |
| Testing | L1: Rust contract: tests/integration/database_lifecycle.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L46: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-9D01315AEE2A1553FDA7-813FFB0E44 | 12 | requirement_group |
| REQ-9D01315AEE2A1553FDA7-6D2BA34116 | 17 | requirement_group |
| TEST-9D01315AEE2A1553FDA7-A2E94225D0 | 22 | evidence_group |
| TEST-9D01315AEE2A1553FDA7-DD3503CFD1 | 112 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Independent testkit harness invokes public Core handle operations with injected approved volatile engine and scoped principal/grant. Record immutable incarnation, effective capabilities, coherent frontier/catalog/root identity, reader/writer pin counts and resource effects independently from returned status.

Controlling and related design paths: [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [71-d1c-catalog-records.md](../../docs/implementation/71-d1c-catalog-records.md) · [02-core-api-identities.md](../../docs/implementation/02-core-api-identities.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [lifecycle.contract.md](../../crates/samueldb-core/src/lifecycle.contract.md) · [transaction.contract.md](../../crates/samueldb-catalog/src/transaction.contract.md).

### Normative behaviour and paired verification

**REQ-9D01315AEE2A1553FDA7-R149-01.** MUST prove required-profile admission before creation of any handle or reservation. Explicit volatile open uses fresh incarnation, epoch 0/frontier 0 and no durable, network, SQL/SDL or exported retry identity. Close ends admissions, drains/fences actual operations and invalidates handles only in that incarnation.

**TEST-9D01315AEE2A1553FDA7-R149-01 (NotRun; verifies REQ-9D01315AEE2A1553FDA7-R149-01).** Attempt durable-only open with volatile provider: no handle, reservation, WAL, filesystem or listener. Open explicit volatile A and B independently; attempt A cursor/handle at B, refuse without revealing object existence. Close A twice through permitted route and prove B unaffected; fresh open A2 rejects all A handles.

**REQ-9D01315AEE2A1553FDA7-R149-02.** MUST distinguish immutable pinned reader/writer snapshots from future metadata state and actual publication. Require one writer, no mixed metadata/data operation, current catalog epoch and complete pre-reserved successor. If cancellation is observed before final publication gate, preserve prior state; if after root switch, retain known volatile success.

**TEST-9D01315AEE2A1553FDA7-R149-02 (NotRun; verifies REQ-9D01315AEE2A1553FDA7-R149-02).** R0 pins genesis; W stages CreateRelation items under epoch 0; R0 sees no items. Concurrent W2 Busy. On valid commit frontier 1/epoch 1, new reader sees items, R0 still sees old. Stage invalid Create at wrong epoch then prove no advance. Observe old/new reader roots and resource refunds; close/drain and verify last pin cleanup.

### Applicability and open decisions

Harness does not own real identities, readiness, registry, schema validation or commit. It observes those authoritative outputs; no durable recovery is implied for volatile instance.

**Open before D4:** Actual Safe Rust target build, provider composition and deterministic synchronization/fault scheduler need qualification. All lifecycle tests NotRun.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

### G1-V lifecycle evidence: owner result and lease
Exercise the same public qualified adapter as the embedded example. Witness exact registry pending/adopted lease identity separately from Core Ready; no provider readiness alone admits. Observe public End unit acknowledgment, transaction-authoritative AbortedVolatile, and Closed or DrainIncomplete as distinct typed results. For a counted live independent child, End of parent rejects further parent operations without freeing its child's physical protection; after Close fence, child cleanup drains only that incarnation. A deadline returning DrainIncomplete must not become fake Closed or release a lease prematurely. No token mutation via the observer, no durable receipt.

Controlling design references: [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [provider.contract.md](../../crates/samueldb-registry/src/provider.contract.md) · [snapshot.contract.md](../../crates/samueldb-storage-memory/src/snapshot.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-9D01315AEE2A1553FDA7-R158-01.** The lifecycle fixture MUST observe provisional lease disposal and live adopted lease retention separately from public open/close outcome.

**TEST-9D01315AEE2A1553FDA7-R158-01 (NotRun; verifies REQ-9D01315AEE2A1553FDA7-R158-01).** NotRun: inject open refusal after pending lease creation; prove no Ready/instance leak. Open B successfully, acquire reader child, request Close at a deterministic deadline, verify DrainIncomplete and lease retained, End parent/child and observe exactly one retirement and lease release; use old token on fresh C and verify refusal.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Mode3 bootstrap, pending/adopted lease, selected provider dossier and recovery allocation proof; do not use mode2 or G1V readiness. Observe reserved-only position0 and complete H=2 proof on restart; reject mode2 root and missing allocation entry. This is a distinct planned mode3 verification branch using existing named source target and actual public adapter; existing G1-V and mode2 observations remain independently scoped.

Controlling design references: [67-g2-durable-golden-vectors.md](../../docs/implementation/67-g2-durable-golden-vectors.md) · [70-d1c-typed-embedded-profile.md](../../docs/implementation/70-d1c-typed-embedded-profile.md) · [75-d1c-implementation-gates.md](../../docs/implementation/75-d1c-implementation-gates.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-9D01315AEE2A1553FDA7-R160-01.** ID1 lifecycle fixture MUST verify separate original store, fresh runtime incarnation, complete allocation proof and current lease before serving.

**TEST-9D01315AEE2A1553FDA7-R160-01 (NotRun; verifies REQ-9D01315AEE2A1553FDA7-R160-01).** NotRun: after reserve-only at frontier0, restart with same StoreID and valid allocation ledger; H2, no new catalog row. Remove ledger entry or offer mode2 root; no Ready, no fallback.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 193 — Remaining source-companion contract reconciliation

Track instance identities and live handle generations, not human-readable database name. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F01.md](../../docs/implementation/features/F01.md) · [F03.md](../../docs/implementation/features/F03.md) · [F20.md](../../docs/implementation/features/F20.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md).

**REQ-9D01315AEE2A1553FDA7-R193-01.** A handle from closed instance MUST not read or mutate a separately reopened instance even if raw name matches.

**TEST-9D01315AEE2A1553FDA7-R193-01 (NotRun; verifies REQ-9D01315AEE2A1553FDA7-R193-01).** Open db A, acquire result/read handle, close according to owner lifecycle, reopen same name with new incarnation. Old handle yields refusal/no new result; track live grants before and after. Volatile profile must refuse a durable guarantee. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified chosen lifecycle profile and actual target handle ownership..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

Select g1-v LV1/LV2/LV8 and R158 lifecycle close sequence. Hold original live parent/child identity and explicit lease release trace. This narrow test is only volatile mode; D1C-ID1 restart/ledger tests remain separately selected. No production file or transport open. Existing package target is samueldb-example-embedded, explicit integration name database_lifecycle, manifest-relative ../../tests/integration/database_lifecycle.rs. No new member, target or direct edge is introduced: reuse the exact per-feature graph in the root and host manifest, the existing verification-only dev dependencies testkit and encoding, zero build edges, no default/all-features. In this target only the named case branch is selected under its corresponding already approved profile; unrelated optional cases remain excluded or explicitly Unsupported as their controlling contracts require. Public owner API is the exercised entry; never private owner state mutation. Capture expected and observed evidence separately, record actual source/lock/target/config/feature hashes and exact graph before any future run. Missing observation is incomplete, not pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [lifecycle.contract.md](../../crates/samueldb-core/src/lifecycle.contract.md).

**REQ-9D01315AEE2A1553FDA7-R194-01.** Lifecycle harness MUST distinguish never-admitted instances, retained draining instances, and fresh instances without resurrecting stale handles.

**TEST-9D01315AEE2A1553FDA7-R194-01 (NotRun; verifies REQ-9D01315AEE2A1553FDA7-R194-01).** NotRun: reject durable-only request with zero disk/provider admission; CreateRelation from volatile F0/E0 to F1/E1 while genesis pin cannot bind it. Inject Close deadline while child retained: DrainIncomplete and retained lease, then End child/parent causes exactly one retirement. Fresh same displayed database at F0 cannot accept old token. Independent instance identities, frontier/epoch and disposal count, not log text.

**Design handoff disposition:** D4 scoped documentary handoff for inherited G1-V lifecycle verification only; runtime NotRun.

**Remaining gate:** Broader roles remain outside this scoped D4: D1C-ID1 and every other closure branch remain independently qualified. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion tests/integration/database_lifecycle.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): G1-V lifecycle verification. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-9D01315AEE2A1553FDA7-R195-01.** Preserve the approved role boundary for G1-V lifecycle verification; do not use its documented handoff to widen the component or assert execution.

**TEST-9D01315AEE2A1553FDA7-R195-01 (NotRun; verifies REQ-9D01315AEE2A1553FDA7-R195-01).** RV195-APPROVAL-database_lifecycle.contract.md: verify this exact role against Rev194 scope membership G1-V lifecycle verification; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.
