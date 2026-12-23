---
document_id: "SDB-DOC-DDB54EB619CB2D44DDDD"
title: "Rust contract: crates/samueldb-encoding/src/composite_encoding.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-encoding/src/composite_encoding.rs"
contract_level: 4
design_path: "crates/samueldb-encoding/src/composite_encoding.contract.md"
implementation_path: "crates/samueldb-encoding/src/composite_encoding.rs"
parent_contract: "docs/implementation/crates/encoding.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DDB54EB619CB2D44DDDD-813FFB0E44","REQ-DDB54EB619CB2D44DDDD-6D2BA34116","REQ-DDB54EB619CB2D44DDDD-R148-01","REQ-DDB54EB619CB2D44DDDD-R148-02","REQ-DDB54EB619CB2D44DDDD-R155-01","REQ-DDB54EB619CB2D44DDDD-R158-01","REQ-DDB54EB619CB2D44DDDD-R160-01","REQ-DDB54EB619CB2D44DDDD-R196-01","REQ-DDB54EB619CB2D44DDDD-R235-01"]
test_ids: ["TEST-DDB54EB619CB2D44DDDD-A2E94225D0","TEST-DDB54EB619CB2D44DDDD-BD8C88C062","TEST-DDB54EB619CB2D44DDDD-3C46EDE415","TEST-DDB54EB619CB2D44DDDD-R148-01","TEST-DDB54EB619CB2D44DDDD-R148-02","TEST-DDB54EB619CB2D44DDDD-R155-01","TEST-DDB54EB619CB2D44DDDD-R158-01","TEST-DDB54EB619CB2D44DDDD-R160-01","TEST-DDB54EB619CB2D44DDDD-R196-01","TEST-DDB54EB619CB2D44DDDD-R235-01"]
referenced_requirement_ids: ["F08","F09","F61","F64"]
prior_document_sha256: "9f12a0b0839165bff48cdcb684c50c037aec182cf3748c1bdcfbcb5fc4b78709"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1dca0e8308f2e6d826f940855b5aab3662bdc983d35b425bfad3593f005661b0"
paired_requirement_tests: [{"requirement":"REQ-DDB54EB619CB2D44DDDD-R148-01","test":"TEST-DDB54EB619CB2D44DDDD-R148-01","status":"NotRun"},{"requirement":"REQ-DDB54EB619CB2D44DDDD-R148-02","test":"TEST-DDB54EB619CB2D44DDDD-R148-02","status":"NotRun"},{"requirement":"REQ-DDB54EB619CB2D44DDDD-R155-01","test":"TEST-DDB54EB619CB2D44DDDD-R155-01","status":"NotRun"},{"requirement":"REQ-DDB54EB619CB2D44DDDD-R158-01","test":"TEST-DDB54EB619CB2D44DDDD-R158-01","status":"NotRun"},{"requirement":"REQ-DDB54EB619CB2D44DDDD-R160-01","test":"TEST-DDB54EB619CB2D44DDDD-R160-01","status":"NotRun"},{"requirement":"REQ-DDB54EB619CB2D44DDDD-R196-01","test":"TEST-DDB54EB619CB2D44DDDD-R196-01","status":"NotRun"},{"requirement":"REQ-DDB54EB619CB2D44DDDD-R235-01","test":"TEST-DDB54EB619CB2D44DDDD-R235-01","status":"NotRun"}]
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified."}
---

# Rust contract: crates/samueldb-encoding/src/composite_encoding.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-encoding/src/composite_encoding.rs` · **Owner:** [encoding authority](../../../docs/implementation/crates/encoding.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F09](../../../docs/implementation/features/F09.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
A validated ordered sequence or text-key map yields nested CV1 frames without losing child boundaries or identity.

This file operates inside the encoding boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep sequence order, sort unique map keys by raw UTF-8 bytes, and enforce checked child framing/consumption.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reversed or duplicate map keys, truncated entries or excessive nesting refuse the complete composite.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Sequence [true,null] yields 08 04 02 00 00 00; an equivalent map with repeated a does not decode.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scientific artifact portability (R079)

Preserve ordered wire/axis tuples. Only keyed metadata sorts by registered canonical key; map arrival order is not authority. Reordering quantum wires changes typed identity even when marginal counts agree.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

DecodeBoundRow takes Sequence frame, pinned descriptor and reservation; advance child-by-child, checking each span and exact field type at known ordinal, requiring descriptor count and parent EOF together. In default scalar engine arbitrary Sequence is unsupported and maps need separate qualification. Fixture two-cell descriptor followed by a valid third CV1 cell fails surplus-value validation even though all three cells separately decode.

## Paired interface R089 · N03

[Integration rule N03](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n03) · [Counterpart](../../../crates/samueldb-types/src/record.contract.md).

N03 ← crates/samueldb-types/src/record.contract.md. ReadFullRow(exactSequence,pinnedDescriptor,grant) visits supplied ordinals and reconstructs their stable FieldIDs using the same authoritative descriptor generation; no IDs in these CV1 Sequence bytes authorize inference from physical positions alone. Fixture same-typed cells under descriptor [9,3] cannot be reattached to forged [3,9] merely because re-decoding would parse; surplus valid scalar also refuses before row release.

## Implementation acceptance R094-MODEL-18

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

With the qualified complete-row descriptor [Text mandatory, nullable Decimal], frame 08 05 06 01 61 00 00 yields fields 'a' and typed Null; 08 03 06 01 61 omits the nullable slot and refuses. Do not offer an owned record until descriptor count, tags and exact framing agree; malformed late child discards all staged cells.

## End-to-end schedule R098-N02-2

[Implementation schedule N02](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n02) · [Step 1](../../../crates/samueldb-types/src/record.contract.md#end-to-end-schedule-r098-n02-1) · [Step 3](../../../crates/samueldb-model/src/relational/row.contract.md#end-to-end-schedule-r098-n02-3). Documentary acceptance only; not executed.

N02 role 2/3 · For g, stage CV1 Sequence 08 05 06 01 61 00 00 and exact primary key frame 06 01 61. Check exact descriptor slot count and payload end before owned row result; interruption after the Text child, or descriptor generation substitution with [3,9], cannot leak a partial row or switch binding.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For pinned R098-N02 descriptor order [9,3], compare observed complete frame to independently built 08 05 06 01 61 00 00 and exact child count/order: Text("a"), typed Null. Remove last child while keeping a structurally valid shorter Sequence, or substitute descriptor [3,9]; require no transferred record, child-only projection or automatic descriptor rebound. Check actual scratch close; independently qualifying each child is insufficient.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Before a descriptor-bound row cut, require the pinned typed descriptor, exact admitted codec and full row/count evidence on encode; on decode verify bounded sequence and each exact slot against descriptor through types, then transfer owned row only after exact consumption. No stable field IDs are inferred from wire ordinals without descriptor mapping. Absent role, old descriptor or unsupported arbitrary composite must refuse even if CV1 shapes parse.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Complete canonical CV1 children count as an admitted full row only with one pinned type descriptor and exact expected number/roles. Extra valid cell, missing nullable slot, wrong ordinal/type or failed parent EOF rejects entire composite; no partial row or reusable slot token transfers. Retry complete authorized frame against its original admitted descriptor or perform explicit schema adaptation, never relabel old order by new position.

## Master clause reconciliation R118 M11-007

[Pinned master clause M11-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L585-L585) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m11-007). Reviewed-partial; design only, runtime NotRun.

Distinguish general admitted CV1 compositional framing from the first G1-V/D1C row harness: row Sequence has no per-cell FieldID labels and validation binds its positions to a descriptor. A child may itself be valid CV1 and still unqualified at that slot; require each declared position and exact envelope EOF before transferring typed row. This does not admit arbitrary nested Sequence/Map in scalar scopes.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Independently qualified D1C typed row gate: complete CV1 Sequence in descriptor order and matching declared slot semantics are needed for sealed persisted rows and recovery decode. G1-V logical row acceptance alone does not establish durable role or an arbitrary composite codec. Refuse out-of-profile shape, extra/missing cell or unknown descriptor on durable path. Exit with exact frame and physical reopen/row-key agreement evidence in [d1c rows keys and reads](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) and [d1c semantic vectors](../../../docs/implementation/74-d1c-semantic-vectors.md).

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use types dependency for the immutable caller-supplied row descriptor and ordinal-to-cell qualification, plus numeric/resource validation as applicable, not catalog/schema lookup of a more convenient live descriptor. Encoding owns exact Sequence composition and consumed framing, never row identity or writer effects. Without exact descriptor/row proof or parent EOF, withhold full typed row and cannot dispatch into storage to repair.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-SEQ-ROW: descriptor [Text key, nullable Integer], full row Text("x"),Null yields independent bytes 08 05 06 01 78 00 00. Complete child Text followed by an incomplete Null or zero cells where descriptor declares two must withhold every row cell from owned result. Record exact frame, ordered typed cells, selected descriptor and failed last-field cleanup; no general-purpose Sequence access follows.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-005

**Rational child boundaries.**

- **Input and exact expected result:** Under applicable typed CV1 harness, sequence [Integer 2^128, Rational (2^128)/(2^128+1)] has order and distinct child types; rational is reduced because adjacent positive numbers are coprime. Expect exactly two complete child frames in the declared sequence extent.
- **Scope, failure and reviewer evidence:** Fault truncates one byte in denominator under otherwise expected outer extent; reject complete row/sequence and never read the adjoining next frame as child content. Reviewer records independent child sizes and containing-slice consumption, not general arbitrary sequence admission in G1-V.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-STR-002 · CanonicalSequence](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-002)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L65: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | L1: Rust contract: crates/samueldb-encoding/src/composite_encoding.rs | Review section |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-DDB54EB619CB2D44DDDD-813FFB0E44 | 12 | requirement_group |
| REQ-DDB54EB619CB2D44DDDD-6D2BA34116 | 17 | requirement_group |
| TEST-DDB54EB619CB2D44DDDD-A2E94225D0 | 22 | evidence_group |
| TEST-DDB54EB619CB2D44DDDD-BD8C88C062 | 55 | evidence_group |
| TEST-DDB54EB619CB2D44DDDD-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Descriptor-bound row Sequence and separately qualified generic CV1 Sequence/text-key map operate on bounded immutable frames; outputs full exact composite with child boundaries, not field IDs generated from wire ordinals.

Controlling and related design paths: [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [types.md](../../../docs/implementation/crates/types.md) · [decoder.contract.md](decoder.contract.md) · [type_encoding.contract.md](type_encoding.contract.md).

### Normative behaviour and paired verification

**REQ-DDB54EB619CB2D44DDDD-R148-01.** MUST for G1-V row verify selected pinned descriptor and ordinal → type/nullability before typed output; decode children within exact parent span; require all expected slots and no surplus. Missing nullable slot is not implicit Null; generic Sequence outside row role unsupported.

**TEST-DDB54EB619CB2D44DDDD-R148-01 (NotRun; verifies REQ-DDB54EB619CB2D44DDDD-R148-01).** Descriptor [Bool, nullable Text] accepts row 08 04 02 00 00 00 (true, explicit Null); rejects missing slot 08 02 02 00 and surplus false 08 06 02 00 00 00 01 00 as complete row, with no partial cell handoff. Descriptor changed at same ordinal must not reinterpret old row without explicit adaptation.

**REQ-DDB54EB619CB2D44DDDD-R148-02.** MUST preserve generic Sequence order and, only in separately qualified wider map role, verify strictly increasing raw UTF-8 unique keys; reject duplicates and reversed order rather than sorting received frames. Charge nested bytes, comparisons and work; fail parent if any child fails.

**TEST-DDB54EB619CB2D44DDDD-R148-02 (NotRun; verifies REQ-DDB54EB619CB2D44DDDD-R148-02).** Wider map 09 0A 06 01 61 02 00 06 01 61 00 00 repeats key a and refuses; key lengths must not determine ordering. Valid {aa:true,z:null} raw order encodes 09 0B 06 02 61 61 02 00 06 01 7A 00 00. G1-V typed scalar path does not activate it.

### Applicability and open decisions

No schema/catalog lookup, row mutation, generic map in G1-V, or sorting/comparator implementation. Caller supplies pinned descriptor evidence; types owns slot semantics, resource owns grants.

**Open before D4:** Run exact descriptor-bound row and wider composite cases independently with owned resource evidence; optional map/sequence capability remains unqualified.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

### Codec shape witness versus relation admission
The R148 Boolean/nullable Text two-slot vector demonstrates isolated checked Sequence framing, not a legal first-profile relation descriptor/staged row. Logical G1-V relation rules require one nonnullable admitted Integer, Text or Bytes primary field. For actual handoff require qualified descriptor and exact separate canonical primary key independently of slot proof. Valid [Text primary, Bool, nullable Text] values x,true,Null encode 08 07 06 01 78 02 00 00 00 and separate key 06 01 78. No wider Sequence capability.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [record.contract.md](../../samueldb-types/src/record.contract.md).

**REQ-DDB54EB619CB2D44DDDD-R155-01.** MUST keep isolated Sequence slot validation distinct from admitted relation descriptor and key identity.

**TEST-DDB54EB619CB2D44DDDD-R155-01 (NotRun; verifies REQ-DDB54EB619CB2D44DDDD-R155-01).** Isolated 080402000000 Bool/nullable Text slot witness is not a legal actual relation with Bool PK; owner rejects before schema staging. Valid Text-primary 080706017802000000 + key 060178 qualifies subject to all owner checks; replacement key 070178 refuses despite equal payload (NotRun).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

Explicit generic Sequence/map required role remains Unsupported before bytes; if G1-V scalar role was admitted, inspected 08 or 09 is InvalidValue for the actual scalar frame, never attempt row decoding. Only selected descriptor-bound complete-row role can accept tag 08 and must validate exact field count/types/nullability. Keep R148 test bytes and semantics, narrow the older wording to actual unqualified request.

Controlling design references: [decoder.contract.md](decoder.contract.md) · [type_encoding.contract.md](type_encoding.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-DDB54EB619CB2D44DDDD-R158-01.** Composite role MUST be selected before inspecting frame; admitted scalar tag 08 MUST refuse InvalidValue without row fallback.

**TEST-DDB54EB619CB2D44DDDD-R158-01 (NotRun; verifies REQ-DDB54EB619CB2D44DDDD-R158-01).** NotRun — Same bytes 08 04 02 00 00 00 tested through admitted scalar (InvalidValue), explicit generic sequence request (Unsupported, zero reads), descriptor-bound [Bool,nullable Text] row (accepted after complete child proof).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Allocation proof frames are durable metadata, not a canonical composite or extension wrapper. Keep original logical encodings intact.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**REQ-DDB54EB619CB2D44DDDD-R160-01.** Composite encoding MUST retain identical accepted row/schema bytes and reject using reservation records as user values or composite leaves.

**TEST-DDB54EB619CB2D44DDDD-R160-01 (NotRun; verifies REQ-DDB54EB619CB2D44DDDD-R160-01).** NotRun: Attempt to insert a 0x0016 metadata body as a new typed-row value; Unsupported without creating reservation, publish or data outcome.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

New narrow cv1-hello-map0-reference Encoding structural profile: exactly outer tag09 map of canonical tag06 keys sorted raw UTF-8 unique. Each value is Text tag06, bounded nonnegative canonical metadata Integer tag03 or tag08 homogeneous primitive sequence of those same kinds. Empty sequence may be either shape until consumer schema check. Validate all child frames with shortest ULEB128 and enclosing exact extent, complete map pair (no odd key), key sort/duplicate, every leaf structurally valid. Use forward span cursor, remaining extents checked, no recursion or allocation, no field name semantics; retain original immutable borrow. MapView exposes checked re-iterable views, each pass independently metered; downstream Protocol owns semantic field widths/list and present mask. Generic maps, nested maps, arbitrary nested sequences, unknown tags, Extensions, D1 records, profile fallback prohibited in this cell. Encoder accepts immutable ordered unique text-key descriptors with metadata primitive or shallow homogeneous primitive sequence value; validate and size first, then fixed private scratch fill upon complete grant. No field registry in Encoding. Exact structural helper covers metadata UInt up to u32 (selected schema carrier, not wider CV1 product numeric limit).

Controlling design references: [encoding.md](../../../docs/implementation/crates/encoding.md) · [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [decoder.contract.md](decoder.contract.md) · [encoder.contract.md](encoder.contract.md) · [composite_encoding.contract.md](composite_encoding.contract.md) · [validation.contract.md](validation.contract.md) · [canonical.contract.md](canonical.contract.md) · [numeric_encoding.contract.md](numeric_encoding.contract.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md).

**REQ-DDB54EB619CB2D44DDDD-R196-01.** Encoding composite helper MUST validate and write exact canonical ordered metadata-map/shallow-sequence structure from original bounded spans without importing Protocol or allowing generic map activation.

**TEST-DDB54EB619CB2D44DDDD-R196-01 (NotRun; verifies REQ-DDB54EB619CB2D44DDDD-R196-01).** HC0-01 exact hex roundtrip via owner map helper; HC0-03 duplicate/reversed key, odd map pair, mixed/unsupported sequence or malformed trailing child rejected; no allocation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R235 actual selected local owner integration

Selected MetadataMapView validates ordered unique raw-UTF8 key/value pairs, exact enclosing frame, only UInt(u32), UTF8 Text and homogeneous shallow primitive sequence; no additional arbitrary nesting. Iterators are private-state original-borrow cursors, charge each pass and current complete remaining input extent, preserve positions on failure and expose no unchecked construction. Empty sequence has no inferred kind. Invalid/unsupported tags refuse; Protocol owns required field, version, list and semantic admission.

REQ-DDB54EB619CB2D44DDDD-R235-01 / TEST-DDB54EB619CB2D44DDDD-R235-01 — runtime observation remains separate from this contract.
