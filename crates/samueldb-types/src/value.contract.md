---
document_id: "SDB-DOC-DB17C371201E099CD593"
title: "Rust contract: crates/samueldb-types/src/value.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 229
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-types/src/value.rs"
contract_level: 4
design_path: "crates/samueldb-types/src/value.contract.md"
implementation_path: "crates/samueldb-types/src/value.rs"
parent_contract: "docs/implementation/crates/types.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DB17C371201E099CD593-813FFB0E44","REQ-DB17C371201E099CD593-6D2BA34116","REQ-DB17C371201E099CD593-R148-01","REQ-DB17C371201E099CD593-R148-02","REQ-DB17C371201E099CD593-R155-01","REQ-DB17C371201E099CD593-R158-01","REQ-DB17C371201E099CD593-R190-01","REQ-DB17C371201E099CD593-R196-01","REQ-DB17C371201E099CD593-R216-01","REQ-DB17C371201E099CD593-R229-01"]
test_ids: ["TEST-DB17C371201E099CD593-A2E94225D0","TEST-DB17C371201E099CD593-9FC8F8A341","TEST-DB17C371201E099CD593-FCECD3959D","TEST-DB17C371201E099CD593-R148-01","TEST-DB17C371201E099CD593-R148-02","TEST-DB17C371201E099CD593-R155-01","TEST-DB17C371201E099CD593-R158-01","TEST-DB17C371201E099CD593-R190-01","TEST-DB17C371201E099CD593-R196-01","TEST-DB17C371201E099CD593-R216-01","TEST-DB17C371201E099CD593-R229-01"]
referenced_requirement_ids: ["F08","F43","F68"]
prior_document_sha256: "59ffe12796adf38b69dbaae782b9e37762342abcb11829c4a03fa5c5037f2175"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f95f063c8d9d07fb58f67fd176cc9f29fb66cdcf41eaf6370370ff50671a2aba"
paired_requirement_tests: [{"requirement":"REQ-DB17C371201E099CD593-R148-01","test":"TEST-DB17C371201E099CD593-R148-01","status":"NotRun"},{"requirement":"REQ-DB17C371201E099CD593-R148-02","test":"TEST-DB17C371201E099CD593-R148-02","status":"NotRun"},{"requirement":"REQ-DB17C371201E099CD593-R155-01","test":"TEST-DB17C371201E099CD593-R155-01","status":"NotRun"},{"requirement":"REQ-DB17C371201E099CD593-R158-01","test":"TEST-DB17C371201E099CD593-R158-01","status":"NotRun"},{"requirement":"REQ-DB17C371201E099CD593-R190-01","test":"TEST-DB17C371201E099CD593-R190-01","status":"NotRun"},{"requirement":"REQ-DB17C371201E099CD593-R196-01","test":"TEST-DB17C371201E099CD593-R196-01","status":"NotRun"},{"requirement":"REQ-DB17C371201E099CD593-R216-01","test":"TEST-DB17C371201E099CD593-R216-01","status":"NotRun"},{"requirement":"REQ-DB17C371201E099CD593-R229-01","test":"TEST-DB17C371201E099CD593-R229-01","status":"NotRun"}]
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact DOC1-TYPED design selection. Model must separately qualify path authorization and profile; no public generic nested encoding, persistence or update authority; actual graph/runtime NotRun."}
---

# Rust contract: crates/samueldb-types/src/value.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-types/src/value.rs` · **Owner:** [types authority](../../../docs/implementation/crates/types.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F43](../../../docs/implementation/features/F43.md), [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
A qualified TypeDescriptor and exact scalar/composite payload yield an owned typed Value.

This file operates inside the types boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep original type domain, preserve explicit or absent structure, and delegate numeric conversion to a named operation rather than implicit coercion.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Descriptor mismatch or unavailable required codec produces a typed refusal without reinterpretation.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** An integer 1, a text 1 and a decimal numeric one retain different tagged value domains unless typed conversion applies.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## G1-V owned tagged values (R060)

Admit only the agreed Null, Bool, Integer, Decimal, Rational, Text and Bytes plus the descriptor-bound ordered full row shape. Null is a tagged value only at an admitted nullable position. Missing is no row/slot, never an alias for Null. A descriptor-bound full row supplies exactly the declared ordered fields; unknown/duplicate/missing field or wrong exact tag rejects without coercion. Text bytes identify value as valid UTF-8 without normalization. Decimal keeps optional authorized presentation scale outside canonical numeric value; the arbitrary-width signed exponent is part of mathematical value. Dynamic composites/opaque extensions and implicit casts require separate profiles. Immutable owned buffers have a valid grant owner for their retained lifetime.

Fixture Integer(1), Decimal(1), and Text("1") remain three typed domains; a nullable Decimal slot can contain Null but not implicit empty Text, omitted field or arbitrary default. Compare only through the pinned declared key comparator, not CV1 tags or host language comparisons.

## Typed values, shape and ownership (R081)

An owned validated value holds immutable bytes/cells plus exact type and context; cloning a shared payload may reuse retention only while ownership remains charged and may not duplicate operation permission. Canonical equality within one tagged domain is distinct from explicit cross-domain comparison. Fixture: Integer(1), Decimal(1) and Rational(1/1) can compare through qualified exact conversion, but remain different stored values and none is implicitly a valid substitute for another slot.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OwnScalar takes exact scalar tag/domain, validated payload and consenting retained grant; choose Bool/Text/Bytes or exact numeric owner type by validated tag, not host layout or display value. Numeric presentation metadata may accompany permitted callers but cannot alter equality. Fixture Text("1") and Integer(1) construct distinct owned values; a G1-V scalar request that presents arbitrary Sequence refuses and retains no nested cells.

## Paired interface R090 · A03

[Integration rule A03](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a03) · [Counterpart](../../../crates/samueldb-types/src/type_id.contract.md).

A03 ← crates/samueldb-types/src/type_id.contract.md. OwnQualifiedValue(identityEdition,descriptor,validatedPayload,grant) checks descriptor identity/edition and payload match before transferring ownership, and cannot use ID presence alone as semantic validation. Fixture Integer(1) and Text("1") remain distinct tagged domains even if display names or type aliases look equivalent; a raw object identifier cannot retag either.

## Implementation acceptance R097-MODEL-23

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

Qualified G1-V values Bytes([31]) and Text("1") preserve distinct tagged domains, even though their UTF-8/display bytes coincide. An Integer-only typed slot refuses either unless an explicit qualified conversion precedes it; no implicit promotion or default. Keep original caller-owned value and drop any staged candidate on rejection.

## End-to-end schedule R100-N01-1

[Implementation schedule N01](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n01) · [Step 2](../../../crates/samueldb-numeric/src/formatting.contract.md#end-to-end-schedule-r100-n01-2) · [Step 3](../../../crates/samueldb-numeric/src/parsing.contract.md#end-to-end-schedule-r100-n01-3). Documentary acceptance only; not executed.

N01 role 1/3 · Freeze admitted NUMTEXT1 Decimal value (−37,4) under the exact Decimal domain and charge the immutable operand; optional presentation metadata is not a numeric exponent. Revoke scope before format admission and no output grant is transferred. Integer or Rational with the same rendered magnitude cannot be substituted as this qualified Decimal input.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R100-N01 log owned Decimal(−37,4), admitted typed role, immutable input identity and charged retained ownership before strict formatting. Independent oracle distinguishes same displayed magnitude as Integer/Rational; wrong target typed slot or revocation before format grants transfers no owned output. Silent retagging, loss of exact exponent or unaccounted lifetime blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Receive only checked type descriptor and exact domain payload from the appropriate numeric/value constructor, with a caller-provided retention context. Validate exact tag and admitted role before transferring owned value; preserve type distinctions through model and codec handoff without importing encoding or using bytes as permission. Missing or unqualified codec at the caller does not invalidate mathematical value but blocks that codec path; opaque data cannot fill parsed semantic slots.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Admitted exact typed value is immutable and charge-owned; an opaque transport descriptor or shape-compatible candidate is not validated semantic Value. If scope or exact descriptor validation fails, retain original authorized input only and discard proposed ownership, without provider invocation or row effect. Retry needs current eligibility and complete validation, not passing a byte-preserved carrier as checked typed value.

## Master clause reconciliation R121 M08-002

[Pinned master clause M08-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L286-L286) · [Reconciliation register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#m08-002). Reviewed-partial; design only, runtime NotRun.

Keep one qualified owned Value contract across admitted primitive, composite and specialized types without erasing original type identity. In first scalar G1-V only qualified scalar/descriptor-bound row routes apply; unknown specialized payload or explicitly opaque extension carrier cannot borrow authority from the generic Value shape. An owning type must validate exact semantic descriptor/representation before transfer, with no implicit cast or required operation inferred from ownership alone.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required: type-domain preservation and owned value transfer are the scope boundary for the small typed request set. Default build cannot widen to arbitrary composites/extension execution or collapse Integer, Decimal and Text by display. Wrong tag, absent mandatory value context or lost retained charge blocks first typed acceptance. Exit after qualified scalar-only and descriptor-bound handoff with safe ownership and exact rejection evidence under [g1v embedded api and snapshots](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) and [g1v resources errors and cv1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Types may depend on numeric for exact kernel-owned values and core/registry/error for validated contexts. It transfers checked immutable value to consumers, not a canonical frame, storage result or terminal operation. Keep types independent of encoding/model/transaction; missing exact role, descriptor or ownership proof cannot be repaired by a forged byte tag, opaque carrier or reinterpretation as another admitted domain.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-OWNED-VALUE: Text("A\u0000") valid UTF-8 and Bytes([41,00]) retain distinct qualified typed domains notwithstanding equal payload octets. Independently calculate distinct CV1 tags and scoped retained ownership. A canceled or wrong-domain admission must not retain a candidate or transfer underlying view as a different owned value; no arbitrary map/extension support inferred.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-PRI-001 · Primitive Null](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-001)
- [TYPE-STR-012 · MissingPathState](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-012)
- [TYPE-EXT-011 · Derived type projection](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-011)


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
| Data model | L4: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L18: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R122 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-DB17C371201E099CD593-813FFB0E44 | 12 | requirement_group |
| REQ-DB17C371201E099CD593-6D2BA34116 | 17 | requirement_group |
| TEST-DB17C371201E099CD593-A2E94225D0 | 22 | evidence_group |
| TEST-DB17C371201E099CD593-9FC8F8A341 | 61 | evidence_group |
| TEST-DB17C371201E099CD593-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume qualified descriptor, validated exact scalar/composite carrier and checked ownership evidence; construct immutable typed Value or typed refusal. Logical identity includes domain/edition/context; opaque bytes are not checked semantic value.

Controlling and related design paths: [types.md](../../../docs/implementation/crates/types.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [scalar.contract.md](scalar.contract.md) · [composite.contract.md](composite.contract.md) · [optional.contract.md](optional.contract.md) · [validation.contract.md](validation.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [472-r141-universal-data-type-catalog-and-contracts.md](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md).

### Normative behaviour and paired verification

**REQ-DB17C371201E099CD593-R148-01.** MUST preserve domain and value distinctions. Integer 1 and Decimal normalized 1 remain different typed domains unless named exact comparison/conversion admitted; Text("1") distinct from Bytes([31]); Missing/Null/Delete are never silently interchanged.

**TEST-DB17C371201E099CD593-R148-01 (NotRun; verifies REQ-DB17C371201E099CD593-R148-01).** G1-V value fixture Integer(1), Decimal(10,-1), Text("1"), Bytes([31]) preserves four type roles; attempt to substitute Decimal for declared Integer fails despite exact numerical agreement. Nullable explicit Null is distinct from structural omission or Delete intent.

**REQ-DB17C371201E099CD593-R148-02.** MUST transfer ownership only after exact descriptor validation and grant checks; cancellation, invalid child or incompatible role discards unpublished candidate rather than reusing a view or returning a partially valid value. Reuse exact immutable representation only where scoped ownership retained.

**TEST-DB17C371201E099CD593-R148-02 (NotRun; verifies REQ-DB17C371201E099CD593-R148-02).** Attempt wrong descriptor conversion then cancel a separately allocated candidate before transfer; prior value remains same and no candidate ownership escapes; independently count retained buffers/holds and no provider publication. Valid subsequent construction under fresh grant succeeds.

### Applicability and open decisions

Types owns logical values, not wire encoding, approximate coercion, MVCC/commit or storage. Only qualified scalar/full-row roles in G1-V, optional composites stay separately gated.

**Open before D4:** Actual Rust owned/borrowed representation, fallible allocation and independently paired CV1/value validation evidence require implementation review.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

### Owned normalized Decimal fixture
R148 Decimal(10,-1) is input pair to authorized numeric constructor, not already normalized owned carrier. Successful constructor yields Decimal(1,0); Integer(1) distinct typed value. Strict received noncanonical Decimal frame is not repaired by type layer; no implicit type conversion or unchecked value construction.

Controlling design references: [bigdecimal.contract.md](../../samueldb-numeric/src/bigdecimal.contract.md) · [scalar.contract.md](scalar.contract.md) · [numeric_encoding.contract.md](../../samueldb-encoding/src/numeric_encoding.contract.md).

**REQ-DB17C371201E099CD593-R155-01.** MUST transfer only normalized owned Decimal from admitted construction and preserve exact type identity.

**TEST-DB17C371201E099CD593-R155-01 (NotRun; verifies REQ-DB17C371201E099CD593-R155-01).** Construct (10,-1) to Decimal(1,0), compare type tag to Integer(1); declared Integer field refuses Decimal. Strict received noncanonical pair rejects before ownership; no unchecked constructor or conversion (NotRun).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

The one Types-owned Value consumed by model and encoding is the closed conceptual enum Value {Null, Boolean(bool), Integer(BigInt), Decimal(BigDecimal), Rational(BigRational), Text(CheckedText), Bytes(CheckedBytes)}; owner constructors validate and preserve distinct domain. BigInt/BigDecimal/BigRational are exact numeric-owner values and retained charge; CheckedText/CheckedBytes are immutable typed wrappers in scalar over Types-owned ChargedBuffer<Vec<u8>>. Null only explicit admitted nullable field; Presence::Missing outside Value, Delete/staged/committed visibility belong model/transaction. Complete row is Types-owned checked immutable Record (ChargedBuffer<Vec<FieldValue>> plus exact layout witness), not unrestricted recursive Value Sequence. Encoding selects existing CV1 scalar/descriptor-bound row role; physical row Sequence is not general public nested composite API. No infallible allocating Clone or Copy of resource-bearing Value/Record, no mutable buffer/limb exposure. Borrow immutable views; explicitly granted owned copies use actual owner fallible reserve and independently acquired original RetainedTicket. Types owns backing Vec; ChargedBuffer<T> envelopes backing T and exact original ticket, not resource allocator. On transfer move backing/ticket once; no duplicate charge or refund before disposal. Types obtains only original resource-owner RequestGrant, RetainedTicket, ChargedBuffer via Core's approved narrow re-export, no direct resource edge or parallel budget state. Numeric uses direct resource ownership. Validate scope/profile/descriptor before protected inspection, refuse ungranted inner bytes without semantic claim, retire canceled/private candidate before acknowledgment. Typed Value proves checked semantics only, not authorization, descriptor publication, cursor or receipt. Wider types/opaque extension semantics separately gated.

Controlling design references: [scalar.contract.md](scalar.contract.md) · [record.contract.md](record.contract.md) · [optional.contract.md](optional.contract.md) · [lib.contract.md](lib.contract.md) · [bigint.contract.md](../../samueldb-numeric/src/bigint.contract.md) · [bigdecimal.contract.md](../../samueldb-numeric/src/bigdecimal.contract.md) · [bigrational.contract.md](../../samueldb-numeric/src/bigrational.contract.md) · [lib.contract.md](../../samueldb-core/src/lib.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [lib.contract.md](../../samueldb-encoding/src/lib.contract.md).

**REQ-DB17C371201E099CD593-R158-01.** MUST expose a single move-owned canonical G1-V scalar carrier while keeping row/absence/effect authority and retained charge distinct.

**TEST-DB17C371201E099CD593-R158-01 (NotRun; verifies REQ-DB17C371201E099CD593-R158-01).** NotRun: construct Integer(1), Decimal(1,0), Rational(1,1), Boolean true, Text("1"), Bytes([31]) through exact owners, preserve domains, refuse Decimal for Integer. Move admitted Text into complete Record and typed codec; one retained child ticket, no hidden clone or refund before disposal. Denied extra-copy grant leaves original intact.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 190 — Proposed Q0-ORDER1 measured logical backing

For proposed ordered projection, ordinary Value/Record dynamic children retain Types ownership and existing checked owned-copy semantics. The outer stage slot counts inline representation; do not treat its shallow size as full dynamic payload. Use independently funded immutable source reads and fallible owned copies under actual measurement, with distinct result child charge during staging coexistence. Do not add representation, wire, new allocator or exported mutable child state.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [bigint.contract.md](../../samueldb-numeric/src/bigint.contract.md) · [accounting.contract.md](../../samueldb-resource/src/accounting.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-DB17C371201E099CD593-R190-01.** Types MUST refuse an unqualified exact value copy rather than assume an infallible Clone or shallow retained size suffices.

**TEST-DB17C371201E099CD593-R190-01 (NotRun; verifies REQ-DB17C371201E099CD593-R190-01).** O-46: projected text child fails final copy grant after prior rows prepared; original staged value stays intact until clean disposal, no output.


## Revision 196 — Candidate design closure

Value remains closed scalar set. DocValue is an independent checked immutable tree carrier which only borrows scalar leaves as &Value, never coercing collection data into Value. Construct and clone full flat ownership with descriptor attachment.

DOC1-TYPED proposed default-off Types selector doc1-typed, implies existing g1-v in Types and selects exactly baseline 9 (lib,optional,record,scalar,type_descriptor,type_id,type_version,validation,value) plus array,map,composite. All other optional Types siblings excluded; no collection-local1 co-selection. Existing direct normal Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none; dependency selectors g1-v defaults off, existing native x86_64-unknown-linux-gnu edition2021. 12 Types + 46 inherited dependency roles =58 exact source roles. Scope exposes only descriptor-qualified DocDescriptor, DocValue and immutable borrowed DocDescView/DocView (semantic names), distinct from baseline closed Value; Model can select exact doc1-typed dependency and own path operations, cannot activate generic public Value, CV1, persistence, schema DDL or provider. No actual source/build/manifest, no runtime test.

Exact grant uses original RequestGrant/RetainedTicket/ChargedBuffer via Core narrow reexport, not direct Types→Resource. Construct under admitted owner scope/profile and descriptor edition. Check current authority/stop/grant before charged inspection; no semantic verdict on uninspected payload. Backing is native checked fallible measured Vec capacity, each independently retained key/leaf/child record charged; preserve charge through complete output transfer. Owned copy requires fresh admission, not allocating Clone. Atomic local construction and transfer; no public partial DocValue, no recursive destructor or unbounded native stack. Dispose private failed arena/child backing before refund; retain unresolved cleanup custody. Scope has arbitrary logical depth/count within actual granted work/host limits, no hardcoded semantic maxima. Serialization N/A local borrowed typed document: public nested codec, storage and external descriptor registry held.

Carrier: DocDescriptor separate immutable arena of descriptor nodes (each has nullable bool, kind Scalar with existing exact scalar descriptor | Object, declared ordered list of distinct checked Text member keys, each child descriptor index and optional flag | Seq with one homogeneous child descriptor index). Object names exact raw UTF8 bytes, canonical member order ascending byte comparison, no name normalization. Descriptor node IDs internal native indices, all child indices < parent index in admitted complete postorder input, root last and every node reachable, no cycles/dangling references; sharing same descriptor subtree allowed because immutable; validate every node and required scalar role using existing owner. Scope/version identity exact, no global ID/format assignment.

DocValue immutable arena separate from descriptor, root last, flat node array with child indices < parent index and exact descriptor node attachment. Value nodes Null (only if descriptor nullable), Scalar(existing immutable exact G1-V Value variant except Null), Object (ordered unique exact Text member key + child index from declared member, no undeclared field), Sequence (ordered child indices of same declared homogeneous child descriptor). Missing is absence of a declared optional member, not node; required member absent invalid. No sharing of actual value nodes within tree; each nonroot index has exactly one incoming parent occurrence, every node reachable, no dangling/cycle. This is tree value semantics with flat arena; descriptor may reuse child descriptors, value children own independent charged copies. Validate complete spans in postorder, recording parent occurrence counts under checked allocated scratch; descriptor-linked type match, scalar validation, optional/required/null checks, declared membership and child type complete before transfer. Objects sort keys by raw UTF8 with charged stable insertion, reject duplicates; sequence retains exact ordinal, not shape conversion. Use flat charged Vec<Node>, Object and Sequence children in their own charged backing; scalar bytes/numeric buffers retain own existing ticket. Drop traverses flat ownership, no recursive value destructor. No source structure mutation.

Accessors: DocDescView.kind/nullable, member_decl(&CheckedText)→Option<MemberDecl {optional,bool child:DocDescView}> only for Object, and seq_child→DocDescView only for Seq; invalid kind typed refusal, undeclared name None but Model treats unknown descriptor per profile, not observed Missing. DocView.state→Null|Scalar(&Value)|Object|Seq; descriptor() exact DocDescView, member(&CheckedText)→Result<Missing|Present(DocView)> only declared exact member on present Object, Missing only when declared optional absent; seq_len returns exact nonnegative count from measured arena using checked u64 on target and exposes no internal index; seq_index(&BigInt canonical nonnegative) compares exact against length before native conversion, returns Missing when >=length else borrowed Present(DocView). Null data never returned as Missing here, wrong container refuses, required absence constructor invalid. Accessors are checked borrowed non-authorizing views, tied to original carrier lifetime. Model ensures prefix/object authorization before any allowlisted accessor, owns Null/Missing descent semantics, typed Member/Index steps and public result release. Scope proof, not key/name string, grants access. Complete clone_owned(&DocValue,admitted grant) creates new independent payload and arena by charged postorder scan preserving witness/attachment/shape, no uncharged copies. Complete constructor also accepts newly assembled private tree input with explicit matching existing descriptor, so a separately authorized Model replacement stage can use it; this does not itself design patch/update effects or permit a write.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [array.contract.md](array.contract.md) · [map.contract.md](map.contract.md) · [composite.contract.md](composite.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [137-sdl-d1-path-state-and-bounds.md](../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md).

**REQ-DB17C371201E099CD593-R196-01.** Document value constructor MUST reject non-tree ownership, wrong scalar/container and incomplete descriptor evidence before returning an owning DocValue.

**TEST-DB17C371201E099CD593-R196-01 (NotRun; verifies REQ-DB17C371201E099CD593-R196-01).** DTV01 two parents pointing to same value child invalid, unreachable node invalid, expired grant while scalar copy incomplete yields no DocValue and source unchanged. Explicit Null vs missing position separate. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact DOC1-TYPED design selection. Model must separately qualify path authorization and profile; no public generic nested encoding, persistence or update authority; actual graph/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 216 — Transitively exact scalar result custody

**REQ-DB17C371201E099CD593-R216-01.** `Value::matches_attempt` MUST dispatch to every nested owner scalar comparison: Numeric checks both decimal/rational children, integer checks magnitude, Text/Bytes check exact retained buffer even empty. Null/Boolean carry no backing and are neutral for nested comparison only. No row/result envelope inherits an authority from neutral scalar values; Transaction/Core must independently verify exact outer row and result lineage and current release gate. Existing Value::release_checked delegates explicit disposal to owning scalar; no raw extraction, serialization, policy or owner transfer is added.

**TEST-DB17C371201E099CD593-R216-01.** Actual standalone fixture `nested_value_lineage_distinguishes_zero_empty_mixed_and_foreign` covers all variants, canonical mixed-rational/foreign and empty-backing controls, destination charged copies, no accounting change during comparisons and exact full held settlement. Scope is scalar backing verification, not an actual provider scan or final result transfer.

The specific scoped local checks do not assert overall production qualification or mutate existing profile activation; broad runtime evidence remains NotRun.


## Rev229 — atomic private typed batch and original custody

**REQ-DB17C371201E099CD593-R229-01.** Preserve all exact retained scalar backing reservations after uncertain custody through original nested Numeric and scalar owners. Null/Boolean have no retained backing. No cloning, release refund, or authorization.

**TEST-DB17C371201E099CD593-R229-01 (NotRun in design; verifies REQ-DB17C371201E099CD593-R229-01).** Standalone actual five retained scalar families fixture verifies positive retained charge pre-fence and refusal of subsequent release/admission/snapshot. No production terminal proof. Actual scoped local evidence separately registered.
