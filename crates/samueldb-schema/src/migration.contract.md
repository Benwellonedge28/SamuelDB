---
document_id: "SDB-DOC-C75A420009CE5F73D140"
title: "Rust contract: crates/samueldb-schema/src/migration.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-schema/src/migration.rs"
contract_level: 4
design_path: "crates/samueldb-schema/src/migration.contract.md"
implementation_path: "crates/samueldb-schema/src/migration.rs"
parent_contract: "docs/implementation/crates/schema.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C75A420009CE5F73D140-9E73E878F3","REQ-C75A420009CE5F73D140-53D0C7ED15","REQ-C75A420009CE5F73D140-R149-01","REQ-C75A420009CE5F73D140-R149-02","REQ-C75A420009CE5F73D140-R165-01","REQ-C75A420009CE5F73D140-R193-01","REQ-C75A420009CE5F73D140-R196-01","REQ-C75A420009CE5F73D140-R197-01"]
test_ids: ["TEST-C75A420009CE5F73D140-2B1D6194EB","TEST-C75A420009CE5F73D140-6637840178","TEST-C75A420009CE5F73D140-97D40E00E0","TEST-C75A420009CE5F73D140-R149-01","TEST-C75A420009CE5F73D140-R149-02","TEST-C75A420009CE5F73D140-R165-01","TEST-C75A420009CE5F73D140-R193-01","TEST-C75A420009CE5F73D140-R196-01","TEST-C75A420009CE5F73D140-R197-01"]
referenced_requirement_ids: ["F14","F15","F36"]
prior_document_sha256: "e7866d5e4afabc57ec24207e702548635ec45f266d7ef74fb19ed22069b61526"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9fb0ccdfba23ec7208630a2ed74774314611d0449e1bef76fa33b4402cd0d270"
paired_requirement_tests: [{"requirement":"REQ-C75A420009CE5F73D140-R149-01","test":"TEST-C75A420009CE5F73D140-R149-01","status":"NotRun"},{"requirement":"REQ-C75A420009CE5F73D140-R149-02","test":"TEST-C75A420009CE5F73D140-R149-02","status":"NotRun"},{"requirement":"REQ-C75A420009CE5F73D140-R165-01","test":"TEST-C75A420009CE5F73D140-R165-01","status":"NotRun"},{"requirement":"REQ-C75A420009CE5F73D140-R193-01","test":"TEST-C75A420009CE5F73D140-R193-01","status":"NotRun"},{"requirement":"REQ-C75A420009CE5F73D140-R196-01","test":"TEST-C75A420009CE5F73D140-R196-01","status":"NotRun"},{"requirement":"REQ-C75A420009CE5F73D140-R197-01","test":"TEST-C75A420009CE5F73D140-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Select complete migration transition matrix and typed transformation interface, and validate actual dependency/cutover owners."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["SCHEMA-DRAFT1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-schema/src/migration.rs

**Revision 017 ownership:** see [cross-crate authority decisions](../../../docs/implementation/83-cross-crate-authority-boundaries.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-schema/src/migration.rs` · **Owner:** [schema authority](../../../docs/implementation/crates/schema.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F15](../../../docs/implementation/features/F15.md), [F36](../../../docs/implementation/features/F36.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Versioned source/target descriptors, typed conversion capabilities and expected catalog epoch → pure schema-delta validation and a cutover proposal with explicit evidence requirements.

This file operates inside the schema boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Define field conversion, constraints, default and validation obligations. Do not initiate backfill, replay catch-up, alter files or publish metadata. The migration executor consumes the plan and gathers evidence; catalog and transaction authorize and publish at the expected epoch.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
On interruption or failed validation keep the old root published and retain only safely reachable or restartable staging artifacts.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Kill migration immediately before epoch-conditioned publication and verify readers see only old descriptors and original rows.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Pinned catalog and schema compatibility (R080)

Emit inert requirements for each source-to-target field rule and its comparison and validation obligations. Bind unique, FK and index obligations to the exact source cut; a proof for the same layout at another cut does not qualify.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ApprovedMigrationBinding, source descriptor and target version; output typed mapping preconditions/witness for owning migration lifecycle, not job or write. Pin source/target exact roles, mark individual conversion support, and fail before handoff on ambiguous or data-losing implicit conversion. Fixture: stable ID preserves authorized exact field where admitted; missing required target field cannot be filled by invented default. G1-V/D1C immutable modes remain unchanged.

## Paired interface R092 · Q08

[Integration rule Q08](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q08) · [Counterpart](../../../crates/samueldb-schema/src/evolution.contract.md).

Q08 consumer of schema/evolution. Verify exact source/target versions, conversion proofs and mapping scope before routing to owning migration lifecycle, without mutating catalog. Fixture: unchanged exact field maps by stable ID; a missing required conversion or attempted ALTER under immutable D1C refuses before staging.

## Implementation acceptance R095-QUERY-08

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B08 pure migration preflight. Under separately configured schema-migration planning scope, retain same stable field ID in unchanged exact type and bind mapping preconditions without job launch. Change only requested target semantics to a conversion with no approved exact implementation; refuse before staging backfill. Record source/target IDs, versions and conversion profile, release temporary inspection pins, and verify both paths have zero catalog switches.

## End-to-end schedule R099-Q03-2

[Implementation schedule Q03](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q03) · [Step 1](../../../crates/samueldb-schema/src/evolution.contract.md#end-to-end-schedule-r099-q03-1) · [Step 3](../../../crates/samueldb-schema/src/lib.contract.md#end-to-end-schedule-r099-q03-3). Documentary acceptance only; not executed.

Q03/2 mapping validation. Consume exact source/target versions and authorized qualified evolution proposal, validate every required mapping and conversion before handing immutable preconditions to owning executor. Control omitted required exact conversion: stop, drop temporary validation pin, no backfill or schema switch. Failing mapping cannot alter original descriptor.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Record scoped source/target descriptor witnesses, typed exact conversion eligibility and pure-plan status with worker, storage and catalog counters. Independently verify retained field IDs in admitted rename mapping and refusal for missing exact required conversion. Starting shadow/backfill or publishing descriptor directly from a compatibility witness violates ownership; silent lossy cast or unknown-default insertion blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Produce pure conversion and validation obligations using allowed schema inputs and immutable source/target descriptor evidence. The owning migration executor and catalog/transaction coordinator accept scoped plans and independently decide guarded effects; schema never initiates backfill, promotes metadata or discovers current state itself. Absent exact typed capability or required dependency stops plan handoff, with no downgrade or direct executor edge.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

An independently enabled migration planner with complete approved source/target mapping may emit immutable preflight obligations only. Missing conversion for required field or attempted evolution of immutable D1C profile refuses before scheduling backfill; release validation scratch and keep old schema current. Retry by supplying a separately qualified exact transformation and owner approval, never infer compatible conversion or create another execution path.

## Master clause reconciliation R120 M39-123

[Pinned master clause M39-123](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2622-L2622) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-123). Reviewed-partial; design only, runtime NotRun.

Freeze source/target schema versions and exact mapping/conversion obligations before a separately authorized migration lifecycle. Candidate construction must preserve unchanged stable field roles and classify unknown required fields explicitly; shadow validation and cutover need independently actual source coverage and owner decision. A version-shaped proposal with unproved mapping cannot substitute implicit default or open a background rewrite.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later independently admitted schema migration; first G1-V typed descriptors and D1C one-create do not open backfill/rewrite. Need migrations owned by authorized executor, exact/failure-scoped conversion and verified shadow+cutover proof at expected catalog epoch. Gate avoids source mutation or background work on proposal-only route; unsupported mapping/cutover returns explicit refusal with original descriptor unchanged.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Schema uses types/core/error interfaces to produce scoped pure migration obligations and compatibility outcome. Migration executor and catalog/coordinator own shadow copy, covering delta replay and guarded cutover. No direct schema edge to physical migration runner, storage or catalog-control mutation; unsupported exact conversion or missing closure ends current handoff rather than performing repair under another owner.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

In the separately qualified schema-migration proposal path, compare stable exact source/target field mapping against independent typed closure oracle: unchanged required field maps, added required field lacking approved exact conversion/default is unsupported. The control must emit no executable backfill or cutover and release its validation pin; even positive preflight hands obligations only to owning migration service. Retain exact revisions, conversion basis, source/catalog scope and observed zero effects for preflight.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R126 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R108 | Review section |
| Data model | L1: Rust contract: crates/samueldb-schema/src/migration.rs | Review section |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R088 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L29: Pinned catalog and schema compatibility (R080) | Review section |
| Observability | L57: Implementation sign-off evidence R104 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C75A420009CE5F73D140-9E73E878F3 | 14 | requirement_group |
| REQ-C75A420009CE5F73D140-53D0C7ED15 | 19 | requirement_group |
| TEST-C75A420009CE5F73D140-2B1D6194EB | 24 | evidence_group |
| TEST-C75A420009CE5F73D140-6637840178 | 57 | evidence_group |
| TEST-C75A420009CE5F73D140-97D40E00E0 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Pure schema migration preflight consumes authorized proposal source/target IDs/revisions, expected catalog epoch, explicit exact conversion/constraint/compatibility attestations. Emit inert typed obligations and evidence requirements, never an executable worker handle, committed receipt or mutable catalog.

Controlling and related design paths: [schema.md](../../../docs/implementation/crates/schema.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [260-p060-sdl-schema-migration-dsl.md](../../../docs/implementation/260-p060-sdl-schema-migration-dsl.md) · [329-r049-schema-and-interchange-contract.md](../../../docs/implementation/329-r049-schema-and-interchange-contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [evolution.contract.md](evolution.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [migration.md](../../../docs/implementation/crates/migration.md) · [catalog.md](../../../docs/implementation/crates/catalog.md) · [transaction.md](../../../docs/implementation/crates/transaction.md).

### Normative behaviour and paired verification

**REQ-C75A420009CE5F73D140-R149-01.** MUST produce one explicit mapping obligation per target field tied to exact source/target role and stable ID; missing required field must not be invented; unsupported exact conversion/default or ambiguous identity refuses preflight. Selected profile limits plan steps (SDL-MIG1 nullable ADD and qualified RENAME only); source/target mismatch or immutable G1-V/D1C cannot create work.

**TEST-C75A420009CE5F73D140-R149-01 (NotRun; verifies REQ-C75A420009CE5F73D140-R149-01).** NotRun: SDL-MIG1 plan EXPECT VERSION 7, stable rename field ID 18 and ADD FIELD note Text NULLABLE issues inert preview with expected version and explicit role obligations; custom default or retype action refuses. Replace target stable ID with same label but unsupported mapping; refuse before migration job counter changes. Reissue on G1-V, zero work.

**REQ-C75A420009CE5F73D140-R149-02.** MUST bind every semantic proof to exact source cut, target version, admitted scope and plan identity. Preflight success is not cutover; migration executor gathers complete coverage and catalog/transaction revalidates expected epoch/authorization before publishing one transition. Stale plan, failed/incomplete proof or interruption cannot publish; unknown result resolves through original owner identity, never silent reapply.

**TEST-C75A420009CE5F73D140-R149-02 (NotRun; verifies REQ-C75A420009CE5F73D140-R149-02).** NotRun: two authorized preview plans target same old catalog epoch 7; one owner publishes epoch 8 after independent evidence. Second plan preflight proof tied to 7 cannot be reassigned to 8 or rebase automatically; compare owner decision counts and old/new descriptor pins. Abort another plan immediately before qualified cutover; no publication, only owned staging handled by executor.

### Applicability and open decisions

No schema-owned backfill/replay, data edits, checkpoint serialization or scheduler. Migration execution has independent gates; catalog/transaction own publication and old reader retention.

**Open before D4:** Qualified conversion matrix, concrete proof envelope and migration execution/cutover integration remain open. No new retry token format or runtime claim.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [217-p033-document-schema-evolution.md](../../../docs/implementation/217-p033-document-schema-evolution.md) · [260-p060-sdl-schema-migration-dsl.md](../../../docs/implementation/260-p060-sdl-schema-migration-dsl.md) · [329-r049-schema-and-interchange-contract.md](../../../docs/implementation/329-r049-schema-and-interchange-contract.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-C75A420009CE5F73D140-R165-01.** Migration MUST classify exact reversible, approved explicit lossy, and unsupported transitions separately; validation reports immutable proposed source/target scope and dependency evidence without authorizing data rewrite or accepting absent mapping as default.

**TEST-C75A420009CE5F73D140-R165-01 (NotRun; verifies REQ-C75A420009CE5F73D140-R165-01).** NotRun: Target precision 2 from existing exact 1.005 refuses unless explicit approved rounding/retention evidence exists; no execution under validation in any case.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

A pure plan validates exact source/target descriptor identity, stable field mapping and each conversion/default/constraint rule before any executor receives it. Distinguish physical rewrite from read-time default and metadata-only delta; each field records whether values are copied, losslessly converted, or separately approved lossy conversion. Require distinct absence/Null semantics and reject ambiguous mappings or missing target defaults. Bind the finished plan to expected catalog epoch, target dependency set and owner-validation requirements; do not start backfill or cutover.

Controlling design references: [schema.md](../../../docs/implementation/crates/schema.md) · [329-r049-schema-and-interchange-contract.md](../../../docs/implementation/329-r049-schema-and-interchange-contract.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-C75A420009CE5F73D140-R193-01.** Schema mapping MUST be single-valued over every required target field and retain explicit absence/Null behavior; no implicit fallback to name equality.

**TEST-C75A420009CE5F73D140-R193-01 (NotRun; verifies REQ-C75A420009CE5F73D140-R193-01).** Source fields F1:Int and F2:Int nullable; target F3:Int required. Mappings F1→F3 and F2→F3 simultaneously without a declared merge rule refuse; F2 alone with explicit Null and no admitted non-null transformation refuses; a complete F1→F3 exact plan remains proposal only with zero writer acquisition.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Select complete migration transition matrix and typed transformation interface, and validate actual dependency/cutover owners..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

SCHEMA-DRAFT1 default-off proposed selector schema-draft1, existing schema g1-v baseline eight roles compatibility,constraint,field,lib,schema,schema_id,schema_version,validation plus exactly evolution,migration. Schema→Types,Core,Error, all existing g1-v defaults off; inherited base55 exact roles and Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. 65 exact source roles; native existing x86_64-unknown-linux-gnu edition2021 lib, no dev/build/proc-macro/external edge or Catalog import. Private draft operations only, no DDL/cutover/backend. Input immutable admitted old/new relation descriptor, expected catalog epoch, independent complete fixture dependency/consumer list with per-consumer versioned requirements. FieldIDs owner-supplied exact identities, no allocation or by-name equality. Scope/profile/stop/grant before inspection, original resource through Core narrow reexport; copies checked measured and charged, complete result once, partial failure cleanup before refund. Validate full field list duplicate IDs/names and exact current typed descriptor. Local class supports same relation, unchanged primary key/constraint/comparator, identical existing field type/nullability/default. New field only nullable/no default, old relational rows use explicit read-Null, not document Missing. Same-ID rename needs matching name-bound consumer alias to same ID and type, stable-ID consumers preserve ordered declared projection. Exact existing normalized names pinned; no new normalization. Closed dependency roster required; unknown not no dependencies. Complete draft stores old/new identity and epoch, field IDs/ordinals, required consumers, no-change alternative, proof obligations. Aggregate strongest class Identity/MetadataRename/RelationalNullableReadDefault/RequiresSeparateTransition. No effect authorization, implicit cast, actual backfill or new rule registry. BuildDraft over complete classified delta yields target ordered CopyExact(old FieldID,old ordinal) and ExplicitReadNull(new nullable FieldID) actions. Require exact one action per required target field, unchanged type/nullable descriptor of copied source, same expected epoch and dependency proof. No duplicate/dangling mappings, stale epoch or missing required action. Stronger or incomplete class yields explicit no eligible plan. Plan retains exact descriptor IDs and old ordered consumer projection, no data rewrite or writer.

Controlling design references: [schema.md](../../../docs/implementation/crates/schema.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [06-catalog-schema-and-constraints.md](../../../docs/implementation/06-catalog-schema-and-constraints.md) · [329-r049-schema-and-interchange-contract.md](../../../docs/implementation/329-r049-schema-and-interchange-contract.md) · [evolution.contract.md](evolution.contract.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-C75A420009CE5F73D140-R196-01.** Migration draft MUST enumerate complete target recipe with exact original identity and nullable read-default distinction.

**TEST-C75A420009CE5F73D140-R196-01 (NotRun; verifies REQ-C75A420009CE5F73D140-R196-01).** SM01 old F1 Int, target [F2 nullable Text,F1 Int]→[ReadNull(F2),CopyExact(F1,0)] while old projection intact. Missing old F1 or required F2 refuses; no publication. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-schema/src/migration.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): SCHEMA-DRAFT1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [schema.md](../../../docs/implementation/crates/schema.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C75A420009CE5F73D140-R197-01.** Preserve exact approved role crates/samueldb-schema/src/migration.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C75A420009CE5F73D140-R197-01 (NotRun; verifies REQ-C75A420009CE5F73D140-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-schema/src/migration.contract.md membership and scope SCHEMA-DRAFT1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Selected isolated implementation candidate

SCHEMA-DRAFT1 private migration recipe borrows exact classified candidate, rechecks expected epoch/scope/grant and class, emits charged complete target order CopyExact(original FieldID/ordinal) or ExplicitReadNull(new nullable FieldID). Stronger class/missing/invalid/stale/cancel refuses; no field allocation or backfill/publication. Independent host actual [ReadNull(F2),CopyExact(F1,0)] and stale/stronger/no-admitted-work refusal, both explicit release and zero ledger hold verified. No active selector or manifest change.

Actual candidate evidence is recorded separately. All earlier approved roles and full production NotRun status are preserved. The scratch selector and build evidence remain separately recorded, not active workspace or runtime admission.
