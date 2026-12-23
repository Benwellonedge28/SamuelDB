---
document_id: "SDB-DOC-BAB50C8C739FAE962342"
title: "Rust contract: crates/samueldb-backup/src/incremental.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-backup/src/incremental.rs"
contract_level: 4
design_path: "crates/samueldb-backup/src/incremental.contract.md"
implementation_path: "crates/samueldb-backup/src/incremental.rs"
parent_contract: "docs/implementation/crates/backup.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BAB50C8C739FAE962342-9E73E878F3","REQ-BAB50C8C739FAE962342-53D0C7ED15","REQ-BAB50C8C739FAE962342-R154-01","REQ-BAB50C8C739FAE962342-R154-02","REQ-BAB50C8C739FAE962342-R193-01","REQ-BAB50C8C739FAE962342-R196-01","REQ-BAB50C8C739FAE962342-R197-01"]
test_ids: ["TEST-BAB50C8C739FAE962342-2B1D6194EB","TEST-BAB50C8C739FAE962342-74354F9D29","TEST-BAB50C8C739FAE962342-C887F60636","TEST-BAB50C8C739FAE962342-R154-01","TEST-BAB50C8C739FAE962342-R154-02","TEST-BAB50C8C739FAE962342-R193-01","TEST-BAB50C8C739FAE962342-R196-01","TEST-BAB50C8C739FAE962342-R197-01"]
referenced_requirement_ids: ["F19","F58","F64","F75","P099"]
prior_document_sha256: "c522598ade7dab120457255dbfdc47418ed5100155eb1b99353371e8fce5892a"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "db5cd086083403187832805ffb5e6f1f05c2abd3a6f81039a509daa9747603fd"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-BAB50C8C739FAE962342-9E73E878F3","REQ-BAB50C8C739FAE962342-53D0C7ED15"],"dependency":["TEST-BAB50C8C739FAE962342-C887F60636"],"verification":["TEST-BAB50C8C739FAE962342-C887F60636"]}}
paired_requirement_tests: [{"requirement":"REQ-BAB50C8C739FAE962342-R154-01","test":"TEST-BAB50C8C739FAE962342-R154-01","status":"NotRun"},{"requirement":"REQ-BAB50C8C739FAE962342-R154-02","test":"TEST-BAB50C8C739FAE962342-R154-02","status":"NotRun"},{"requirement":"REQ-BAB50C8C739FAE962342-R193-01","test":"TEST-BAB50C8C739FAE962342-R193-01","status":"NotRun"},{"requirement":"REQ-BAB50C8C739FAE962342-R196-01","test":"TEST-BAB50C8C739FAE962342-R196-01","status":"NotRun"},{"requirement":"REQ-BAB50C8C739FAE962342-R197-01","test":"TEST-BAB50C8C739FAE962342-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate incremental profile needs exact predecessor/interval and retention contract, serialization and owner approval; H1 already-selected cumulative semantics unchanged."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure admitted cut-plan fixture requires exact scope approval; real distributed coordinator, authenticated protected key custody, cold restore, archive layout and actual recoverability held."}
approved_design_scopes: ["BKP-CUT-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-backup/src/incremental.rs

**H1 seam:** H1 v1 uses a cumulative immutable sealed prefix from one B1 anchor. No silent loss of abort-only members, no empty-active replacement bridge, and no in-place rewrite of earlier extents. [H1 design](../../../docs/implementation/93-d1c-h1-archive-coverage.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-backup/src/incremental.rs` · **Owner:** [backup authority](../../../docs/implementation/crates/backup.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F19](../../../docs/implementation/features/F19.md), [F58](../../../docs/implementation/features/F58.md), [F64](../../../docs/implementation/features/F64.md), [F75](../../../docs/implementation/features/F75.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Verified predecessor and exact requested interval produce a private candidate and closure checks. H1 supplies a cumulative immutable extent, not a standalone generic delta manifest.

This file operates inside the backup boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind exact predecessor, target frontier and required immutable objects while retaining chain pins.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
MissingPredecessor refuses incomplete incremental chain rather than choosing another base silently.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Remove middle incremental delta and verify exact restore refuses claimed later point.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Shared backup bytes and independent archive authority (R076)

Verify each logical predecessor edge against exact approved archive digest and terminal coordinate even when its members share backing objects with a different archive. Equal object bytes, same StoreID or cached near-equivalent parent cannot substitute for exact ancestry.

## Recovery boundary and independently checked evidence (R081)

Validate an ordered chain edge only after matching predecessor and successor manifest identities, terminal coordinates and all exact interval dependencies. Two segments with the same final row digest cannot bridge a gap or overlapping divergent terminal evidence. Preserve source and archive pins until verification of the needed closure; a missing member denies only that lineage rather than adopting the nearest alias.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M23-006](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m23-006), [M13-012](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m13-012).

For optional H1 extent extension, retain verified B1 and the required exact pinned source prefix until cumulative destination verification and authoritative publication. An existing prior archive is not mutated when extension fails; report its prior proved range. Pressure-induced authorized pin release ends this enrollment and never advertises an unchecked bridge or silently advances range.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

H1 incremental extension consumes exact verified B1 anchor and prior published cumulative extent plus source continuation proof. Verify exact prior member prefix unchanged, append only independently verified new sealed chain members, then perform fresh authorized publication. Hold required pins through verification; unknown status preserves old extent and new attempt identity. Fixture existing alias with plausible successor bytes but changed earlier member is rejected.

## Paired interface R090 · B10

[Integration rule B10](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b10) · [Counterpart](../../../crates/samueldb-backup/src/backup.contract.md).

B10 producer to backup/src/backup: for optional H1, output a private cumulative extension plan preserving exact verified B1 enrollment and unchanged original sealed extent bytes with new continuous sealed members. Keep chain pins through authorized transfer and publication decision. Fixture same apparent commit cut but altered abort-only member rejects extension. Repair generic opening “ordered delta manifest” to say H1 cumulative immutable prefix where that specific gate applies; generic incremental profile must remain separately qualified, not conflated with H1.

## Implementation acceptance R094-STORAGE-21

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate H1-EXTEND: require original verified B1 plus prior extent as unchanged exact prefix; verify new sealed members and complete current authority evidence before fresh cumulative publish. Fault reinsert an earlier ancestor with same logical commit range but different sealed bytes: reject extension, retaining older artifact. No continuous shipping activation or arbitrary time restore follows from successful extension.

## End-to-end schedule R098-S05-2

[Implementation schedule S05](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s05) · [Step 1](../../../crates/samueldb-wal/src/archive.contract.md#end-to-end-schedule-r098-s05-1) · [Step 3](../../../crates/samueldb-backup/src/point_in_time.contract.md#end-to-end-schedule-r098-s05-3). Documentary acceptance only; not executed.

S05 H1 extend, phase 2: consume proven source and prior immutable published extent under same B1; require exact unchanged previous bytes plus all authorized appended objects, then stage and publish fresh cumulative extent under qualified barriers. Inject lost confirmation after candidate publish; preserve prior valid extent and original attempt without advertising new coverage. Control exact proof advertises only published cut; release candidate/source ownership per confirmed transfer, not on timeout.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Design signoff NotRun: synthetic H1 extension trace includes exact B1 and qualified prior extent digests, cumulative untouched prefix plus authorized sealed append and destination proof. Independent oracle corrupts one prior abort-only member while keeping final rows and newest commit range unchanged. Extending or overwriting old extent is blocker; named control publishes fresh candidate after verification and retains source dependencies through owner-confirmed result.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: use previous verified B1/qualified H1 membership and WAL supplied exact sealed extent proof to plan optional cumulative H1 extension. Stage fresh immutable bytes only after prefix unchanged and custody verified, then present candidate to existing backup publication owner through StoragePort; no live WAL ingestion or generic incremental activation. Failed exact first edge requires a separately qualified base, not a synthetic predecessor or mutation of old extent.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: exact H1 cumulative extension with unchanged verified base and sealed continuity may be staged under named authorized archive, not yet claimed as published. Missing previous exact first edge or changed abort-only member refuses without inventing bridge. Unknown install retains old valid extent and staged attempt for owner Resolve; no overwrite, silent new B1 assumption or release of required source pins on lost reply.

## Master clause reconciliation R118 M23-003

[Pinned master clause M23-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1122-L1122) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m23-003). Reviewed-partial; design only, runtime NotRun.

The bounded H1 cumulative extension is not a generic differential/incremental format. If a prior published extent has multiple independently eligible owners, one succeeding extension does not mutate, supersede for all callers or release old extent refs. Require exact previous ancestry and immutable prefix before naming extended coverage; latest alias equality or matching rows cannot recover excluded intervals, and no new incremental provider is qualified by this rule.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: optional H1 cumulative extension may stage only after proving exact enrolled B1 anchor, unchanged earlier published extent and qualified sealed continuation. Unknown or broken dependency refuses new coverage and retains prior admitted extent; owner revalidates same cumulative prefix and exact destination result. No shrink, fabricated bridge, automatic latest rebasing or generic incremental/differential backup promise follows.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Dependency boundary: H1 cumulative extent consumes exact approved enrolled B1 reference and WAL-supplied sealed ancestry under already allowed checkpoint/storage/security context. Prevent reverse WAL-to-backup linkage by supplying scoped enrollment evidence, not making WAL import backup artifact codec. Missing original active-header edge or sealed terminal stops extension; no synthetic bridge, broad incremental guarantee or unauthorized new base.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet H1-ABORT-ONLY-CHAIN, NotRun: design independent H1 cumulative extent with middle abort-only object and consecutive logical commit positions across chain. Fault drops abort-only member while retaining correct visible row digest. Expected exact physical ancestry refusal and prior extent retained; control qualifies existing authorized immutable extension after publication proof. Reviewer compares sealed full digests, source pins and exact role of untouched predecessor.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L29: Shared backup bytes and independent archive authority (R076) | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L89: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L33: Recovery boundary and independently checked evidence (R081) | Review section |
| Serialization | L89: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R123 | Review section |
| Observability | L33: Recovery boundary and independently checked evidence (R081) | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L37: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-BAB50C8C739FAE962342-9E73E878F3 | 14 | requirement_group |
| REQ-BAB50C8C739FAE962342-53D0C7ED15 | 19 | requirement_group |
| TEST-BAB50C8C739FAE962342-2B1D6194EB | 24 | evidence_group |
| TEST-BAB50C8C739FAE962342-74354F9D29 | 67 | evidence_group |
| TEST-BAB50C8C739FAE962342-C887F60636 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/backup.md](../../../docs/implementation/crates/backup.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R087; L48: H1 incremental extension consumes exact verified B1 anchor and prior published cumulative extent plus source continuation proof. Verify exact prior member prefix unchanged, append only independently verified new sealed chain members, then perform fresh authorized publication. Hold required pins through verification; unknown status preserves old extent and new attempt identity. Fixture existing alias with plausible successor bytes but changed earlier member is rejected. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Bind exact predecessor, target frontier and required immutable objects while retaining chain pins.; existing IDs REQ-BAB50C8C739FAE962342-9E73E878F3, REQ-BAB50C8C739FAE962342-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R126; L102: Dependency boundary: H1 cumulative extent consumes exact approved enrolled B1 reference and WAL-supplied sealed ancestry under already allowed checkpoint/storage/security context. Prevent reverse WAL-to-backup linkage by supplying scoped enrollment evidence, not making WAL import backup artifact codec. Missing original active-header edge or sealed terminal stops extension; no synthetic bridge, broad incremental guarantee or unauthorized new base.; existing IDs TEST-BAB50C8C739FAE962342-C887F60636 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R113; L84: Failure decisions: exact H1 cumulative extension with unchanged verified base and sealed continuity may be staged under named authorized archive, not yet claimed as published. Missing previous exact first edge or changed abort-only member refuses without inventing bridge. Unknown install retains old valid extent and staged attempt for owner Resolve; no overwrite, silent new B1 assumption or release of required source pins on lost reply. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R132; L108: Worksheet H1-ABORT-ONLY-CHAIN, NotRun: design independent H1 cumulative extent with middle abort-only object and consecutive logical commit positions across chain. Fault drops abort-only member while retaining correct visible row digest. Expected exact physical ancestry refusal and prior extent retained; control qualifies existing authorized immutable extension after publication proof. Reviewer compares sealed full digests, source pins and exact role of untouched predecessor.; existing IDs TEST-BAB50C8C739FAE962342-C887F60636 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-BAB50C8C739FAE962342-9E73E878F3, REQ-BAB50C8C739FAE962342-53D0C7ED15 and existing verification identifiers TEST-BAB50C8C739FAE962342-C887F60636 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Exact verified predecessor and requested interval -> private incremental candidate; H1 remains cumulative immutable extent.

Controlling and related design paths: [backup.md](../../../docs/implementation/crates/backup.md) · [archive.contract.md](archive.contract.md) · [point_in_time.contract.md](point_in_time.contract.md) · [93-d1c-h1-archive-coverage.md](../../../docs/implementation/93-d1c-h1-archive-coverage.md).

### Normative behaviour and paired acceptance

**REQ-BAB50C8C739FAE962342-R154-01.** Incremental capture MUST bind predecessor artifact identity and exact covered interval, not choose a same-frontier predecessor on mismatch.

**TEST-BAB50C8C739FAE962342-R154-01 (NotRun; verifies REQ-BAB50C8C739FAE962342-R154-01).** NotRun: Provide predecessor ending at expected coordinate but different source identity; no continuation candidate emitted.

**REQ-BAB50C8C739FAE962342-R154-02.** Incremental capture MUST not interpret cumulative H1 extent as a generic standalone delta.

**TEST-BAB50C8C739FAE962342-R154-02 (NotRun; verifies REQ-BAB50C8C739FAE962342-R154-02).** NotRun: Present H1 cumulative history where independently identified base unavailable; require typed incomplete chain rather than independent replay.

### Applicability and remaining decisions

Physical format/profile scope remains controlling, not generic incremental fallback.

**Open before D4:** Retention and predecessor proof implementation remains pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Track predecessor artifact identity, independently verified start/end frontier and ordered coverage of the requested interval. Require gap-free admitted interval continuity before handing off a private candidate; if a predecessor at the same frontier is substituted, discard the proposal rather than rebind the chain. A cumulative H1 artifact remains one independently qualified extent and is not a delta that can fill an arbitrary hole.

Where the existing selected predecessor registry represents inclusive nonnegative integral frontiers (no new serialization), use checked successor at plan admission: current contiguous end E; next supplied interval start must equal checked(E+1), with end ≥ start and ≤ requested inclusive end. Advance E only after complete qualified observation of that interval. At maximal representable E, a request for a next coordinate is unavailable, never a wrap to zero. The rule does not reinterpret an opaque frontier or H1 cumulative cut as an integer.

Controlling design references: [backup.md](../../../docs/implementation/crates/backup.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [93-d1c-h1-archive-coverage.md](../../../docs/implementation/93-d1c-h1-archive-coverage.md).

**REQ-BAB50C8C739FAE962342-R193-01.** An incremental candidate MUST reject any unproved coverage interval or predecessor identity substitution without claiming chain completion. For integral qualified interval mode, progress MUST be advanced by checked contiguous-end arithmetic with explicit endpoint inclusion, and reject unrepresentable successor.

**TEST-BAB50C8C739FAE962342-R193-01 (NotRun; verifies REQ-BAB50C8C739FAE962342-R193-01).** Predecessor A ends at 7; required successor coverage spans 8–10. Observe 8 and 10 only; do not publish. Supply 9 from a different predecessor B with identical endpoint 7; still no completion. Exact matching A-bound evidence for all admitted intervals is required. Predecessor E=7 and requested through 10: interval [8,9] then [10,10] yields E=10; [9,10] first is a gap; duplicate [8,9] after E=9 cannot advance; maximal E cannot wrap.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate incremental profile needs exact predecessor/interval and retention contract, serialization and owner approval; H1 already-selected cumulative semantics unchanged..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Select exact synthetic immutable predecessor artifact B16 nonzero and same source/context, predecessor terminal u64 frontier E, requested inclusive final H≥E. Positive zero interval H=E requires exact empty observations; otherwise next starts at checked E+1 (cannot wrap). Independently verified contiguous ranges sorted ascending with exact predecessor identity and scope. Each range lo=checked(prev+1), hi≥lo, hi≤H; after complete observation set prev=hi. Complete iff prev=H and exact EOF; duplicate ranges rejected, no later suffix graft or alternate same-frontier predecessor. Retention of all required intervals and predecessor proof carried in private plan, no artifact generation or real H1 delta interpretation; output matched exact interval inventory separately charged. No generic recovery claim from counts or media.

Controlling design references: [backup.md](../../../docs/implementation/crates/backup.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [93-d1c-h1-archive-coverage.md](../../../docs/implementation/93-d1c-h1-archive-coverage.md).

**REQ-BAB50C8C739FAE962342-R196-01.** BKP-CUT-V1 incremental MUST compute exact contiguous same-predecessor interval proof including no-work equality and checked successor.

**TEST-BAB50C8C739FAE962342-R196-01 (NotRun; verifies REQ-BAB50C8C739FAE962342-R196-01).** BC-03: E7,H10 ranges[8,9],[10,10] exact predecessor→Complete, [9,10] gap, duplicate range after coverage invalid; E=H=max u64 with empty list valid, any successor request refuses. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure admitted cut-plan fixture requires exact scope approval; real distributed coordinator, authenticated protected key custody, cold restore, archive layout and actual recoverability held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-backup/src/incremental.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): BKP-CUT-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [backup.md](../../../docs/implementation/crates/backup.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-BAB50C8C739FAE962342-R197-01.** Preserve exact approved role crates/samueldb-backup/src/incremental.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-BAB50C8C739FAE962342-R197-01 (NotRun; verifies REQ-BAB50C8C739FAE962342-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-backup/src/incremental.contract.md membership and scope BKP-CUT-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Exact selected inert fixture implementation

**REQ-BAB50C8C739FAE962342-R235-FIXTURE-01.** Exact independently admitted original predecessor interval chain, checked successors including zero extent at u64 max, complete retained ranges only, no artifact. Prior broader runtime and protected cryptographic activation remain held.

**TEST-BAB50C8C739FAE962342-R235-FIXTURE-01 (NotRun in design; verifies REQ-BAB50C8C739FAE962342-R235-FIXTURE-01).** Execute selected approved fixture positive and exact mismatch/coverage/scope controls, check charged cleanup and no partial result. Actual selected graph and runtime evidence recorded separately.
