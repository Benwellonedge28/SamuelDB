---
document_id: "SDB-DOC-75472DECA0F1CCC00967"
title: "Rust contract: crates/samueldb-types/src/type_id.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 227
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-types/src/type_id.rs"
contract_level: 4
design_path: "crates/samueldb-types/src/type_id.contract.md"
implementation_path: "crates/samueldb-types/src/type_id.rs"
parent_contract: "docs/implementation/crates/types.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-75472DECA0F1CCC00967-813FFB0E44","REQ-75472DECA0F1CCC00967-6D2BA34116","REQ-75472DECA0F1CCC00967-R148-01","REQ-75472DECA0F1CCC00967-R148-02","REQ-75472DECA0F1CCC00967-R161-01","REQ-75472DECA0F1CCC00967-R227-01"]
test_ids: ["TEST-75472DECA0F1CCC00967-A2E94225D0","TEST-75472DECA0F1CCC00967-9FC8F8A341","TEST-75472DECA0F1CCC00967-FCECD3959D","TEST-75472DECA0F1CCC00967-R148-01","TEST-75472DECA0F1CCC00967-R148-02","TEST-75472DECA0F1CCC00967-R161-01","TEST-75472DECA0F1CCC00967-R227-01"]
referenced_requirement_ids: ["F08","F43","F68","P099"]
prior_document_sha256: "3a894fcbc01be7b4b90cea635cfbc23a5f5e8f0d4316909949b12d90ceaa89b0"
source_revision: "Rev145"
coverage_status: "R161 D1C-ID1 scoped module reconciliation; D4 design disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "783d338fca1bd2d6704dedef4576ef6df0d33e75563f616a5a288935bbf94bb1"
paired_requirement_tests: [{"requirement":"REQ-75472DECA0F1CCC00967-R148-01","test":"TEST-75472DECA0F1CCC00967-R148-01","status":"NotRun"},{"requirement":"REQ-75472DECA0F1CCC00967-R148-02","test":"TEST-75472DECA0F1CCC00967-R148-02","status":"NotRun"},{"requirement":"REQ-75472DECA0F1CCC00967-R161-01","test":"TEST-75472DECA0F1CCC00967-R161-01","status":"NotRun"},{"requirement":"REQ-75472DECA0F1CCC00967-R227-01","test":"TEST-75472DECA0F1CCC00967-R227-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-types/src/type_id.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-types/src/type_id.rs` · **Owner:** [types authority](../../../docs/implementation/crates/types.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F43](../../../docs/implementation/features/F43.md), [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Validated type identity bytes and registered kind/scope yield a stable typed TypeId rather than a display name.

This file operates inside the types boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep equality bound to exact registered identity; version remains a distinct checked datum and must not be inferred from name aliases.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Malformed width or unknown required identity refuses typed interpretation instead of consulting display labels.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Two display names for one identity compare as same ID, while equal names under distinct IDs never alias.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed values, shape and ownership (R081)

Treat stable TypeID bytes as opaque domain identity after registry validation; retain edition and authority context separately. Reject misuse of unrelated ID domains even when raw bytes match. Fixture: renaming a display alias keeps the same TypeID; reassigning the alias to a different TypeID must not bind a previously validated carrier or an existing persisted type reference to the new meaning.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M08-043](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-043), [M11-003](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-003).

Bind type identity to the approved registry namespace and canonical bytes, not display spelling. CV1 extension transport uses the exact registered 16 raw octets; reject truncated IDs and avoid resolving an alias to reinterpret persisted bytes. Fixture identical display names with distinct IDs remain distinct.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

DecodeRegisteredIdentity takes the admitted type identity namespace and exact byte span. Check expected byte width/canonical restriction before registry lookup and preserve type edition separately. Fixture CV1 0A uses exactly 16 bytes of TypeID before its version prefix, and the same 16 bytes supplied as a graph NodeID must not be accepted as semantic type evidence or matched by its display label.

## Paired interface R090 · A03

[Integration rule A03](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a03) · [Counterpart](../../../crates/samueldb-types/src/value.contract.md).

A03 → crates/samueldb-types/src/value.contract.md. ResolveTypedIdentity receives exact registered ID bytes, scope and expected TypeID domain; first validate domain and scope, then bind exact edition through the registry, yielding an eligible identity reference rather than conversion authority. Fixture a same-width ObjectID is not TypeID and a shared display alias does not bind a different registered type.

## Implementation acceptance R097-MODEL-21

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

For admitted CV1 extension identity a complete 16-octet registered ID such as 000102030405060708090A0B0C0D0E0F remains exactly those ID octets before version parsing. A declared 15-byte ID field under qualified enclosing validation, or same bytes in another typed identity namespace, refuses; never pads, consumes unbounded following data or promotes raw bytes to provider evidence. Keep exact opaque identity only where permitted.

## End-to-end schedule R101-N03-1

[Implementation schedule N03](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n03) · [Step 2](../../../crates/samueldb-types/src/extension.contract.md#end-to-end-schedule-r101-n03-2) · [Step 3](../../../crates/samueldb-encoding/src/lib.contract.md#end-to-end-schedule-r101-n03-3). Documentary acceptance only; not executed.

N03 role 1/3 · Parse exact 16-octet registered TypeID T, e.g. 0102030405060708090A0B0C0D0E0F10, at qualified opaque-carrier boundary, retaining version 2 separately. A same-width logical ObjectID is not this type; short registered ID or wrong domain refuses before registry/provider dispatch. ID evidence is not execution permission.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R101-N03 retain exact registered 16-octet T bytes 0102030405060708090A0B0C0D0E0F10 and separate edition 2, compared to independent identity fixture. Same-width ObjectID or declared truncated TypeID must refuse before resolution or provider dispatch. No replacement from display alias or extra byte consumption, and validated identity alone cannot be shown as authorized semantics.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Consume exact scoped type-identity references from the qualified registry/core binding, distinguish registry edition from codec edition, and resolve before types chooses a semantic descriptor. Return only registered typed identity to the caller; malicious payload or display spelling cannot produce a registration, provider, or capability. Encoding owns extraction of bytes from CV1 and types must not add a reverse encoding dependency to resolve IDs. Missing required registration or current scope blocks semantic use.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A scoped, registered canonical TypeID at exact bytes is identity evidence; malformed width, a same-width ObjectID, or display-name match to another type is not. Refuse typed interpretation before semantic provider lookup and release staged identity view without leaking foreign registration details. Retry only with authorized exact typed identity/scope, not a name-based reinterpretation of the original bytes.

## Master clause reconciliation R119 M08-043

[Pinned master clause M08-043](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L341-L341) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m08-043). Reviewed-partial; design only, runtime NotRun.

Treat the exact registered 16-byte CV1 extension TypeID as an identity independent of package spelling and descriptor version. A renamed display alias may still lead to this identity in authorized catalog lookup; it cannot be substituted into persisted wire bytes or consulted when the received TypeID is unknown. At the byte boundary check complete ID field before interpreting edition or payload; a truncated prefix never identifies a likely registered type.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required for immutable narrow typed identity and descriptor binding, not external extension registration. Reject wrong scope/domain, unknown required identity and alias rebinding rather than label-based guessing. Exit when exact registered type/edition remains pinned through scalar/row operations and unavailable identity refuses before effects, under the first-build type boundary in [ r051 first implementation handoff](../../../docs/implementation/349-r051-first-implementation-handoff.md).

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Types may use registry/core/error for scoped ID and admissible version binding; it receives validated identity bytes from callers rather than decoding CV1 itself. Do not add types→encoding, model or catalog as alternate ID authority. Opaque reference/exact identity is not semantic registration; if registry proof or expected domain missing, deny typed meaning without alias speculation or provider activation.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-TYPE-DOMAIN: bind an authorized descriptor for Text in one pinned scope, keeping logical type identity distinct from its codec tag and from another typed ID with equal raw carrier bytes. Independently check that submission of Int key/value under that Text role is not resolved by number-like display alias. Capture exact scoped type/edition and zero candidate transfer on denied/mismatched identity; extension registration remains out of first slice.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-TIM-014 · TypeId](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-014)
- [TYPE-EXT-001 · Registered type identity](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-001)
- [TYPE-EXT-017 · GenericRegisteredIdentifier](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-017)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L53: literal candidate | Review context |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-75472DECA0F1CCC00967-813FFB0E44 | 12 | requirement_group |
| REQ-75472DECA0F1CCC00967-6D2BA34116 | 17 | requirement_group |
| TEST-75472DECA0F1CCC00967-A2E94225D0 | 22 | evidence_group |
| TEST-75472DECA0F1CCC00967-9FC8F8A341 | 61 | evidence_group |
| TEST-75472DECA0F1CCC00967-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume caller-supplied validated registered identity bytes/domain and scope proof; construct bounded immutable logical TypeId; edition and codec tag are separate. Registry owns registration and aliases; core owns scope/incarnation identity.

Controlling and related design paths: [types.md](../../../docs/implementation/crates/types.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [472-r141-universal-data-type-catalog-and-contracts.md](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md) · [M08-composite-and-temporal-types.md](../../../docs/implementation/master-subdesigns/M08-composite-and-temporal-types.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [type_version.contract.md](type_version.contract.md) · [registry.md](../../../docs/implementation/crates/registry.md).

### Normative behaviour and paired verification

**REQ-75472DECA0F1CCC00967-R148-01.** MUST compare exact typed registered identity and admitted namespace/context, not display labels, host addresses or codec tags. Distinct typed identities with same labels or carrier representation cannot alias; malformed representation or unknown required identity refuses typed interpretation.

**TEST-75472DECA0F1CCC00967-R148-01 (NotRun; verifies REQ-75472DECA0F1CCC00967-R148-01).** Register two synthetic logical T IDs with same display string "Number" in admitted fixture; matching ID compares equal across rename where registry permits, different IDs never equal. Compare logical TypeId to identical raw FieldId bytes: no alias.

**REQ-75472DECA0F1CCC00967-R148-02.** MUST keep edition and semantic eligibility separate from identity; an opaque registered carrier may preserve identity without semantic support. No inferred default version, dynamic registration or comparator activation on unknown required identity.

**TEST-75472DECA0F1CCC00967-R148-02 (NotRun; verifies REQ-75472DECA0F1CCC00967-R148-02).** Present valid T identity but omit required version proof and request ordered value interpretation: refuse without registering fallback. Supply known T/v1 for metadata-only operation and unsupported T/v2 semantic request: distinct outcomes; no provider calls.

### Applicability and open decisions

This owns logical identity, not physical D1 descriptor ID widths for other identity kinds, codec tags, catalog name ownership or registry mutation.

**Open before D4:** Exact TypeId representation bound and registry scope/namespace proof must be frozen in source/compat review; no new mapping assigned here.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

The selected G1-V built-in declared codes 1..6 are exact static profile-local choices, not registered arbitrary TypeId bytes or allocation. Static registry context qualifies their edition/operations; it cannot alias them to ObjectID/FieldID even if bytes numerically match. General DecodeRegisteredIdentity and arbitrary registered identity width/namespace policy remain separate capability contracts. A request for unqualified arbitrary registered TypeId in G1-V returns Unsupported before alternate interpretation or display-name fallback. No new global ID mapping or authority.

Controlling design references: [type_descriptor.contract.md](type_descriptor.contract.md) · [type_version.contract.md](type_version.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [object_id.contract.md](../../samueldb-catalog/src/object_id.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Type identity is distinct from Logical ObjectID and file ObjectID. Equal width of profile-local references and cursors does not create a coercion.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [type_encoding.contract.md](../../samueldb-encoding/src/type_encoding.contract.md).

**REQ-75472DECA0F1CCC00967-R161-01.** A type lookup MUST require original selected type namespace and edition descriptor, not an allocation proof or matching bare numeric suffix.

**TEST-75472DECA0F1CCC00967-R161-01 (NotRun; verifies REQ-75472DECA0F1CCC00967-R161-01).** NotRun: Register logical object ending 02 and separately use profile-local type identifier 02. Present allocation record to type lookup; no descriptor/charge emitted and existing registry unchanged.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev227 — exact borrowed durable descriptor and typed record verification

**REQ-75472DECA0F1CCC00967-R227-01.** Reuse existing private six-code inverse dictionary through narrow d1c-id1 decode_d1c_code(u8) for neutral verification. Returned DeclaredType is inert; only exact independently live owner descriptor/operation can establish permission. This adds neither datatype nor new alias or authority.

**TEST-75472DECA0F1CCC00967-R227-01 (NotRun in design; verifies REQ-75472DECA0F1CCC00967-R227-01).** Exercise the same six known codes and key-role mapping, reject 0,7 and invalid; prior G1V and selected D1C compile and tests. Actual scoped local evidence in separate register. No production qualification.
