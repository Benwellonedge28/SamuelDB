---
document_id: "SDB-DOC-E43BB2EA69A9F55E27F6"
title: "Rust contract: tests/fault/storage_failure.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "tests/fault/storage_failure.rs"
contract_level: 5
design_path: "tests/fault/storage_failure.contract.md"
implementation_path: "tests/fault/storage_failure.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E43BB2EA69A9F55E27F6-813FFB0E44","REQ-E43BB2EA69A9F55E27F6-6D2BA34116","REQ-E43BB2EA69A9F55E27F6-R151-01","REQ-E43BB2EA69A9F55E27F6-R151-02","REQ-E43BB2EA69A9F55E27F6-R159-01","REQ-E43BB2EA69A9F55E27F6-R165-01","REQ-E43BB2EA69A9F55E27F6-R193-01","REQ-E43BB2EA69A9F55E27F6-R195-01","REQ-E43BB2EA69A9F55E27F6-R196-01"]
test_ids: ["TEST-E43BB2EA69A9F55E27F6-A2E94225D0","TEST-E43BB2EA69A9F55E27F6-880BE89DB8","TEST-E43BB2EA69A9F55E27F6-A6A0BF138A","TEST-E43BB2EA69A9F55E27F6-R151-01","TEST-E43BB2EA69A9F55E27F6-R151-02","TEST-E43BB2EA69A9F55E27F6-R159-01","TEST-E43BB2EA69A9F55E27F6-R165-01","TEST-E43BB2EA69A9F55E27F6-R193-01","TEST-E43BB2EA69A9F55E27F6-R195-01","TEST-E43BB2EA69A9F55E27F6-R196-01"]
referenced_requirement_ids: ["F09","F11","F19","F79","P099"]
prior_document_sha256: "bbbdc19ffc5eb3095b22f504fd5f32ee5b242d0142d796d9f43a56fcd9a22b17"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5f1e9ed6519b57ec40a72407e4465839788eefe69bf3d4f4ba8313d74cb778de"
paired_requirement_tests: [{"requirement":"REQ-E43BB2EA69A9F55E27F6-R151-01","test":"TEST-E43BB2EA69A9F55E27F6-R151-01","status":"NotRun"},{"requirement":"REQ-E43BB2EA69A9F55E27F6-R151-02","test":"TEST-E43BB2EA69A9F55E27F6-R151-02","status":"NotRun"},{"requirement":"REQ-E43BB2EA69A9F55E27F6-R159-01","test":"TEST-E43BB2EA69A9F55E27F6-R159-01","status":"NotRun"},{"requirement":"REQ-E43BB2EA69A9F55E27F6-R165-01","test":"TEST-E43BB2EA69A9F55E27F6-R165-01","status":"NotRun"},{"requirement":"REQ-E43BB2EA69A9F55E27F6-R193-01","test":"TEST-E43BB2EA69A9F55E27F6-R193-01","status":"NotRun"},{"requirement":"REQ-E43BB2EA69A9F55E27F6-R195-01","test":"TEST-E43BB2EA69A9F55E27F6-R195-01","status":"NotRun"},{"requirement":"REQ-E43BB2EA69A9F55E27F6-R196-01","test":"TEST-E43BB2EA69A9F55E27F6-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified exact storage provider fault injection and durable resolution."}
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"Physical power-loss and other durability provider contracts need actual qualified evidence"}
approved_design_scopes: ["VERIFY-EMBEDDED-d1c-id1: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/fault/storage_failure.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/fault/storage_failure.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../docs/implementation/features/F09.md), [F11](../../docs/implementation/features/F11.md), [F19](../../docs/implementation/features/F19.md), [F79](../../docs/implementation/features/F79.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Safe injected short write, no-space and barrier outage: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Failure predecision leaves no false marker; uncertain post-write barrier resolves after verified reopen.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Repair against the authoritative root (R077)

At durable winning G8 tear a required member while G7 is readable but misses a definite abort. Do not select G7. Reject equal rows with missing abort; reject replacement ciphertext as exact original. Kill after exact qualified stage and again before install barrier; no ordinary readiness until original operation and winning root reverify.

## Memory backing lease and physical identity (R078)

Attempt immutable mapping while a provider cannot rule out truncation; owned strictly verified read may qualify separately, mapping must not. Restart volatile instance and reuse same logical path; old snapshot or durable receipt cannot be reconstructed. Keep old pinned generation charged until child drain.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M41-001](../../docs/implementation/414-r083-master-clause-contract-audit.md#m41-001), [M13-010](../../docs/implementation/414-r083-master-clause-contract-audit.md#m13-010), [M39-090](../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-090).

Drive real provider port through a matrix of short read, complete local checksum with mismatched scoped member, and interrupted publication. Assert exact corruption versus unresolved authority classification and unchanged old evidence. Run only against the qualified provider/profile; unsupported targets are recorded as not qualified, never passed.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M14-042](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-042), [M14-044](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-044).

For a qualified D1C synthetic fixture, inject tear both immediately beyond independently anchored required bytes and inside that anchored range, then place a valid-looking record after each. Assert refusal/quarantine for damaged required history, no skipped-over frame, and no assertion that unqualified suffix repair is automatically safe. Preserve exact artifacts for resolution.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

At authorized mode-2 root G8 require catalog and an abort-only retained receipt object; leave predecessor G7 readable. Simulate G8 reference to absent receipt while canonical live rows remain equal. Ordinary ready=false, no roll back to G7, no ordinary append and exact pre/post file digests unchanged. Emit qualified authority attribution and missing member category without exposing foreign objects.

## Paired interface R091 · L01

[Integration rule L01](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l01) · [Counterpart](../../tests/compatibility/protected_bootstrap_metadata.contract.md).

L01 readiness half: select independently verified generation 5 with one missing required manifest member while generation 4 reads clean. No ordinary read/append or reversion; original images unchanged. Positive clone has exact required member and separately verified custody. Compare readiness and selected-root witness independently from readable bytes.

## Implementation acceptance R096-TESTS-06

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C06 fixture: D1C trusted G9 is verified current but required checkpoint data missing, while older G8 reads fully. Freeze ordinary write gate before resolving missing data: no G8 fallback or mutation. Exact independently qualified repair control revalidates same G9 before Ready. Emit source image digest, authority resolution and pending repair effects rather than hiding refusal under generic failure.

## End-to-end schedule R099-V02-3

[Implementation schedule V02](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v02) · [Step 1](../../tests/compatibility/protected_bootstrap_metadata.contract.md#end-to-end-schedule-r099-v02-1) · [Step 2](../../crates/samueldb-testkit/src/storage.contract.md#end-to-end-schedule-r099-v02-2). Documentary acceptance only; not executed.

V02 independent observable: G5 proven-but-incomplete cannot open Ready or fall back to G4; authorized append count stays zero and pre/post file inventories unchanged. Intact parallel clone may serve only after owner re-verifies matching root and all required members. Emit trusted generation, missing-object class and verified readiness as different fields.

## Implementation sign-off evidence R104

[Evidence collection and review](../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R099-V02-3 retain exact provider/build and independently trust-proved G5, older intact G4, and missing required object witness. Count validated append/Ready transitions plus original image inventories; equal live values or readable G4 do not authorize reversion. If selected-slot observer or required object probe is missing, classify Incomplete rather than successful refusal/recovery based on silence.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Wire after samueldb-storage-native/src/manifest.rs and samueldb-recovery/src/validation.rs can establish selected current authority independent of newer bytes. Freeze synthetic candidate/member inventory and provider write/read sentinel before injected member loss/short barrier. Recovery gate consumes trusted selection and verified all-required members separately; missing original authority or namespace/barrier hook blocks signoff and must not be worked around by readable older root.

## Failure decisions R114

[Effect, cleanup and retry rules](../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R099-V02-3: required member absent under authoritative G5 means no Ready or append; readable G4 is not trusted fallback. Reached rollback/open under old slot or append is Fail. Missing current selection, member lookup or provider mutation observer makes Incomplete. Retain both original images under independent scope and rerun qualified recovery on clone, not repairing authoritative evidence in place.

## Master clause reconciliation R117 M41-013

[Pinned master clause M41-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2835-L2835) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m41-013). Reviewed-partial; design only, runtime NotRun.

Storage fault fixture owner distinguishes namespace headroom exhaustion before any accepted reservation from a provider short write after admission. Both keep verified earlier root, but only positive no-admission evidence permits that disposition, and uncertain mutation may require fencing and recovery. Record attempted physical bytes and verified capacity/accounting independently; no implicit emergency unprotected storage or deletion of required history to gain headroom.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later durable native/D1C failure coverage under exact provider profile and winning-root authority. Missing required member or unresolved barrier prevents ordinary Ready; previous readable slot or local frame parse cannot override. Requalify only after independently verified exact repair/current root and required evidence; never alter first-build G1-V volatile/no-recovery claim to fill missing physical provider proof.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Inject only into simulated storage-operation observations under samueldb-storage-native/src/manifest.rs and current recovery proof checks in samueldb-recovery/src/validation.rs. Test clone is not authority to select an older readable stable slot or clean unresolved objects. Unobserved actual failure/cut leaves Incomplete; reached valid higher root with missing member prevents ordinary readiness/append and preserves original evidence.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ13 root worksheet: trusted winning generation G8 needs object F, older G7 readable and live rows equal except retained outcomes. With F absent refuse Ready and preserve exact input image; positive clone restores verified F and checks authority before opening. Reviewer keeps original bytes/digests, named failure observer and zero ordinary append evidence. No repair by relabelling old root or importing equal row contents. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L51: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L1: Rust contract: tests/fault/storage_failure.rs | Review section |
| Recovery | L83: Failure decisions R114 | Review section |
| Serialization | L81: literal candidate | Review context |
| Compatibility | L95: Release qualification relevance R124 | Review section |
| Observability | L71: Implementation sign-off evidence R104 | Review section |
| Testing | L1: Rust contract: tests/fault/storage_failure.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E43BB2EA69A9F55E27F6-813FFB0E44 | 12 | requirement_group |
| REQ-E43BB2EA69A9F55E27F6-6D2BA34116 | 17 | requirement_group |
| TEST-E43BB2EA69A9F55E27F6-A2E94225D0 | 22 | evidence_group |
| TEST-E43BB2EA69A9F55E27F6-880BE89DB8 | 71 | evidence_group |
| TEST-E43BB2EA69A9F55E27F6-A6A0BF138A | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Fault fixture injects deterministic short read/write, failed or uncertain barrier, directory publication and stale generation into qualified provider; captures observed exact extents and owner disposition without simulating recovery as proof of real host behavior.

Controlling and related design paths: [91-d1c-crash-evidence-matrix.md](../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [70-d1c-typed-embedded-profile.md](../../docs/implementation/70-d1c-typed-embedded-profile.md) · [71-d1c-catalog-records.md](../../docs/implementation/71-d1c-catalog-records.md) · [89-d1c-safe-provider-and-fencing.md](../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [02-core-api-identities.md](../../docs/implementation/02-core-api-identities.md) · [manifest.contract.md](../../crates/samueldb-storage-native/src/manifest.contract.md) · [writer.contract.md](../../crates/samueldb-wal/src/writer.contract.md).

### Normative behaviour and paired verification

**REQ-E43BB2EA69A9F55E27F6-R151-01.** MUST distinguish no terminal invocation, partial short-write, complete cached bytes and verified persistence. Provider byte-count/sync evidence cannot itself declare mutation commit; uncertainty after accepted terminal fences the owner first.

**TEST-E43BB2EA69A9F55E27F6-R151-01 (NotRun; verifies REQ-E43BB2EA69A9F55E27F6-R151-01).** Inject short write before complete WAL terminal, mandatory barrier failure, and sync uncertainty after complete frame. Assert no known commit response, no further ordinary append before qualified recovery; verify exact completed/proven extents and retained candidate bytes. A successfully staged data blob alone yields no durable outcome.

**REQ-E43BB2EA69A9F55E27F6-R151-02.** MUST test physical slot/directory transitions and pin retention separately from logical effects. If higher authority established but required referenced history absent, refuse readiness, do not fall back to clean older slot.

**TEST-E43BB2EA69A9F55E27F6-R151-02 (NotRun; verifies REQ-E43BB2EA69A9F55E27F6-R151-02).** P07 new active file synced before parent directory barrier; no acknowledged append through unproved reachability. P08 slot replacement before root directory barrier accepts only qualified actual recovered authority; P09 higher valid slot missing required manifest quarantines, older intact slot not a silent fallback. P10 old reader/backup pin blocks reclaim even after successor barrier.

### Applicability and open decisions

No real storage changes outside synthetic fixture; provider supplies evidence and coordinator owns outcome. Fault simulation is not production durability.

**Open before D4:** Exact target host/provider and retained bytes/dir barrier authority need execution evidence; all runtime cases NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Storage-failure fixture MUST compare scope and fence for every barrier and report uncertainty instead of splicing proof. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [57-restart-checkpoint-and-durability-evidence.md](../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-E43BB2EA69A9F55E27F6-R159-01.** Storage-failure fixture MUST compare scope and fence for every barrier and report uncertainty instead of splicing proof.

**TEST-E43BB2EA69A9F55E27F6-R159-01 (NotRun; verifies REQ-E43BB2EA69A9F55E27F6-R159-01).** File sync receipt belongs to prior fence, directory sync to current fence; reject combined proof of current publication.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 165 — Parallel owner-contract reconciliation

Conditional presentation/test contract only. Existing G1-V, D1C-ID1, archive-id1 and protected/remote gates remain unchanged; no new CLI/server/SDK/test selection. Prospective mode3 fault oracle compares checked physical observation, original reservation identity and independent allocation-continuity witness separately from logical terminal result. Missing barrier/required coverage retains original uncertainty; no fresh allocation inference. This file is not an approved executed fault target.

Controlling design references: [75-d1c-implementation-gates.md](../../docs/implementation/75-d1c-implementation-gates.md) · [transaction.contract.md](../../crates/samueldb-storage-api/src/transaction.contract.md) · [storage.contract.md](../../crates/samueldb-testkit/src/storage.contract.md).

**REQ-E43BB2EA69A9F55E27F6-R165-01.** MUST keep physical unknown, confirmed burn and owner terminal as distinct fixture observations.

**TEST-E43BB2EA69A9F55E27F6-R165-01 (NotRun; verifies REQ-E43BB2EA69A9F55E27F6-R165-01).** Proposed NotRun: abstract same logical rows, one qualified burn witness and one unknown physical report; do not equate, do not infer rollback or new identity.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Record original operation identity and independent durable marker/barrier state separately from injected error. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F09.md](../../docs/implementation/features/F09.md) · [F11.md](../../docs/implementation/features/F11.md) · [F19.md](../../docs/implementation/features/F19.md) · [F79.md](../../docs/implementation/features/F79.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md).

**REQ-E43BB2EA69A9F55E27F6-R193-01.** A write or sync error MUST not imply abort once terminal decision may have persisted.

**TEST-E43BB2EA69A9F55E27F6-R193-01 (NotRun; verifies REQ-E43BB2EA69A9F55E27F6-R193-01).** Failure before admitted write yields unchanged old root; inject loss of completion after durable decision and require scoped Resolve after verified reopen. Compare exact decision record; forbid another ID solely because error was returned. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified exact storage provider fault injection and durable resolution..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Use controlled synthetic selected native owner injection at documented reserve/terminal barrier points, preserving ordinary source bytes and exact original operation K. Observe attempted bytes and durable barrier separately rather than mock or guess. No protected crypto/power claims. New explicit verification target proposal in existing samueldb-example-embedded manifest: target storage_failure, exact relative path ../../tests/fault/storage_failure.rs, existing selector d1c-id1 defaults off; use only exact corresponding host normal and test graph from current root/host records (dev testkit and encoding, zero build, no extra owner edges), explicit selected test name; unrelated automatic discovery and mixed profiles excluded. Test invokes public owner and separately frozen oracle; no private-state access. Root/host manifest amendment for this exact target must be explicitly approved.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [91-d1c-crash-evidence-matrix.md](../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [92-d1c-provider-qualification-dossier.md](../../docs/implementation/92-d1c-provider-qualification-dossier.md) · [transaction_boundaries.contract.md](../integration/transaction_boundaries.contract.md).

**REQ-E43BB2EA69A9F55E27F6-R195-01.** Write/sync error MUST not erase an original reserved ID or manufacture known abort where durable decision remains uncertain.

**TEST-E43BB2EA69A9F55E27F6-R195-01 (NotRun; verifies REQ-E43BB2EA69A9F55E27F6-R195-01).** NotRun: H1/F0/E0, reject confirmed pre-submission grant failure and no ID issue. Inject error after readable reservation write but before confirmed barrier: fence writer, unknown original; if reopening validates exact reservation H2 then never reuse ID2. In separate confirmed terminal barrier + lost reply, original Resolve returns same receipt without duplicate allocation/effect. Compare stored cut and original K independently.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** Physical power-loss and other durability provider contracts need actual qualified evidence.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion tests/fault/storage_failure.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): VERIFY-EMBEDDED-d1c-id1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-E43BB2EA69A9F55E27F6-R196-01.** Preserve exact approved role tests/fault/storage_failure.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-E43BB2EA69A9F55E27F6-R196-01 (NotRun; verifies REQ-E43BB2EA69A9F55E27F6-R196-01).** RV196-APPROVAL: compare exact tests/fault/storage_failure.contract.md membership and scope VERIFY-EMBEDDED-d1c-id1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 238 — exact local verification implementation

Actual private Platform Fence native write receipt and original complete append, pre-submit zero-grant refusal unchanged, readable original reserve with exhausted barrier refuses and fences writer; proof is missing, not a known abort. Repeat independent full reserve and terminal Abort actual file barrier, lose in-memory observation, independent readback and exact WAL replay candidate H2/F0/E0 equals same original operation K and candidate terminal, not a public durable receipt. Wrong digest cannot become retry permission. Public guarded Resolve/reopen requires unimplemented owner qualification and remains held. No OS power-loss, device failure, or production media claim.

**REQ-R238-STORAGE_FAILURE-01.** Preserve exact original fixture owner, checked byte and resource observations, and separate physical barrier evidence, replay candidate and live authority.

**TEST-R238-STORAGE_FAILURE-01 (NotRun pending independent release qualification).** Run each named actual selected native test using fresh disposable closed fixture scope; compare independent literal bytes, candidate cut and refusal. Local execution evidence is separate from released qualification status.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.
