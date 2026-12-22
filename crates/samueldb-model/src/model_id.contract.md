---
document_id: "SDB-DOC-F9FAC288B11B5238842D"
title: "Rust contract: crates/samueldb-model/src/model_id.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 158
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/model_id.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/model_id.contract.md"
implementation_path: "crates/samueldb-model/src/model_id.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F9FAC288B11B5238842D-813FFB0E44","REQ-F9FAC288B11B5238842D-6D2BA34116","REQ-F9FAC288B11B5238842D-R153-01","REQ-F9FAC288B11B5238842D-R153-02"]
test_ids: ["TEST-F9FAC288B11B5238842D-A2E94225D0","TEST-F9FAC288B11B5238842D-55116AEEF9","TEST-F9FAC288B11B5238842D-83E15902D6","TEST-F9FAC288B11B5238842D-R153-01","TEST-F9FAC288B11B5238842D-R153-02"]
referenced_requirement_ids: ["F15","F16","F38","F39"]
prior_document_sha256: "b8990d14c59927de6a389e185fc1d1d2adf4334bcb9a397a54f5f8058238915a"
source_revision: "Rev145"
coverage_status: "R158 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "208b75b10eff56d18a4ca16d5c182ab12efaabbf2d66981bc36517971b355f37"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F9FAC288B11B5238842D-813FFB0E44","REQ-F9FAC288B11B5238842D-6D2BA34116"],"dependency":["TEST-F9FAC288B11B5238842D-83E15902D6"],"verification":["TEST-F9FAC288B11B5238842D-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-F9FAC288B11B5238842D-R153-01","test":"TEST-F9FAC288B11B5238842D-R153-01","status":"NotRun"},{"requirement":"REQ-F9FAC288B11B5238842D-R153-02","test":"TEST-F9FAC288B11B5238842D-R153-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-model/src/model_id.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/model_id.rs` · **Owner:** [model authority](../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../docs/implementation/features/F15.md), [F16](../../../docs/implementation/features/F16.md), [F38](../../../docs/implementation/features/F38.md), [F39](../../../docs/implementation/features/F39.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed raw identity plus authority scope → stable scoped identifier or lookup

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate domain/length/canonical encoding and keep store incarnation separate; never derive authority from external name

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidIdentity, ScopedNotFound or Denied

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Same raw bytes from wrong namespace cannot validate as target ID
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Model façade, authority and relational binding (R082)

Identity includes the model domain and authority scope, independent of display name or storage path. An ID copied between two tenant envelopes must not compare as the same qualified object by raw local payload alone. Validate canonical tag and provenance before resolution; opaque ID possession confers no authorization.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ResolveModelIdentity takes canonical typed model identity, store incarnation, tenant scope and authorized snapshot. Check identity domain before resolving, then compare scoped catalog reference; the identifier is not a model kind or grant. Fixture restored store B has the same displayed name and raw model ID as A but the old A handle rejects, unless an explicitly authorized mapping creates a new B reference.

## Paired interface R092 · N01

[Integration rule N01](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n01) · [Counterpart](../../../crates/samueldb-model/src/model.contract.md).

N01 → crates/samueldb-model/src/model.contract.md. ResolveScopedModelID takes raw registered ModelID, tenant/store incarnation and authorized catalog cut. Validate typed identity scope before returning immutable model reference; same raw bytes from a replacement incarnation cannot satisfy it. Fixture a model restored into B with A's display name still requires explicit B binding.

## Implementation acceptance R096-MODEL-13

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

Fixture canonical logical ID m registered in two independent store incarnations under the same display alias; A can resolve m in its authorized pinned catalog but old A token fails in B without verified explicit remapping. Measure one allowed scoped lookup, zero alternate-tenant probes, no model/owner creation and no retained foreign descriptor on failure.

## End-to-end schedule R102-N03-1

[Implementation schedule N03](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n03) · [Step 2](../../../crates/samueldb-model/src/lib.contract.md#end-to-end-schedule-r102-n03-2) · [Step 3](../../../crates/samueldb-model/src/graph/mod.contract.md#end-to-end-schedule-r102-n03-3). Documentary acceptance only; not executed.

N03 role 1/3 · Freeze authorized graph ModelID G in store incarnation I and pinned catalog cut C. Same raw model ID from store J or a parent-decision epoch cannot qualify this identity. Refuse before cross-scope probes and return only an eligible typed identity reference, not a graph reader or emitted edge.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R102-N03 compare exact scoped ModelID G/store incarnation I/cut C against independent catalog identity fixture, then substitute same raw ID under J. Confirm disallowed substitution exposes no other-scope lookup or view and cannot be reopened by display alias; release rejected ID context. A scope-insensitive identity equality result blocks model binding qualification.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Before model descriptor resolution validate canonical typed ID, logical domain, tenant/store incarnation and scoped catalog authority; keep display labels and revision coordinates separate. Hand identity reference to model lookup, never a capability, backend address or cross-store remapping. Missing scope or mistaken incarnation requires scoped non-resolution/refusal before provider lookup, not name fallback.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Matching canonical ModelID in the verified tenant/store incarnation and pinned authority resolves; same raw bytes in another incarnation or display alias reuse do not. Withhold typed reference and avoid cross-scope probes on mismatch; release request-owned check. Retry only exact authorized identity or explicit approved remapping. ID parsing/success cannot confer graph access, mutation or provider execution.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/02-core-api-identities.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Keep raw ModelID identity separate from scope, kind, descriptor generation and authority proof. Identical ID bytes observed under another store incarnation cannot rebind old scoped handle. Check exact qualified identity domain and lookup authorization before returning any descriptor reference; privacy-sensitive unknown and denied outcomes must not become an existence oracle, and replacement by a same-named model requires separately authorized new handle.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Independently qualified D1C typed identity: require correct verified store incarnation and scoped logical IDs tied to mode-2 catalog before binding durable row operations. Same raw ID in another store or stale recovered incarnation refuses without alias fallback. Exit with synthetic pinned scope and negative wrong-store identity controls under [70 d1c typed embedded profile](../../../docs/implementation/70-d1c-typed-embedded-profile.md) and [71 d1c catalog records](../../../docs/implementation/71-d1c-catalog-records.md); valid volatile model ID does not establish durable continuity.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use scoped typed identity from core and authorized immutable catalog resolution before returning a logical ModelID reference. It cannot invoke storage discovery, external identity service or host pointer resolution, and the identifier itself is not a provider capability. Wrong tenant/store incarnation, unknown logical kind or revoked visibility refuses scoped lookup without probing a same-named replacement.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-MODEL-INCARNATION: qualified ModelID raw value M in store A resolves under authorized A binding; same bytes M in fresh restored B cannot open through A's stale reference. Independent identity oracle includes scope/cut rather than name or field set. Capture exact incarnation distinction and no probes/owner actions for denied target.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-TIM-016 · ModelObjectIdentity](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-016)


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
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F9FAC288B11B5238842D-813FFB0E44 | 12 | requirement_group |
| REQ-F9FAC288B11B5238842D-6D2BA34116 | 17 | requirement_group |
| TEST-F9FAC288B11B5238842D-A2E94225D0 | 22 | evidence_group |
| TEST-F9FAC288B11B5238842D-55116AEEF9 | 55 | evidence_group |
| TEST-F9FAC288B11B5238842D-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: ResolveModelIdentity takes canonical typed model identity, store incarnation, tenant scope and authorized snapshot. Check identity domain before resolving, then compare scoped catalog reference; the identifier is not a model kind or grant. Fixture restored store B has the same displayed name and raw model ID as A but the old A handle rejects, unless an explicitly authorized mapping creates a new B reference. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate domain/length/canonical encoding and keep store incarnation separate; never derive authority from external name; existing IDs REQ-F9FAC288B11B5238842D-813FFB0E44, REQ-F9FAC288B11B5238842D-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Use scoped typed identity from core and authorized immutable catalog resolution before returning a logical ModelID reference. It cannot invoke storage discovery, external identity service or host pointer resolution, and the identifier itself is not a provider capability. Wrong tenant/store incarnation, unknown logical kind or revoked visibility refuses scoped lookup without probing a same-named replacement.; existing IDs TEST-F9FAC288B11B5238842D-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Matching canonical ModelID in the verified tenant/store incarnation and pinned authority resolves; same raw bytes in another incarnation or display alias reuse do not. Withhold typed reference and avoid cross-scope probes on mismatch; release request-owned check. Retry only exact authorized identity or explicit approved remapping. ID parsing/success cannot confer graph access, mutation or provider execution. | Review applicability and completeness |
| Acceptance evidence | L92–97, Implementation evidence packet R134; L96: V134-MODEL-INCARNATION: qualified ModelID raw value M in store A resolves under authorized A binding; same bytes M in fresh restored B cannot open through A's stale reference. Independent identity oracle includes scope/cut rather than name or field set. Capture exact incarnation distinction and no probes/owner actions for denied target.; existing IDs TEST-F9FAC288B11B5238842D-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F9FAC288B11B5238842D-813FFB0E44, REQ-F9FAC288B11B5238842D-6D2BA34116 and existing verification identifiers TEST-F9FAC288B11B5238842D-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed raw scoped identity → stable model identifier or refusal. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../docs/implementation/crates/model.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [423-r092-paired-admission-and-retirement-review.md](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md) · [461-r130-complete-dependency-and-authority-register.md](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md) · [model.contract.md](model.contract.md).

### Normative behaviour and paired acceptance

**REQ-F9FAC288B11B5238842D-R153-01.** MUST validate identity domain and store incarnation

**TEST-F9FAC288B11B5238842D-R153-01 (NotRun; verifies REQ-F9FAC288B11B5238842D-R153-01).** Raw ID 17 from store A cannot bind model 17 in store B under A-only scope. (NotRun).

**REQ-F9FAC288B11B5238842D-R153-02.** MUST never derive authority from display name or untrusted raw ID

**TEST-F9FAC288B11B5238842D-R153-02 (NotRun; verifies REQ-F9FAC288B11B5238842D-R153-02).** Rename model M to N; stable ID persists; public label N alone cannot establish authorized lookup. (NotRun).

### Applicability and remaining decisions

Qualified scoped model identity. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish typed raw scoped identity under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 158 — G1-V semantic reconciliation

### First G1-V model role applicability
In the G1-V selected module cell the existing typed role discrimination checks only the profile's admitted Relation or KV logical role from the exact catalog ObjectID-bound, scoped descriptor supplied by its owner. No separately allocated ModelID, ModelID-from-ObjectID alias, display-name registration or caller raw token is required or allowed to prove that object. Distinct roles must not be interchanged even if raw ObjectID equality is presented. Generic registered ModelID constructors, rename and other model-kind registration remain later independently qualified semantics; their R153 tests are not mandatory first G1-V activation. Existing table/namespace cross-kind and cross-incarnation tests cover this scoped role check. No new dependency or type registry.

Controlling design references: [model_descriptor.contract.md](model_descriptor.contract.md) · [table.contract.md](relational/table.contract.md) · [namespace.contract.md](key_value/namespace.contract.md) · [object_id.contract.md](../../samueldb-catalog/src/object_id.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.
