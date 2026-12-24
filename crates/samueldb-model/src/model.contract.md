---
document_id: "SDB-DOC-48B02F858582AB3087A0"
title: "Rust contract: crates/samueldb-model/src/model.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 12
package_revision: 232
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/model.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/model.contract.md"
implementation_path: "crates/samueldb-model/src/model.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-48B02F858582AB3087A0-813FFB0E44","REQ-48B02F858582AB3087A0-6D2BA34116","REQ-48B02F858582AB3087A0-R153-01","REQ-48B02F858582AB3087A0-R153-02","REQ-48B02F858582AB3087A0-R156-01","REQ-48B02F858582AB3087A0-R157-01","REQ-48B02F858582AB3087A0-R194-01","REQ-48B02F858582AB3087A0-R216-01","REQ-48B02F858582AB3087A0-R228-01","REQ-48B02F858582AB3087A0-R229-01","REQ-48B02F858582AB3087A0-R230-01","REQ-48B02F858582AB3087A0-R231-01","REQ-48B02F858582AB3087A0-R232-01"]
test_ids: ["TEST-48B02F858582AB3087A0-A2E94225D0","TEST-48B02F858582AB3087A0-55116AEEF9","TEST-48B02F858582AB3087A0-83E15902D6","TEST-48B02F858582AB3087A0-R153-01","TEST-48B02F858582AB3087A0-R153-02","TEST-48B02F858582AB3087A0-R156-01","TEST-48B02F858582AB3087A0-R157-01","TEST-48B02F858582AB3087A0-R194-01","TEST-48B02F858582AB3087A0-R216-01","TEST-48B02F858582AB3087A0-R228-01","TEST-48B02F858582AB3087A0-R229-01","TEST-48B02F858582AB3087A0-R230-01","TEST-48B02F858582AB3087A0-R231-01","TEST-48B02F858582AB3087A0-R232-01"]
referenced_requirement_ids: ["F15","F16","F38","F39"]
prior_document_sha256: "782f9e17592795a3dd54434af0b1e66509df05a8edc44e1609e5ac6d2e8622ae"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2e01c379ea157d1a122759f32b7acf78c2c549acf281c1887ddf7ae0f405e20b"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-48B02F858582AB3087A0-813FFB0E44","REQ-48B02F858582AB3087A0-6D2BA34116"],"dependency":["TEST-48B02F858582AB3087A0-83E15902D6"],"verification":["TEST-48B02F858582AB3087A0-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-48B02F858582AB3087A0-R153-01","test":"TEST-48B02F858582AB3087A0-R153-01","status":"NotRun"},{"requirement":"REQ-48B02F858582AB3087A0-R153-02","test":"TEST-48B02F858582AB3087A0-R153-02","status":"NotRun"},{"requirement":"REQ-48B02F858582AB3087A0-R156-01","test":"TEST-48B02F858582AB3087A0-R156-01","status":"NotRun"},{"requirement":"REQ-48B02F858582AB3087A0-R157-01","test":"TEST-48B02F858582AB3087A0-R157-01","status":"NotRun"},{"requirement":"REQ-48B02F858582AB3087A0-R194-01","test":"TEST-48B02F858582AB3087A0-R194-01","status":"NotRun"},{"requirement":"REQ-48B02F858582AB3087A0-R216-01","test":"TEST-48B02F858582AB3087A0-R216-01","status":"NotRun"},{"requirement":"REQ-48B02F858582AB3087A0-R228-01","test":"TEST-48B02F858582AB3087A0-R228-01","status":"NotRun"},{"requirement":"REQ-48B02F858582AB3087A0-R229-01","test":"TEST-48B02F858582AB3087A0-R229-01","status":"NotRun"},{"requirement":"REQ-48B02F858582AB3087A0-R230-01","test":"TEST-48B02F858582AB3087A0-R230-01","status":"NotRun"},{"requirement":"REQ-48B02F858582AB3087A0-R231-01","test":"TEST-48B02F858582AB3087A0-R231-01","status":"NotRun"},{"requirement":"REQ-48B02F858582AB3087A0-R232-01","test":"TEST-48B02F858582AB3087A0-R232-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
---

# Rust contract: crates/samueldb-model/src/model.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/model.rs` · **Owner:** [model authority](../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../docs/implementation/features/F15.md), [F16](../../../docs/implementation/features/F16.md), [F38](../../../docs/implementation/features/F38.md), [F39](../../../docs/implementation/features/F39.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed fields, identity and catalog epoch → qualified descriptor/evolution or projected value

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check scope/types/defaults/constraints and attach catalog epoch; descriptor does not publish core decision

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
StaleSchema or ConstraintViolation before change

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Rename preserves identity while incompatible schema/provider refuses silent retyping
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Model façade, authority and relational binding (R082)

Route each operation by registered ModelID, catalog generation and semantic role before delegating to an implementation. A document and relational row with identical visible field map remain different model shapes and cannot inherit each other's null/default/conflict behavior. The model entry point may request effects; only the owning transaction layer commits.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ResolveBoundModel takes a stable ModelID, role, authoritative pinned descriptor generation and validated scope. First resolve exact model identity, then verify class/profile and operation capability before assigning an adapter. Bind adapter result to the same identity and basis; never retry a same-name fallback. Fixture a document-typed model and a relation-shaped projection can have identical field names; neither may be opened as the other without exact admitted translation.

## Paired interface R092 · N01

[Integration rule N01](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n01) · [Counterpart](../../../crates/samueldb-model/src/model_id.contract.md).

N01 ← crates/samueldb-model/src/model_id.contract.md. OpenScopedModelUse takes resolved identity, exact descriptor generation and authorized operation profile. Recheck that descriptor and operation are qualified for this identity/cut before selecting the read/inspection pipeline. Fixture A's retained model handle cannot acquire B's descriptor by name after restore; an admitted B operation requires B's exact reference and current scope.

## Implementation acceptance R097-MODEL-09

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

Bind exact descriptor for a document model and matching authorized role with pinned generation g; result refers to the same stable model identity. Present a graph-shaped projection borrowed from a distinct model at g or replace provider binding after validation at g+1: refuse stale/mismatched evidence, with no model-type coercion and no committed effects. Check valid admission does not touch unrelated model providers.

## End-to-end schedule R101-N05-2

[Implementation schedule N05](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n05) · [Step 1](../../../crates/samueldb-model/src/model_descriptor.contract.md#end-to-end-schedule-r101-n05-1) · [Step 3](../../../crates/samueldb-model/src/adapter.contract.md#end-to-end-schedule-r101-n05-3). Documentary acceptance only; not executed.

N05 role 2/3 · Resolve exact model E and route only that bound read operation under g3; identical display labels on another model are not a fallback target. Inject losing rights or generation before opening selected provider: refuse and release pinned request basis, leaving source untouched.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R101-N05 capture resolved model E, g3 descriptor and authorized bound read operation in actual dispatch record. Independently distinguish a same-display other model and watch provider counters while g3 or rights lost before dispatch. No fallback route, worker grant or source change may appear; eligible dispatch proves neither storage provider trust nor rights to another model.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Receive authenticated scoped model identity, allowed role and authoritative pinned descriptor before selecting logical adapter. Check descriptor-kind and operation evidence then return one immutable binding; capability routing remains outside provider execution. Missing version or profile cannot choose a same-named model or wider capability and invalidates stale request instead of reacquiring latest descriptor.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A pinned exact model identity and descriptor generation can bind its explicitly qualified operation; a same-name model, stale generation or unknown provider qualification cannot satisfy that binding. Reject before effect/provider dispatch and release private binding evidence. Retry newly authorized exact model context or continue valid old pin only where current rights allow, never reparse same-name source into another authority.

## Master clause reconciliation R121 M05-020

[Pinned master clause M05-020](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L107-L107) · [Reconciliation register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#m05-020). Reviewed-partial; design only, runtime NotRun.

The absence of a fixed semantic ceiling on supported data models means model selection depends on registered descriptor identity, admitted operation and profiles rather than a hardwired current model list as a semantic limit. It does not allow unknown model tags to execute or imply provider support. Keep inert schema/inspection separate from typed operation; deny unqualified model/version rather than name-based fallback or empty success.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later explicitly qualified model adapter route: exact logical model identity, scoped descriptor generation and admitted operation control dispatch. Missing proof, stale basis or same-name other model must refuse before backend dispatch; no fallback model/authority. Exit after independently scoped read/effect bindings and wrong-profile/no-provider-call controls under [08 model feature contracts](../../../docs/implementation/08-model-feature-contracts.md).

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Bind logical model role to exact scoped identity and pinned descriptor supplied by core/catalog/schema. Model returns a typed operation request to eligible caller rather than looking up a physical provider or opening a writer. No model→storage/transaction/provider edge is introduced. Wrong descriptor kind, stale scope or missing operation qualification ends dispatch even when another model has matching display name or data shape.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-MODEL-ADOPTION: scoped typed relation R@g7 belongs to one exact logical model and qualified role; an unqualified descriptor sharing the name, field order and types must not serve as fallback. Independent dispatch oracle requires one admitted owner route and no substitute provider calls after g7 is invalidated. Preserve pinned generation and observed capability result, no write claim.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Model façade, authority and relational binding (R082) | Review section |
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
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R126 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-48B02F858582AB3087A0-813FFB0E44 | 12 | requirement_group |
| REQ-48B02F858582AB3087A0-6D2BA34116 | 17 | requirement_group |
| TEST-48B02F858582AB3087A0-A2E94225D0 | 22 | evidence_group |
| TEST-48B02F858582AB3087A0-55116AEEF9 | 55 | evidence_group |
| TEST-48B02F858582AB3087A0-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: ResolveBoundModel takes a stable ModelID, role, authoritative pinned descriptor generation and validated scope. First resolve exact model identity, then verify class/profile and operation capability before assigning an adapter. Bind adapter result to the same identity and basis; never retry a same-name fallback. Fixture a document-typed model and a relation-shaped projection can have identical field names; neither may be opened as the other without exact admitted translation. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check scope/types/defaults/constraints and attach catalog epoch; descriptor does not publish core decision; existing IDs REQ-48B02F858582AB3087A0-813FFB0E44, REQ-48B02F858582AB3087A0-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Bind logical model role to exact scoped identity and pinned descriptor supplied by core/catalog/schema. Model returns a typed operation request to eligible caller rather than looking up a physical provider or opening a writer. No model→storage/transaction/provider edge is introduced. Wrong descriptor kind, stale scope or missing operation qualification ends dispatch even when another model has matching display name or data shape.; existing IDs TEST-48B02F858582AB3087A0-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: A pinned exact model identity and descriptor generation can bind its explicitly qualified operation; a same-name model, stale generation or unknown provider qualification cannot satisfy that binding. Reject before effect/provider dispatch and release private binding evidence. Retry newly authorized exact model context or continue valid old pin only where current rights allow, never reparse same-name source into another authority. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: V134-MODEL-ADOPTION: scoped typed relation R@g7 belongs to one exact logical model and qualified role; an unqualified descriptor sharing the name, field order and types must not serve as fallback. Independent dispatch oracle requires one admitted owner route and no substitute provider calls after g7 is invalidated. Preserve pinned generation and observed capability result, no write claim.; existing IDs TEST-48B02F858582AB3087A0-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-48B02F858582AB3087A0-813FFB0E44, REQ-48B02F858582AB3087A0-6D2BA34116 and existing verification identifiers TEST-48B02F858582AB3087A0-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Registered ModelID, descriptor generation and operation role → logical dispatch. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../docs/implementation/crates/model.md) · [457-r126-complete-release-index-and-dependency-boundaries.md](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md) · [08-model-feature-contracts.md](../../../docs/implementation/08-model-feature-contracts.md) · [423-r092-paired-admission-and-retirement-review.md](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md) · [461-r130-complete-dependency-and-authority-register.md](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md) · [model_id.contract.md](model_id.contract.md).

### Normative behaviour and paired acceptance

**REQ-48B02F858582AB3087A0-R153-01.** MUST bind model identity and operation before dispatch

**TEST-48B02F858582AB3087A0-R153-01 (NotRun; verifies REQ-48B02F858582AB3087A0-R153-01).** Same label D exists under model IDs d1,d2; request d1 with d2 proof refuses before calling adapter. (NotRun).

**REQ-48B02F858582AB3087A0-R153-02.** MUST separate logical operation qualification from owner decision

**TEST-48B02F858582AB3087A0-R153-02 (NotRun; verifies REQ-48B02F858582AB3087A0-R153-02).** Valid row mutation stages typed proposal, absent terminal evidence cannot produce commit receipt. (NotRun).

### Applicability and remaining decisions

Qualified named model route only. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish registered modelid, descriptor generation and operation role under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 156 — G1-V semantic reconciliation

**G1-V model-facing carrier contracts (design names).** Model owns the public typed operation/result carriers used by transaction's generic Core EnginePort adapter. G1vReadRequest<C> is the closed Get(typed ObjectId, canonical typed Key) | Scan(typed ObjectId, typed half-open Range, effective page request, optional opaque scoped continuation). G1vWriteRequest<C> is the closed CreateRelation(owner schema/catalog RelationSpec, expected catalog epoch) | CreateKV(owner schema/catalog KVSpec, expected epoch) | Put(typed ObjectId, Key, complete typed RowOrValue) | Delete(typed ObjectId, Key) | Get/Scan as above over writer overlay. Use the existing owner-issued descriptor, key and scalar/composite Value types directly inside model-defined carriers (not parallel Value/key wrappers with separate conversion semantics). G1vReadResult<C> is Found(full typed RowOrValue) | NotFound | Page(ordered owned typed rows, optional continuation, complete extent evidence); G1vWriteResult<C> carries the same typed read/page results when reading own overlay or Staged(effect identity/overlay generation) | NotFound for absent Delete. C is an opaque generic continuation carrier supplied by the transaction owner, never constructed, compared or interpreted by model; this removes any model→transaction dependency. A caller passing C cannot derive authority from its raw fields. Staged is not commit. DDL must be only staged operation, and CreateRelation/CreateKV use exact owner schema/catalog semantics. Model receives canonical types::Value via its allowed types edge; transaction uses these model-owned carriers via its allowed model edge and does not import types directly. Resource/error admission, cursor validation and transaction commit outcome remain their established owners. No arbitrary raw byte semantic API or approximation. Canonical typed data and owner order are converted to physical opaque members only after model validation and through the approved encoding ownership route, outside provider lock. Exact admission/overflow/unsupported mode returns shared G1vError. API types must not create authorization tokens from user-supplied labels or raw offsets. These carrier names define the initial closed operation set rather than enable SQL, SDL, new model or extra DDL modes.

Controlling design references: [lib.contract.md](lib.contract.md) · [value.contract.md](../../samueldb-types/src/value.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**REQ-48B02F858582AB3087A0-R156-01.** The model carrier MUST preserve canonical type/key/value ownership and distinguish staged effects, Found/NotFound, and bounded complete page.

**TEST-48B02F858582AB3087A0-R156-01 (NotRun; verifies REQ-48B02F858582AB3087A0-R156-01).** NotRun: use one canonical wide Integer key and normalized Decimal value through typed Put/Get, attempt incompatible Key/value type and absent Delete; no f64 conversion or accidental commit count. Get and Scan over writer see staged overlay while old snapshot remains unchanged.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

### R157 closed typed semantic carriers and physical mapping responsibilities

The model-owned G1vReadRequest<C>/G1vWriteRequest<C> forms remain as R156 except use ObjectRef (ExactName in the single authorized main namespace or private-issued opaque object handle) rather than caller-supplied raw ObjectID as read/effect authority. ExactName is an inert lookup operand only, compared as exact UTF-8 under current coherent pinned catalog scope; qualified opaque handle carries owner-issued object kind/incarnation/tenant and descriptor identity. The adapter invokes existing catalog scope validation for both alternatives, never latest fallback, raw-offset or raw-ID authority. Thus a newly opened read can resolve a committed relation or KV by name after LV2 without requiring a new unqualified API; schema/catalog return immutable descriptor. CreateRelation and CreateKV use typed declaration-only owner specs as catalog/object specifies (no raw object/field ID issuance by caller); primary role is part of exact declaration order. Keep canonical Key/RowOrValue/Value as the very same owner-defined types (model's allowed types edge); no second value model or untyped byte request.

ReadResult and WriteResult own bounded typed results. Represent each visible cell/row result as an owned entry {typed_key, full typed RowOrValue, visibility}, where visibility = Committed(original in-process visible_commit_position) | Staged(no committed position). Read-only Get exposes Found(entry with Committed) | NotFound. Writer Get may expose Staged entry after own overlay changes or Committed entry for unchanged base; stage Delete yields authorized NotFound, not a public tombstone. Page consists only of ordered owned admitted entries plus one closed terminal disposition Complete | More(C); ReadTxn entries have committed visibility only, writer scan entries can carry staged visibility. Complete means verified full range cover; More carries one opaque transaction-owned continuation bound to current admitted cut/overlay/range/key. A full final page may be Complete when extent proof establishes no remaining eligible key; do not invent continuation based only on page fullness. Failed/incomplete checked page is G1vError and no normal partial Page; already admitted earlier pages remain valid historical in-process observations. No independent combination of optional cursor+complete flag can claim conflicting outcomes. Staged(effect/overlay evidence) at Put/Delete/Create is an operation result, not visibility proof or commit.

The model/catalog/schema preserve logical member grouping, exact field declarations and key comparator from authorized pinned descriptor, and validate the owner's complete typed mapping to the private storage-api/batch physical roles through the transaction adapter; model itself imports no storage-api or encoding (its selected edges remain types/schema/catalog/core/error). Adapter invokes existing encoding owner entry roles using narrow storage-api re-export for scalar/full-row canonical byte frames only; catalog header/field names and fixed scalar IDs/types/epoch/position transfer in the private nonpersistent primitive membership shape, not arbitrary nested CV1 descriptor frames. Physical shape/member ordinal conveys no logical authorization or public cursor. Model/schema validates full typed row/key agreement, no default or omitted required slot, same descriptor generation and independent internal tombstone/current absence semantics. User value identity must never be replaced by raw byte-lexicographic sorting of CV1 frames or hidden provider state.

Controlling design references: [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [batch.contract.md](../../samueldb-storage-api/src/batch.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [object.contract.md](../../samueldb-catalog/src/object.contract.md) · [row.contract.md](relational/row.contract.md) · [validation.contract.md](../../samueldb-schema/src/validation.contract.md).

**REQ-48B02F858582AB3087A0-R157-01.** MUST resolve inert exact name/object handle through the same scoped catalog pin and preserve committed versus staged visibility/position in typed point and page results.

**TEST-48B02F858582AB3087A0-R157-01 (NotRun; verifies REQ-48B02F858582AB3087A0-R157-01).** NotRun: genesis reader pinned before CreateRelation items cannot bind items by name; fresh reader after create and row Put at frontier2 gets exact typed entry Committed(2). Writer stages replacement and scans own page with Staged(no position), while old reader retains Committed(2); raw ID bytes or same-name foreign handle refuse before row seek. Complete final full page has no More token when cover is exact.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 194 — Scoped design closure

K1 reuses native model Get and Found(entry) or NotFound from original scope; Found requires non-null scalar KV and committed visible evidence. Wrong kind, Page/Staged or invalid value refused before owner's release, not processed after public Get. No new result ABI.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [namespace.contract.md](key_value/namespace.contract.md) · [entry.contract.md](key_value/entry.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-48B02F858582AB3087A0-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-48B02F858582AB3087A0-R194-01 (NotRun; verifies REQ-48B02F858582AB3087A0-R194-01).** Point provider attempts Page or staged visible entry; owner refuses before transfer. Valid value retains original committed position and known key.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.

## Revision 216 — native inline typed carrier

**REQ-48B02F858582AB3087A0-R216-01.** Expanded exact static review identity MUST not cause uncharged indirection in existing G1-V RowOrValue or G1vWriteRequest carriers. Keep original finite native inline ownership and charged variable backing; narrowly allow size-variant lint on these two explicit inline enums. No change to request semantics, physical encoding, key authority or runtime capacity policy.

**TEST-48B02F858582AB3087A0-R216-01 (NotRun; verifies REQ-48B02F858582AB3087A0-R216-01).** Run baseline and explicit Q0 native all-target strict Clippy and existing exact typed read/write and model tests. No external allocation introduced. Separate register records actual execution.


## Rev228 — private typed history and successive create inventory

**REQ-48B02F858582AB3087A0-R228-01.** MUST keep the exact fixed privately installed Catalog candidate under exclusive ownership for the typed candidate history; no future Catalog mutations or public query authority inferred. Validate exact current attempt and same ledger, valid descriptor identity present at fixed catalog cut, exact current key custody and domain, full ordered relation shape and nullable field types, exact primary equality; KV exact nonnull value type. A private put insert or replace and delete tombstone must match expected visible old position and exact current frontier. Checked successor and explicit prepaid capacity preflight; copy charged immutable values, retain all candidate versions, no hidden trim, future/prior-base cuts refuse. Old version lookup selects last exact key/object version <= requested cut under original retained owner; tombstone is not a Null row. Private append token borrows current attempt and exclusively owns history; discard settles candidate without advancing frontier; successful private push no allocation, distinct actual owner authorization and durable terminal not inferred.

**TEST-48B02F858582AB3087A0-R228-01 (NotRun in design; verifies REQ-48B02F858582AB3087A0-R228-01).** Actual Core-bound owner fixture uses separate current Security lookup/action and exact object checks; exact two typed Catalog candidates, KV insert A/update B/delete at distinct cuts, prior historical A/B and tombstone, relation Integer primary, nullable Decimal field and replacement, wrong old/object/type/primary/missing field/cut/capacity refuse, exact charged release. Actual data owner/WAL/production temporal query NotRun. Exact same-value/no-net-effect batch refusal remains a Transaction owner qualification gate: an inert private version candidate is not a decision that this logical request qualifies for durable commit. Actual scoped local evidence separately registered.


## Rev229 — atomic private typed batch and original custody

**REQ-48B02F858582AB3087A0-R229-01.** MUST preflight a nonempty list of final selected row effects against one exact original base and one checked successor. Refuse duplicate same object/typed key, invalid old visible position, absent delete, wrong domain/primary/row shape, and same-value replacement (exact normalized domain equality). No hidden last-write-wins or silently omitted effects; Transaction owns collecting overlay and canonical physical ordering/serialization. Each private typed immutable version shares the one next position. Copy all charged values into temporary prepaid backing and preflight root capacity before submission; an exclusive private batch move installs all at once, failed current owner/ledger/work/capacity pre-move retains unchanged root and returns original token to the coordinator branch. Explicitly settle detached empty envelope after transfer. Unknown submission fences root/candidates and all nested charges rather than synthesizing abort. Prior cuts remain immutable. No durable public result without actual independent Transaction/Storage/MVCC owner and exact publication.

**TEST-48B02F858582AB3087A0-R229-01 (NotRun in design; verifies REQ-48B02F858582AB3087A0-R229-01).** Actual linked Core private fixture checks three two-effect batches, identical Decimal normalized equality, empty/duplicate/late malformed/type/primary/old/no-op refusals, exact old and new snapshots, tombstone and capacity, explicit discard and work refusal before transfer. Actual terminal qualification independently registered. Actual scoped local evidence separately registered.

## R230 exact private candidate cleanup and negative custody fence

REQ-48B02F858582AB3087A0-R230-01: The Model-owned history MUST never reopen after loss of original custody. Setting the private negative-only latch precedes fencing every retained version, original key, relation cell, Catalog member and outer envelope. Subsequent candidate reads and preparation refuse even if a still-live attempt can reproduce identity coordinates. The latch provides no positive authority. On initialized relation-cell transfer refusal, explicitly settle every staged cell and the outer envelope even if one settlement fails; preserve accounting failure instead of implying successful cleanup.

TEST-48B02F858582AB3087A0-R230-01: Use two independently selected private object descriptors (relation with non-null wide Integer, nullable Boolean, and exact primary; KV with exact Integer key/value); prove complete typed input, wrong non-null domain and primary rejection, duplicate/stale/no-effect failure all-or-none, valid multi-object batch same successor, exact historical row values and tombstone. Test independent retained custody refusal after original root fence. This is local private Model evidence only; external physical terminal and authorization are other owners' obligations, and public durability remains unqualified.

## R231 bounded typed historical range prerequisite

REQ-48B02F858582AB3087A0-R231-01: Under the exact current owner and live original attempt, `range_private` MUST select only actual live versions of one fixed Catalog object at the chosen retained cut. Distinguish absent and tombstoned keys from explicit field Null. For each key use the newest version at or before the cut; later versions and tombstones at a future cut cannot alter earlier observed versions. Require positive page size, inclusive typed lower and exclusive typed upper; equal endpoints produce an empty page; reversed endpoints, wrong-domain/null keys, unsupported or foreign objects, and out-of-range cuts refuse. An independently checked resume key is exclusive and must lie within the bounds. Compare with the Types owner numeric or payload-lexical comparator, never complete CV1-frame order. Prepay at most min(requested page size, actual retained history count) borrowed references. The reference algorithm checks supersession by scanning later retained entries and maintains only the smallest requested visible keys; O(R²+RP) charged work and O(min(P,R)) reference backing, no semantic count limit. Cancel or refuse under any insufficient grant without returning partial rows; meter scans, comparisons and shifts, recheck current scope/cancellation before return, and explicitly settle private temporary backing on refusal. `has_more` is exact for the selected private cut, not an authenticated continuation. The Model owns neither public cursor, pin, outward result authorization, actual physical read/recovery nor writer overlay reopening. Existing point `candidate_at` remains exact cut-bound and now exposes only its private borrowed key alongside position and typed row.

TEST-48B02F858582AB3087A0-R231-01 (NotRun): Actual owner uses exact scoped security checks for signed -1, 2, 256, 9007199254740993; prove smallest page and strict continuation, old-cut retained 2 versus its later tombstone; `aa` before `z`, empty Bytes before 00. Verify equal/reversed bounds, absent, foreign object, wrong domain, zero page, unrepresentable allocation/resource refusal, pre-cancel and unresolved fence. Check no partial output or residual private reference buffer after refusal. Public cursor and release remain held.

## R232 exact cancellable point and bounded reference scan refinement

REQ-48B02F858582AB3087A0-R232-01: `candidate_at_with_cancel` MUST retain the exact same private point scope and historical cut semantics as `candidate_at`, polling cancellation before descriptor selection, during the Catalog selection and primary-field walk, during the retained row walk and before returning any borrowed candidate. The existing no-cancel caller remains compatible. The immutable Model append invariant guarantees chronological positions and one effect per object/key per position; reverse point walk can stop at the first exact match, including a tombstone, without comparing earlier versions. Range selection may stop scanning at the first position beyond the chosen cut, filter exact typed bounds before supersession checks and use checked binary insertion search over ordered retained references; neither optimization may suppress eligible old versions or change strict resume, page or `has_more` semantics. Poll cancellation at owner walk/compare/move boundaries, consume charged work before every bounded operation, settle temporary borrowed buffers on failure and do not claim mid-comparison interruption or public query/cursor release. No additional type/model profile is enabled.

TEST-48B02F858582AB3087A0-R232-01 (NotRun): Actual original-owner scoped fixture checks retained signed/wide Integer and lexical Text/Bytes pages, old-cut tombstones, current latest-point exact typed value/position and absence, cancellation of Catalog/Model point and range before inspection, equal/reversed bounds, strict resume, insufficient memory, post-allocation work exhaustion with exact ledger cleanup, and unresolved Model refusal. Enumerate all 750 combinations of two cuts, five optional lower choices, five optional upper choices, five optional resume choices and three page sizes against an independent sorted-index oracle; every invalid range refuses without partial results. Observe latest-point work below full absent walk in a fixture without replacing semantic ordering by arrival order. No public result authority is inferred.

## Rev261 — Actual post-barrier recovered private first-row Model owner

The separate `private-staging-row-recovery-fixture` cell consumes a complete independently replayed `RecoveredPrivateCatalog` and the exact ordered, insert-only first row terminal under the original fresh selected Core `PrivatePostStagePermit` Recovery phase. The prior Catalog candidate has already been retired and MUST NOT be reconstructed as an ordinary candidate or ordinary DurableAttempt. A neutral row projection is not a proof: the static Transaction owner MUST derive the complete actual current typed roster from its opaque post-barrier replay candidate, compare native provenance/current policy and full original operation, and use existing StorageAPI/Encoding typed decoding. Model MUST compare the exact Catalog ownership/census/coordinates, immediate terminal position/count, complete object membership, actual fixed shape and every field identity/domain/nullability, exact typed key and primary equality, insert-only old position, and both exact canonical and typed distinct key identity. No arbitrary row limit; preclaimed dense catalog identity lookup and charge-bounded O(n log n) borrowed-reference duplicate verification preserve original operation ordering and avoid sorting owning rows. Numeric alone owns exact integer comparison; Model uses that existing owner API under the new default-off feature. Text/Bytes compare exact checked octets. No duplicate codec or digest oracle.

Model preallocates an exact-capacity private envelope and copies all validated canonical key/row and typed backing into charged ownership only under the exact selected recovery attempt lineage. Independently validated same-ledger sibling/foreign typed backing MUST NOT substitute for original attempt. No root is installed or returned before every row is completely initialized and final current permit/Catalog/cancellation checks pass, preserving exact logical atomicity. Any allocation or validation/refusal returns the original Catalog unchanged and explicitly releases only newly prepared copies; checked accounting failure is not a rollback of the known committed native terminal and MUST hold the corresponding unresolved debt. Caller retains exact original catalog custody and native evidence on uncertainty. A positive owner holds both exact recovered Catalog and immutable typed Model root; no fake empty constructor or ordinary write/query/public result capability. The neutral canonical row projection is independently authenticated only by the actual Transaction/Encoding owner, not by Model reimplementing the codec.

Only exact selected Retirement phase and original recovered owner scope/current permit may destroy the root; retirement must settle each nested typed/canonical backing and actual Catalog in checked owner accounting, not infer physical Native closure. Failure/refusal and abandoned ownership retain unresolved resources and fence the private root. Drop without explicit checked retirement is negative-only. Unknown disposal never re-admits a stage or downgrades the known committed terminal. Ordinary Model history, public visibility, production promotion and subsequent StageNext remain unchanged/held.

Acceptance: composed actual native first private row append/barrier plus independent typed replay under fresh selected recovery owner, exact recovered fixed Catalog coordinates F2/E1/H2, relation object2 target position2 carrying the actual exact Integer and Decimal canonical values, complete row count and canonical byte roster, checked recovered Model+Catalog ownership retirement. Missing/extra/duplicate or wrong-field/key/domain/position/foreign attempt/current permit/shortage/cancel controls must refuse before any new Model root; unknown retirement retains original root/debt. Actual linked and strict Clippy evidence recorded separately; no production/ordinary/public result claim.
