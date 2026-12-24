---
document_id: "SDB-DOC-C58CE32FB43E89818187"
title: "Rust contract: fuzz/fuzz_targets/wal_replay.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "fuzz/fuzz_targets/wal_replay.rs"
contract_level: 5
design_path: "fuzz/fuzz_targets/wal_replay.contract.md"
implementation_path: "fuzz/fuzz_targets/wal_replay.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C58CE32FB43E89818187-813FFB0E44","REQ-C58CE32FB43E89818187-6D2BA34116","REQ-C58CE32FB43E89818187-R151-01","REQ-C58CE32FB43E89818187-R151-02","REQ-C58CE32FB43E89818187-R193-01","REQ-C58CE32FB43E89818187-R197-01","REQ-C58CE32FB43E89818187-R198-01","REQ-C58CE32FB43E89818187-R224-01"]
test_ids: ["TEST-C58CE32FB43E89818187-A2E94225D0","TEST-C58CE32FB43E89818187-045C4D0ACB","TEST-C58CE32FB43E89818187-65BCA1FC25","TEST-C58CE32FB43E89818187-R151-01","TEST-C58CE32FB43E89818187-R151-02","TEST-C58CE32FB43E89818187-R193-01","TEST-C58CE32FB43E89818187-R197-01","TEST-C58CE32FB43E89818187-R198-01","TEST-C58CE32FB43E89818187-R224-01"]
referenced_requirement_ids: ["F02","F11","P099"]
prior_document_sha256: "d125b9b33190e79de4b239b9ed844c6a39bd4cc42f92a8b2612fb2d6e0a0289b"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b977a3d9abe21f324b0a1b399d02081f43e4416736a172b279035728df35d21c"
paired_requirement_tests: [{"requirement":"REQ-C58CE32FB43E89818187-R151-01","test":"TEST-C58CE32FB43E89818187-R151-01","status":"NotRun"},{"requirement":"REQ-C58CE32FB43E89818187-R151-02","test":"TEST-C58CE32FB43E89818187-R151-02","status":"NotRun"},{"requirement":"REQ-C58CE32FB43E89818187-R193-01","test":"TEST-C58CE32FB43E89818187-R193-01","status":"NotRun"},{"requirement":"REQ-C58CE32FB43E89818187-R197-01","test":"TEST-C58CE32FB43E89818187-R197-01","status":"NotRun"},{"requirement":"REQ-C58CE32FB43E89818187-R198-01","test":"TEST-C58CE32FB43E89818187-R198-01","status":"NotRun"},{"requirement":"REQ-C58CE32FB43E89818187-R224-01","test":"TEST-C58CE32FB43E89818187-R224-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified journal frame/replay profile with fixture codec and isolated fuzz host."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"F1 unsealed-versus-sealed history recovery classification and actual crash/replay/provider proof remain independently held; no WAL replay implementation implied."}
approved_design_scopes: ["FUZZ-WAL-ID1-RECORD: D4 scoped; runtime NotRun"]
---

# Rust contract: fuzz/fuzz_targets/wal_replay.rs

**Status:** proposed design; source not included. **Target type:** Bounded fuzz target.  
**Source:** `fuzz/fuzz_targets/wal_replay.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../docs/implementation/features/F02.md), [F11](../../docs/implementation/features/F11.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
F1 synthetic journal/recovery parser fuzz entry point: consume declared scoped synthetic inputs and return a typed "fuzz target" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Unknown/truncated active tail or corrupted required prefix classified without unsafe effects; no authorized visibility on invalid fiction.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Defensive scope and parser properties (R082)

Use only immutable synthetic fixture bytes and an offline reference verdict for complete known prefix versus incomplete active tail. Generate exact truncation cuts around terminal and next-header boundaries; no readable prefix alone can create authority or a successful effect. Capture seal and barrier attribution outside parser result.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M45-006](../../docs/implementation/414-r083-master-clause-contract-audit.md#m45-006).

Independently label fixture boundaries for complete terminals, qualified barriers, and truncated next record. Enumerate exact cuts and compare verified-replay verdict to expected prefix identity. Decode success alone cannot extend committed scope; unknown barrier remains uncertainty. Use synthetic fixture clones and never run against connected store files.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

At independently registered terminal-frame boundaries generate exact transport-prefix cuts for synthetic D1C B. Compare parser classification and verified authority facts separately under complete-before-barrier versus complete-after-proof schedules. A readable terminal cannot yield commit success without independent durable evidence; preserve seed, offsets, scope and verdict with no connected store files.

## Paired interface R090 · E04

[Integration rule E04](../../docs/implementation/421-r090-paired-interface-boundary-review.md#e04) · [Counterpart](../../tests/integration/crash_recovery.contract.md).

E04 structural half paired with tests/integration/crash_recovery: cut synthetic D1C reference B one byte before complete terminal and after full exact frame. Report validated-terminal/parsing status tied to fixture ordinal only. In independent complete frame branches assign independently proved versus unproved persistence barrier; parser must return same structural result for equal bytes, without minting authority.

## Implementation acceptance R095-TESTS-25

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B25 setup: synthetic D1C Commit complete as fixture bytes, expose parser and independent file barrier control. Stop before namespace reachability witness in one case, and provide complete verified authority in separate case. Codec structure stays equal; recovered authority differs. Discard temporary buffers without real disk/provider access, emit verified evidence classes and seed, no runtime crash qualification.

## End-to-end schedule R100-V02-2

[Implementation schedule V02](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v02) · [Step 1](../../tests/compatibility/storage_formats.contract.md#end-to-end-schedule-r100-v02-1) · [Step 3](../../tests/integration/backup_restore.contract.md#end-to-end-schedule-r100-v02-3). Documentary acceptance only; not executed.

V02 controlled fault: cut required F history evidence from a cloned synthetic archive path while preserving all valid live-row frames. Pure WAL parser may independently validate remaining frames and must not create restore readiness; withheld required coverage is an explicit candidate refusal. Dispose only scratch corpus and record exact capped seed/artifact; do not claim corruption if required extent authority itself is missing or test cannot reach owner hook. Scenario NotRun.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R100-V02 bind immutable fixture clone digests, registered family and synthetic selected-cut facts to an independent expected F-coverage inventory. Valid surviving bytes do not recover absent required history, and parser never mints live append authorization. Missing cut-injection or coverage record makes Incomplete rather than assumed Corrupt, preserve input for analysis without accessing connected stores.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require selected synthetic byte registry from samueldb-wal/src/reader.rs and qualified verification seam samueldb-wal/src/validation.rs before loading frozen D1C terminal/tail fixtures with independent accepted-prefix metadata. Pass pure classification to recovery tests; qualified barriers and current authority remain separate runner inputs, no production file handles. Missing registry/fixture or extent observer blocks this fuzz lane, not permission to infer durability.

## Failure decisions R112

[Design review rules](../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

For R100-V02-2, absent controlled deletion or missing trusted independent expected-history witness is Incomplete. Named reached case reporting complete restore despite absent F is Fail; no qualified D1C input registration is Unsupported without replay. Preserve immutable fixture clones and structural verdict separately from authority. Rerun fresh bounded fixture with restored coverage observer, not a writable repair of evidence.

## Master clause reconciliation R119 M41-005

[Pinned master clause M41-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2827-L2827) · [Reconciliation register](../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m41-005). Reviewed-partial; design only, runtime NotRun.

WAL replay harness uses a cloned synthetic durable fixture with complete record fingerprint plus independent offsets for first/last required fragments. Enumerate a torn splice from two fixture generations retaining total frame length, not only truncated append. Parser/authority must not report complete committed evidence from the structurally failed candidate. Record verified required-prefix context separately from uncommitted tail, and keep original clone immutable.

## Release qualification relevance R124

[Named release boundaries](../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later D1C durable-format structural replay lane rather than G1-V gate. WAL/recovery owners require exact approved frame registry, independently expected prefix/truncation and separate durable authority proof. Unknown required tag or corrupt required history blocks replay, while missing barrier provenance prevents qualification even without observed corruption. Requalify format/provider change against synthetic fixtures and independent authority, not real store mutation or file readability.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

The offline parser fixture may use samueldb-wal/src/reader.rs and samueldb-wal/src/validation.rs on cloned synthetic bytes; qualified committed proof remains separate recovery authority. Fuzzer cannot issue a live append, manufacture a terminal commit or use ambient persistent store. Missing fixture extent/selected-format observation blocks proof, preserve immutable synthetic corpus and report parser verdict only.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ04 D1C parser worksheet: independently mark complete terminal frame boundaries in synthetic B trace and vary one-byte-before-end versus exact complete bytes. Archive parser may compare structural verdict, exact extent digest and consumed ordinal but not mint recovery/barrier proof. Retain sanitized cloned artifact and assumed scope/winning-root witness separately. Missing authority stays unqualified and no test edits a real store. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R112 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C58CE32FB43E89818187-813FFB0E44 | 12 | requirement_group |
| REQ-C58CE32FB43E89818187-6D2BA34116 | 17 | requirement_group |
| TEST-C58CE32FB43E89818187-A2E94225D0 | 22 | evidence_group |
| TEST-C58CE32FB43E89818187-045C4D0ACB | 61 | evidence_group |
| TEST-C58CE32FB43E89818187-65BCA1FC25 | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Bounded testkit corpus drives the qualified WAL parser and recovery owner using synthetic recorded frame chain, scope/profile, expected frontier/terminal oracle and budgets; output records malformed/refusal/unknown and candidate visibility, no live append.

Controlling and related design paths: [91-d1c-crash-evidence-matrix.md](../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [70-d1c-typed-embedded-profile.md](../../docs/implementation/70-d1c-typed-embedded-profile.md) · [71-d1c-catalog-records.md](../../docs/implementation/71-d1c-catalog-records.md) · [89-d1c-safe-provider-and-fencing.md](../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [02-core-api-identities.md](../../docs/implementation/02-core-api-identities.md) · [65-wal-payload-and-chain-encoding.md](../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [reader.contract.md](../../crates/samueldb-wal/src/reader.contract.md) · [replay.contract.md](../../crates/samueldb-recovery/src/replay.contract.md).

### Normative behaviour and paired verification

**REQ-C58CE32FB43E89818187-R151-01.** MUST mutate canonical frame/sequence/chain separately from terminal semantic content, verify exact parent extents and ordered scope/identity, and never replay truncated or ambiguous terminal as committed. Even rechecksummed frames with inconsistent transaction identity or digest are invalid.

**TEST-C58CE32FB43E89818187-R151-01 (NotRun; verifies REQ-C58CE32FB43E89818187-R151-01).** Seed complete admitted Begin/mutation/Terminal chain under D1C. Truncate terminal bytes, duplicate/reorder record, alter transaction identity or terminal aggregate and recompute checksum. Each prevents normal apply of that candidate; original verified prefix retained; required authority missing/corrupt prevents Ready.

**REQ-C58CE32FB43E89818187-R151-02.** MUST keep corpus budgets deterministic, distinguish malformed data from valid frame beyond grant, preserve actual work and release scratch. Never truncate required history to claim successful recovery or use production WAL as fuzz data.

**TEST-C58CE32FB43E89818187-R151-02 (NotRun; verifies REQ-C58CE32FB43E89818187-R151-02).** Under low budget present valid length/required chain that cannot be fully verified; explicit ResourceExhausted/blocked recovery, not partial commit success. Repeat with sufficient grant and exact verified chain; independently compare expected effect count once, authority frontier and unchanged source bytes. Re-run seed/minimized record without mutating original fixture.

### Applicability and open decisions

No effect publication by fuzz target; recovery invokes permitted owner; provider barrier and ordinary readiness separate. No real-data access.

**Open before D4:** Actual P-SAFE fuzz environment, byte-level corpus provenance and independent history oracle/coverage instrumentation remain NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 193 — Remaining source-companion contract reconciliation

Use only synthetic F1 history and an independent list of complete committed operations; parser tests cannot make live writes or declare recovery complete. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F02.md](../../docs/implementation/features/F02.md) · [F11.md](../../docs/implementation/features/F11.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [416-r085-first-implementation-handoff.md](../../docs/implementation/416-r085-first-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [crash_recovery.contract.md](../../tests/integration/crash_recovery.contract.md).

**REQ-C58CE32FB43E89818187-R193-01.** An incomplete active tail MUST not produce a new replay decision or excuse required-prefix corruption.

**TEST-C58CE32FB43E89818187-R193-01 (NotRun; verifies REQ-C58CE32FB43E89818187-R193-01).** Freeze one fully committed operation and one incomplete candidate. Truncate candidate at an owner-valid frame boundary then inside a frame; the oracle permits only the first committed operation. Corrupt first required frame separately; refuse recovery classification rather than skip it. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified journal frame/replay profile with fixture codec and isolated fuzz host..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

Test exact mode3 registered reservation F1 record decoder within existing WAL owner private role; no reader/writer opening or replay effect. Use independently frozen ID1-F record from Doc67 (163 bytes, SHA-256 e5e5f91fd53c04f2e3b770b3650e57b9e803cadf0f8104eac13b9a98b2446c54), originally WAL7 ordinal0, exact scoped IdentityReservationV1 for H1→H2 proposed ObjectID2. Freeze candidate format/ordinal context from admitted synthetic owner fixture, never fabricate provider barrier. Corpus original, all strict prefixes, added trailing octet, flipped recorded CRC-covered byte (retain stored CRC), wrong explicit mode2 request; owner checksum/shape checks apply before typed result. Detached structural evidence is not a durable barrier or replay operand. No alternate record scanning or live data. New private verification source proposal: exact fuzz/fuzz_targets/wal_replay.rs relative ../../../fuzz/fuzz_targets/wal_replay.rs to crates/samueldb-wal/src/record.rs as one private cfg(test)-only child under existing native d1c-id1 selected owner unit target. No standalone Cargo integration/fuzz target, dependency, production module, public export, changed previous ordinary graph or relocation. Preserve existing owner inline tests; exact independent future compiler path, owner role/feature closure, and P-SAFE unit graph must be confirmed; duplicate target or ordinary inclusion refuses. Existing fuzz package target matrix not expanded; this source is a private WAL unit child, not a new runtime or fuzz executable.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-wal/Cargo.toml.contract.md) · [record.contract.md](../../crates/samueldb-wal/src/record.contract.md) · [67-g2-durable-golden-vectors.md](../../docs/implementation/67-g2-durable-golden-vectors.md) · [65-wal-payload-and-chain-encoding.md](../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [checksum.contract.md](../../crates/samueldb-encoding/src/checksum.contract.md).

**REQ-C58CE32FB43E89818187-R197-01.** Selected record decoder MUST classify exact IdentityReservationV1 frame without producing terminal decision; incomplete or malformed record must never be salvaged as a shorter accepted prefix.

**TEST-C58CE32FB43E89818187-R197-01 (NotRun; verifies REQ-C58CE32FB43E89818187-R197-01).** NotRun: independently frozen ID1-F ordinal0 exact reservation yields structural fields H2/ObjectID2, no Commit/Abort or changed frontier/epoch. Truncate any prefix (including last CRC byte) or append octet, fail exact single-frame acceptance; flip byte in covered payload while retaining CRC, mismatch. Old mode2 explicit selector refuses record, not fallback. Independent expected CRC32C over declared 16-byte prefix and exact payload, no durable marker. Budget stop before required inspection remains resource refusal. Track original input unchanged, private scratch disposal and zero replay/effect calls.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** F1 unsealed-versus-sealed history recovery classification and actual crash/replay/provider proof remain independently held; no WAL replay implementation implied..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion fuzz/fuzz_targets/wal_replay.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): FUZZ-WAL-ID1-RECORD. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C58CE32FB43E89818187-R198-01.** Preserve exact approved role fuzz/fuzz_targets/wal_replay.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C58CE32FB43E89818187-R198-01 (NotRun; verifies REQ-C58CE32FB43E89818187-R198-01).** RV198-APPROVAL: compare exact fuzz/fuzz_targets/wal_replay.contract.md membership and scope FUZZ-WAL-ID1-RECORD with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 224 — D1C-ID1 scoped WAL implementation

**REQ-C58CE32FB43E89818187-R224-01.** Approved exact private d1c-id1 cfg(test) record child only, no standalone fuzz target or runtime byte scan. Independent Doc67 ID1-F expected bytes; every truncation, corruption of each byte with remaining CRC, and extra byte refuse exact frame; insufficient resource refuses, original input unchanged and checked held restoration, reservation never terminal.

**TEST-C58CE32FB43E89818187-R224-01 (verifies REQ-C58CE32FB43E89818187-R224-01).** id1_exact_record_every_truncation_and_corruption_refuses; compiler unit dep-info records exact original path. Final exact local evidence is separate; full runtime, provider crash/restart qualification and stable public format approval remain NotRun.
