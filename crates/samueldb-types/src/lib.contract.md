---
document_id: "SDB-DOC-F067FC113CDC73FF5257"
title: "Rust contract: crates/samueldb-types/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 14
package_revision: 247
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-types/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-types/src/lib.contract.md"
implementation_path: "crates/samueldb-types/src/lib.rs"
parent_contract: "docs/implementation/crates/types.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F067FC113CDC73FF5257-813FFB0E44","REQ-F067FC113CDC73FF5257-6D2BA34116","REQ-F067FC113CDC73FF5257-R148-01","REQ-F067FC113CDC73FF5257-R148-02","REQ-F067FC113CDC73FF5257-R195-01","REQ-F067FC113CDC73FF5257-R196-01","REQ-F067FC113CDC73FF5257-R223-01","REQ-F067FC113CDC73FF5257-R228-01","REQ-F067FC113CDC73FF5257-R229-01","REQ-F067FC113CDC73FF5257-R231-01","REQ-F067FC113CDC73FF5257-R235-01","REQ-F067FC113CDC73FF5257-R236-01","REQ-F067FC113CDC73FF5257-R247-01"]
test_ids: ["TEST-F067FC113CDC73FF5257-A2E94225D0","TEST-F067FC113CDC73FF5257-9FC8F8A341","TEST-F067FC113CDC73FF5257-462CB555EF","TEST-F067FC113CDC73FF5257-R148-01","TEST-F067FC113CDC73FF5257-R148-02","TEST-F067FC113CDC73FF5257-R195-01","TEST-F067FC113CDC73FF5257-R196-01","TEST-F067FC113CDC73FF5257-R223-01","TEST-F067FC113CDC73FF5257-R228-01","TEST-F067FC113CDC73FF5257-R229-01","TEST-F067FC113CDC73FF5257-R231-01","TEST-F067FC113CDC73FF5257-R235-01","TEST-F067FC113CDC73FF5257-R236-01","TEST-F067FC113CDC73FF5257-R247-01"]
referenced_requirement_ids: ["F08","F43","F68","P099"]
prior_document_sha256: "25fad913d9c90c5ccf1df01a989bef9bb300ce3560e875c57fc2c6de10393ecf"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b6696e379c62b0163b9f00aec0220b69f1914cdbb8e3361ee331c895539883dc"
paired_requirement_tests: [{"requirement":"REQ-F067FC113CDC73FF5257-R148-01","test":"TEST-F067FC113CDC73FF5257-R148-01","status":"NotRun"},{"requirement":"REQ-F067FC113CDC73FF5257-R148-02","test":"TEST-F067FC113CDC73FF5257-R148-02","status":"NotRun"},{"requirement":"REQ-F067FC113CDC73FF5257-R195-01","test":"TEST-F067FC113CDC73FF5257-R195-01","status":"NotRun"},{"requirement":"REQ-F067FC113CDC73FF5257-R196-01","test":"TEST-F067FC113CDC73FF5257-R196-01","status":"NotRun"},{"requirement":"REQ-F067FC113CDC73FF5257-R223-01","test":"TEST-F067FC113CDC73FF5257-R223-01","status":"NotRun"},{"requirement":"REQ-F067FC113CDC73FF5257-R228-01","test":"TEST-F067FC113CDC73FF5257-R228-01","status":"NotRun"},{"requirement":"REQ-F067FC113CDC73FF5257-R229-01","test":"TEST-F067FC113CDC73FF5257-R229-01","status":"NotRun"},{"requirement":"REQ-F067FC113CDC73FF5257-R231-01","test":"TEST-F067FC113CDC73FF5257-R231-01","status":"NotRun"},{"requirement":"REQ-F067FC113CDC73FF5257-R235-01","test":"TEST-F067FC113CDC73FF5257-R235-01","status":"NotRun"},{"requirement":"REQ-F067FC113CDC73FF5257-R236-01","test":"TEST-F067FC113CDC73FF5257-R236-01","status":"NotRun"},{"requirement":"REQ-F067FC113CDC73FF5257-R247-01","test":"TEST-F067FC113CDC73FF5257-R247-01","status":"NotRun"}]
r195_review: {"disposition":"D4 candidate scoped as specified; owner approval pending","remaining_gate":"Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact DOC1-TYPED design selection. Model must separately qualify path authorization and profile; no public generic nested encoding, persistence or update authority; actual graph/runtime NotRun."}
---

# Rust contract: crates/samueldb-types/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-types/src/lib.rs` · **Owner:** [types authority](../../../docs/implementation/crates/types.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F43](../../../docs/implementation/features/F43.md), [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the types boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for types; bind declared sibling modules (array, composite, extension, map, optional, record, reference, scalar, temporal_context, type_descriptor and other declared peers), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed values, shape and ownership (R081)

Keep raw claims, opaque extension envelopes and validated semantic values distinguishable at the façade. Do not publicly implement conversions that turn opaque/candidate input into a validated value without an exact descriptor and context; import/build does not initialize provider, registry or catalog. Compile-test the default profile without optional type implementations and ensure restricted composites cannot be constructed by importing a re-export.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M08-001](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-001), [M08-002](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-002), [M08-041](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-041), [M10-001](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-001).

Expose registered descriptors and operation eligibility through the one types authority; numeric kernels evaluate exact or rounded values but never register a competing identity. Require model adapters to obtain the same TypeID/version/descriptor for a shared logical value. Test that two models bind the same Decimal shape to one exact domain and cannot install incompatible model-private equality under that identity.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OpenTypedBoundary takes requested type domain, operation and admitted qualifier. Keep candidate encoded bytes, authorized opaque extension carrier and validated immutable value as distinguishable boundaries; returning opaque custody does not validate a semantic type. Fixture default scalar build exposes no unchecked extension-to-Value conversion, and requests for unavailable descriptor comparison refuse before opening a provider.

## Paired interface R093 · N01

[Integration rule N01](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#n01) · [Counterpart](../../../crates/samueldb-encoding/src/lib.contract.md).

N01 → crates/samueldb-encoding/src/lib.contract.md. Expose a descriptor-qualified semantic value or explicit opaque carrier as separate output kinds with immutable type/edition and scope. Keep raw spans and descriptor claims unvalidated; an opaque validated transport envelope cannot forge semantic Value. Fixture a registered opaque carrier may preserve exact bytes under permitted forwarding without satisfying requested ordered comparison.

## Implementation acceptance R097-MODEL-19

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

Request exact G1-V Integer admission through documented typed façade with canonical value 19 and successful grant, preserving valid type and ownership. Attempt using a separately approved opaque extension carrier as Value or requesting an unavailable ordered comparator: refuse before plugin callback. Importing modules cannot register capabilities; retained evidence is explicit only on a qualified successful type route.

## End-to-end schedule R102-N06-1

[Implementation schedule N06](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n06) · [Step 2](../../../crates/samueldb-types/src/validation.contract.md#end-to-end-schedule-r102-n06-2) · [Step 3](../../../crates/samueldb-model/src/vector/mod.contract.md#end-to-end-schedule-r102-n06-3). Documentary acceptance only; not executed.

N06 role 1/3 · Bind exact numeric typed domain for a qualified vector request, using ordered Integer components [1,−2] and declared admissible dimension two; types façade does not choose vector metric/provider or read profile. A Rational component 1/1 cannot be implicitly retagged under Integer. Refuse before partial typed candidate with no optional vector activation.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R102-N06 record typed façade admission of ordered Integer [1,−2] only under admitted descriptor/profile. Supply Rational 1/1 component or a mere opaque registered carrier; independent exact domain oracle requires rejection before vector/metric operation or owned typed output. No plugin activation from import, unchecked conversion, or hidden cross-domain cast may support signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build the typed façade with scoped registry/core identity and qualified numeric/error dependencies, exposing separately typed descriptor, validation and value construction outcomes. Require validated shape before owned value transfer and exclude candidate or opaque-to-semantic shortcuts. Codec consumers can accept eligible typed output but the façade does not depend on encoding, write state, implicit extensions or caller-provided unchecked results.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

An authored type claim, qualified opaque carrier and validated typed Value represent separate evidence. Unsupported semantic conversion or absent exact descriptor never widens carrier ownership into provider execution permission. Refuse before dispatch, release private validation candidates and leave the already authorized opaque record intact as policy allows; retry only explicit qualified semantic or opaque role, not a façade bypass.

## Master clause reconciliation R120 M08-001

[Pinned master clause M08-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L284-L284) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m08-001). Reviewed-partial; design only, runtime NotRun.

Keep type authority independent of model and storage: when a qualified model publishes use of an existing type, hand off exact TypeID, edition and operation context from the shared types/registry binding rather than installing a copied model-local descriptor. One model may decline a shared type for its own operation, but cannot redefine canonical equality of values it does admit. A physically identical payload under another registered type remains a distinct value domain.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required for the narrow typed façade and owned values, not all registered future domains. Missing exact type/descriptor ownership or an unchecked opaque conversion blocks invoking first scalar/row operation; importing modules must not enable an optional provider. Exit with scope-bound checked public construction and typed refusal for unqualified forms under [349 r051 first implementation handoff](../../../docs/implementation/349-r051-first-implementation-handoff.md).

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use declared core/numeric/registry/error ownership to assemble typed façade with candidate, opaque and semantically validated boundaries kept separate. Do not expose direct types dependency on model, schema/storage or encoding, or automatically activate a provider on import. Missing eligible identity or authorization keeps the requested surface unqualified; typed metadata cannot construct a false semantic value.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-TYPED-FACADE: qualified narrow G1-V path admits exact Integer 23 and owned typed value. Attempt to route syntactically valid but unsupported registered opaque extension to same semantic type operation: refuses with zero provider/runtime calls. Independent public surface and profile matrix distinguish available constructor, opaque retention and unqualified operation; retain selected build/role evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L53: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L45: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F067FC113CDC73FF5257-813FFB0E44 | 12 | requirement_group |
| REQ-F067FC113CDC73FF5257-6D2BA34116 | 17 | requirement_group |
| TEST-F067FC113CDC73FF5257-A2E94225D0 | 22 | evidence_group |
| TEST-F067FC113CDC73FF5257-9FC8F8A341 | 61 | evidence_group |
| TEST-F067FC113CDC73FF5257-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Crate entry exposes declared TypeId, Value, TypeDescriptor, ComparatorId and FieldId concepts plus qualified constructor/validator roles through current owned modules; no runtime effects or provider setup on import. Actual symbol names await review.

Controlling and related design paths: [types.md](../../../docs/implementation/crates/types.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [value.contract.md](value.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [type_version.contract.md](type_version.contract.md) · [validation.contract.md](validation.contract.md) · [numeric.md](../../../docs/implementation/crates/numeric.md).

### Normative behaviour and paired verification

**REQ-F067FC113CDC73FF5257-R148-01.** MUST preserve the existing candidate direct dependency ceiling core/numeric/registry/error and no types→encoding/schema/catalog/model/transaction/storage edge; imports must not activate unqualified providers or re-export unchecked construction paths.

**TEST-F067FC113CDC73FF5257-R148-01 (NotRun; verifies REQ-F067FC113CDC73FF5257-R148-01).** After source exists, inspect isolated minimal normal/dev/build target graph and public export snapshot; deliberate encoding dependency, public raw unchecked Value constructor or hidden runtime initialization fails acceptance.

**REQ-F067FC113CDC73FF5257-R148-02.** MUST distinguish metadata inspection, semantic value transfer and opaque carriage in the public capability surface. Unqualified optional operations refuse without granting wider typed operations or silently invoking fallback providers.

**TEST-F067FC113CDC73FF5257-R148-02 (NotRun; verifies REQ-F067FC113CDC73FF5257-R148-02).** G1-V caller constructs Integer(17) via checked path; requests opaque extension semantic comparison and general array, both Unsupported. Confirm no provider invocations/registration mutations and successful Integer remains valid.

### Applicability and open decisions

This is namespace/visibility governance; does not define wire encoding or storage, scheduling, authorization or commit. Safe Rust and qualified Cargo activation inherited.

**Open before D4:** Exact API visibility, feature names, resolved target/lock closure and compile-negative fixtures need actual evidence.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 157 — G1-V semantic reconciliation

### Rev157 first-profile module admission register

For the explicit first G1-V library cell, the eligible planned source module set (relative to this crate src directory, with .rs suffix) is: `lib.rs`, `optional.rs`, `record.rs`, `scalar.rs`, `type_descriptor.rs`, `type_id.rs`, `type_version.rs`, `validation.rs`, `value.rs`. Exclude from this cell: `array.rs`, `composite.rs`, `extension.rs`, `map.rs`, `reference.rs`, `temporal_context.rs`. Canonical admitted scalar and descriptor-bound full row with explicit Null/Missing handling; opaque unsupported tag refusal is not plugin, array/map/general composite, reference or temporal activation. This is an owner-constrained proposed module admission set, not an observed module import graph or an instruction to implement an entire shared module. Restrict each included shared module to the stated first-profile branch; expose only the qualified re-exports and keep internal helpers private. Explicitly cfg-exclude other files and non-G1-V code paths from this cell. If an included module requires an excluded module, an unreviewed import or an absent helper, stop before changing the graph and reconcile the owning port; do not remove a required fixture or add a default feature to make the build pass. The actual Rust module/import/target graph, cfgs, compilation and behavioral acceptance remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [types.md](../../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [optional.contract.md](optional.contract.md) · [record.contract.md](record.contract.md) · [scalar.contract.md](scalar.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [type_id.contract.md](type_id.contract.md) · [type_version.contract.md](type_version.contract.md) · [validation.contract.md](validation.contract.md) · [value.contract.md](value.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

The selected G1-V façade exposes only the owner-canonical Value (admitted scalar roles), typed checked Record/full-row carrier, Presence, exact built-in type/operation descriptor binding and checked validation. Model and encoding use the same Types-owned carrier, never a second Value, general arbitrary Sequence/map or extension dispatcher. Constructors validate before moving checked owned data and never issue authorization. General TypeID/version capabilities stay isolated from exact initial built-in roles. Types' selected direct edges remain core/numeric/registry/error. For fallible retained owned buffers, consume only the approved narrow Core re-exports of the original resource-owned RequestGrant, RetainedTicket and ChargedBuffer<T> envelope (where T is the owner-supplied backing, not element type; e.g. ChargedBuffer<Vec<u8>>); no direct Types→resource edge, duplicate grant, allocator service or wildcard export. Numeric values use owner numeric values with exact charge transfers. No provider opens or implied capability activation.

Controlling design references: [value.contract.md](value.contract.md) · [record.contract.md](record.contract.md) · [optional.contract.md](optional.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [lib.contract.md](../../samueldb-core/src/lib.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [lib.contract.md](../../samueldb-encoding/src/lib.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `lib.rs`, `optional.rs`, `record.rs`, `scalar.rs`, `type_descriptor.rs`, `type_id.rs`, `type_version.rs`, `validation.rs`, `value.rs`. Exclude from this cell: `array.rs`, `composite.rs`, `extension.rs`, `map.rs`, `reference.rs`, `temporal_context.rs`. Role: Canonical closed scalar, explicit Null/Missing and descriptor-bound row, original resource-owner charge handoff; no general maps or extension carrier at public boundary. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [optional.contract.md](optional.contract.md) · [record.contract.md](record.contract.md) · [scalar.contract.md](scalar.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [type_id.contract.md](type_id.contract.md) · [type_version.contract.md](type_version.contract.md) · [validation.contract.md](validation.contract.md) · [value.contract.md](value.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 195 — Candidate design closure

COLLECTION-LOCAL1 selected additions array, composite, map only. Use existing native x86_64-unknown-linux-gnu and edition2021, default-off g1-v Types baseline 9 roles (lib, optional, record, scalar, type_descriptor, type_id, type_version, validation, value) plus only declared optional leaves. Types→Core, Numeric, Registry, Error; Core→Error, Resource, Registry; Registry→Error, Resource; Numeric→Resource, Error; Resource→Error; Error→none. All dependencies existing g1-v defaults off, including Numeric's exact 13 roles, Core 11, Registry 7 (discovery excluded), Resource 8 (priority excluded), Error 7. No direct Types→Resource edge: original resource-owned capabilities via Core narrow re-export. No dev/build/proc-macro/external edges, new source, actual manifest change or target. Private same-leaf unit fixtures, no public Value enum extension. Candidate selectors mutually exclusive and off by default. Actual graph/runtime NotRun. Private constructors and borrowed access; no new public Value variant, reexport, native ABI or declaration in actual manifest.

Facade owner: candidate calls are available only to typed private fixture/kernel handoff; on unselected mode no dispatch. No public reexports of local types or constructors. Verify baseline callable surface separately from selected source count.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [array.contract.md](array.contract.md) · [composite.contract.md](composite.contract.md) · [map.contract.md](map.contract.md).

**REQ-F067FC113CDC73FF5257-R195-01.** Collection candidate MUST bind exact selected graph and keep unknown optional siblings excluded.

**TEST-F067FC113CDC73FF5257-R195-01 (NotRun; verifies REQ-F067FC113CDC73FF5257-R195-01).** COLLECTION-LOCAL1 privately builds Text map with present Null and missing key, but ordinary G1-V Value remains closed seven-domain enum and cannot publicly import MapText or Array carrier. Extension or temporal operation not admitted in selected private collection scope. Rust NotRun.

**Design handoff disposition:** D4 candidate scoped as specified; owner approval pending.

**Remaining gate:** Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

Façade exposes only DocDescriptor/DocValue and typed borrowed accessors plus checked construction/owned clone under doc1-typed; no public recursive Value or generic raw unchecked arena ID. Baseline G1-V remains unchanged.

DOC1-TYPED proposed default-off Types selector doc1-typed, implies existing g1-v in Types and selects exactly baseline 9 (lib,optional,record,scalar,type_descriptor,type_id,type_version,validation,value) plus array,map,composite. All other optional Types siblings excluded; no collection-local1 co-selection. Existing direct normal Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none; dependency selectors g1-v defaults off, existing native x86_64-unknown-linux-gnu edition2021. 12 Types + 46 inherited dependency roles =58 exact source roles. Scope exposes only descriptor-qualified DocDescriptor, DocValue and immutable borrowed DocDescView/DocView (semantic names), distinct from baseline closed Value; Model can select exact doc1-typed dependency and own path operations, cannot activate generic public Value, CV1, persistence, schema DDL or provider. No actual source/build/manifest, no runtime test.

Exact grant uses original RequestGrant/RetainedTicket/ChargedBuffer via Core narrow reexport, not direct Types→Resource. Construct under admitted owner scope/profile and descriptor edition. Check current authority/stop/grant before charged inspection; no semantic verdict on uninspected payload. Backing is native checked fallible measured Vec capacity, each independently retained key/leaf/child record charged; preserve charge through complete output transfer. Owned copy requires fresh admission, not allocating Clone. Atomic local construction and transfer; no public partial DocValue, no recursive destructor or unbounded native stack. Dispose private failed arena/child backing before refund; retain unresolved cleanup custody. Scope has arbitrary logical depth/count within actual granted work/host limits, no hardcoded semantic maxima. Serialization N/A local borrowed typed document: public nested codec, storage and external descriptor registry held.

Carrier: DocDescriptor separate immutable arena of descriptor nodes (each has nullable bool, kind Scalar with existing exact scalar descriptor | Object, declared ordered list of distinct checked Text member keys, each child descriptor index and optional flag | Seq with one homogeneous child descriptor index). Object names exact raw UTF8 bytes, canonical member order ascending byte comparison, no name normalization. Descriptor node IDs internal native indices, all child indices < parent index in admitted complete postorder input, root last and every node reachable, no cycles/dangling references; sharing same descriptor subtree allowed because immutable; validate every node and required scalar role using existing owner. Scope/version identity exact, no global ID/format assignment.

DocValue immutable arena separate from descriptor, root last, flat node array with child indices < parent index and exact descriptor node attachment. Value nodes Null (only if descriptor nullable), Scalar(existing immutable exact G1-V Value variant except Null), Object (ordered unique exact Text member key + child index from declared member, no undeclared field), Sequence (ordered child indices of same declared homogeneous child descriptor). Missing is absence of a declared optional member, not node; required member absent invalid. No sharing of actual value nodes within tree; each nonroot index has exactly one incoming parent occurrence, every node reachable, no dangling/cycle. This is tree value semantics with flat arena; descriptor may reuse child descriptors, value children own independent charged copies. Validate complete spans in postorder, recording parent occurrence counts under checked allocated scratch; descriptor-linked type match, scalar validation, optional/required/null checks, declared membership and child type complete before transfer. Objects sort keys by raw UTF8 with charged stable insertion, reject duplicates; sequence retains exact ordinal, not shape conversion. Use flat charged Vec<Node>, Object and Sequence children in their own charged backing; scalar bytes/numeric buffers retain own existing ticket. Drop traverses flat ownership, no recursive value destructor. No source structure mutation.

Accessors: DocDescView.kind/nullable, member_decl(&CheckedText)→Option<MemberDecl {optional,bool child:DocDescView}> only for Object, and seq_child→DocDescView only for Seq; invalid kind typed refusal, undeclared name None but Model treats unknown descriptor per profile, not observed Missing. DocView.state→Null|Scalar(&Value)|Object|Seq; descriptor() exact DocDescView, member(&CheckedText)→Result<Missing|Present(DocView)> only declared exact member on present Object, Missing only when declared optional absent; seq_len returns exact nonnegative count from measured arena using checked u64 on target and exposes no internal index; seq_index(&BigInt canonical nonnegative) compares exact against length before native conversion, returns Missing when >=length else borrowed Present(DocView). Null data never returned as Missing here, wrong container refuses, required absence constructor invalid. Accessors are checked borrowed non-authorizing views, tied to original carrier lifetime. Model ensures prefix/object authorization before any allowlisted accessor, owns Null/Missing descent semantics, typed Member/Index steps and public result release. Scope proof, not key/name string, grants access. Complete clone_owned(&DocValue,admitted grant) creates new independent payload and arena by charged postorder scan preserving witness/attachment/shape, no uncharged copies. Complete constructor also accepts newly assembled private tree input with explicit matching existing descriptor, so a separately authorized Model replacement stage can use it; this does not itself design patch/update effects or permit a write.

Independent default-off Types selectors types-ref-carrier1→reference only, types-ext-opaque1→extension only, types-time-resolve1→temporal_context only; not combined with DOC1-TYPED or prior flat collection. Independent default-off Types local cell selects g1-v baseline nine roles lib,optional,record,scalar,type_descriptor,type_id,type_version,validation,value plus exact named one leaf. No DOC1-TYPED or collection-local1 selector co-selection, no public Value variant. Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none; inherited 46 roles, Types10=56 exact source roles. Native existing x86_64-unknown-linux-gnu edition2021 lib, no dev/build/proc-macro/external/target additions. Independently admitted immutable local synthetic fixture source/registration via Core/Registry; no live registry or public format. Existing original Resource grant via Core reexport, checked measured fallible backing and charged owned copy; scope/profile/stop/current grant before inspection, final complete local transfer recheck. Keep source unchanged, cleanup before refund, unresolved custody retained. No unsafe or mathematical cap; runtime and actual graph NotRun.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [value.contract.md](value.contract.md) · [array.contract.md](array.contract.md) · [map.contract.md](map.contract.md) · [composite.contract.md](composite.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [137-sdl-d1-path-state-and-bounds.md](../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md) · [reference.contract.md](reference.contract.md) · [extension.contract.md](extension.contract.md) · [temporal_context.contract.md](temporal_context.contract.md).

**REQ-F067FC113CDC73FF5257-R196-01.** Types facade MUST expose the document seam only under explicitly selected doc1-typed, not ordinary Value or unrelated scope.

**TEST-F067FC113CDC73FF5257-R196-01 (NotRun; verifies REQ-F067FC113CDC73FF5257-R196-01).** DTL01 Model consumer in separate admitted doc1 mode obtains borrowed document member view and exact descriptor. Without selector the same public document operation unavailable; ordinary scalar Value remains unchanged. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact DOC1-TYPED design selection. Model must separately qualify path authorization and profile; no public generic nested encoding, persistence or update authority; actual graph/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-F067FC113CDC73FF5257-R223-01.** Expose only the exact existing R160 source role set through the new distinct selector. Shared native structural algorithms reuse existing source; volatile-specific methods require original volatile owner permits which must not be issued by the mode3 cell, and neither the compiled module set nor those methods establish mode3 durable authority. The new mode3-only owner interfaces are scoped structural/proposal roles, not recovered root admission.

**TEST-F067FC113CDC73FF5257-R223-01 (verifies REQ-F067FC113CDC73FF5257-R223-01).** Independent d1c-id1 and original G1-V build/test, exact compiled role audit; real mode3 logical mutation, provider and recovery remain NotRun. Actual integrated evidence is recorded separately.


## Rev228 — private typed history and successive create inventory

**REQ-F067FC113CDC73FF5257-R228-01.** Export compare_retained_durable_key only in selected mode3; no changed volatile role and no new edge, authorization or public visibility.

**TEST-F067FC113CDC73FF5257-R228-01 (NotRun in design; verifies REQ-F067FC113CDC73FF5257-R228-01).** Selected/default-off/G1-V independent compilation and actual cross-call Model history comparator. Actual scoped local evidence separately registered.


## Rev229 — atomic private typed batch and original custody

**REQ-F067FC113CDC73FF5257-R229-01.** Export selected mode3 exact retained/current typed equality helper only; no new dependency or authorization.

**TEST-F067FC113CDC73FF5257-R229-01 (NotRun in design; verifies REQ-F067FC113CDC73FF5257-R229-01).** Check selected, default-off and G1-V profiles; actual Model batch no-op refusal. Actual scoped local evidence separately registered.

## R231 selected narrow retained comparator export

REQ-F067FC113CDC73FF5257-R231-01: The D1C-ID1 feature exports Types-owned `compare_retained_durable_keys` for actual scoped Model retained key ordering only. It is not a public cursor or durable read authority and adds no dependency edge. The existing current-attempt typed key and exact retained/current comparator remain unchanged.

TEST-F067FC113CDC73FF5257-R231-01 (NotRun): The isolated Model links the existing Types dependency and verifies exact historical numeric and lexical ordering under original scope; prior G1-V/off feature profiles compile unchanged.


## R235 actual selected local owner integration

Attach exact approved private Types roots under the corresponding four mutually exclusive default-off selectors; retain the existing baseline nine-source G1-V/D1C graph and public reexports. No private carriers, constructors or semantic authority are reexported. Scoped dead-code allowance denotes candidate roots not reachable through an admitted public caller. Scratch-only fixture evidence does not install a Core grant factory or change the direct dependency graph.

REQ-F067FC113CDC73FF5257-R235-01 / TEST-F067FC113CDC73FF5257-R235-01 — runtime observation remains separate from this contract.


## R236 actual selected owner integration

Expose only separate descriptor-qualified immutable DOC1 DocDescriptor/DocValue and checked borrowed views/complete constructor inputs via explicit doc1-typed. Original Value variants stay closed. Exact borrowed original node identity and complete scalar-slot reconstruction allow Model owner to retain path permission/order/operation semantics without exposing raw arena ordinals, unchecked construction, partial value or persistence. Descriptor-only typed Index and scalar replacement checks operate even behind missing ancestors. Separate model-exact-arithmetic reexports only five typed exact operations delegated to existing Numeric owner kernels; all other capabilities remain excluded. No broad cross-domain math, direct Model→Numeric or public generic document serialization. Actual selected graphs remain distinct and default-off.

REQ-F067FC113CDC73FF5257-R236-01 / TEST-F067FC113CDC73FF5257-R236-01 — runtime observation remains separate from this contract.


## Revision 247 — Scoped historical fixture exports

**REQ-F067FC113CDC73FF5257-R247-01.** Only selected `history-comparison-fixture` exports structural `HistoricalFixtureTypeDescriptor` and `equal_historical_fixture_values`. Do not broaden existing ordinary `DurableTypeDescriptor` binding, Catalog or authorization responsibilities.

**TEST-F067FC113CDC73FF5257-R247-01 (NotRun in design; verifies REQ-F067FC113CDC73FF5257-R247-01).** Verify no exports in ordinary default/D1C selector, selected owner-linked compile, tests and strict Clippy; historical output remains diagnostic only.
