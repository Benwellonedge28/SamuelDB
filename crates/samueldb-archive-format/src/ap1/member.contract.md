---
document_id: "SDB-DOC-F1A0FA40D8C63887057E"
title: "Contract: crates/samueldb-archive-format/src/ap1/member.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 17
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-archive-format/src/ap1/member.rs"
contract_level: 4
design_path: "crates/samueldb-archive-format/src/ap1/member.contract.md"
implementation_path: "crates/samueldb-archive-format/src/ap1/member.rs"
parent_contract: "docs/implementation/crates/archive-format.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F1A0FA40D8C63887057E-R153-01","REQ-F1A0FA40D8C63887057E-R153-02","REQ-F1A0FA40D8C63887057E-R167-01","REQ-F1A0FA40D8C63887057E-R173-01","REQ-F1A0FA40D8C63887057E-R174-01","REQ-F1A0FA40D8C63887057E-R175-01","REQ-F1A0FA40D8C63887057E-R176-01","REQ-F1A0FA40D8C63887057E-R177-01","REQ-F1A0FA40D8C63887057E-R178-01","REQ-F1A0FA40D8C63887057E-R179-01","REQ-F1A0FA40D8C63887057E-R183-01","REQ-F1A0FA40D8C63887057E-R193-01","REQ-F1A0FA40D8C63887057E-R194-01","REQ-F1A0FA40D8C63887057E-R196-01","REQ-F1A0FA40D8C63887057E-R197-01"]
test_ids: ["TEST-F1A0FA40D8C63887057E-DE5F64D119","TEST-F1A0FA40D8C63887057E-9F9797D6C9","TEST-F1A0FA40D8C63887057E-R153-01","TEST-F1A0FA40D8C63887057E-R153-02","TEST-F1A0FA40D8C63887057E-R167-01","TEST-F1A0FA40D8C63887057E-R173-01","TEST-F1A0FA40D8C63887057E-R174-01","TEST-F1A0FA40D8C63887057E-R175-01","TEST-F1A0FA40D8C63887057E-R176-01","TEST-F1A0FA40D8C63887057E-R177-01","TEST-F1A0FA40D8C63887057E-R178-01","TEST-F1A0FA40D8C63887057E-R179-01","TEST-F1A0FA40D8C63887057E-R183-01","TEST-F1A0FA40D8C63887057E-R193-01","TEST-F1A0FA40D8C63887057E-R194-01","TEST-F1A0FA40D8C63887057E-R196-01","TEST-F1A0FA40D8C63887057E-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "32af7740ea471c36c146bb1e969c6174fd7c4f76ce401613476f38f693904ce9"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b101d2d08923aabfd85167cf54c89da3c6fc9d58bedd24a90cde6f7553b8c8f4"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-F1A0FA40D8C63887057E-9F9797D6C9"],"verification":["TEST-F1A0FA40D8C63887057E-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-F1A0FA40D8C63887057E-R153-01","test":"TEST-F1A0FA40D8C63887057E-R153-01","status":"NotRun"},{"requirement":"REQ-F1A0FA40D8C63887057E-R153-02","test":"TEST-F1A0FA40D8C63887057E-R153-02","status":"NotRun"},{"requirement":"REQ-F1A0FA40D8C63887057E-R167-01","test":"TEST-F1A0FA40D8C63887057E-R167-01","status":"NotRun"},{"requirement":"REQ-F1A0FA40D8C63887057E-R173-01","test":"TEST-F1A0FA40D8C63887057E-R173-01","status":"NotRun"},{"requirement":"REQ-F1A0FA40D8C63887057E-R174-01","test":"TEST-F1A0FA40D8C63887057E-R174-01","status":"NotRun"},{"requirement":"REQ-F1A0FA40D8C63887057E-R175-01","test":"TEST-F1A0FA40D8C63887057E-R175-01","status":"NotRun"},{"requirement":"REQ-F1A0FA40D8C63887057E-R176-01","test":"TEST-F1A0FA40D8C63887057E-R176-01","status":"NotRun"},{"requirement":"REQ-F1A0FA40D8C63887057E-R177-01","test":"TEST-F1A0FA40D8C63887057E-R177-01","status":"NotRun"},{"requirement":"REQ-F1A0FA40D8C63887057E-R178-01","test":"TEST-F1A0FA40D8C63887057E-R178-01","status":"NotRun"},{"requirement":"REQ-F1A0FA40D8C63887057E-R179-01","test":"TEST-F1A0FA40D8C63887057E-R179-01","status":"NotRun"},{"requirement":"REQ-F1A0FA40D8C63887057E-R183-01","test":"TEST-F1A0FA40D8C63887057E-R183-01","status":"NotRun"},{"requirement":"REQ-F1A0FA40D8C63887057E-R193-01","test":"TEST-F1A0FA40D8C63887057E-R193-01","status":"NotRun"},{"requirement":"REQ-F1A0FA40D8C63887057E-R194-01","test":"TEST-F1A0FA40D8C63887057E-R194-01","status":"NotRun"},{"requirement":"REQ-F1A0FA40D8C63887057E-R196-01","test":"TEST-F1A0FA40D8C63887057E-R196-01","status":"NotRun"},{"requirement":"REQ-F1A0FA40D8C63887057E-R197-01","test":"TEST-F1A0FA40D8C63887057E-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Public AP1 exact registered literal/member schemas, container, logical root and authority coverage remain unresolved. Private U1-F is not this crate activation."}
r194_review: {"disposition":"U1-F narrow design candidate — approval pending; no runtime qualification","remaining_gate":"Public AP1 typed member registry and coverage held; private app documentary reference only."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified."}
approved_design_scopes: ["AP1-S1: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-archive-format/src/ap1/member.rs

**Revision 016 · proposed Safe Rust source, not implemented.** Owner: archive-format. [Crate design](../../../../docs/implementation/crates/archive-format.md) and [Safe Rust policy](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Interface and authority
stream one declared MemberSpec.

## Behavior and failure contract
Require exact stored length/digest, bounded frame parsing and equality to manifest scope and type metadata. No opening physical paths or outputs.

## Required verification
Truncated/trailing bytes and right digest paired with wrong declared scope fail independently. Do not return success on an unsupported mode or when evidence is missing.

## Portable archive and independently witnessed drills (R078)

Use checked immutable offset plus length against enclosing bound and consume precisely the declared member extent in registered order. Refuse overlaps or unowned tail. A member at 19 of declared 20 bytes cannot consume the next member's first byte as repair.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AP1 member verification receives exact manifest reference and bounded stream segment. Verify expected role/identity and exact length/digest before settling coverage, then discharge temporary decode budget. Wrong-role byte-identical member leaves requested role unsatisfied. No B1/H1 role is inferred from matching local names or packed file appearance.

## Paired interface R090 · B09

[Integration rule B09](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b09) · [Counterpart](../../../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md).

B09 producer to archive-format/src/ap1/verify/mod: provide MemberVerification only for actual checked exact role/boundary/bytes under an admitted AP1 contract. Separate wrong scope, wrong extent, unsupported feature and incomplete member; release scratch on refusal without asserting successful coverage. Fixture locally hash-correct member supplied for a different expected role remains unmatched.

## Implementation acceptance R095-STORAGE-19

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate ROLE-MEMBER-IDENTITY: under exact AP1 descriptor compare expected role, member scope and length before reporting proof. Another member with identical bytes and digest but wrong declared role cannot satisfy coverage. Inspect only that bounded member; cleanup drops scratch without modifying source. Qualified exact match supplies member evidence, not archive provenance or import permission.

## End-to-end schedule R098-S07-2

[Implementation schedule S07](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s07) · [Step 1](../../../../crates/samueldb-archive-format/src/ap1/manifest.contract.md#end-to-end-schedule-r098-s07-1) · [Step 3](../../../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md#end-to-end-schedule-r098-s07-3). Documentary acceptance only; not executed.

S07 AP1 per-member, phase 2: give each authorized exact bounded member to verifier; fault replace role B with same length and hash but admissible only under role A. No B proof emerges; keep decisive failure phase and release per-read memory. Control complete exact identity/role yields member proofs but no provenance, import or backup approval.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: build the bounded AP1 format verifier target, comparing observed member role/identity, measured length, digest and actual read count to independently authored descriptor and bytes. Substitute byte-identical member with wrong authorized role. Negative must leave wanted role unverified, emit no unauthorized payload and leave source untouched. Prove temporary reader charge bounded; matching MemberVerification alone does not establish provenance or importability.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: after scoped AP1 manifest expected role/identity and bounded exact source selection, use encoding/types canonical semantics to verify declared extent, bytes and member order before giving checked MemberVerification to AP1 coverage. Trust evidence, if applicable, is independent; do not import archive movement, physical backup/recovery or live store ports. Missing or wrong-role member refuses even if another hash/count matches.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: exact declared AP1 member role/scope and complete byte validation produce member proof, not overall coverage or writable access. Wrong-role equal-hash bytes or truncated extent refuse for intended entry; discard scratch and keep manifest expectation unsatisfied. Retry must requalify the same authorized archive/member identity or request a separate verifier run; no filling missing role with another occurrence.

## Master clause reconciliation R120 M39-076

[Pinned master clause M39-076](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2563-L2563) · [Reconciliation register](../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-076). Reviewed-partial; design only, runtime NotRun.

The bounded member decoder must distinguish exact successful consumption from a decoded prefix followed by unused bytes inside the declared member extent. Validate approved role and canonical representation under the intended profile without consulting a different expected field if parsing fails. A syntactically acceptable typed value followed by unconsumed bytes is not proof of complete required member, even when stored length and hash match the presented descriptor.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: logical AP1 member verification first qualifies exact authorized descriptor role/identity, measured bounded extent and canonical payload under chosen format. Wrong-role byte-identical member remains absent for required coverage; verifier refuses without writing source/target. Requalify only exact permitted artifact/member under same specific role, keeping whole-archive provenance and import authority separate.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: expected AP1 member scope comes from sibling parsed manifest and caller grants, verified via canonical encoding/types and bounded read resources. Do not import security provider, migration or filesystem implementation to fetch trust or mutate destination. A correct member hash in another authorized role cannot fill this requirement; return scoped refusal without broader coverage or import approval.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet AP1-MEMBER-ROLE, NotRun: authorized AP1 fixture contains two separate expected roles and two exact bounded member streams. Substitute valid same-length bytes with correct local digest but wrong admitted role/scope. Independent expected manifest requirement set proves no matching verification result for that role. Reviewer records compared role/identity, actual read range and cleanup without exposing values; positive control never implies full coverage or import.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L5: Interface and authority | Review section |
| Does not own | L5: Interface and authority | Review section |
| Requirements | L8: Behavior and failure contract | Review section |
| Invariants | L82: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R109 | Review section |
| Data model | L9: literal candidate | Review context |
| Interfaces | L5: Interface and authority | Review section |
| Behaviour | L8: Behavior and failure contract | Review section |
| Integration | L18: Implementation handoff R087 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L9: literal candidate | Review context |
| Determinism | L52: literal candidate | Review context |
| Resource safety | L22: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | L8: Behavior and failure contract | Review section |
| Recovery | L54: Failure decisions R113 | Review section |
| Serialization | L1: Contract: crates/samueldb-archive-format/src/ap1/member.rs | Review section |
| Compatibility | L66: Release qualification relevance R123 | Review section |
| Observability | L42: Implementation sign-off evidence R103 | Review section |
| Testing | L11: Required verification | Review section |
| Acceptance criteria | L30: Implementation acceptance R095-STORAGE-19 | Review section |
| Traceability | L12: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-F1A0FA40D8C63887057E-DE5F64D119 | 42 | evidence_group |
| TEST-F1A0FA40D8C63887057E-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/archive-format.md](../../../../docs/implementation/crates/archive-format.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R087; L23: AP1 member verification receives exact manifest reference and bounded stream segment. Verify expected role/identity and exact length/digest before settling coverage, then discharge temporary decode budget. Wrong-role byte-identical member leaves requested role unsatisfied. No B1/H1 role is inferred from matching local names or packed file appearance. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R127; L77: Dependency and authority boundary: expected AP1 member scope comes from sibling parsed manifest and caller grants, verified via canonical encoding/types and bounded read resources. Do not import security provider, migration or filesystem implementation to fetch trust or mutate destination. A correct member hash in another authorized role cannot fill this requirement; return scoped refusal without broader coverage or import approval.; existing IDs TEST-F1A0FA40D8C63887057E-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R113; L59: Failure decisions: exact declared AP1 member role/scope and complete byte validation produce member proof, not overall coverage or writable access. Wrong-role equal-hash bytes or truncated extent refuse for intended entry; discard scratch and keep manifest expectation unsatisfied. Retry must requalify the same authorized archive/member identity or request a separate verifier run; no filling missing role with another occurrence. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R132; L83: Worksheet AP1-MEMBER-ROLE, NotRun: authorized AP1 fixture contains two separate expected roles and two exact bounded member streams. Substitute valid same-length bytes with correct local digest but wrong admitted role/scope. Independent expected manifest requirement set proves no matching verification result for that role. Reviewer records compared role/identity, actual read range and cleanup without exposing values; positive control never implies full coverage or import.; existing IDs TEST-F1A0FA40D8C63887057E-9F9797D6C9 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

One declared scoped MemberSpec and bounded member stream -> verified member observation retaining exact role, digest and extent.

Controlling and related design paths: [archive-format.md](../../../../docs/implementation/crates/archive-format.md) · [manifest.contract.md](manifest.contract.md) · [coverage.contract.md](verify/coverage.contract.md).

### Normative behaviour and paired acceptance

**REQ-F1A0FA40D8C63887057E-R153-01.** A member verifier MUST reject trailing bytes within the declared framing extent even if a valid prefix gives the expected digest.

**TEST-F1A0FA40D8C63887057E-R153-01 (NotRun; verifies REQ-F1A0FA40D8C63887057E-R153-01).** NotRun: Use one correctly hashed member followed inside its segment by one extra frame byte; reject terminal framing and return scratch.

**REQ-F1A0FA40D8C63887057E-R153-02.** A member verifier MUST check the descriptor role and scope independently from digest equality.

**TEST-F1A0FA40D8C63887057E-R153-02 (NotRun; verifies REQ-F1A0FA40D8C63887057E-R153-02).** NotRun: Reuse byte-identical payload from sibling scope through a different declared role; return typed mismatch without consuming another member slot.

### Applicability and remaining decisions

Member verification furnishes observations to coverage only, not a logical archive verdict.

**Open before D4:** Exact canonical framing and stream-capability implementation await qualification.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Design-only existing AP1 logical verification boundary. Member acceptance MUST bind the scope, kind, ordinal, stored length, framing and admitted object identity to one bounded immutable stream, not just matching stored bytes. No compatibility/profile extension, runtime activation or format change.

Controlling design references: [25-independent-archive-reader.md](../../../../docs/implementation/25-independent-archive-reader.md) · [archive-format.md](../../../../docs/implementation/crates/archive-format.md) · [27-portability-conformance-and-vectors.md](../../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-F1A0FA40D8C63887057E-R167-01.** Member acceptance MUST bind the scope, kind, ordinal, stored length, framing and admitted object identity to one bounded immutable stream, not just matching stored bytes.

**TEST-F1A0FA40D8C63887057E-R167-01 (NotRun; verifies REQ-F1A0FA40D8C63887057E-R167-01).** Reuse valid member bytes under a same-length claim for an ordinal declared in a different scoped relation. Reject the substituted entry without typed coverage credit.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 173 — Portable archive structural verification

Known physical name is objects/<64 lowercase hex>; those hex digits describe SHA-256 of exact stored member byte extent, never a scope, proof of successful decode, authorization or same logical descriptor. Compare original expected immutable extent and bound observed member strictly; resources checked before accessing/hash/decode; exact complete payload consumed. Member semantic design refers to length-delimited canonical CV1 frames, but does not disambiguate additional outer length prefix (or explicitly none), exact record-class bodies, encoding of object/field/schema coordinates, or observed container framing profile. Never recycle F1 or native backup member formats by analogy.

Controlling design references: [25-independent-archive-reader.md](../../../../docs/implementation/25-independent-archive-reader.md) · [22-canonical-value-profile-draft.md](../../../../docs/design/22-canonical-value-profile-draft.md) · [manifest.contract.md](manifest.contract.md) · [coverage.contract.md](verify/coverage.contract.md).

**REQ-F1A0FA40D8C63887057E-R173-01.** Member verification MUST refuse a matching-size/digest object as role coverage when descriptor scope, role, ordinal or exact independently supported decoding is absent; no partial proof of consumed/qualified content.

**TEST-F1A0FA40D8C63887057E-R173-01 (NotRun; verifies REQ-F1A0FA40D8C63887057E-R173-01).** NotRun: Construct synthetic exact stored bytes reachable by their lowercase content name but requested under two different descriptor scopes; wrong role never qualifies. Reduce allowed extent by one byte or append trailing content; refuse before consuming ungranted bytes or exposing a complete member.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 174 — Unsigned AP1 structural draft U1

### Exact unsigned U1 stored-member boundary

A U1 companion is an opaque nonempty sequence of complete CV1 tag-07 Bytes frames (outer stored bytes are the concatenation, without an enclosing sequence frame, extra lengths or padding). An individual payload may be empty. Require at least one frame, exact file closure and independently admitted byte/frame/work budgets; stream body bytes in bounded buffers and discard them, with no record decode or export. The expected name is `objects/` plus 64 lowercase hexadecimal digits, two per unkeyed SHA-256 digest byte in high-nibble then low-nibble order. The selected stored extent is the full original file, beginning at offset zero, count exactly descriptor length. Match declared length, actual full extent, digest, exact independent role coordinates and inventory closure separately. Digest agreement cannot compensate for a frame error or authorize data. Non-Bytes tags in a U1 companion are Invalid for admitted framing, even where usable in ordinary CV1. Compare a completed digest on the same bytes used to validate frames; no reopen by string, second source, reading beyond declared span, or buffered prefix masquerading as EOF. Release all opened handles/reservations on failure without publishing eligibility. The only effect is an optional aggregate redacted report.

Controlling design references: [25-independent-archive-reader.md](../../../../docs/implementation/25-independent-archive-reader.md) · [manifest.contract.md](manifest.contract.md) · [coverage.contract.md](verify/coverage.contract.md) · [27-portability-conformance-and-vectors.md](../../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-F1A0FA40D8C63887057E-R174-01.** The U1 opaque frame consumer MUST independently close the member body, canonical framing and stored-byte digest on the same immutable handle.

**TEST-F1A0FA40D8C63887057E-R174-01 (NotRun; verifies REQ-F1A0FA40D8C63887057E-R174-01).** Replace the sample frame length 03 by 04, retain five stored bytes and independently update the digest and filename. Invalid framing still prevents success.


## Revision 175 — Immutable source admission for U1-F

Take only the checked source-local view from the original sealed attempt, never a newly opened path or equal-name handle. Compare declared u64 extent to measured original span using checked representation; a possible known mismatch is a format observation only after its metadata was admitted. Charge prefix, observed payload bytes, digest work and checked cursor increments; no next member borrow after denial. Release the view before settling source memory.

Controlling design references: [reader.contract.md](../../../../apps/samueldb-archive-verify/src/reader.contract.md) · [reservation.contract.md](../../../samueldb-resource/src/reservation.contract.md) · [budget.contract.md](../../../samueldb-resource/src/budget.contract.md) · [coverage.contract.md](verify/coverage.contract.md).

**REQ-F1A0FA40D8C63887057E-R175-01.** U1-F member processing MUST prove exact frame completion and original finite-slice boundary on the same admitted source-local view.

**TEST-F1A0FA40D8C63887057E-R175-01 (NotRun; verifies REQ-F1A0FA40D8C63887057E-R175-01).** Compare F-BOUND short immutable object with a cancelled scan into an intact object. The first is Invalid if observed, the second Indeterminate, with zero consumption outside the same bounded view.


## Revision 176 — Real-source qualification boundary for U1-H

A future qualified host source must supply the exact enumerated regular member binding under the same retained generation. Streams yield checked contiguous spans and explicit exact completion (verified extent and EOF) before digest comparison. A short read followed by uncertain boundary does not prove truncation; a conclusively shorter immutable original extent does. Do not borrow from adjoining objects or use a different open to complete a stopped stream.

Controlling design references: [reader.contract.md](../../../../apps/samueldb-archive-verify/src/reader.contract.md) · [coverage.contract.md](verify/coverage.contract.md) · [27-portability-conformance-and-vectors.md](../../../../docs/implementation/27-portability-conformance-and-vectors.md) · [budget.contract.md](../../../samueldb-resource/src/budget.contract.md).

**REQ-F1A0FA40D8C63887057E-R176-01.** The member owner MUST require definitive same-binding end-of-member evidence and cannot infer EOF from a stopped stream.

**TEST-F1A0FA40D8C63887057E-R176-01 (NotRun; verifies REQ-F1A0FA40D8C63887057E-R176-01).** H4: observe four bytes of a five-byte claim in a complete immutable four-byte extent and in a stream stopped without conclusive boundary. Invalid and Indeterminate respectively.


## Revision 177 — Offline U1-F build qualification and digest evidence

### U1-F digest-only call boundary

The existing standard SHA-256 of the exact stored member bytes is the only selected digest rule for this candidate. No provider or dependency is selected, no primitive is implemented here, and no digest result establishes identity of external authority or whole-source stability. A future approved established provider owns digest implementation; verifier owns passing the exact measured bytes, matching result against the descriptor, the admitted budget and parser/framing logic. Do not accept a caller-provided digest as proof of a read. No signature, key, secret, FIPS claim or cross-profile SHA qualification.

One private digest context per checked member is created only after permitted member binding, backed by pre-admitted state/scratch/work. Consume the same authorized monotonic spans in the same order as framing, from offset zero to the verified original EOF. Digest is over complete stored frame bytes (including tag and length), never just decoded body, an ASCII hex string, metadata or a re-encoding. Split by work windows without changing concatenation. A zero-byte work window cannot prove EOF; an exhausted/invalidated attempt never finalizes an incomplete digest into a positive response. Each successful context finalizes once for one member, yields exactly 32 notation-independent octets, and is released with original custody. Compare octets against the exactly parsed expected digest before redacted structural settlement. Reset/reuse of previous contexts, fallback algorithm/provider, and reuse of previous digest approval from a different build tuple are out of scope.

Functional tests independently anchor bytes and expected digest, check exact partition behavior and no context/result escape, and retain separate observed provider qualification and build closure. Provider unavailable or its operation refused before completion is a build blocker or Indeterminate while verifying; only directly proved complete validly framed bytes with unequal stored digest establish digest mismatch. Even a qualified same-build digest can never prove whole inventory, provenance, trust, freshness, authorized universe of data, or real host support.

Controlling design references: [reader.contract.md](../../../../apps/samueldb-archive-verify/src/reader.contract.md) · [Cargo.toml.contract.md](../../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [27-portability-conformance-and-vectors.md](../../../../docs/implementation/27-portability-conformance-and-vectors.md) · [checksum.contract.md](../../../samueldb-encoding/src/checksum.contract.md) · [budget.contract.md](../../../samueldb-resource/src/budget.contract.md).

**REQ-F1A0FA40D8C63887057E-R177-01.** The checked member adapter MUST send the same original stored frames through functional SHA-256 exactly once and withhold positive digest evidence unless the exact extent closes.

**TEST-F1A0FA40D8C63887057E-R177-01 (NotRun; verifies REQ-F1A0FA40D8C63887057E-R177-01).** Compare D-MEMBER in one span and one-byte windows, and then withhold its final admitted byte. Complete partitions agree; the incomplete case cannot publish a prefix digest as success.


## Revision 178 — Published SHA-256 provider source screening

The candidate’s observed total-length implementation uses wrapping arithmetic. Use independent checked admission at the U1 stored-extent boundary before provider updates. The maximum standard whole-byte input is 2^61−1; the effective physical cap is also bounded by actual admitted bytes, host extent and work. On representational refusal, report the unsupported extent before update; on otherwise representable resource denial, report incomplete observation without digest assertion. This does not assign a new SDB semantic limit.

Controlling design references: [Cargo.toml.contract.md](../../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [reader.contract.md](../../../../apps/samueldb-archive-verify/src/reader.contract.md) · [budget.contract.md](../../../samueldb-resource/src/budget.contract.md) · [27-portability-conformance-and-vectors.md](../../../../docs/implementation/27-portability-conformance-and-vectors.md) · [checksum.contract.md](../../../samueldb-encoding/src/checksum.contract.md).

**REQ-F1A0FA40D8C63887057E-R178-01.** U1-F MUST establish both representable complete digest input and admitted work without relying on the provider’s internal wrapping counter.

**TEST-F1A0FA40D8C63887057E-R178-01 (NotRun; verifies REQ-F1A0FA40D8C63887057E-R178-01).** Use controlled preflight accounting at the 2^61−1 and 2^61 boundary (no large buffer). The former is only numerically representable and still needs grants; the latter must never feed provider wraparound.


## Revision 179 — Approved design-only U1-F SHA-256 dependency

The selected design package implements only the unkeyed stored-byte digest primitive. Member retains exact scope, role, length, span and finish policy. Pin an admitted original owned view and check standard message-length representability and actual grant before each update. Do not hash bytes taken from the manifest, append profile tags, compare formatted hexadecimal as if it were raw digest, or substitute decoded payload-only digest. No changes to member grammar or host/source lease evidence.

Controlling design references: [Cargo.toml.contract.md](../../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [reader.contract.md](../../../../apps/samueldb-archive-verify/src/reader.contract.md) · [coverage.contract.md](verify/coverage.contract.md) · [27-portability-conformance-and-vectors.md](../../../../docs/implementation/27-portability-conformance-and-vectors.md) · [checksum.contract.md](../../../samueldb-encoding/src/checksum.contract.md).

**REQ-F1A0FA40D8C63887057E-R179-01.** The selected U1-F provider MUST receive only the complete original member bytes, not manifest metadata or decoded payload, within the already specified separate bounds.

**TEST-F1A0FA40D8C63887057E-R179-01 (NotRun; verifies REQ-F1A0FA40D8C63887057E-R179-01).** For the five-byte Rev174 object, match D-MEMBER rather than D-ABC (which would hash only the decoded payload); a future qualified call must match the selected exact provider record too.


## Revision 183 — U1-F deterministic structural decision order

Member starts only after outer framing, selector and full descriptor validation, capability admission, independent expected roles and exact inventory. Duplicate member roles/digests, internally inconsistent scope or malformed framing descriptors never get object authority. Compare expected original member kind and length before charging/staging payload; a capability refusal cannot later become an attempt to parse the same object using an alternative framing.

Controlling design references: [manifest.contract.md](manifest.contract.md) · [coverage.contract.md](verify/coverage.contract.md) · [reader.contract.md](../../../../apps/samueldb-archive-verify/src/reader.contract.md) · [budget.contract.md](../../../samueldb-resource/src/budget.contract.md) · [27-portability-conformance-and-vectors.md](../../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-F1A0FA40D8C63887057E-R183-01.** The U1-F member owner MUST reject object observation authorization until manifest and independent binding stages have settled successfully.

**TEST-F1A0FA40D8C63887057E-R183-01 (NotRun; verifies REQ-F1A0FA40D8C63887057E-R183-01).** P-04 unsupported member kind leaves reader object-opens zero even with matching object bytes and a funded hashing grant.


## Revision 193 — Remaining source-companion contract reconciliation

For the exact selected registry a member view consumes only the member-local admitted interval. Maintain a checked remaining extent and require terminal EOF or equivalent same-source closure before committing the member observation. A complete hash without that closure is not a successful member fact; on unknown closure drain private buffers without promoting coverage. The private U1 tag-07 payload must not be routed into a typed AP1 restore decoder.

Controlling design references: [archive-format.md](../../../../docs/implementation/crates/archive-format.md) · [25-independent-archive-reader.md](../../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../../docs/implementation/27-portability-conformance-and-vectors.md) · [coverage.contract.md](verify/coverage.contract.md).

**REQ-F1A0FA40D8C63887057E-R193-01.** An exact member observation MUST include source role, declared extent and completed same-source closure independently of digest equality.

**TEST-F1A0FA40D8C63887057E-R193-01 (NotRun; verifies REQ-F1A0FA40D8C63887057E-R193-01).** Feed a correct five-byte private synthetic member then simulate a source whose EOF fact is unavailable; even matching descriptor length and digest cannot certify the required member. Distinguish confirmed trailing byte from missing EOF and produce no typed logical result.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Public AP1 exact registered literal/member schemas, container, logical root and authority coverage remain unresolved. Private U1-F is not this crate activation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

### Private U1-F member handoff
Private Rev194 reader validates same admitted original slot, exact member extent/EOF and nonempty sequence of canonical tag-07 frames, one permitted digest context. It charges each exact stored byte and one-byte update before provider call, then one finish after complete original closure. Parser metadata fixed, no copied/reconstructed payload, native source reopening, cross-source digest or raw state escape. This is scoped deterministic schedule not a revision of AP1 codec/provider. Archive-format remains documentary only, not app import or public typed decode.

Controlling design references: [archive-format.md](../../../../docs/implementation/crates/archive-format.md) · [reader.contract.md](../../../../apps/samueldb-archive-verify/src/reader.contract.md) · [Cargo.toml.contract.md](../../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [25-independent-archive-reader.md](../../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-F1A0FA40D8C63887057E-R194-01.** U1-F documentary member work MUST use original complete stored bytes and selected exact extent and frame/digest closure independent of any public typed semantics.

**TEST-F1A0FA40D8C63887057E-R194-01 (NotRun; verifies REQ-F1A0FA40D8C63887057E-R194-01).** U-194-05: known five-byte original, deny final update or finish; no prefix success, no typed output. Runtime NotRun.

**Design handoff disposition:** U1-F narrow design candidate — approval pending; no runtime qualification.

**Remaining gate:** Public AP1 typed member registry and coverage held; private app documentary reference only..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 196 — Candidate design closure

Original member exact name objects/ plus 64 lowercase hex digits of declared digest (high nibble first); source-local sealed regular slot proof and exact measured length = declared u64. Stored companion bytes are nonempty sequence of complete tag07 Bytes frames, empty individual payload legal, no outer sequence/envelope/padding/extraction/typed payload. Use checked shortest u64 LEB128 per frame; complete original EOF before eligible digest result. Digest over entire exact stored bytes including tag and length, no domain prefix, not hex metadata. One private Encoding stored-byte context with preheld fixed state, exact observed one-byte nonempty update schedule or bounded immutable windows; select one-byte updates here for deterministic reviewed baseline, each checked work before update, cumulative <=2^61−1 and actual grants/host span; finalize once only after exact frame/whole closure. Compare 32 octets complete, no partial digest, typed data or source handle output. Different provider/mode refuses; unknown budget before decisive observation Indeterminate. No new digest primitive, no signature/trust or compressed archive.

Controlling design references: [archive-format.md](../../../../docs/implementation/crates/archive-format.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [25-independent-archive-reader.md](../../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../../docs/implementation/27-portability-conformance-and-vectors.md) · [manifest.contract.md](manifest.contract.md) · [checksum.contract.md](../../../samueldb-encoding/src/checksum.contract.md).

**REQ-F1A0FA40D8C63887057E-R196-01.** AP1-S1 member MUST establish exact original scope-bound descriptor, complete framing and raw stored SHA-256 only under separately qualified digest adapter.

**TEST-F1A0FA40D8C63887057E-R196-01 (NotRun; verifies REQ-F1A0FA40D8C63887057E-R196-01).** AS-02: original hex0703616263 length5 SHA b45d5063c11f1c7e73f45309b1e75d3195eea5d07ea2b4536f012a040eb719f6; wrong tag/length/name/digest or denied last byte/finish yields appropriate Invalid or Indeterminate, no prefix/typed proof. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-archive-format/src/ap1/member.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): AP1-S1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [archive-format.md](../../../../docs/implementation/crates/archive-format.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F1A0FA40D8C63887057E-R197-01.** Preserve exact approved role crates/samueldb-archive-format/src/ap1/member.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-F1A0FA40D8C63887057E-R197-01 (NotRun; verifies REQ-F1A0FA40D8C63887057E-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-archive-format/src/ap1/member.contract.md membership and scope AP1-S1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Exact selected inert fixture implementation

**REQ-F1A0FA40D8C63887057E-R235-FIXTURE-01.** Exact original member name and stored byte extent/framing, raw whole stored-byte SHA256 via separate Encoding approved digest wrapper, every update charged, no typed interpretation. Prior broader runtime and protected cryptographic activation remain held.

**TEST-F1A0FA40D8C63887057E-R235-FIXTURE-01 (NotRun in design; verifies REQ-F1A0FA40D8C63887057E-R235-FIXTURE-01).** Execute selected approved fixture positive and exact mismatch/coverage/scope controls, check charged cleanup and no partial result. Actual selected graph and runtime evidence recorded separately.
