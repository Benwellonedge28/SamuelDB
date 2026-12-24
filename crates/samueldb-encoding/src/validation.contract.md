---
document_id: "SDB-DOC-7590E1C637533C73814B"
title: "Rust contract: crates/samueldb-encoding/src/validation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-encoding/src/validation.rs"
contract_level: 4
design_path: "crates/samueldb-encoding/src/validation.contract.md"
implementation_path: "crates/samueldb-encoding/src/validation.rs"
parent_contract: "docs/implementation/crates/encoding.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7590E1C637533C73814B-813FFB0E44","REQ-7590E1C637533C73814B-6D2BA34116","REQ-7590E1C637533C73814B-R148-01","REQ-7590E1C637533C73814B-R148-02","REQ-7590E1C637533C73814B-R158-01","REQ-7590E1C637533C73814B-R159-01","REQ-7590E1C637533C73814B-R160-01","REQ-7590E1C637533C73814B-R161-01","REQ-7590E1C637533C73814B-R162-01","REQ-7590E1C637533C73814B-R163-01","REQ-7590E1C637533C73814B-R196-01","REQ-7590E1C637533C73814B-R235-01"]
test_ids: ["TEST-7590E1C637533C73814B-A2E94225D0","TEST-7590E1C637533C73814B-4F0E64211D","TEST-7590E1C637533C73814B-3C46EDE415","TEST-7590E1C637533C73814B-R148-01","TEST-7590E1C637533C73814B-R148-02","TEST-7590E1C637533C73814B-R158-01","TEST-7590E1C637533C73814B-R159-01","TEST-7590E1C637533C73814B-R160-01","TEST-7590E1C637533C73814B-R161-01","TEST-7590E1C637533C73814B-R162-01","TEST-7590E1C637533C73814B-R163-01","TEST-7590E1C637533C73814B-R196-01","TEST-7590E1C637533C73814B-R235-01"]
referenced_requirement_ids: ["ERR-ORDER","F08","F09","F61","F64"]
prior_document_sha256: "dc52e20b49e497d7c36e265f5f2c45530b9293808c11f15b16c1981477fc423d"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c57f062c1311c7e93b7e7bd01aa29e59d68af8a589716214f464bb583e79d2ad"
paired_requirement_tests: [{"requirement":"REQ-7590E1C637533C73814B-R148-01","test":"TEST-7590E1C637533C73814B-R148-01","status":"NotRun"},{"requirement":"REQ-7590E1C637533C73814B-R148-02","test":"TEST-7590E1C637533C73814B-R148-02","status":"NotRun"},{"requirement":"REQ-7590E1C637533C73814B-R158-01","test":"TEST-7590E1C637533C73814B-R158-01","status":"NotRun"},{"requirement":"REQ-7590E1C637533C73814B-R159-01","test":"TEST-7590E1C637533C73814B-R159-01","status":"NotRun"},{"requirement":"REQ-7590E1C637533C73814B-R160-01","test":"TEST-7590E1C637533C73814B-R160-01","status":"NotRun"},{"requirement":"REQ-7590E1C637533C73814B-R161-01","test":"TEST-7590E1C637533C73814B-R161-01","status":"NotRun"},{"requirement":"REQ-7590E1C637533C73814B-R162-01","test":"TEST-7590E1C637533C73814B-R162-01","status":"NotRun"},{"requirement":"REQ-7590E1C637533C73814B-R163-01","test":"TEST-7590E1C637533C73814B-R163-01","status":"NotRun"},{"requirement":"REQ-7590E1C637533C73814B-R196-01","test":"TEST-7590E1C637533C73814B-R196-01","status":"NotRun"},{"requirement":"REQ-7590E1C637533C73814B-R235-01","test":"TEST-7590E1C637533C73814B-R235-01","status":"NotRun"}]
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified."}
---

# Rust contract: crates/samueldb-encoding/src/validation.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-encoding/src/validation.rs` · **Owner:** [encoding authority](../../../docs/implementation/crates/encoding.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F09](../../../docs/implementation/features/F09.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped typed input, expected schema/profile and epochs → accepted checked record or rejection

This file operates inside the encoding boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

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

## Canonical codec admission and publication (R081)

At the operation boundary, enforce handle/scope/profile before protected content, then observable envelope and grants, then type checks inside exact consumption. A valid frame prefix must not leak output when the enclosing top-level record has trailing bytes, and cannot qualify a descriptor-bound row without shape evidence. Fixture: Text(ab) followed by 00 is a top-level refusal; denied scope suppresses details; valid oversized grant refusal makes no claim about unexamined bytes.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ClassifyValueAdmission takes authorization result, observable framing, bounded parent grant and typed expectations; do not inspect protected content after scope refusal or assert inner error beyond a denied grant. Validate exact consumed bytes before handing owned value to transaction staging, which separately owns publication. Fixture identical inner malformed body yields non-disclosure when scope denies, ResourceExhausted when otherwise-authorized grant cannot admit inspection, and InvalidValue or named codec refusal when fully inspected.

## Paired interface R092 · N06

[Integration rule N06](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n06) · [Counterpart](../../../crates/samueldb-types/src/composite.contract.md).

N06 ← crates/samueldb-types/src/composite.contract.md. ValidateQualifiedCompositeEnvelope first checks the actually admitted codec and caller scope, then verifies exact case/arity with registered descriptor only when that codec admits the structure. Fixture unsupported union data cannot be decoded using CV1 generic Sequence as a substitute; if a separately qualified envelope admits cases, extra bytes/unknown case refuse without producing a partial value.

## Implementation acceptance R096-MODEL-28

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

Use an unauthorized request with malformed inner body: output only non-disclosing policy refusal before protected inspection. For authorized exact record frame 07 01 FF, complete check yields Bytes([FF]); 07 02 FF is truncated and admits no sound partial result. Separate ungranted inspection from materially checked malformed bytes; every rejected path drops temporary ownership and has zero transaction staging callbacks.

## End-to-end schedule R101-N06-3

[Implementation schedule N06](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n06) · [Step 1](../../../crates/samueldb-model/src/media/revision.contract.md#end-to-end-schedule-r101-n06-1) · [Step 2](../../../crates/samueldb-model/src/media/mod.contract.md#end-to-end-schedule-r101-n06-2). Documentary acceptance only; not executed.

N06 role 3/3 · If separately requested and qualified for typed export, retain original range as Bytes and validate exact CV1 07 02 10 20 at its carrier boundary. A supplied Text encoding or prefix 07 02 10 refuses; already-lost MEDIA1 authorization cannot be repaired by codec success. Release private owned candidate and never produce partial raw/typed output.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R101-N06 verify authorized complete Bytes frame 07 02 10 20 with exact scope/consumption and independent evidence that output is original interval [1,3) of [08,10,20,30] when that media seam is qualified. Control 07 02 10 must never return validated partial Bytes; denied scope stops prior to protected checks. Any stage callback, returned value or retained work reservation on rejected input blocks the gate.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require scope/role admission from the calling owner before protected payload checks; validate bounded observable framing and reserve resources, then exact semantic type/consumption with owning dependencies. Transfer only complete checked value evidence; staging and conflict checks remain with the mutation owner. If budget prevents inner inspection, refuse resources without claiming a semantic defect or returning the validated prefix as a usable value.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Denied handle/scope terminates without protected body inspection; insufficient bounded grant yields resource refusal without semantic verdict. Only complete authorized inspection may classify malformed typed contents. In each refusal retain no decoded value or effect and close scratch; a renewed authorized attempt must check whole envelope under the eligible profile rather than resuming a checked prefix at a different scope.

## Master clause reconciliation R120 M11-008

[Pinned master clause M11-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L586-L586) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m11-008). Reviewed-partial; design only, runtime NotRun.

The admitted CV1 Null frame is exactly tag 00 plus zero payload length; it is not Missing, absent KeyValue result or an empty Text frame. Reject nonzero Null payload and enforce the qualified slot role after framing checks. A complete nullable full-row field may admit typed Null, while D1C KV value/key must refuse it; valid Null framing cannot prove semantic admission by itself.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Independently qualified D1C when validating durable typed objects: CRC/header success, canonical value checks and expected descriptor/authority agreement are separate prerequisites. Missing protected/scoped proof, noncanonical value or absent exact key/row match blocks trusted reconstruction and no partial value is released. Exit with negative object/key/row fixtures and authorized replay/checkpoint consistency for mode 2, under [d1c typed embedded profile](../../../docs/implementation/70-d1c-typed-embedded-profile.md) and [d1c rows keys and reads](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Validate authorized bounded frame using allowed type/numeric/resource/platform/error interfaces; caller supplies policy/descriptor evidence and transaction owner handles effects. Keep physical framing and typed checking distinct; no encoding→schema/catalog/transaction edge to materialize a value or authorize a write. Missing scope, insufficient inspection grant or incomplete exact span means no checked typed result, not partial success.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-ERR-ORDER: protected/malformed scoped value request denied before body inspection; authorized frame 07 02 00 FF with adequate grant succeeds, while a valid authorized frame exceeding admitted byte grant refuses without asserting malformed inner payload not examined. Record owner boundary scope/admission trace and no unauthorized semantic callback/owned output on refused cases, proving refusal precedence rather than exact text of diagnostics.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-008

**Malformed inner exceeded grant.**

- **Input and exact expected result:** Use canonical length declaring the complete 10^10000 Integer frame but gate the scoped byte admission below that declared extent; do not inspect inner candidate purported leading-zero defect. Expected observed resource refusal is not a typed verdict on unread bytes. With adequate grant, independently supplied valid frame passes; reachable noncanonical magnitude fails.
- **Scope, failure and reviewer evidence:** Reviewer preserves separate envelope/reservation and typed validation phases, checked expected 4154-byte payload and zero partial typed output. Valid large magnitude cannot be declared malformed solely for physical quota.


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
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | L83: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | L1: Rust contract: crates/samueldb-encoding/src/validation.rs | Review section |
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
| REQ-7590E1C637533C73814B-813FFB0E44 | 12 | requirement_group |
| REQ-7590E1C637533C73814B-6D2BA34116 | 17 | requirement_group |
| TEST-7590E1C637533C73814B-A2E94225D0 | 22 | evidence_group |
| TEST-7590E1C637533C73814B-4F0E64211D | 55 | evidence_group |
| TEST-7590E1C637533C73814B-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Caller-authorized scope/profile, observable frame, pinned descriptor/role and live resource grant → complete checked value evidence or typed refusal with no semantic effect; never independent security authority or transaction staging.

Controlling and related design paths: [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [error.md](../../../docs/implementation/crates/error.md) · [resource.md](../../../docs/implementation/crates/resource.md) · [types.md](../../../docs/implementation/crates/types.md) · [decoder.contract.md](decoder.contract.md).

### Normative behaviour and paired verification

**REQ-7590E1C637533C73814B-R148-01.** MUST enforce prior 87 order: handle/scope/profile first, then observable bounded header/reserve, then semantic validation. Denied scope stops protected body inspection; valid oversized input budget refusal is ResourceExhausted without unexamined semantic verdict. Cancel at bounded work points, release tentative ownership.

**TEST-7590E1C637533C73814B-R148-01 (NotRun; verifies REQ-7590E1C637533C73814B-R148-01).** Three fixtures: denied scope with same malformed protected body as authorized attempt yields safe denial with zero body inspection; authorized, valid envelope and inadequate grant yields resource refusal before materializing; authorized adequate grant and invalid shortest UTF-8 text yields typed invalidity. Record counters/phase and no transferred value.

**REQ-7590E1C637533C73814B-R148-02.** MUST require exact authorized extent and complete pinned descriptor checks before returning evidence; top-level trailing bytes or stale descriptor invalidates entire candidate even if prefix valid. Do not stage or grant commit on validation; renewed attempt starts whole envelope with current owner proof.

**TEST-7590E1C637533C73814B-R148-02 (NotRun; verifies REQ-7590E1C637533C73814B-R148-02).** Text(ab) 06 02 61 62 plus 00 trailing: complete-envelope refusal (no successful prefix handoff). Valid descriptor-bound row containing explicit nullable Null with old scope/descriptor evidence: refuse mismatch, no live catalog lookup fallback or transaction call. Inject cancellation after first child and check retired scratch.

### Applicability and open decisions

No authorization, type registry, catalog mutation, durable publication or retry resolution. Inherited error taxonomy from qualified scope; no invented codes. No F1 or wider codec unless caller independently qualified.

**Open before D4:** Instrument caller/decoder allocation and admission precedence in actual implementation; error mapping and exact role evidence independently required.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### G1-V outer extent tie reconciliation
Inherit the approved decoder R156 complete-span rules. Scope/handle/profile and already controlling cancellation checks precede access; ensure observable prefix inspection is granted. The confirmed canonical prefix exceeding actual authorized enclosing bytes proves InvalidValue before payload reserve, including simultaneous too-small payload budget. A canonical exact available body exceeding the admitted materialization grant refuses ResourceExhausted without inspecting inner content. Top-level trailing bytes and nonminimal/unterminated available prefixes are proved framing InvalidValue; protected content not actually inspected is never assumed invalid. This clarifies R148-01 without expanding its authority. Typed row/type validation, logical admission and publication remain distinct. For concrete fixtures, cross-reference the decoder R156 case plus the existing R148-01/02 privacy, trailing and cancellation cases; do not duplicate the harness or invent error code numbers.

Controlling design references: [decoder.contract.md](decoder.contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

For G1-V prior InvalidInput shorthand is native InvalidValue only for proved malformed observed frame or proved incompatible materialized input within an authorized admitted role. Scope/wrong instance precedes protected access (Denied); explicit unqualified requirement Unsupported; granted prefix proof precedes body reserve, including extra exact outer bytes; undergrant before observable proof ResourceExhausted. Keep exact mismatch of owner version/catalog expected conflict as Serialization only where an independently proved conflict exists, not generic stale authorization. Never invent an unselected native code.

Controlling design references: [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [decoder.contract.md](decoder.contract.md) · [type_encoding.contract.md](type_encoding.contract.md).

**REQ-7590E1C637533C73814B-R158-01.** Validation MUST map observed invalid G1-V input to approved InvalidValue, retaining scope-first and undergrant precedence.

**TEST-7590E1C637533C73814B-R158-01 (NotRun; verifies REQ-7590E1C637533C73814B-R158-01).** NotRun — Authorized complete Text C0 AF with adequate budget: InvalidValue, no typed output; same malformed protected bytes under wrong scope: Denied, zero reads; lawful role with no permitted body materialization: ResourceExhausted, no inner UTF-8 verdict.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Structural success and CV1 shape do not decide D1C per-profile admissibility.

Controlling design references: [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md).

**REQ-7590E1C637533C73814B-R159-01.** Validation MUST reject a well-formed but D1C-disallowed payload before any WAL admission; do not downgrade to D1 or G1.

**TEST-7590E1C637533C73814B-R159-01 (NotRun; verifies REQ-7590E1C637533C73814B-R159-01).** NotRun: use a valid canonical value in a D1C operation requiring the separately gated chunked-data capability. The logical operation refuses without a WAL entry or terminal durable receipt.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Separate scope/canonical byte checks from complete allocation coverage, fencing and actual durability.

Controlling design references: [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md).

**REQ-7590E1C637533C73814B-R160-01.** Mode3 validation MUST reject inconsistent count/ordering and reservation payload scope before accepting evidence for catalog apply.

**TEST-7590E1C637533C73814B-R160-01 (NotRun; verifies REQ-7590E1C637533C73814B-R160-01).** NotRun: Set H=3 and count2 but frames 02,04. Reject bounded decoding as allocation proof even if both frames structurally and checksum valid.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Distinguish format qualification result from owner proof. The validator can report checked geometry/profile linkage; it does not determine clean genesis or grant durable authority from repetition of a record.

Controlling design references: [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md).

**REQ-7590E1C637533C73814B-R161-01.** No partial success MUST be published from an allocation snapshot before exact child count, scope, and coverage check; unsupported profile, malformed contents, and unqualified owner evidence remain separate outcomes.

**TEST-7590E1C637533C73814B-R161-01 (NotRun; verifies REQ-7590E1C637533C73814B-R161-01).** NotRun: Try wrong profile tag, supported-but-truncated entry, and structurally complete but beyond-prefix coordinate. Distinguish unsupported, invalid and unqualified authority; no replay data or durable receipt in any case.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Separate archive validity, qualified state and provider acceptance. Binding includes parent lineage, mode3 allocation identity/ordinal, complete coverage and trusted expected target.
For archive-id1 the encoding owner supplies qualified bounded primitive field/CV1/F1/digest roles only through the existing storage-api dependency/forwarded role. Backup owns B1/H1 header/member enumeration, coverage/cardinality, preimage composition and external-cut reconciliation; these rules are not a duplicate full archive implementation in encoding and do not create a backup→encoding direct edge. Any structural result is inert.

Controlling design references: [77-d1c-b1-archive-byte-format.md](../../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [78-d1c-backup-state-and-receipts.md](../../../docs/implementation/78-d1c-backup-state-and-receipts.md) · [94-d1c-h1-binary-extent.md](../../../docs/implementation/94-d1c-h1-binary-extent.md) · [archive.contract.md](../../samueldb-backup/src/archive.contract.md) · [lib.contract.md](../../samueldb-storage-api/src/lib.contract.md).

**REQ-7590E1C637533C73814B-R162-01.** Validation MUST retain distinct unsupported variant, malformed incomplete extent, conflicting source provenance and unqualified detached structural result; none permits output publishing or write promotion.

**TEST-7590E1C637533C73814B-R162-01 (NotRun; verifies REQ-7590E1C637533C73814B-R162-01).** NotRun: Run valid detached B1-ID1, B1-ID1 with a duplicated original locator, and eligible-looking H1 cursor bound to another footer. Structural-only, conflicting evidence, and cursor mismatch respectively, no writable activation.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Do not promote structural success, checksum success or logical equality to protected owner qualification or ID1 admissibility. A combined profile has no accepted context.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md).

**REQ-7590E1C637533C73814B-R163-01.** Validation MUST withhold candidate output unless the single selected already qualified owner matches original profile, scope and exact byte extent; no inferred cross-owner consensus.

**TEST-7590E1C637533C73814B-R163-01 (NotRun; verifies REQ-7590E1C637533C73814B-R163-01).** NotRun: Use entirely coherent structural bytes and checksums with mismatched historical writer identity. No qualified protected or allocation result and no mutation.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 196 — Candidate design closure

Implement bounded structural work proof in cv1-hello-map0-reference: verify original byte extent, complete frame/children, strict UTF8 and raw-key ordering, exact canonical sign/magnitude metadata UInt, homogeneous shallow sequences. Precharge all inspected/compared bytes and frame visits before native UTF8/slice comparisons; second scans charge again. No ungranted prefix inference, allocate no proportional buffer; output checked view tied to exactly same immutable memory. Validate descriptor order/shape and checked destination capacity entirely before encode fill. Distinguish InvalidValue vs Unsupported profile and ResourceExhausted; Protocol owns field-specific required/optional/version/feature semantics.

Controlling design references: [encoding.md](../../../docs/implementation/crates/encoding.md) · [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [decoder.contract.md](decoder.contract.md) · [encoder.contract.md](encoder.contract.md) · [composite_encoding.contract.md](composite_encoding.contract.md) · [validation.contract.md](validation.contract.md) · [canonical.contract.md](canonical.contract.md) · [numeric_encoding.contract.md](numeric_encoding.contract.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md).

**REQ-7590E1C637533C73814B-R196-01.** Metadata validation MUST charge every structural read/comparison and require exact original extent before exposing any validated view.

**TEST-7590E1C637533C73814B-R196-01 (NotRun; verifies REQ-7590E1C637533C73814B-R196-01).** HC0-03/04: damaged late child with granted complete scan InvalidValue; stopped before child ResourceExhausted; no partial validated map.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R235 actual selected local owner integration

Selected metadata helper performs checked size conversion/addition, charged strict UTF-8 text validation and raw UTF8 strict ordered uniqueness with every inspected comparison charged. Caller-supplied typed writer descriptors and original bounded bytes are separately metered; incomplete work produces ResourceExhausted rather than a guessed semantic result. No Protocol state or general type validation.

REQ-7590E1C637533C73814B-R235-01 / TEST-7590E1C637533C73814B-R235-01 — runtime observation remains separate from this contract.
