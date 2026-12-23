---
document_id: "SDB-DOC-F71BC5E2C3594C30A706"
title: "Rust contract: crates/samueldb-types/src/validation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 247
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-types/src/validation.rs"
contract_level: 4
design_path: "crates/samueldb-types/src/validation.contract.md"
implementation_path: "crates/samueldb-types/src/validation.rs"
parent_contract: "docs/implementation/crates/types.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F71BC5E2C3594C30A706-813FFB0E44","REQ-F71BC5E2C3594C30A706-6D2BA34116","REQ-F71BC5E2C3594C30A706-R148-01","REQ-F71BC5E2C3594C30A706-R148-02","REQ-F71BC5E2C3594C30A706-R223-01","REQ-F71BC5E2C3594C30A706-R228-01","REQ-F71BC5E2C3594C30A706-R229-01","REQ-F71BC5E2C3594C30A706-R231-01","REQ-F71BC5E2C3594C30A706-R236-01","REQ-F71BC5E2C3594C30A706-R247-01"]
test_ids: ["TEST-F71BC5E2C3594C30A706-A2E94225D0","TEST-F71BC5E2C3594C30A706-4F0E64211D","TEST-F71BC5E2C3594C30A706-3C46EDE415","TEST-F71BC5E2C3594C30A706-R148-01","TEST-F71BC5E2C3594C30A706-R148-02","TEST-F71BC5E2C3594C30A706-R223-01","TEST-F71BC5E2C3594C30A706-R228-01","TEST-F71BC5E2C3594C30A706-R229-01","TEST-F71BC5E2C3594C30A706-R231-01","TEST-F71BC5E2C3594C30A706-R236-01","TEST-F71BC5E2C3594C30A706-R247-01"]
referenced_requirement_ids: ["F08","F43","F68"]
prior_document_sha256: "c234c0663ea60f34f6c32afd36e039e3ed34bd533876d8efd554536b2ed24eac"
source_revision: "Rev145"
coverage_status: "R158 G1-V scoped semantic reconciliation; D4 disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9ad19329604cf04b268061f0c7d1121e2d4dc33efbd94e4290962e2750e05533"
paired_requirement_tests: [{"requirement":"REQ-F71BC5E2C3594C30A706-R148-01","test":"TEST-F71BC5E2C3594C30A706-R148-01","status":"NotRun"},{"requirement":"REQ-F71BC5E2C3594C30A706-R148-02","test":"TEST-F71BC5E2C3594C30A706-R148-02","status":"NotRun"},{"requirement":"REQ-F71BC5E2C3594C30A706-R223-01","test":"TEST-F71BC5E2C3594C30A706-R223-01","status":"NotRun"},{"requirement":"REQ-F71BC5E2C3594C30A706-R228-01","test":"TEST-F71BC5E2C3594C30A706-R228-01","status":"NotRun"},{"requirement":"REQ-F71BC5E2C3594C30A706-R229-01","test":"TEST-F71BC5E2C3594C30A706-R229-01","status":"NotRun"},{"requirement":"REQ-F71BC5E2C3594C30A706-R231-01","test":"TEST-F71BC5E2C3594C30A706-R231-01","status":"NotRun"},{"requirement":"REQ-F71BC5E2C3594C30A706-R236-01","test":"TEST-F71BC5E2C3594C30A706-R236-01","status":"NotRun"},{"requirement":"REQ-F71BC5E2C3594C30A706-R247-01","test":"TEST-F71BC5E2C3594C30A706-R247-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-types/src/validation.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-types/src/validation.rs` · **Owner:** [types authority](../../../docs/implementation/crates/types.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F43](../../../docs/implementation/features/F43.md), [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped typed input, expected schema/profile and epochs → accepted checked record or rejection

This file operates inside the types boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check lengths, domains, permissions and state prerequisites before effecting call; never add implied conversion

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidInput, Inexact, Unsupported or Denied as owner contract

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Schema epoch drift, forbidden field and over-bound input each refuse without staging mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed values, shape and ownership (R081)

Traverse the admitted typed tree against one descriptor basis and account for nodes, depth, byte spans and numeric work before retaining children. Do not report a later wrong type if an earlier scoped budget refusal prevented reaching it. A late invalid child discards the whole candidate and temporary reservations. Fixture: generous reserve reaches a malformed child, lower reserve produces only resource refusal, neither returns a partial validated object.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ValidateD1CKeyValue takes scoped descriptor, typed key span and row or KV payload span; prove type and canonicality before comparing an embedded primary cell to the separate key frame byte-for-byte. Validation of each frame independently does not establish their agreement. Fixture typed canonical Integer key 2 with key cell 3 rejects without offering Put, and an unauthorized row cannot disclose whether key or row would be malformed.

## Paired interface R091 · G04

[Integration rule G04](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g04) · [Counterpart](../../../crates/samueldb-types/src/type_descriptor.contract.md).

G04 ← crates/samueldb-types/src/type_descriptor.contract.md. RunPinnedTypeChecks(plan,value,scopedGrant) checks compatibility of the declared semantic type with the plan before inspecting authorized content, walks required fields and emits immutable validation evidence tied to the exact descriptor. Fixture missing full-row nullable slot fails (explicit Null may pass); otherwise matching bytes validated for another descriptor revision cannot satisfy the requested plan.

## Implementation acceptance R097-MODEL-22

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

For qualified D1C Integer key request two authorized canonical frames, key 2 and embedded row key 2 pass separate exact-frame and equality checks; embedded Integer 3 passes scalar decoding but fails overall key equality. Verify no row effect or terminal receipt on failure, and no scope-sensitive validation when denied before inspecting the protected row.

## End-to-end schedule R102-N06-2

[Implementation schedule N06](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n06) · [Step 1](../../../crates/samueldb-types/src/lib.contract.md#end-to-end-schedule-r102-n06-1) · [Step 3](../../../crates/samueldb-model/src/vector/mod.contract.md#end-to-end-schedule-r102-n06-3). Documentary acceptance only; not executed.

N06 role 2/3 · Validate both vectors [1,−2] and [4,2] under same frozen dimension/dtype and admitted exact shape proof, accounting for the whole owned value. Late third coordinate or wrong type yields no approved typed input; release validation scratch and never let a partial shape open scorer. Authorized type success alone is not exact candidate enumeration proof.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R102-N06 record the exact approved Integer dtype, dimension 2 and independent typed fixture components [1,−2] and [4,2]. Confirm successful validation retains only complete scoped vectors, and a late third coordinate or equal-magnitude wrong type yields no scorer invocation or retained partial candidate. Positive validation alone is not evidence of exact ranking coverage or a substituted comparator.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Take an admitted immutable descriptor and scope/role evidence from caller; validate domain and exact child/field shape within supplied resource ownership, then return scoped checked-value evidence. Canonical framing and outer grants belong to the codec/operation boundary, never a reverse types-to-encoding dependency. Missing descriptor edition, proven scope or full required slots blocks validation without claiming transaction success or invoking an alternate descriptor.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A fully inspected type/shape error refuses under the qualified typed role; if budget or authorization prevents inspection, emit only the applicable resource/scope refusal and no semantic claim. Partial validated cells never transfer as a checked record; release private checks and leave caller state unchanged. Retry must restore full pinned descriptor and authorization rather than validating remainder under a different generation.

## Master clause reconciliation R120 M08-047

[Pinned master clause M08-047](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L345-L345) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m08-047). Reviewed-partial; design only, runtime NotRun.

Register validation semantics by exact type and qualified operation so raw inspection, constructor normalization and strict persisted decode cannot accidentally share an accepting hook. Before typed result, carry the declared schema/type/profile to each child check, charging scope and exact consumption. An opaque export or prior success under different edition cannot satisfy typed validation, even when opaque payload size or display shape is unchanged.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required because namespace/type/descriptor scope and row shape must be proved before passing a checked value to overlay. Invalid field/tag or denied/unexamined payload cannot be repaired by implicit conversion or partial acceptance. Exit with fully owned qualified values, refusal before typed exposure or effects on incomplete shape, and exact admission precedence under [g1v resources errors and cv1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use admitted core/numeric/registry/error evidence to validate typed values; observable framing and transport signature decisions enter as scoped evidence, not types-owned operations. Leave authorization acquisition and writing at their governing callers; do not import encoding/security/transaction as alternate authorities. Missing schema-bound permitted descriptor, current scope or child evidence stops validation, not a provider lookup or typed success by coercion.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-ROW-CHECK: two legal typed row inputs differ only by primary Text key "b" versus "c"; compare separate supplied canonical key to the exact embedded primary cell before provisional effect. Wrong key is refusal despite fully valid individual values. Record observed TypeDescriptor/table basis, independent expected equality decision, and provider staging callback count zero for mismatch or wrong scope; no terminal effect inferred from shape validation.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-EXT-006 · Extension payload validator](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-006)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | L65: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L55: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F71BC5E2C3594C30A706-813FFB0E44 | 12 | requirement_group |
| REQ-F71BC5E2C3594C30A706-6D2BA34116 | 17 | requirement_group |
| TEST-F71BC5E2C3594C30A706-A2E94225D0 | 22 | evidence_group |
| TEST-F71BC5E2C3594C30A706-4F0E64211D | 55 | evidence_group |
| TEST-F71BC5E2C3594C30A706-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume caller-scoped pinned schema/descriptor and parsed exact logical values, expected role/profile, primary-cell proof and bounded grant; validate without stage/publish. Caller owns authorized scope and schema binding.

Controlling and related design paths: [types.md](../../../docs/implementation/crates/types.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [record.contract.md](record.contract.md) · [scalar.contract.md](scalar.contract.md) · [optional.contract.md](optional.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

### Normative behaviour and paired verification

**REQ-F71BC5E2C3594C30A706-R148-01.** MUST validate scope/profile/epoch before protected typed contents, check observable envelope/resource evidence before materialization, and then validate exact shape/domain before transfer. A valid value with insufficient budget is resource refusal not malformed semantics; no implied coercion.

**TEST-F71BC5E2C3594C30A706-R148-01 (NotRun; verifies REQ-F71BC5E2C3594C30A706-R148-01).** For denied handle with malformed protected inner field, inspect none; valid authorized Text length outside admitted grant returns ResourceExhausted, not InvalidValue based on size; valid grant and invalid UTF8 yields typed validation refusal. Count stage calls zero.

**REQ-F71BC5E2C3594C30A706-R148-02.** MUST verify full-row field count, nullability, primary key equality and exact descriptor edition as one logical acceptance. Late child failure produces no partial row and leaves preceding valid staged operation unchanged; cancellation cleanup inherits owner distinction.

**TEST-F71BC5E2C3594C30A706-R148-02 (NotRun; verifies REQ-F71BC5E2C3594C30A706-R148-02).** In G1-V relation with primary Bytes 00 FF, a valid-looking row primary Bytes 00 FE plus separate key 00 FF refuses; an omitted nullable cell refuses; corrected row under wrong epoch also refuses. Assert zero staged changes and preserved prior overlay.

### Applicability and open decisions

Validation does not own transport parse/framing, authorization decision, registry publication or transaction effects; exact codec frame identity checked by encoding and authorized models; release rules inherited.

**Open before D4:** Implementation order and evidence transfer must be validated at actual owner callback; unqualified nested/extension semantic validation remains gated.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

First G1-V typed validation consumes admitted Value/Record candidates and exact owner-projected descriptor/role/permit evidence: complete row shape, stable field roles, absence/Null, declared domains and typed equality of key/primary cell. For encoded inputs, framing/canonical proof and decoder-owned scope/extent evidence enter through existing encoding-owner route before Types claims semantic candidate. Types does not import encoding or inspect raw CV1 frames to normalize them; full-byte identity independently checked by encoding when constructing physical key/row values. Authorization is upstream current owner permit, never successful shape. Scope/unsupported role/refusal precedes protected inspection; proved malformed available extent vs resource exhaustion follows R156 decoder rules. No partial row transfer or stage/provider access on failure. Candidate and charge ownership pass to model/transaction; no epoch advance.

Controlling design references: [value.contract.md](value.contract.md) · [record.contract.md](record.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [validation.contract.md](../../samueldb-encoding/src/validation.contract.md) · [validation.contract.md](../../samueldb-schema/src/validation.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-F71BC5E2C3594C30A706-R223-01.** Durable structural role/value/key checks validate current exact original attempt and grant before inspecting values, then revalidate before success. Nested retained Values must match the exact attempt lineage; explicit Null only nullable field; no Boolean/Decimal/Rational key. Exact Integer/Text/Bytes comparator uses existing Numeric and byte comparisons under the original grant. No layout/current row presence or permission inferred.

**TEST-F71BC5E2C3594C30A706-R223-01 (verifies REQ-F71BC5E2C3594C30A706-R223-01).** Selected compile and existing logical scalar regression tests; actual protected durable descriptor-binding runtime remains held. Actual integrated evidence is recorded separately.


## Rev228 — private typed history and successive create inventory

**REQ-F71BC5E2C3594C30A706-R228-01.** Compare selected owner-retained same-ledger key to exact current-attempt query key only under same current durable descriptor. Current key must match exact current attempt lineage and key domain; old key must match same ledger and same domain; existing Numeric/lexicographic exact comparators reused. Caller alone proves retained historical owner and policy; helper never grants permission or chooses retained record.

**TEST-F71BC5E2C3594C30A706-R228-01 (NotRun in design; verifies REQ-F71BC5E2C3594C30A706-R228-01).** Actual linked Model history across distinct Core operations verifies retained Bytes and Integer keys with current inputs; wrong key type and stale cut refuse; prior profiles remain unchanged. Actual scoped local evidence separately registered.


## Rev229 — atomic private typed batch and original custody

**REQ-F71BC5E2C3594C30A706-R229-01.** MUST compare same declared domain and nullable policy: current input requires exact current attempt; retained value same ledger and caller-selected original immutable owner history. Null differs from all nonnull values. Use exact Numeric canonical integer components for Integer/Decimal/Rational equality without coercion or new normalization; exact Text/Bytes octets and Boolean. Revalidate descriptor before success. No retained data selection or permission here.

**TEST-F71BC5E2C3594C30A706-R229-01 (NotRun in design; verifies REQ-F71BC5E2C3594C30A706-R229-01).** Actual linked Model batch identical KV/Relation and normalized Decimal same-value refusals; wrong shape/domain refusal. Prior profile regressions. Actual scoped local evidence separately registered.

## R231 comparison of historical owner-selected key pairs

REQ-F71BC5E2C3594C30A706-R231-01: `compare_retained_durable_keys` MUST compare only two actual owner-selected historical retained keys under a live immutable declared key descriptor and same original resource ledger. Verify both declared domains, key role and current attempt; meter exact Numeric integer or payload octet comparison, recheck current descriptor; no conversion, copy, CV1-byte ordering, historical membership or authorization inferred. Model independently establishes exact cut membership and security owner authorization stays outside Types.

TEST-F71BC5E2C3594C30A706-R231-01 (NotRun): Actual Model range uses prior retained keys (-1, 2, 256, 9007199254740993), Text `aa` and `z`, Bytes empty and 00. Verify signed numeric and lexical payload order, no unauthorized comparison or stale/foreign result authority. Current typed bound comparison remains unchanged.


## R236 actual selected owner integration

Separate model-exact-arithmetic owner seam for already approved pure Model VEC/TS/QDATA/SCI exact operations. Accept existing G1-V TypeDescriptor for exact declared Integer or Rational domain, charge role/type inspection and reject Null/foreign retained backing using original grant, no current policy or transaction authority implied. Integer add/subtract/multiply/DivRem and Rational exact compare delegate directly to existing Numeric kernels; both quotient and remainder moved only on complete success, no duplicate arithmetic, approximation, coercion, implicit rounding or arbitrary callback. Old G1-V/D1C reexports unchanged. External original workspace numeric_roundtrip target fixture independently verifies −29/6→(−4,−5), 129-bit input square exact limbs, signed Rational ordering and denied foreign/type/Null/divisor/zero-work controls; complete output ownership settled. Fixture addition scratch only until an approved permanent test attachment, Model's existing selected fixture graph remains its owner.

REQ-F71BC5E2C3594C30A706-R236-01 / TEST-F71BC5E2C3594C30A706-R236-01 — runtime observation remains separate from this contract.


## Revision 247 — Exact comparison with independently admitted backing

**REQ-F71BC5E2C3594C30A706-R247-01.** Share existing private exact scalar equality (normalized Numeric integer coefficient/exponent or numerator/denominator, exact UTF8/Bytes, Boolean and Null); no new comparator or coercion. `equal_historical_fixture_values` validates both exact original historical descriptors/backings and grants independently, checks same actual instance/scope and distinct lineages and cross-ledger backing equality, then compares under charged exact owner and rechecks both attempts. No source/cut/projection authority or release.

**TEST-F71BC5E2C3594C30A706-R247-01 (NotRun in design; verifies REQ-F71BC5E2C3594C30A706-R247-01).** Verify F3 versus F4 exact price 12.3 versus 12.5 changed, F3 versus F6 same exact price and wide key equal, wrong domain/grant/role refusals; ordinary D1C Types regression and strict Clippy. Other scalar domains retain prior shared implementation tests.
