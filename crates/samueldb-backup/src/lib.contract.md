---
document_id: "SDB-DOC-86D194C3EC8FFE20E0AC"
title: "Rust contract: crates/samueldb-backup/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-backup/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-backup/src/lib.contract.md"
implementation_path: "crates/samueldb-backup/src/lib.rs"
parent_contract: "docs/implementation/crates/backup.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-86D194C3EC8FFE20E0AC-813FFB0E44","REQ-86D194C3EC8FFE20E0AC-6D2BA34116","REQ-86D194C3EC8FFE20E0AC-R154-01","REQ-86D194C3EC8FFE20E0AC-R154-02","REQ-86D194C3EC8FFE20E0AC-R162-01","REQ-86D194C3EC8FFE20E0AC-R196-01"]
test_ids: ["TEST-86D194C3EC8FFE20E0AC-A2E94225D0","TEST-86D194C3EC8FFE20E0AC-E3641F06A0","TEST-86D194C3EC8FFE20E0AC-8FD252933C","TEST-86D194C3EC8FFE20E0AC-R154-01","TEST-86D194C3EC8FFE20E0AC-R154-02","TEST-86D194C3EC8FFE20E0AC-R162-01","TEST-86D194C3EC8FFE20E0AC-R196-01"]
referenced_requirement_ids: ["F19","F58","F64","F75"]
prior_document_sha256: "3fa14e948dec3cd18c2dde1b5afefea66b26b85d5e84c0f51c2f699a88789fa6"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b55d8baf8461e098866e164a747dfe4b7df75b4ff1a04b96390ac20a01f26ca1"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-86D194C3EC8FFE20E0AC-813FFB0E44","REQ-86D194C3EC8FFE20E0AC-6D2BA34116"],"dependency":["TEST-86D194C3EC8FFE20E0AC-8FD252933C"],"verification":["TEST-86D194C3EC8FFE20E0AC-8FD252933C"]}}
paired_requirement_tests: [{"requirement":"REQ-86D194C3EC8FFE20E0AC-R154-01","test":"TEST-86D194C3EC8FFE20E0AC-R154-01","status":"NotRun"},{"requirement":"REQ-86D194C3EC8FFE20E0AC-R154-02","test":"TEST-86D194C3EC8FFE20E0AC-R154-02","status":"NotRun"},{"requirement":"REQ-86D194C3EC8FFE20E0AC-R162-01","test":"TEST-86D194C3EC8FFE20E0AC-R162-01","status":"NotRun"},{"requirement":"REQ-86D194C3EC8FFE20E0AC-R196-01","test":"TEST-86D194C3EC8FFE20E0AC-R196-01","status":"NotRun"}]
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure admitted cut-plan fixture requires exact scope approval; real distributed coordinator, authenticated protected key custody, cold restore, archive layout and actual recoverability held."}
---

# Rust contract: crates/samueldb-backup/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-backup/src/lib.rs` · **Owner:** [backup authority](../../../docs/implementation/crates/backup.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F19](../../../docs/implementation/features/F19.md), [F58](../../../docs/implementation/features/F58.md), [F64](../../../docs/implementation/features/F64.md), [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the backup boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for backup; bind declared sibling modules (archive, backup, distributed_cut, incremental, point_in_time, restore, snapshot, verification), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## AP1 verdict composition and lifecycle façades (R082)

Expose inspect/verify, restore staging and promotion as distinct operations. Verified backup material may describe an isolated recovery candidate, but the façade must not coerce it into an active writer handle. A successful dry run followed by generic open must still observe the original live authority.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Public backup lifecycle exposes capture, verify, isolated inspection status and published artifact evidence separately; carry artifact digest, exact cutoff and custody scope between phase-specific operations. Compile-level integration cannot pass a staged plan where published evidence is required. Release file/lease resources at the owning cancellation or completion boundary. Fixture a structurally verified archive cannot select writable promotion through convenience APIs.

## Paired interface R091 · H09

[Integration rule H09](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h09) · [Counterpart](../../../crates/samueldb-backup/src/protected_cut.contract.md).

H09 producer of protected-operation admission to backup/src/protected_cut: accept qualified current source cut and explicitly requested archive custody independently before passing a scoped capture request. Separate staged artifact, verified evidence and published receipt across the façade; release request allocations on refusal. Fixture authenticated live-source permission with no archive-custody grant does not reach protected capture or an unprotected fallback.

## Implementation acceptance R096-STORAGE-05

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate EVIDENCE-BY-PHASE: drive capture, completed export, verification and isolated inspection through public ports. At each stage intentionally substitute the preceding phase's typed evidence into an operation demanding stronger proof; upfront refusal must leave source/destination unchanged. Successful verified archive and passed drill remain distinct evidence outputs. Drop only owned candidate leases on cancellation; previously published exact archive remains available under separate authorization.

## End-to-end schedule R101-S07-2

[Implementation schedule S07](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#s07) · [Step 1](../../../crates/samueldb-archive-format/src/lib.contract.md#end-to-end-schedule-r101-s07-1) · [Step 3](../../../crates/samueldb-recovery/src/lib.contract.md#end-to-end-schedule-r101-s07-3). Documentary acceptance only; not executed.

S07 phase separation, phase 2: Compare that AP1 proof with the separate synthetic control that completes the authorized B1 capture and exact publication. An AP1 descriptor or an interrupted B1 private capture cannot produce a published B1 receipt. Negative closes only staging under its own ownership and retains independently held source protection.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: exercise B1 phase handoffs through the public backup surface with independent source/target identity and publication ledger. Feed completed frozen capture but no verified artifact publication to inspection path; accept only the separately published and authorized control. Refusal must not open writable destination or reinterpret source cut. Keep separately owned source/candidate resources observable until they properly drain.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: expose capture/export/verify/inspection after scoped storage-api, checkpoint, WAL, recovery and security contract seams are available. Keep artifact holder and authorized destination caller as separate scope owners, and route only exact published proof to ordinary isolated restore intake. Do not expose promotion or make newer archive labels default; private cut, byte verification and separately proved read-only recovery are independently authorized phases.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: accepted capture returns scoped frozen cut; completed qualified publication returns separate artifact proof, and authorized verified inspection is still read-only. Lost export result must resolve same destination attempt, while denied inspection leaves published artifact intact. Only candidate-owned scratch can drain; do not feed capture evidence into verifier as a published receipt or auto-promote a successful read-only drill.

## Master clause reconciliation R117 M23-014

[Pinned master clause M23-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1134-L1134) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m23-014). Reviewed-partial; design only, runtime NotRun.

Treat verified restoration evidence as scoped to exact artifact, cutoff, eligible destination custody/profile and named oracle. Replacing any of these requires fresh verification and qualified isolated test; copying or repacking byte-identical members under a separately authorized archive does not transfer drill success by digest similarity alone. Keep publication receipt distinct from verification and testing statuses, and do not claim a runtime drill from documentary examples.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: synthetic B1 capture, published artifact, verification and isolated read-only inspection are independently qualified outward phases, with optional H1 extent admitted separately. Missing artifact/target proof disables later phase without undoing completed earlier owner work or exposing writer readiness. Requalify exact original attempted publication or read-only cut/custody before later action; no implicit promote/replace.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: expose scoped capture, publication, verification and isolated read-only inspection through backup's own façade over permitted recovery/checkpoint/security/WAL/storage contracts. Do not export native handles or import cluster, migration or transaction engine to make current writer/readiness claims. Unqualified phase refuses at its own boundary; old verified archive does not grant restore custody or writer promotion.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet BACKUP-PHASE-NONCONVERSION, NotRun: compare public capture, privately staged artifact, qualified published receipt, exact verification and isolated read-only inspection outputs against independent owner phase ledger. Negative attempts to pass prior-phase evidence into later operation or request writable promotion from inspection. No source/target mutation or stronger receipt from rejected conversion; reviewer checks qualified control result and each refused handoff independently.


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
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | L51: literal candidate | Review context |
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
| REQ-86D194C3EC8FFE20E0AC-813FFB0E44 | 12 | requirement_group |
| REQ-86D194C3EC8FFE20E0AC-6D2BA34116 | 17 | requirement_group |
| TEST-86D194C3EC8FFE20E0AC-A2E94225D0 | 22 | evidence_group |
| TEST-86D194C3EC8FFE20E0AC-E3641F06A0 | 55 | evidence_group |
| TEST-86D194C3EC8FFE20E0AC-8FD252933C | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/backup.md](../../../docs/implementation/crates/backup.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: Public backup lifecycle exposes capture, verify, isolated inspection status and published artifact evidence separately; carry artifact digest, exact cutoff and custody scope between phase-specific operations. Compile-level integration cannot pass a staged plan where published evidence is required. Release file/lease resources at the owning cancellation or completion boundary. Fixture a structurally verified archive cannot select writable promotion through convenience APIs. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for backup; bind declared sibling modules (archive, backup, distributed_cut, incremental, point_in_time, restore, snapshot, verification), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-86D194C3EC8FFE20E0AC-813FFB0E44, REQ-86D194C3EC8FFE20E0AC-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Dependency boundary: expose scoped capture, publication, verification and isolated read-only inspection through backup's own façade over permitted recovery/checkpoint/security/WAL/storage contracts. Do not export native handles or import cluster, migration or transaction engine to make current writer/readiness claims. Unqualified phase refuses at its own boundary; old verified archive does not grant restore custody or writer promotion.; existing IDs TEST-86D194C3EC8FFE20E0AC-8FD252933C | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R114; L72: Failure decision: accepted capture returns scoped frozen cut; completed qualified publication returns separate artifact proof, and authorized verified inspection is still read-only. Lost export result must resolve same destination attempt, while denied inspection leaves published artifact intact. Only candidate-owned scratch can drain; do not feed capture evidence into verifier as a published receipt or auto-promote a successful read-only drill. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R132; L96: Worksheet BACKUP-PHASE-NONCONVERSION, NotRun: compare public capture, privately staged artifact, qualified published receipt, exact verification and isolated read-only inspection outputs against independent owner phase ledger. Negative attempts to pass prior-phase evidence into later operation or request writable promotion from inspection. No source/target mutation or stronger receipt from rejected conversion; reviewer checks qualified control result and each refused handoff independently.; existing IDs TEST-86D194C3EC8FFE20E0AC-8FD252933C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-86D194C3EC8FFE20E0AC-813FFB0E44, REQ-86D194C3EC8FFE20E0AC-6D2BA34116 and existing verification identifiers TEST-86D194C3EC8FFE20E0AC-8FD252933C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed backup, capture and restore surface -> admitted lifecycle requests and phase-labelled evidence; import inert.

Controlling and related design paths: [backup.md](../../../docs/implementation/crates/backup.md) · [restore.contract.md](restore.contract.md) · [protected_cut.contract.md](protected_cut.contract.md).

### Normative behaviour and paired acceptance

**REQ-86D194C3EC8FFE20E0AC-R154-01.** Facade MUST expose only approved profile-specific operations, not invent a generic cross-format restore fallback.

**TEST-86D194C3EC8FFE20E0AC-R154-01 (NotRun; verifies REQ-86D194C3EC8FFE20E0AC-R154-01).** NotRun: Request protected artifact through unqualified plain restore mode; public entry refuses before opening members.

**REQ-86D194C3EC8FFE20E0AC-R154-02.** Facade MUST keep private provider handles and writer-promotion grants out of read-only backup inspection outputs.

**TEST-86D194C3EC8FFE20E0AC-R154-02 (NotRun; verifies REQ-86D194C3EC8FFE20E0AC-R154-02).** NotRun: Probe public RestoreVerification for unrestricted writer handle conversion; no callable exposed route.

### Applicability and remaining decisions

Facade owns backup orchestration, not provider, security or storage mutation authority.

**Open before D4:** Rust export graph and profile-specific API evidence remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 candidate only, read-only synthetic scope. Preserve mode2, G1-V and source ID1 profiles, bytes, IDs, ownership and independently scoped authority. No new runtime/physical qualification.

### Exact archive-id1 planned source module set
Select existing lib.rs, backup.rs, archive.rs, snapshot.rs, restore.rs, verification.rs and point_in_time.rs. Exclude distributed_cut.rs, incremental.rs and protected_cut.rs. Archive-id1 explicitly supports two separately selected B1-ID1 and H1-ID1 families under verified mode3; a B1 request cannot activate H1 or vice versa, no legacy fallback, no AP1/migration. Public archive owner consumes injected read/qualified publication ports separately from ordinary Core ready. No writable restore result. Actual import/feature and runtime proof still NotRun.

Controlling design references: [76-d1c-backup-cut-and-publication.md](../../../docs/implementation/76-d1c-backup-cut-and-publication.md) · [78-d1c-backup-state-and-receipts.md](../../../docs/implementation/78-d1c-backup-state-and-receipts.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [point_in_time.contract.md](point_in_time.contract.md) · [restore.contract.md](restore.contract.md).

**REQ-86D194C3EC8FFE20E0AC-R162-01.** The backup facade MUST require explicit B1-ID1 expectation and verified source mode3 and expose only scoped read-only evidence; neither archive selection nor a mode mismatch may activate legacy B1, H1 restore, key access or a protected provider.

**TEST-86D194C3EC8FFE20E0AC-R162-01 (NotRun; verifies REQ-86D194C3EC8FFE20E0AC-R162-01).** NotRun: Pass an archive request for mode2 to the candidate facade and observe refusal before staging or provider admission; old fixture remains readable through its independent path.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

BKP-CUT-V1 default-off lib/distributed_cut/incremental/protected_cut isolates pure complete evidence matching and cut proposal. Accept only admitted synthetic owner proof records and measured immutable inventory, return private coherent cut/interval/custody plan, no actual backup artifact, signer, unwrap key, recoverability or writer. Resource/Error only, no real coordinator/storage/wal/security call, no logical source data authority. Existing archive-id1/B1/H1 profile selectors unchanged. No public encoding assigned.

Controlling design references: [backup.md](../../../docs/implementation/crates/backup.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md).

**REQ-86D194C3EC8FFE20E0AC-R196-01.** Backup pure facade MUST provide complete positive evidence plan without converting synthetic proof to actual cut/artifact authority.

**TEST-86D194C3EC8FFE20E0AC-R196-01 (NotRun; verifies REQ-86D194C3EC8FFE20E0AC-R196-01).** BC-01: exact fixture yields agreed cut plan; attempt use as actual B1/H1 or protected writer authorization unavailable; default inactive. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure admitted cut-plan fixture requires exact scope approval; real distributed coordinator, authenticated protected key custody, cold restore, archive layout and actual recoverability held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Exact selected inert fixture implementation

**REQ-86D194C3EC8FFE20E0AC-R235-FIXTURE-01.** Separate default-off bkp-cut-v1 synthetic proof matching facade, Resource/Error only; no B1/H1, protected restore, writer or key. Prior broader runtime and protected cryptographic activation remain held.

**TEST-86D194C3EC8FFE20E0AC-R235-FIXTURE-01 (NotRun in design; verifies REQ-86D194C3EC8FFE20E0AC-R235-FIXTURE-01).** Execute selected approved fixture positive and exact mismatch/coverage/scope controls, check charged cleanup and no partial result. Actual selected graph and runtime evidence recorded separately.


## Revision 238 — Detached B1/H1 exact reference fixture

Separate selected mode3 archive fixture facade exposes detached B1 byte assembly/inspection and bound expected snapshot, independently recomputed empty-state reserve-only ledger evidence, exact H1 sealed extent assembly/inspection and private physical-prefix cut comparison. No ordinary store read/restore, no live provider, no authorization, no source pin, no writer, no receipt or publication; prior pure BKP-CUT-V1 remains separate.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.


## Revision 240 — Exact typed B1 state observation

Rev240 additive separate typed B1 observation path selected only within existing archive-id1. Same existing Checkpoint/StorageApi normal graph; typed preparation requires exact private MaterializedCutProof and retained ReopenedMaterialization, independently supplied complete expected media/cut/H/physical coverage and state digest. No new production writer, publication, restore, receipt, current authorization or provider authority.

## Rev262 — Selected whole retained roster comparison façade

The existing restore façade exports `CopyRosterPlan`, `CopyRosterStatus`, `CopyRosterObservation` and selected whole-roster comparison only under default-off `private-staging-plan-disposition-fixture`. Complete and exact next are logical observed census dispositions only after complete independent actual current typed prefix comparison and full original source mapping/request validation. No prospective image input, writer, public receipt, current authorization, unknown terminal resolution or release capability. Static owner must authenticate actual retained plan/current provenance and independently scoped authority; ordinary/archive typed-only API unchanged.
