---
document_id: "SDB-DOC-E4A99820E7B7E809FE13"
title: "Rust contract: crates/samueldb-sync/src/schema_sync.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-sync/src/schema_sync.rs"
contract_level: 4
design_path: "crates/samueldb-sync/src/schema_sync.contract.md"
implementation_path: "crates/samueldb-sync/src/schema_sync.rs"
parent_contract: "docs/implementation/crates/sync.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E4A99820E7B7E809FE13-813FFB0E44","REQ-E4A99820E7B7E809FE13-6D2BA34116","REQ-E4A99820E7B7E809FE13-R154-01","REQ-E4A99820E7B7E809FE13-R154-02","REQ-E4A99820E7B7E809FE13-R165-01","REQ-E4A99820E7B7E809FE13-R193-01","REQ-E4A99820E7B7E809FE13-R195-01","REQ-E4A99820E7B7E809FE13-R196-01"]
test_ids: ["TEST-E4A99820E7B7E809FE13-A2E94225D0","TEST-E4A99820E7B7E809FE13-937C5C40E8","TEST-E4A99820E7B7E809FE13-28E4535CA7","TEST-E4A99820E7B7E809FE13-R154-01","TEST-E4A99820E7B7E809FE13-R154-02","TEST-E4A99820E7B7E809FE13-R165-01","TEST-E4A99820E7B7E809FE13-R193-01","TEST-E4A99820E7B7E809FE13-R195-01","TEST-E4A99820E7B7E809FE13-R196-01"]
referenced_requirement_ids: ["F09","F35"]
prior_document_sha256: "402e3b2f735ef2b8f4256e3df7e55b70e36a5c0151f8da497598fb31b2c26f3c"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c2eda8be549301b4ba578bdff515d255c7b37aac6345615ab6372024715fd053"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E4A99820E7B7E809FE13-813FFB0E44","REQ-E4A99820E7B7E809FE13-6D2BA34116"],"dependency":["TEST-E4A99820E7B7E809FE13-28E4535CA7"],"verification":["TEST-E4A99820E7B7E809FE13-28E4535CA7"]}}
paired_requirement_tests: [{"requirement":"REQ-E4A99820E7B7E809FE13-R154-01","test":"TEST-E4A99820E7B7E809FE13-R154-01","status":"NotRun"},{"requirement":"REQ-E4A99820E7B7E809FE13-R154-02","test":"TEST-E4A99820E7B7E809FE13-R154-02","status":"NotRun"},{"requirement":"REQ-E4A99820E7B7E809FE13-R165-01","test":"TEST-E4A99820E7B7E809FE13-R165-01","status":"NotRun"},{"requirement":"REQ-E4A99820E7B7E809FE13-R193-01","test":"TEST-E4A99820E7B7E809FE13-R193-01","status":"NotRun"},{"requirement":"REQ-E4A99820E7B7E809FE13-R195-01","test":"TEST-E4A99820E7B7E809FE13-R195-01","status":"NotRun"},{"requirement":"REQ-E4A99820E7B7E809FE13-R196-01","test":"TEST-E4A99820E7B7E809FE13-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact schema cutover proof, historical decoder retention and transform registry remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["OFF1-SETTLE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-sync/src/schema_sync.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-sync/src/schema_sync.rs` · **Owner:** [sync authority](../../../docs/implementation/crates/sync.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F35](../../../docs/implementation/features/F35.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Device's recorded schema, approved catalog migration and pending operations → compatible revalidation plan or blocked replay.

This file operates inside the sync boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Compare exact type, schema fingerprint and declared migration at current authority before translating; never infer schema from offline payload.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
SchemaMismatch or ResnapshotRequired does not apply lossy transforms or drop pending records silently.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Offline decimal created under former precision cannot silently round under a new schema, while an explicitly qualified exact migration revalidates scope.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## OFF1 schema cutover authority (R066)

For new effects decode historical bytes only through registered historical descriptor and codec. Check authority-published stable-ID mapping for all effect dependencies, including defaults and comparators. Unknown decoder or retired FieldID cannot be inferred from a reused display name.

## Scoped offline and CDC continuity (R079)

Historical compatibility must prove full transitive descriptor closure, including defaults, constraints and policy types. Same visible field ID after rename cannot certify a changed cross-field default; refuse translation without proof.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input device schema basis, original operation identity and exact current approved successor/adaptation evidence; output qualified replay under controlling profile or typed incompatibility. First resolve authorized original receipt when applicable; otherwise validate entire adaptation without modifying original evidence, and abandon private changes if any member fails. Receipt from old basis is not permission for a new operation after cutover.

## Paired interface R090 · F09

[Integration rule F09](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f09) · [Counterpart](../../../crates/samueldb-sync/src/offline.contract.md).

F09 producer for sync/src/offline: verify both pinned schema generations and authority-approved compatibility proof over referenced stable IDs, exact carrier/comparator and declared operation meanings. Emit inert transform tied to original digest and stable linkage, not a modified original operation. Fixture a reviewed rename may qualify but a changed scale or missing proof stops before transforming write intent.

## Implementation acceptance R095-ROOT-24

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-24. Approve rename preserving stable FieldID F under same admitted semantic type, canonical comparison and scoped policy. Reconnect original intent with frozen historical digest; approved transform prepares distinct target effect tied to same original, not a rewritten replay identity. Change F's comparison or scale rule under same display name and require bounded review/refusal before any write.

## End-to-end schedule R098-T05-1

[Implementation schedule T05](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t05) · [Step 2](../../../crates/samueldb-sync/src/synchronizer.contract.md#end-to-end-schedule-r098-t05-2) · [Step 3](../../../crates/samueldb-sync/src/checkpoint.contract.md#end-to-end-schedule-r098-t05-3). Documentary acceptance only; not executed.

T05 · Step 1 of 3, establish optional offline transform. Original group G carries published historical identifier F and exact original digest. Provide approved metadata rename of F with unchanged types, exact semantics and constraints. Return separately bound translation evidence scoped to old and current editions; changed scale negative produces SchemaReviewRequired, no new mutation request. Original replay identity remains frozen.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R098-T05 preserve original typed keys and historical schema identity for a two-member offline group, then supply a later schema using deceptively matching field labels. Compare old canonical intent and any separately allowed transform evidence. Refuse ambiguous map with no local acknowledgement or server mutation; approved mapping evidence alone does not retire staged members.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Consume exact historical source schema and declared compatible mapping from their catalog/schema authority. Prove representational preservation before giving a mapped candidate to group orchestration, retaining canonical original identity and pending history separately. Unknown schema or lossy map blocks effect and checkpoint; matching names are insufficient evidence of equivalence.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A qualified exact historical schema and preserving mapping can hand a mapped candidate to group orchestration without changing canonical original identity. Unknown schema or a lossy carrier blocks effects and checkpoint advancement; discard private mapped candidates, not the original pending history. Retry using freshly qualified authoritative mapping, consulting the original group disposition before resubmitting any previously transferred candidate.

## Master clause reconciliation R117 M19-049

[Pinned master clause M19-049](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1036-L1036) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m19-049). Reviewed-partial; design only, runtime NotRun.

Reconcile against pinned historical schema identities and the exact approved map. Distinguish renamed-but-identical field identity from a same-name incompatible field; preserve original canonical group intent and pending outcomes. Without reversible or otherwise qualified semantic evidence, refuse staging and checkpoint rather than quietly coercing.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Separately qualified OFF1 schema-aware synchronization needs exact historical source schema and current authorized compatible mapping. Case with identical names but incompatible stable identity must refuse while preserving original pending intent. With no explicit transform proof, keep schema reconciliation unavailable; local schema or SDL grammar success cannot qualify this scope.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume catalog and transaction evidence from allowed direct seams; exact schema proof travels through those existing owners rather than a new direct dependency on schema, ingestion or migration implementations. Sync retains original typed intent and cannot change semantics or invent mappings; incompatible or absent schema proof keeps the group pending or refused.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-OFFF13: Stage against descriptor A, switch authoritative schema to B while offline, and reconnect twice: once with a registered exact persisted mapping and once without it. Retain descriptor and mapping identities and require the absent mapping to block before effects. A mapping does not grant authorization; current policy and typed constraints must independently admit the positive path.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: OFF1 schema cutover authority (R066) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R109 | Review section |
| Data model | L1: Rust contract: crates/samueldb-sync/src/schema_sync.rs | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L51: literal candidate | Review context |
| Determinism | L51: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R116 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L83: Release qualification relevance R124 | Review section |
| Observability | L59: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E4A99820E7B7E809FE13-813FFB0E44 | 12 | requirement_group |
| REQ-E4A99820E7B7E809FE13-6D2BA34116 | 17 | requirement_group |
| TEST-E4A99820E7B7E809FE13-A2E94225D0 | 22 | evidence_group |
| TEST-E4A99820E7B7E809FE13-937C5C40E8 | 59 | evidence_group |
| TEST-E4A99820E7B7E809FE13-28E4535CA7 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sync.md](../../../docs/implementation/crates/sync.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R086; L40: Input device schema basis, original operation identity and exact current approved successor/adaptation evidence; output qualified replay under controlling profile or typed incompatibility. First resolve authorized original receipt when applicable; otherwise validate entire adaptation without modifying original evidence, and abandon private changes if any member fails. Receipt from old basis is not permission for a new operation after cutover. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Compare exact type, schema fingerprint and declared migration at current authority before translating; never infer schema from offline payload.; existing IDs REQ-E4A99820E7B7E809FE13-813FFB0E44, REQ-E4A99820E7B7E809FE13-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R127; L94: Consume catalog and transaction evidence from allowed direct seams; exact schema proof travels through those existing owners rather than a new direct dependency on schema, ingestion or migration implementations. Sync retains original typed intent and cannot change semantics or invent mappings; incompatible or absent schema proof keeps the group pending or refused.; existing IDs TEST-E4A99820E7B7E809FE13-28E4535CA7 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R116; L76: A qualified exact historical schema and preserving mapping can hand a mapped candidate to group orchestration without changing canonical original identity. Unknown schema or a lossy carrier blocks effects and checkpoint advancement; discard private mapped candidates, not the original pending history. Retry using freshly qualified authoritative mapping, consulting the original group disposition before resubmitting any previously transferred candidate. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R132; L100: R132-OFFF13: Stage against descriptor A, switch authoritative schema to B while offline, and reconnect twice: once with a registered exact persisted mapping and once without it. Retain descriptor and mapping identities and require the absent mapping to block before effects. A mapping does not grant authorization; current policy and typed constraints must independently admit the positive path.; existing IDs TEST-E4A99820E7B7E809FE13-28E4535CA7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E4A99820E7B7E809FE13-813FFB0E44, REQ-E4A99820E7B7E809FE13-6D2BA34116 and existing verification identifiers TEST-E4A99820E7B7E809FE13-28E4535CA7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Recorded device schema and approved catalog migration to exact revalidation or blocked replay.

Controlling and related design paths: [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [sync.md](../../../docs/implementation/crates/sync.md) · [change.contract.md](change.contract.md) · [offline.contract.md](offline.contract.md).

### Normative behaviour and paired acceptance

**REQ-E4A99820E7B7E809FE13-R154-01.** Schema sync MUST reject unauthorized implicit precision conversion.

**TEST-E4A99820E7B7E809FE13-R154-01 (NotRun; verifies REQ-E4A99820E7B7E809FE13-R154-01).** NotRun — Old decimal value 0.001 becomes scale 2 under new schema; no silent rounding.

**REQ-E4A99820E7B7E809FE13-R154-02.** Schema sync MUST preserve pending identity and original digest through revalidation.

**TEST-E4A99820E7B7E809FE13-R154-02 (NotRun; verifies REQ-E4A99820E7B7E809FE13-R154-02).** NotRun — Stage E under G3, G4 activates and exact migration approved; replay retains E identity or blocks, never new key.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only synthetic evidence discipline for the stated owner. No deployed node, provider/format selection, network dispatch, or activation. Existing qualified profile rules stay authoritative.

Controlling design references: [checkpoint.contract.md](checkpoint.contract.md) · [offline.contract.md](offline.contract.md).

**REQ-E4A99820E7B7E809FE13-R165-01.** MUST preserve staged payload and its original schema binding when target schema or grant differs; decision may hold but must not silently upgrade, round, replace the local base or erase pending intent.

**TEST-E4A99820E7B7E809FE13-R165-01 (NotRun; verifies REQ-E4A99820E7B7E809FE13-R165-01).** NotRun: Offline Decimal value was recorded under schema v1; reconnect under incompatible v2. Keep original exact v1 payload and unresolved indication; no checkpoint advance or automatic resubmission.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Decode historical bytes only through admitted original schema descriptor; compare exact referenced stable IDs/types/defaults/keys/constraints/comparator/policy semantics to current published descriptor. Qualified rename changes display metadata only and binds derived effect digest separately; changed shape returns review required without replacing original bytes.

Readiness: targeted design refinement only. Exact schema cutover proof, historical decoder retention and transform registry remain open. No activation or implementation conformance is claimed.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [390-r058-offline-settlement-contract.md](../../../docs/implementation/390-r058-offline-settlement-contract.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-E4A99820E7B7E809FE13-R193-01.** Schema sync MUST distinguish authority-approved stable-ID rename from type/scale/key/constraint change.

**TEST-E4A99820E7B7E809FE13-R193-01 (NotRun; verifies REQ-E4A99820E7B7E809FE13-R193-01).** Rename amount to value preserving FieldID and scale; qualified transform may produce separately bound derived effect. Change Decimal scale or key then same original replay is held, no silent resubmission.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact schema cutover proof, historical decoder retention and transform registry remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Compare stable IDs and shape/policy/effect fingerprint equality as typed synthetic metadata proof; compatible rename preserves original historical identity and derived binding separate.

Scoped only to OFF1-SETTLE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [390-r058-offline-settlement-contract.md](../../../docs/implementation/390-r058-offline-settlement-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [200-offline-provisional-batches.md](../../../docs/implementation/200-offline-provisional-batches.md) · [201-offline-bounded-reconnect.md](../../../docs/implementation/201-offline-bounded-reconnect.md) · [408-r066-offline-schema-cutover.md](../../../docs/implementation/408-r066-offline-schema-cutover.md).

**REQ-E4A99820E7B7E809FE13-R195-01.** Schema fixture MUST not treat modified scale/key/comparator/policy as rename-only compatibility.

**TEST-E4A99820E7B7E809FE13-R195-01 (NotRun; verifies REQ-E4A99820E7B7E809FE13-R195-01).** OF0-04 same stable field rename compatible, scale change ReviewRequired.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-sync/src/schema_sync.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): OFF1-SETTLE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sync.md](../../../docs/implementation/crates/sync.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-E4A99820E7B7E809FE13-R196-01.** Preserve exact approved role crates/samueldb-sync/src/schema_sync.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-E4A99820E7B7E809FE13-R196-01 (NotRun; verifies REQ-E4A99820E7B7E809FE13-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-sync/src/schema_sync.contract.md membership and scope OFF1-SETTLE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-E4A99820E7B7E809FE13-R235-01.** Exact stable object/field and all type/key/default/constraint/comparator/policy/effect fingerprints match, no automatic translation. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-E4A99820E7B7E809FE13-R235-01 (NotRun in design; verifies REQ-E4A99820E7B7E809FE13-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
