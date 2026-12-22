---
document_id: "SDB-DOC-79A2CE89F50803313076"
title: "Rust contract: crates/samueldb-types/src/map.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 148
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-types/src/map.rs"
contract_level: 4
design_path: "crates/samueldb-types/src/map.contract.md"
implementation_path: "crates/samueldb-types/src/map.rs"
parent_contract: "docs/implementation/crates/types.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-79A2CE89F50803313076-813FFB0E44","REQ-79A2CE89F50803313076-6D2BA34116","REQ-79A2CE89F50803313076-R148-01","REQ-79A2CE89F50803313076-R148-02"]
test_ids: ["TEST-79A2CE89F50803313076-A2E94225D0","TEST-79A2CE89F50803313076-1559B87472","TEST-79A2CE89F50803313076-988B5DEC8E","TEST-79A2CE89F50803313076-R148-01","TEST-79A2CE89F50803313076-R148-02"]
referenced_requirement_ids: ["F08","F43","F68","P099"]
prior_document_sha256: "c6a8e64473f463bcbe15c0e6ff0f9d7b244bdcecc1e7be1e9326087115c1e57a"
source_revision: "Rev145"
coverage_status: "R148 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7abd6cf9331569df26b23afda2e5a9d597c17063cec3bc659736a219387664a0"
paired_requirement_tests: [{"requirement":"REQ-79A2CE89F50803313076-R148-01","test":"TEST-79A2CE89F50803313076-R148-01","status":"NotRun"},{"requirement":"REQ-79A2CE89F50803313076-R148-02","test":"TEST-79A2CE89F50803313076-R148-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-types/src/map.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-types/src/map.rs` · **Owner:** [types authority](../../../docs/implementation/crates/types.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F43](../../../docs/implementation/features/F43.md), [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized key and value descriptors plus bounded entries yield a map with qualified key identity and unique membership.

This file operates inside the types boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Apply declared key equality and reject duplicates before admission; canonical text-map byte sorting remains the codec owner’s concern.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown comparator, duplicate typed key or invalid key/value type cannot resolve by last-writer-wins.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Two distinct insert orders preserve the same unique map, but duplicate key a with different values rejects rather than selects one.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed values, shape and ownership (R081)

Enforce uniqueness using the admitted typed key equality; the CV1 text-map specialization separately sorts by raw UTF-8 bytes, not framed byte order. An equality context and its identity are pinned across lookup and insertion. Fixture: CV1 keys “aa” and “z” encode in that order although the tag-length prefixes sort “z” first; typed map under an unavailable comparator cannot be admitted as a semantic map, even if its keys can be parsed as opaque data.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M08-019](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-019), [M08-020](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-020).

Map keys and set members must have qualified exact equality and unambiguous canonical identities. Maps pair each admitted key with one value; sets have no semantic presentation order and must reject duplicate members, not silently merge them. Inputs [A,A] cannot become a valid strict set by dropping a member. Do not reuse CV1 text-key-map tags to assign a new set format.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BuildTypedMap takes exact key descriptor/equality version and ordered supplied pairs; validate shape, check duplicates using admitted identity, then stage immutable mapping with custody-bound memory. Distinguish strict canonical decode from constructor order normalization under the selected codec. Fixture [z,aa] construction may canonicalize to aa,z for CV1 text-map; reversed already-encoded keys or duplicates refuse strict decode rather than repair.

## Paired interface R091 · G11

[Integration rule G11](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g11) · [Counterpart](../../../crates/samueldb-model/src/document/mod.contract.md).

G11 → crates/samueldb-model/src/document/mod.contract.md. BuildExactMemberMap(profile,keyDomain,typedEntries,grant) checks type and unique canonical key identity before providing immutable object-shaped value. Keep Text member bytes distinct from numeric/index identity; strict encoded duplicate must refuse rather than last-writer-wins. Fixture member name "0" remains a text key even when its display resembles index zero.

## Implementation acceptance R096-MODEL-24

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

In qualified Text-key codec, keys ASCII 'b' and 'aa' order ['aa','b'] by raw bytes, and composed é versus decomposed e plus acute remain distinct canonical Text identities. Repeated identical 'b' in strict encoded map refuses before ownership, not last-writer-wins. A typed-key map with unqualified comparator cannot be validated under this codec by fallback.

## End-to-end schedule R098-N04-1

[Implementation schedule N04](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n04) · [Step 2](../../../crates/samueldb-model/src/document/path.contract.md#end-to-end-schedule-r098-n04-2) · [Step 3](../../../crates/samueldb-model/src/document/update.contract.md#end-to-end-schedule-r098-n04-3). Documentary acceptance only; not executed.

N04 role 1/3 · Validate and freeze document base docK@7 with members "0":Array[A,B,C] and "x":Null under a qualified exact text-key object profile. Preserve "0" as exact Text key distinct from index 0; duplicate "x" is invalid even if both payloads Null. Return one immutable typed input; do not stage any patch on invalid map or publish part of validation.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R098-N04 independently verify docK@7 immutable members include exact Text key "0" and explicit Null at "x". Bring duplicate "x" or attempt Index(0) as object-member identity: no complete admitted map/patch basis; duplicate canonical input is not normalized by keeping one copy. Record stages/retained value counts, and treat any partial map accessible through caller path as a blocker.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Bind qualified key identity/equality and value domains before accepting ordered entries. Validate exact members and duplicate policy under budget before transferring one immutable map to model or codec caller; CV1 raw UTF-8 key ordering remains codec authority, not ambient map comparator. Missing equality qualification or noncanonical strict encoded input blocks semantic map handoff; no automatic normalization of received stored frames.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Unique typed keys under admitted equality form a checked map; duplicate canonical keys fail strict admission, and unavailable comparison context cannot be addressed by switching to raw bytes or last-writer-wins. Drop all untransferred entries/charges; retry with the exact required descriptor/equality and valid keys, using any separately qualified constructor normalization explicitly rather than repairing committed encoding silently.

## Master clause reconciliation R117 M08-020

[Pinned master clause M08-020](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L310-L310) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m08-020). Reviewed-partial; design only, runtime NotRun.

For a separately qualified Set, require that canonical member identity agree with its registered equality before deriving a sorted strict representation; if typed equality coalesces alternate representations, use only the domain's admitted canonical member form. Example two distinct UTF-8 spellings equal under a locale comparator cannot both be admitted to a canonical Set under that equality without a registered canonical identity rule. No generic CV1 set tag or duplicate-dropping strict decode is inferred.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-D1 object/member mapping and separately qualified general typed maps: exact Text keys, member identity and duplicate handling cannot be inferred from first scalar-only CV1 acceptance. Denied member, unsupported key comparator or invalid duplicate refuses without auto-normalization or Null substitution. Exit with exact UTF-8-key and Missing/Null/duplicate controls under [136 sdl d1 document and hierarchy profile](../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) and [137 sdl d1 path state and bounds](../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md).

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Types owns typed key equality and complete map validation using qualified registry/numeric context, not canonical framing or storage address. Encoding consumes the typed value and independently enforces raw UTF-8 CV1 map ordering where admitted; types cannot require encoding dependency for constructing an unordered map. An unqualified equality proof or duplicate stops typed construction, without implicit encoding normalization or index consultation.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-CV1-TEXTKEY: under separately qualified wider canonical CV1 Text map, keys "aaa" and "b" order by raw UTF-8 as aaa then b; not by the one-byte length prefix. Independent byte ordering oracle with exact typed false/true projections expects two entries. Reversed wire order or repeated canonical key must refuse strict receive with no owned map; G1-V scalar-only profile cannot dispatch the wider codec.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-STR-005 · TypedMap](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-005)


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
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-79A2CE89F50803313076-813FFB0E44 | 12 | requirement_group |
| REQ-79A2CE89F50803313076-6D2BA34116 | 17 | requirement_group |
| TEST-79A2CE89F50803313076-A2E94225D0 | 22 | evidence_group |
| TEST-79A2CE89F50803313076-1559B87472 | 61 | evidence_group |
| TEST-79A2CE89F50803313076-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume qualified key/value descriptors, exact equality evidence, complete bounded entries and scoped grant; produce unique logical membership. Types owns equality validation; encoding owns CV1 raw Text ordering and independent physical validation.

Controlling and related design paths: [types.md](../../../docs/implementation/crates/types.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [M08-composite-and-temporal-types.md](../../../docs/implementation/master-subdesigns/M08-composite-and-temporal-types.md) · [472-r141-universal-data-type-catalog-and-contracts.md](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [validation.contract.md](validation.contract.md) · [encoding.md](../../../docs/implementation/crates/encoding.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

### Normative behaviour and paired verification

**REQ-79A2CE89F50803313076-R148-01.** MUST reject duplicate keys according to qualified exact key-domain equality regardless of entry order or mapping values; unknown comparator/equality refuses rather than using host hash/display or last-write-wins.

**TEST-79A2CE89F50803313076-R148-01 (NotRun; verifies REQ-79A2CE89F50803313076-R148-01).** Under separately qualified Integer-key map, entries [(2,Text(a)),(-1,Text(b))] and reversed order have same membership; duplicate Integer(2) with Text(c) refuses entire input, unique prior map unchanged.

**REQ-79A2CE89F50803313076-R148-02.** MUST keep unordered membership distinct from canonical byte representation and query ordering. Where wider CV1 Text map is qualified, encoder uses raw UTF-8 ordering; type validation must not depend on encoding or silently normalize text.

**TEST-79A2CE89F50803313076-R148-02 (NotRun; verifies REQ-79A2CE89F50803313076-R148-02).** Under wider Text key map, exact UTF-8 keys C3 A9 and 65 CC 81 remain distinct; independently verify raw byte order 65 CC 81 then C3 A9, and no normalized collision. Reversed strict wire input refuses at encoding boundary; no type-side wire correction.

### Applicability and open decisions

General maps are not G1-V scalar/typed row support; no ordered range, index, physical map tag or persistent operation in types.

**Open before D4:** Qualified equality/hash algorithm for each admitted key domain and wider CV1 canonical map encoding remain gated; measure construction under actual grants.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.
