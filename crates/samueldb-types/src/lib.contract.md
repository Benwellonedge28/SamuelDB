---
document_id: "SDB-DOC-F067FC113CDC73FF5257"
title: "Rust contract: crates/samueldb-types/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 160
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
requirement_ids: ["REQ-F067FC113CDC73FF5257-813FFB0E44","REQ-F067FC113CDC73FF5257-6D2BA34116","REQ-F067FC113CDC73FF5257-R148-01","REQ-F067FC113CDC73FF5257-R148-02"]
test_ids: ["TEST-F067FC113CDC73FF5257-A2E94225D0","TEST-F067FC113CDC73FF5257-9FC8F8A341","TEST-F067FC113CDC73FF5257-462CB555EF","TEST-F067FC113CDC73FF5257-R148-01","TEST-F067FC113CDC73FF5257-R148-02"]
referenced_requirement_ids: ["F08","F43","F68","P099"]
prior_document_sha256: "25fad913d9c90c5ccf1df01a989bef9bb300ce3560e875c57fc2c6de10393ecf"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "36fd181535ab78f71eb342baf3aa1f38c6b5da2063bf461b63857bca342e425a"
paired_requirement_tests: [{"requirement":"REQ-F067FC113CDC73FF5257-R148-01","test":"TEST-F067FC113CDC73FF5257-R148-01","status":"NotRun"},{"requirement":"REQ-F067FC113CDC73FF5257-R148-02","test":"TEST-F067FC113CDC73FF5257-R148-02","status":"NotRun"}]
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
