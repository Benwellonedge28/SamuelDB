---
document_id: "SDB-DOC-1F60BEDD508513C2B5CC"
title: "Rust contract: crates/samueldb-encoding/src/type_encoding.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 230
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-encoding/src/type_encoding.rs"
contract_level: 4
design_path: "crates/samueldb-encoding/src/type_encoding.contract.md"
implementation_path: "crates/samueldb-encoding/src/type_encoding.rs"
parent_contract: "docs/implementation/crates/encoding.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1F60BEDD508513C2B5CC-813FFB0E44","REQ-1F60BEDD508513C2B5CC-6D2BA34116","REQ-1F60BEDD508513C2B5CC-R148-01","REQ-1F60BEDD508513C2B5CC-R148-02","REQ-1F60BEDD508513C2B5CC-R155-01","REQ-1F60BEDD508513C2B5CC-R158-01","REQ-1F60BEDD508513C2B5CC-R160-01","REQ-1F60BEDD508513C2B5CC-R227-01","REQ-1F60BEDD508513C2B5CC-R229-01","REQ-1F60BEDD508513C2B5CC-R230-01"]
test_ids: ["TEST-1F60BEDD508513C2B5CC-A2E94225D0","TEST-1F60BEDD508513C2B5CC-FEAEA5B23F","TEST-1F60BEDD508513C2B5CC-765BC025D7","TEST-1F60BEDD508513C2B5CC-R148-01","TEST-1F60BEDD508513C2B5CC-R148-02","TEST-1F60BEDD508513C2B5CC-R155-01","TEST-1F60BEDD508513C2B5CC-R158-01","TEST-1F60BEDD508513C2B5CC-R160-01","TEST-1F60BEDD508513C2B5CC-R227-01","TEST-1F60BEDD508513C2B5CC-R229-01","TEST-1F60BEDD508513C2B5CC-R230-01"]
referenced_requirement_ids: ["F08","F09","F61","F64"]
prior_document_sha256: "6999110247aae0c1c203ecca9a6c9858cf13cfa01d2c684961a5984bf0e19847"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dd2738029b4b5b26e962f947e1512c749d2c3ab823309d2418a0c554951c780e"
paired_requirement_tests: [{"requirement":"REQ-1F60BEDD508513C2B5CC-R148-01","test":"TEST-1F60BEDD508513C2B5CC-R148-01","status":"NotRun"},{"requirement":"REQ-1F60BEDD508513C2B5CC-R148-02","test":"TEST-1F60BEDD508513C2B5CC-R148-02","status":"NotRun"},{"requirement":"REQ-1F60BEDD508513C2B5CC-R155-01","test":"TEST-1F60BEDD508513C2B5CC-R155-01","status":"NotRun"},{"requirement":"REQ-1F60BEDD508513C2B5CC-R158-01","test":"TEST-1F60BEDD508513C2B5CC-R158-01","status":"NotRun"},{"requirement":"REQ-1F60BEDD508513C2B5CC-R160-01","test":"TEST-1F60BEDD508513C2B5CC-R160-01","status":"NotRun"},{"requirement":"REQ-1F60BEDD508513C2B5CC-R227-01","test":"TEST-1F60BEDD508513C2B5CC-R227-01","status":"NotRun"},{"requirement":"REQ-1F60BEDD508513C2B5CC-R229-01","test":"TEST-1F60BEDD508513C2B5CC-R229-01","status":"NotRun"},{"requirement":"REQ-1F60BEDD508513C2B5CC-R230-01","test":"TEST-1F60BEDD508513C2B5CC-R230-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-encoding/src/type_encoding.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-encoding/src/type_encoding.rs` · **Owner:** [encoding authority](../../../docs/implementation/crates/encoding.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F09](../../../docs/implementation/features/F09.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed value and qualified codec → exact canonical bytes/structural result

This file operates inside the encoding boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate tags/lengths, normalize, check exactness or require explicit conversion

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidEncoding, Unsupported or Inexact instead of lossy default

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Large numeric and typed Scale round-trip; reject unknown required tag
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scientific artifact portability (R079)

Use stable registered wire type/descriptor IDs and explicit version. Refuse duplicate axis/port/parameter identity after canonical resolution; neither runtime enum ordinal nor display UUID syntax allocates a wire tag.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

CheckTypeFrame takes descriptor, exact validated CV1 frame and field position context; allow only its corresponding tag, with admitted explicit Null exception when qualified. D1C descriptor type codes and CV1 discriminants are separate registries. Fixture descriptor code 1 means Integer and accepts 03, not 01; FALSE tag 01 cannot be mistaken for Integer or satisfy a bare type-code comparison.

## Paired interface R089 · N02

[Integration rule N02](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n02) · [Counterpart](../../../crates/samueldb-numeric/src/rounding.contract.md).

N02 ← crates/samueldb-numeric/src/rounding.contract.md. EncodeDeclaredDecimal(cell,descriptor,codecGrant) accepts the typed mathematical pair only after lawful upstream conversion and stage admission. Encode 10 as its canonical normalized Decimal regardless of display scale; D1C cannot persist the supplied 1 as built-in presentation metadata. Fixture same typed 10.0 and 10 display differently only in authorized presentation; requesting durable display-scale preservation under D1C refuses rather than implying it can be reconstructed.

## Implementation acceptance R095-MODEL-10

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

In D1C descriptor Boolean code 6 accepts canonical false 01 00 and true 02 00; CV1 Text 06 00 is empty Text, not a valid Boolean encoding just because numeric code 6 selected its type. Null 00 00 requires the enclosing qualified nullable slot, not a non-null KV value. Verify exact tag/slot checks before a retained result or staged key/value effect.

## End-to-end schedule R098-N03-3

[Implementation schedule N03](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n03) · [Step 1](../../../crates/samueldb-numeric/src/conversion.contract.md#end-to-end-schedule-r098-n03-1) · [Step 2](../../../crates/samueldb-numeric/src/rounding.contract.md#end-to-end-schedule-r098-n03-2). Documentary acceptance only; not executed.

N03 role 3/3 · Only a separately accepted typed Decimal (17,−2) can reach exact CV1 decimal encoding; output 04 08 03 02 01 11 03 02 02 02 with no persisted presentation metadata in D1C. The exact conversion failure or uncommitted rounded scratch quotient 16 is not an admitted producer. Buffer failure leaves no successful frame and no downstream storage effect.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Verify R098-N03 staged explicitly rounded Decimal pair (17,−2) encodes exact CV1 frame 04 08 03 02 01 11 03 02 02 02 without implicit presentation scale. Independently derive numerator/exponent Integer children and outer length. Strict exact-conversion refusal, incomplete rounded scratch or wrong slot type must not produce an encoded value, and round-trip bytes do not qualify durable presentation metadata.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require pinned admitted descriptor and exact slot semantics from types before tag selection or slot matching. Respect separation of declared type codes and CV1 discriminants; for nullable role admit explicit Null only by the descriptor and qualified enclosing shape. Return exact checked framed value to calling owner; unknown edition/tag or absent nullable eligibility blocks before transaction staging, not after a permissive type-code guess.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Explicit Null may pass a qualified nullable row slot, but non-null D1C key/KV role or unknown declared type blocks that same frame. Descriptor type code and CV1 tag are distinct, so accepted frame syntax cannot compensate for domain mismatch. Discard checked candidate bytes and no staging; retry only with admissible role/type or spelled-out conversion at authorized owner, not aliasing false, zero and Null.

## Master clause reconciliation R119 M11-003

[Pinned master clause M11-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L581-L581) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m11-003). Reviewed-partial; design only, runtime NotRun.

Do not conflate D1C field descriptor type codes, CV1 primitive tags and registered TypeIDs carried under extension tag 0A. A descriptor Boolean code 6 validates Bool frame tag 01/02, while CV1 06 is Text. Check admitted field and role before interpreting tag; an exact read cannot reinterpret missing type evidence by using equal numeric codes or display synonyms.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required in its admitted tag/typed slot mapping: validate exact expected tag and explicit Null only where qualified, no coercion from canonical integer to another domain. Missing immutable descriptor role or wrong frame tag blocks typed handoff before overlay. Exit when pinned row slots and negative Null/wrong-tag controls qualify under [87 g1v resources errors and cv1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md); D1C field code mapping and durable evidence are separate.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Use existing types dependency for exact registered descriptor and field role rather than declaring a competing schema or type registry. Keep primitive tag and exact frame checks in codec; caller supplies authorization/descriptor context and writer owns effect. Missing proof cannot be fixed through a direct catalog/schema/transaction edge or by treating D1C type code as CV1 tag; no semantic value escapes mismatch.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-D1C-KEYTAG: under D1C declared Text key and authorized empty key case, 06 00 supplies Text("") with payload extent zero. Replace it with 07 00 (Bytes empty) or 00 00 (Null); independent tag/descriptor oracle rejects both as this key. Keep selected field-type code, actual frame tag, owner mode and zero successful effect after mismatch; no fallback namespace search.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-006

**Declared type key refusal.**

- **Input and exact expected result:** D1C typed binder admits BigInteger key 2^128 in declared Integer domain, but same mathematical value as canonical Decimal coefficient 2^128 exponent 0 remains tag 04 and does not satisfy Integer key binding. Exact numerical equality is not typed identity.
- **Scope, failure and reviewer evidence:** Typed field descriptor and complete tags from independent registry fixture; wrong declared type refuses before mutation, not coercion. This bounded example grants no D1C Decimal or Rational primary-key support.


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
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L106: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | L1: Rust contract: crates/samueldb-encoding/src/type_encoding.rs | Review section |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1F60BEDD508513C2B5CC-813FFB0E44 | 12 | requirement_group |
| REQ-1F60BEDD508513C2B5CC-6D2BA34116 | 17 | requirement_group |
| TEST-1F60BEDD508513C2B5CC-A2E94225D0 | 22 | evidence_group |
| TEST-1F60BEDD508513C2B5CC-FEAEA5B23F | 55 | evidence_group |
| TEST-1F60BEDD508513C2B5CC-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Caller supplies pinned authorized descriptor and qualified field/role, exact tagged frame or immutable typed value. Return validated tag/descriptor association and bytes/value; no inferred field cast or catalog query.

Controlling and related design paths: [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [types.md](../../../docs/implementation/crates/types.md) · [composite_encoding.contract.md](composite_encoding.contract.md).

### Normative behaviour and paired verification

**REQ-1F60BEDD508513C2B5CC-R148-01.** MUST distinguish descriptor type identifiers from CV1 wire discriminants and validate exact admitted field type. Explicit Null only qualifying nullable role; Missing is no CV1 tag, not Null/false/zero. No implicit numeric cross-type conversion.

**TEST-1F60BEDD508513C2B5CC-R148-01 (NotRun; verifies REQ-1F60BEDD508513C2B5CC-R148-01).** D1C descriptor type code 1 denotes Integer: CV1 03 01 00 succeeds when admitted, False 01 00 does not. Same Null 00 00 passes qualified nullable Text column but refuses non-null key/KV or nonnullable slot. Missing nullable slot refuses full row rather than synthesizing Null.

**REQ-1F60BEDD508513C2B5CC-R148-02.** MUST preserve canonical primitive tag, exact byte extent and type semantics including Text versus Bytes; presentation scale metadata is outside CV1 payload and cannot be reconstructed from normalized coefficient/exponent. Unknown type or version refuses before effect.

**TEST-1F60BEDD508513C2B5CC-R148-02 (NotRun; verifies REQ-1F60BEDD508513C2B5CC-R148-02).** Same ASCII a payload as Text 06 01 61 and Bytes 07 01 61: exact distinct values; invalid UTF-8 C0 AF rejected in text, opaque bytes admissible by qualified Bytes role. Decimal 12.30 and 12.3 share canonical Decimal bytes; declared scale metadata only via authorized outer mapping, never inferred as 2 from byte frame alone.

### Applicability and open decisions

Type identity/constraints owned by types/schema input evidence. No writer or authorization authority; wider extensions need own admitted tag/version/semantic validation.

**Open before D4:** Review exact descriptors and row role qualification plus cross-type/wire registry and metadata integration; numeric comparison delegated, not byte sorting.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

### Strict CV1 versus upstream construction
Early normalize directive refers only to explicitly admitted upstream typed construction/import before encode. Strict CV1 validates original received frame under expected role and rejects alternate canonical representation. Numeric owns mathematical normalization, types owns role, codec owns original-byte checks. Missing proof or invalid original frame transfers no value; no tolerant import fallback.

Controlling design references: [canonical.contract.md](canonical.contract.md) · [numeric_encoding.contract.md](numeric_encoding.contract.md) · [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md).

**REQ-1F60BEDD508513C2B5CC-R155-01.** MUST reject original noncanonical numeric CV1 frames rather than normalize to satisfy a typed descriptor.

**TEST-1F60BEDD508513C2B5CC-R155-01 (NotRun; verifies REQ-1F60BEDD508513C2B5CC-R155-01).** Decimal frame 04080302010A03020201 is noncanonical (10,-1) and refuses. Explicit upstream constructor produces Decimal(1,0), canonical 040703020101030100; matching Decimal descriptor cannot authorize original bad frame (NotRun).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

The generic InvalidEncoding wording is not a G1-V native code. For an admitted exact role, observed malformed tag/length, forbidden type, invalid UTF-8, invalid nullability or false canonical claim maps to owner InvalidValue after relevant granted inspection; unsupported required role before access maps Unsupported; uninspected materialization undergrant maps ResourceExhausted. Preserve Inexact only from explicitly admitted exact-conversion owner, never silently convert. All current scope/clock/cancel precedence is governed by error owner.

Controlling design references: [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [decoder.contract.md](decoder.contract.md) · [validation.contract.md](validation.contract.md).

**REQ-1F60BEDD508513C2B5CC-R158-01.** Type encoding MUST use approved native InvalidValue for an authorized observed type/frame mismatch rather than legacy InvalidEncoding or role fallback.

**TEST-1F60BEDD508513C2B5CC-R158-01 (NotRun; verifies REQ-1F60BEDD508513C2B5CC-R158-01).** NotRun — Descriptor Integer receives admitted row child False 01 00 with adequate inspection: InvalidValue. Request unsupported role before access: Unsupported. Same declared bytes without authorized scope: Denied/no inspection.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Logical ObjectID is a typed opaque 16-byte value; big-endian write of the allocation cursor is candidate WAL/checkpoint metadata, never new CV1 tag or key order.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md).

**REQ-1F60BEDD508513C2B5CC-R160-01.** Type encoding MUST retain original D1C.1 typed request and emitted logical ID while not accepting file ObjectID u64 as interchangeable.

**TEST-1F60BEDD508513C2B5CC-R160-01 (NotRun; verifies REQ-1F60BEDD508513C2B5CC-R160-01).** NotRun: Present file ObjectID 2 under a logical ID field. Reject mixed type, and record candidate bytes independently without changing any built-in type encoding golden.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev227 — exact borrowed durable descriptor and typed record verification

**REQ-1F60BEDD508513C2B5CC-R227-01.** Factor the existing G1-V typed scalar wire decoder into a shared private declared-domain/nullable shape decoder; the G1-V public path still requires its original TypeDescriptor and independent Types validation. The selected D1C wire verification path supplies an already structurally checked descriptor domain and uses the same exact canonical scalar Numeric/Types materialization rules then releases every value. No fresh G1-V profile leasing, fabricated durable type authorization or new codec.

**TEST-1F60BEDD508513C2B5CC-R227-01 (NotRun in design; verifies REQ-1F60BEDD508513C2B5CC-R227-01).** Run selected mode3 row/KV exact scalar cases and G1-V/CV1-map prior profile regressions and strict Clippy; no duplicated numeric parser. Actual scoped local evidence in separate register. No production qualification.


## Rev229 — selected typed durable value bridge

**REQ-1F60BEDD508513C2B5CC-R229-01.** Retain exactly one scalar wire writer, parameterized by a publication-neutral checked callback. G1-V retains its existing no-op callback, selected D1C checks cancellation before/after and per octet-copy chunk and through the same Numeric writer. No duplicate type code/codec. Scalar decoder remains exact typed canonical materialization shared with private D1C row projection, which may only return charged inert values, not owner authorization.

**TEST-1F60BEDD508513C2B5CC-R229-01 (NotRun in design; verifies REQ-1F60BEDD508513C2B5CC-R229-01).** Verify mid-payload callback refusal before complete encoded candidate and explicit cleanup, exact existing G1-V and CV1-map profiles, arbitrary width and selected typed row bridge. Actual scoped local evidence in separate register. No production qualification.


## R230 selected typed receive and retained settlement

The one canonical scalar receiver MUST carry the owning D1C cancellation checkpoint to the existing numeric codec and check it before and after scalar construction. If the post-construction checkpoint refuses, the exact newly retained typed owner MUST settle before returning. The legacy synchronous decode wrapper MUST delegate to this same path with its previous no-op checkpoint; no duplicate wire dictionary or ordinary graph change. Text/Bytes construction and Numeric canonical mathematical verification remain their respective owners; only before/after cancellation is asserted around those owner calls.

Acceptance: selected relation decode with retained Decimal before primary verifies semantic and cancellation boundary, including late malformed primary and nested child refusal. Existing exact scalar fixtures and G1-V/selected target build must remain unchanged.

REQ-1F60BEDD508513C2B5CC-R230-01 / TEST-1F60BEDD508513C2B5CC-R230-01 — runtime observation remains separate from this contract.
