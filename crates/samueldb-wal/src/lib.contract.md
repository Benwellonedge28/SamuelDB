---
document_id: "SDB-DOC-99694CEC9F6D60576BE8"
title: "Rust contract: crates/samueldb-wal/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 238
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-wal/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-wal/src/lib.contract.md"
implementation_path: "crates/samueldb-wal/src/lib.rs"
parent_contract: "docs/implementation/crates/wal.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-99694CEC9F6D60576BE8-813FFB0E44","REQ-99694CEC9F6D60576BE8-6D2BA34116","REQ-99694CEC9F6D60576BE8-R151-01","REQ-99694CEC9F6D60576BE8-R151-02","REQ-99694CEC9F6D60576BE8-R159-01","REQ-99694CEC9F6D60576BE8-R162-01","REQ-99694CEC9F6D60576BE8-R196-01","REQ-99694CEC9F6D60576BE8-R222-01","REQ-99694CEC9F6D60576BE8-R224-01","REQ-99694CEC9F6D60576BE8-R238-01"]
test_ids: ["TEST-99694CEC9F6D60576BE8-A2E94225D0","TEST-99694CEC9F6D60576BE8-E3641F06A0","TEST-99694CEC9F6D60576BE8-765BC025D7","TEST-99694CEC9F6D60576BE8-R151-01","TEST-99694CEC9F6D60576BE8-R151-02","TEST-99694CEC9F6D60576BE8-R159-01","TEST-99694CEC9F6D60576BE8-R162-01","TEST-99694CEC9F6D60576BE8-R196-01","TEST-99694CEC9F6D60576BE8-R222-01","TEST-99694CEC9F6D60576BE8-R224-01","TEST-99694CEC9F6D60576BE8-R238-01"]
referenced_requirement_ids: ["F09","F11"]
prior_document_sha256: "e3dbf3594215309b10b762251626951408299523ea0ad2695a895032fa8b0b29"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "22e8203d42c97b71572d09530071c10ffacba66a756a57087a944b30b746a15c"
paired_requirement_tests: [{"requirement":"REQ-99694CEC9F6D60576BE8-R151-01","test":"TEST-99694CEC9F6D60576BE8-R151-01","status":"NotRun"},{"requirement":"REQ-99694CEC9F6D60576BE8-R151-02","test":"TEST-99694CEC9F6D60576BE8-R151-02","status":"NotRun"},{"requirement":"REQ-99694CEC9F6D60576BE8-R159-01","test":"TEST-99694CEC9F6D60576BE8-R159-01","status":"NotRun"},{"requirement":"REQ-99694CEC9F6D60576BE8-R162-01","test":"TEST-99694CEC9F6D60576BE8-R162-01","status":"NotRun"},{"requirement":"REQ-99694CEC9F6D60576BE8-R196-01","test":"TEST-99694CEC9F6D60576BE8-R196-01","status":"NotRun"},{"requirement":"REQ-99694CEC9F6D60576BE8-R222-01","test":"TEST-99694CEC9F6D60576BE8-R222-01","status":"NotRun"},{"requirement":"REQ-99694CEC9F6D60576BE8-R224-01","test":"TEST-99694CEC9F6D60576BE8-R224-01","status":"NotRun"},{"requirement":"REQ-99694CEC9F6D60576BE8-R238-01","test":"TEST-99694CEC9F6D60576BE8-R238-01","status":"NotRun"}]
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure WAL diagnostic projection scope approval pending; real sink, operational field classification, WAL append/replay/decision authority remain unchanged."}
---

# Rust contract: crates/samueldb-wal/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-wal/src/lib.rs` · **Owner:** [wal authority](../../../docs/implementation/crates/wal.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F11](../../../docs/implementation/features/F11.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the wal boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for wal; bind declared sibling modules (archive, flush, log, reader, record, sequence, validation, writer), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## AP1 verdict composition and lifecycle façades (R082)

Expose replay verification separately from durable append, with writer qualification established outside decoding. A parsed frame or locally written prefix never constructs a durable barrier receipt. The minimal verifier must be usable without opening a writable WAL or importing runtime publication controls.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

WAL public seam accepts qualified scoped writer or scanner with canonical record profile and budgets. Keep staged-byte evidence distinct from durable covered-prefix proof; recovery and transaction layers consume only the named proof kinds. Unqualified build/profile cannot create a live WAL by importing façade. Fixture compile-level writer callback cannot synthesize durable acknowledgement from parsed Record or append progress.

## Paired interface R091 · H11

[Integration rule H11](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h11) · [Counterpart](../../../crates/samueldb-recovery/src/redo.contract.md).

H11 verified-decision evidence boundary toward recovery/src/redo via analysis/replay and the existing transaction owner, not a direct application call: expose exact typed WAL structural/proof results separately from authorized decisions. Keep terminal locator and checked candidate dependencies until scope comparison completes. Fixture CRC-valid frame or append-progress receipt cannot substitute for a qualified committed decision with exact batch proof.

## Implementation acceptance R097-STORAGE-21

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate RAW-WAL-EVIDENCE-TYPE: expose valid bounded structural record to authorized decoder, then try to treat it as exact scoped committed decision and again as durable ACK. Structural decode cannot satisfy either owner seam without existing receipt and barrier proofs. Failure drops local parse scratch while retaining required prefix pin through actual owner resolution. Qualified D1C append/flush verification remains separate from all logical transaction decisions.

## End-to-end schedule R100-S07-1

[Implementation schedule S07](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s07) · [Step 2](../../../crates/samueldb-wal/src/sequence.contract.md#end-to-end-schedule-r100-s07-2) · [Step 3](../../../crates/samueldb-wal/src/log.contract.md#end-to-end-schedule-r100-s07-3). Documentary acceptance only; not executed.

S07 public WAL request boundary, phase 1: admit existing D1C scoped writer intent and exact bounded accepted record plan through designated façade. Test a caller supplying plausible Record or raw incarnation fields but missing qualified writer context. Control obtains narrowly scoped WAL operation, not logical ownership; unqualified request opens no write and releases its temporary grants.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: inspect the synthetic D1C WAL public surface for distinct writer/scanner admission, structural record evidence, qualified covered-prefix barrier and owner terminal. Independently offer checksum-valid Commit record and before-barrier append evidence; neither can mint qualified ACK or logical decision through façade. Check zero extra WAL writes or implicit live opening on refusal; temporary readers release independently of protected required prefix.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: export planned writer/record/position/barrier boundary only after structural record, scoped provider and actual barrier requirements are defined; keep raw append progress, qualified covered prefix and logical decision distinct. Transaction/recovery consume owned facts without backlink dependencies. No implicit file creation or durable activation from import, and ordinary code cannot synthesize qualified durable marker from public location or a parsed Commit.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: qualified scoped structural decode can supply WalRecord facts, whereas verified covered barrier plus owner-authorized exact decision are separate dependencies. Unsupported profile or incomplete prefix refuses stronger outcome before serving readiness. Return/discharge only owned private read buffers; replay or append retry requires qualified same scope and original identity when effects maybe exist, never parsed Commit cast to durable ACK.

## Master clause reconciliation R119 M39-097

[Pinned master clause M39-097](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2590-L2590) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m39-097). Reviewed-partial; design only, runtime NotRun.

The WAL public boundary must preserve independent flush/durability evidence distinct from structural frame and confirmed write progress. A caller cannot pass decoded Commit, checked CRC or file byte count alone to a path requiring scoped durable-prefix barrier ownership. In the synthetic local profile independently named owner needs original fence/object/cursor match before ACK, and unresolved barrier must remain same original effect instead of automatic retry.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: WAL public admission first applies only to qualified selected synthetic D1C scope, with distinct structural record, confirmed physical extent, barrier eligibility and owner terminal facts. Unsupported mode or unqualified mandatory barriers keep writer disabled, without substituting G1-V or readback. Requalify exact writer/object/terminal coverage and owner proof before durable status; importing façade supplies no authority.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: WAL public surface uses approved storage-api/platform/encoding/core/resource/error contracts to distinguish append progress and physical records from eligible scoped barrier proof. No direct concrete native, transaction or recovery import to report decision or Ready. Incomplete barrier or unsupported mode returns stopped physical evidence, never a typed durable completion shortcut.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet WAL-FACADE-PROOF-NONCONVERSION, NotRun: expose bounded verified synthetic D1C WalRecord but omit covered-prefix durability evidence; caller must not obtain eligible durable ACK solely from public type or readable append. Independent actual provider barrier and terminal locator serve exact control. Reviewer captures interface/effect traces, no import-triggered open, and retained original unresolved operation when barrier withheld.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L47: literal candidate | Review context |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L47: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-99694CEC9F6D60576BE8-813FFB0E44 | 12 | requirement_group |
| REQ-99694CEC9F6D60576BE8-6D2BA34116 | 17 | requirement_group |
| TEST-99694CEC9F6D60576BE8-A2E94225D0 | 22 | evidence_group |
| TEST-99694CEC9F6D60576BE8-E3641F06A0 | 55 | evidence_group |
| TEST-99694CEC9F6D60576BE8-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Public crate root exposes only the reviewed WalWriter, WalRecord, WalPosition and DurableBarrier boundaries and approved sibling modules. Inputs are qualified scoped provider/format facts; outputs are structural, append-progress and covered-prefix evidence, never transaction authority.

Controlling and related design paths: [wal.md](../../../docs/implementation/crates/wal.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [04-wal-and-local-commit.md](../../../docs/implementation/04-wal-and-local-commit.md) · [record.contract.md](record.contract.md) · [flush.contract.md](flush.contract.md) · [writer.contract.md](writer.contract.md).

### Normative behaviour and paired verification

**REQ-99694CEC9F6D60576BE8-R151-01.** MUST enforce declared direct dependency ceiling storage-api/encoding/platform/core/resource/error, with reviewed normal/build/dev, target and feature qualifications. No concrete storage-native, transaction, recovery, checkpoint or backup import; import cannot open a provider or activate WAL.

**TEST-99694CEC9F6D60576BE8-R151-01 (NotRun; verifies REQ-99694CEC9F6D60576BE8-R151-01).** Inspect minimal compiled caller closure after actual source activation. Add transaction or storage-native edge under optional feature and attempt unqualified default import opening a WAL: qualification blocks each; no provider call recorded. Expose reviewed surface only and preserve disabled G1-V path.

**REQ-99694CEC9F6D60576BE8-R151-02.** MUST keep parsed WalRecord, WalPosition/append progress, and qualified DurableBarrier distinct, with no public unchecked conversion of read or append evidence into proven durability or logical receipt.

**TEST-99694CEC9F6D60576BE8-R151-02 (NotRun; verifies REQ-99694CEC9F6D60576BE8-R151-02).** Construct a valid decoded Commit and positively written extent, attempt public promotion to covered proof without current provider barrier: compile-negative/API refusal. Correctly typed covered proof can be consumed by transaction owner only; no logical effect from WAL facade.

### Applicability and open decisions

A qualified G2 WAL component only; no runtime side effects or durable claim merely from Rust crate activation.

**Open before D4:** Exact reviewed root exports, sealing/privacy and package build closure are open; compile and behavior acceptance NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

WAL evidence represented as new logical authority.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-99694CEC9F6D60576BE8-R159-01.** WAL facade MUST produce only existing qualified physical read/append/barrier evidence; Transaction alone classifies logical decisions. No new owner, dependency or implicit provider boot.

**TEST-99694CEC9F6D60576BE8-R159-01 (NotRun; verifies REQ-99694CEC9F6D60576BE8-R159-01).** NotRun: Exercise parsed complete frame and append offset via synthetic facade without matching barrier; neither yields caller Commit/Abort.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `flush.rs`, `lib.rs`, `reader.rs`, `record.rs`, `sequence.rs`, `validation.rs`, `writer.rs`. Exclude from this cell: `archive.rs`, `log.rs`. Role: Exact typed admitted mode3 reservation/terminal encoding, bounded append/read validation, sequence and exact barrier facts; no archive or external diagnostics route. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [flush.contract.md](flush.contract.md) · [reader.contract.md](reader.contract.md) · [record.contract.md](record.contract.md) · [sequence.contract.md](sequence.contract.md) · [validation.contract.md](validation.contract.md) · [writer.contract.md](writer.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 design candidate only; current D1C-ID1, G1-V and B1/H1 mode2 remain unchanged. No source authority, reclaim or writable historical promotion.

### Archive-id1-only module delta
The archive-id1 cell inherits the exact seven selected mode3 WAL files (flush, lib, reader, record, sequence, validation and writer) and adds only existing archive.rs for bounded sealed history enrollment and verified locator proof. log.rs remains excluded. Do not reach archive.rs in separate D1C-ID1 or G1-V invocations. No storage-native direct edge, no archive ownership over source terminal decisions or live mutation.

Controlling design references: [93-d1c-h1-archive-coverage.md](../../../docs/implementation/93-d1c-h1-archive-coverage.md) · [archive.contract.md](archive.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-99694CEC9F6D60576BE8-R162-01.** WAL facade MUST keep H1-ID1 sealed extent facts behind explicit archive candidate selection while using existing storage-api/header and WAL-validator ownership; no concrete backup or recovery import, writer activation or implied legacy H1 selection.

**TEST-99694CEC9F6D60576BE8-R162-01 (NotRun; verifies REQ-99694CEC9F6D60576BE8-R162-01).** NotRun: A current mode3 WAL reader configured without archive candidate supports baseline validation but refuses historical extent API selection.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

Separate default-off wal-diag-v1 lib/log.rs and Resource/Error only, positive typed redacted diagnostic projection from independently supplied authoritative outcome/status evidence, no operation append/lookup/retry, provider, WAL format or sink execution. Preserve existing D1C and archive replay graph. No unchecked operation proof or terminal publication; default inert.

Controlling design references: [wal.md](../../../docs/implementation/crates/wal.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [346-r051-wal-checkpoint-contract.md](../../../docs/implementation/346-r051-wal-checkpoint-contract.md).

**REQ-99694CEC9F6D60576BE8-R196-01.** WAL diagnostic facade MUST preserve inert bounded report separate from actual WAL authority and other approved profiles.

**TEST-99694CEC9F6D60576BE8-R196-01 (NotRun; verifies REQ-99694CEC9F6D60576BE8-R196-01).** WD-01: selected fixture yields diagnostic record only, no writer/replay API; default inert and D1C unchanged. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure WAL diagnostic projection scope approval pending; real sink, operational field classification, WAL append/replay/decision authority remain unchanged..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 222 — WAL-DIAG-V1 scoped implementation

**REQ-99694CEC9F6D60576BE8-R222-01.** R222 exposes only a bounded synthetic diagnostic projection and its independent fixture admission/evidence inputs. No actual WAL read/write, replay, qualified provider, sink or outcome authority; default module inert.

**TEST-99694CEC9F6D60576BE8-R222-01 (verifies REQ-99694CEC9F6D60576BE8-R222-01).** Verify selected projection and default-off compile; reject absent writer/replay capability and unsupported stage. This companion preserves earlier design claims and keeps wider runtime/release qualification NotRun.


## Revision 224 — D1C-ID1 scoped WAL implementation

**REQ-99694CEC9F6D60576BE8-R224-01.** Exact mode3 roles record, sequence, reader, validation, writer, flush and lib only. Export inert record, candidate segment, physical stage and original-context interfaces, no archive, replay/transaction authority, dynamic provider or production format claim. wal-diag-v1 keeps existing private log source independent.

**TEST-99694CEC9F6D60576BE8-R224-01 (verifies REQ-99694CEC9F6D60576BE8-R224-01).** Check actual compiler roles and selected public facade tests. Final exact local evidence is separate; full runtime, provider crash/restart qualification and stable public format approval remain NotRun.


## Revision 238 — Exact archive-id1 structural owner

**REQ-99694CEC9F6D60576BE8-R238-01.** Select and expose only existing archive source role under archive-id1. Borrowed exact sealed history and typed physical/commit record selection are structural evidence, not source/cut/receipt or provider authority. Ordinary d1c-id1 graph excludes archive module.

**TEST-99694CEC9F6D60576BE8-R238-01 (NotRun in design; verifies REQ-99694CEC9F6D60576BE8-R238-01).** Native selected owner tests and independently computed literal sealed digest/chain fixtures; missing middle reservation member, wrong original header, existing base object reuse, truncation and corrupt later seal, wrong record kind or structural end locator, resource refusal/cancellation and measured grant settlement. Verify actual selected graph and ordinary d1c-id1 regression. Local evidence indexed separately; actual source enrollment/pins, B1/H1 complete semantic replay and publication remain independent.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.
