---
document_id: "SDB-DOC-63E37D0A0DB0A6157146"
title: "SamuelDB · Universal data type catalog and contracts"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/472-r141-universal-data-type-catalog-and-contracts"
contract_level: 3
design_path: "docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F43","F68","F78","F80","P001","P002","P003","P004","P005","P006","P008","P009","P039"]
prior_document_sha256: "5da2a73351986970d4a485c0a8280d5def57f085cab68daeb0ef6aed9999f8d2"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c2e71a9ce28e5988eb685c8be652bd46081d512b3a4a54bc17661afb469866b8"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Universal data type catalog and contracts

**Revision 141 · design only.** 155 catalog entries across 81 planned Rust companions cover the pinned master §8 inventory and additional candidates. This is a count of design entries, **not** a count of separately encoded or currently implemented types. Some entries describe storage-independent projections, validation rules, role records, or immutable authority metadata. No new wire tags, database activation, parser grammar, provider permission, or production support is created.

## What the first build admits

G1-V admits exactly seven scalar carriers: **Null, Bool, Integer, Decimal, Rational, Text, and Bytes**. Typed relational rows are a structure over those carriers, not an eighth scalar. Null requires a nullable relational slot and is not a permitted primary key or ordinary first-slice non-null typed KV value. Missing is absence, not serialized Null. Fixing a width, annotating a decimal display scale or adding a text comparison rule does not create a new carrier. The pinned entity row and key rules, and the separately opt-in D1C mode, remain controlling. See [reference API](85-g1v-embedded-api-and-snapshots.md), [scalars and CV1 harness](87-g1v-resources-errors-and-cv1.md) and [large exact numbers](471-r140-large-exact-number-implementation-contracts.md).

## Implement a new type or extension without changing the core model

1. **Classify before registering.** Is it a logical value family, a composite over admitted types, a checked view/alias, an inert reference, an internal control record, or an extension proposal? No label alone authorizes generic write, ordering, execution or access. Proposals with no admitted profile remain disabled and untagged.
2. **Use the one catalog.** Allocate identity and edition through the existing registry and catalog owner, with authoritative tenant/scope and an immutable descriptor. Specify logical equality, exactness/null semantics and whether total order exists; separate collation and index eligibility. Do not define ordering solely by serialized bytes. Record directed compatibility for read, write, or explicit conversion separately.
3. **Qualify storage and interchange separately.** Existing tags remain as stated in the [draft CV1 profile](../design/22-canonical-value-profile-draft.md). An approved registered extension can qualify an opaque transport path without allowing semantic decode. Unknown plain tags remain invalid. Full qualification requires independently reviewed canonical representation, exact bounds and round-trip/rejection evidence before claiming a new tag or codec version.
4. **Fail closed and preserve data.** Validate scoped admission and resource grant before materializing; report unsupported/invalid/resource failure precisely, with no silent coercion or approximate fallback. When upgrading across versions, keep previous compatible reads stable and require exact migration/backfill and authority proof before cutover. Revoke semantic use without inventing a deletion or live rewrite.
5. **Require Safe Rust and profile evidence.** Versioned provider admission, source/target closure, resource use, positive/negative controls and exact decoded values must be captured separately. Inert science, media, HDL and quantum representations do not authorize inference, hardware execution, data disclosure or format parsing beyond their declared profile. All implementation checks shown here remain **NotRun**.

## Pinned master section 8 crosswalk

Verified against the original master blob at `7f3fa81720bb4f64adade9c1f4fef7de55958b6e`. These links demonstrate design traceability, not production coverage and not a reclassification of the pinned master audit. Specialized families with no settled core encoding are identified as proposals or qualified extensions in the catalog entries.

| Clause | Original type family or extensibility obligation | Catalog contract |
|---|---|---|
| 8.1 | Boolean | [Primitive Boolean](#type-pri-002) |
| 8.1 | Arbitrary-precision integer | [Integer](#type-num-001) |
| 8.1 | Arbitrary-precision decimal | [Decimal](#type-num-004) |
| 8.1 | Arbitrary-precision rational | [Rational](#type-num-007) |
| 8.1 | Arbitrary-precision floating-point | [FiniteRoundedBinaryFloat](#type-num-009) |
| 8.1 | Complex numbers | [ExactComplexRational](#type-num-012) |
| 8.1 | Strings | [Primitive Text](#type-pri-006) |
| 8.1 | Binary data | [Primitive Bytes](#type-pri-007) |
| 8.1 | Date | [CivilDate](#type-tim-002) |
| 8.1 | Time | [CivilTime](#type-tim-004) |
| 8.1 | Timestamp | [Instant](#type-tim-001) |
| 8.1 | Duration | [ElapsedDuration](#type-tim-006) |
| 8.1 | UUID or other registered identifier types | [UuidValue](#type-ext-019), [GenericRegisteredIdentifier](#type-ext-017) |
| 8.1 | Null and optional values | [Primitive Null](#type-pri-001), [OptionalValue](#type-str-010) |
| 8.2 | Arrays | [HomogeneousArray](#type-str-003) |
| 8.2 | Lists | [CanonicalSequence](#type-str-002) |
| 8.2 | Maps | [TypedMap](#type-str-005) |
| 8.2 | Sets | [Typed set value](#type-ext-012) |
| 8.2 | Tuples | [PositionalTuple](#type-str-004) |
| 8.2 | Records | [NamedTypedRecord](#type-str-008) |
| 8.2 | Nested structures | [NamedTypedRecord](#type-str-008), [DocumentObject](#type-str-006), [DocumentArray](#type-str-007) |
| 8.2 | Unions | [TaggedUnion](#type-str-009) |
| 8.2 | Enumerated values | [Enumeration value](#type-ext-013) |
| 8.2 | References | [LogicalReference](#type-tim-017) |
| 8.2 | User-defined types | [User-defined semantic value](#type-ext-005) |
| 8.3 | Vectors | [ExactVectorValue](#type-sci-006) |
| 8.3 | Tensors | [ExactDenseTensor](#type-sci-001) |
| 8.3 | Matrices | [MatrixView](#type-ext-016) |
| 8.3 | Sparse arrays | [SparseCOOTensor](#type-sci-004) |
| 8.3 | Geometric objects | [PlanarPoint](#type-tim-019), [ClosedPlanarRectangle](#type-tim-020), [PlanarPolygon](#type-tim-021) |
| 8.3 | Graph references | [ScopedGraphReference](#type-ext-018) |
| 8.3 | Time-series values | [TimeSeriesSample](#type-ext-015) |
| 8.3 | Scientific measurements | [ScientificMeasurementQuantity](#type-sci-010) |
| 8.3 | Probability distributions | [FiniteDiscreteProbabilityDistribution](#type-ext-014) |
| 8.3 | Units of measurement | [LinearQuantity](#type-num-018), [AffinePoint](#type-num-019), [LinearDisplacement](#type-num-020), [DimensionVector](#type-num-021) |
| 8.3 | AI embeddings | [EmbeddingSpaceDescriptor](#type-sci-007), [ExactVectorValue](#type-sci-006) |
| 8.3 | Hardware-description values | [HDLWaveformTraceRevision](#type-sci-019), [HDLSignalStateWord](#type-sci-020) |
| 8.3 | Quantum-related data representations | [QuantumExperimentRevision](#type-sci-016), [QuantumShotHistogram](#type-sci-018) |
| 8.4 | Type identity | [Registered type identity](#type-ext-001) |
| 8.4 | Type version | [Type edition reference](#type-ext-002) |
| 8.4 | Type metadata | [Type descriptor](#type-ext-003) |
| 8.4 | Canonical encoding | [Opaque registered extension payload](#type-ext-004), [User-defined semantic value](#type-ext-005) |
| 8.4 | Validation rules | [Extension payload validator](#type-ext-006) |
| 8.4 | Comparison behavior where meaningful | [Semantic comparator identity](#type-ext-007), [User-defined semantic value](#type-ext-005) |
| 8.4 | Serialization and deserialization | [Opaque registered extension payload](#type-ext-004), [User-defined semantic value](#type-ext-005) |
| 8.4 | Compatibility rules | [Type compatibility edge](#type-ext-008) |
| 8.4 | Optional index support | [Semantic comparator identity](#type-ext-007), [Type descriptor](#type-ext-003) |
| 8.4 | Optional query operators | [Provider-backed type binding](#type-ext-009), [User-defined semantic value](#type-ext-005) |

## Detailed catalog

### G1-V scalars, slot and interoperability rules (21)

#### TYPE-PRI-001

**Primitive Null.** [Owning companion](../../crates/samueldb-types/src/value.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** G1-V explicit nullable field state, represented by CV1 tag 00 with zero-length payload. It is one scalar frame at an admitted nullable position, not a key or standalone minimal KV value; no implicit presence inference.
- **Equality, ordering or permitted operation:** Validate/tag and preserve exact nullable position through row and transport. No default scalar or key order and no general language equality assertion from byte equivalence; condition semantics belong to the admitted operator profile.
- **Validation and refusal:** 00 00 in a nullable Decimal field preserves Null; nonnullable use, standalone minimal KV, nonempty payload or using the frame as a bound key refuses.

#### TYPE-PRI-002

**Primitive Boolean.** [Owning companion](../../crates/samueldb-types/src/scalar.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** G1-V Boolean is one typed domain with two CV1 variant tags 01 false and 02 true, both empty payload. Variant tag count is not count of independent types.
- **Equality, ordering or permitted operation:** Exact canonical equality distinguishes true/false; any Boolean operations depend on admitted interface. Base typed key subset excludes Boolean; no numeric equivalence or general comparator inferred from tag order.
- **Validation and refusal:** 01 00 and 02 00 decode to distinct Boolean values; positive Integer one or payload-bearing Boolean does not pass Boolean domain validation.

#### TYPE-PRI-003

**Primitive Integer.** [Owning companion](../../crates/samueldb-types/src/scalar.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** G1-V arbitrary exact signed Integer scalar under resource-admitted size; CV1 03 sign 00/01/02 and canonical minimal big-endian unsigned magnitude, with unique zero and no magnitude payload for sign 00.
- **Equality, ordering or permitted operation:** Same-domain equality and exact signed value ordering; checked hardware views don't set semantic width. Permit named typed operations only, never coerce Text or infer key sort from bytes.
- **Validation and refusal:** 03 03 02 01 00 denotes −256; alternate sign-00 zero with magnitude or positive without magnitude refuses; wide 9007199254740993 remains distinct from predecessor if admitted.

#### TYPE-PRI-004

**Primitive Decimal.** [Owning companion](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** G1-V normalized exact Decimal using CV1 04 and two complete Integer frames (coefficient, signed base-10 exponent). Presentation scale is independent optional schema/transport metadata, not an extra scalar tag or inferred value field.
- **Equality, ordering or permitted operation:** Same-domain comparison follows normalized exact mathematical value; no implicit Integer promotion, byte sort, or Decimal key admission in first profile. Value equality cannot certify scale-bearing metadata parity.
- **Validation and refusal:** 12.30 and 12.3 share coefficient 123/exponent −1 canonical value. Reject strict nonzero CV1 coefficient divisible by ten and decimal zero with nonzero exponent.

#### TYPE-PRI-005

**Primitive Rational.** [Owning companion](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** G1-V exact Rational CV1 05 two Integer frames: reduced numerator and strictly positive denominator, canonical zero 0/1. Grammar normalization and strict wire acceptance remain separate.
- **Equality, ordering or permitted operation:** Same-domain exact equality and qualified numerical comparison; first typed key subset excludes Rational. No silent Decimal, float or other container interpretation.
- **Validation and refusal:** 05 08 03 02 01 01 03 02 01 03 is 1/3; zero denominator, negative canonical denominator and reducible strict CV1 wire pairs refuse rather than becoming typed success.

#### TYPE-PRI-006

**Primitive Text.** [Owning companion](../../crates/samueldb-types/src/scalar.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** G1-V exact valid shortest UTF-8, CV1 06 with untouched content bytes; empty and valid embedded NUL are scalar payload facts, not properties of any particular query-text literal grammar.
- **Equality, ordering or permitted operation:** Equality compares exact validated spelling in first profile; admissible comparison/ordering comes from declared typed Text context, not locale. Preserve bytes through eligible read/export; no implicit conversion to Bytes.
- **Validation and refusal:** 06 02 C3 A9 carries composed é, distinct from 06 03 65 CC 81. Overlong UTF-8 or arbitrary invalid octets fail instead of replacement-character normalization.

#### TYPE-PRI-007

**Primitive Bytes.** [Owning companion](../../crates/samueldb-types/src/scalar.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** G1-V opaque octet sequence CV1 07, byte-exact including empty. Not arbitrary Text and not an implied application record or media descriptor.
- **Equality, ordering or permitted operation:** Same-domain equality over payload. Eligible Bytes key comparator is unsigned byte-lex; inspection/transfer as opaque bytes cannot call application decoders.
- **Validation and refusal:** 07 00 is empty; 07 01 00 is one zero byte and distinct. Valid 07 01 FF does not satisfy a Text descriptor; malformed declared length refuses before publication.

#### TYPE-PRI-008

**Primitive Missing or omitted field.** [Owning companion](../../crates/samueldb-model/src/relational/row.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** No logical scalar type or CV1 tag in G1-V: missing row/slot/lookup is structural absence and omitted full-row field is invalid even when declared nullable.
- **Equality, ordering or permitted operation:** No independently comparable stored value. Admitted row absence is an authorized result shape, distinct from explicit nullable Null, denied access and malformed partial row.
- **Validation and refusal:** In a two-field full row, supply key and omit nullable price: refuse the row, not normalize to Null. Authorized absent key may return NotFound; unrelated scope refusal must not manufacture it.

#### TYPE-PRI-009

**Primitive Nullable field qualifier.** [Owning companion](../../crates/samueldb-schema/src/field.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Descriptor constraint on a named scalar field and full-row slot, not a second Scalar type, Rust nullable ABI or separate CV1 tag. Only explicitly permitted Null may occupy that required slot.
- **Equality, ordering or permitted operation:** Validate declared type or explicit Null according to exact schema revision; do not infer other values or ordering. Field changes remain schema decisions independent of codec normalization.
- **Validation and refusal:** Nullable Decimal price accepts explicit 00 00 in position; Text at that slot and a missing price both refuse even if decoder can structurally parse other fields.

#### TYPE-PRI-010

**Primitive Integer key.** [Owning companion](../../crates/samueldb-index-api/src/index_key.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Projection/admission of canonical Integer value as exact declared key type, not a separate IntegerKey value tag. G1-V inherits signed numeric key comparison from D1C typed row rules.
- **Equality, ordering or permitted operation:** Order −1<2<256 by value, not frame octets. Restrict range, point lookup and row key identity to exact declared domain and current descriptor.
- **Validation and refusal:** Wide 9007199254740993 cannot match earlier adjacent Integer or same displayed Text. Reject Text key binding and no opportunistic raw-byte comparator.

#### TYPE-PRI-011

**Primitive Text key.** [Owning companion](../../crates/samueldb-index-api/src/index_key.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** First typed profile Text key is exact valid UTF-8 spelling and declared byte-lex payload comparison, with no added key encoding tag or normalization step.
- **Equality, ordering or permitted operation:** Compare unsigned UTF-8 payload lexicographically; raw full-frame order, host locale/default and length order must not replace declared typed comparator.
- **Validation and refusal:** Payload aa before z despite different framed lengths. Composed é and decomposed e+acute remain distinct; fail invalid UTF-8 or descriptor mismatch before opening scan.

#### TYPE-PRI-012

**Primitive Bytes key.** [Owning companion](../../crates/samueldb-index-api/src/index_key.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Projection of opaque Bytes payload under exact declared typed key descriptor, independent of complete frame bytes or any human-readable Text interpretation.
- **Equality, ordering or permitted operation:** Unsigned byte-lex comparison, shorter prefix first; use matching endpoint type/bounds. No numeric endian interpretation or automatic Text conversion.
- **Validation and refusal:** []< [00]< [00,FF]< [FF]; attempt Text formerly holding same ASCII bytes refuses as wrong domain.

#### TYPE-PRI-013

**Primitive Fixed unsigned export view U32.** [Owning companion](../../crates/samueldb-numeric/src/conversion.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Interop projection only; when expressly qualified, exact Integer 0..2^32−1 can be carried in named unsigned 32-bit view. External width/order belongs to separately declared carrier, not new CV1 tag, storage type or G1-V implicit cast.
- **Equality, ordering or permitted operation:** Compare value only under admitted checked conversion; external octets/padding are not a comparator. Conversion to narrower host domain refuses rather than wrapping or truncating.
- **Validation and refusal:** 0 and 4294967295 fit, −1 and 4294967296 refuse under qualified view. Absence of registered carrier reports Unsupported and leaves canonical Integer unchanged.

#### TYPE-PRI-014

**Primitive Fixed unsigned export view U64.** [Owning companion](../../crates/samueldb-numeric/src/conversion.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Interop projection with explicit descriptor 0..2^64−1, gated by exact carrier. Independent archive/wire u64 metadata, where separately specified, never becomes a database-wide Integer domain limit.
- **Equality, ordering or permitted operation:** Preserve exact value only under checked conversion and explicit byte-order descriptor; no host JSON float substitute or unchecked reinterpretation.
- **Validation and refusal:** 18446744073709551615 fits, next integer and negative fail; same exact CV1 Integer can remain admitted when fixed carrier cannot carry it.

#### TYPE-PRI-015

**Primitive Fixed signed export view I32.** [Owning companion](../../crates/samueldb-numeric/src/conversion.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Checked projection of exact Integer in [−2^31,2^31−1] to qualified named signed 32-bit carrier; no new CV1 tag and no assumption about external wire signed encoding without registered definition.
- **Equality, ordering or permitted operation:** Within admitted carrier preserve exact integer identity and signed numerical order; wrapping to positive or truncating high bits is refusal territory.
- **Validation and refusal:** −2147483648 fits while −2147483649 and 2147483648 fail. Unknown carrier signedness/byte order despite payload width must refuse rather than guess.

#### TYPE-PRI-016

**Primitive Fixed signed export view I64.** [Owning companion](../../crates/samueldb-numeric/src/conversion.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Checked projection of exact Integer in [−2^63,2^63−1] to explicit qualified signed carrier. Host word size is not database semantics and does not impose this range on stored Integer.
- **Equality, ordering or permitted operation:** Admitted export/import pair must preserve exact value/sign. No reinterpretation of negative bit patterns as unsigned or saturation.
- **Validation and refusal:** −9223372036854775808 and 9223372036854775807 are boundary positives; greater or smaller values refuse under this carrier and remain exact Integers in their admitted source domain.

#### TYPE-PRI-017

**Primitive Native size/index view.** [Owning companion](../../crates/samueldb-platform/src/platform.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Host allocation/index/span adapter capability, not a user scalar or universal ceiling. Width and conversion preconditions derive from qualified platform and exact owner purpose.
- **Equality, ordering or permitted operation:** Checked nonnegative fitting conversion only after checked grant/span; byte size is not value equality or numerical magnitude proof. Never allocate based solely on declared wire size.
- **Validation and refusal:** A span valid as exact Integer or bounded wire length but unrepresentable by selected host index refuses allocation/admission; no truncation, fake emptiness or change to stored value.

#### TYPE-PRI-018

**Primitive Explicit external byte-order view.** [Owning companion](../../crates/samueldb-platform/src/processor.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Physical/interop representation capability only. Host endian order does not alter canonical CV1 magnitude order or typed equality; named optional carrier must specify exact byte order and fixed width.
- **Equality, ordering or permitted operation:** Compare semantically by independently admitted exact values after checked decode, not native byte cast or wire-order comparator.
- **Validation and refusal:** Synthetic opposite-endian hosts decode CV1 positive 256 as same Integer; an unregistered little/big-endian fixed-field projection refuses rather than guessing from host.

#### TYPE-PRI-019

**Primitive Text normalization projection.** [Owning companion](../../crates/samueldb-types/src/scalar.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** No normalization is part of canonical G1-V Text. A later separately qualified transform is an explicit projection with its own version, scope and source provenance; does not mint a new CV1 scalar tag.
- **Equality, ordering or permitted operation:** Raw exact Text equality remains unchanged despite a projection or separately qualified comparator; transformed payload cannot silently replace original bytes under an identity-preserving result claim.
- **Validation and refusal:** Composed/decomposed é spellings retain original identities; a transform requesting normalization without explicit qualification refuses or remains raw only when caller requested raw.

#### TYPE-PRI-020

**Primitive Text collation qualifier.** [Owning companion](../../crates/samueldb-types/src/type_descriptor.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Collation is versioned comparison semantics on typed Text, not storage normalization or an independent scalar type. Base key comparator raw UTF-8; any later collation is independently qualified and pinned in descriptor/order context.
- **Equality, ordering or permitted operation:** Declared comparator controls equality/order only in its named scope; byte identity, typed canonical encoding and wire frame order remain separately distinct. No default host locale.
- **Validation and refusal:** Reverse or alternate admitted comparator changes order only under explicit qualified schema/plan. Missing version or different descriptor on continuation refuses instead of rebinding to locale or byte order.

#### TYPE-PRI-021

**Primitive Full-row sequence envelope.** [Owning companion](../../crates/samueldb-model/src/relational/row.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** G1-V CV1 tag 08 admitted here as descriptor-bound full ordered row of qualified scalar slots, not a permission for free-standing arbitrary composite values. Field identity/order and nullability governed by pinned descriptor.
- **Equality, ordering or permitted operation:** Compare declared fields within own domains where authorized; no numeric ordering of complete row bytes. Full row and separate canonical primary key must agree under qualified profile.
- **Validation and refusal:** Exactly required ordered slots encode; absent/surplus/wrong type or mismatch of separately supplied key against canonical row primary field refuses. Arbitrary nested sequence capability remains opt-in.

### Exact and optional advanced numerics (24)

#### TYPE-NUM-001

**Integer.** [Owning companion](../../crates/samueldb-numeric/src/bigint.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** G1-V exact arbitrary signed Integer; normalized sign and little-endian base-2^32 magnitude limbs.
- **Equality, ordering or permitted operation:** Compare sign, limb count and high limbs; exact bounded add, multiply and quotient/remainder.
- **Validation and refusal:** 2^96 has [0,0,0,1]; negative zero cannot remain a second mathematical value.

#### TYPE-NUM-002

**SignedFixedWidthIntegerAlias.** [Owning companion](../../crates/samueldb-types/src/scalar.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Descriptor-level exact Integer alias with explicitly declared signed width, not an enabled standalone tag or additional G1-V slot type.
- **Equality, ordering or permitted operation:** Use exact Integer order within admitted bounds; reject overflow before conversion, never machine wrap.
- **Validation and refusal:** For a proposed signed 8-bit descriptor admit -128 and 127; refuse 128. No native alias claim without descriptor admission.

#### TYPE-NUM-003

**UnsignedFixedWidthIntegerAlias.** [Owning companion](../../crates/samueldb-types/src/scalar.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Descriptor-level nonnegative Integer domain with explicit width; not a machine-dependent carrier or a G1-V tag.
- **Equality, ordering or permitted operation:** Use exact Integer order, test nonnegative and at most 2^w-1 for the bound admitted by descriptor.
- **Validation and refusal:** For a proposed unsigned 8-bit descriptor admit 255; refuse -1 and 256, not truncate.

#### TYPE-NUM-004

**Decimal.** [Owning companion](../../crates/samueldb-numeric/src/bigdecimal.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** G1-V exact normalized coefficient times ten to arbitrary signed exponent.
- **Equality, ordering or permitted operation:** Remove factors of ten; compare adjusted exponent and coefficient digits, no implicit float or scale equality.
- **Validation and refusal:** (1200,-2) normalizes to (12,0); canonical zero has no nonzero exponent.

#### TYPE-NUM-005

**DecimalWithPresentationScale.** [Owning companion](../../crates/samueldb-numeric/src/precision.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional presentation annotation outside canonical Decimal equality and bytes; policy-bound metadata, not a G1-V scalar tag or required D1C retained display.
- **Equality, ordering or permitted operation:** Preserve exact value and requested signed scale separately only at supported boundaries.
- **Validation and refusal:** 12.3450 is (12345,-3) with requested scale 4; canonical pair alone cannot recover 4.

#### TYPE-NUM-006

**DecimalAtExplicitQuantum.** [Owning companion](../../crates/samueldb-numeric/src/rounding.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional numeric operation result, not a storage cast or fixed-scale scalar tag; exact value plus relevant named rounding status.
- **Equality, ordering or permitted operation:** One rounding step at explicit quantum and named mode; canonicalize numeric result independently of quantum.
- **Validation and refusal:** 2.5→2 at exponent 0 with HalfEven and both Inexact/Rounded; unqualified mode or grant cannot silently default.

#### TYPE-NUM-007

**Rational.** [Owning companion](../../crates/samueldb-numeric/src/bigrational.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** G1-V exact signed Integer numerator and positive Integer denominator, reduced with canonical 0/1.
- **Equality, ordering or permitted operation:** Exact order by qualified cross-products; ordinary reduction and cross cancellation do not approximate.
- **Validation and refusal:** (-6,-8) reduces to (3,4); 0/0 refuses InvalidValue when admitted.

#### TYPE-NUM-008

**TerminatingDecimalRationalView.** [Owning companion](../../crates/samueldb-numeric/src/conversion.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Named exact conversion of reduced Rational with only 2 and 5 factors in denominator, not a subtype tag.
- **Equality, ordering or permitted operation:** Conversion may produce exact Decimal; input and output type identities remain distinct.
- **Validation and refusal:** 7/40→(175,-3); 7/12 refuses NonTerminating only after proving residual 3, otherwise ResourceExhausted.

#### TYPE-NUM-009

**FiniteRoundedBinaryFloat.** [Owning companion](../../crates/samueldb-numeric/src/bigfloat.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** P003 candidate, finite dyadic sign, odd positive significand and exponent under pinned precision and exponent contexts.
- **Equality, ordering or permitted operation:** Evaluate exact rational then round once; explicit context, no implicit Decimal promotion or special infinities.
- **Validation and refusal:** p=3 HalfEven 9/8→1; context overflow and unsupported NaN refuse rather than saturate.

#### TYPE-NUM-010

**FiniteBinaryFloatZero.** [Owning companion](../../crates/samueldb-numeric/src/bigfloat.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** P003 unique unsigned zero; separate semantic case of the proposed finite family, no independent tag.
- **Equality, ordering or permitted operation:** Arithmetic may produce zero, but under-minimum nonzero is refusal, not measured zero by flushing.
- **Validation and refusal:** Subtraction of equal admitted 1 values produces canonical zero; alternate negative-zero representation refuses.

#### TYPE-NUM-011

**ExactCrossTypeNumericProjection.** [Owning companion](../../crates/samueldb-numeric/src/comparison.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** P009 candidate comparison role only, projecting admitted finite Integer/Decimal/Rational/dyadic to canonical rational mathematical value.
- **Equality, ordering or permitted operation:** Exact rational equality does not imply tagged value, key or cast equivalence; no complex projection by default.
- **Validation and refusal:** Decimal 0.1 < 3602879701896397×2^-55; denied exact work yields no order.

#### TYPE-NUM-012

**ExactComplexRational.** [Owning companion](../../crates/samueldb-numeric/src/complex.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** P004 candidate ordered pair of canonical Rational real and imaginary components.
- **Equality, ordering or permitted operation:** Component equality; exact arithmetic, conjugate and squared norm, no default total numerical order.
- **Validation and refusal:** (1+i)/(1-i)=i; zero divisor or implicit nonreal narrowing refuses.

#### TYPE-NUM-013

**FiniteExactInterval.** [Owning companion](../../crates/samueldb-numeric/src/interval.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** N-INTERVAL1 candidate empty or two finite exact rational endpoints with inclusion flags.
- **Equality, ordering or permitted operation:** Membership and set intersections exact; not default ordered scalar; hull separately named.
- **Validation and refusal:** [0,1)∩[1,2] is Empty; [1,2] divided by (0,1] refuses unbounded result in finite scope.

#### TYPE-NUM-014

**UnboundedExactInterval.** [Owning companion](../../crates/samueldb-numeric/src/interval.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** P001 candidate adds directed open infinite endpoint limits, not scalar infinities.
- **Equality, ordering or permitted operation:** Bounds compare in extended endpoint order; no pruning by finite approximation.
- **Validation and refusal:** [1,2] divided by (0,1] yields [1,+∞); a closed infinite endpoint refuses.

#### TYPE-NUM-015

**ExactDisjointIntervalSet.** [Owning companion](../../crates/samueldb-numeric/src/interval.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** P002 candidate normalized sorted components under selected endpoint edition; no duplicate or mergeable pieces.
- **Equality, ordering or permitted operation:** Union/difference exact, merge only when shared boundary is present; hull is not equivalent.
- **Validation and refusal:** [0,2] minus {1} yields [0,1) and (1,2]; component-budget exhaustion does not return hull.

#### TYPE-NUM-016

**CanonicalSymbolicExpression.** [Owning companion](../../crates/samueldb-numeric/src/symbolic.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** P005 candidate canonical inert expression graph; not an exact scalar or permission to evaluate.
- **Equality, ordering or permitted operation:** Structural identity under admitted canonicalization rules, not universal equivalence proof.
- **Validation and refusal:** A validated literal leaf does not run a function; refuse cycle or unsupported node rather than evaluating or guessing equivalence.

#### TYPE-NUM-017

**ExactRationalForwardDerivative.** [Owning companion](../../crates/samueldb-numeric/src/expression.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** P006 candidate named exact forward evaluation result, not independent storage tag.
- **Equality, ordering or permitted operation:** Operate under approved Rational identities and derivative rules only.
- **Validation and refusal:** For f(x)=x*x at x=3 expect value 9 and derivative 6; a domain-invalid division refuses whole result.

#### TYPE-NUM-018

**LinearQuantity.** [Owning companion](../../crates/samueldb-numeric/src/units.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Proposed exact Rational and immutable versioned LinearQuantity unit reference/class; scale >0, no offset.
- **Equality, ordering or permitted operation:** Dimension and common reference check precede exact conversion, with no symbol-based identity.
- **Validation and refusal:** 100 cm equals 1 m after named conversion; metres-to-seconds refuses.

#### TYPE-NUM-019

**AffinePoint.** [Owning companion](../../crates/samueldb-numeric/src/units.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Proposed exact Rational point plus versioned affine descriptor with scale/reference/offset.
- **Equality, ordering or permitted operation:** Compare through same reference; point minus point yields displacement and point plus displacement yields point.
- **Validation and refusal:** 0 Celsius→273.15 K as point; point plus point refuses.

#### TYPE-NUM-020

**LinearDisplacement.** [Owning companion](../../crates/samueldb-numeric/src/units.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Proposed exact Rational displacement under compatible dimension/reference; use scale without point offset.
- **Equality, ordering or permitted operation:** Conversion and compatible addition follow exact linear arithmetic.
- **Validation and refusal:** 10 Celsius degrees of displacement→10 K displacement; applying 273.15 offset fails.

#### TYPE-NUM-021

**DimensionVector.** [Owning companion](../../crates/samueldb-numeric/src/units.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** P008 candidate finite sparse vector of nonzero exact signed Integer exponents ordered by immutable scoped 16-octet dimension IDs; not a G1-V scalar.
- **Equality, ordering or permitted operation:** Compare bound dimension identity; combine by merging ordered IDs, adding/subtracting exponents and removing zero sums.
- **Validation and refusal:** Length multiplied by inverse Length produces the empty dimensionless vector; reject duplicate IDs, and unknown IDs fail semantic evaluation.

#### TYPE-NUM-022

**MeasuredQuantityWithContext.** [Owning companion](../../crates/samueldb-numeric/src/measurement_context.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Candidate measured value binds measurement/calibration context separately from naked Rational or Decimal.
- **Equality, ordering or permitted operation:** Preserve pinned descriptor/provenance and exact conversion where explicitly admitted; no heuristic comparison across contexts.
- **Validation and refusal:** 0 input under approved identity calibration stays 0 with context; no calibrated interpretation with unknown revision.

#### TYPE-NUM-023

**CurrencyAmountRecord.** [Owning companion](../../crates/samueldb-types/src/record.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Application candidate built from exact Decimal amount, authoritative currency identity and any separately agreed scale/metadata; no native Money tag or finance authority.
- **Equality, ordering or permitted operation:** Compare amounts only under same authorized currency semantics; cross-currency operations and posting rules are consumer-owned.
- **Validation and refusal:** 0.10+0.20 same currency gives exact Decimal 0.30 mathematically; missing currency cannot be inferred from magnitude.

#### TYPE-NUM-024

**AllocationRatio.** [Owning companion](../../crates/samueldb-numeric/src/bigrational.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Application candidate using exact Rational for proportional allocation; G1-V admits Rational carrier, not policy for monetary allocation.
- **Equality, ordering or permitted operation:** Exact ratio arithmetic leaves rounding and ledger posting to respective consumer.
- **Validation and refusal:** 1/3 times 3=1 exactly; no silent conversion to posted currency minor units or inferred residual.

### Temporal, identity, references and geometry (21)

#### TYPE-TIM-001

**Instant.** [Owning companion](../../crates/samueldb-types/src/temporal_context.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Later F68/G6 temporal context: signed exact epoch count with explicit time scale and precision/resolution; no ambient wall-clock inference and no initial CV1 tag.
- **Equality, ordering or permitted operation:** Compare on same qualified exact axis or via explicitly proven exact conversion. Preserve original precision independent of instant equality; compare never forces rounding.
- **Validation and refusal:** One reference tick before epoch sorts before epoch in same context; equal-looking tick count on absent/different scale refuses comparison. No G1-V/D1C timestamp admission inferred.

#### TYPE-TIM-002

**CivilDate.** [Owning companion](../../crates/samueldb-types/src/temporal_context.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Later F68 declared-civil Gregorian subset, validated year/month/day with named calendar rules; no UTC epoch or implicit instant.
- **Equality, ordering or permitted operation:** Compare calendar order in qualified compatible context and allow explicit calendar-day operations; conversion to an instant needs time and zone/rule context.
- **Validation and refusal:** Gregorian 2024-02-29 valid, 2023-02-29 invalid. Midnight offset is not part of a date; naked date cannot manufacture an instant.

#### TYPE-TIM-003

**OrdinalDate.** [Owning companion](../../crates/samueldb-types/src/temporal_context.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Later F68 explicitly distinct ordinal calendar date; use year and validated day-of-year under admitted calendar. No assigned wire tag.
- **Equality, ordering or permitted operation:** Order by qualified year/day in same calendar. Conversion to CivilDate is explicit and verified by pinned rules, not raw Identity equality.
- **Validation and refusal:** Gregorian year 2024 day 60 converts to Feb 29; 2023 day 366 refuses. A tagged ordinal does not become Gregorian month/day by matching integers.

#### TYPE-TIM-004

**CivilTime.** [Owning companion](../../crates/samueldb-types/src/temporal_context.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Later F68 local time-of-day with declared precision; no instant, zone default or assumed date; v1 rejects leap-second syntax absent separately qualified rules.
- **Equality, ordering or permitted operation:** Compare local day position only under eligible civil context. Elapsed duration across days or zones requires explicitly resolved date and zone; stored precision remains separate.
- **Validation and refusal:** Same-context 01:30 precedes 02:00, but 01:30 alone provides no DST fold or UTC value. Reject :60 in first stated temporal subset.

#### TYPE-TIM-005

**ZonedCivilDateTime.** [Owning companion](../../crates/samueldb-types/src/temporal_context.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Later F68 composite native semantic representation of civil date/time plus declared IANA zone, pinned rules version and verified offset/fold where applicable; no implied encoding tag.
- **Equality, ordering or permitted operation:** Resolve to Instant only through named rules and explicit ambiguity handling. Equal resolved instant does not erase original civil/precision/zone evidence; order actual occurrence only after correct resolution.
- **Validation and refusal:** Repeated 01:30 fall fold yields distinct qualified instants with explicit fold. Missing fold or spring gap refuses rather than silently shift, and missing rule version cannot use latest.

#### TYPE-TIM-006

**ElapsedDuration.** [Owning companion](../../crates/samueldb-types/src/temporal_context.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Later F68 exact signed integer count in declared unit; SDL-TS1 narrower compatible exact integral axis duration for strictly positive bucket widths.
- **Equality, ordering or permitted operation:** Compare same precise unit or explicitly lossless unit conversion. Addition to timeline needs approved axis; a valid duration can be invalid as bucket width.
- **Validation and refusal:** Zero may be a duration but TS1 width zero refuses; 86400 exact seconds does not automatically equal a civil-calendar day across a DST transition.

#### TYPE-TIM-007

**CalendarRelativeSpan.** [Owning companion](../../crates/samueldb-types/src/temporal_context.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Later separately qualified calendar-relative span candidate, semantically tagged apart from elapsed duration; no global component encoding promised.
- **Equality, ordering or permitted operation:** Apply to explicit civil date/time and pinned calendar/zone interpretation where relevant. No general total ordering or conversion to seconds without start/context and qualified rule.
- **Validation and refusal:** Compare applying one day across DST versus adding 86400 seconds; results may differ. Month-end adjustment without admitted policy refuses instead of silently choosing rollover/clamp.

#### TYPE-TIM-008

**CalendarRuleContext.** [Owning companion](../../crates/samueldb-types/src/temporal_context.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Later F68 versioned user/operator business/fiscal calendar identity with effective range and explicit holidays/closures/source scope, not a built-in territory default.
- **Equality, ordering or permitted operation:** Match context by exact scope, identity and version; evaluate explicit day classification in defined coverage. Identical display label or territory cannot establish rule equality.
- **Validation and refusal:** Same 'workday' label under revisions A/B with distinct closure facts is not equivalent. Unknown future holiday coverage yields incomplete rules or separately labelled candidate forecast only.

#### TYPE-TIM-009

**RecurrenceOccurrence.** [Owning companion](../../crates/samueldb-types/src/temporal_context.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Later F68 recurrence subset with explicit local rule/evaluator version, interval semantics and stable occurrence identity bound to validated resolved instant; no claimed RFC-wide compatibility.
- **Equality, ordering or permitted operation:** Enumerate bounded approved ranges, distinguish logical recurrence identity from resolved occurrence ordering; changed rule version produces new plan, never mutates prior commitment.
- **Validation and refusal:** Re-evaluating an accepted old occurrence under newer zone rules does not update its stored instant. Exceeding bounded enumeration or unbound version refuses rather than truncating as complete.

#### TYPE-TIM-010

**EventAxisTick.** [Owning companion](../../crates/samueldb-model/src/timeseries/timestamp.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional SDL-TS1 exact event-time integral tick in one named axis/version. Not inherently UTC, recorded commit or ingest time; no first-profile wire tag implied.
- **Equality, ordering or permitted operation:** Order by exact signed tick only within compatible declared axis. Use required explicit origin/filter bounds and compatible duration; don't coerce from text or another axis.
- **Validation and refusal:** Same tick 12 under axes A and B is incomparable by default. Negative tick event remains valid if admitted; do not truncate mathematical floor bucketing toward zero.

#### TYPE-TIM-011

**TimeBucketWindow.** [Owning companion](../../crates/samueldb-model/src/timeseries/window.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional SDL-TS1 finite half-open value with named axis, exact origin and positive integral width, clipped selection boundaries retained separately where applicable.
- **Equality, ordering or permitted operation:** Use exact origins and floor division for deterministic bucketing; include lower endpoint, exclude upper. Compare coverage only for same qualified axis/policy and scope.
- **Validation and refusal:** With origin 0 width 10, tick -1 belongs to [-10,0), tick 0 to [0,10). Reversed bounds or incompatible units/axis refuse; no missing observed range treated as complete empty.

#### TYPE-TIM-012

**ValidTimeInterval.** [Owning companion](../../crates/samueldb-model/src/temporal_relationship.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Later bitemporal model candidate with scoped declared CivilDate or Instant endpoints, pinned context as required; half-open for named candidate, infinity only if explicit supported.
- **Equality, ordering or permitted operation:** Compare predicates/intersect only compatible valid-time domains and authorized coherent recorded cut. Validity is not ingestion time or record ordering.
- **Validation and refusal:** At valid endpoint t=end a fact in [start,end) is excluded even if recorded and retained. Wrong calendar or unavailable required history refuses empty-result shortcut.

#### TYPE-TIM-013

**RecordedCommitCoordinate.** [Owning companion](../../crates/samueldb-types/src/temporal_context.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Qualified typed history coordinate within exact authoritative lineage/cut and declared epoch context; no clock reading, sortable universal timestamp or network event ID.
- **Equality, ordering or permitted operation:** Order only within eligible same lineage/authority; recorded-through history may select committed visible versions where qualified, independently of valid-time filter.
- **Validation and refusal:** Commit number 18 on unrelated fork is not comparable to original 18; matching wall clock or row digest doesn't requalify lineage. H1 wall-clock search not implied.

#### TYPE-TIM-014

**TypeId.** [Owning companion](../../crates/samueldb-types/src/type_id.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Scoped registered stable TypeId, with version checked separately; raw width follows selected registry/transport only, no extra tag introduced.
- **Equality, ordering or permitted operation:** Exact identity equality under admitted registry domain; name alias, display equality and structural resemblance do not grant same applicability. No globally meaningful sort order implied.
- **Validation and refusal:** A renamed registered type with identical scoped TypeId retains identity; same label for different scoped TypeId refuses typed interpretation.

#### TYPE-TIM-015

**TypeVersion.** [Owning companion](../../crates/samueldb-types/src/type_version.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Version tied to registry identity and nominated semantics; canonical transport version only where a qualified format defines it, no universal compatibility from integers.
- **Equality, ordering or permitted operation:** Version equality is distinct from allowed compatibility; greater version does not imply backward compatibility or availability of an exact converter.
- **Validation and refusal:** Known registered version 1 and independently unsupported required version 2 under same TypeId must not share decoder or silently fall back to 1.

#### TYPE-TIM-016

**ModelObjectIdentity.** [Owning companion](../../crates/samueldb-model/src/model_id.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Dedicated typed logical identity with authorized store/tenant/model domain and incarnation as required by owner; not display name, provider handle or file address.
- **Equality, ordering or permitted operation:** Resolve/equality only under exact authorized scope. Same raw bytes in independently scoped objects do not establish authority, and no identity ordering used as logical key order.
- **Validation and refusal:** Open object ID from another store with matching bytes and schema refuses wrong-scope lookup without revealing object existence.

#### TYPE-TIM-017

**LogicalReference.** [Owning companion](../../crates/samueldb-types/src/reference.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Later authorized logical-reference type carries target class, scoped stable logical identity and pinned context as applicable; not authority capability, copied value or host pointer.
- **Equality, ordering or permitted operation:** Reference equality stays typed/scoped; resolve under authorized target snapshot, dangling admissibility set explicitly. Do not compare identity to evidence digest or graph ordering without declared rule.
- **Validation and refusal:** Same target bytes plus different tenant/class cannot resolve. Missing target may be dangling only in opted-in policy, not synthesized NULL or valid empty traversal by default.

#### TYPE-TIM-018

**PlanarCoordinate.** [Owning companion](../../crates/samueldb-model/src/spatial/coordinate.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional SDL-SP1 component or exact coordinate context in homogeneous Integer/Decimal/Rational with declared Cartesian frame/version, axis order and qualified units; no IEEE float or geodesic assumption.
- **Equality, ordering or permitted operation:** Compare components only within admitted descriptor/type; no implicit CRS mapping, unit promotion, coordinate swapping or global longitude semantics.
- **Validation and refusal:** Coordinate numbers (1,2) under unrelated frame/axis version are incompatible; do not interpret them as latitude/longitude or perform implicit reprojection.

#### TYPE-TIM-019

**PlanarPoint.** [Owning companion](../../crates/samueldb-model/src/spatial/geometry.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional SDL-SP1 exact ordered x/y pair in declared planar space. Geometry output/serialization is separately qualified from admitting a stored point predicate.
- **Equality, ordering or permitted operation:** Coordinate-specific equality in same typed descriptor; under supported predicates test closed rectangle intersection/containment; no automatic total order over geometries or point distance mode.
- **Validation and refusal:** Point on exact query rectangle boundary intersects and is contained under closed semantics. Mismatched units or incorrect homogeneous coordinate type refuses before scan.

#### TYPE-TIM-020

**ClosedPlanarRectangle.** [Owning companion](../../crates/samueldb-model/src/spatial/geometry.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional SDL-SP1 required exact xmin/ymin/xmax/ymax ranges in same declared planar space and qualified homogeneous numeric domain; strict per-axis min less than max.
- **Equality, ordering or permitted operation:** Closed extents include touching boundaries; use existing exact same-space predicates and no geometry-to-integer sorting. Envelopes alone do not supply later arbitrary topology truth.
- **Validation and refusal:** Two admitted rectangles sharing one closed edge intersect. xmin=xmax, reversed dimensions or guessed CRS/unit before scan refuses rather than expanding a degeneracy.

#### TYPE-TIM-021

**PlanarPolygon.** [Owning companion](../../crates/samueldb-model/src/spatial/geometry.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Later F78 planar 2D same-CRS geometry candidate, simple validated outer ring and optional valid holes; not admitted SDL-SP1 and no fixed wire tag.
- **Equality, ordering or permitted operation:** Validate exact ring/coordinate/descriptor semantics and robust exact admitted predicates; boundary, covers and strict contains are distinct. Do not promise universal shape equivalence or arbitrary geography.
- **Validation and refusal:** Self-crossing bow-tie or hole outside outer ring refuses, while point in admitted hole differs from interior. Geographic antimeridian, ellipsoidal metrics or unsupported robust predicate profile remain separately qualified.

### Structured, document and graph types (21)

#### TYPE-STR-001

**FixedLayoutRow.** [Owning companion](../../crates/samueldb-model/src/relational/row.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** G1-V and separately synthetic D1C typed relation slot sequence under exact immutable owning descriptor; row order is descriptor creation order and carries one complete value per slot
- **Equality, ordering or permitted operation:** Compare or project declared typed cells only through admitted operations; primary-key equality is separate exact canonical declared field identity, not arbitrary row comparison
- **Validation and refusal:** Row (Integer 2, explicit Null in nullable field) qualifies; omitted or extra slot, Decimal primary alias or incorrect field order refuses rather than inferring defaults.

#### TYPE-STR-002

**CanonicalSequence.** [Owning companion](../../crates/samueldb-encoding/src/composite_encoding.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Wider CV1 design defines ordered structured sequence; base G1-V admits only its exact known row-slot use, not arbitrary public nested sequences
- **Equality, ordering or permitted operation:** Preserve multiplicity and positional identity; no general sequence ordering or text-coercion inferred from encoded frame order
- **Validation and refusal:** Sequence [1,1,2] remains distinct from [1,2] and [2,1,1]; wrong cardinality or unapproved nested use refuses at typed profile boundary.

#### TYPE-STR-003

**HomogeneousArray.** [Owning companion](../../crates/samueldb-types/src/array.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Separately qualified typed composite containing an ordered finite admitted extent of cells under one element descriptor; not a default G1-V row/value capability
- **Equality, ordering or permitted operation:** Preserve occurrence and order; allowed lookup by validated index, structural equality only if element equality and descriptor are qualified; no automatic set or tuple interpretation
- **Validation and refusal:** Array [a,a,b] has two a occurrences; invalid index, wrong element type or unchecked declared extent refuses before access/allocation.

#### TYPE-STR-004

**PositionalTuple.** [Owning companion](../../crates/samueldb-types/src/composite.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Composite design candidate for fixed arity ordered independently declared slot descriptors; not automatically the G1-V relation-row API or arbitrary portable CV1 permission
- **Equality, ordering or permitted operation:** Equality requires qualified slot-by-slot equality in same ordered descriptor, no default total order or name lookup; typeless coercions refused
- **Validation and refusal:** Tuple (Text A,Integer 1) and (Integer 1,Text A) differ by roles even if some outputs print alike; wrong arity fails rather than inferring a slot.

#### TYPE-STR-005

**TypedMap.** [Owning companion](../../crates/samueldb-types/src/map.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Separately qualified key/value structural type with descriptor-bound key identity; admitted representation enforces unique canonical key roles, not provider host hashing semantics
- **Equality, ordering or permitted operation:** Map equality, where qualified, is by admitted key/value pairs, not insertion order; hash collision does not establish key equality and map itself has no default logical order
- **Validation and refusal:** Inserting same canonical key twice into a canonical fixture refuses duplicate representation; display-equal keys of inaccessible/wrong type are not implicitly normalized.

#### TYPE-STR-006

**DocumentObject.** [Owning companion](../../crates/samueldb-model/src/document/document.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional SDL-D1 authorized logical object uses exact UTF-8 member spelling and a versioned dynamic or validated descriptor, preserving present typed Null; not G1-V arbitrary structured storage
- **Equality, ordering or permitted operation:** Qualified access by typed Member, power of scope and version governs projection; identical serialized text or property set supplies neither full scope nor generic order
- **Validation and refusal:** An object with member "0" differs from an array with an index 0; duplicated exact member in a required unique canonical representation refuses, as does unauthorized requested path.

#### TYPE-STR-007

**DocumentArray.** [Owning companion](../../crates/samueldb-model/src/document/path.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional SDL-D1 nested ordered array role at a bound document revision; indexes are unsigned and role-tagged, not object member spellings or filesystem paths
- **Equality, ordering or permitted operation:** Path selection observes exact extent/slot and element presence; no wildcard, negative indexes, arbitrary slice or dynamic coercion in initial profile
- **Validation and refusal:** For [A,Null], Index(1) finds explicit Null, Member("1") is not a slot lookup, out-of-range follows only the profile's declared path behavior and never creates an element.

#### TYPE-STR-008

**NamedTypedRecord.** [Owning companion](../../crates/samueldb-types/src/record.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Versioned structured type with admitted stable field roles and named descriptor; first local full typed relation row is a narrower ordered slot case, not arbitrary record extension support
- **Equality, ordering or permitted operation:** Resolve by stable role not display ordinal; qualified structural comparison uses declared field semantics; unknown/default behavior not inferred from missing values
- **Validation and refusal:** Rename preserving ID can apply only in qualified evolution, while copy of identical display name backed by different ID fails original binding rather than silently routing its old field.

#### TYPE-STR-009

**TaggedUnion.** [Owning companion](../../crates/samueldb-types/src/composite.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Separately qualified composite design candidate, with immutable discriminant identity and exact role-specific payload descriptor; no newly assigned codec tag or automatic G1-V support
- **Equality, ordering or permitted operation:** Select only the explicitly declared branch; if equality exists it compares discriminator then branch-qualified payload; do not compare by overlapping rendered values or try alternate branch on failure
- **Validation and refusal:** Branches A(Integer 1) and B(Integer 1) remain distinguishable; undeclared discriminant or payload inconsistent with selected branch refuses before use.

#### TYPE-STR-010

**OptionalValue.** [Owning companion](../../crates/samueldb-types/src/optional.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Qualified typed presence/absence carrier separate from nullable field and document Missing; ordinary G1-V full row still requires all declared slots
- **Equality, ordering or permitted operation:** An absent optional arm does not equal explicit Null or present value; no automatically propagated null or default without descriptor rule
- **Validation and refusal:** None and Some(allowed typed Null) remain distinct if that nesting is admitted; unregistered nested arm or attempts to justify an omitted G1-V slot by optional encoding refuse.

#### TYPE-STR-011

**ExplicitNull.** [Owning companion](../../crates/samueldb-types/src/scalar.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** G1-V/CV1 scoped explicit Null in an authorized nullable relation slot; not a valid typed primary key or standalone nonnullable first-slice KV value
- **Equality, ordering or permitted operation:** Qualified SQL0 uses explicit Null with IS NULL and ordinary typed comparison UNKNOWN; no generic Null order across all types, no coercion to zero or empty payload
- **Validation and refusal:** Nullable amount supplied Null qualifies where scope admits; absent slot, a Null primary key, or Null silently reinterpreted as missing refuses.

#### TYPE-STR-012

**MissingPathState.** [Owning companion](../../crates/samueldb-types/src/value.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional document/graph observation of logical absence under authorized scoped path/property cover; not CV1 Null or a persistable G1-V arbitrary scalar
- **Equality, ordering or permitted operation:** Only declared Missing-aware operators observe it; denied access, unavailable source and malformed stored representation must be distinct refusal, not hidden Missing
- **Validation and refusal:** For {a:null}, a is PresentNull and b may be verified Missing. Change b from absent to denied dependency: do not return successful Missing or report protected path existence.

#### TYPE-STR-013

**DocumentRoot.** [Owning companion](../../crates/samueldb-model/src/document/mod.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional local document façade's exact verified root value plus immutable revision/descriptor/authorization basis; typed document projection independent of relationship, relation or arbitrary path source
- **Equality, ordering or permitted operation:** Qualified empty typed path addresses root; root read grants no blanket descendant-use rights or patch permission
- **Validation and refusal:** Empty path applies to root, one empty-text member to a different child role if that member is admitted. Wrong revision or denied role cannot be fixed by assigning a fresh current view.

#### TYPE-STR-014

**DocumentPath.** [Owning companion](../../crates/samueldb-model/src/document/path.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional immutable ordered list of typed Member and Index segments, bound separately to scope and descriptor; initial SDL-D1 rejects wildcards, parent traversal and dynamic segments
- **Equality, ordering or permitted operation:** Path identity preserves exact role order; quoted member and numeric slot are distinct; lookup can reveal only authorized path outcome, not arbitrary providers/effects
- **Validation and refusal:** Member("0") and Index(0) never coerce, and a wildcard fails before read dispatch. Structural path validation alone does not permit traversal through denied prefix.

#### TYPE-STR-015

**DocumentPatch.** [Owning companion](../../crates/samueldb-model/src/document/update.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional exact local ordered typed patch request bound to document identity/revision, governing schema/policy and replay scope; not G1-V full-row replacement shortcut
- **Equality, ordering or permitted operation:** Operations apply in order to private staged revision and publish atomically via owner; Null assignment and removal differ; no arbitrary intermediate path creation
- **Validation and refusal:** Insert X at array position 0 in [A,B], then remove position 1 gives [X,B] if whole region authorized. Invalid final step or denied shifted destination rolls back staged patch, not partial revision.

#### TYPE-STR-016

**GraphNodeValue.** [Owning companion](../../crates/samueldb-model/src/graph/node.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional SDL-G1 scoped typed node role carrying qualified node kind, stable identity and immutable visible property version; node ID allocation itself belongs to owner
- **Equality, ordering or permitted operation:** Node identity independent of equality of projected properties; authorization and cut part of lookup, no automatic equality/order of entire visible node as scalar
- **Validation and refusal:** Two separately identified nodes with equal properties remain distinct in traversal. Excluded node cannot materialize as synthetic Null node or leaked existence marker.

#### TYPE-STR-017

**DirectedEdgeValue.** [Owning companion](../../crates/samueldb-model/src/graph/edge.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional SDL-G1 one-hop evidence of stable edge occurrence, declared directed kind and ordered endpoint roles at one qualified cut
- **Equality, ordering or permitted operation:** Keep edge identity and multiplicity distinct from endpoint pair/projection equality. Direction is part of admitted traversal; no optional synthetic endpoint under this profile
- **Validation and refusal:** A→B and B→A differ; two parallel approved A→B produce two matches, self-loop one occurrence, denied endpoint excluded and absent required integrity proof refuses.

#### TYPE-STR-018

**GraphPropertyState.** [Owning companion](../../crates/samueldb-query/src/execution/graph_match.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional SDL-G1 typed property observation on bound authorized node/edge alias role at pinned cut, distinct declared Missing/Null/value states
- **Equality, ordering or permitted operation:** Allowed property evaluation scope and comparator derive from exact declared field role; equal projected field labels in two aliases do not make substitutions
- **Validation and refusal:** A.value present Null does not satisfy IS MISSING; B.value can be missing only with verified authorized evidence. Denied field-use must not become either successful state.

#### TYPE-STR-019

**GraphPathWitness.** [Owning companion](../../crates/samueldb-model/src/graph/path.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Separately qualified exact bounded simple-path profile with ordered node identities, ordered edge occurrence witnesses and one coherent authorized cut; not initial one-hop endpoint result
- **Equality, ordering or permitted operation:** Path identity distinguishes alternate actual routes and parallel edge IDs; enforce admitted simple-path repeat/length conditions rather than generic traversal equality
- **Validation and refusal:** Diamond has two qualified routes, while A→B→A is not a nonzero simple path under first declared profile. Reachability alone cannot produce path witness or count.

#### TYPE-STR-020

**ReachableNodeSet.** [Owning companion](../../crates/samueldb-query/src/execution/recursive.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Separately qualified bounded/complete exact authorized reachability output over stable scoped identity, with verified per-frontier adjacency and explicit depth-completion class
- **Equality, ordering or permitted operation:** Deduplicate by scoped identity and retain earliest depth/order under declared plan, no inference of path identity/count or one-hop bag semantics
- **Validation and refusal:** Cycle A→B→A yields A,B under complete proof. Missing B adjacency cannot certify fixed point or create implicit depth limit; caller depth limit certifies only its requested bound.

#### TYPE-STR-021

**TraversalFrontier.** [Owning companion](../../crates/samueldb-model/src/graph/traversal.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Private exact graph expansion evidence with typed prior frontier identities, owner cut and complete eligible adjacency roles; not persisted scalar/public effect
- **Equality, ordering or permitted operation:** Consume frontier under approved policy, and verify expected expansion before complete closure. Verified empty adjacency and missing witness are different typed roles
- **Validation and refusal:** An authenticated empty neighborhood may terminate an otherwise verified frontier; absent required source evidence refuses closure. Parallel edges may converge to one reachable node without losing one-hop edge identity semantics.

### Vectors, tensors, scientific, AI, quantum and HDL (21)

#### TYPE-SCI-001

**ExactDenseTensor.** [Owning companion](../../crates/samueldb-model/src/tensor/tensor.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing F43 planned model and SDL-TENSOR1 candidate; scoped immutable revision with ordered shape and complete homogeneous non-null exact Integer, Decimal or Rational cells, not implemented.
- **Equality, ordering or permitted operation:** Exact structural equality only under matching shape/dtype/context and ordered cell equality; no general tensor order; qualified slice/reducer only.
- **Validation and refusal:** Shape [2,2] with [1,2,3,4] has four exact cells; omitted cell or differently typed zero refuses rather than filling.

#### TYPE-SCI-002

**TensorAxisDescriptor.** [Owning companion](../../crates/samueldb-model/src/tensor/dimension.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing planned tensor-axis role: immutable axis ID/version, extent and descriptor order; coordinate labels and measurement units remain separate metadata.
- **Equality, ordering or permitted operation:** Axis identity is versioned and ordered by descriptor position; a display label does not alias an index. Checked index/slice only in the admitted shape and scope.
- **Validation and refusal:** Two axes named x with distinct IDs remain distinct. A valid index 0 cannot be replaced by a display label string or another axis version.

#### TYPE-SCI-003

**ExactTensorShape.** [Owning companion](../../crates/samueldb-model/src/tensor/shape.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing planned exact ordered nonnegative extents, declared rank and checked cardinality under resource policy.
- **Equality, ordering or permitted operation:** Equal shapes require equal rank and per-axis extents in order; general array ordering is not implied. Check products without narrowing before allocation.
- **Validation and refusal:** [2,0] contains zero cells; rank-zero shape has one potential scalar cell where permitted by COO. SDL-TENSOR1 still refuses rank zero and a product beyond grant cannot allocate.

#### TYPE-SCI-004

**SparseCOOTensor.** [Owning companion](../../crates/samueldb-model/src/tensor/sparsity.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing P039 candidate: immutable ordered shape, exact homogeneous type, typed implicit fill and strictly lexicographic explicit index tuples with qualified revision coverage.
- **Equality, ordering or permitted operation:** Exact cell comparison requires proved typed fill semantics; absent coordinate can return fill only with verified cover. No silent densification or implicit Null.
- **Validation and refusal:** For shape [2,3], fill Rational 0 and one explicit [1,2]=1/3, [0,1] returns fill. Duplicate coordinate, explicit fill entry or uncovered generation refuses.

#### TYPE-SCI-005

**COOOrdinalReshapeWitness.** [Owning companion](../../crates/samueldb-model/src/tensor/shape.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing optional COO-RESHAPE1 design; identifies compatible source and destination ordered shapes and exact ordinal remapping, not a new tensor storage format.
- **Equality, ordering or permitted operation:** Preserve exact cardinality, component, and fill semantics; compare logical ordinal coordinate mappings, not physical chunk layout. No general cross-shape equality implied.
- **Validation and refusal:** In shape [2,3], coordinate [1,2] is ordinal 5; target shape [3,2] maps it to [2,1]. Shape [2,2] mismatch refuses without densifying.

#### TYPE-SCI-006

**ExactVectorValue.** [Owning companion](../../crates/samueldb-model/src/vector/vector.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing planned model with SDL-V1 candidate; fixed descriptor dimension and homogeneous non-null exact Integer, Decimal or Rational components, declared axis order and space reference when applicable.
- **Equality, ordering or permitted operation:** Equality only in same qualified shape/type/space using exact component equality; no generic magnitude order. Registered exact retrieval is independent.
- **Validation and refusal:** [1,2] differs from [2,1] in the same typed space; [1,2] in an unrelated space cannot be compared or ranked by dimension alone.

#### TYPE-SCI-007

**EmbeddingSpaceDescriptor.** [Owning companion](../../crates/samueldb-model/src/vector/embedding.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing planned embedding-space role for typed vectors: immutable space/version, dtype, axes, dimensions and source model provenance where declared.
- **Equality, ordering or permitted operation:** Identity uses registered space and context, not model name spelling or dimension. Only authorized vectors sharing the declared semantics may bind matching metrics.
- **Validation and refusal:** Two synthetic 768-component models have different space IDs; same dimension and equal sample payload still refuse cross-space retrieval.

#### TYPE-SCI-008

**EmbeddingModelMetadata.** [Owning companion](../../crates/samueldb-model/src/vector/embedding.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** New optional metadata extension proposal, no assigned tag: immutable opaque model identity/build and configuration digests, related registered embedding-space reference, provenance and descriptor version.
- **Equality, ordering or permitted operation:** Compare exact scoped metadata identity, not inferred predictive equivalence. Allow authorized metadata inspection only; no weights execution, inference or service calls.
- **Validation and refusal:** Two configs with identical display label but different digests stay distinct. A missing space link cannot certify compatible embeddings.

#### TYPE-SCI-009

**ExactSquaredL2Score.** [Owning companion](../../crates/samueldb-model/src/vector/metric.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing SDL-V1 candidate score role: exact squared distance over matching qualified type, vector shape and space under L2_SQUARED, with separately authorized score disclosure.
- **Equality, ordering or permitted operation:** Compare only matching metric/domain/context; ascending distance and separate admitted key tie-break for rankings. No rounded square root or conversion.
- **Validation and refusal:** For q=[0,0], point [3,4] has score 25, not 5. Wrong space, mixed component type or lack of distance-disclosure grant refuses the requested score.

#### TYPE-SCI-010

**ScientificMeasurementQuantity.** [Owning companion](../../crates/samueldb-model/src/scientific/measurement.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing planned scientific measurement and SCI-OBS1 context: exact typed value with immutable registered unit/dimension/context; conversions require versioned definitions and exactness status.
- **Equality, ordering or permitted operation:** Compare in the same qualified dimension and compatible unit/context through declared exact conversion only. Additive reductions require a qualified unit/domain.
- **Validation and refusal:** 3/2 m and 150 cm may compare equal with the appropriate exact unit mapping; 3/2 seconds is incompatible and no guessed unit or hidden rounding is allowed.

#### TYPE-SCI-011

**MeasurementContextReference.** [Owning companion](../../crates/samueldb-numeric/src/measurement_context.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing planned numeric context role: versioned dimension/unit, precision/rounding and calibration markers as applicable to the chosen profile, not a numeric kernel embedded in metadata.
- **Equality, ordering or permitted operation:** Compare registered context identity; separate compatibility/explicit conversion proof from identity. Context alone grants no right to recalculate observations.
- **Validation and refusal:** Same unit label m under differing context or calibration versions is not automatic equivalence. Missing context refuses an exact conversion.

#### TYPE-SCI-012

**ScientificDatasetRevision.** [Owning companion](../../crates/samueldb-model/src/scientific/dataset.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing planned scientific dataset and SCI-OBS1 candidate: immutable scoped identity with descriptor and declared observation/unit/calibration references; no assigned new tag in this catalog.
- **Equality, ordering or permitted operation:** Compare scoped identity/revision and canonical evidence; no ordering by display label. Qualified complete staged interchange needs terminal digest and authorized references.
- **Validation and refusal:** Two batches with identical names but different source epochs are distinct. Missing calibration definition or terminal coverage prevents publication.

#### TYPE-SCI-013

**ScientificObservationBounds.** [Owning companion](../../crates/samueldb-model/src/scientific/measurement.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing SCI-OBS1 candidate uncertainty role: exact value and containing lower/upper bounds under the same dimension, with pinned calibration and source provenance.
- **Equality, ordering or permitted operation:** Order only within a compatible context and use bounds for exact containment; do not conflate equal point values with equal uncertainty.
- **Validation and refusal:** Accept 3/2 m in [7/5,8/5] m; refuse bounds in seconds or [8/5,9/5] m. No uncertainty model is inferred from the interval.

#### TYPE-SCI-014

**ScientificProvenanceRecord.** [Owning companion](../../crates/samueldb-model/src/scientific/provenance.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing planned scoped immutable fact linking source evidence, purpose, authorized decision and receipt; preserve original and explicitly derived observation identity separately.
- **Equality, ordering or permitted operation:** Identity requires exact references and scope; hashes aid verification but do not confer disclosure permission. No ordering or executable interpretation from provenance history.
- **Validation and refusal:** An authorized conversion to centimeters records the original meters reference and transform version; changed source digest or denied lineage cannot publish a strict provenance claim.

#### TYPE-SCI-015

**DigitalTwinObservation.** [Owning companion](../../crates/samueldb-model/src/digital_twin.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing F80 planned inert append-only twin fact with synthetic entity/model/version, observation identity and separated observed/simulated/effective/recorded context.
- **Equality, ordering or permitted operation:** Stable scoped dedupe uses declared identity and canonical fact semantics; same values observed at different contexts are distinct. No actuation or simulator control.
- **Validation and refusal:** Identical replay of a scoped event deduplicates; a simulated fact cannot overwrite an observed record merely because time and value match.

#### TYPE-SCI-016

**QuantumExperimentRevision.** [Owning companion](../../crates/samueldb-model/src/interoperability.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing QDATA1 candidate, not first-release supported: immutable scoped experiment revision carrying format, exact outcome encoding, ordered wire IDs and shot total.
- **Equality, ordering or permitted operation:** Compare exact scoped descriptor/revision identity; no inference of equivalent quantum state or hardware command. Optional source bytes are inert provenance.
- **Validation and refusal:** Two logical wires [a,b] and [b,a] distinguish outcome interpretation; duplicate wire IDs or unsupported format cannot produce a recognized typed QDATA1 descriptor.

#### TYPE-SCI-017

**QuantumLogicalWireOrder.** [Owning companion](../../crates/samueldb-model/src/interoperability.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing QDATA1 structural role: ordered unique logical wire references without physical device mapping or executable semantics.
- **Equality, ordering or permitted operation:** Equality compares wire identities at each ordinal; order is declared, not lexical sort. Read interpretation maps outcome character i to wire i.
- **Validation and refusal:** Given [b,a], outcome "01" means b=0 and a=1. Reordering wires as a normalization or accepting duplicate b refuses.

#### TYPE-SCI-018

**QuantumShotHistogram.** [Owning companion](../../crates/samueldb-model/src/interoperability.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing QDATA1 candidate: fixed-width ASCII 0/1 outcome bins with positive arbitrary-precision counts and nonnegative exact declared shot total.
- **Equality, ordering or permitted operation:** Canonical bytewise bin order and exact sum; equality requires same descriptor/wire order and all bin counts. No statevector reconstruction or generation.
- **Validation and refusal:** For two wires, {"01":2,"10":1} totals 3; declared total 4, repeated bin or non-binary outcome refuses before atomic revision publication.

#### TYPE-SCI-019

**HDLWaveformTraceRevision.** [Owning companion](../../crates/samueldb-model/src/interoperability.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing WAVE1 candidate: scoped immutable trace revision containing signal identities/widths, positive Rational tick period, ordered chunk digests and optional original artifact.
- **Equality, ordering or permitted operation:** Identity is bound to manifest and version; events order by unique increasing tick and change order. Trace is only stored and queried as data, never simulated.
- **Validation and refusal:** A period 1/4 is valid; period 0 or duplicate (tick, order) refuses. Replacing a chunk requires independent verification and does not preserve old index evidence.

#### TYPE-SCI-020

**HDLSignalStateWord.** [Owning companion](../../crates/samueldb-model/src/interoperability.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing WAVE1 structural role: exact-width words over 0,1,X,Z with separate pre-first-change UNSET state, not a numeric coercion.
- **Equality, ordering or permitted operation:** Word equality is symbolwise within declared width; UNSET is not X, Z, Null or numeric zero. Ordering applies to changes, not numerical rank of four-state words.
- **Validation and refusal:** With width 2, XZ then 10 at tick 5 returns 10 for last change at tick 5; tick 4 is UNSET. Width mismatch or symbol U refuses.

#### TYPE-SCI-021

**HDLWaveformIndexWitness.** [Owning companion](../../crates/samueldb-model/src/interoperability.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing WAVE1 derived evidence: disposable ordered mapping from signal/tick/change order to chunk digest and record offset, qualified against complete immutable manifest.
- **Equality, ordering or permitted operation:** Order by registered key tuple; an entry is a candidate locator, never authoritative trace or signal equality. Verify addressed record and current manifest.
- **Validation and refusal:** Replace the referenced chunk digest after indexing: stale pointer cannot serve output; authorized independently verified scan or explicit refusal only.

### Multimodal values and governed records (21)

#### TYPE-MED-001

**MediaAssetID.** [Owning companion](../../crates/samueldb-model/src/media/asset.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing M1 and SDL-MEDIA1 opaque typed AssetID within TenantID, logical reference parameter not URL, payload, permission or provider handle.
- **Equality, ordering or permitted operation:** Equality only of admitted exact tenant+asset identity; no public cross-tenant existence test or byte-digest equivalence.
- **Validation and refusal:** Two assets with identical imported bytes remain distinct; same display label under another tenant rejects lookup without disclosing whether it exists.

#### TYPE-MED-002

**MediaRevisionID.** [Owning companion](../../crates/samueldb-model/src/media/revision.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing SDL-MEDIA1 typed immutable revision reference, used together with exact AssetID and snapshot; not an automatic latest selector.
- **Equality, ordering or permitted operation:** Equality by qualified revision identity and parent/scope binding, never by matching original bytes or descriptor name.
- **Validation and refusal:** Use approved asset A and revision RA; typed RB belonging to B must refuse even if media digest matches or both labels are current.

#### TYPE-MED-003

**MediaRevisionDescriptor.** [Owning companion](../../crates/samueldb-model/src/media/revision.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing M1 immutable metadata record of RevisionID, exact stored original length/digest, media claim, optional verified decoded type and authorized provenance; not a general storage locator.
- **Equality, ordering or permitted operation:** Compare admitted named metadata only within projection; equality does not confer permission or imply same asset. No default application sort order.
- **Validation and refusal:** Same bytes recopied under another approved revision cannot collapse identities; applying a new transcode under old immutable revision refuses.

#### TYPE-MED-004

**MediaKindClaim.** [Owning companion](../../crates/samueldb-model/src/media/asset.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing M1 descriptive metadata for claimed media kind (image/audio/video/document or opaque artifact as admitted); separate independently verified decoded kind when available. No distinct scalar tag allocation.
- **Equality, ordering or permitted operation:** Metadata equality is only equality of admitted claim/profile, not proof of contents, security review or parser qualification.
- **Validation and refusal:** Image claim on opaque unverified bytes may remain a claim; request to present verified image dimensions without qualified decoder evidence refuses or shows unsupported.

#### TYPE-MED-005

**MediaOriginalByteRange.** [Owning companion](../../crates/samueldb-model/src/media/selector.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing SDL-MEDIA1 selected original revision and exact nonnegative Integer bounds [start,end); typed descriptor, not external byte locator.
- **Equality, ordering or permitted operation:** Compare bounds exactly before any host conversion; return complete authorized Bytes only, not render/thumbnail or current revision.
- **Validation and refusal:** For original length 8, [6,8) yields two bytes; [6,9), wrong revision, or output over budget refuses without partial bytes.

#### TYPE-MED-006

**MediaTextSpan.** [Owning companion](../../crates/samueldb-model/src/media/selector.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing selector metadata for half-open Unicode scalar offsets bound to immutable named normalized text representation and version.
- **Equality, ordering or permitted operation:** Equality requires same typed revision/representation and explicit scalar coordinate basis plus bounds. No byte/grapheme reinterpretation.
- **Validation and refusal:** In materialized text AéB choose [1,2) for one scalar é only; UTF-8 byte basis or changed OCR normalization rejects rather than shifting bounds.

#### TYPE-MED-007

**MediaImageRegion.** [Owning companion](../../crates/samueldb-model/src/media/selector.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing image selector descriptor with immutable representation, stable orientation/frame provenance and integer half-open positive-area pixel bounds.
- **Equality, ordering or permitted operation:** Within one admitted coordinate basis only, validate exact rectangle ordering/extent without transform; no cross-image order or scalar geometry claim.
- **Validation and refusal:** On width 10, height 8 rectangle [8,10)×[6,8) validates; cropping/rescaling or [8,11) must not clamp or reinterpret.

#### TYPE-MED-008

**MediaDocumentPageRegion.** [Owning companion](../../crates/samueldb-model/src/media/selector.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing page-selector interpretation of image/page region descriptor, explicit page or image rendition identity and orientation/profile; document media revision distinct from a logical Document value.
- **Equality, ordering or permitted operation:** Bound identity and half-open coordinates; cannot join across pages by page number alone or sort unapproved document metadata.
- **Validation and refusal:** Same page number in a re-rendered revision is not the same representation. A rectangle from old layout is refused for new rendition without qualified mapping.

#### TYPE-MED-009

**MediaAudioTrackSegment.** [Owning companion](../../crates/samueldb-model/src/media/selector.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing M1 timed segment metadata typed by immutable audio track/version, discrete exact scale and half-open positive extent. No new audio scalar tag.
- **Equality, ordering or permitted operation:** Equality requires same track/timescale and exact tick interval; a wall-clock or byte offset cannot be compared as ticks.
- **Validation and refusal:** At explicit 48000 ticks/s, [48000,96000) is one second of that track; the same pair cannot be applied to another track without approved mapping.

#### TYPE-MED-010

**MediaVideoTrackSegment.** [Owning companion](../../crates/samueldb-model/src/media/selector.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing M1 timed selector for immutable named video/audio track inside a video revision and exact registered tick scale, not a decoder handle.
- **Equality, ordering or permitted operation:** Only same registered coordinate context permits direct tick comparison; time point alone cannot substitute for codec frame or wall-time index.
- **Validation and refusal:** At 25 ticks/s [50,75) denotes one second in named track; reject applying it to a distinct variable-rate rendition by implicit frame mapping.

#### TYPE-MED-011

**MediaRepresentationRef.** [Owning companion](../../crates/samueldb-model/src/media/derivation.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing typed reference/metadata for separately authorized immutable derivative (thumbnail, transcript, waveform, embedding, rendition) and exact parent revision.
- **Equality, ordering or permitted operation:** Equality by representation identity plus governed generation, not output bytes or filename. Requests require live source and derived eligibility unless separate approved release.
- **Validation and refusal:** Two different transforms yielding same text do not collapse; source revoke blocks ordinary descriptor/content projection rather than returning a synthetic empty derivative.

#### TYPE-MED-012

**MediaDerivationRecord.** [Owning companion](../../crates/samueldb-model/src/media/derivation.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing governed metadata record binds all revision inputs, transform/version, exact config/model references, output identity, coverage and policy generation.
- **Equality, ordering or permitted operation:** No application-wide sort; identity/evidence comparison binds every input and output. Attach only to original scoped immutable source via authorized owner operation.
- **Validation and refusal:** OCR calculated from R1 may attach to R1 only if still qualified; never to R2 merely because media labels match; missing input provenance blocks published derivation.

#### TYPE-MED-013

**MediaExtractionCandidate.** [Owning companion](../../crates/samueldb-model/src/media/extraction_result.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing EXTRACT1 typed private staged output/metadata for authorized OCR/transcription, not an independently admitted transaction or public generic value.
- **Equality, ordering or permitted operation:** Validation by declared transform/output descriptors and bounded exact result. May publish only through matching approved attachment path; confidence is not truth or authority.
- **Validation and refusal:** A transcript contains action-shaped text: it stays inert; result missing parent/version cannot become an annotation or launch a second job.

#### TYPE-MED-014

**MediaReviewReference.** [Owning companion](../../crates/samueldb-model/src/media/review.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing governed review evidence descriptor identifying reviewed exact extraction/representation version and review policy/evidence; not an authorization token.
- **Equality, ordering or permitted operation:** Match exact artifact/derivation and reviewer scope under live policy, no sorting by apparent confidence. Old review remains evidence only for exact previous version.
- **Validation and refusal:** Review R1 cannot approve corrected transcript R2 or export of original audio. Stale policy scope refuses despite identical visible transcript string.

#### TYPE-MED-015

**GovernedClassificationFact.** [Owning companion](../../crates/samueldb-governance/src/classification.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing versioned scoped metadata for stable object/field classification, taxonomy evidence and uncertainty; not user SQL boolean or grant.
- **Equality, ordering or permitted operation:** Compare only under same qualified taxonomy/version and admitted evidence; unresolved inheritance cannot be ordered as lowest label.
- **Validation and refusal:** Identical display labels from distinct taxonomies do not compare as interchangeable. Missing required parent evidence produces unresolved and blocks permissive disclosure.

#### TYPE-MED-016

**GovernedLineageEdge.** [Owning companion](../../crates/samueldb-governance/src/lineage.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing scoped metadata linking immutable typed origin/derivative identities under named transformation and authorized graph cut; no general cross-tenant join.
- **Equality, ordering or permitted operation:** Use identity and revision evidence for equality; traverse only approved cut and bounded scope, never infer complete visible graph from prefix.
- **Validation and refusal:** Two visible edges followed by an unresolved required edge cannot produce exact complete lineage or hidden edge count; references from another cut refuse.

#### TYPE-MED-017

**ProvenanceAttestation.** [Owning companion](../../crates/samueldb-governance/src/provenance.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing typed origin/transform evidence with exact subject identity and assertion versus verified evidence class, separate from ordinary application value.
- **Equality, ordering or permitted operation:** Equality includes exact subject/reference, class and supporting evidence; timestamp or signature alone cannot prove truth or owner decision.
- **Validation and refusal:** Unsigned/unverified source note may remain scoped claim; same named fact with no checked authority outcome cannot become verified terminal effect evidence.

#### TYPE-MED-018

**GovernedRetentionHold.** [Owning companion](../../crates/samueldb-governance/src/retention.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing privileged control record for exact object/copy scope and hold generation, separate from lifecycle dates and storage-free proof.
- **Equality, ordering or permitted operation:** Exact owner-hold identity and current scope only; reevaluate applicable hold at dispatch, no generic SQL sorting or application-side removal authority.
- **Validation and refusal:** Hold inserted after preview prevents disposal despite expired ordinary lookup; unresolved copy inventory cannot qualify completed erasure.

#### TYPE-MED-019

**ScopedPrincipalEvidence.** [Owning companion](../../crates/samueldb-security/src/principal.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing opaque identity evidence tied to verified issuer, subject, audience and admitted generation/transport where applicable; control handle, not generic persisted value or password carrier.
- **Equality, ordering or permitted operation:** Check exact identity and scope only in authority boundary. Names and claimant strings do not mint this type or confer row/column permissions.
- **Validation and refusal:** Same display subject in two issuer contexts does not confer shared identity; stale or wrong audience refuses before ready session exists.

#### TYPE-MED-020

**ScopedShareGrant.** [Owning companion](../../crates/samueldb-security/src/share_grant.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing short-scope controlled grant bound to immutable share, recipient, exact derivative class/version and policy context; schema value cannot construct it.
- **Equality, ordering or permitted operation:** Owner-validated exact grant correspondence governs release only, not equality inferred from shared asset digest; purpose and live scope are checked per qualified batch.
- **Validation and refusal:** Transcript share authorizes neither original audio nor successor generation; revocation after stage yields no new bytes, without claiming earlier output recalled.

#### TYPE-MED-021

**ProtectedKeyReference.** [Owning companion](../../crates/samueldb-security/src/key_registry.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Existing private control reference binding immutable key generation, custody and scope; distinct from opaque runtime key loan or public descriptor ID and never raw key bytes.
- **Equality, ordering or permitted operation:** Exact identity and owner proof only; no equality or order exposed for generic query use. Read-use and retirement authority are separate.
- **Validation and refusal:** Rotating alias from K1 to K2 cannot make K2 satisfy an exact K1 archive reference; unresolved predecessor inventory blocks retirement.

### Extension families and type authority (26)

#### TYPE-EXT-001

**Registered type identity.** [Owning companion](../../crates/samueldb-types/src/type_id.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Descriptor identity, not a user scalar or assigned tag: stable type ID emitted by the authoritative registration process, independent of a mutable human label.
- **Equality, ordering or permitted operation:** Identity equality compares authorized IDs in the required scope. Renaming the same ID preserves identity; equal labels do not merge different IDs.
- **Validation and refusal:** Accept a rename preserving ID in the appropriate catalog snapshot; reject a collision or cross-scope reinterpretation before decoding values.

#### TYPE-EXT-002

**Type edition reference.** [Owning companion](../../crates/samueldb-types/src/type_version.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Control metadata naming an immutable edition of one registered type; edition alone names no type, and binding must retain ID and edition.
- **Equality, ordering or permitted operation:** Compatibility is explicitly directed and descriptor-governed; increased edition is not implicit assignment compatibility or a new scalar family.
- **Validation and refusal:** An old value with type A edition 1 remains bound to A1; reject an A2 interpretation lacking an approved reader/mapping.

#### TYPE-EXT-003

**Type descriptor.** [Owning companion](../../crates/samueldb-types/src/type_descriptor.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Versioned catalog metadata for representation, validation, equality and optional named ordering; not a generic value by virtue of being described here.
- **Equality, ordering or permitted operation:** Compare descriptor identities with edition and scope; compare values only using the descriptor’s defined semantic rules.
- **Validation and refusal:** Given compatible field labels but different comparator revisions, disallow index reuse without the required migration and cutover evidence.

#### TYPE-EXT-004

**Opaque registered extension payload.** [Owning companion](../../crates/samueldb-types/src/extension.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Transport-only use of the existing CV1 extension envelope under an explicitly admitted opaque lane; requires registered identity and edition, and carries no native code.
- **Equality, ordering or permitted operation:** Allowed byte-preserving transit in exact scope; no interpreted equality, indexing, query dispatch or conversion without approved semantics.
- **Validation and refusal:** Accept byte-preserving relay of an authorized registered unavailable edition; reject unknown plain tag and an unauthorized typed interpretation.

#### TYPE-EXT-005

**User-defined semantic value.** [Owning companion](../../crates/samueldb-registry/src/registration.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Extension family. A versioned manifest names identity, canonical bytes, validation and compatibility before separate Safe Rust execution/provider qualification.
- **Equality, ordering or permitted operation:** Restrict operators to the declared deterministic contract and scope. Equality is edition-specific; ordering requires a total law appropriate to each authorized index.
- **Validation and refusal:** A duplicate canonical representation or nontransitive proposed comparator blocks typed activation. A registration document is not runtime permission.

#### TYPE-EXT-006

**Extension payload validator.** [Owning companion](../../crates/samueldb-types/src/validation.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Validation obligation rather than a type: bounded contract checks descriptor, exact payload consumption and resource grants before semantic output.
- **Equality, ordering or permitted operation:** Reject invalid type domains or unproved representation; byte transport under an opaque grant cannot be upgraded to validated typed content.
- **Validation and refusal:** With a valid frame and malformed authorized inner payload refuse once inspectable; if budget prevents inspection, report resource refusal instead.

#### TYPE-EXT-007

**Semantic comparator identity.** [Owning companion](../../crates/samueldb-types/src/type_descriptor.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Catalog metadata for a registered text or scoped comparison contract; no universal order inferred from record bytes or label.
- **Equality, ordering or permitted operation:** Compare under pinned comparator and edition only. Index comparator identity must equal the query's qualified comparison semantics.
- **Validation and refusal:** Change collation while old reads remain pinned; prove old comparator remains in old history, and block new index use without qualified cutover.

#### TYPE-EXT-008

**Type compatibility edge.** [Owning companion](../../crates/samueldb-registry/src/compatibility.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** A proof record for exact directed source-to-target type/edition compatibility, not a union and not implied by descriptor naming.
- **Equality, ordering or permitted operation:** Approve only supported operation (reader, writer or explicit conversion) with its exactness and conflict rules; inverse direction needs independent evidence.
- **Validation and refusal:** Allow an approved old-reader mapping in one direction only; reject treating the opposite mapping as safe solely because conversion output looks similar.

#### TYPE-EXT-009

**Provider-backed type binding.** [Owning companion](../../crates/samueldb-registry/src/provider.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Profile-gated association between an approved provider identity, an immutable type edition and its checked ports; not a trusted application value.
- **Equality, ordering or permitted operation:** Type semantics stay with the authoritative type and catalog owners. A provider instance cannot redefine equality or permission at discovery.
- **Validation and refusal:** Absent approved matching provider disables semantic operations; a similarly named installed provider earns no binding.

#### TYPE-EXT-010

**Extension revocation state.** [Owning companion](../../crates/samueldb-types/src/extension.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Governance record distinguishing ordinary committed value that remains independently decodable from payload dependent on a revoked provider; not an automatic data deletion.
- **Equality, ordering or permitted operation:** Re-evaluate fresh typed semantic use, never execute revoked behavior; separate authorization needed for opaque retention or migration from unsupported edition.
- **Validation and refusal:** Simulate revoking a scoped decoder; no semantic dispatch, no unsolicited physical erase, and retain existing authority history without changing bytes.

#### TYPE-EXT-011

**Derived type projection.** [Owning companion](../../crates/samueldb-types/src/value.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Documentary category for a qualified view on an existing type rather than a separate canonical value identity, such as a view alias or schema-checked projection.
- **Equality, ordering or permitted operation:** Compare using the pinned base descriptor plus any explicitly qualified projection semantics. Projection metadata never silently introduces cast or extra tag.
- **Validation and refusal:** During round trip preserve the admitted base value and separately carried metadata if supported; refuse a projection that would silently discard a required distinction.

#### TYPE-EXT-012

**Typed set value.** [Owning companion](../../crates/samueldb-types/src/composite.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Master §8.2 candidate: finite exact elements of one admitted type, unique under its registered equality. It needs a new qualified representation/ordering rule before publication as a native type; no CV1 tag allocated.
- **Equality, ordering or permitted operation:** Logical membership is independent of insertion order. Canonical serialization requires an approved deterministic comparator or canonical-order rule; no guessed byte order or native mixed-element semantics.
- **Validation and refusal:** Two permutations denote equal sets for an admitted element descriptor; duplicates or unqualified descriptor must receive the explicit profile-defined validation treatment, with no output published before qualification.

#### TYPE-EXT-013

**Enumeration value.** [Owning companion](../../crates/samueldb-types/src/type_descriptor.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Master §8.2 candidate: scoped enum type/edition and stable variant ID; mutable display label outside identity. No assigned tag.
- **Equality, ordering or permitted operation:** Equality compares exact admitted enum/variant identity and edition rules. No default ordinal ordering or coercion to underlying Integer/Text.
- **Validation and refusal:** Rename display label while preserving identifier: equality stays intact across an approved compatible descriptor change. Unknown required variant blocks typed interpretation.

#### TYPE-EXT-014

**FiniteDiscreteProbabilityDistribution.** [Owning companion](../../crates/samueldb-model/src/scientific/mod.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Master §8.3 qualified-extension proposal only: finite support under one named type and normalized nonnegative Rational mass per unique support value. No existing tag, policy default or executable sampling behavior is claimed.
- **Equality, ordering or permitted operation:** Validate exact sum one after scoped uniqueness and per-mass validation. Canonical byte order and equality for distribution descriptors require an approved extension edition. No implicit float normalization.
- **Validation and refusal:** Two masses 1/3 and 2/3 pass the mathematical invariant; 1/3 and 1/2 fail. Under budget refusal no partial distribution is published and no false claim of invalidity.

#### TYPE-EXT-015

**TimeSeriesSample.** [Owning companion](../../crates/samueldb-model/src/timeseries/sample.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Optional time-series model role for scoped event-time identity and typed observation as admitted by the existing sample descriptor. Not an extra G1-V scalar or unqualified wall-clock/event-time equivalence.
- **Equality, ordering or permitted operation:** Use profile-declared timestamp, identity and ordering; event-time tick is not commit position. Apply exact numeric semantics for admitted observations only.
- **Validation and refusal:** Record events admitted at ticks 2 and 1 in that arrival order. An event-time sort under a qualified view orders them 1,2; no fabricated commit coordinate or dropped historical row.

#### TYPE-EXT-016

**MatrixView.** [Owning companion](../../crates/samueldb-types/src/array.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Master §8.3 rank-two typed view over a separately admitted tensor/array carrier. Rank and base layout/shape are explicit; no independent tag in this overlay.
- **Equality, ordering or permitted operation:** A valid rank-two view preserves ordered row and column identities under the profile’s layout, not a transpose or equality across distinct shapes by default.
- **Validation and refusal:** Shape [2,3] is rank two while [6] is not. Retain exact base identity and shape; wrong rank or unapproved reinterpretation refuses before use.

#### TYPE-EXT-017

**GenericRegisteredIdentifier.** [Owning companion](../../crates/samueldb-types/src/type_id.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Master §8.1 family for user/application identifiers requires its own namespace, edition and validated representation. It does not reuse the registry’s descriptor IDs as public user scalars; no new encoding granted.
- **Equality, ordering or permitted operation:** Compare within an admitted namespace and identifier type only. Same octets in two namespaces do not imply semantic identity or joining authority.
- **Validation and refusal:** Two scoped identifiers with same physical bytes and distinct registered namespaces do not authorize equality unification; absent registration blocks semantic interpretation.

#### TYPE-EXT-018

**ScopedGraphReference.** [Owning companion](../../crates/samueldb-types/src/reference.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Master §8.3 qualified reference holding graph scope and stable target role/identity where the controlling graph profile admits it. Not a generic dereference or type tag.
- **Equality, ordering or permitted operation:** Identity and referential checks use exact authorized graph, kind and cut; pointer-like appearance does not grant retrieval or mutation authority.
- **Validation and refusal:** Same key across two graphs must not resolve through the other graph’s binding. Preserve independent tenant/graph/role proof and fail closed on missing historical scope.

#### TYPE-EXT-019

**UuidValue.** [Owning companion](../../crates/samueldb-types/src/type_descriptor.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** Master §8.1 proposal for a separately registered UUID user value, with a fixed 16-octet field under its own descriptor. This is not the registry's internal TypeId and no CV1 tag is assigned.
- **Equality, ordering or permitted operation:** Specify identity by all sixteen octets in the nominated edition. Text representation and generation policy are separate; no default chronology or referential authority flows from UUID contents.
- **Validation and refusal:** For the chosen parser and profile, canonical text and admitted raw value must resolve to identical octets. Wrong length or unsupported alias is refused before admission.

#### TYPE-EXT-020

**IPv4AddressValue.** [Owning companion](../../crates/samueldb-types/src/extension.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** New extension proposal using exactly four address octets, not an authorization record or resolved host. Descriptor version must define supported textual adapters independently.
- **Equality, ordering or permitted operation:** Equality uses equal address octets in the same admitted family. No DNS, implicit padding, mixed IPv6 alias conversion, networking operation or default policy trust.
- **Validation and refusal:** The fields [192,0,2,1] differ from [192,0,2,2]; five octets or an out-of-range field refuses. Transport spelling does not establish authorization.

#### TYPE-EXT-021

**IPv6AddressValue.** [Owning companion](../../crates/samueldb-types/src/extension.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** New extension proposal using exactly 16 address octets; scoped interface/zone side information would be a separate authorized descriptor if needed.
- **Equality, ordering or permitted operation:** Equality is exact within selected address family. No inference that a differently typed IPv4 value equals a mapped address, no DNS, and no silent stripping of required zone metadata.
- **Validation and refusal:** Two qualified spellings that parse to the same sixteen octets give the same value; if parser rules have not been registered, refuse rather than infer support.

#### TYPE-EXT-022

**NetworkPrefixValue.** [Owning companion](../../crates/samueldb-types/src/extension.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** New extension proposal carrying admitted IPv4 or IPv6 family, canonical masked address and prefix length in the family range; no network access implied.
- **Equality, ordering or permitted operation:** Equality uses family, masked address and length; containment is a separately named exact prefix operation. Shorter or longer lengths remain distinct.
- **Validation and refusal:** Under an explicitly registered no-host-bits constructor, IPv4 [192,0,2,0] with length 24 passes; [192,0,2,7] with length 24 refuses rather than guessing normalization.

#### TYPE-EXT-023

**LinkLayerAddressValue.** [Owning companion](../../crates/samueldb-types/src/extension.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** New extension proposal: fixed address octet width required by the named link-layer descriptor and edition. Bytes do not prove current device identity.
- **Equality, ordering or permitted operation:** Compare within one defined width and family only. No alternate padded encodings, discovery, or reachability claim.
- **Validation and refusal:** An admitted 6-octet descriptor accepts exactly six octets and refuses eight; no automatic conversion to a different descriptor.

#### TYPE-EXT-024

**ResourceIdentifierValue.** [Owning companion](../../crates/samueldb-types/src/extension.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** New extension proposal for validated URI-like inert identifiers under a registered grammar and normalization profile; no implied retrieval or dereference.
- **Equality, ordering or permitted operation:** Retain exact identity under named profile; do not infer equality between encodings unless explicitly guaranteed, or normalize away a significant delimiter.
- **Validation and refusal:** A text identifier round-trips without fetch. An unsupported registered grammar or invalid spelling refuses rather than opening a network operation.

#### TYPE-EXT-025

**LocaleIdentifierValue.** [Owning companion](../../crates/samueldb-types/src/extension.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** New extension proposal for a stable locale identifier under a separately pinned registry edition. This is not itself a collation or time-zone provider.
- **Equality, ordering or permitted operation:** Use identity through the selected registry and explicit alias mappings only; a locale value cannot change comparison order or language defaults without catalog authority.
- **Validation and refusal:** An unknown alias is refused under the pinned registry. A locale token alone does not enable an index comparator or translation.

#### TYPE-EXT-026

**ContentDigestValue.** [Owning companion](../../crates/samueldb-types/src/extension.contract.md#universal-type-catalog-links-r141).

- **Scope and representation:** New extension proposal carrying an approved hash algorithm identifier and exact digest bytes; trust and proof are independent typed evidence.
- **Equality, ordering or permitted operation:** Compare algorithm and full bytes in exact scope. Equal digest fields cannot authorize content disclosure, promotion or acceptance of origin.
- **Validation and refusal:** Reject wrong length for a registered algorithm. A matching digest without separately qualified provenance does not authorize content or access.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L12: literal candidate | Review context |
| Ownership | L1118: Extension families and type authority (26) | Review section |
| Does not own | L1118: Extension families and type authority (26) | Review section |
| Requirements | L74: G1-V scalars, slot and interoperability rules (21) | Review section |
| Invariants | L97: literal candidate | Review context |
| Dependencies | L704: literal candidate | Review context |
| Data model | L1: SamuelDB · Universal data type catalog and contracts | Review section |
| Interfaces | L89: literal candidate | Review context |
| Behaviour | L14: literal candidate | Review context |
| Integration | L226: literal candidate | Review context |
| Concurrency | L573: literal candidate | Review context |
| Scalability | L210: literal candidate | Review context |
| Determinism | L11: literal candidate | Review context |
| Resource safety | L14: literal candidate | Review context |
| Security | L12: literal candidate | Review context |
| Errors | L14: literal candidate | Review context |
| Recovery | L284: literal candidate | Review context |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L11: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Testing | L15: literal candidate | Review context |
| Acceptance criteria | L13: literal candidate | Review context |
| Traceability | L13: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
