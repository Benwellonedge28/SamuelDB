---
document_id: "SDB-DOC-24C513A775F7CE6AE9B7"
title: "Rust contract: crates/samueldb-migration/src/planner.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-migration/src/planner.rs"
contract_level: 4
design_path: "crates/samueldb-migration/src/planner.contract.md"
implementation_path: "crates/samueldb-migration/src/planner.rs"
parent_contract: "docs/implementation/crates/migration.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-24C513A775F7CE6AE9B7-9E73E878F3","REQ-24C513A775F7CE6AE9B7-53D0C7ED15","REQ-24C513A775F7CE6AE9B7-R154-01","REQ-24C513A775F7CE6AE9B7-R154-02","REQ-24C513A775F7CE6AE9B7-R193-01","REQ-24C513A775F7CE6AE9B7-R195-01","REQ-24C513A775F7CE6AE9B7-R196-01"]
test_ids: ["TEST-24C513A775F7CE6AE9B7-2B1D6194EB","TEST-24C513A775F7CE6AE9B7-6637840178","TEST-24C513A775F7CE6AE9B7-EB5F2AB0C0","TEST-24C513A775F7CE6AE9B7-R154-01","TEST-24C513A775F7CE6AE9B7-R154-02","TEST-24C513A775F7CE6AE9B7-R193-01","TEST-24C513A775F7CE6AE9B7-R195-01","TEST-24C513A775F7CE6AE9B7-R196-01"]
referenced_requirement_ids: ["F15","F27","F58","F61","F64","P060"]
prior_document_sha256: "138c18814b9c39a4c07649eb95a186706d586269ec5a6faacf526f68d80d9611"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "db81f539d0f524387e4b4a158106aeda28bd1b92de56b41a3f6a8e064182fa34"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-24C513A775F7CE6AE9B7-9E73E878F3","REQ-24C513A775F7CE6AE9B7-53D0C7ED15"],"dependency":["TEST-24C513A775F7CE6AE9B7-EB5F2AB0C0"],"verification":["TEST-24C513A775F7CE6AE9B7-EB5F2AB0C0"]}}
paired_requirement_tests: [{"requirement":"REQ-24C513A775F7CE6AE9B7-R154-01","test":"TEST-24C513A775F7CE6AE9B7-R154-01","status":"NotRun"},{"requirement":"REQ-24C513A775F7CE6AE9B7-R154-02","test":"TEST-24C513A775F7CE6AE9B7-R154-02","status":"NotRun"},{"requirement":"REQ-24C513A775F7CE6AE9B7-R193-01","test":"TEST-24C513A775F7CE6AE9B7-R193-01","status":"NotRun"},{"requirement":"REQ-24C513A775F7CE6AE9B7-R195-01","test":"TEST-24C513A775F7CE6AE9B7-R195-01","status":"NotRun"},{"requirement":"REQ-24C513A775F7CE6AE9B7-R196-01","test":"TEST-24C513A775F7CE6AE9B7-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure."}
r195_review: {"disposition":"Scoped positive pure mapping/merge design candidate; no writer","remaining_gate":"Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider."}
approved_design_scopes: ["MIG-PLAN-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-migration/src/planner.rs

**Revision 044 P060:** [Candidate refinement](../../../docs/implementation/260-p060-sdl-schema-migration-dsl.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-migration/src/planner.rs` · **Owner:** [migration authority](../../../docs/implementation/crates/migration.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F27](../../../docs/implementation/features/F27.md), [F58](../../../docs/implementation/features/F58.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Pinned source snapshot, target capabilities, exact schema map and authority constraints → versioned migration plan and cutover prerequisites.

This file operates inside the migration boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Declare source/target scope, expected historical and typed data coverage, replay range, validation oracle and justified rollback limits before any effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
LossyMapping or UnsupportedCompatibility refuses a plan that cannot prove required precision or rollback constraints.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A target incapable of storing the original decimal scale without a qualified mapping prevents cutover planning.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Migration and provider handoff (R080)

Order requirements by typed dependencies and deterministic stable-ID resolution of independent steps. Reject cycles before staging; a target index depending on an unqualified conversion cannot become a publishable plan.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

PlanSchemaTransition accepts pinned source identity/epoch, reviewed ordered steps and scoped dependency evidence. Build stable-ID mapping and read/write compatibility separately, then emit inert deterministic candidate digest. In initial migration DSL, only ADD NULLABLE and qualified RENAME are admitted; unsupported DROP remains refusal. Competing plans on version 7 do not auto-rebase, and preview acquires no writer.

## Paired interface R090 · F15

[Integration rule F15](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f15) · [Counterpart](../../../crates/samueldb-migration/src/executor.contract.md).

F15 producer for migration/src/executor: emit one inert deterministic proposal digest with pinned source/target descriptors, exact prior generation and reviewed dependency rules. Do not rebase mutable names or acquire apply privileges during preview. Two proposed renames at generation 7 can both produce valid plans, but only one can compare against generation 7 successfully.

## Implementation acceptance R097-ROOT-18

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D18. Approved DSL transition ADD nullable and RENAME with exact expected version 7 emits two ordered inert steps tied to mutable guard but immutable identity. Omit affected stored dependent or inject DROP not admitted by that profile; must not generate an executable prefix. A plan digest can be reviewed without opening storage writer; another valid plan on the same predecessor cannot claim successful apply merely by being generated later.

## End-to-end schedule R101-T04-2

[Implementation schedule T04](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t04) · [Step 1](../../../crates/samueldb-migration/src/portable_archive.contract.md#end-to-end-schedule-r101-t04-1) · [Step 3](../../../crates/samueldb-migration/src/migration.contract.md#end-to-end-schedule-r101-t04-3). Documentary acceptance only; not executed.

T04 · Step 2 of 3. For the verified complete candidate, prepare a logical import under pinned source cut and exact qualified target schema generation 5. Specify comparison oracle and rollback boundary before any effect. Do not promote verification to a physical restore plan or reuse a different incarnation's companion proof.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R101-T04 capture source root, exact map, target schema generation 5 and intended semantic coverage directly from their owners. Independently recompute expected identities and required members; a stale companion from a same-name instance must refuse planning, not substitute compatible-looking metadata. Plan acceptance grants neither staging IO nor activation by itself.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Consume immutable approved source cut and exact schema/capability/mapping evidence from the owning modules. Enumerate required representations, member closure, expected validation and rollback prerequisites before handing an inert plan to the executor. Unknown required flags or lossless-map gaps block plan eligibility; a plan digest is not authorization, stage completion or cutover.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Failure decision: exact mapped source/target cuts, admitted capability and justified rollback limits qualify a versioned plan; missing receipt range, lossy type path or absent preserved-write rule blocks executable handoff even when all live rows appear mapped. Release private planning scratch, retaining externally owned source pins. Fresh plan needs current scope and revalidated oracle; no effects or approval carryover from prior draft alone.

## Master clause reconciliation R120 M32-012

[Pinned master clause M32-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1316-L1316) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m32-012). Reviewed-partial; design only, runtime NotRun.

Before issuing an executable schema migration plan, pin the admitted source and target schemas/cuts, prove exact field and companion mappings, and identify required retained writes and rollback limits. An unsupported conversion or unverified receipt interval blocks plan handoff even when the schema labels agree. The resulting plan is not approval or target-write permission.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

If offered, the P060 schema-migration DSL candidate and migration planner need independently qualified pins, exact typed mapping, required retained writes and reversible boundaries appropriate to the declared plan. Treating plan compilation as approval or losing a semantic companion blocks release. Keep unqualified plans non-executable and rebuild under fresh schema/cut/capability proof before reapproval.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Build private plans from the permitted catalog/core epoch and cut evidence, ingestion mapping and backup/retention witness under security's current scope. No direct DSL/parser dependency or raw storage writer may convert a draft into execution. A missing retained-write interval, exact mapping or current target proof leaves the plan ineligible for staging rather than implicitly changing its requested semantics.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Build a candidate plan from typed source/target cuts and verifiable coverage of post-cut operations 8 and 9 with an explicit rollback boundary. Remove evidence for operation 8 while retaining equal visible row counts and schema labels. Expect no executable plan for the control and no writer open for either planning attempt. Retain pinned descriptor/cut proof, expected receipt interval and independent planning decision.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R129 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L29: Migration and provider handoff (R080) | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L31: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L81: Release qualification relevance R125 | Review section |
| Observability | L57: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-24C513A775F7CE6AE9B7-9E73E878F3 | 14 | requirement_group |
| REQ-24C513A775F7CE6AE9B7-53D0C7ED15 | 19 | requirement_group |
| TEST-24C513A775F7CE6AE9B7-2B1D6194EB | 24 | evidence_group |
| TEST-24C513A775F7CE6AE9B7-6637840178 | 57 | evidence_group |
| TEST-24C513A775F7CE6AE9B7-EB5F2AB0C0 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/migration.md](../../../docs/implementation/crates/migration.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R087; L38: PlanSchemaTransition accepts pinned source identity/epoch, reviewed ordered steps and scoped dependency evidence. Build stable-ID mapping and read/write compatibility separately, then emit inert deterministic candidate digest. In initial migration DSL, only ADD NULLABLE and qualified RENAME are admitted; unsupported DROP remains refusal. Competing plans on version 7 do not auto-rebase, and preview acquires no writer. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Declare source/target scope, expected historical and typed data coverage, replay range, validation oracle and justified rollback limits before any effect.; existing IDs REQ-24C513A775F7CE6AE9B7-9E73E878F3, REQ-24C513A775F7CE6AE9B7-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R129; L92: Build private plans from the permitted catalog/core epoch and cut evidence, ingestion mapping and backup/retention witness under security's current scope. No direct DSL/parser dependency or raw storage writer may convert a draft into execution. A missing retained-write interval, exact mapping or current target proof leaves the plan ineligible for staging rather than implicitly changing its requested semantics.; existing IDs TEST-24C513A775F7CE6AE9B7-EB5F2AB0C0 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R116; L74: Failure decision: exact mapped source/target cuts, admitted capability and justified rollback limits qualify a versioned plan; missing receipt range, lossy type path or absent preserved-write rule blocks executable handoff even when all live rows appear mapped. Release private planning scratch, retaining externally owned source pins. Fresh plan needs current scope and revalidated oracle; no effects or approval carryover from prior draft alone. | Review applicability and completeness |
| Acceptance evidence | L94–100, Implementation evidence packet R135; L98: Build a candidate plan from typed source/target cuts and verifiable coverage of post-cut operations 8 and 9 with an explicit rollback boundary. Remove evidence for operation 8 while retaining equal visible row counts and schema labels. Expect no executable plan for the control and no writer open for either planning attempt. Retain pinned descriptor/cut proof, expected receipt interval and independent planning decision.; existing IDs TEST-24C513A775F7CE6AE9B7-EB5F2AB0C0 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-24C513A775F7CE6AE9B7-9E73E878F3, REQ-24C513A775F7CE6AE9B7-53D0C7ED15 and existing verification identifiers TEST-24C513A775F7CE6AE9B7-EB5F2AB0C0 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Pinned source snapshot, target qualified capabilities, schema mapping and authority constraints -> approved-candidate versioned plan.

Controlling and related design paths: [migration.md](../../../docs/implementation/crates/migration.md) · [mapping_plan.contract.md](mapping_plan.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [rollback.contract.md](rollback.contract.md).

### Normative behaviour and paired acceptance

**REQ-24C513A775F7CE6AE9B7-R154-01.** Planner MUST declare exact required historical and typed coverage before emitting executable candidate.

**TEST-24C513A775F7CE6AE9B7-R154-01 (NotRun; verifies REQ-24C513A775F7CE6AE9B7-R154-01).** NotRun: Request full history migration but only current snapshot mapping supplied; refuse plan completeness.

**REQ-24C513A775F7CE6AE9B7-R154-02.** Planner MUST identify rollback limits before any target effect and must refuse unsupported mandatory constraints.

**TEST-24C513A775F7CE6AE9B7-R154-02 (NotRun; verifies REQ-24C513A775F7CE6AE9B7-R154-02).** NotRun: Target supports forward conversion but requested reversible migration lacks reverse map; planning blocked without stage.

### Applicability and remaining decisions

Planning is inert, not cutover admission or irreversible-operation approval.

**Open before D4:** Coverage oracle and rollback preflight evidence remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Plan output is a versioned private proposal containing exact source/target identities, approved mapping obligations, required staged members and independently named prerequisite evidence. Preconditions are monotone for one plan identity: replacing source, capability or mapping invalidates it. Plan generation cannot acquire a target writer; only owner revalidation of a fully approved immutable plan allows subsequent execution.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [mapping_plan.contract.md](mapping_plan.contract.md) · [executor.contract.md](executor.contract.md).

**REQ-24C513A775F7CE6AE9B7-R193-01.** Planner MUST build a complete prerequisite inventory bound to one exact plan and refuse to rebind it silently after a target or mapping change.

**TEST-24C513A775F7CE6AE9B7-R193-01 (NotRun; verifies REQ-24C513A775F7CE6AE9B7-R193-01).** Generate plan P for target generation 4 with required codec C. Remove C or recreate target at generation 5 before Apply. Both changes require a newly qualified plan; no writer acquisition and no reuse merely because target name stayed unchanged.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Capture original immutable source fixture rows, exact source/target schema/generation context, admitted mapping and mode. Validate row IDs strictly increasing unique, flat row-major value slot count checked N*F exactly. Prepare plan N rows and target N*F slots, exact retained owner/plan context, not later same-byte source. Zero rows valid only with complete closed inventory; check host conversions. No writer acquisition or cutover; require moved preheld output with measured capacity at least needed before transforming. Debit each bounded observation; insufficient work/capacity refuses, no rebind, auto grant or partial plan.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [mapping_plan.contract.md](mapping_plan.contract.md) · [migration.contract.md](migration.contract.md).

**REQ-24C513A775F7CE6AE9B7-R195-01.** Planner MUST bind exact original source, mapping and complete row/value requirements before staging.

**TEST-24C513A775F7CE6AE9B7-R195-01 (NotRun; verifies REQ-24C513A775F7CE6AE9B7-R195-01).** MP-04: 3 rows×2 fields needs6 slots; source with5 invalid, output capacity5 refusal, later same-value generation cannot use old plan. NotRun.

**Design handoff disposition:** Scoped positive pure mapping/merge design candidate; no writer.

**Remaining gate:** Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-migration/src/planner.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MIG-PLAN-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-24C513A775F7CE6AE9B7-R196-01.** Preserve exact approved role crates/samueldb-migration/src/planner.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-24C513A775F7CE6AE9B7-R196-01 (NotRun; verifies REQ-24C513A775F7CE6AE9B7-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-migration/src/planner.contract.md membership and scope MIG-PLAN-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Scoped synthetic implementation

**REQ-24C513A775F7CE6AE9B7-R234-FIXTURE-01.** Complete ordered nonzero rows and checked row-major slot count; exact original fixture reference and expected context bound to opaque plan; no same-value rebinding. Existing broader roles remain held; no repository Cargo/lock activation, actual effect, graph expansion, or release.

**TEST-24C513A775F7CE6AE9B7-R234-FIXTURE-01 (NotRun in design; verifies REQ-24C513A775F7CE6AE9B7-R234-FIXTURE-01).** Execute the exact previously approved private owner fixture acceptance in isolated selected graph, exercising positive complete scope, mismatch, cancellation/resource and cleanup where applicable. Measured compiler and runtime evidence is archived separately, not inferred from this design.
