---
document_id: "SDB-DOC-F8B9A899A0D1EEE428B5"
title: "Rust contract: crates/samueldb-encoding/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 15
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-encoding/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-encoding/src/lib.contract.md"
implementation_path: "crates/samueldb-encoding/src/lib.rs"
parent_contract: "docs/implementation/crates/encoding.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F8B9A899A0D1EEE428B5-813FFB0E44","REQ-F8B9A899A0D1EEE428B5-6D2BA34116","REQ-F8B9A899A0D1EEE428B5-R148-01","REQ-F8B9A899A0D1EEE428B5-R148-02","REQ-F8B9A899A0D1EEE428B5-R157-01","REQ-F8B9A899A0D1EEE428B5-R158-01","REQ-F8B9A899A0D1EEE428B5-R162-01","REQ-F8B9A899A0D1EEE428B5-R196-01","REQ-F8B9A899A0D1EEE428B5-R196-02","REQ-F8B9A899A0D1EEE428B5-R196-03","REQ-F8B9A899A0D1EEE428B5-R197-01","REQ-F8B9A899A0D1EEE428B5-R222-01","REQ-F8B9A899A0D1EEE428B5-R223-ENC-01","REQ-F8B9A899A0D1EEE428B5-R224-01","REQ-F8B9A899A0D1EEE428B5-R226-01","REQ-F8B9A899A0D1EEE428B5-R227-01","REQ-F8B9A899A0D1EEE428B5-R228-01","REQ-F8B9A899A0D1EEE428B5-R229-01","REQ-F8B9A899A0D1EEE428B5-R235-01"]
test_ids: ["TEST-F8B9A899A0D1EEE428B5-A2E94225D0","TEST-F8B9A899A0D1EEE428B5-E3641F06A0","TEST-F8B9A899A0D1EEE428B5-765BC025D7","TEST-F8B9A899A0D1EEE428B5-R148-01","TEST-F8B9A899A0D1EEE428B5-R148-02","TEST-F8B9A899A0D1EEE428B5-R157-01","TEST-F8B9A899A0D1EEE428B5-R158-01","TEST-F8B9A899A0D1EEE428B5-R162-01","TEST-F8B9A899A0D1EEE428B5-R196-01","TEST-F8B9A899A0D1EEE428B5-R196-02","TEST-F8B9A899A0D1EEE428B5-R196-03","TEST-F8B9A899A0D1EEE428B5-R197-01","TEST-F8B9A899A0D1EEE428B5-R222-01","TEST-F8B9A899A0D1EEE428B5-R223-ENC-01","TEST-F8B9A899A0D1EEE428B5-R224-01","TEST-F8B9A899A0D1EEE428B5-R226-01","TEST-F8B9A899A0D1EEE428B5-R227-01","TEST-F8B9A899A0D1EEE428B5-R228-01","TEST-F8B9A899A0D1EEE428B5-R229-01","TEST-F8B9A899A0D1EEE428B5-R235-01"]
referenced_requirement_ids: ["F08","F09","F61","F64"]
prior_document_sha256: "683e49a1c6810daedbd338420ec06f94724c7ec30a2f7a52e7c5bb5aa11c9d23"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b96b46eb5cd6d11c67f405f48e544fa97e872a87f9998d8ef6999b4b45d32d81"
paired_requirement_tests: [{"requirement":"REQ-F8B9A899A0D1EEE428B5-R148-01","test":"TEST-F8B9A899A0D1EEE428B5-R148-01","status":"NotRun"},{"requirement":"REQ-F8B9A899A0D1EEE428B5-R148-02","test":"TEST-F8B9A899A0D1EEE428B5-R148-02","status":"NotRun"},{"requirement":"REQ-F8B9A899A0D1EEE428B5-R157-01","test":"TEST-F8B9A899A0D1EEE428B5-R157-01","status":"NotRun"},{"requirement":"REQ-F8B9A899A0D1EEE428B5-R158-01","test":"TEST-F8B9A899A0D1EEE428B5-R158-01","status":"NotRun"},{"requirement":"REQ-F8B9A899A0D1EEE428B5-R162-01","test":"TEST-F8B9A899A0D1EEE428B5-R162-01","status":"NotRun"},{"requirement":"REQ-F8B9A899A0D1EEE428B5-R196-01","test":"TEST-F8B9A899A0D1EEE428B5-R196-01","status":"NotRun"},{"requirement":"REQ-F8B9A899A0D1EEE428B5-R196-02","test":"TEST-F8B9A899A0D1EEE428B5-R196-02","status":"NotRun"},{"requirement":"REQ-F8B9A899A0D1EEE428B5-R196-03","test":"TEST-F8B9A899A0D1EEE428B5-R196-03","status":"NotRun"},{"requirement":"REQ-F8B9A899A0D1EEE428B5-R197-01","test":"TEST-F8B9A899A0D1EEE428B5-R197-01","status":"NotRun"},{"requirement":"REQ-F8B9A899A0D1EEE428B5-R222-01","test":"TEST-F8B9A899A0D1EEE428B5-R222-01","status":"NotRun"},{"requirement":"REQ-F8B9A899A0D1EEE428B5-R223-ENC-01","test":"TEST-F8B9A899A0D1EEE428B5-R223-ENC-01","status":"NotRun"},{"requirement":"REQ-F8B9A899A0D1EEE428B5-R224-01","test":"TEST-F8B9A899A0D1EEE428B5-R224-01","status":"NotRun"},{"requirement":"REQ-F8B9A899A0D1EEE428B5-R226-01","test":"TEST-F8B9A899A0D1EEE428B5-R226-01","status":"NotRun"},{"requirement":"REQ-F8B9A899A0D1EEE428B5-R227-01","test":"TEST-F8B9A899A0D1EEE428B5-R227-01","status":"NotRun"},{"requirement":"REQ-F8B9A899A0D1EEE428B5-R228-01","test":"TEST-F8B9A899A0D1EEE428B5-R228-01","status":"NotRun"},{"requirement":"REQ-F8B9A899A0D1EEE428B5-R229-01","test":"TEST-F8B9A899A0D1EEE428B5-R229-01","status":"NotRun"},{"requirement":"REQ-F8B9A899A0D1EEE428B5-R235-01","test":"TEST-F8B9A899A0D1EEE428B5-R235-01","status":"NotRun"}]
r196_review: {"disposition":"D4 candidate scoped private exact field mapping; owner approval pending","remaining_gate":"Owner approval precise local mapping design; actual graph/runtime NotRun."}
r197_review: {"disposition":"Scoped positive P1R1-FRAME0 structural design candidate; approval pending, actual provider/runtime NotRun","remaining_gate":"P1R1-FRAME0 positive private structural framing and AAD/nonce scope candidate pending exact owner approval. Actual Security-owned ChaCha20-Poly1305 provider full P-SAFE closure, authenticated payload/seal/write qualification, live key/randomness/freshness and full P1R1 activation remain held and NotRun; no positive authenticated result claimed."}
---

# Rust contract: crates/samueldb-encoding/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-encoding/src/lib.rs` · **Owner:** [encoding authority](../../../docs/implementation/crates/encoding.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F09](../../../docs/implementation/features/F09.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the encoding boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for encoding; bind declared sibling modules (canonical, checksum, compatibility, composite_encoding, decoder, encoder, format_version, interchange, numeric_encoding, type_encoding and other declared peers), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Canonical codec admission and publication (R081)

Keep named admitted codec entry points separate from wider candidate codec helpers. Higher envelopes select a provider from explicit negotiated profile rather than ambient tag availability. Do not expose a general-purpose permissive decoder via a default alias. Fixture: default G1-V scalar entry rejects arbitrary CV1 map; qualified wider codec can independently accept canonical map while the existing G1-V descriptor-bound row path still validates exact field slots.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OpenCodecBoundary takes requested admitted codec role and operation context, exposing separate immutable encode/decode, frame verification or opaque-carrier routes. Bootstrapping the façade does not activate optional providers; raw CRC or prefix-validation helpers do not mint trusted storage proof or a semantic typed value. Fixture a valid F1 CRC with corrupt type evidence may pass structural checking and still must refuse typed decode.

## Paired interface R093 · N01

[Integration rule N01](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#n01) · [Counterpart](../../../crates/samueldb-types/src/lib.contract.md).

N01 ← crates/samueldb-types/src/lib.contract.md. SelectCodecPort takes named supported route and admitted typed/opaque input kind, then exposes only that route's canonical validation or forwarding capability. No import-time route activation and no opaque-to-semantic fallback on unsupported decoder. Fixture the same registered opaque carrier can enter the approved forwarding route; ordered key construction or semantic decoder invocation refuses absent independent qualification.

## Implementation acceptance R097-MODEL-25

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under admitted CV1 scalar façade, whole frame 03 02 01 2A succeeds as Integer 42 and transfers its validated owned value. The separate encoding façade must not turn a generic CV1 map into an accepted G1-V scalar, nor infer typed trust from a valid F1 CRC. Negative routes invoke no unsupported decoder and cannot leak a partially materialized value.

## End-to-end schedule R101-N03-3

[Implementation schedule N03](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n03) · [Step 1](../../../crates/samueldb-types/src/type_id.contract.md#end-to-end-schedule-r101-n03-1) · [Step 2](../../../crates/samueldb-types/src/extension.contract.md#end-to-end-schedule-r101-n03-2). Documentary acceptance only; not executed.

N03 role 3/3 · Open only the approved opaque-carrier role and return exact typed bytes [A5,00] plus required identity/edition scope metadata. A caller selecting semantic decode/order instead receives Unsupported/Denied with no runtime call, even though bytes parse structurally. Partial envelope or incompatible mandatory provenance cannot be reported as exact transport success.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R101-N03 verify exact opaque role preserves T/v2 and bytes A5 00 under scope, while requesting semantic decode/order under same access produces unsupported/denied and zero semantic provider calls. Only approved carrier route transfers retained bytes. Wrong-role fallback, claiming the carrier as validated semantic Value, or success after incomplete envelope is a build signoff blocker.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build façade after bounded value/framing and exact role qualification are wired to the declared type/numeric/platform/resource seams. Expose admitted codec route and typed or opaque caller outputs separately; façade import must not initialize storage, providers or newly enable optional codecs. Scope, requested role or capability missing means no dispatcher fallback, and CRC helper success cannot expose trusted decoded values.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Exact value decode, structural frame verification and approved opaque carriage expose different guarantees. Missing admitted role refuses before backend callbacks and does not try another decoder; CRC success cannot upgrade malformed scoped typed data into Value. No complete output transfer on failure; retry with correct eligible route and whole authorized envelope, not an unsupported façade alias or retained prefix.

## Master clause reconciliation R120 M09-068

[Pinned master clause M09-068](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L451-L451) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-068). Reviewed-partial; design only, runtime NotRun.

Different model adapters can carry the same admitted scalar and qualified row forms through the shared canonical codec without model-specific meanings for existing CV1 tags. Select codec role and authorized descriptor before decoding; logical model metadata outside CV1 remains caller-owned. A map, graph or scientific façade cannot expand the first scalar/descriptor-row harness by importing generic codec helpers; unsupported representation needs distinct qualification.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required only for exact CV1 scalar and descriptor-bound row harness: choose explicit qualified dispatch and transfer exact complete value. Unsupported wider codec, opaque carrier or F1/protected routes remain independently gated; refuse instead of invoking a permissive decoder. Exit once exact golden vectors, framing/EOF refusal and narrow façade evidence qualify under [87 g1v resources errors and cv1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

The codec façade composes types/numeric/resource/platform/error interfaces, not storage or model lifecycle. Strict scalar decoding returns typed/owned evidence to caller, while F1 checks and opaque output are different role contracts; outer authority decides use in provider or persistence. Without admitted protected/auth context or mandatory capability, structural bytes never become trusted store output or implicitly activate another backend.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-CODEC-PORTS: under first G1-V scalar route frame 02 00 is typed true; frame 09 00 is a wider CV1 empty map structure and cannot enter that scalar role. Independent mode-by-role dispatch table, observed zero unqualified decoder calls and captured typed refusal required. Importing the framing façade and matching a CRC never establish permission to run protected or wider decode.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-012

**Public decoder typed scope.**

- **Input and exact expected result:** Public candidate encoder/decoder receives Integer 2^128 alongside enclosing unsupported extension shape with same numerical payload bytes. Eligible plain typed scalar yields canonical exact Integer; unknown semantic extension cannot inherit primitive interpretation from plausible raw content.
- **Scope, failure and reviewer evidence:** Independent scope/feature and typed-value fixture plus consumed extents, no alternate decode fallback. G1-V row/scalar harness does not thereby admit arbitrary CV1 extensions, maps or dynamic plugin semantics.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L65: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L1: Rust contract: crates/samueldb-encoding/src/lib.rs | Review section |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F8B9A899A0D1EEE428B5-813FFB0E44 | 12 | requirement_group |
| REQ-F8B9A899A0D1EEE428B5-6D2BA34116 | 17 | requirement_group |
| TEST-F8B9A899A0D1EEE428B5-A2E94225D0 | 22 | evidence_group |
| TEST-F8B9A899A0D1EEE428B5-E3641F06A0 | 55 | evidence_group |
| TEST-F8B9A899A0D1EEE428B5-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Narrow crate façade exposes owned CvFrame/PhysicalFrame/FormatVersion and admitted Encoder/Decoder role semantics; exact Rust symbol/visibility reviewed when implementing. No runtime activation upon import.

Controlling and related design paths: [encoding.md](../../../docs/implementation/crates/encoding.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [decoder.contract.md](decoder.contract.md) · [checksum.contract.md](checksum.contract.md).

### Normative behaviour and paired verification

**REQ-F8B9A899A0D1EEE428B5-R148-01.** MUST expose separate admitted role paths for typed CV1, structural F1 and authorized opaque carriage; default scalar G1-V plus descriptor-bound row must not dispatch arbitrary map/extension, F1 or fallback codec. Private helpers cannot create qualified provider/receipt or expose prefix typed output.

**TEST-F8B9A899A0D1EEE428B5-R148-01 (NotRun; verifies REQ-F8B9A899A0D1EEE428B5-R148-01).** Minimal G1-V fixture calls scalar Text(ab), bound two-field [true,null] row, then canonical map through scalar entry. First two pass when descriptor/profile valid, third Unsupported with zero default wider codec calls. F1 CRC helper if separately qualified returns structural proof only; cannot cast it into typed value.

**REQ-F8B9A899A0D1EEE428B5-R148-02.** MUST enforce candidate direct-edge ceiling types/numeric/resource/platform/error with exact reviewed target/build/dev selectors and zero hidden storage/security/schema/catalog/transaction/protocol/migration dependency. Safe Rust qualification and role validation independent of compilation.

**TEST-F8B9A899A0D1EEE428B5-R148-02 (NotRun; verifies REQ-F8B9A899A0D1EEE428B5-R148-02).** Compile planned façade imports against reviewed minimum target after actual source exists; attempt unauthorized direct catalog lookup and broad private helper re-export, assert no admitted API/edge. Import façade without calling operations: no filesystem/provider initialization or expanded feature activation.

### Applicability and open decisions

No actual runtime/workspace exists in pinned repo; default exposure not a feature gate. Ownership of authorization, type semantics, storage payload/publication stays separate.

**Open before D4:** Exact exported Rust APIs, dependency activation records and link/build/runtime verification remain pending; no added optional feature names.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 157 — G1-V semantic reconciliation

### Rev157 first-profile module admission register

For the explicit first G1-V library cell, the eligible planned source module set (relative to this crate src directory, with .rs suffix) is: `canonical.rs`, `compatibility.rs`, `composite_encoding.rs`, `decoder.rs`, `encoder.rs`, `format_version.rs`, `lib.rs`, `numeric_encoding.rs`, `type_encoding.rs`, `validation.rs`. Exclude from this cell: `checksum.rs`, `interchange.rs`. CV1 exact scalar and descriptor-bound row sequence only: restrict composite_encoding to bound row; no untyped generic map/sequence, F1 checksum/frame, interchange or protected encoding. This is an owner-constrained proposed module admission set, not an observed module import graph or an instruction to implement an entire shared module. Restrict each included shared module to the stated first-profile branch; expose only the qualified re-exports and keep internal helpers private. Explicitly cfg-exclude other files and non-G1-V code paths from this cell. If an included module requires an excluded module, an unreviewed import or an absent helper, stop before changing the graph and reconcile the owning port; do not remove a required fixture or add a default feature to make the build pass. The actual Rust module/import/target graph, cfgs, compilation and behavioral acceptance remain NotRun.

G1-V narrow encoding-owner entry roles for the existing selected edge: export G1vTypedEncoder and G1vTypedDecoder from this root (design names). The signatures accept only canonical Types-owned scalar Value plus admitted scalar/key role and exact owner type descriptor, or a complete Types-owned Record plus pinned immutable record descriptor for row role. Encode yields full bounded owned CV1 bytes and exact transferred output accounting; decode consumes an exact authorized bounded byte extent and either yields the corresponding canonical owned scalar/record and complete extent evidence or shared G1vError. All operations consume or borrow precisely their own resource-owner reservation, use the existing encoder/decoder/canonical/numeric/composite logic, and validate exact role and descriptor before typed output. No partial result, invented schema or general sequence/map; descriptors are types-owned immutable shape passed from catalog/model, rather than an encoding dependency on schema/catalog. Key identity order remains typed model comparator. Storage-api may narrowly re-export these exact owner entry roles via its existing direct edge, not define another codec. Native error/representation and grant rules in Rev156/157 apply.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [encoding.md](../../../docs/implementation/crates/encoding.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [canonical.contract.md](canonical.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [composite_encoding.contract.md](composite_encoding.contract.md) · [decoder.contract.md](decoder.contract.md) · [encoder.contract.md](encoder.contract.md) · [format_version.contract.md](format_version.contract.md) · [numeric_encoding.contract.md](numeric_encoding.contract.md) · [type_encoding.contract.md](type_encoding.contract.md) · [validation.contract.md](validation.contract.md) · [record.contract.md](../../samueldb-types/src/record.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md).

**REQ-F8B9A899A0D1EEE428B5-R157-01.** The admitted encoding facade MUST expose only the same encoding-owner scalar/key and descriptor-bound complete row entry roles through the approved storage-api dependency, with canonical Types-owned data and no alternate codec authority.

**TEST-F8B9A899A0D1EEE428B5-R157-01 (NotRun; verifies REQ-F8B9A899A0D1EEE428B5-R157-01).** NotRun: In the exact-only G1-V adapter through the named re-export, pass Integer key -1 and an admitted full row with nullable field explicitly Null; compare complete canonical bytes to the direct encoding-role independent oracle, then malformed partial row and unsupported arbitrary sequence both refuse without publishing a typed value. Verify no model/transaction direct encoding dependency or storage-owned conversion.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

The older R148-01 scalar-map negative expected Unsupported only when asking for a required unqualified wider map operation. Admitted scalar input with tag 09 is InvalidValue after authorized charged tag observation, decoder R157 controls. No map dispatch, private validator export, provider initialization, or typed output. Public facade role selection distinguishes capability negotiation from frame validity.

Controlling design references: [decoder.contract.md](decoder.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [composite_encoding.contract.md](composite_encoding.contract.md).

**REQ-F8B9A899A0D1EEE428B5-R158-01.** Encoding facade MUST distinguish unsupported requested role from invalid tag in admitted role without dispatching another codec.

**TEST-F8B9A899A0D1EEE428B5-R158-01 (NotRun; verifies REQ-F8B9A899A0D1EEE428B5-R158-01).** NotRun — Call approved scalar decoder with tag 09 then separately ask generic-map role. First InvalidValue/tag-only, second Unsupported/no reads. Both record zero wider decoder invocations.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `canonical.rs`, `checksum.rs`, `compatibility.rs`, `composite_encoding.rs`, `decoder.rs`, `encoder.rs`, `format_version.rs`, `lib.rs`, `numeric_encoding.rs`, `type_encoding.rs`, `validation.rs`. Exclude from this cell: `interchange.rs`. Role: Canonical value frame and descriptor/request codecs, mode3 explicit format/framing/CRC/SHA structural checks and shared roles; no general interchange or protected crypto. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [canonical.contract.md](canonical.contract.md) · [checksum.contract.md](checksum.contract.md) · [compatibility.contract.md](compatibility.contract.md) · [composite_encoding.contract.md](composite_encoding.contract.md) · [decoder.contract.md](decoder.contract.md) · [encoder.contract.md](encoder.contract.md) · [format_version.contract.md](format_version.contract.md) · [numeric_encoding.contract.md](numeric_encoding.contract.md) · [type_encoding.contract.md](type_encoding.contract.md) · [validation.contract.md](validation.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Under separate archive-id1 feature retain exact 11 selected encoding modules; add no interchange/public AP1/parser root. Expose encoding-owner checked streaming StructuralDigest role and bounded primitive validator for reviewed fixed B1/H1 domains; names are candidate semantic labels, not a second crypto implementation. Digest purpose is a closed role selection for b1-member, b1-bundle, b1-catalog, b1-rows, b1-outcomes, b1-id1-allocation, b1-id1-state, h1-base-active, h1-extent and existing wal-object. Core and ordinary data callers cannot claim archive admission from exposed role; exact scope and bounded grants are supplied. Backup chooses exact preimage and member cardinality from its own contract; storage-api forwards only original owner identities and checked methods, no arbitrary string domain, no broad crate re-export, no partial digest or durable publication from encoding.

Controlling design references: [checksum.contract.md](checksum.contract.md) · [lib.contract.md](../../samueldb-storage-api/src/lib.contract.md) · [archive.contract.md](../../samueldb-backup/src/archive.contract.md) · [77-d1c-b1-archive-byte-format.md](../../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [78-d1c-backup-state-and-receipts.md](../../../docs/implementation/78-d1c-backup-state-and-receipts.md) · [94-d1c-h1-binary-extent.md](../../../docs/implementation/94-d1c-h1-binary-extent.md).

**REQ-F8B9A899A0D1EEE428B5-R162-01.** Archive-id1 encoding facade MUST expose only the exact structural digest role and checked bounded primitive helper, with no general archive authority or direct backup dependency.

**TEST-F8B9A899A0D1EEE428B5-R162-01 (NotRun; verifies REQ-F8B9A899A0D1EEE428B5-R162-01).** NotRun: stream two checked B1 member ranges in exact order via forwarded role, independently compare digest; pass H1 purpose for B1 member or arbitrary domain, refuse. Import standard mode3 branch and prove no archive role activation.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

Encoding cv1-hello-map0-reference (default off) has exactly seven selected source roles lib, canonical, decoder, encoder, composite_encoding, numeric_encoding, validation over inherited resource/g1-v and error/g1-v defaults off. All other Encoding paths, checksum, interchange, broad g1-v row/scalar feature, Types, Numeric, Platform and all external/dev/build dependencies are excluded; metadata unsigned Integer conversion remains Encoding CV1 byte validation plus Protocol-bound type range, not general numeric semantics.
Expose bounded immutable MetadataMapView and checked borrowed frame/sequence/Text/UInt structural iterator plus exact private scratch writer under explicit selector only; borrowed view borrows original immutable source, not paid grant; reinspection charged per pass. No unchecked cursor constructors, no broad map/row or other owner authority. Protocol may not inspect bytes through private helpers or duplicate decoding.

Controlling design references: [encoding.md](../../../docs/implementation/crates/encoding.md) · [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [decoder.contract.md](decoder.contract.md) · [encoder.contract.md](encoder.contract.md) · [composite_encoding.contract.md](composite_encoding.contract.md) · [validation.contract.md](validation.contract.md) · [canonical.contract.md](canonical.contract.md) · [numeric_encoding.contract.md](numeric_encoding.contract.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md).

**REQ-F8B9A899A0D1EEE428B5-R196-01.** Encoding helper facade MUST return only structural checked metadata views/writes and preserve original caller-owned backing lifetime.

**TEST-F8B9A899A0D1EEE428B5-R196-01 (NotRun; verifies REQ-F8B9A899A0D1EEE428B5-R196-01).** HC0-01/05 positive structural map; generic row/scalar branches remain unchanged, no broad owner imports.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Expose the proposed ap1-s1-digest exact normal subcell only through opaque bounded raw stored-byte SHA-256 context and Error/Resource disposition. One context bound to exact original span and independently admitted SHA extent; one finish after confirmed complete authorized observation, return exactly 32 octets; no reusable raw provider state or D1C domain preimage, public archive import/trust or CV1 decoder. Existing Encoding scopes and independent U1-F unaffected. This is not a combined activation or cryptographic authentication.

Controlling design references: [encoding.md](../../../docs/implementation/crates/encoding.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [checksum.contract.md](checksum.contract.md) · [member.contract.md](../../samueldb-archive-format/src/ap1/member.contract.md).

**REQ-F8B9A899A0D1EEE428B5-R196-02.** Encoding ap1-s1-digest facade MUST preserve exact context/domain and selected subcell without exposing mutable provider or unqualified roles.

**TEST-F8B9A899A0D1EEE428B5-R196-02 (NotRun; verifies REQ-F8B9A899A0D1EEE428B5-R196-02).** AS-DG2: raw stored bytes and D1C prefixed preimage produce separate designated outcomes; invoking raw digest through unselected or mixed feature branch refuses. NotRun.

**Design handoff disposition:** Separate AP1-S1 digest subcell proposal; no combined selector.

**Remaining gate:** Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Independent CV1-MAP-LOCAL1 facade scope. CV1-MAP-LOCAL1 default-off proposed cv1-map-local1 selector, Encoding g1-v baseline ten canonical,compatibility,composite_encoding,decoder,encoder,format_version,lib,numeric_encoding,type_encoding,validation plus interchange only; checksum/W1 selectors excluded. Exact normal Encoding→Types,Numeric,Resource,Platform,Error; Platform→Error,Resource; inherited existing G1-V Types9,Numeric13,Core11,Registry7,Resource8,Error7,Platform6; Encoding11+61 inherited=72 exact roles. Existing native x86_64-unknown-linux-gnu edition2021 lib, all dependencies g1-v defaults off, no new edge/dev/build/proc-macro/external target. Positive private exact logical field mapping, original and target each admitted existing CV1 scalar carrier same edition, no generic format or external destination/import/companion. Independently admitted source/target complete field inventories with exact stable FieldID, scalar descriptor/edition, nullable/optional, comparator, required metadata including presentation scale and original ordinal. Plan validates complete duplicate-free bijection of fields with exact semantic type/metadata support, scope and descriptor identities, explicit target projection order maps same stable IDs and retains original ordinals. No inferred mapping by display or value equality. Input separately enumerated each source FieldID exactly once with private Absent or Present(canonical complete CV1 scalar frame)—Absent allowed only optional, stays explicit absence metadata (not serialized Null); Null frame only nullable. Decode complete canonical scalar frame via existing strict decoder, verify exact type and metadata, re-encode using owner encoder and compare original exact bytes under same declared canonical type; type/identity and required metadata separately verified, not just byte or numeric agreement. Stage full target-ordered typed transfer list with field IDs, original ordinal, exact byte frame and presence; if any mapping, metadata, extent or exact scalar type unavailable refuse entire stage. Optional unknown companion/lossy formats not admitted; no target row/DDL or public envelope format. Original RequestGrant, measured charged scratch/output, complete enumeration and current scope/stop recheck before whole private output; never connector/writer, original input unchanged. Actual graph/source/runtime NotRun.

Controlling design references: [encoding.md](../../../docs/implementation/crates/encoding.md) · [interchange.contract.md](interchange.contract.md) · [22-lossless-interchange.md](../../../docs/implementation/22-lossless-interchange.md).

**REQ-F8B9A899A0D1EEE428B5-R196-03.** Encoding facade MUST preserve exact private mapping scope independent of W1/AP1 and no live destination authority.

**TEST-F8B9A899A0D1EEE428B5-R196-03 (NotRun; verifies REQ-F8B9A899A0D1EEE428B5-R196-03).** CML01 private exact map stage succeeds; public external import/companion mode and writer not activated. Rust NotRun.

**Design handoff disposition:** D4 candidate scoped private exact field mapping; owner approval pending.

**Remaining gate:** Owner approval precise local mapping design; actual graph/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

Expose proposed p1r1-frame-digest0 subcell only as opaque fixed raw original100 header SHA and exact original structural F1 CRC32C preparation. Separate typed CRC u32 and digest [32] outcomes. No provider key/nonce, AEAD, protected payload, type decode or alternate mode; no context cloning or domain prefix from other scopes. Scope bounded caller is native checksum under p1r1-frame0 only, actual compiler target/proof NotRun.

Controlling design references: [encoding.md](../../../docs/implementation/crates/encoding.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [checksum.contract.md](checksum.contract.md) · [checksum.contract.md](../../samueldb-storage-native/src/checksum.contract.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md).

**REQ-F8B9A899A0D1EEE428B5-R197-01.** Encoding facade MUST restrict P1R1-FRAME0 to exact bounded structural checksum and raw original header role, no authentication or combined selector.

**TEST-F8B9A899A0D1EEE428B5-R197-01 (NotRun; verifies REQ-F8B9A899A0D1EEE428B5-R197-01).** PF-197-EL: positive 100-byte header SHA and frame/header CRC known answers separate; attempting raw digest via other live provider role not equivalent. NotRun.

**Design handoff disposition:** Scoped positive P1R1-FRAME0 structural design candidate; approval pending, actual provider/runtime NotRun.

**Remaining gate:** P1R1-FRAME0 positive private structural framing and AAD/nonce scope candidate pending exact owner approval. Actual Security-owned ChaCha20-Poly1305 provider full P-SAFE closure, authenticated payload/seal/write qualification, live key/randomness/freshness and full P1R1 activation remain held and NotRun; no positive authenticated result claimed..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 222 — Scoped private CV1 map candidate

**REQ-F8B9A899A0D1EEE428B5-R222-01.** The distinct cv1-map-local1 module reexports inert field declaration, scope-bound inventory/input and private staged result; no broader interchange, authority or storage surface.

**TEST-F8B9A899A0D1EEE428B5-R222-01 (verifies REQ-F8B9A899A0D1EEE428B5-R222-01).** Confirm default-off and g1-v imports omit map while selected map compilation permits only reviewed additional module. Local source and verification candidate only; wider interoperability, hosted CI, provider and runtime release remain NotRun.


## Revision 223 — D1C-ID1 structural encoding prerequisite

**REQ-F8B9A899A0D1EEE428B5-R223-ENC-01.** D1C-ID1 source role selects exactly previous ten CV1 source files plus existing checksum.rs; no interchange scope, AP1/P1R1 or protected provider. Shared typed value/descriptor row roles remain unchanged. Separate structural_digest, crc32c, F1 encode/verify entry points rather than silent F1-to-CV1 dispatch. File family/header and single-frame checks are inert structural results, no chain/root/terminal/catalog/storage authority. Typed payload semantics and complete inventory are independent owners; no default fallback.

**TEST-F8B9A899A0D1EEE428B5-R223-ENC-01 (verifies REQ-F8B9A899A0D1EEE428B5-R223-ENC-01).** Independent Doc67 ID1-A–P raw hash test, exact request-domain digest, four compound golden object structural header/frame roundtrips; reject legacy/unknown flags, wrong family/ordinal, damaged checksum, truncation and cancelled/over-budget work. Actual durable recovery and provider barrier qualification remain unrun. Actual local selected implementation evidence is recorded separately; D0 metadata preserves runtime NotRun.


## Rev224 — shared durable owner handoff

**REQ-F8B9A899A0D1EEE428B5-R224-01.** Expose only explicitly selected d1c-id1 shared canonical atom helpers for exact WAL/manifest LP framing, not logical values or new wire tags. Existing profiles remain unchanged.

**TEST-F8B9A899A0D1EEE428B5-R224-01 (NotRun in design; verifies REQ-F8B9A899A0D1EEE428B5-R224-01).** Check D1C isolated exports and original G1-V/CV1-map regressions. Exact normal edges unchanged. Actual independent local verification in separate register. No production storage qualification.


## Rev226 — canonical durable create bytes

**REQ-F8B9A899A0D1EEE428B5-R226-01.** Expose selected d1c-id1 exact bounded CV1 unsigned/Boolean/Null and structural sequence helpers plus narrow selected descriptor encode/verify and D1C.1 create preimage writer. Field IDs are owner-projected logical identities, not issued by Encoding. No generic schema/parser, feature/dependency enlargement, transaction receipt or activation.

**TEST-F8B9A899A0D1EEE428B5-R226-01 (NotRun in design; verifies REQ-F8B9A899A0D1EEE428B5-R226-01).** Check exact selected ordinary module graph and exports; compile default-off and previous G1-V and CV1 map profiles separately, with strict Clippy. Actual selected local evidence in separate register. No production qualification.


## Rev227 — exact borrowed durable descriptor and typed record verification

**REQ-F8B9A899A0D1EEE428B5-R227-01.** Expose only selected mode3 inert borrowed descriptor and field projection/iterator, exact typed row/key validation, exact original create request decoder and digest; no new module, external dependency, profile activation or actual authorized data read.

**TEST-F8B9A899A0D1EEE428B5-R227-01 (NotRun in design; verifies REQ-F8B9A899A0D1EEE428B5-R227-01).** Selected compile with exact existing direct edges, prior feature checks and strict Clippy. Actual scoped local evidence in separate register. No production qualification.


## Rev228 — exact row-only durable request codec

**REQ-F8B9A899A0D1EEE428B5-R228-01.** Expose only selected native d1c-id1 row-only encode/decode, inert original request and row mutation/effect, descriptor binding and cursor types. Complete typed owner validation and canonical physical mutation order belong Encoding; visibility/cut, exact descriptor authority, replay and publication remain separate. No new external dependency, ordinary module, or runtime activation.

**TEST-F8B9A899A0D1EEE428B5-R228-01 (NotRun in design; verifies REQ-F8B9A899A0D1EEE428B5-R228-01).** Selected strict compile, original G1V and CV1-map regressions, default-off and selected Rustdoc; verify legacy mode3 create codec unchanged. Actual scoped local evidence in separate register. No production qualification.


## Rev229 — selected typed durable value bridge

**REQ-F8B9A899A0D1EEE428B5-R229-01.** Export selected D1C typed key/KV value/complete row encode and decode with exact descriptor projection, typed field input and inert decoded charged field/row holders. No new module or dependency, authority, provider, receipt or runtime activation.

**TEST-F8B9A899A0D1EEE428B5-R229-01 (NotRun in design; verifies REQ-F8B9A899A0D1EEE428B5-R229-01).** Selected compile with unchanged graph, prior G1-V/CV1-map tests, strict Clippy, default-off and selected Rustdoc. Actual scoped local evidence in separate register. No production qualification.


## R235 actual selected local owner integration

Expose only exact structural HELLO map/field/sequence view, UInt/Text primitive and prepared immutable metadata map writer via cv1-hello-map0-reference, selecting canonical,decoder,encoder,composite_encoding,numeric_encoding,validation plus lib. No broader format selector or typed row/scalar graph, no registry semantics. AP1-S1 separately exposes only checksum StoredByteDigest under independent selector. Old baseline reexports and tests preserved.

REQ-F8B9A899A0D1EEE428B5-R235-01 / TEST-F8B9A899A0D1EEE428B5-R235-01 — runtime observation remains separate from this contract.


## Revision 236 — Isolated P1R1 structural fixture implementation

Actual selected P1R1 structural digest facade exports exactly header CRC, frame CRC and exact stored header100 raw SHA. No CV1 decoder, D1C digest, other selected profile, key, cipher or authenticated payload.
