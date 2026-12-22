---
document_id: "SDB-DOC-A3462543DDA4E35DFE3C"
title: "D1 manifest, segment, chunk and outcome payloads"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/66-manifest-and-checkpoint-payloads"
contract_level: 3
design_path: "docs/implementation/66-manifest-and-checkpoint-payloads.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A3462543DDA4E35DFE3C-R159-01","REQ-A3462543DDA4E35DFE3C-R160-01"]
test_ids: ["TEST-A3462543DDA4E35DFE3C-R159-01","TEST-A3462543DDA4E35DFE3C-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "e32383afb806009d78a81feec18cdfdc8cadb3ab21a677ab8e5b3911df025bea"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "774d5d094e0adaf24133ea68f7ca90dd260794cf2f4dc232dd7eff85acd4a896"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-A3462543DDA4E35DFE3C-R159-01","test":"TEST-A3462543DDA4E35DFE3C-R159-01","status":"NotRun"},{"requirement":"REQ-A3462543DDA4E35DFE3C-R160-01","test":"TEST-A3462543DDA4E35DFE3C-R160-01","status":"NotRun"}]
---

# D1 manifest, segment, chunk and outcome payloads

**Revision 013 follow-on:** [D1C catalog semantics](71-d1c-catalog-records.md) resolve the typed descriptor and replay rules in expressly selected mode 2 only; the D1 framing below still applies.
**Candidate only.** Extends [F1 native store](03-native-storage-protocol.md) and [WAL chain encoding](65-wal-payload-and-chain-encoding.md). Use F1 framing and common notation ID, D32, LP and O(X) as defined in 65; offsets below are ordered structures, not host layouts. In this profile the header’s 16-byte incarnation field is the file WriterID. The logical StoreID is separately authenticated or structurally bound by bootstrap and manifest. File object IDs are nonzero unique within WriterID; use meaningful typed catalog/tenant IDs separately. All referenced object pairs must be admitted to the same authorized store and supported profile.

## Manifest 0x0001
File magic SDBMAN01, exactly one frame ordinal 0, file required bit 2, no embedded optional padding. Payload fields, in order:
 
1. StoreID; generation u64; D32 parent manifest payload digest (zero only at genesis); checkpoint commit position u64; catalog epoch u64; scoped policy epoch u64.
2. O(OutcomeRef = WriterID + ObjectID u64). Absent only for original clean genesis at commit position 0 with no previous terminal evidence. An abort-only observed store is not genesis merely because position is still zero. Non-genesis requires [outcome object](#outcome-checkpoint-0x0006-and-0x0004). No fake empty snapshot for aged-out receipt windows.
3. ObjectCount u32, ordered ObjDesc entries, sorted lexicographically by typed tuple (kind u16 ascending numeric, WriterID bytes ascending, ObjectID u64 ascending numeric), unique (WriterID,ObjectID) across staged manifest, exact lengths. ObjDesc is WriterID, ObjectID u64, kind u16, exact stored length u64, D32 full-object digest. Read only from qualified path derived from validated manifest object kind and pair. Kinds: 2 segment, 3 chunk, 4 outcome checkpoint, 5 sealed WAL; those numeric object kinds do not redefine F1 frame kinds. Digest purposes are segment, chunk, outcome-object and wal-object respectively, each SDB1/purpose + zero + exact packed file bytes, including frame CRC and terminal seal where applicable.
4. SealedCount u32, ordered chain entries. Each entry is ObjDesc of kind 5 plus first/last committed u64 coordinates and D32 predecessor full WAL digest. A zero/zero pair means no commit in that file, valid only after scanned proof and still contains a valid sealed chain. Every referenced sealed descriptor must exactly match its unique object-table entry. First retained predecessor may be nonzero if a verified checkpoint trimmed prior history and preserved the anchor. Never infer arbitrary missing prefix from differing object IDs.
5. Active descriptor (one required in D1 ready candidate): WriterID, ObjectID u64, first ordinal u64 (0 for D1), D32 previous sealed full digest (0 at a genuine chain genesis). No terminal digest or length for mutable active object. Active pair is not included in immutable object table. Verify active header identity and prior chain in qualified parser, not via newest timestamp. Genesis has empty object and sealed lists with active durable header precreated/synced before ready publication. Manifest digest is SDB1/manifest + zero + exact Manifest payload; binding to particular manifest file identity happens through verified descriptor and header. CRC remains non-authenticating.

## Native segment and chunk
SDBSEG01 0x0002 payload: record class u8 (1 row, 2 catalog), TenantID, scoped ObjectID (16-byte logical, distinct from file ObjectID), committed version position u64, LP(CV1 typed identity key), ValueKind u8 and LP(payload) using the mutation value-kind rules (including tombstone). Catalog records internally required to restore schema are subject to the catalog descriptor design; no fabricated CatalogStateReady if catalog payload or approved qualifier is missing. Segment payload structure alone does not define schema compatibility. Frozen profile must publish versioned catalog semantic records before qualifying general durable restoration; empty deterministic genesis can be tested without a rich catalog. Segment is immutable, ordered in declared key/version context; indexes remain derived.

ChunkRef payload = logical total length u64, D32 exact-content digest over SDB1/chunk-logical + zero + reassembled logical bytes, part count u32, then reference tuples in order (WriterID, chunk file ObjectID u64, part length u32). Validate count/length sums and reservations with checked arithmetic before allocate. Each part references an authenticated-by-scope verified chunk file descriptor kind 3. D1 chunk-only object uses dedicated SDBCHK01 magic and one 0x0003 frame (ordinal 0) with part index u32 and LP(bytes); the lookup validates part index/length and ordering. Empty values use inline valid CV1, not a zero-chunk phantom. Unsupported large payload modes reject, never truncate. Ensure full stream CV1 meaning before publishing a required typed mutation; lazy readers may verify while streaming but cannot claim completed data when a required part fails.

## Outcome checkpoint 0x0006 and 0x0004
SDBOUT01 with required bit 2. First frame is 0x0006 OutcomeRoot: StoreID; checkpoint commit position u64; coverage WriterID, WAL ObjectID u64 and last covered ordinal u64 (durable replay coverage across the verified earlier chain), outcome count u32, fence count u32, then unique keyed closed-window fences. Each fence = TenantID, LP(CV1 text operation kind), ClientID, max contiguous retired retry epoch u64. Sort by those scope components using raw fixed bytes and canonical CV1 bytes. Advance a retired frontier only when every lower window is closed for that scope by verified record; no reclassification of holes. Remaining exactly outcome count frames 0x0004 OutcomeEntry: TenantID, LP(encoded operation kind), ClientID, LP(CV1 bytes key), retry epoch u64, request D32, TxID, class u8 (1 committed; 2 definitely aborted), then commit position u64 if 1 or reason u8 as in WAL abort if 2; terminal WAL WriterID, ObjectID u64, record ordinal u64. Entries sorted by scope+retry epoch (numeric)+canonical key, no duplicates; expose only after manifest and coverage validation. Unknown/not-admitted cannot be fabricated as a durable result stored here. Coverage includes verified abort-only files and no disappearance of entitled receipts while an authorized retry window remains live. Receipt drop after fence still cannot return definite absence/admission in expired windows.
 
**Qualification:** verify pinned old snapshots and independent receipt scope, preserve full considered chains during interruption, restore into fresh writer identity, test incompatible header features and independently read exact example vectors. Unsupported catalog semantic profile or missing required object blocks ordinary ready state.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L12: literal candidate | Review context |
| Requirements | L4: literal candidate | Review context |
| Invariants | L12: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L4: literal candidate | Review context |
| Interfaces | L21: literal candidate | Review context |
| Behaviour | L18: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L16: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L4: literal candidate | Review context |
| Errors | L18: literal candidate | Review context |
| Recovery | L21: literal candidate | Review context |
| Serialization | L4: literal candidate | Review context |
| Compatibility | L4: literal candidate | Review context |
| Observability | L10: literal candidate | Review context |
| Testing | L23: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L10: literal candidate | Review context |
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

An ObjDesc or outcome snapshot does not itself encode the selected mode; that context comes from verified bootstrap and manifest links.

Controlling design references: [64-store-bootstrap-and-authority-slots.md](64-store-bootstrap-and-authority-slots.md) · [67-g2-durable-golden-vectors.md](67-g2-durable-golden-vectors.md) · [70-d1c-typed-embedded-profile.md](70-d1c-typed-embedded-profile.md) · [71-d1c-catalog-records.md](71-d1c-catalog-records.md).

**REQ-A3462543DDA4E35DFE3C-R159-01.** Manifest validation MUST retain independent profile, store identity and declared descriptor relation before interpreting typed rows; the legacy D1 manifest layout and ordering remain unchanged.

**TEST-A3462543DDA4E35DFE3C-R159-01 (NotRun; verifies REQ-A3462543DDA4E35DFE3C-R159-01).** NotRun: present parseable snapshot bytes under an unbound descriptor. Structural decoding alone must not apply keys or restore outcome coverage.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Mode-3 0x0006 appends H[16] BE and AllocationEntryCount u64 LE after the intact base including all fences. Exactly outcome-count 0x0004 entries first; then 0x0007 allocation frames in strict contiguous object ID order 2..H, each exact 0x0016 body plus original WAL WriterID[16], file ObjectID u64 LE, ordinal u64 LE. Candidate manifest base stays unchanged; validated coverage includes standalone reservations.

Controlling design references: [63-g2-durable-format-profile.md](63-g2-durable-format-profile.md) · [64-store-bootstrap-and-authority-slots.md](64-store-bootstrap-and-authority-slots.md) · [65-wal-payload-and-chain-encoding.md](65-wal-payload-and-chain-encoding.md) · [67-g2-durable-golden-vectors.md](67-g2-durable-golden-vectors.md).

**REQ-A3462543DDA4E35DFE3C-R160-01.** The parser MUST validate checked H−1 = count without truncation, complete physical coverage and original allocation membership before publishing or retiring WAL; no reconstructing H from visible objects.

**TEST-A3462543DDA4E35DFE3C-R160-01 (NotRun; verifies REQ-A3462543DDA4E35DFE3C-R160-01).** NotRun: At genesis H=1, count=0. Fixture H=3,count=2 with ids 02,03 validates only with correct original coordinates and scope. Swap frames, remove 02, attach one with beyond-prefix ordinal or use a non-genesis position-zero absent outcome ref. Each fences or refuses before retention changes.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
