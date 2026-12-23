---
document_id: "SDB-DOC-786E50CDA39D59E7F36E"
title: "Rust contract: crates/samueldb-types/src/scalar.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 227
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-types/src/scalar.rs"
contract_level: 4
design_path: "crates/samueldb-types/src/scalar.contract.md"
implementation_path: "crates/samueldb-types/src/scalar.rs"
parent_contract: "docs/implementation/crates/types.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-786E50CDA39D59E7F36E-813FFB0E44","REQ-786E50CDA39D59E7F36E-6D2BA34116","REQ-786E50CDA39D59E7F36E-R148-01","REQ-786E50CDA39D59E7F36E-R148-02","REQ-786E50CDA39D59E7F36E-R158-01","REQ-786E50CDA39D59E7F36E-R216-01","REQ-786E50CDA39D59E7F36E-R224-01","REQ-786E50CDA39D59E7F36E-R227-01"]
test_ids: ["TEST-786E50CDA39D59E7F36E-A2E94225D0","TEST-786E50CDA39D59E7F36E-C5E10E3BB0","TEST-786E50CDA39D59E7F36E-374CE85C3B","TEST-786E50CDA39D59E7F36E-R148-01","TEST-786E50CDA39D59E7F36E-R148-02","TEST-786E50CDA39D59E7F36E-R158-01","TEST-786E50CDA39D59E7F36E-R216-01","TEST-786E50CDA39D59E7F36E-R224-01","TEST-786E50CDA39D59E7F36E-R227-01"]
referenced_requirement_ids: ["F08","F43","F68","P099"]
prior_document_sha256: "97170e949ba3b7b3054158fbd00f78e5dcb75aa22a72e33d574c3a1f2db60974"
source_revision: "Rev145"
coverage_status: "R158 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a2fb50c9a4b79e5379c39eccc78687e41ad6a4dbf2d26fd7db5a555d3d2adf8b"
paired_requirement_tests: [{"requirement":"REQ-786E50CDA39D59E7F36E-R148-01","test":"TEST-786E50CDA39D59E7F36E-R148-01","status":"NotRun"},{"requirement":"REQ-786E50CDA39D59E7F36E-R148-02","test":"TEST-786E50CDA39D59E7F36E-R148-02","status":"NotRun"},{"requirement":"REQ-786E50CDA39D59E7F36E-R158-01","test":"TEST-786E50CDA39D59E7F36E-R158-01","status":"NotRun"},{"requirement":"REQ-786E50CDA39D59E7F36E-R216-01","test":"TEST-786E50CDA39D59E7F36E-R216-01","status":"NotRun"},{"requirement":"REQ-786E50CDA39D59E7F36E-R224-01","test":"TEST-786E50CDA39D59E7F36E-R224-01","status":"NotRun"},{"requirement":"REQ-786E50CDA39D59E7F36E-R227-01","test":"TEST-786E50CDA39D59E7F36E-R227-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-types/src/scalar.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-types/src/scalar.rs` · **Owner:** [types authority](../../../docs/implementation/crates/types.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F43](../../../docs/implementation/features/F43.md), [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Versioned typed scalar/context → checked normalized semantic metadata

This file operates inside the types boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep metadata separate from ambient workstation configuration; bound conversion and overflow

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidValue or IncompatibleContext on unknowable source type

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Old version stays comparable only through declared conversion
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed values, shape and ownership (R081)

Validate primitive domain and context before conversion: do not consult locale for Text spelling, host float for exact numerics or ambient clock for typed coordinates. Bind any optional display metadata separately from comparator identity. Fixture: decomposed e plus combining acute and composed é remain distinct UTF-8 identities in CV1, even when a separately qualified collation declares them equivalent; neither is silently rewritten by scalar admission.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M08-003](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-003), [M08-009](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-009), [M08-010](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-010), [M08-015](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-015), [M39-046](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-046).

Dispatch primitives by exact type ID and descriptor; Bool cannot use integer truthiness, UTF-8 Text preserves valid original bytes, and Bytes accepts arbitrary octets without text validation. Registered identifier payload width is owned by its descriptor, not inferred from formatting. Test invalid UTF-8 accepted only as Bytes and a registered ID containing the same bytes as a generic Bytes value not becoming comparable by identity alone.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M08-011](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-011), [M08-012](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-012), [M08-013](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-013), [M08-014](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-014).

Validate a scalar only by its registered temporal domain: date calendar components do not become positions in an epoch, a time-of-day has no date, and a signed elapsed duration count is not an instant even if the carrier is the same integer. Fixture a timestamp descriptor rejects a bare duration and an invalid civil date on construction; no conversion tries the host clock or default zone.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AdmitTextBytes takes supplied exact byte span, declared Text or Bytes type and retained grant. Validate all Text bytes as strict UTF-8 after outer envelope checks; preserve byte identity including any originally admitted NUL (lexical SQL restrictions are separate). Bytes does not invoke Unicode validation. Fixture C3 A9 valid Text, C3 alone refuses Text yet may be a valid Bytes payload, never empty Text.

## Paired interface R092 · N11

[Integration rule N11](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n11) · [Counterpart](../../../crates/samueldb-model/src/key_value/entry.contract.md).

N11 → crates/samueldb-model/src/key_value/entry.contract.md. ValidateKVScalarCandidate takes exact declared scalar type, requested typed slot and qualified profile, validates canonical frame after authorized admission, and returns immutable scalar evidence, not presence/absence. Fixture empty bytes 07 00 is a legitimate candidate; 00 00 does not qualify a non-null D1C KV scalar even though Null is valid in a permitted nullable row field.

## Implementation acceptance R094-MODEL-20

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

At D1C exact key admission, Bytes([00,FF]) qualifies under declared Bytes with canonical frame 07 02 00 FF; same bytes under Text fail strict UTF-8 validation and in neither case imply coercion to the alternative domain. On malformed input release temporary bytes and return no compared/assigned key; retained canonical value remains charge-owned on success.

## End-to-end schedule R098-N01-2

[Implementation schedule N01](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n01) · [Step 1](../../../crates/samueldb-numeric/src/bigint.contract.md#end-to-end-schedule-r098-n01-1) · [Step 3](../../../crates/samueldb-encoding/src/numeric_encoding.contract.md#end-to-end-schedule-r098-n01-3). Documentary acceptance only; not executed.

N01 role 2/3 · Receive normalized I-N01 and its immutable Integer domain, validate scope and type before transferring retained number ownership. Compare to Text("4294967297"): valid Text but a wrong Integer slot cannot continue to the numeric codec. Denied/mismatched scalar releases only candidate ownership and stages no row.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Observe admitted R098-N01 exact Integer 4294967297, original typed domain, owned magnitude and authorized context independently of console display. Submit Text("4294967297") to the same Integer-only slot and check refusal without implicit conversion, retained typed value or codec dispatch. String equality, matching human output or success from another profile is a typed admission blocker.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Before typed scalar ownership transfer, require complete checked payload, exact target domain and scoped slot activation from the caller. Text validates strict UTF-8 while Bytes preserves octets; exact numerics retain their owning normalized type. Return one checked owned scalar to row/codec caller, not a structural receipt or authorization grant. Wrong tag/domain or unqualified Null slot blocks admission rather than initiating implicit conversion.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Qualified Text requires valid UTF-8; qualified Bytes may preserve the same octets even when invalid UTF-8. Wrong typed destination or malformed Text refuses without retagging to Bytes and without any string/numeric substitution. Drop only private candidate ownership; retry requires the same valid typed proof or a separately authorized and explicit destination/domain, not an inferred fallback from apparently similar display.

## Master clause reconciliation R119 M08-009

[Pinned master clause M08-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L296-L296) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m08-009). Reviewed-partial; design only, runtime NotRun.

Record Text payload identity as exact validated UTF-8 bytes, not a host locale string normalized for convenience. Empty Text and zero-byte-containing Text are distinct; downstream SQL0 lexical literal restrictions need not change admitted typed Text values. If a scoped descriptor selects a different collation, bind that comparison separately and do not rewrite Unicode spelling while claiming canonical round-trip identity.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required: one admitted exact scalar retains its own type and ownership, including distinct UTF-8 Text, raw Bytes and normalized numeric domains. Wrong tag, malformed UTF-8 or inadequate grant blocks scalar validation before row effects; no type guessing. Exit when exact fixture bytes and positive/negative type controls hold for the narrow set under [87 g1v resources errors and cv1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md); typed scalar proof never enables arbitrary composite or extension operation.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Authorized exact domain/edition enters through core/registry, with numeric dependency handling exact carriers as needed. Validate Text UTF-8 separately from owned Bytes, and return checked scalar, not a CV1 frame or row effect. No types→encoding/schema for tag coercion or default lookup; wrong type/invalid content or unavailable granted context stops transfer rather than interpreting display/shape as authority.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-BYTES-TEXT-EDGE: payload bytes C2 alone can be Bytes but not valid UTF-8 Text (missing continuation); payload C2 A2 can be valid Text under exact domain and remains distinct from Bytes. Independent UTF-8 validator/byte oracle and typed outcome/ownership evidence retained. Bad Text keeps no candidate and never silently retags to Bytes.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-PRI-002 · Primitive Boolean](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-002)
- [TYPE-PRI-003 · Primitive Integer](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-003)
- [TYPE-PRI-006 · Primitive Text](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-006)
- [TYPE-PRI-007 · Primitive Bytes](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-007)
- [TYPE-PRI-019 · Primitive Text normalization projection](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-019)
- [TYPE-NUM-002 · SignedFixedWidthIntegerAlias](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-002)
- [TYPE-NUM-003 · UnsignedFixedWidthIntegerAlias](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-003)
- [TYPE-STR-011 · ExplicitNull](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-011)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L53: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R113 | Review section |
| Serialization | L63: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R124 | Review section |
| Observability | L67: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-786E50CDA39D59E7F36E-813FFB0E44 | 12 | requirement_group |
| REQ-786E50CDA39D59E7F36E-6D2BA34116 | 17 | requirement_group |
| TEST-786E50CDA39D59E7F36E-A2E94225D0 | 22 | evidence_group |
| TEST-786E50CDA39D59E7F36E-C5E10E3BB0 | 67 | evidence_group |
| TEST-786E50CDA39D59E7F36E-374CE85C3B | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume qualified scalar descriptor/edition from registry/core, exact typed logical carrier, and admitted context; validate and preserve owned scalar distinct from encoded frame. Numeric operations/conversions delegated to numeric.

Controlling and related design paths: [types.md](../../../docs/implementation/crates/types.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [472-r141-universal-data-type-catalog-and-contracts.md](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [value.contract.md](value.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

### Normative behaviour and paired verification

**REQ-786E50CDA39D59E7F36E-R148-01.** MUST preserve UTF-8 Text without normalization, case/locale folding or conversion to Bytes; Bytes may contain non-UTF8; invalid Text cannot silently retag. Boolean false is separate from numeric zero and Null.

**TEST-786E50CDA39D59E7F36E-R148-01 (NotRun; verifies REQ-786E50CDA39D59E7F36E-R148-01).** Text carrier C3 28 refuses invalid UTF-8; Bytes(C3 28) succeeds; Text(65 CC 81) differs from Text(C3 A9). Boolean false, Integer(0), and nullable Null remain separate values and no automatic conversion.

**REQ-786E50CDA39D59E7F36E-R148-02.** MUST validate qualified scalar role and exact domain before transfer. G1-V only Integer/Text/Bytes key roles; Boolean/Decimal/Rational values cannot become ordered key by valid encoding or comparison elsewhere. Delegate exact numeric conversion and errors without float/truncation.

**TEST-786E50CDA39D59E7F36E-R148-02 (NotRun; verifies REQ-786E50CDA39D59E7F36E-R148-02).** Declare Rational value 2/3 within supported scalar context: accepts exact fraction; request ordered key Rational and Decimal value as Integer without conversion: both refuse. Integer(2^256+1) valid within admitted resources; small budget refusal must not downcast.

### Applicability and open decisions

Normalization belongs to numeric for exact number carriers; G1-V admitted value domains narrower than catalog of optional primitives. Wire tags and actual ordering frame belong to encoding.

**Open before D4:** Exact scalar API and actual grant-backed carrier tests; optional fixed width aliases, collation and extended semantics require independent qualification.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

Text and Bytes are private immutable scalar owner wrappers, each backing a separately retained ChargedBuffer<Vec<u8>> of Types-owned bytes and exact resource-owned RetainedTicket. Text validates complete admitted bytes by safe strict UTF-8 inspection before transfer; preserve valid octets including U+0000 and empty. Bytes preserves any payload, including invalid UTF-8. No lossy replacement, normalization, locale collation, descriptor-name restriction or inferred retag. Return only borrowed immutable octet view tied to carrier lifetime (Text may expose safe validated str view with same lifetime); never a mutable provider buffer, raw authority or owning uncharged clone. Explicit owned copy requires freshly admitted grant through Core's narrow resource-owner re-export; Types performs checked native and fallible reserve of Vec backing, then moves exact ticket and backing together, not a resource allocator. Malformed Text refuses before success; uninspected content receives only applicable scoped resource/refusal class. Text/Bytes same-domain key comparator is exact payload byte-lexicographic per 73, never tagged CV1 frame or normalized name comparator.

Controlling design references: [value.contract.md](value.contract.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [lib.contract.md](../../samueldb-core/src/lib.contract.md) · [validation.contract.md](../../samueldb-schema/src/validation.contract.md).

**REQ-786E50CDA39D59E7F36E-R158-01.** MUST retain distinct immutable Text and Bytes carriers and exact payload order with valid checked charge ownership.

**TEST-786E50CDA39D59E7F36E-R158-01 (NotRun; verifies REQ-786E50CDA39D59E7F36E-R158-01).** NotRun: empty Text, Text containing octets [65,0] and Bytes([65,0]) distinct; invalid [FF] refuses Text but Bytes retains it. Text("aa") < Text("z") despite lengths; deny explicit copy grant, no owned duplicate or changed original.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 216 — Exact attempt retained Text and Bytes identity

**REQ-786E50CDA39D59E7F36E-R216-01.** `CheckedText::matches_attempt` and `CheckedBytes::matches_attempt` MUST match their retained Resource buffer ticket against the exact original lineage, including empty strings and empty octet vectors that still hold zero-capacity tickets. No content inspection, normalization, UTF-8 revalidation, allocation, work charge, release or ownership conversion. Existing checked disposal and same-ledger semantics do not substitute attempt lineage.

**TEST-786E50CDA39D59E7F36E-R216-01.** Actual standalone fixture `nested_value_lineage_distinguishes_zero_empty_mixed_and_foreign` checks empty and nonempty Text/Bytes under exact lineage, same-ledger sibling and foreign backing rejection, charged copied backing matches destination, exact held counters restored after checked disposal.

The specific scoped local checks do not assert overall production qualification or mutate existing profile activation; broad runtime evidence remains NotRun.


## Rev224 — shared durable owner handoff

**REQ-786E50CDA39D59E7F36E-R224-01.** The existing UTF-8 validation owner is used by both owned CheckedText and borrowed D1C exact CV1 Text envelopes. Charge exact input/work before validation; no normalization, extra allocation or authority.

**TEST-786E50CDA39D59E7F36E-R224-01 (NotRun in design; verifies REQ-786E50CDA39D59E7F36E-R224-01).** Verify valid exact UTF8, malformed overlong input, unchanged typed value path and charged grant settlement. Actual independent local verification in separate register. No production storage qualification.


## Rev227 — private original custody and historical candidate inventory

**REQ-786E50CDA39D59E7F36E-R227-01.** CheckedBytes MUST preserve original retained charge in uncertain owner custody through same resource backing retain_unresolved. No copying or reinterpretation; checked settlement is separate.

**TEST-786E50CDA39D59E7F36E-R227-01 (NotRun in design; verifies REQ-786E50CDA39D59E7F36E-R227-01).** Verify selected and G1-V type suites, strict Clippy; integrate original uncertain private create key with resource custody fencing in Transaction. Actual positive terminal and uncertain native integration separately registered. Actual scoped local verification separately registered.
