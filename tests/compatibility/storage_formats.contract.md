---
document_id: "SDB-DOC-C5522ABFBCA20529D63F"
title: "Rust contract: tests/compatibility/storage_formats.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "tests/compatibility/storage_formats.rs"
contract_level: 5
design_path: "tests/compatibility/storage_formats.contract.md"
implementation_path: "tests/compatibility/storage_formats.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C5522ABFBCA20529D63F-813FFB0E44","REQ-C5522ABFBCA20529D63F-6D2BA34116","REQ-C5522ABFBCA20529D63F-R151-01","REQ-C5522ABFBCA20529D63F-R151-02","REQ-C5522ABFBCA20529D63F-R159-01","REQ-C5522ABFBCA20529D63F-R165-01","REQ-C5522ABFBCA20529D63F-R193-01","REQ-C5522ABFBCA20529D63F-R195-01","REQ-C5522ABFBCA20529D63F-R196-01"]
test_ids: ["TEST-C5522ABFBCA20529D63F-A2E94225D0","TEST-C5522ABFBCA20529D63F-A7E75369AE","TEST-C5522ABFBCA20529D63F-C887F60636","TEST-C5522ABFBCA20529D63F-R151-01","TEST-C5522ABFBCA20529D63F-R151-02","TEST-C5522ABFBCA20529D63F-R159-01","TEST-C5522ABFBCA20529D63F-R165-01","TEST-C5522ABFBCA20529D63F-R193-01","TEST-C5522ABFBCA20529D63F-R195-01","TEST-C5522ABFBCA20529D63F-R196-01"]
referenced_requirement_ids: ["F08","F09","F56","P099"]
prior_document_sha256: "8bf2b2f03ed3de12a11caff4701c76a8fde46e08fadb196e44cd163685dd99c6"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6cbd95e70db374bd1dbde3b9f911fd7ef4e8d2eb448325e98d7861e864de373e"
paired_requirement_tests: [{"requirement":"REQ-C5522ABFBCA20529D63F-R151-01","test":"TEST-C5522ABFBCA20529D63F-R151-01","status":"NotRun"},{"requirement":"REQ-C5522ABFBCA20529D63F-R151-02","test":"TEST-C5522ABFBCA20529D63F-R151-02","status":"NotRun"},{"requirement":"REQ-C5522ABFBCA20529D63F-R159-01","test":"TEST-C5522ABFBCA20529D63F-R159-01","status":"NotRun"},{"requirement":"REQ-C5522ABFBCA20529D63F-R165-01","test":"TEST-C5522ABFBCA20529D63F-R165-01","status":"NotRun"},{"requirement":"REQ-C5522ABFBCA20529D63F-R193-01","test":"TEST-C5522ABFBCA20529D63F-R193-01","status":"NotRun"},{"requirement":"REQ-C5522ABFBCA20529D63F-R195-01","test":"TEST-C5522ABFBCA20529D63F-R195-01","status":"NotRun"},{"requirement":"REQ-C5522ABFBCA20529D63F-R196-01","test":"TEST-C5522ABFBCA20529D63F-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Exact storage-format byte registry and qualified read/open provider."}
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"public mode1/2 writer, general format migration and AP1/protected formats"}
approved_design_scopes: ["VERIFY-EMBEDDED-d1c-id1: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/compatibility/storage_formats.rs

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/compatibility/storage_formats.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../docs/implementation/features/F08.md), [F09](../../docs/implementation/features/F09.md), [F56](../../docs/implementation/features/F56.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Versioned CV1/F1 and read-only opening oracle: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compare known exact bytes; unknown required bit refuses, read-only open doesn't write and prior verified root stays unchanged.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Executable examples and independent proof boundaries (R081)

Test separately qualified read and write outcomes from golden images. A qualified read-only mount performs zero repair or metadata writes. Unknown required flags refuse ordinary open before effects; source bytes and original winning root remain unchanged.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M32-013](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m32-013).

Table of exact registered reader/writer requirement pairs independently labels byte decode, read-only opening and write authority. A recognized but read-only old format can pass exact decoding while still refusing a writer. A writer upgrade needs exact source-format marker and separately verified provider, not just an internally consistent checksum. Assert the compatibility witness never makes durable readiness claims itself.

## Implementation handoff R085

[Build order and qualification evidence](../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Take exact D1C V1 mode-2 meta vector and a separately valid mode-1 control. A typed durable request under mismatched mode must refuse before mutable store actions; a separately requested G1-V success must never touch either. Emit byte-vector validation independently of scope, mode and readiness verdict.

## Paired interface R092 · V01

[Integration rule V01](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v01) · [Counterpart](../../tests/integration/storage_reorganization_and_repair.contract.md).

V01 format half paired with storage_reorganization_and_repair: for one qualified old/new layout duo, checker binds existing required feature tags and exact object format identities; mode-compatible decode says nothing about safe cutover or whether a tombstone elsewhere is represented. Control separately tests unknown required layout tag and must refuse ordinary open. Emit physical compatibility, mutation mode and expected source coverage as separate witnesses.

## Paired interface R093 · V05

[Integration rule V05](../../docs/implementation/424-r093-complete-cross-module-handoff.md#v05) · [Counterpart](../../tests/fault/process_crash.contract.md).

V05 recognition half paired with fault/process_crash: exact published D1C V1 Mode 2 meta has 68 bytes; qualified mode-2 decoder and mismatched mode-1 request have distinct decisions on same fixture. A structural parse success cannot select root, validate complete WAL or prove readiness. Emit identifier/mode/format match and root evidence class separately; no path migration or mutation on wrong mode.

## Implementation acceptance R094-TESTS-10

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A10 condition: got D1C 68-byte V1 metadata against two supported fixture readers. Interrupt on mode mismatch before acquiring mutator. Refusal causes zero namespace modifications. Test exact mode match separately; parser acceptance still needs proof before ordinary readiness. Release parser buffers and record expected byte count, selected mode, provider-open count and typed Unsupported vs admitted mode result.

## End-to-end schedule R100-V02-1

[Implementation schedule V02](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v02) · [Step 2](../../fuzz/fuzz_targets/wal_replay.contract.md#end-to-end-schedule-r100-v02-2) · [Step 3](../../tests/integration/backup_restore.contract.md#end-to-end-schedule-r100-v02-3). Documentary acceptance only; not executed.

V02 setup: sequentially qualify synthetic D1C mode-2 V1 metadata and B1 historical archive C with exact k=7 and separately entitled retained abort F. Freeze source read/writer mode and authoritative original cut proof, independent of archive byte validity. Use intact and missing-F candidates with separately verified structural frames. Scenario NotRun.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R100-V02-1 sign-off binds exact Mode 2 Store.meta golden, the admitted reader/writer/format tuple, independent expected cut C and required F abort identity without deriving these from archive content. Require exact decode and separate coverage, then note that complete frame recognition cannot serve as restore authority. Missing original trusted-cut or exact format/mode observation leaves Incomplete, not proven compatible.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build named reader/writer matrix only after samueldb-storage-native/src/manifest.rs and samueldb-encoding/src/format_version.rs supply qualified registry/metadata handling. Freeze published exact old/new golden and independent mode flags prior to read-only checks and any separately admitted writer control. Recovery test consumes mode and structure evidence, not implicit valid root; absent registry or write-sentinel observer blocks compatibility and forbids conversion by blind retry.

## Failure decisions R114

[Effect, cleanup and retry rules](../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R100-V02-1: wrong required mode or registry is expected clean refusal ahead of ordinary open. Observed in-place conversion/provider mutation or normal readiness from byte parse alone is Fail. Missing mode/effect sentinel is Incomplete; profile unavailable is Unsupported. Preserve V1 bytes and independent cut/coverage records, rerun using separate untouched clone and authorized requested mode, with no implicit G1-V fallback.

## Master clause reconciliation R118 M41-012

[Pinned master clause M41-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2834-L2834) · [Reconciliation register](../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m41-012). Reviewed-partial; design only, runtime NotRun.

Split compatibility verdict into structural epoch decode, exact typed read eligibility and write eligibility. With a declared mode-1 object and separately requested mode-2 writer, successful known-byte inspection cannot authorize typed durable open or silent upgrade. Verify provider is never mutated during comparison, and older unknown required feature refuses rather than clearing flag. Owner's format matrix, not retained readable bytes, supplies allowed reader/writer claims.

## Release qualification relevance R123

[Named release boundaries](../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified durable format and explicit reader/writer matrix gate. D1C mode 2, any legacy signed/profiled byte variants and current selected authority are separate from G1-V memory state. Missing exact mode/format fixture or provider opening evidence leaves durable compatibility unsupported or incomplete; reject before writes, do not auto-convert old bytes or retry explicitly requested durability as volatile.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use owner-scoped qualified read/write mode evidence via samueldb-encoding/src/format_version.rs and samueldb-storage-native/src/manifest.rs; matching format tags are test fixture data, not owner claims. Do not call low-level provider to upgrade an unsupported store or bypass exact required features. Missing qualified format/current-root proof limits verdict to structural inspection, no mutable open or compatibility signoff.

## Implementation evidence packet R132

[Optional profile review and evidence](../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VQ05 mode worksheet: use published 68-byte Mode-2 Store.meta V1 and separate valid mode-1 control; verify structural decode, exact requested mode and read/write admission as independent rows. A mode mismatch maintains original image and zero mutable provider calls. Keep independently labelled source format/target-reader tuple, validation evidence and no-write observation; no implicit mode conversion or retry as G1-V. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R110 | Review section |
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
| Recovery | L79: Failure decisions R114 | Review section |
| Serialization | L1: Rust contract: tests/compatibility/storage_formats.rs | Review section |
| Compatibility | L1: Rust contract: tests/compatibility/storage_formats.rs | Review section |
| Observability | L67: Implementation sign-off evidence R105 | Review section |
| Testing | L1: Rust contract: tests/compatibility/storage_formats.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C5522ABFBCA20529D63F-813FFB0E44 | 12 | requirement_group |
| REQ-C5522ABFBCA20529D63F-6D2BA34116 | 17 | requirement_group |
| TEST-C5522ABFBCA20529D63F-A2E94225D0 | 22 | evidence_group |
| TEST-C5522ABFBCA20529D63F-A7E75369AE | 67 | evidence_group |
| TEST-C5522ABFBCA20529D63F-C887F60636 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Testkit owns independent frozen golden format/semantic version fixtures for the exact G2 D1/D1C profile. Format identity and logical type/cut semantics are separate; verify exact bytes, not implementation-generated expected values.

Controlling and related design paths: [91-d1c-crash-evidence-matrix.md](../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [70-d1c-typed-embedded-profile.md](../../docs/implementation/70-d1c-typed-embedded-profile.md) · [71-d1c-catalog-records.md](../../docs/implementation/71-d1c-catalog-records.md) · [89-d1c-safe-provider-and-fencing.md](../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [02-core-api-identities.md](../../docs/implementation/02-core-api-identities.md) · [67-g2-durable-golden-vectors.md](../../docs/implementation/67-g2-durable-golden-vectors.md) · [74-d1c-semantic-vectors.md](../../docs/implementation/74-d1c-semantic-vectors.md) · [segment.contract.md](../../crates/samueldb-storage-native/src/segment.contract.md).

### Normative behaviour and paired verification

**REQ-C5522ABFBCA20529D63F-R151-01.** MUST reject unknown required header/version/feature or incorrect extent before typed interpretation, even when integrity checksum validates. D1C immutable descriptors use existing required registered layout; no downgrade to earlier provider/format by parser success.

**TEST-C5522ABFBCA20529D63F-R151-01 (NotRun; verifies REQ-C5522ABFBCA20529D63F-R151-01).** Select exact admitted format header and matching stored payload; mutate required version/layout or critical flag and recompute CRC. Candidate decoder refuses qualified typed transfer. Control valid original bytes and extent pass only the exact profile, not implicit write compatibility to another version.

**REQ-C5522ABFBCA20529D63F-R151-02.** MUST test logical compatibility direction independently from physical bytes; preserve exact ID/type/scale metadata where required and coherent frontier/receipt semantics through a qualified restore. A valid older root or byte equality cannot authorize newer writer.

**TEST-C5522ABFBCA20529D63F-R151-02 (NotRun; verifies REQ-C5522ABFBCA20529D63F-R151-02).** Use typed D1C catalog descriptor and required value bytes with authorized separate scale metadata. Remove mandatory companion/effect evidence or change catalog epoch while keeping physical checksum valid; refuse exact equivalence/readiness. Wrong target incarnation/generation cannot obtain writer even if bytes are identical.

### Applicability and open decisions

No new wire discriminants, format freeze, codec implementation, migration promotion or qualified adapter by test declaration.

**Open before D4:** Exact pinned byte vectors and actual independent reader/restore, provider and compatibility matrix execution remain NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Compatibility fixture MUST fail an unsupported required format before mutation and retain source bytes. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [57-restart-checkpoint-and-durability-evidence.md](../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-C5522ABFBCA20529D63F-R159-01.** Compatibility fixture MUST fail an unsupported required format before mutation and retain source bytes.

**TEST-C5522ABFBCA20529D63F-R159-01 (NotRun; verifies REQ-C5522ABFBCA20529D63F-R159-01).** Byte cut K required bit 2 with old reader; open refuses and archive bytes remain unchanged.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 165 — Parallel owner-contract reconciliation

Conditional presentation/test contract only. Existing G1-V, D1C-ID1, archive-id1 and protected/remote gates remain unchanged; no new CLI/server/SDK/test selection. Test exact independently expected mode1/2 historical bytes separately from mode3 standalone reservation/allocation records and B1-ID1/H1-ID1 versioned archive evidence. Qualified mode3 parser cannot be inferred from matching older records; unsupported/candidate-only protected format held. Candidate mode3 and archive parsing tests are prospective distinct cells, not new targets.

Controlling design references: [77-d1c-b1-archive-byte-format.md](../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [95-d1c-h1-exact-target-restore.md](../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [75-d1c-implementation-gates.md](../../docs/implementation/75-d1c-implementation-gates.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-C5522ABFBCA20529D63F-R165-01.** MUST compare exact specified format identities without treating structural equality as cross-profile compatibility.

**TEST-C5522ABFBCA20529D63F-R165-01 (NotRun; verifies REQ-C5522ABFBCA20529D63F-R165-01).** Proposed NotRun: abstract golden mode2 B1 version1.0 vs mode3 B1-ID1 v1.1 with equal row totals; verify separate accepted scope and explicit mismatch classification, no writable target.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Compare bytes against frozen owner-declared version fixtures, never just roundtrip with the same writer. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F08.md](../../docs/implementation/features/F08.md) · [F09.md](../../docs/implementation/features/F09.md) · [F56.md](../../docs/implementation/features/F56.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [416-r085-first-implementation-handoff.md](../../docs/implementation/416-r085-first-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md).

**REQ-C5522ABFBCA20529D63F-R193-01.** Unknown required format semantics MUST prevent opening as an equivalent known format.

**TEST-C5522ABFBCA20529D63F-R193-01 (NotRun; verifies REQ-C5522ABFBCA20529D63F-R193-01).** Use one known read-only frame and matching exact bytes; supply corresponding fixture with unsupported required selector. Assert no writer acquisition and no root replacement even when independently checked prefix equals known bytes. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Exact storage-format byte registry and qualified read/open provider..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Only first mode3 Store.meta admission and exact identity corridor, not general multi-format migration. Original mode2 preassigned byte fixture remains separate. Use valid mode3 known bootstrap and independent metadata offsets/cut witness from owning exact revision; validate fresh native provider as separate evidence. New explicit verification target proposal in existing samueldb-example-embedded manifest: target storage_formats, exact relative path ../../tests/compatibility/storage_formats.rs, existing selector d1c-id1 defaults off; use only exact corresponding host normal and test graph from current root/host records (dev testkit and encoding, zero build, no extra owner edges), explicit selected test name; unrelated automatic discovery and mixed profiles excluded. Test invokes public owner and separately frozen oracle; no private-state access. Root/host manifest amendment for this exact target must be explicitly approved.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [91-d1c-crash-evidence-matrix.md](../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [70-d1c-typed-embedded-profile.md](../../docs/implementation/70-d1c-typed-embedded-profile.md) · [74-d1c-semantic-vectors.md](../../docs/implementation/74-d1c-semantic-vectors.md).

**REQ-C5522ABFBCA20529D63F-R195-01.** Mode3 fixture MUST open only with selected matching scoped mode3 evidence; mode1/2 or foreign store bootstrap cannot be relabeled compatible or rewritten.

**TEST-C5522ABFBCA20529D63F-R195-01 (NotRun; verifies REQ-C5522ABFBCA20529D63F-R195-01).** NotRun: valid mode3 fresh StoreID A H1/F0/E0, verify exact matching metadata identity and empty root; substitute mode2 fixture V1 from Doc74 and assert refusal with source bytes unchanged. Independent observer determines header/mode, root identity and zero writer on failure. Matching raw readable bytes without required scope cannot suffice.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** public mode1/2 writer, general format migration and AP1/protected formats.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion tests/compatibility/storage_formats.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): VERIFY-EMBEDDED-d1c-id1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C5522ABFBCA20529D63F-R196-01.** Preserve exact approved role tests/compatibility/storage_formats.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C5522ABFBCA20529D63F-R196-01 (NotRun; verifies REQ-C5522ABFBCA20529D63F-R196-01).** RV196-APPROVAL: compare exact tests/compatibility/storage_formats.contract.md membership and scope VERIFY-EMBEDDED-d1c-id1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 238 — exact local verification implementation

Actual NativeFence original bootstrap and immutable genesis publication followed by ReopenInspection under freshly acquired existing owner; frozen Doc67 mode3 header/manifest/CURRENT/WAL compared byte-for-byte, independent actual WAL replay candidate H1/F0/E0 with empty facts. Exact Doc74 V1 mode2 is deliberately installed only in exclusive disposable fixture, rejected by StoreMeta and owner read-only inspection; original bytes and other members unchanged. Foreign identity rejected. No public writable reopen, provider certification, or mode conversion.

**REQ-R238-STORAGE_FORMATS-01.** Preserve exact original fixture owner, checked byte and resource observations, and separate physical barrier evidence, replay candidate and live authority.

**TEST-R238-STORAGE_FORMATS-01 (NotRun pending independent release qualification).** Run each named actual selected native test using fresh disposable closed fixture scope; compare independent literal bytes, candidate cut and refusal. Local execution evidence is separate from released qualification status.

The mode2 mismatch path explicitly settles the original read-only retained bootstrap custody after refusal, with an independent zero-held-resource observation; unchanged bytes alone would not prove this.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.
