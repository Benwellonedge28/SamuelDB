---
document_id: "SDB-DOC-D88103E17B71DB249997"
title: "Rust contract: crates/samueldb-recovery/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 17
package_revision: 242
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-recovery/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-recovery/src/lib.contract.md"
implementation_path: "crates/samueldb-recovery/src/lib.rs"
parent_contract: "docs/implementation/crates/recovery.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D88103E17B71DB249997-813FFB0E44","REQ-D88103E17B71DB249997-6D2BA34116","REQ-D88103E17B71DB249997-R151-01","REQ-D88103E17B71DB249997-R151-02","REQ-D88103E17B71DB249997-R159-01","REQ-D88103E17B71DB249997-R162-01","REQ-D88103E17B71DB249997-R196-01","REQ-D88103E17B71DB249997-R197-01","REQ-D88103E17B71DB249997-R222-01","REQ-D88103E17B71DB249997-R224-01","REQ-D88103E17B71DB249997-R225-01","REQ-D88103E17B71DB249997-R226-01","REQ-D88103E17B71DB249997-R227-REOPEN-01","REQ-D88103E17B71DB249997-R228-TYPED-HISTORY-01","REQ-D88103E17B71DB249997-R240-01","REQ-D88103E17B71DB249997-R242-01"]
test_ids: ["TEST-D88103E17B71DB249997-A2E94225D0","TEST-D88103E17B71DB249997-E3641F06A0","TEST-D88103E17B71DB249997-765BC025D7","TEST-D88103E17B71DB249997-R151-01","TEST-D88103E17B71DB249997-R151-02","TEST-D88103E17B71DB249997-R159-01","TEST-D88103E17B71DB249997-R162-01","TEST-D88103E17B71DB249997-R196-01","TEST-D88103E17B71DB249997-R197-01","TEST-D88103E17B71DB249997-R222-01","TEST-D88103E17B71DB249997-R224-01","TEST-D88103E17B71DB249997-R225-01","TEST-D88103E17B71DB249997-R226-01","TEST-D88103E17B71DB249997-R227-REOPEN-01","TEST-D88103E17B71DB249997-R228-TYPED-HISTORY-01","TEST-D88103E17B71DB249997-R240-01","TEST-D88103E17B71DB249997-R242-01"]
referenced_requirement_ids: ["F11","F19","F75"]
prior_document_sha256: "fd0b0b455d2ac7d2680722c2fd7c29eaf8fa41e1fadf4089415d835f8e5db20a"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b4102080328168439ed4dd3ee804ab9eb84eb3113d0075a3f84e8109bbc1c928"
paired_requirement_tests: [{"requirement":"REQ-D88103E17B71DB249997-R151-01","test":"TEST-D88103E17B71DB249997-R151-01","status":"NotRun"},{"requirement":"REQ-D88103E17B71DB249997-R151-02","test":"TEST-D88103E17B71DB249997-R151-02","status":"NotRun"},{"requirement":"REQ-D88103E17B71DB249997-R159-01","test":"TEST-D88103E17B71DB249997-R159-01","status":"NotRun"},{"requirement":"REQ-D88103E17B71DB249997-R162-01","test":"TEST-D88103E17B71DB249997-R162-01","status":"NotRun"},{"requirement":"REQ-D88103E17B71DB249997-R196-01","test":"TEST-D88103E17B71DB249997-R196-01","status":"NotRun"},{"requirement":"REQ-D88103E17B71DB249997-R197-01","test":"TEST-D88103E17B71DB249997-R197-01","status":"NotRun"},{"requirement":"REQ-D88103E17B71DB249997-R222-01","test":"TEST-D88103E17B71DB249997-R222-01","status":"NotRun"},{"requirement":"REQ-D88103E17B71DB249997-R224-01","test":"TEST-D88103E17B71DB249997-R224-01","status":"NotRun"},{"requirement":"REQ-D88103E17B71DB249997-R226-01","test":"TEST-D88103E17B71DB249997-R226-01","status":"NotRun"},{"requirement":"REQ-D88103E17B71DB249997-R227-REOPEN-01","test":"TEST-D88103E17B71DB249997-R227-REOPEN-01","status":"NotRun"},{"requirement":"REQ-D88103E17B71DB249997-R228-TYPED-HISTORY-01","test":"TEST-D88103E17B71DB249997-R228-TYPED-HISTORY-01","status":"NotRun"},{"requirement":"REQ-D88103E17B71DB249997-R240-01","test":"TEST-D88103E17B71DB249997-R240-01","status":"NotRun"},{"requirement":"REQ-D88103E17B71DB249997-R242-01","test":"TEST-D88103E17B71DB249997-R242-01","status":"NotRun"}]
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure evidence reconciliation/scrub fixture scope approval pending; real key, authentication, external freshness, provider/root activation, repair and actual recovered authority remain held."}
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"Owner approval exact provider-independent P011 structural parser/match and private test scope. Real P1R1 cipher, detached authenticated root/current freshness provider, key custody, live open and restore remain held; actual source/runtime NotRun."}
---

# Rust contract: crates/samueldb-recovery/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-recovery/src/lib.rs` · **Owner:** [recovery authority](../../../docs/implementation/crates/recovery.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F11](../../../docs/implementation/features/F11.md), [F19](../../../docs/implementation/features/F19.md), [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the recovery boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for recovery; bind declared sibling modules (analysis, recovery_state, redo, replay, scrub, undo, validation), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Provider façades preserve proof and format boundaries (R082)

RecoveryPlan is an inspectable proposal, VerifiedPrefix is scope-bound evidence produced only after required verification, and ReplayOutcome is not ordinary service readiness by itself. No public constructor/deserialization path can upgrade raw bytes or a dry-run report into VerifiedPrefix. Acceptance: a private candidate report can be read without invoking rollback, writer admission or replay.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Recovery façade consumes a scoped verified source selection and provides inspectable RecoveryPlan, VerifiedPrefix and ReplayOutcome without exposing stage mutation or writer impersonation. Validate scope before handing proof to the local owner; preserve distinction between terminal recovery and live admission. Failed planning drains temporary readers and hands retained evidence to resolution. Fixture caller cannot use planned frontier as proven eligible prefix or mint Ready from a diagnostic.

## Paired interface R091 · H10

[Integration rule H10](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h10) · [Counterpart](../../../crates/samueldb-checkpoint/src/lib.contract.md).

H10 consumer of checkpoint/src/lib current published proof through owner admission: verify exact source scope, selected root and terminal basis before attaching ReplayPlan and required pins. An older readable or private candidate is never promoted by this façade; release scoped temporary work on refusal while retaining dependencies needed to resolve. Fixture structurally complete image with unknown namespace outcome remains isolated; no current Ready.

## Implementation acceptance R096-STORAGE-08

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate PLAN-IS-NOT-READY: invoke read-only recovery planning for a valid selected scope and then invoke old apply-completion callback after the attempt is superseded. Planning alone makes no store, source, or provider writes; delayed callback cannot admit current service without matching new attempt, exact verified closure and owning coordinator evidence. Unwind private diagnostic resources while unresolved root references remain protected.

## End-to-end schedule R101-S07-3

[Implementation schedule S07](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#s07) · [Step 1](../../../crates/samueldb-archive-format/src/lib.contract.md#end-to-end-schedule-r101-s07-1) · [Step 2](../../../crates/samueldb-backup/src/lib.contract.md#end-to-end-schedule-r101-s07-2). Documentary acceptance only; not executed.

S07 recovery evidence, phase 3: For the published B1 control, require independently qualified exact target and source anchor before isolated verification. Attempt to substitute the AP1 artifact or private-stage claim in negative, and observe no replay or ordinary Ready. Release losing inspection resources; an isolated verified candidate still does not confer writable authority.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: public local recovery target must trace inspectable plan, selected verified prefix, accepted replay outcome and service readiness independently. Feed same logical cut as unsupported private candidate or wrong root; compare readiness and source-write count against independent staged/selected source ledger. Any logical activation inferred from physical inspection, or proof manufactured from public data fields, blocks acceptance.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: define bounded recovery façade after checkpoint and WAL proof contracts, local transaction application port and StoragePort structural observations are available. Accept exact authorized root scope, return plan/verified-prefix/replay facts as independently completed phases and leave live admission to composing owner. Missing closure is scoped quarantine, not fallback to older authority; public constructors cannot upgrade diagnostic view into verified prefix.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: verified scoped plan/physical observations qualify only their own phase and cannot open service. Complete owner-verified replay may support assembling current readiness after separate authority checks, while gaps or wrong root leave ordinary admission isolated. Release private planning work without discarding required proof; recovery owner retries exact original scope only after independent closure, not on existing healthy older root.

## Master clause reconciliation R120 M39-107

[Pinned master clause M39-107](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2600-L2600) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-107). Reviewed-partial; design only, runtime NotRun.

The recovery replay handoff must expose isolated verified replay scope and applicability separately from the composing owner's service activation. Export no generic constructor converting a plan into accepted replay outcome. Before returning completed facts, preserve exact verified terminal, original outcome evidence and matched root context. Unsupported/damaged required history must remain a blocked recovery result without an ordinary writer callback or new default profile.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: local synthetic D1C recovery façade may expose a scoped plan and checked physical evidence without activating service; ordinary readiness follows complete exact replay and composing authority. Missing original outcome/prefix or uncertain adoption keeps isolated, with required pins retained. Requalify full matched root/closure and owner-issued installed/reopened state; no hidden backend fallback or synthetic commit status.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Recovery orchestrates checkpoint, WAL and transaction evidence through existing allowed interfaces along with storage-api, catalog, core and error. It does not import a concrete native provider or backup implementation to infer a current live root from readable bytes. Missing original decision, compatible anchor or owner proof preserves scoped uncertainty and withholds Ready rather than reconstructing an independent log or transaction decision.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet PUBLIC-RECOVERY-PHASES, NotRun: run synthetic D1C exact checkpoint/WAL scope through plan, verified prefix, replay result and separate owning readiness. Independently record expected admitted phase transitions, then substitute a private plan object where confirmed replay is required. Reviewer confirms blocked ordinary readiness and no mutable side effect from inspectable plan, retaining source proof dependencies and disposal of only private work.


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
| Scalability | L65: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L1: Rust contract: crates/samueldb-recovery/src/lib.rs | Review section |
| Serialization | L27: Provider façades preserve proof and format boundaries (R082) | Review section |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D88103E17B71DB249997-813FFB0E44 | 12 | requirement_group |
| REQ-D88103E17B71DB249997-6D2BA34116 | 17 | requirement_group |
| TEST-D88103E17B71DB249997-A2E94225D0 | 22 | evidence_group |
| TEST-D88103E17B71DB249997-E3641F06A0 | 55 | evidence_group |
| TEST-D88103E17B71DB249997-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Narrow recovery façade for RecoveryPlan, VerifiedPrefix, ReplayOutcome and QuarantineReason. Bind verified source selection and qualified ports; inspection plans are inert, evidence types scoped, outcomes distinct from ordinary Ready. No unchecked constructors or hidden service activation.

Controlling and related design paths: [recovery.md](../../../docs/implementation/crates/recovery.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [recovery_state.contract.md](recovery_state.contract.md) · [analysis.contract.md](analysis.contract.md) · [validation.contract.md](validation.contract.md) · [lib.contract.md](../../samueldb-checkpoint/src/lib.contract.md) · [83-cross-crate-authority-boundaries.md](../../../docs/implementation/83-cross-crate-authority-boundaries.md).

### Normative behaviour and paired verification

**REQ-D88103E17B71DB249997-R151-01.** MUST keep the approved internal edge ceiling and isolate read-only diagnostic/plan interface from proof constructors, replay application and writer admission. No public parse/deserialization path can fabricate VerifiedPrefix or readiness from structurally valid metadata.

**TEST-D88103E17B71DB249997-R151-01 (NotRun; verifies REQ-D88103E17B71DB249997-R151-01).** Consumer imports recovery façade and submits a dry-run plan with claimed frontier 10 and matching human-readable row digest. It can inspect the plan, but attempts to construct VerifiedPrefix or invoke ordinary writable open via that plan fail; zero replay/apply or writer-enable effects.

**REQ-D88103E17B71DB249997-R151-02.** MUST accept only exact scoped source and current root/attempt proof for entry into owner-qualified recovery. A prior ReplayOutcome or candidate status is not permission to open another incarnation or attempt. Ensure unsupported feature/profile fails before provider initialization.

**TEST-D88103E17B71DB249997-R151-02 (NotRun; verifies REQ-D88103E17B71DB249997-R151-02).** Try to attach an authenticated ReplayOutcome for incarnation I1 and root R1 to recovery attempt A2 of I2 but same commit position, then request unsupported durable replay in G1-V. Both refuse; no root swap, writer receipt, or provider open from the façade; released inspection grants measured independently.

### Applicability and open decisions

Façade owns public boundary only; checkpoint/WAL/provider facts and coordinator decisions stay with their owners. No file repair or transaction authority.

**Open before D4:** Exact Safe Rust export list, proof sealing and runtime compilation need reviewed implementation.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

G2-D1/D1C selected local profile only. Recovery façade MUST expose separately scoped diagnostics, verified replay evidence and writer readiness. The paired fixture below is a planned independent acceptance test for this local candidate, not evidence of physical execution.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [57-restart-checkpoint-and-durability-evidence.md](../../../docs/implementation/57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-D88103E17B71DB249997-R159-01.** Recovery façade MUST expose separately scoped diagnostics, verified replay evidence and writer readiness.

**TEST-D88103E17B71DB249997-R159-01 (NotRun; verifies REQ-D88103E17B71DB249997-R159-01).** A provably incomplete suffix gives verified prefix evidence but no qualified truncation; no writable readiness.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `analysis.rs`, `lib.rs`, `recovery_state.rs`, `redo.rs`, `replay.rs`, `undo.rs`, `validation.rs`. Exclude from this cell: `protected_authority.rs`, `scrub.rs`. Role: Verified bootstrap/cut/required chain, contiguous allocation replay and transaction-owned application, fence unavailable if evidence missing; no protected authority, scrub/repair or restore promotion. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [analysis.contract.md](analysis.contract.md) · [recovery_state.contract.md](recovery_state.contract.md) · [redo.contract.md](redo.contract.md) · [replay.contract.md](replay.contract.md) · [undo.contract.md](undo.contract.md) · [validation.contract.md](validation.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 design candidate only; current D1C-ID1, G1-V and B1/H1 mode2 remain unchanged. No source authority, reclaim or writable historical promotion.

Controlling design references: [93-d1c-h1-archive-coverage.md](../../../docs/implementation/93-d1c-h1-archive-coverage.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md).

**REQ-D88103E17B71DB249997-R162-01.** Recovery facade MUST keep H1-ID1 private full validation and read-only projection behind the separate candidate selector; do not make recovery inspect adopt a writer fence or activate protected authority, scrub or physical repair.

**TEST-D88103E17B71DB249997-R162-01 (NotRun; verifies REQ-D88103E17B71DB249997-R162-01).** NotRun: Invoke proposed historical projection with complete bytes but without explicit archive variant selection; no writer-ready or historical output.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

Separate default-off rec-evidence-v1 lib/protected_authority/scrub, Error direct normal only. Positive finite independent protected evidence matching and exact original simulated page-byte scrub report. No actual crypto/key custody/freshness issuance, writer/root restoration, actual provider or repair path. Caller/test owns admitted measured original input/preheld moved result backing; no internal allocation or authority. Existing actual recovery profiles and selected B1/H1 semantics unchanged.

Controlling design references: [recovery.md](../../../docs/implementation/crates/recovery.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [314-r047-storage-recovery-authority.md](../../../docs/implementation/314-r047-storage-recovery-authority.md).

**REQ-D88103E17B71DB249997-R196-01.** Recovery pure facade MUST expose positive evidence reports without actual root/repair/crypto authority.

**TEST-D88103E17B71DB249997-R196-01 (NotRun; verifies REQ-D88103E17B71DB249997-R196-01).** RE-01: selected matching complete fixture yields evidence match and scrub report; no writer/repair or key API from result, default inactive. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure evidence reconciliation/scrub fixture scope approval pending; real key, authentication, external freshness, provider/root activation, repair and actual recovered authority remain held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

facade scope REC-BOOT-STRUCT1. REC-BOOT-STRUCT1: proposed default-off rec-boot-struct1 recovery selector, exactly existing lib.rs and protected_authority.rs plus inherited Error seven roles (lib,error,error_category,error_code,error_context,diagnostic,result), one normal Recovery→Error only; Error→none. No dev/build/native/external/proc-macro/host provider, Resource edge, actual manifest or other recovery selector. Native x86_64-unknown-linux-gnu Rust1.97.1/edition2021/resolver2 proposed same reference basis; existing REC-EVIDENCE-V1 unchanged.

Private structural P011 v1.0 parser accepts independently admitted complete immutable envelope span and caller-preheld checked inspection-work allowance, no authority supplied by bytes. Caller scope/profile/completeness/current stop already admitted; local inspect only authorized span, charge actual read/check before each referenced byte; unobserved/resource stop returns actual scoped refusal, never malformed verdict for uninspected content. Require ≥16 bytes completed span before header inspection, exact ASCII SDBBOOT1, decode major/minor little-endian and metadata u32; prove 16+extent equals actual span using checked conversion/add. If registered envelope extent valid but unsupported version, Unsupported without interpreting fields. For exact 1.0 require metadata length125 and file length141. Walk six fields strictly ordered IDs1..6, each header 8 bytes id LE16, flags LE16 exactly1, value length LE32; checked remaining extent before each bounded read, fixed widths [4,16,8,1,32,16]. ID1 exact P1R1; ID2 nonzero StoreID; ID3 generation u64 LE; ID4 one byte equal generation mod2 (0/1); ID5 exact opaque 32-byte claimed digest, not recomputed as proof; ID6 nonzero 16-byte proof-context ID. End precisely141, no trailing. Return structural borrowed BootMetadataView including original exact slice and six typed field views (generation/slot inline); no allocation/normalized reserialization or actual digest/crypto. Verified complete malformed domain returns InvalidValue; unsupported version Unsupported; exhausted inspection/cancel actual reached disposition. Generation value not current authority; zero not automatically invalid because original registry does not specify nonzero generation; parity required. No root/slot lookup, API accepts no path or key, no future minor registry or fallback. Independent scope check BootMatches(view, expected StoreID,generation,slot,digest,proof context) compares field claims with separately admitted expected exact fixture values, returns typed structural match/mismatch only, never evidence of signature/freshness/open or semantic authority. Current expected record deliberately comes from fixture author, not parsed data. No new Error codes/format assignment. Immutable original backing caller-owned, borrow lifetime only; no protected plaintext or provider effects.

Controlling design references: [recovery.md](../../../docs/implementation/crates/recovery.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [protected_authority.contract.md](protected_authority.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

**REQ-D88103E17B71DB249997-R197-01.** facade MUST preserve exact positive structural P011 parser/match without authenticated root or live capability.

**TEST-D88103E17B71DB249997-R197-01 (NotRun; verifies REQ-D88103E17B71DB249997-R197-01).** PB-L01 default selector absent; selected private parser returns structural view only, no root/key/open export. Rust NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** Owner approval exact provider-independent P011 structural parser/match and private test scope. Real P1R1 cipher, detached authenticated root/current freshness provider, key custody, live open and restore remain held; actual source/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev222 — REC-EVIDENCE-V1 scoped reference implementation

**REQ-D88103E17B71DB249997-R222-01.** The feature-gated facade reexports only synthetic evidence, comparison reports, inert receipt cursor proposals and caller-held scrub slots/budget. Default-off is inert. No writer, root, provider or repair API is exported; report promotion is a compile-negative test.

**TEST-D88103E17B71DB249997-R222-01 (verifies REQ-D88103E17B71DB249997-R222-01).** Run selected unit and compile-negative doc tests, default-off check, and graph comparison. Hosted and operational recovery tests remain NotRun. Final integrated evidence remains in the separate register; this does not activate broader profiles.


## Rev224 — D1C-ID1 checked recovery candidate

**REQ-D88103E17B71DB249997-R224-01.** Exact R160 D1C selected roles analysis, recovery_state, redo, replay, undo and validation in the owning facade. Pure structural checkpoint/WAL/Transaction candidate only; no real native open, repair, protected profile, credential, or Ready handoff.

**TEST-D88103E17B71DB249997-R224-01 (verifies REQ-D88103E17B71DB249997-R224-01).** Selected crate graph/test and old rec-evidence-v1 regression. No writer readiness inferred. Actual integrated evidence is recorded in the separate register.


## Rev225 — Exact inert terminal and physical evidence controls

**REQ-D88103E17B71DB249997-R225-01.** The selected D1C-ID1 exports a read-only inert TerminalInventory, never an original operation receipt or writer readiness. Old rec-evidence-v1 selection and dependency graph unchanged.

**TEST-D88103E17B71DB249997-R225-01 (verifies REQ-D88103E17B71DB249997-R225-01).** Selected positive and compile-negative test suites and both isolated profile strict Clippy; linked exact terminal fixture.


## Rev226 — borrowed materialization and recovery proof

**REQ-D88103E17B71DB249997-R226-01.** Expose replay_materialized_candidate and its inert private proof carrier only in selected D1C-ID1 module graph. No writer, root, receipt or result mint from structural replay.

**TEST-D88103E17B71DB249997-R226-01 (NotRun in design; verifies REQ-D88103E17B71DB249997-R226-01).** Compile-negative constructor and selected linked tests, older rec-evidence and default-off compatibility. Actual local scoped execution recorded separately.


## Rev227 — provider-borrowed reopened comparison

**REQ-D88103E17B71DB249997-R227-REOPEN-01.** Export only selected D1C-ID1 read-only reopened comparison and private candidate through existing module graph; no added dependency, qualified provider or live writer.

**TEST-D88103E17B71DB249997-R227-REOPEN-01 (NotRun in design; verifies REQ-D88103E17B71DB249997-R227-REOPEN-01).** Selected compilation and native linked comparison; default-off and prior rec-evidence regression. Scoped runtime evidence archived separately.


## Rev228 — selected canonical allocated-create history

**REQ-D88103E17B71DB249997-R228-TYPED-HISTORY-01.** Expose selected typed reopened comparison and its private candidate in existing D1C-ID1 module graph, keeping prior structural diagnostic API. No new edges, native adoption, read authority or receipt issuance.

**TEST-D88103E17B71DB249997-R228-TYPED-HISTORY-01 (NotRun in design; verifies REQ-D88103E17B71DB249997-R228-TYPED-HISTORY-01).** Selected compile-negative and linked typed native tests, older rec-evidence/default-off compatibility. Scoped runtime evidence archived separately.


## Revision 229 — Mixed recovery export

**REQ-D88103E17B71DB249997-R229-MIXED-01.** Expose distinct private-constructed read-only mixed candidate, never RecoveryState writer or publication capability. Preserve default-off and prior profiles. References: implementation/56 terminal evidence, 72 transaction execution and 73 typed keys and rows. Complete-retention slice continues to require exact historical version objects including tombstones, not compaction. Actual native fixture setup is non-production, no publication or receipt authority.

**TEST-D88103E17B71DB249997-R229-MIXED-01 (NotRun in design; verifies REQ-D88103E17B71DB249997-R229-MIXED-01).** Linked actual retained Native fixture with two typed creates, one allocated abort, four exact row commits including put/update/delete/reinsert and one independent standalone row abort. Check H4/F6/E2, eight terminal identities, three allocation records, complete row history including tombstone, and checked resource cleanup. Independently reconstructed stale old-version and original digest substitution must refuse typed comparison. Legacy create-only checkpoint selection remains separate. Scoped measured evidence archived separately.


## Revision 231 — Exact retained historical selection exports

**REQ-D88103E17B71DB249997-R231-HISTCUT-01.** Expose separate inert scope/target metadata, historical terminal kind, cut, distinct absence states and private constructed historical selection only. No new Cargo edge, active Temporal source, query binding, provider qualification, receipt or writer. Preserve existing mixed and prior diagnostic exports.

**TEST-D88103E17B71DB249997-R231-HISTCUT-01 (NotRun in design; verifies REQ-D88103E17B71DB249997-R231-HISTCUT-01).** Actual retained Native fixture with exact two distinct create descriptors and allocated abort, four two-model row batches, and standalone row abort. CommitThrough(1) at ordinal3 H2/F1/E1 excludes allocated abort at ordinal5 H3/F1/E1; CommitThrough(2) selects actual later descriptor; CommitThrough(6) excludes standalone abort at unchanged F6. Verify earlier absent object, row absence, typed live and tombstone evidence; wrong terminal kind/End/future position/foreign coordinate unavailable; changed scope incomparable; malformed key refuses; after actual selected CURRENT change original historical handle refuses new projections and reselection. Compiled private handle construction refusal. No B1/H1/SDL/Temporal or production qualification claimed; measured evidence delivered separately.


## Revision 237 — Actual isolated P011 structural fixture evidence

Actual selected rec-boot-struct1 compiles only root and protected_authority structural metadata branch. No public bootstrap view/API, live provider or writer capability export. Original pure synthetic evidence reports and D1C selectors retain separate reachability. Private cfg(test) child only exactly protected_bootstrap_metadata.rs.


## Revision 240 — separate synthetic typed archive genesis fixture candidate

REQ-D88103E17B71DB249997-R240-01: Expose typed archive synthetic fixture and private selection only under its own default-off selector. Existing materialized checks and other profiles retain separate ownership.

TEST-D88103E17B71DB249997-R240-01 (NotRun documentary obligation): Actual independently linked three-sealed-member typed Create, reserve/Abort, two multi-row commits and later pending reservation, verify seven exact independently expected cuts, scoped original outcomes, retained row values/deletion and no future exposure. Require exact member/target/provenance mismatch, stale old-version despite canonical original request, changed later payload with recomputed framing, foreign grant, cancellation and full checked release. Existing d1c-id1 regression and compile-failure proof isolation; no source/provider enrollment or destination materialization/production qualification. Actual local fixture evidence separate; proposed fixture selector does not activate broader H1 or Query graph.


## Revision 242 — Local continuation façade

**REQ-D88103E17B71DB249997-R242-01.** Expose replay_archive_continuation_fixture only under existing default-off archive-typed-fixture; no dependency, workspace, lock or public live authority change. Opaque output is inert local fixture history, not read permit, receipt or writable restore.

**TEST-D88103E17B71DB249997-R242-01 (NotRun in design; verifies REQ-D88103E17B71DB249997-R242-01).** Selected local archive and ordinary D1C profiles build and strict Clippy pass; disabled feature must not expose the continuation API. Scoped actual evidence recorded separately.
