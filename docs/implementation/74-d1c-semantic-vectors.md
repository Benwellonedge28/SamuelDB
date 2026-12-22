---
document_id: "SDB-DOC-ACAE76C5E56D9966B03B"
title: "D1C semantic byte fixtures and transaction traces"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/74-d1c-semantic-vectors"
contract_level: 3
design_path: "docs/implementation/74-d1c-semantic-vectors.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-ACAE76C5E56D9966B03B-R159-01","REQ-ACAE76C5E56D9966B03B-R160-01"]
test_ids: ["TEST-ACAE76C5E56D9966B03B-R159-01","TEST-ACAE76C5E56D9966B03B-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "7f79cbc486b240296f421c801c04d2ca5c00e016d8905f57c500c61483d2c56c"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9255d0539a93f460d31165e6214bd1b78588964ea0bcaabec27764a1d7321aca"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-ACAE76C5E56D9966B03B-R159-01","test":"TEST-ACAE76C5E56D9966B03B-R159-01","status":"NotRun"},{"requirement":"REQ-ACAE76C5E56D9966B03B-R160-01","test":"TEST-ACAE76C5E56D9966B03B-R160-01","status":"NotRun"}]
---

# D1C semantic byte fixtures and transaction traces

**Candidate fixture material, not engine output.** In the vectors StoreID and TenantID octets are 01…10 hex, provider ID is sixteen 20 hex octets. Logical items and ratios IDs are 16-byte zero-padded big-endian hex 11 and 12; field IDs are 21 and 22. This fixture notation does not change the meaning of IDs as opaque octets in the format. V8 is the exact request for the items Put described in step B below. The digest preimage is ASCII SDB1/request, one zero byte, and V8; V9 is raw digest, not an encoded CV1 string.

| ID | Byte fixture | Bytes | Exact hex |
|---|---|---:|---|
| V1 | Mode 2 Store.meta | 68 | `5344424d4554413101000000000000000102030405060708090a0b0c0d0e0f102020202020202020202020202020202007000000000000000200000000000000ad57ba66` |
| V2 | Catalog key: items | 18 | `071000000000000000000000000000000011` |
| V3 | Relation descriptor: items | 106 | `086803020101030201010302010106056974656d730853071000000000000000000000000000000021083f081c07100000000000000000000000000000002106026964030201010100081f07100000000000000000000000000000002206057072696365030201020200` |
| V4 | KV descriptor: ratios | 32 | `081e0302010103020102030201020606726174696f7308080302010403020103` |
| V5 | Exact primary key | 10 | `03080120000000000001` |
| V6 | Exact relation row | 22 | `08140308012000000000000104080302017b03020201` |
| V7 | Exact rational 1/3 | 10 | `05080302010103020103` |
| V8 | D1C.1 frozen request | 119 | `087506054431432e3107100102030405060708090a0b0c0d0e0f1007100102030405060708090a0b0c0d0e0f10030201010844084207100000000000000000000000000000001103020101070a030801200000000000010100000003020101071608140308012000000000000104080302017b03020201` |
| V9 | SDB1/request digest | 32 | `92f1b3c6b6a11f532706f2127d6b59c403d2f3093cc23f5e5a8b6ee55018cfaf` |

## Reference trace

Each write below carries a distinct permitted retry identity (same fixture client and live epoch, distinct opaque keys). Physical transaction and object IDs are supplied by a deterministic synthetic provider; seed values do not constitute real credentials.

| Step | Action and ordered observations | Required committed position / catalog epoch |
|---|---|---|
| A | Create items using V2/V3. Start read transaction R right after publication. R can bind items and sees no rows. | 1 / 1 |
| B | Put V6 at V5 using digest V9 and absent old version. Announce committed result only after barrier and coherent publication. R still sees no V5. New reader returns 9007199254740993 and exact 12.3. | 2 / 1 |
| C | Create ratios with V4 at a fresh key; readers pinned before C cannot bind ratios. | 3 / 2 |
| D | Put V7 in ratios at Text `one-third` (CV1 06 09 6f6e652d7468697264). The new reader returns a Rational with numerator 1 and denominator 3, not a Decimal. | 4 / 2 |
| E | Resolve the original B key with V9 and current authorization. It returns the original position 2 receipt; retry changes neither row nor frontier. | 4 / 2 |
| F | Request distinct-key create of another object named items, with already-admitted replay identity in this trace and durable validation abort. A later authorized resolve returns DefinitelyAborted; separate unknown key resolves unknown. | 4 / 2 |
| G | Checkpoint; restart through verified mode 2 and manifest. Confirm both descriptor bytes, current exact rows and entitled B/F outcomes. Active pre-restart handle R is invalid, not converted to current snapshot. | 4 / 2 |
| H | Within a write, replace V6’s second field by explicit Null and stage a read. A separate reader still sees 12.3. Cancel before decision, without promising durable abort unless it is actually recorded. Verify existing data unchanged. | 4 / 2 |

## Negative vectors and replay cuts

| Case | Setup | Exact assertion |
|---|---|---|
| D1C-N01 | Unknown reader sees V1, or qualified reader sees a requested mode 2 mismatched to Store.meta mode 1. | Unsupported before ordinary open; mode 1 files remain untouched. |
| D1C-N02 | Recompute framing CRC/digest after editing V3 primary field ID to a nonexistent field. | Structural checks may pass; semantic catalog validation rejects. Never restores with inferred primary key. |
| D1C-N03 | Valid V6 structure paired with key integer 9007199254740992 or Text `9007199254740993`. | API bind fails before stage; required replay of same mismatch is Corrupt and refuses ordinary readiness. |
| D1C-N04 | Encode 12.30 as Decimal coefficient 1230 exponent -2 with otherwise valid framing. | Noncanonical CV1; reject alternate bytes. The normalized coefficient 123 exponent -1 remains allowed. |
| D1C-N05 | Delete latest row using a stale old-position assertion after an intervening replacement; also replay a duplicate mutated key in one committed batch. | Duplicate/stale required history refuses ready. Writer-side stale input cannot be converted to blind delete. |
| D1C-N06 | Cut after B Commit bytes submitted but before known barrier, then reopen on both oracle branches (complete verified decision survived, or provably uncommitted suffix). | Caller gets UnknownOutcome under uncertain I/O; recovery logically applies B exactly once if verified, or does not apply it if absent. Absence alone does not prove non-admission. |
| D1C-N07 | Inject missing or malformed required V4 descriptor in G, with referent row present. | No ordinary ready state even when V7 and framing validate; cannot silently reinterpret row. |
| D1C-N08 | Race checkpoint as B→C; retain a read pin from A and B retry window. | Selected checkpoint matches one frontier only; pins prevent premature reclaim; receipt remains eligible after verified restart. |
| D1C-N09 | Run relation scan using Integer keys 256, -1, 2 with page size 2, then reuse first cursor under a fresh transaction. | First page -1, 2; second 256; renewed transaction rejects old cursor. |
| D1C-N10 | Unknown required feature or budget rejection before any accepted reservation, then attempt explicit volatile retry. | Durable attempt admitted nothing and returns NotAdmitted only for that call. Volatile run is explicit; it never opens or modifies that durable store. |

Documentary validation covers fixture length, exact encoding, request digest and bootstrap CRC32C. Trace and fault cases are implementation acceptance criteria, not tests of an existing engine.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L19: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L19: literal candidate | Review context |
| Serialization | L3: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L47: literal candidate | Review context |
| Testing | L1: D1C semantic byte fixtures and transaction traces | Review section |
| Acceptance criteria | L47: literal candidate | Review context |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Acceptance evidence | L2–17, D1C semantic byte fixtures and transaction traces; L4: **Candidate fixture material, not engine output.** In the vectors StoreID and TenantID octets are 01…10 hex, provider ID is sixteen 20 hex octets. Logical items and ratios IDs are 16-byte zero-padded big-endian hex 11 and 12; field IDs are 21 and 22. This fixture notation does not change the meaning of IDs as opaque octets in the format. V8 is the exact request for the items Put described in step B below. The digest preimage is ASCII SDB1/request, one zero byte, and V8; V9 is raw digest, not an  […] | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Scope: synthetic G2-D1C mode 2 only. Preserve all G1-V semantics and the assigned on-disk encoding. This design adds no authority, source dependency, format ID or runtime evidence.

Independent documentary cross-check: all nine fixture lengths, V1 mode 2 and bootstrap CRC32C, V9 SHA-256 domain digest of exact V8, and strict canonical V2–V8 semantic decoding matched. V3 has exact primary FieldID 21 and ordered id/price fields 21/22; V4 selects Text/Rational; V5 is 9007199254740993, V6 its exact row with coefficient 123 exponent -1, and V7 is Rational 1/3. V8 carries the exact existing key and row frames, absent old position, expected prior epoch 1 and no physical transaction ordinal. These are documentary observations only, not actual engine acceptance.

Controlling design references: [71-d1c-catalog-records.md](71-d1c-catalog-records.md) · [72-d1c-transaction-execution.md](72-d1c-transaction-execution.md) · [73-d1c-rows-keys-and-reads.md](73-d1c-rows-keys-and-reads.md).

**REQ-ACAE76C5E56D9966B03B-R159-01.** MUST keep synthetic fixture success separate from runtime evidence and include paired negative descriptor-row checks under one verified frontier. The trace must distinguish nullable row Null, prohibited standalone KV Null, and condition-not-met without claiming a durable receipt for a volatile or unadmitted case.

**TEST-ACAE76C5E56D9966B03B-R159-01 (NotRun; verifies REQ-ACAE76C5E56D9966B03B-R159-01).** NotRun: exercise a valid Nullable field stored as 00 in a full row; replace that field via omitted slot and reject. Replay a qualified create using its exact admitted durable operation key, then test a different frozen request with that key; original receipt remains unchanged and conflict does not install a descriptor.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Candidate D1C-ID1, provisional fresh-store mode 3 only; synthetic, not activated. Mode 1, mode 2 preassigned fixtures, G1-V, and all existing encodings and fixtures remain unchanged. This adds no dependency edge or authority.

Controlling design references: [70-d1c-typed-embedded-profile.md](70-d1c-typed-embedded-profile.md) · [71-d1c-catalog-records.md](71-d1c-catalog-records.md) · [72-d1c-transaction-execution.md](72-d1c-transaction-execution.md) · [73-d1c-rows-keys-and-reads.md](73-d1c-rows-keys-and-reads.md).

**REQ-ACAE76C5E56D9966B03B-R160-01.** MUST preserve original V1–V9 and qualify separate mode 3 traces for no-submission, reserve-only, abort and commit, independently checking H, logical epoch/frontier and receipt status.

**TEST-ACAE76C5E56D9966B03B-R160-01 (NotRun; verifies REQ-ACAE76C5E56D9966B03B-R160-01).** NotRun: No submission H=1; next qualified reservation H=2 with no receipt; explicit proven abort leaves E=0/F=0/H=2; next distinct reservation ...03 and commit yields E=1 with verified original receipt. An ambiguous append without verified surviving prefix cannot authorize a new reservation.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
