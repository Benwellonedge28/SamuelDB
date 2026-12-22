---
document_id: "SDB-DOC-E7C0F5F94BA47CBDE0F8"
title: "D1 WAL payload registry and sealed chain bytes"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/65-wal-payload-and-chain-encoding"
contract_level: 3
design_path: "docs/implementation/65-wal-payload-and-chain-encoding.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E7C0F5F94BA47CBDE0F8-R159-01","REQ-E7C0F5F94BA47CBDE0F8-R160-01"]
test_ids: ["TEST-E7C0F5F94BA47CBDE0F8-R159-01","TEST-E7C0F5F94BA47CBDE0F8-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "c638eba834a3127e593a0d0f3ad5b86b43feb2e1ae466c018f8939d2cc0dc11d"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a892c96b8bd5c7a9ecaa0917d88f20f8b56c7f55b0cf56ac67458870dd6cdf65"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-E7C0F5F94BA47CBDE0F8-R159-01","test":"TEST-E7C0F5F94BA47CBDE0F8-R159-01","status":"NotRun"},{"requirement":"REQ-E7C0F5F94BA47CBDE0F8-R160-01","test":"TEST-E7C0F5F94BA47CBDE0F8-R160-01","status":"NotRun"}]
---

# D1 WAL payload registry and sealed chain bytes

**Revision 079:** [Prefix-precise barriers](../../crates/samueldb-wal/src/flush.contract.md) and [distinct terminal coordinates](../../crates/samueldb-wal/src/sequence.contract.md) refine existing formats without byte changes.
 
**Revision 012 candidate.** The [transaction truth and abort semantics](56-terminal-outcome-and-wal-decision-format.md) still govern. This sheet fixes field order, lengths and domains for local synthetic fixture bytes. It is not a public binary contract or production proof.
 
## Common coding notation
All typed integers below are unsigned little-endian with exact width. ID = 16 octets; D32 = raw SHA-256 32 octets. LP = u32 byte count followed by exact bytes, no padding. O(X) = one-byte presence 0 or 1, then X only if 1 (other values reject). CV1 payload bytes are their exact canonical framed values. Epochs/positions are u64; ordinals are u64 and strictly increment in each physical object, starting 0; no wrap. Enable declared limits before reading nested lengths/arrays. F1 frame = kind(u16), flags(u16 zero for D1), payload length(u32), ordinal(u64), exact payload, CRC32C(u32 little-endian over 16-byte prefix plus payload). Header bytes follow [F1](../design/23-durable-file-envelope-draft.md) with major 1, minor 0, header length 64, zero reserved and WAL required bit 1. CRC32C test check is e3069283 for ASCII 123456789 (stored little-endian 839206e3). Sealed chains verify contiguity plus typed integrity; no searching for the next magic byte across damage.
 
OperationKey = TenantID, LP(CV1 text operation kind), ClientID, LP(CV1 bytes caller key). Key takes an explicit scoped nonzero epoch for a replayable operation; retry epoch 0 only for absent operation key. D32 RequestDigest follows existing domain SDB1/request + 0x00 plus canonical request bytes; fresh/local no-key transactions still store a validated request digest. Optional absent fields do not implicitly mean permission or absence of any prior outcome.
 
## Ordered payload fields
 
| Kind | Candidate logical payload, in order |
|---|---|
| 0x0010 TxBegin | TxID; start snapshot position; catalog epoch; policy epoch; retry-window epoch; D32 request digest; O(OperationKey). |
| 0x0011 Mutation | TxID; logical object ID; mutation kind u8 (1 Put, 2 Tombstone); LP(CV1 typed key); O(old-version commit position); value kind u8 (0 absent/tombstone, 1 CV1, 2 ChunkRef); LP(value bytes). A tombstone requires kind 0 and empty value bytes. Put requires kind 1 or qualified 2. ChunkRef value format is in [manifest/checkpoint contract](66-manifest-and-checkpoint-payloads.md). |
| 0x0012 Intent | TxID; registered intent kind u16; local intent ordinal u64 contiguous from 0 per Tx; LP(CV1 typed scoped payload). Initial fixture kind 1 means passive audit/test event only. Unsupported kinds reject; replay materializes approved intent only, never dispatches externally. |
| 0x0013 Commit | TxID; nonzero commit position; first logical-frame ordinal; last logical-frame ordinal; logical-frame count u32; D32 request digest; D32 batch digest. Range is inclusive, begins at TxBegin and excludes this Commit; count agrees with exact range. No frame skips or unrelated transaction within this batch. |
| 0x0014 EndOfSegment | Last preceding ordinal u64; last commit position u64 (0 if none in this object); D32 preceding *sealed full-object digest* (0 sentinel only at chain genesis); D32 prefix digest. End is terminal; a sealing object that contains no data frames is rejected; next WAL starts a new immutable identity. |
| 0x0015 TxAbort | TxID; TenantID; retry-window epoch; LP(CV1 text operation kind); ClientID; LP(CV1 bytes caller key); D32 request digest; reason u8 (1 validation, 2 policy, 3 conflict, 4 canceled before decision, 5 budget); O(LP(CV1 text sanitized trace reference)); O(begin ordinal). A named durable abort requires a replay identity. Optional begin ordinal must match a verified same-Tx preceding begin; abort without begin is allowed only for verified outcome-only refusal, never a parallel commitment. No commit position. |
 
## Exact preimages and replay
Batch digest = SHA-256 over ASCII SDB1/wal-batch + zero octet + SHA-256(exact 64-byte header including header CRC) + for each logical frame in order [kind u16, ordinal u64, logical payload length u32, exact logical payload]; flags and CRC excluded from this preimage. Header is still verified separately and binds store/file/writer/flags. Prefix digest in End = SHA-256(ASCII SDB1/wal-prefix + zero + exact bytes before End frame including their CRC). Sealed full-object digest used by chain descriptors = SHA-256(ASCII SDB1/wal-object + zero + complete file including End). Distinguish both values; no self-reference. End last commit 0 is permitted on locked uncommitted or abort-only file only when typed checked scan confirms no valid commit decision. In recovery even known aborted staged mutations never become visible. A valid completed commit must have exact identity/range/request/batch proof, monotonically next commit position in the authoritative domain, and not conflict with another terminal decision. Unknown commit outcomes stay unknown until qualified evidence, not renewed submissions.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L24: literal candidate | Review context |
| Requirements | L8: literal candidate | Review context |
| Invariants | L24: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L8: literal candidate | Review context |
| Interfaces | L10: literal candidate | Review context |
| Behaviour | L12: Ordered payload fields | Review section |
| Integration | L10: literal candidate | Review context |
| Concurrency | L24: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L8: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L8: literal candidate | Review context |
| Recovery | L10: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L24: literal candidate | Review context |
| Testing | L8: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L24: literal candidate | Review context |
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


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Batch and payload digests establish candidate byte identity only; they cannot replace selected-profile validation or authoritative terminal evidence.

Controlling design references: [63-g2-durable-format-profile.md](63-g2-durable-format-profile.md) · [67-g2-durable-golden-vectors.md](67-g2-durable-golden-vectors.md) · [70-d1c-typed-embedded-profile.md](70-d1c-typed-embedded-profile.md) · [71-d1c-catalog-records.md](71-d1c-catalog-records.md).

**REQ-E7C0F5F94BA47CBDE0F8-R159-01.** MUST encode and verify the exact registered byte ranges for the selected profile before interpreting the matched owner record; do not replace the original on-disk preimage with a reserialized payload.

**TEST-E7C0F5F94BA47CBDE0F8-R159-01 (NotRun; verifies REQ-E7C0F5F94BA47CBDE0F8-R159-01).** NotRun: use the documented mode-1 batch vector and separately present the next logical record with an unknown kind. Reject that record without accepting a synthetic terminal result; the old golden bytes remain unchanged.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Provisional standalone kind 0x0016 exact body: StoreID[16], TxID[16], ObjectID[16] opaque u128 big-endian generator, retry epoch u64 LE=1, existing OperationKey with d1c.create, and exact frozen D1C.1 RequestDigest[32] including selected ID. No padding. Prefix kind LE = 16 00. Physical ordinal contiguous, no logical position or epoch advance. It stays outside TxBegin/terminal batch coverage.

Controlling design references: [23-durable-file-envelope-draft.md](../design/23-durable-file-envelope-draft.md) · [64-store-bootstrap-and-authority-slots.md](64-store-bootstrap-and-authority-slots.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [71-d1c-catalog-records.md](71-d1c-catalog-records.md) · [72-d1c-transaction-execution.md](72-d1c-transaction-execution.md).

**REQ-E7C0F5F94BA47CBDE0F8-R160-01.** Replay MUST validate same original scope/key, TxID and digest when binding an admitted create or independently qualified abort; a reservation alone never becomes a terminal receipt.

**TEST-E7C0F5F94BA47CBDE0F8-R160-01 (NotRun; verifies REQ-E7C0F5F94BA47CBDE0F8-R160-01).** NotRun: Use proposed ObjectID ending 02, retry bytes 01 00 00 00 00 00 00 00, and correct operation key. Remove final digest octet, append an extra byte, swap BE object representation, or repeat original identity at next ordinal. Each refuses qualification; complete reachable reservation alone burns ID but yields no terminal.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
