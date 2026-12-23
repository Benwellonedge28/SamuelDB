---
document_id: "SDB-DOC-AFB4496BE36F7565040C"
title: "Rust contract: crates/samueldb-types/src/type_version.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-types/src/type_version.rs"
contract_level: 4
design_path: "crates/samueldb-types/src/type_version.contract.md"
implementation_path: "crates/samueldb-types/src/type_version.rs"
parent_contract: "docs/implementation/crates/types.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-AFB4496BE36F7565040C-813FFB0E44","REQ-AFB4496BE36F7565040C-6D2BA34116","REQ-AFB4496BE36F7565040C-R148-01","REQ-AFB4496BE36F7565040C-R148-02","REQ-AFB4496BE36F7565040C-R223-01"]
test_ids: ["TEST-AFB4496BE36F7565040C-A2E94225D0","TEST-AFB4496BE36F7565040C-054E306228","TEST-AFB4496BE36F7565040C-462CB555EF","TEST-AFB4496BE36F7565040C-R148-01","TEST-AFB4496BE36F7565040C-R148-02","TEST-AFB4496BE36F7565040C-R223-01"]
referenced_requirement_ids: ["F08","F43","F68","P099"]
prior_document_sha256: "f02dfcd8c2323bd70bff46da57331da8ddf84419f81d309aa8872a521d9e9b06"
source_revision: "Rev145"
coverage_status: "R158 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f95ac6ee4da0749b15c9a983ed3fe0436819bdc64feb43d0350b6e3ed3b06f8a"
paired_requirement_tests: [{"requirement":"REQ-AFB4496BE36F7565040C-R148-01","test":"TEST-AFB4496BE36F7565040C-R148-01","status":"NotRun"},{"requirement":"REQ-AFB4496BE36F7565040C-R148-02","test":"TEST-AFB4496BE36F7565040C-R148-02","status":"NotRun"},{"requirement":"REQ-AFB4496BE36F7565040C-R223-01","test":"TEST-AFB4496BE36F7565040C-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-types/src/type_version.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-types/src/type_version.rs` · **Owner:** [types authority](../../../docs/implementation/crates/types.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F43](../../../docs/implementation/features/F43.md), [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Requested and actually qualified capabilities/encodings → version intersection and effective support

This file operates inside the types boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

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

## Typed values, shape and ownership (R081)

Qualify the requested operation for exact type version and its evidence; numerical equality of versions has meaning only for the same registered type and scope. Older semantic versions are not selected just because their parser accepts a newer payload. Fixture: v1 read and v2 opaque transport qualify separately; a write requiring v2 semantics refuses if only the approved v1 comparator or decoder is present.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M08-044](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-044), [M08-050](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-050), [M11-004](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-004).

Keep exact registered type edition separate from codec revision and capability version; approval for reading v1 does not qualify v2 writes. Check stated predecessor/successor compatibility direction explicitly and never infer parity from version ordering. Fixture v2 opaque forward succeeds where authorized but v1 semantic decoder cannot be reused for v2 based on version proximity.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

QualifyTypeOperation takes exact TypeID, version, operation, format/profile evidence and scope. Compare supported capability for requested direction rather than treating normalized size or version number as proof. Fixture v2 opaque read-through can qualify with no semantic v2 decoder; v1 same-width codec and a shared display alias cannot be substituted for writes or comparison.

## Paired interface R092 · N09

[Integration rule N09](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n09) · [Counterpart](../../../crates/samueldb-encoding/src/compatibility.contract.md).

N09 → crates/samueldb-encoding/src/compatibility.contract.md. QualifyExactTypeDirection returns registered evidence for one TypeID and exact source→destination version/operation/mode after authority check. Inspect, opaque-forward and semantically re-encode are distinct obligations. Fixture qualified opaque retention of v2 says nothing about v1→v2 semantic conversion or use of v2 as a key comparator.

## Implementation acceptance R096-MODEL-25

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

Use a qualified v2 read/opaque-forward evidence record with no v2 semantic write qualification. Exact authorized forward succeeds under scope and retains type/version; request v2 semantic write or use stale v1 comparator fails before any provider invocation, no automatic fallback and no externally recorded mutation. Identical serialization width across editions is deliberately irrelevant.

## End-to-end schedule R100-N08-1

[Implementation schedule N08](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n08) · [Step 2](../../../crates/samueldb-encoding/src/compatibility.contract.md#end-to-end-schedule-r100-n08-2) · [Step 3](../../../crates/samueldb-encoding/src/interchange.contract.md#end-to-end-schedule-r100-n08-3). Documentary acceptance only; not executed.

N08 role 1/3 · Bind exact registered TypeID T, v2 and explicitly approved read-through/opaque-forward direction with immutable scope. v1 semantic read qualification does not establish v2 typed validation or write equivalence. Preserve version and capability evidence without invoking a provider on the denied branch.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R100-N08 independently tabulate requested operation and exact directed type edition evidence: scoped T/v2 opaque-forward qualifies where allowed, T/v2 semantic write does not, and T/v1 read qualification cannot satisfy either unrelated direction. Record actual provider invocation count as zero on denial; implicit edition downgrade, meaning-changing type join or opaque success counted as write validation blocks qualification.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Consume exact TypeID, source/target edition and requested operation from scoped registry authority and explicit directed compatibility evidence. Resolve operation qualification before exposing typed version binding; encoder and model may use that basis without inferring opposite-direction support. Missing exact version/read/forward/write proof refuses corresponding operation; opaque carriage cannot qualify semantic decoding or comparison.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

An exact v2 opaque-forward capability permits only qualified carrier behavior; v1 reads or V2 syntactic acceptance cannot satisfy v2 semantic write/comparator evidence. Refuse required unsupported direction before provider dispatch and drop untransferred candidate without version fallback. Retry with independently approved matching edition/operation, or use explicit opaque route only if caller accepts that class and current policy permits.

## Master clause reconciliation R117 M08-044

[Pinned master clause M08-044](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L342-L342) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m08-044). Reviewed-partial; design only, runtime NotRun.

Bind provider type edition to each semantic operation evidence rather than globally to the provider package version. A newer manifest retaining the same registered type edition may replace compatible inspection support only after exact qualification, and cannot change persisted bytes/equality behind pinned identity. Older typed-read support, newer opaque-forward support and newer semantic-write support remain distinct directed offers.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later registered type evolution/extension compatibility: semantic write, typed read and opaque carrier are distinct exact operation and edition qualifications. Unknown required version or missing directed proof refuses, abandoning any inference from parseability or stable display alias. Exit with independent version/effect/activation evidence in [16 extensions foreign interfaces](../../../docs/implementation/16-extensions-foreign-interfaces.md); generic compatibility is not a first G1-V prerequisite.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Existing registry dependency supplies qualified type edition and compatibility authority; types pins exact directed operation qualification, not an independently mutable codec-version registry. Encoding later validates its own declared bytes/format, with no reverse types→encoding edge. Missing compatible read/write/carrier proof refuses that operation without searching older versions, registering fallback codec or retagging values.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-TYPE-DIRECTION: authorized type T/v3 has qualified opaque carriage with mandatory lineage but source→destination semantic v3→v2 unsupported. Independent directed evidence matrix checks preserving exact T/v3 carrier versus denied typed downgrade before provider call. Retain actual versions, route and callback evidence; having a compatible v2 reader does not qualify v3 writes.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-TIM-015 · TypeVersion](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-015)
- [TYPE-EXT-002 · Type edition reference](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-002)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L1: Rust contract: crates/samueldb-types/src/type_version.rs | Review section |
| Observability | L61: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-AFB4496BE36F7565040C-813FFB0E44 | 12 | requirement_group |
| REQ-AFB4496BE36F7565040C-6D2BA34116 | 17 | requirement_group |
| TEST-AFB4496BE36F7565040C-A2E94225D0 | 22 | evidence_group |
| TEST-AFB4496BE36F7565040C-054E306228 | 61 | evidence_group |
| TEST-AFB4496BE36F7565040C-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume exact registered edition, directed operation capability and required/optional flags plus scoped current proof; return compatible effective admission for that exact operation or typed Unsupported/refusal. Registry supplies authority.

Controlling and related design paths: [types.md](../../../docs/implementation/crates/types.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [472-r141-universal-data-type-catalog-and-contracts.md](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md) · [type_id.contract.md](type_id.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [extension.contract.md](extension.contract.md) · [registry.md](../../../docs/implementation/crates/registry.md).

### Normative behaviour and paired verification

**REQ-AFB4496BE36F7565040C-R148-01.** MUST validate direction of capability before typed interpretation; readable v1 does not entail writable v2, v2 carrier permission does not authorize v2→v1 semantic rewrite. No automatic downgrade or tag reassignment.

**TEST-AFB4496BE36F7565040C-R148-01 (NotRun; verifies REQ-AFB4496BE36F7565040C-R148-01).** Fixture T/v1 read+write allowed, T/v2 has only opaque carriage. Preserve exact T/v2 carrier when admitted; typed write/convert to v1 refuses even though v1 read/write works. Verify callback counts zero for denied branches.

**REQ-AFB4496BE36F7565040C-R148-02.** MUST require current epoch and all mandatory flags/proofs; ignore only explicitly optional unknown extensions where qualified policy permits preservation; unsupported mandatory flag or stale proof yields refusal before side effects.

**TEST-AFB4496BE36F7565040C-R148-02 (NotRun; verifies REQ-AFB4496BE36F7565040C-R148-02).** Pin T/v2 at epoch 4 and submit required unknown capability; refuse before staging. With explicitly qualified optional opaque forwarding, preserve exact flag/value at epoch 4. Change epoch to 5 before transfer: stale proof refuses, no relabel.

### Applicability and open decisions

Version selection does not establish codec compatibility or mutate catalog/registry, and does not activate G1-V optional type domains; encoding owns physical version.

**Open before D4:** Directed compatibility matrix, required/optional flag grammar, version representation and tested adapters remain open.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

For selected G1-V built-in scalar roles require the single exact reviewed static profile/context edition from registry admission and descriptor binding. Do not intersect arbitrary versions at runtime or choose fallback edition; different/unqualified edition/capability/operation refuses explicitly. A current owner-qualified descriptor serves only its named operation and cut, not equal shape of future descriptor. No new global version number assigned; G1-V logical code table and admitted CV1 codec remain independently identified. General directed compatibility/opaque-carrier behavior remains separately gated.

Controlling design references: [type_descriptor.contract.md](type_descriptor.contract.md) · [type_id.contract.md](type_id.contract.md) · [registry.contract.md](../../samueldb-registry/src/registry.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-AFB4496BE36F7565040C-R223-01.** Bind G1-V version only under exact volatile edition; durable type descriptor carries separate registry StaticEdition::D1cId1; no alias or reuse of volatile effective evidence.

**TEST-AFB4496BE36F7565040C-R223-01 (verifies REQ-AFB4496BE36F7565040C-R223-01).** Both independently selected compile/tests; no provider qualification claimed. Actual integrated evidence is recorded separately.
