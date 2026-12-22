---
document_id: "SDB-DOC-587D7C21C6E3C7BB46D9"
title: "Rust contract: crates/samueldb-model/src/relational/row.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 172
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/relational/row.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/relational/row.contract.md"
implementation_path: "crates/samueldb-model/src/relational/row.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-587D7C21C6E3C7BB46D9-813FFB0E44","REQ-587D7C21C6E3C7BB46D9-6D2BA34116","REQ-587D7C21C6E3C7BB46D9-R153-01","REQ-587D7C21C6E3C7BB46D9-R153-02","REQ-587D7C21C6E3C7BB46D9-R161-01","REQ-587D7C21C6E3C7BB46D9-R164-01","REQ-587D7C21C6E3C7BB46D9-R171-01","REQ-587D7C21C6E3C7BB46D9-R172-01"]
test_ids: ["TEST-587D7C21C6E3C7BB46D9-A2E94225D0","TEST-587D7C21C6E3C7BB46D9-045C4D0ACB","TEST-587D7C21C6E3C7BB46D9-FCECD3959D","TEST-587D7C21C6E3C7BB46D9-R153-01","TEST-587D7C21C6E3C7BB46D9-R153-02","TEST-587D7C21C6E3C7BB46D9-R161-01","TEST-587D7C21C6E3C7BB46D9-R164-01","TEST-587D7C21C6E3C7BB46D9-R171-01","TEST-587D7C21C6E3C7BB46D9-R172-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "a28fa1def68baec828afa97f947253127e88fd1ad969abfd6f3da024d07ea6bf"
source_revision: "Rev145"
coverage_status: "R172 GROUP0 typed Integer grouped design; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a6334feaec44328ee2b193cc2accca9af626aeef6e3e40ee4b60ba3591786b04"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-587D7C21C6E3C7BB46D9-813FFB0E44","REQ-587D7C21C6E3C7BB46D9-6D2BA34116"],"dependency":["TEST-587D7C21C6E3C7BB46D9-FCECD3959D"],"verification":["TEST-587D7C21C6E3C7BB46D9-FCECD3959D"]}}
paired_requirement_tests: [{"requirement":"REQ-587D7C21C6E3C7BB46D9-R153-01","test":"TEST-587D7C21C6E3C7BB46D9-R153-01","status":"NotRun"},{"requirement":"REQ-587D7C21C6E3C7BB46D9-R153-02","test":"TEST-587D7C21C6E3C7BB46D9-R153-02","status":"NotRun"},{"requirement":"REQ-587D7C21C6E3C7BB46D9-R161-01","test":"TEST-587D7C21C6E3C7BB46D9-R161-01","status":"NotRun"},{"requirement":"REQ-587D7C21C6E3C7BB46D9-R164-01","test":"TEST-587D7C21C6E3C7BB46D9-R164-01","status":"NotRun"},{"requirement":"REQ-587D7C21C6E3C7BB46D9-R171-01","test":"TEST-587D7C21C6E3C7BB46D9-R171-01","status":"NotRun"},{"requirement":"REQ-587D7C21C6E3C7BB46D9-R172-01","test":"TEST-587D7C21C6E3C7BB46D9-R172-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-model/src/relational/row.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/relational/row.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped table, typed tuple key and field-ID map → normalized staged row image or typed authorized read projection.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
For G1-V/D1C complete row writes, require every field and do not materialize a default. Only an independently qualified schema/default profile may resolve omission, keeping explicit NULL distinct before constraint evaluation.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject malformed types or revoked/denied scope without returning hidden existing values or partial row effects.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Insert parent and child, then stage a malformed row and abort; no single staged row is visible to another reader.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Model façade, authority and relational binding (R082)

Normalize staged field input by stable ColumnID, then resolve qualified defaults and enforce constraints. Only in a separately qualified default-materialization profile may omitted x become declared default 7; G1-V/D1C complete rows refuse omitted x, and explicit typed Null stays Null or fails nullability. A masked read projection cannot be treated as the row image for full replacement because hidden original values are absent from the projection.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-003](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-003), [M09-013](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-013).

Local row staging attaches exact TableID, stable primary key, expected version and typed changed columns to the shared transaction candidate. Re-resolve dependencies and all effects at the authoritative decision, not at row-constructor success. Two concurrent updates bound to one row revision cannot both publish under the qualified optimistic profile; failed batches leave no independently committed row image.

## Implementation handoff R085

[Build order and qualification evidence](../../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input RowWriteRequest with pinned TableID, key and complete ordered cells; output provisional canonical row plus original version dependency. Validate scope, field completeness/typing and exact canonical key equality; then stage through writer overlay. Failure leaves entire previous overlay unchanged and drops scratch. Fixture: explicit nullable Decimal Null accepted; an omitted slot or mismatched key refused without staging.

## Paired interface R091 · G09

[Integration rule G09](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g09) · [Counterpart](../../../../crates/samueldb-model/src/relational/constraint.contract.md).

G09 → crates/samueldb-model/src/relational/constraint.contract.md. PrepareRowEffect(fullTypedInput,scopedDescriptor,originalVersion) produces a provisional complete row image after exact FieldID/type and key agreement. G1-V/D1C full-row path never inserts a default, including a nullable missing slot. Fixture explicit nullable Null passes validation when descriptor allows; omitted nullable cell or mismatched primary key yields no candidate for constraints.

## Implementation acceptance R096-MODEL-10

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

For D1C full-row insert against ordered key/text and nullable rational columns, send key Text('b'), key cell Text('b') and explicit Null rational: accept canonical complete staged row if scope allows. Change row key cell to Text('c') while separate key remains b: reject mismatched canonical identity even though both frames are valid and row shape correct. No root publish and prior staged row retained on failure.

## End-to-end schedule R098-N02-3

[Implementation schedule N02](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n02) · [Step 1](../../../../crates/samueldb-types/src/record.contract.md#end-to-end-schedule-r098-n02-1) · [Step 2](../../../../crates/samueldb-encoding/src/composite_encoding.contract.md#end-to-end-schedule-r098-n02-2). Documentary acceptance only; not executed.

N02 role 3/3 · Take complete frozen N02 row and separately scoped key at the writer overlay, verify key cell and separate canonical frame identical and expected base still bound to g. A valid separate key Text("b") is not Text("a"); refuse with previous overlay unchanged. Only after compound validation may the row be staged for owner publication, and neither earlier encode success nor interruption supplies a committed receipt.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R098-N02 collect exact separate canonical key 06 01 61, g-bound row 08 05 06 01 61 00 00 and independent assertion that primary-cell frame equals separate key. Observe writer overlay before stage and after negative alternative key 06 01 62: no row staged and original overlay intact. A positive typed row is merely provisional; exposing a terminal receipt before owner decision blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Consume qualified table descriptor and profile from scoped schema/catalog binding plus exact cells and separate key, then validate full row shape through type ownership and required canonical key agreement under the admitted storage-facing seam. Return provisional logical row effect to its writer; consumer performs authorization/decision and encoding, not a direct model→storage/codec dependency. Missing descriptor proof, key agreement or exact version blocks staging, not merely publication.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A typed G1-V/D1C complete row with explicit nullable Null can be staged; omitted nullable field, mismatched canonical separate key or stale descriptor refuses and leaves existing writer overlay unchanged. Release private candidate, never synthesize a default or commit outcome. Retry with complete authorized matching row and pinned writer; if authoritative outcome ever became uncertain, resolve original owner evidence instead of rewriting.

## Master clause reconciliation R121 M09-003

[Pinned master clause M09-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L361-L361) · [Reconciliation register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#m09-003). Reviewed-partial; design only, runtime NotRun.

In the first qualified complete-row profile, build one exact typed row from stable FieldIDs under the pinned table descriptor, represent all slots explicitly and compare separate primary key canonical frame to the key cell. A row shape-check is provisional, not mutation success: invalid key or omitted nullable slot leaves prior writer overlay unchanged. Any typed projection that omits unauthorized fields is not a replacement full row.

## Release qualification relevance R122

[Named release boundaries](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Independently qualified D1C: the durable typed row path needs full descriptor-bound CV1 row and separate primary key cell agreement under an authorized writer. Storage mode proof and effect authority remain separate from value qualification; cross-mode and wrong key/row pairing refuse before publish. Exit after exact row/key fixture plus durable reopen/recovery proofs for this mode; G1-V logical row evidence remains volatile only. See [d1c typed embedded profile](../../../../docs/implementation/70-d1c-typed-embedded-profile.md) and [d1c rows keys and reads](../../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Model may consume scoped field and table metadata via types/schema/catalog/core/error and deliver typed logical row plus key/version evidence to caller. Canonical byte agreement required by D1C is supplied by qualified codec/owner evidence, not a new model→encoding/storage edge. Invalid shape or unavailable key identity blocks staged effect; model cannot publish root or mint typed terminal state.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-VOL-ROW: privately stage exact Integer key 17 plus explicit nullable Decimal cell under authorized immutable descriptor. Old pinned reader sees prior absence; after one qualified root swap new reader sees key 17, Null and only CommittedVolatile proof, never durable receipt. Negative separate key 18 paired to row cell 17 must fail before stage. Keep roots/frontiers/effect counts in observed ledger distinct from typed value correctness.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-PRI-008 · Primitive Missing or omitted field](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-008)
- [TYPE-PRI-021 · Primitive Full-row sequence envelope](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-021)
- [TYPE-STR-001 · FixedLayoutRow](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-001)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Model façade, authority and relational binding (R082) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L41: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | L57: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R122 | Review section |
| Observability | L61: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-587D7C21C6E3C7BB46D9-813FFB0E44 | 12 | requirement_group |
| REQ-587D7C21C6E3C7BB46D9-6D2BA34116 | 17 | requirement_group |
| TEST-587D7C21C6E3C7BB46D9-A2E94225D0 | 22 | evidence_group |
| TEST-587D7C21C6E3C7BB46D9-045C4D0ACB | 61 | evidence_group |
| TEST-587D7C21C6E3C7BB46D9-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R085; L42: Input RowWriteRequest with pinned TableID, key and complete ordered cells; output provisional canonical row plus original version dependency. Validate scope, field completeness/typing and exact canonical key equality; then stage through writer overlay. Failure leaves entire previous overlay unchanged and drops scratch. Fixture: explicit nullable Decimal Null accepted; an omitted slot or mismatched key refused without staging. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: For G1-V/D1C complete row writes, require every field and do not materialize a default. Only an independently qualified schema/default profile may resolve omission, keeping explicit NULL distinct before constraint evaluation.; existing IDs REQ-587D7C21C6E3C7BB46D9-813FFB0E44, REQ-587D7C21C6E3C7BB46D9-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R127; L96: Model may consume scoped field and table metadata via types/schema/catalog/core/error and deliver typed logical row plus key/version evidence to caller. Canonical byte agreement required by D1C is supplied by qualified codec/owner evidence, not a new model→encoding/storage edge. Invalid shape or unavailable key identity blocks staged effect; model cannot publish root or mint typed terminal state.; existing IDs TEST-587D7C21C6E3C7BB46D9-FCECD3959D | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R116; L78: A typed G1-V/D1C complete row with explicit nullable Null can be staged; omitted nullable field, mismatched canonical separate key or stale descriptor refuses and leaves existing writer overlay unchanged. Release private candidate, never synthesize a default or commit outcome. Retry with complete authorized matching row and pinned writer; if authoritative outcome ever became uncertain, resolve original owner evidence instead of rewriting. | Review applicability and completeness |
| Acceptance evidence | L98–103, Implementation evidence packet R131; L102: G1-V specimen V131-VOL-ROW: privately stage exact Integer key 17 plus explicit nullable Decimal cell under authorized immutable descriptor. Old pinned reader sees prior absence; after one qualified root swap new reader sees key 17, Null and only CommittedVolatile proof, never durable receipt. Negative separate key 18 paired to row cell 17 must fail before stage. Keep roots/frontiers/effect counts in observed ledger distinct from typed value correctness.; existing IDs TEST-587D7C21C6E3C7BB46D9-FCECD3959D | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-587D7C21C6E3C7BB46D9-813FFB0E44, REQ-587D7C21C6E3C7BB46D9-6D2BA34116 and existing verification identifiers TEST-587D7C21C6E3C7BB46D9-FCECD3959D are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped tuple key and field ID map → complete staged row or projection. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [453-r122-master-dispositions-and-qualified-release-gates.md](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md) · [70-d1c-typed-embedded-profile.md](../../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [73-d1c-rows-keys-and-reads.md](../../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [422-r091-paired-failure-and-release-review.md](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md) · [458-r127-module-dependency-and-authority-round-two.md](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md).

### Normative behaviour and paired acceptance

**REQ-587D7C21C6E3C7BB46D9-R153-01.** MUST require complete rows and exact typed key agreement

**TEST-587D7C21C6E3C7BB46D9-R153-01 (NotRun; verifies REQ-587D7C21C6E3C7BB46D9-R153-01).** Table PK=7 and staged tuple key=8 with all fields supplied: refuse mismatching key; omission of nullable field does not materialize NULL under G1-V. (NotRun).

**REQ-587D7C21C6E3C7BB46D9-R153-02.** MUST deny hidden row/value disclosure in malformed or denied writes

**TEST-587D7C21C6E3C7BB46D9-R153-02 (NotRun; verifies REQ-587D7C21C6E3C7BB46D9-R153-02).** Writer denied field f2 submits malformed f1; refusal cannot return existing f2 or stage partial row. (NotRun).

### Applicability and remaining decisions

G1-V/D1C complete rows. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish scoped tuple key and field id map under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 158 — G1-V semantic reconciliation

### First volatile logical equality and private codec seam
For G1-V, the model row boundary checks exact same-domain typed primary cell equality with the independent typed key under the exact frozen complete FieldID layout; no direct encoding or storage dependency and no implicit type conversion. The approved R157 transaction adapter, independently using the admitted storage-api codec re-export, must check that the complete canonical private row's primary frame is byte-identical to the separate canonical key frame before transferring validated physical members to the storage port. Same payload with another tag, e.g. Text(x) versus Bytes(78), is not equality. This is an exact integrity seam for the selected nonpersistent representation, not D1C frame adoption or a separate codec inside model. A failed private encoding or check returns owner refusal with no stage effect and releases only candidate scratch; earlier admitted overlay and original caller values remain unchanged, except established transaction cancel/deadline terminal semantics. Existing types/record R157, schema validation, and model R131/R157 fixtures establish logical/physical equality and no-effect controls. Runtime storage mapping remains NotRun.

Controlling design references: [model.contract.md](../model.contract.md) · [record.contract.md](../../../samueldb-types/src/record.contract.md) · [validation.contract.md](../../../samueldb-schema/src/validation.contract.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [73-d1c-rows-keys-and-reads.md](../../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Synthetic D1C-ID1 mode 3 only. No profile activation, new dependency edge or independent receipt authority. Prior profiles unchanged.

Controlling design references: [71-d1c-catalog-records.md](../../../../docs/implementation/71-d1c-catalog-records.md) · [72-d1c-transaction-execution.md](../../../../docs/implementation/72-d1c-transaction-execution.md) · [73-d1c-rows-keys-and-reads.md](../../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**REQ-587D7C21C6E3C7BB46D9-R161-01.** MUST resolve pinned committed descriptor for existing mode 3 row framing and reject mismatched key, missing nullable slot or foreign identity before candidate write; release temporary decode storage only, keep admitted unrelated prior staging and caller values intact under existing cancellation policy.

**TEST-587D7C21C6E3C7BB46D9-R161-01 (NotRun; verifies REQ-587D7C21C6E3C7BB46D9-R161-01).** NotRun: Decode a full row for A with primary 7 against key 8, and separately drop the nullable slot. Both refuse before committing data; an earlier staged write on a different key remains privately staged and no receipt is minted.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

Separate opt-in G1-V typed reference query only; existing G1-V API and selectors are unchanged. The result MUST stage only declared projected fields from the one admitted typed row shape and reject any late shape mismatch before publishing the complete result. No executable code or production activation.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-587D7C21C6E3C7BB46D9-R164-01.** The result MUST stage only declared projected fields from the one admitted typed row shape and reject any late shape mismatch before publishing the complete result.

**TEST-587D7C21C6E3C7BB46D9-R164-01 (NotRun; verifies REQ-587D7C21C6E3C7BB46D9-R164-01).** Rows 1–2 are valid; row 3 lacks a required projected field. Reject result without returning rows 1–2 or a result cursor.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Proposed G1-V-AGG0 / agg0-global first exact typed local global serial reducer; separate opt-in only. No production activation, format/graph change, broad language function recognition or runtime qualification.

Controlling design references: [aggregation.contract.md](../../../samueldb-query/src/execution/aggregation.contract.md) · [validation.contract.md](../../../samueldb-schema/src/validation.contract.md) · [logical_plan.contract.md](../../../samueldb-query/src/logical_plan.contract.md).

**REQ-587D7C21C6E3C7BB46D9-R171-01.** MUST supply complete authorized values from the exact frozen layout for each reached row without inventing typed Null for absent or malformed stored slots. The model exposes field value and row visibility only; it neither computes partial measures nor binds original capability from matching data.

**TEST-587D7C21C6E3C7BB46D9-R171-01 (NotRun; verifies REQ-587D7C21C6E3C7BB46D9-R171-01).** NotRun: A reached row with stored NULL is recorded as nullable present; a distinct reached row with absent required slot aborts rather than returning the private counts from previous rows. No source row is rewritten.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

G1-V-GROUP0 / agg0-grouped, synthetic typed local serial design only. Existing AGG0 and native/SQL/SDL profiles remain unchanged; no format, dependency, or runtime activation.

Controlling design references: [aggregation.contract.md](../../../samueldb-query/src/execution/aggregation.contract.md) · [validation.contract.md](../../../samueldb-schema/src/validation.contract.md) · [logical_plan.contract.md](../../../samueldb-query/src/logical_plan.contract.md).

**REQ-587D7C21C6E3C7BB46D9-R172-01.** MUST deliver exact scoped group/reducer source roles from one complete qualified row, keeping explicit Null distinguishable from absent/malformed source. Never substitute a missing measured value or group key from another row, even if another output slot already has a partial value.

**TEST-587D7C21C6E3C7BB46D9-R172-01 (NotRun; verifies REQ-587D7C21C6E3C7BB46D9-R172-01).** NotRun: First row creates a private Null group; next row has no required grouping slot. Refuse complete output and leave source unchanged rather than counting malformed row as second member.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
