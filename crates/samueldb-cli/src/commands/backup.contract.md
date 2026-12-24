---
document_id: "SDB-DOC-86C04C27354F5878DB16"
title: "Rust contract: crates/samueldb-cli/src/commands/backup.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-cli/src/commands/backup.rs"
contract_level: 4
design_path: "crates/samueldb-cli/src/commands/backup.contract.md"
implementation_path: "crates/samueldb-cli/src/commands/backup.rs"
parent_contract: "docs/implementation/crates/cli.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-86C04C27354F5878DB16-813FFB0E44","REQ-86C04C27354F5878DB16-6D2BA34116","REQ-86C04C27354F5878DB16-R154-01","REQ-86C04C27354F5878DB16-R154-02","REQ-86C04C27354F5878DB16-R165-01","REQ-86C04C27354F5878DB16-R193-01","REQ-86C04C27354F5878DB16-R195-01","REQ-86C04C27354F5878DB16-R196-01","REQ-86C04C27354F5878DB16-R196-02","REQ-86C04C27354F5878DB16-R235-01"]
test_ids: ["TEST-86C04C27354F5878DB16-A2E94225D0","TEST-86C04C27354F5878DB16-FEAEA5B23F","TEST-86C04C27354F5878DB16-66BC268FF8","TEST-86C04C27354F5878DB16-R154-01","TEST-86C04C27354F5878DB16-R154-02","TEST-86C04C27354F5878DB16-R165-01","TEST-86C04C27354F5878DB16-R193-01","TEST-86C04C27354F5878DB16-R195-01","TEST-86C04C27354F5878DB16-R196-01","TEST-86C04C27354F5878DB16-R196-02","TEST-86C04C27354F5878DB16-R235-01"]
referenced_requirement_ids: ["F20","F26","F55","F58"]
prior_document_sha256: "03b8008bb763f3f8786b9ffe1510b85e5e34eb97e1d02fbabefa83d6099d32e1"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "386b11cd3f8d1c6d738228f6080af35970fdfc6aa65bdc2682e0450f2d62da73"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-86C04C27354F5878DB16-813FFB0E44","REQ-86C04C27354F5878DB16-6D2BA34116"],"dependency":["TEST-86C04C27354F5878DB16-66BC268FF8"],"verification":["TEST-86C04C27354F5878DB16-66BC268FF8"]}}
paired_requirement_tests: [{"requirement":"REQ-86C04C27354F5878DB16-R154-01","test":"TEST-86C04C27354F5878DB16-R154-01","status":"NotRun"},{"requirement":"REQ-86C04C27354F5878DB16-R154-02","test":"TEST-86C04C27354F5878DB16-R154-02","status":"NotRun"},{"requirement":"REQ-86C04C27354F5878DB16-R165-01","test":"TEST-86C04C27354F5878DB16-R165-01","status":"NotRun"},{"requirement":"REQ-86C04C27354F5878DB16-R193-01","test":"TEST-86C04C27354F5878DB16-R193-01","status":"NotRun"},{"requirement":"REQ-86C04C27354F5878DB16-R195-01","test":"TEST-86C04C27354F5878DB16-R195-01","status":"NotRun"},{"requirement":"REQ-86C04C27354F5878DB16-R196-01","test":"TEST-86C04C27354F5878DB16-R196-01","status":"NotRun"},{"requirement":"REQ-86C04C27354F5878DB16-R196-02","test":"TEST-86C04C27354F5878DB16-R196-02","status":"NotRun"},{"requirement":"REQ-86C04C27354F5878DB16-R235-01","test":"TEST-86C04C27354F5878DB16-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Backup command grammar, exact descriptor/status schema and qualified storage/retention adapters."}
r195_review: {"disposition":"CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["CLI0-CATALOG: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cli/src/commands/backup.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cli/src/commands/backup.rs` · **Owner:** [cli authority](../../../../docs/implementation/crates/cli.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F20](../../../../docs/implementation/features/F20.md), [F26](../../../../docs/implementation/features/F26.md), [F55](../../../../docs/implementation/features/F55.md), [F58](../../../../docs/implementation/features/F58.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Qualified snapshot/frontier + retention/key proof → recoverable descriptor

This file operates inside the cli boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Pin base+ordered log, stage checked objects and verify cutoff/classification before publish

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt/Unavailable for missing range, key or coherent cut

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Remove archived log segment, verify coverage excludes cutoff and restore refused
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Operational command admission and evidence (R080)

Read and report actual covered cutoff separately from requested cutoff and verification stage. If a gap blocks the requested cutoff, never label an earlier artifact as successful for it. Status lookup must not create another backup.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ReportBackupCoverage(requested cutoff, verified descriptor, qualification evidence) → scoped result or no claimed coverage.** Pass exact target through to backup authority; check returned descriptor includes that cut and relevant verification class before displaying success. A verified earlier cut does not make a later requested cutoff successful. Release inspection pins on refusal without mutating archive.

## Paired interface R091 · K01

[Integration rule K01](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k01) · [Counterpart](../../../../crates/samueldb-cli/src/commands/restore.contract.md).

**K01 producer → CLI Restore (crates/samueldb-cli/src/commands/restore.rs).** Expose owner-verified BackupCoverage only for the exact archive identity, recovery cut, and verification class. Backup status alone is not proof that a later cut is restorable. End inspection releases source archive pins; a missing log link leaves later interval unavailable.

## Implementation acceptance R095-OPS-04

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B04.** Request cutoff 101 with owner evidence covering 100 and 101 in first fixture; result may name verified 101 exactly. Remove required log link between those cuts and rerun: coverage for 101 refuses without substituting 100 as requested success. Release transient archive pins and do not alter stored retention or invoke restore.

## End-to-end schedule R099-O04-1

[Implementation schedule O04](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o04) · [Step 2](../../../../crates/samueldb-cli/src/commands/restore.contract.md#end-to-end-schedule-r099-o04-2) · [Step 3](../../../../apps/samueldb-admin/src/main.contract.md#end-to-end-schedule-r099-o04-3). Documentary acceptance only; not executed.

**O04 · Identify recoverable cut.** Ask owning backup authority to verify exact archive identity and cutoff C, preserving requested cutoff separately from known coverage. Valid complete archive yields descriptor; remove one required segment and no success claim for C. Retire inspection pins without touching backup bytes.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Coverage sign-off.** Identify authorized archive and requested cutoff on real backup authority, and independently recompute ordered log/manifest coverage at that cut. Remove one mandatory segment: no verified coverage for the originally requested later cutoff, no fallback success at an earlier one, no pinned inspection resources remaining. Existence of the backup file is not sufficient evidence.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Request exact scoped archive/cut on existing backup owner and consume ArchiveManifest/retention proof through authorized inspection. Owner verifies recoverability and returns governed status; CLI presents exact requested versus covered cut without retaining writer authority. Missing required range, custody or proof refuses claimed coverage, with no earlier-cut substitution or restore launch.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Requested cutoff beyond qualified coverage is explicit incomplete/refusal; release inspection pins and do not silently return earlier cut as success. If create request was already admitted but delivery is uncertain, query backup owner by original operation and described cut before submitting again. Unverified staging is not verified recoverability or permission to restore.

## Master clause reconciliation R117 M25-009

[Pinned master clause M25-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1169-L1169) · [Reconciliation register](../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m25-009). Reviewed-partial; design only, runtime NotRun.

Keep requested cutoff, collected scope, independently verified recoverability and local delivery state in distinct report fields. A cutoff validated for one database incarnation does not prove recoverability for another with identical name. Read-only inspection may return qualified prior evidence; accepting a creation request or lists of completed segments cannot substitute for verification or start restore.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Backup coverage and cutoff verification are D1C/B1-side qualified capabilities if admitted, outside volatile G1-V. Need actual source cut and ordered archive/receipt coverage, complete trust/custody and gap refusal from backup owner. Leave missing proof unqualified and report no verified recovery coverage; earlier valid cut cannot certify later requested one.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Backup is an explicit allowed CLI edge; consume scoped ArchiveManifest and coverage/result evidence without importing WAL, storage or checkpoint internals. The CLI can't reconstruct missing cutoff from local file indices or put archives into live recovery. Refuse unavailable requested cut or report ineligible evidence; use only backup-owner receipt for completion.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

**CLI backup-cut worksheet.** In separately qualified D1C/B1 fixture request exact cutoff 101, with independent expected log-chain coverage through 101; positive output must keep requested and verified cutoff equal. Delete one required interval in control while earlier cutoff 100 remains readable: no verified 101 claim or implicit substitution. Retain scoped backup-owner coverage, typed CLI report/exit evidence and released inspect pins; no writer opened by inspection.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L27: Operational command admission and evidence (R080) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-86C04C27354F5878DB16-813FFB0E44 | 12 | requirement_group |
| REQ-86C04C27354F5878DB16-6D2BA34116 | 17 | requirement_group |
| TEST-86C04C27354F5878DB16-A2E94225D0 | 22 | evidence_group |
| TEST-86C04C27354F5878DB16-FEAEA5B23F | 55 | evidence_group |
| TEST-86C04C27354F5878DB16-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cli.md](../../../../docs/implementation/crates/cli.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: **ReportBackupCoverage(requested cutoff, verified descriptor, qualification evidence) → scoped result or no claimed coverage.** Pass exact target through to backup authority; check returned descriptor includes that cut and relevant verification class before displaying success. A verified earlier cut does not make a later requested cutoff successful. Release inspection pins on refusal without mutating archive. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Pin base+ordered log, stage checked objects and verify cutoff/classification before publish; existing IDs REQ-86C04C27354F5878DB16-813FFB0E44, REQ-86C04C27354F5878DB16-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R127; L90: **Dependency/authority guard:** Backup is an explicit allowed CLI edge; consume scoped ArchiveManifest and coverage/result evidence without importing WAL, storage or checkpoint internals. The CLI can't reconstruct missing cutoff from local file indices or put archives into live recovery. Refuse unavailable requested cut or report ineligible evidence; use only backup-owner receipt for completion.; existing IDs TEST-86C04C27354F5878DB16-66BC268FF8 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R113; L72: **Failure decisions:** Requested cutoff beyond qualified coverage is explicit incomplete/refusal; release inspection pins and do not silently return earlier cut as success. If create request was already admitted but delivery is uncertain, query backup owner by original operation and described cut before submitting again. Unverified staging is not verified recoverability or permission to restore. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R135; L96: **CLI backup-cut worksheet.** In separately qualified D1C/B1 fixture request exact cutoff 101, with independent expected log-chain coverage through 101; positive output must keep requested and verified cutoff equal. Delete one required interval in control while earlier cutoff 100 remains readable: no verified 101 claim or implicit substitution. Retain scoped backup-owner coverage, typed CLI report/exit evidence and released inspect pins; no writer opened by inspection.; existing IDs TEST-86C04C27354F5878DB16-66BC268FF8 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-86C04C27354F5878DB16-813FFB0E44, REQ-86C04C27354F5878DB16-6D2BA34116 and existing verification identifiers TEST-86C04C27354F5878DB16-66BC268FF8 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

CLI backup presentation of authoritative snapshot and log coverage, not backup authority.

Controlling and related design paths: [cli.md](../../../../docs/implementation/crates/cli.md).

### Normative behaviour and paired acceptance

**REQ-86C04C27354F5878DB16-R154-01.** MUST accept only a coherent cutoff and required ordered log range proven by the backup authority before rendering a recoverable result

**TEST-86C04C27354F5878DB16-R154-01 (NotRun; verifies REQ-86C04C27354F5878DB16-R154-01).** NotRun: remove sequence 4 from required 1–6 log range and assert CLI emits gap rather than a recoverable cutoff

**REQ-86C04C27354F5878DB16-R154-02.** MUST preserve retention or key unavailability as typed refusal without substituting a shorter backup silently

**TEST-86C04C27354F5878DB16-R154-02 (NotRun; verifies REQ-86C04C27354F5878DB16-R154-02).** NotRun: withhold required key for a pinned cutoff and verify no successful descriptor or weaker implicit cutoff displayed

### Applicability and remaining decisions

Only the existing cli owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Conditional presentation/test contract only. Existing G1-V, D1C-ID1, archive-id1 and protected/remote gates remain unchanged; no new CLI/server/SDK/test selection. For later eligible presentation of archive-id1 results, report current F/E/policy and H/allocation coverage separately, plus artifact publication status from owner evidence. Exact row or terminal extent agreement alone cannot imply complete allocation-only coverage. Never shorten or recapture cut implicitly after uncertain publication.

Controlling design references: [77-d1c-b1-archive-byte-format.md](../../../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [95-d1c-h1-exact-target-restore.md](../../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [Cargo.toml.contract.md](../../../../Cargo.toml.contract.md).

**REQ-86C04C27354F5878DB16-R165-01.** MUST render source cut and allocation proof status separately from published artifact status.

**TEST-86C04C27354F5878DB16-R165-01 (NotRun; verifies REQ-86C04C27354F5878DB16-R165-01).** Proposed NotRun: owner reports equal row totals but absent reserve-only witness and pending artifact publication; render incomplete/pending without calling archive recoverable.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Build a read-only report from the selected backup owner's receipt: capture binding, source completeness, validation coverage and artifact availability are independent observations. A previously valid descriptor can be inspected as historical evidence but cannot assert current artifact availability without fresh admissible evidence.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [restore.contract.md](restore.contract.md) · [status.contract.md](status.contract.md).

**REQ-86C04C27354F5878DB16-R193-01.** Current recoverability must not be inferred from historical validation or artifact names.

**TEST-86C04C27354F5878DB16-R193-01 (NotRun; verifies REQ-86C04C27354F5878DB16-R193-01).** Owner confirms source cut 41 and verified coverage, but current artifact lookup is unavailable; status identifies original observations and availability unknown, without creating a new backup.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Backup command grammar, exact descriptor/status schema and qualified storage/retention adapters..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### CLI0-CATALOG selected local contract

Own static discriminator backup, exact ordered mode enum list [Inspect, Stage, Resolve], capability category ArtifactPublication, executable=false. For successful catalog parse of backup describe return that descriptor; no external inputs beyond the already parsed group. Inspection/staging/receipt resolution are separate dimensions; no recoverability claim from catalogue. Fixed static view, no dynamic descriptors, owner call or effect grammar.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [cluster.contract.md](cluster.contract.md) · [database.contract.md](database.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [query.contract.md](query.contract.md) · [restore.contract.md](restore.contract.md) · [schema.contract.md](schema.contract.md) · [status.contract.md](status.contract.md) · [user.contract.md](user.contract.md) · [mod.contract.md](mod.contract.md) · [lib.contract.md](../lib.contract.md) · [output.contract.md](../output.contract.md).

**REQ-86C04C27354F5878DB16-R195-01.** The backup static shape MUST match its exact named modes and category, while remaining inert and never acting as owner authorization.

**TEST-86C04C27354F5878DB16-R195-01 (NotRun; verifies REQ-86C04C27354F5878DB16-R195-01).** Fixture backup describe returns [Inspect, Stage, Resolve] and ArtifactPublication; executable=false; backup apply (or inspect) returns UnsupportedVerb at parser and never enters this leaf or owner dispatch.

**Design handoff disposition:** CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cli/src/commands/backup.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLI0-CATALOG. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-86C04C27354F5878DB16-R196-01.** Preserve exact approved role crates/samueldb-cli/src/commands/backup.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-86C04C27354F5878DB16-R196-01 (NotRun; verifies REQ-86C04C27354F5878DB16-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cli/src/commands/backup.contract.md membership and scope CLI0-CATALOG with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

CLI1 presents the existing backup group descriptor without changing its modes or capability category. Static descriptor must carry executable=false regardless of OS invocation. It is not an owner request, current target, stage or activation.

Controlling design references: [cli.md](../../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [mod.contract.md](mod.contract.md) · [cluster.contract.md](cluster.contract.md) · [database.contract.md](database.contract.md) · [diagnostics.contract.md](diagnostics.contract.md) · [query.contract.md](query.contract.md) · [restore.contract.md](restore.contract.md) · [schema.contract.md](schema.contract.md) · [status.contract.md](status.contract.md) · [user.contract.md](user.contract.md) · [output.contract.md](../output.contract.md) · [main.contract.md](../main.contract.md) · [295-p067-cli-machine-output.md](../../../../docs/implementation/295-p067-cli-machine-output.md) · [197-scope-preserving-cli-rest.md](../../../../docs/implementation/197-scope-preserving-cli-rest.md).

**REQ-86C04C27354F5878DB16-R196-02.** CLI1 inherited commands/backup role MUST preserve its CLI0 catalog-only authority and exact output boundary.

**TEST-86C04C27354F5878DB16-R196-02 (NotRun; verifies REQ-86C04C27354F5878DB16-R196-02).** CLI1-INHERIT-commands-backup: compare this exact role result against original CLI0 descriptor/parse behavior; native caller cannot widen it or turn metadata into a dispatch; unchanged selected library alone remains valid.

**Design handoff disposition:** CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Exact static backup catalogue descriptor

**REQ-86C04C27354F5878DB16-R235-01.** Only the selected closed backup group maps to ArtifactPublication and exact ordered Inspect/Stage/Resolve mode slice. The descriptor is immutable, executable=false, never a real operation or grant; no provider or raw caller input.

**TEST-86C04C27354F5878DB16-R235-01 (NotRun; verifies REQ-86C04C27354F5878DB16-R235-01).** All nine native selected catalogue groups are compared to exact group/category/mode order including backup, no executable path.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
