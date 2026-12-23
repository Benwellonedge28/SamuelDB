---
document_id: "SDB-DOC-2EC7701570BB14FB5957"
title: "Rust contract: crates/samueldb-migration/src/compatibility.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-migration/src/compatibility.rs"
contract_level: 4
design_path: "crates/samueldb-migration/src/compatibility.contract.md"
implementation_path: "crates/samueldb-migration/src/compatibility.rs"
parent_contract: "docs/implementation/crates/migration.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2EC7701570BB14FB5957-813FFB0E44","REQ-2EC7701570BB14FB5957-6D2BA34116","REQ-2EC7701570BB14FB5957-R154-01","REQ-2EC7701570BB14FB5957-R154-02","REQ-2EC7701570BB14FB5957-R193-01","REQ-2EC7701570BB14FB5957-R195-01","REQ-2EC7701570BB14FB5957-R196-01"]
test_ids: ["TEST-2EC7701570BB14FB5957-A2E94225D0","TEST-2EC7701570BB14FB5957-E3641F06A0","TEST-2EC7701570BB14FB5957-66BC268FF8","TEST-2EC7701570BB14FB5957-R154-01","TEST-2EC7701570BB14FB5957-R154-02","TEST-2EC7701570BB14FB5957-R193-01","TEST-2EC7701570BB14FB5957-R195-01","TEST-2EC7701570BB14FB5957-R196-01"]
referenced_requirement_ids: ["F27","F58","F61","F64"]
prior_document_sha256: "ff02712cfc84dbe98d56f49f97eb6d0d3b3e171409b3b3ad0c1996fb952e0be4"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b80fca939cf88896a5eaed9c0f6f0fed438bf39167da3769d7ad9c65cff67e79"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-2EC7701570BB14FB5957-813FFB0E44","REQ-2EC7701570BB14FB5957-6D2BA34116"],"dependency":["TEST-2EC7701570BB14FB5957-66BC268FF8"],"verification":["TEST-2EC7701570BB14FB5957-66BC268FF8"]}}
paired_requirement_tests: [{"requirement":"REQ-2EC7701570BB14FB5957-R154-01","test":"TEST-2EC7701570BB14FB5957-R154-01","status":"NotRun"},{"requirement":"REQ-2EC7701570BB14FB5957-R154-02","test":"TEST-2EC7701570BB14FB5957-R154-02","status":"NotRun"},{"requirement":"REQ-2EC7701570BB14FB5957-R193-01","test":"TEST-2EC7701570BB14FB5957-R193-01","status":"NotRun"},{"requirement":"REQ-2EC7701570BB14FB5957-R195-01","test":"TEST-2EC7701570BB14FB5957-R195-01","status":"NotRun"},{"requirement":"REQ-2EC7701570BB14FB5957-R196-01","test":"TEST-2EC7701570BB14FB5957-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure."}
r195_review: {"disposition":"Scoped positive pure mapping/merge design candidate; no writer","remaining_gate":"Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider."}
approved_design_scopes: ["MIG-PLAN-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-migration/src/compatibility.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-migration/src/compatibility.rs` · **Owner:** [migration authority](../../../docs/implementation/crates/migration.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F27](../../../docs/implementation/features/F27.md), [F58](../../../docs/implementation/features/F58.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Requested and actually qualified capabilities/encodings → version intersection and effective support

This file operates inside the migration boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate mandatory and optional flags, verify scope/epochs before admitting operation

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported when required profile absent; no silent downgrade

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Unknown required flag refuses before state mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Migration and provider handoff (R080)

Qualify reading old history, writing new state and reconciling original receipts as separate obligations at staged generation. Legacy alias read parity is not enough to satisfy an explicitly promised receipt route.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AssessHandoff accepts named old/new roles and guarantees, independently checks readability, semantic query parity, durable write eligibility and original receipt resolution. Return per-role qualification, not one ambiguous compatible flag. Fixture old alias can still read while old mutating request form or receipt path is invalid; this cannot satisfy an all-roles cutover request even if the payload format is recognized.

## Paired interface R092 · R15

[Integration rule R15](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r15) · [Counterpart](../../../crates/samueldb-migration/src/rollback.contract.md).

R15 producer for migration/src/rollback: express separate reverse read/write, logical effect parity and original resolution obligations for versioned direction. Valid prior descriptor is not restored authority; missing conversion or acknowledged-history proof makes rollback unqualified. Fixture two plans equal visible count but one missing original tombstone and terminal receipt cannot offer equivalent predecessor recovery.

## Implementation acceptance R097-ROOT-15

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D15. Approve read-only name alias for an exact stable FieldID across editions, but leave write compatibility and original receipt resolution unqualified. Old reader may bind authorized value under explicit alias; old write and promised retry path refuse independently. Staged target must not be declared generally compatible from those reads. Observe direction, operation and expected qualification tuple for both.

## End-to-end schedule R100-T07-1

[Implementation schedule T07](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t07) · [Step 2](../../../crates/samueldb-migration/src/mapping_plan.contract.md#end-to-end-schedule-r100-t07-2) · [Step 3](../../../crates/samueldb-migration/src/validator.contract.md#end-to-end-schedule-r100-t07-3). Documentary acceptance only; not executed.

T07 · Step 1 of 3. Check an approved exact migration source carrying Rational 1/3 and a declared decimal field 1.50 at a pinned comparable cut. Unknown required feature flags reject before target writes. An advertised binary float is not by itself exact support.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R100-T07 map source 1/3 and 1.50 only through qualified exact carriers. Independently record negotiated flags and canonical declared decimal scale. Unknown required flags or float-only mapping cannot open a writable target stage even if display rounds to the expected value; capture actual write/open counters as well as the public refusal.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require exact source and target type capabilities from their owners, including numeric representation and declared Decimal scale, before selecting reversible carriers. Give mapping/planning the negotiated flags and exact roles, without opening a writable target. Missing required flags or float-only approximation stops handoff even if display values happen to agree.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Failure decision: exact version overlap plus supported required encodings and mapping evidence qualifies a scoped candidate transfer, not import authorization. Missing purpose-critical feature, stale target or lossy conversion refuses before private staging or destination writes. Drop solely owned negotiation grants. Re-run with independently admitted exact source/destination evidence or separately authorized explicit mode; never silently omit required members or downgrade numeric precision.

## Master clause reconciliation R120 M26-005

[Pinned master clause M26-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1185-L1185) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m26-005). Reviewed-partial; design only, runtime NotRun.

Check all required exact-format carriers, version and capability evidence for the source/destination pair before qualifying transfer. Optional omissions remain explicit, but a purpose-critical missing feature or scale-losing conversion refuses rather than accepting a plausible display value. A compatibility verdict does not by itself open staging, bind a writer or authorize cutover.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

A cross-format migration route needs independently verified exact capability/version overlap and required reversible typed carriers for both scoped endpoints. Red stop: missing mandatory semantics, changed target capability or scale loss accepted as equivalence. Keep execution disabled and treat compatibility as inert evidence; requalify the exact pair without using G1-V or D1C name similarity as interchange proof.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use the permitted core/catalog evidence and ingestion mapping roles to compare exact required carriers and provider versions. Do not import types/numeric or storage engines to introduce new conversion semantics or open a writable target. When exact semantics or capability proof is absent, refuse compatibility; authoritative migration/transaction admission remains a separate gate.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Compare a qualified target that can preserve Rational 1/3 and Decimal 1.50 at scale 2 with a float-only or scale-dropping target advertising the same version label. The former can produce an inert compatibility verdict given exact capabilities; the controls cannot start destination staging. Retain canonical value/scale comparison traces, actual feature proof and writer-open counts, not printed numeric equivalence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L27: Migration and provider handoff (R080) | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L59: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L1: Rust contract: crates/samueldb-migration/src/compatibility.rs | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-2EC7701570BB14FB5957-813FFB0E44 | 12 | requirement_group |
| REQ-2EC7701570BB14FB5957-6D2BA34116 | 17 | requirement_group |
| TEST-2EC7701570BB14FB5957-A2E94225D0 | 22 | evidence_group |
| TEST-2EC7701570BB14FB5957-E3641F06A0 | 55 | evidence_group |
| TEST-2EC7701570BB14FB5957-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/migration.md](../../../docs/implementation/crates/migration.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: AssessHandoff accepts named old/new roles and guarantees, independently checks readability, semantic query parity, durable write eligibility and original receipt resolution. Return per-role qualification, not one ambiguous compatible flag. Fixture old alias can still read while old mutating request form or receipt path is invalid; this cannot satisfy an all-roles cutover request even if the payload format is recognized. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Separate mandatory and optional flags, verify scope/epochs before admitting operation; existing IDs REQ-2EC7701570BB14FB5957-813FFB0E44, REQ-2EC7701570BB14FB5957-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: Use the permitted core/catalog evidence and ingestion mapping roles to compare exact required carriers and provider versions. Do not import types/numeric or storage engines to introduce new conversion semantics or open a writable target. When exact semantics or capability proof is absent, refuse compatibility; authoritative migration/transaction admission remains a separate gate.; existing IDs TEST-2EC7701570BB14FB5957-66BC268FF8 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Failure decision: exact version overlap plus supported required encodings and mapping evidence qualifies a scoped candidate transfer, not import authorization. Missing purpose-critical feature, stale target or lossy conversion refuses before private staging or destination writes. Drop solely owned negotiation grants. Re-run with independently admitted exact source/destination evidence or separately authorized explicit mode; never silently omit required members or downgrade numeric precision. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R135; L96: Compare a qualified target that can preserve Rational 1/3 and Decimal 1.50 at scale 2 with a float-only or scale-dropping target advertising the same version label. The former can produce an inert compatibility verdict given exact capabilities; the controls cannot start destination staging. Retain canonical value/scale comparison traces, actual feature proof and writer-open counts, not printed numeric equivalence.; existing IDs TEST-2EC7701570BB14FB5957-66BC268FF8 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-2EC7701570BB14FB5957-813FFB0E44, REQ-2EC7701570BB14FB5957-6D2BA34116 and existing verification identifiers TEST-2EC7701570BB14FB5957-66BC268FF8 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Requested capabilities/encodings and current qualified target evidence -> version intersection or explicit unsupported.

Controlling and related design paths: [migration.md](../../../docs/implementation/crates/migration.md) · [mapping_plan.contract.md](mapping_plan.contract.md) · [planner.contract.md](planner.contract.md).

### Normative behaviour and paired acceptance

**REQ-2EC7701570BB14FB5957-R154-01.** Compatibility MUST evaluate required semantic flags jointly, not negotiate by latest shared version alone.

**TEST-2EC7701570BB14FB5957-R154-01 (NotRun; verifies REQ-2EC7701570BB14FB5957-R154-01).** NotRun: Both endpoints advertise version 3 but destination lacks mandatory scale preservation; migration unsupported.

**REQ-2EC7701570BB14FB5957-R154-02.** Compatibility MUST keep optional unsupported flags distinct from mandatory refusal and pin the observed epochs.

**TEST-2EC7701570BB14FB5957-R154-02 (NotRun; verifies REQ-2EC7701570BB14FB5957-R154-02).** NotRun: Validate optional feature skip at epoch 5 then rotate target capability at 6; prior compatibility evidence cannot authorize activation.

### Applicability and remaining decisions

Compatibility describes eligibility, never chooses lossy mapping or executes cutover.

**Open before D4:** Registered flags, version tables and evidence expiry remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Effective capability is the intersection of requested capability and exact qualified source/target registry entries for this mode and revision; unknown is neither supported nor disabled-by-default conversion. A version identifier without a matching capability descriptor is evidence of requested version, not executable support. Preserve unsupported required features separately from optional excluded ones.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [mapping_plan.contract.md](mapping_plan.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-2EC7701570BB14FB5957-R193-01.** Compatibility MUST refuse required capability not present in the qualified intersection, with no narrowing or fallback through a different storage mode.

**TEST-2EC7701570BB14FB5957-R193-01 (NotRun; verifies REQ-2EC7701570BB14FB5957-R193-01).** Source supports exact Rational and target declares Integer only; request exact rational mapping. Refuse required rational capability rather than select Integer. Revoke target registry qualification at same version and show even formerly matching capabilities no longer authorize execution.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Select only finite ordered nonempty unique nonzero u64 synthetic stable field IDs, explicit nullable i128 Integer domain; rows unique ordered nonzero u64 IDs, each row has exact Option<i128> per source field (absent slot invalid, None explicit null). No casts, default, extension, schema mutation or broader type registry. Independent mapping records exact source/target schema identity and generation, expected field inventory and mode. Verify complete schema inventories and pairwise unique fields under finite work before type check. Compatibility only if total proposed bijection preserves exact nullable i128, no unknown-type or nonnullable substitution. Return private eligibility fact tied same retained fixture context, not real runtime capability.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [mapping_plan.contract.md](mapping_plan.contract.md).

**REQ-2EC7701570BB14FB5957-R195-01.** Compatibility MUST positively admit only complete exact synthetic same-type schemas and declared binding without implicit narrowing or replacement.

**TEST-2EC7701570BB14FB5957-R195-01 (NotRun; verifies REQ-2EC7701570BB14FB5957-R195-01).** MP-02: source fields [7,3] and target [8,9] all nullable i128 compatibility with declared bijection; duplicate field or unknown non-identical type rejects. NotRun.

**Design handoff disposition:** Scoped positive pure mapping/merge design candidate; no writer.

**Remaining gate:** Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-migration/src/compatibility.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MIG-PLAN-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-2EC7701570BB14FB5957-R196-01.** Preserve exact approved role crates/samueldb-migration/src/compatibility.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-2EC7701570BB14FB5957-R196-01 (NotRun; verifies REQ-2EC7701570BB14FB5957-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-migration/src/compatibility.contract.md membership and scope MIG-PLAN-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Scoped synthetic implementation

**REQ-2EC7701570BB14FB5957-R234-FIXTURE-01.** Exact independently supplied complete fixture/target schema scope, nonzero ordered inventories with distinct stable field identities and nullable i128 only; no implicit target type or schema change. Existing broader roles remain held; no repository Cargo/lock activation, actual effect, graph expansion, or release.

**TEST-2EC7701570BB14FB5957-R234-FIXTURE-01 (NotRun in design; verifies REQ-2EC7701570BB14FB5957-R234-FIXTURE-01).** Execute the exact previously approved private owner fixture acceptance in isolated selected graph, exercising positive complete scope, mismatch, cancellation/resource and cleanup where applicable. Measured compiler and runtime evidence is archived separately, not inferred from this design.
