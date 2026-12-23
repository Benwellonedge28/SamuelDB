---
document_id: "SDB-DOC-EADE3D952E2B567FB808"
title: "Rust contract: crates/samueldb-types/src/composite.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-types/src/composite.rs"
contract_level: 4
design_path: "crates/samueldb-types/src/composite.contract.md"
implementation_path: "crates/samueldb-types/src/composite.rs"
parent_contract: "docs/implementation/crates/types.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EADE3D952E2B567FB808-813FFB0E44","REQ-EADE3D952E2B567FB808-6D2BA34116","REQ-EADE3D952E2B567FB808-R148-01","REQ-EADE3D952E2B567FB808-R148-02","REQ-EADE3D952E2B567FB808-R193-01","REQ-EADE3D952E2B567FB808-R195-01","REQ-EADE3D952E2B567FB808-R196-01","REQ-EADE3D952E2B567FB808-R196-02","REQ-EADE3D952E2B567FB808-R235-01","REQ-EADE3D952E2B567FB808-R236-01"]
test_ids: ["TEST-EADE3D952E2B567FB808-A2E94225D0","TEST-EADE3D952E2B567FB808-1559B87472","TEST-EADE3D952E2B567FB808-462CB555EF","TEST-EADE3D952E2B567FB808-R148-01","TEST-EADE3D952E2B567FB808-R148-02","TEST-EADE3D952E2B567FB808-R193-01","TEST-EADE3D952E2B567FB808-R195-01","TEST-EADE3D952E2B567FB808-R196-01","TEST-EADE3D952E2B567FB808-R196-02","TEST-EADE3D952E2B567FB808-R235-01","TEST-EADE3D952E2B567FB808-R236-01"]
referenced_requirement_ids: ["F08","F43","F68","P099"]
prior_document_sha256: "2902c636419b1d21add558a492f2da79a4c91af5f2718606872b3fc4b28d4df6"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a8d5177ab64d42a0e3dce2e8e38399b2ed8f0877e3f96d1e0cf2bc0d4748fa02"
paired_requirement_tests: [{"requirement":"REQ-EADE3D952E2B567FB808-R148-01","test":"TEST-EADE3D952E2B567FB808-R148-01","status":"NotRun"},{"requirement":"REQ-EADE3D952E2B567FB808-R148-02","test":"TEST-EADE3D952E2B567FB808-R148-02","status":"NotRun"},{"requirement":"REQ-EADE3D952E2B567FB808-R193-01","test":"TEST-EADE3D952E2B567FB808-R193-01","status":"NotRun"},{"requirement":"REQ-EADE3D952E2B567FB808-R195-01","test":"TEST-EADE3D952E2B567FB808-R195-01","status":"NotRun"},{"requirement":"REQ-EADE3D952E2B567FB808-R196-01","test":"TEST-EADE3D952E2B567FB808-R196-01","status":"NotRun"},{"requirement":"REQ-EADE3D952E2B567FB808-R196-02","test":"TEST-EADE3D952E2B567FB808-R196-02","status":"NotRun"},{"requirement":"REQ-EADE3D952E2B567FB808-R235-01","test":"TEST-EADE3D952E2B567FB808-R235-01","status":"NotRun"},{"requirement":"REQ-EADE3D952E2B567FB808-R236-01","test":"TEST-EADE3D952E2B567FB808-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Approve case/member identity and set equality semantics plus qualified codec and resource staging."}
r195_review: {"disposition":"D4 candidate scoped as specified; owner approval pending","remaining_gate":"Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact DOC1-TYPED design selection. Model must separately qualify path authorization and profile; no public generic nested encoding, persistence or update authority; actual graph/runtime NotRun."}
approved_design_scopes: ["COLLECTION-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-types/src/composite.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-types/src/composite.rs` · **Owner:** [types authority](../../../docs/implementation/crates/types.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F43](../../../docs/implementation/features/F43.md), [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Registered component fields/operators and numeric context → checked combined value or typed operation

This file operates inside the types boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify component compatibility, preserve multiplicity/order policy and check work before combination

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidValue or Unsupported before materializing huge result

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Mismatched dimensions/default contexts reject while exact shape remains equal
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed values, shape and ownership (R081)

At composition, capture ordered child roles or the exact named set declared by the pinned descriptor; reject an unexpected role before publishing the assembled value. Two occurrences of the same valid child are not one child. Keep units, axis roles and typed comparison delegated to the owning profiles. Fixture: a two-role pair whose roles both have the same scalar type still distinguishes swapping its inputs; an unqualified comparison does not fall back to pointer or hash order.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M08-021](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-021), [M08-023](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-023), [M08-024](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-024), [M08-025](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-025), [M39-047](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-047).

Bind tuple children by ordered positions and exact arity; model union and enum via registered stable discriminants, with exactly the declared union payload or no enum payload. Charge nesting and validated parents before recursion; no trial decoding of unknown cases. Fixture known enum case with an attached payload refuses, and an unknown retired case is not interpreted as a same-shaped case.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindCompositeCase takes qualified tuple/union/enum descriptor edition, payload structure and stable case discriminator where declared. Validate declared arity and case existence before recursively validating payload, with no trial fallback to same-shaped variant. Fixture two union cases with same payload remain distinguished; retired case or enum attaching an extra payload returns no typed constructor result.

## Paired interface R092 · N06

[Integration rule N06](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n06) · [Counterpart](../../../crates/samueldb-encoding/src/validation.contract.md).

N06 → crates/samueldb-encoding/src/validation.contract.md. BindCompositeSchema freezes the registered descriptor edition, ordered tuple arity or union case-to-payload branch shape and validation policy. A known shape does not authorize a new codec tag. Fixture two cases with identical child types remain distinct; a removed case cannot be reinterpreted as its same-shaped successor.

## Implementation acceptance R097-MODEL-18

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

Within registered tuple profile exact shape (Integer,Text), (Integer(7),Text("7")) is admitted and positions remain distinguishable by declared role; swapping the typed positions refuses even when display strings match. If a union edition only admits case ID5 and its exact payload, an unregistered case ID6 cannot be tried against same tuple shape. Verify full owned result only on success, no repeated constructor attempts on refusal.

## End-to-end schedule R102-N05-2

[Implementation schedule N05](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n05) · [Step 1](../../../crates/samueldb-numeric/src/interval.contract.md#end-to-end-schedule-r102-n05-1) · [Step 3](../../../crates/samueldb-numeric/src/digit_count.contract.md#end-to-end-schedule-r102-n05-3). Documentary acceptance only; not executed.

N05 role 2/3 · If the registered finite interval descriptor/encoding is separately admitted, bind both canonical endpoint roles and closedness from the exact verified candidate [−36,−10] under one edition; two rational endpoints alone are not an ordinary tuple or CV1 tag assignment. Swapping endpoints gives reversed bounds and refuses before output; release provisional pair/child ownership without publishing partial structure.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R102-N05 under separately registered finite interval representation, compare observed role bindings and inclusive endpoint metadata against exact oracle [−36,−10] from the admitted arithmetic. Treat reversed endpoints as invalid, not sorted constructor inputs or an arbitrary Sequence adapter. Retained child or emitted canonical tag for an unqualified representation blocks signoff; no invented CV1 interval tag is required.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Take the registered composite shape, exact child domains/case discriminants and admission budget before constructing a tagged value. Preserve tuple/record/union roles and validate each child before returning one immutable value to model or encoding consumers. No new canonical tag assignment or storage shape in types; absent registered encoding constrains downstream transport, and an unregistered case or missing role invalidates construction itself.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A recognized union discriminant with exact declared payload is distinct from an unknown/retired case, even if its bytes resemble another valid branch. An enum attaching payload or a tuple with wrong arity also refuses instead of trial-decoding variants. Release unqualified candidate children before transfer and retry only with the correct authorized type/edition and exact case, not retired-ID remapping.

## Master clause reconciliation R117 M08-024

[Pinned master clause M08-024](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L314-L314) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m08-024). Reviewed-partial; design only, runtime NotRun.

Bind a union discriminator to its exact registered TypeID/version and case lineage before accepting payload. Same payload shape for cases A and B must not permit fallback decoding when A becomes unsupported after upgrade. Reuse archived representation only through authorized exact edition or separately qualified opaque preservation; unknown case is not enum-without-payload, and old case payload must not be reattached to a new case by ordinal.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later registered structured-value semantics: generic composite, union and enum admission does not follow first G1-V row Sequence or scalar framing. Require exact registered discriminant/role and declared payload shape, refusing unknown case rather than trial decode or alternate branch. Exit only with canonical and invalid-arity/edition controls scoped to the exact descriptor under [M08 composite and temporal types](../../../docs/implementation/master-subdesigns/M08-composite-and-temporal-types.md); no new wire tag implied.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Types may use registry/core/numeric/error for qualified descriptors, exact child values and typed refusal, but does not own encoding tags, storage layout or catalog state. Explicit registered case role and shape are passed in from authority, returning validated structure only. Missing case semantic or shape refuses without types→encoding to guess format or schema/catalog to replace unresolved descriptors.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-TYPED-COMPOSITE: under separately qualified descriptor an ordered (Integer,Text) tuple takes (−4,"−4") as distinct domains. Reverse positions or try a retired union discriminant with same payload shape and require typed rejection before owned output. Retain exact descriptor/case edition, independent arity/role table and observed zero transfer; no new default CV1 composite mode.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-STR-004 · PositionalTuple](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-004)
- [TYPE-STR-009 · TaggedUnion](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-009)
- [TYPE-EXT-012 · Typed set value](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-012)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L71: literal candidate | Review context |
| Determinism | L59: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L45: literal candidate | Review context |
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
| REQ-EADE3D952E2B567FB808-813FFB0E44 | 12 | requirement_group |
| REQ-EADE3D952E2B567FB808-6D2BA34116 | 17 | requirement_group |
| TEST-EADE3D952E2B567FB808-A2E94225D0 | 22 | evidence_group |
| TEST-EADE3D952E2B567FB808-1559B87472 | 61 | evidence_group |
| TEST-EADE3D952E2B567FB808-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume qualified tuple/union/set descriptor with declared positions, case discriminator or exact membership domain and typed child proofs; provide validated logical composite without physical codec or schema binding.

Controlling and related design paths: [types.md](../../../docs/implementation/crates/types.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [M08-composite-and-temporal-types.md](../../../docs/implementation/master-subdesigns/M08-composite-and-temporal-types.md) · [472-r141-universal-data-type-catalog-and-contracts.md](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md) · [array.contract.md](array.contract.md) · [map.contract.md](map.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [value.contract.md](value.contract.md).

### Normative behaviour and paired verification

**REQ-EADE3D952E2B567FB808-R148-01.** MUST validate positional arity and child identity; a tagged union accepts only the exact registered case and payload declared for its edition, with no trial decoding or reuse of retired case IDs.

**TEST-EADE3D952E2B567FB808-R148-01 (NotRun; verifies REQ-EADE3D952E2B567FB808-R148-01).** Under optional qualified tuple(Integer,Bytes), (Integer(5),Bytes([35])) validates; reversed roles fail. A retired union case identifier with identical payload type fails even if a current case accepts payload; no alternative case is chosen.

**REQ-EADE3D952E2B567FB808-R148-02.** MUST enforce set uniqueness by declared exact canonical identity, not display order or an unqualified comparator; refuse duplicate canonical members and unavailable equality evidence before owned output; no sorting claim for set query order.

**TEST-EADE3D952E2B567FB808-R148-02 (NotRun; verifies REQ-EADE3D952E2B567FB808-R148-02).** For separately qualified exact Decimal set, two normalized equivalent members Decimal(120,-1) and Decimal(12,0) are duplicates and strict input refuses; absent equality proof refuses before set creation. No failed child ownership escapes.

### Applicability and open decisions

G1-V row Sequence is restricted by record/descriptor authority, not general tuple/union/set activation. Canonical physical order and wire tags belong to encoding.

**Open before D4:** Qualified case registry, set equality and codec evidence, plus actual nested construction/resource behavior need review.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

Distinct composites have distinct semantics: tuple requires exact ordered descriptor components and count; union carries authorized case identity plus payload validated for that case; set requires qualified equality and complete duplicate validation. A repeated scalar is valid in a tuple but duplicate in a set under that comparator. Use charged staging and release only the fully validated composite; no generic normalization or set sorting implied by tuple representation.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-EADE3D952E2B567FB808-R193-01.** Composite admission MUST select member semantics by explicit descriptor/case and never infer equality or case from payload bytes alone.

**TEST-EADE3D952E2B567FB808-R193-01 (NotRun; verifies REQ-EADE3D952E2B567FB808-R193-01).** Tuple (7,7) accepted under its qualified ordered descriptor; set {7,7} refuses duplicate under exact Integer equality. Union case A requires integer, explicit case B requires text, so B carrying Int(7) refuses even if same display string.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Approve case/member identity and set equality semantics plus qualified codec and resource staging..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

COLLECTION-LOCAL1 common private scalar descriptor/admission and custody is defined in Types owner contract. Composite carrier variants Tuple with exact ordered descriptor and count, Union with exact case ID from admitted immutable case→scalar descriptor set and one payload, and SetInt with qualified exact Integer equality only (nonnullable). Tuple constructor validates count and every field, copies each under same parent. Union case ID exact, rejects unknown or mismatched payload type even same display; one case+payload transferred; no inference based on bytes. SetInt constructor validates every input Integer, stages owned values, exact comparison sorted ascending using checked insertion (binary search fallible exact comparator; no insertion after failed comparison). Equal => duplicate InvalidValue, including repeated identical owner value; no general set domain claim. Retain stable representation under insertion order regardless of input, but no public serialized order. Set membership binary search exact, absent false only after full private proof. Tuple ordinal and union chosen-case/payload access borrowed. No effectful callback.

Tuple/Union read access retains original descriptor/case witness and returns only borrowed immutable Value; SetInt membership is exact comparator proof.

Use existing native x86_64-unknown-linux-gnu and edition2021, default-off g1-v Types baseline 9 roles (lib, optional, record, scalar, type_descriptor, type_id, type_version, validation, value) plus only declared optional leaves. Types→Core, Numeric, Registry, Error; Core→Error, Resource, Registry; Registry→Error, Resource; Numeric→Resource, Error; Resource→Error; Error→none. All dependencies existing g1-v defaults off, including Numeric's exact 13 roles, Core 11, Registry 7 (discovery excluded), Resource 8 (priority excluded), Error 7. No direct Types→Resource edge: original resource-owned capabilities via Core narrow re-export. No dev/build/proc-macro/external edges, new source, actual manifest change or target. Private same-leaf unit fixtures, no public Value enum extension. Candidate selectors mutually exclusive and off by default. Actual graph/runtime NotRun.

The local typed operation uses the currently admitted RequestGrant and existing G1vError/resource owners. Validate controlling scope/profile and current clock/stop/grant in the documented native priority before inspecting admitted payload; return only the disposition reached on charged observations. Proved malformed domain uses InvalidValue; unsupported selected operation/profile Unsupported; exact scalar nontermination/inexact as existing; a missed inspection or allocation/work hold is ResourceExhausted, never a guessed semantic result. Native checked counters and fallible Vec/limb backing use exact measured capacity with original RetainedTicket and ChargedBuffer; every independently retained copy has its own held charge. Keep all intermediates and outputs private; peak accounting includes simultaneous live backing, checked before each acquisition. Dispose scratch before refund and retain unresolved custody if disposal unconfirmed. Hold no effectful locks across compute or cleanup; final local transfer rechecks admission and stop, transfers one complete owned result, with no partial publication or inference of database commit. Do not use native float, hidden allocation, infallible allocating Clone, unchecked code, fixed mathematical limits, or provider callbacks. No persistent/external format selected.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [lib.contract.md](lib.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [value.contract.md](value.contract.md) · [scalar.contract.md](scalar.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [array.contract.md](array.contract.md) · [map.contract.md](map.contract.md).

**REQ-EADE3D952E2B567FB808-R195-01.** Tuple, union and SetInt MUST enforce exact descriptor/case/membership semantics before transfer, without reducing distinct variant identity.

**TEST-EADE3D952E2B567FB808-R195-01 (NotRun; verifies REQ-EADE3D952E2B567FB808-R195-01).** CL02: tuple(7,7) valid, SetInt [7,7] duplicate invalid; set [5,−1,2] yields [−1,2,5], membership 2 true. Union case requiring Text rejects Integer(7) despite same display. Rust NotRun.

**Design handoff disposition:** D4 candidate scoped as specified; owner approval pending.

**Remaining gate:** Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-types/src/composite.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): COLLECTION-LOCAL1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-EADE3D952E2B567FB808-R196-01.** Preserve exact approved role crates/samueldb-types/src/composite.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-EADE3D952E2B567FB808-R196-01 (NotRun; verifies REQ-EADE3D952E2B567FB808-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-types/src/composite.contract.md membership and scope COLLECTION-LOCAL1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Own document arena composition checks and parent attachment, flat immutable child indices and lifetime, including one incoming edge per actual value node and no recursive ownership. Existing flat Tuple/Union/SetInt candidate remains separate.

DOC1-TYPED proposed default-off Types selector doc1-typed, implies existing g1-v in Types and selects exactly baseline 9 (lib,optional,record,scalar,type_descriptor,type_id,type_version,validation,value) plus array,map,composite. All other optional Types siblings excluded; no collection-local1 co-selection. Existing direct normal Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none; dependency selectors g1-v defaults off, existing native x86_64-unknown-linux-gnu edition2021. 12 Types + 46 inherited dependency roles =58 exact source roles. Scope exposes only descriptor-qualified DocDescriptor, DocValue and immutable borrowed DocDescView/DocView (semantic names), distinct from baseline closed Value; Model can select exact doc1-typed dependency and own path operations, cannot activate generic public Value, CV1, persistence, schema DDL or provider. No actual source/build/manifest, no runtime test.

Exact grant uses original RequestGrant/RetainedTicket/ChargedBuffer via Core narrow reexport, not direct Types→Resource. Construct under admitted owner scope/profile and descriptor edition. Check current authority/stop/grant before charged inspection; no semantic verdict on uninspected payload. Backing is native checked fallible measured Vec capacity, each independently retained key/leaf/child record charged; preserve charge through complete output transfer. Owned copy requires fresh admission, not allocating Clone. Atomic local construction and transfer; no public partial DocValue, no recursive destructor or unbounded native stack. Dispose private failed arena/child backing before refund; retain unresolved cleanup custody. Scope has arbitrary logical depth/count within actual granted work/host limits, no hardcoded semantic maxima. Serialization N/A local borrowed typed document: public nested codec, storage and external descriptor registry held.

Carrier: DocDescriptor separate immutable arena of descriptor nodes (each has nullable bool, kind Scalar with existing exact scalar descriptor | Object, declared ordered list of distinct checked Text member keys, each child descriptor index and optional flag | Seq with one homogeneous child descriptor index). Object names exact raw UTF8 bytes, canonical member order ascending byte comparison, no name normalization. Descriptor node IDs internal native indices, all child indices < parent index in admitted complete postorder input, root last and every node reachable, no cycles/dangling references; sharing same descriptor subtree allowed because immutable; validate every node and required scalar role using existing owner. Scope/version identity exact, no global ID/format assignment.

DocValue immutable arena separate from descriptor, root last, flat node array with child indices < parent index and exact descriptor node attachment. Value nodes Null (only if descriptor nullable), Scalar(existing immutable exact G1-V Value variant except Null), Object (ordered unique exact Text member key + child index from declared member, no undeclared field), Sequence (ordered child indices of same declared homogeneous child descriptor). Missing is absence of a declared optional member, not node; required member absent invalid. No sharing of actual value nodes within tree; each nonroot index has exactly one incoming parent occurrence, every node reachable, no dangling/cycle. This is tree value semantics with flat arena; descriptor may reuse child descriptors, value children own independent charged copies. Validate complete spans in postorder, recording parent occurrence counts under checked allocated scratch; descriptor-linked type match, scalar validation, optional/required/null checks, declared membership and child type complete before transfer. Objects sort keys by raw UTF8 with charged stable insertion, reject duplicates; sequence retains exact ordinal, not shape conversion. Use flat charged Vec<Node>, Object and Sequence children in their own charged backing; scalar bytes/numeric buffers retain own existing ticket. Drop traverses flat ownership, no recursive value destructor. No source structure mutation.

Accessors: DocDescView.kind/nullable, member_decl(&CheckedText)→Option<MemberDecl {optional,bool child:DocDescView}> only for Object, and seq_child→DocDescView only for Seq; invalid kind typed refusal, undeclared name None but Model treats unknown descriptor per profile, not observed Missing. DocView.state→Null|Scalar(&Value)|Object|Seq; descriptor() exact DocDescView, member(&CheckedText)→Result<Missing|Present(DocView)> only declared exact member on present Object, Missing only when declared optional absent; seq_len returns exact nonnegative count from measured arena using checked u64 on target and exposes no internal index; seq_index(&BigInt canonical nonnegative) compares exact against length before native conversion, returns Missing when >=length else borrowed Present(DocView). Null data never returned as Missing here, wrong container refuses, required absence constructor invalid. Accessors are checked borrowed non-authorizing views, tied to original carrier lifetime. Model ensures prefix/object authorization before any allowlisted accessor, owns Null/Missing descent semantics, typed Member/Index steps and public result release. Scope proof, not key/name string, grants access. Complete clone_owned(&DocValue,admitted grant) creates new independent payload and arena by charged postorder scan preserving witness/attachment/shape, no uncharged copies. Complete constructor also accepts newly assembled private tree input with explicit matching existing descriptor, so a separately authorized Model replacement stage can use it; this does not itself design patch/update effects or permit a write.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [value.contract.md](value.contract.md) · [array.contract.md](array.contract.md) · [map.contract.md](map.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [137-sdl-d1-path-state-and-bounds.md](../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md).

**REQ-EADE3D952E2B567FB808-R196-02.** Complete document composite MUST verify all descriptor attachments and tree closure before atomic transfer, with independent charged copies.

**TEST-EADE3D952E2B567FB808-R196-02 (NotRun; verifies REQ-EADE3D952E2B567FB808-R196-02).** DTC01 a valid Object with nested Seq(Int) preserves order and child descriptor; duplicate pointer use/backedge/unreachable node invalid. Clone with final child hold denied drops all private copies, never changes source. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact DOC1-TYPED design selection. Model must separately qualify path authorization and profile; no public generic nested encoding, persistence or update authority; actual graph/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R235 actual selected local owner integration

Implement private Tuple/Union/SetInt with exact descriptor context/order and immutable case identity. All tuple inputs checked before retained copying; selected case payload validated, unknown/duplicate case identities refuse. SetInt uses existing exact Integer comparator, charged binary search and precharged insertion shift; duplicate equality refuses, no overwrite/normalization. Isolated CL02 verifies tuple duplicate permitted, set duplicate forbidden, sorted negative/positive values, membership and wrong union case refusal. No public carrier or wire. Scratch-only fixture evidence separate.

REQ-EADE3D952E2B567FB808-R235-01 / TEST-EADE3D952E2B567FB808-R235-01 — runtime observation remains separate from this contract.


## R236 actual selected owner integration

Implement approved DOC1-TYPED flat postorder descriptor and value arenas. Descriptor child indices strictly precede parent, root last and complete reachability proven; shared descriptor nodes allowed. Exact ordered distinct raw Text declaration keys, nullable flag, existing scalar TypeDescriptor/compatible TypeContext, sequence child link. Value tree must have exactly one incoming edge per nonroot and matching original descriptor attachments; Null only declared nullable, Scalar excludes Null, Object exact declared members and required coverage with charged raw-key insertion, Sequence exact homogeneous order. Flat independently charged child/key/scalar backing; no recursive destructor, no raw public traversal ID. Owner views expose descriptor kind/nullability, declared member/sequence child and nonnegative exact Index validation; actual member optional Missing only and sequence out-of-range Missing, explicit Null distinct. Complete clone and scalar-slot reconstruction create independently charged whole immutable tree and preserve topology/descriptor; replacement target must be exact original arena borrowed view, proven scalar descriptor and valid type/nullability, unique target; Model owns path permission and ordered operation/coalescing, this is structural reconstruction only, not mutation or persistence authority. External host fixture (existing registered numeric_roundtrip target, scratch-only addition) exercises tree shape, shared value refusal, required/unknown/optional distinction, explicit null, wide/negative index, independent clone, exact original-view replacement, duplicate/foreign-view refusal and cancellation with no retained partial output. No nested Value variant or wire format.

REQ-EADE3D952E2B567FB808-R236-01 / TEST-EADE3D952E2B567FB808-R236-01 — runtime observation remains separate from this contract.
