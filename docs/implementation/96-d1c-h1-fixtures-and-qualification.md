---
document_id: "SDB-DOC-D14F57A5C96CF403332D"
title: "H1 fixtures, exact cutoffs and qualification"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 5
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/96-d1c-h1-fixtures-and-qualification"
contract_level: 3
design_path: "docs/implementation/96-d1c-h1-fixtures-and-qualification.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D14F57A5C96CF403332D-R160-01","REQ-D14F57A5C96CF403332D-R162-01","REQ-D14F57A5C96CF403332D-R162-02","REQ-D14F57A5C96CF403332D-R166-01"]
test_ids: ["TEST-D14F57A5C96CF403332D-R160-01","TEST-D14F57A5C96CF403332D-R162-01","TEST-D14F57A5C96CF403332D-R162-02","TEST-D14F57A5C96CF403332D-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "33e180044b0a240e3eae31b0be9dd964c17c03aa64d9964fbd74ee8ed70668a0"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "154f12e0cca3a48c101aa8f3516754eb467106e331adfb20a40d77a199cbc913"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-D14F57A5C96CF403332D-R160-01","test":"TEST-D14F57A5C96CF403332D-R160-01","status":"NotRun"},{"requirement":"REQ-D14F57A5C96CF403332D-R162-01","test":"TEST-D14F57A5C96CF403332D-R162-01","status":"NotRun"},{"requirement":"REQ-D14F57A5C96CF403332D-R162-02","test":"TEST-D14F57A5C96CF403332D-R162-02","status":"NotRun"},{"requirement":"REQ-D14F57A5C96CF403332D-R166-01","test":"TEST-D14F57A5C96CF403332D-R166-01","status":"NotRun"}]
---

# H1 fixtures, exact cutoffs and qualification

**Design-only reference material.** The byte fixture combines the empty [B1 genesis](80-d1c-b1-vectors-and-release-gates.md), [D1C typed byte vectors](74-d1c-semantic-vectors.md) and three sealed WAL files. It is not a live database archive or observed engine output. Source StoreID/TenantID is 01…10 hex; WriterID is 10…1f hex. Synthetic client ID is sixteen 50 hex octets; live retry epoch 1 and policy epoch 0. All lengths and hashes are computed over canonical bytes, not pretty hex.

## Reproducible chain

| Object | Frames in order | Commit interval and predecessor |
|---|---|---|
| 7 | 0 Begin, 1 catalog Mutation, 2 Commit, 3 seal. Create items using V2/V3; reserve catalog target 00000000000000000000000000000001; TxID sixteen 31 hex octets, caller key Bytes(A), prior catalog epoch 0. | 1..1; zero previous sealed digest |
| 8 | 0 named refusal abort (validation), 1 seal. Attempt another items relation with object ID 16-byte zero-padded hex 12, descriptor epoch 2, otherwise same V3 schema; bind prior catalog epoch 1 and emit no mutation. TxID sixteen 32 hex octets, caller key Bytes(B), no begin. | 0..0; file 7 full sealed digest |
| 9 | 0 Begin, 1 row Put, 2 Commit, 3 seal. Use items ID, V5/V6 and V9 request digest; TxID sixteen 33 hex octets, caller key Bytes(C), catalog epoch 1. | 2..2; file 8 full sealed digest |

All file headers use WAL required bit 1 (mask 2). Operation kind is exact CV1 Text d1c.create for files 7/8, d1c.write for file 9. Freeze digests under the existing D1C request preimage; duplicate-name failure is an admitted named refusal with no data mutation or begin ordinal. First/last logical frames in the two Commit records are 0/1, count 2. Reuse neither a transaction ID nor caller key.

| Byte fixture | Exact result |
|---|---|
| H1 header bytes | `534442485354303101000000000000000102030405060708090a0b0c0d0e0f10b66c7162ea706ee2fb325c66304879e18a3396e6efb3f9a7a373009d159434e73352169a79d6a126a54b57198282375adfdafe08989a7b1d3b90ec9b74c3c4060300000000000000` |
| Base B1 footer | `b66c7162ea706ee2fb325c66304879e18a3396e6efb3f9a7a373009d159434e7` |
| Base active header evidence | `3352169a79d6a126a54b57198282375adfdafe08989a7b1d3b90ec9b74c3c406` |
| Create request digest | `ec79f198c49089b6cf69a26dca5955ad3e9a5008eb1374e73a917972755158fe` |
| Named abort’s request digest | `a2196f791decec9bec0e222b00fe492623414359d5b32775836e8e767e6efec2` |
| Position 2 request digest | `92f1b3c6b6a11f532706f2127d6b59c403d2f3093cc23f5e5a8b6ee55018cfaf` |
| Object 7 bytes / sealed digest | `635 / 1664adae07b41160bbba9acc22415d454eac02c3ed653c4ce9ac432612a22bec` |
| Object 8 bytes / sealed digest | `298 / e7903633b7577fa37725d38a8c26f5a7bc009883f9c5f37ef2f95708e56a0d67` |
| Object 9 bytes / sealed digest | `542 / 5e588cf0b805022e177461af303a9e22b62982d805f67dda22044372e0105232` |
| H1 total bytes / footer | `1947 / b703abad7a8bb28f5c73ff56309c2f862f626013b18bc64af3efe26fa9ed4c1c` |

## Observation cases

| Test | Attempt | Expected result |
|---|---|---|
| H1-01 | BaseCheckpoint | Position 0, epoch 0, empty catalog, no known outcomes. |
| H1-02 | CommitThrough(1) | items descriptor present, no row, position 1/epoch 1; original A committed, B unknown/not included, C unknown/not included. |
| H1-03 | TerminalThrough(file 8, ordinal 0, TxAbort), scoped to H1 footer | Same visible schema/rows and position as H1-02; A committed, B definitely aborted, C unknown/not included. Coverage advances physically. |
| H1-04 | CommitThrough(2) | items row contains Integer 9007199254740993 and exact Decimal 12.3. A/B/C known with original scoped results; policy remains epoch 0. |
| H1-05 | Omit abort-only file 8 but include file 9 | Continuity refusal despite consecutive nonzero commit positions visible. Never synthesize B’s previous outcome. |
| H1-06 | Substitute complete sealed file at ordinal 0 with valid CRC but different header identity/branch, or attach an extent to another B1 digest | Reject anchor, branch or authority mismatch; do not infer continuity from file number or StoreID alone. |
| H1-07 | Ask for position 3, or target an EndOfSegment cursor | TargetNotCovered or UnsupportedTarget, not a closest-available successful restore. |
| H1-08 | Change a byte following selected cut inside the same sealed object | Full-member proof fails. No qualified partial verified result based on the earlier offset. |
| H1-09 | Source replaces the base’s empty active object without a seal | H1 v1 cannot bridge; create an approved newer B1 base. No orphan-by-name recovery. |
| H1-10 | Kill export after staging; release quota before re-admission | The previous completed extent remains independently valid. No publication claim for incomplete output. |
| H1-11 | Use archived grants to ask for a now-denied receipt, attempt later-commit lookup, or promote via H1 | Deny before exposure. An authorized historical lookup cannot reveal later evidence. H1 has no writable promotion branch. |

Implementation anchors: [archive capture](../../crates/samueldb-backup/src/incremental.contract.md), [target resolver](../../crates/samueldb-backup/src/point_in_time.contract.md), [structural verifier](../../crates/samueldb-backup/src/verification.contract.md), [logical replay](../../crates/samueldb-recovery/src/replay.contract.md) and [restore drill](../../tests/integration/backup_restore.contract.md). No new Rust paths. Validate with a second byte reader, a distinct typed oracle and a test restore to two different historical cuts; no filesystem or engine qualification is smuggled in through a digest match.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L13: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | L44: literal candidate | Review context |
| Integration | L13: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L5: Reproducible chain | Review section |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L13: literal candidate | Review context |
| Recovery | L3: literal candidate | Review context |
| Serialization | L3: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L1: H1 fixtures, exact cutoffs and qualification | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L3: literal candidate | Review context |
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
| Acceptance evidence | L2–5, H1 fixtures, exact cutoffs and qualification; L4: **Design-only reference material.** The byte fixture combines the empty [B1 genesis](80-d1c-b1-vectors-and-release-gates.md), [D1C typed byte vectors](74-d1c-semantic-vectors.md) and three sealed WAL files. It is not a live database archive or observed engine output. Source StoreID/TenantID is 01…10 hex; WriterID is 10…1f hex. Synthetic client ID is sixteen 50 hex octets; live retry epoch 1 and policy epoch 0. All lengths and hashes are computed over canonical bytes, not pretty hex. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Existing H1 qualification MUST NOT be reused to pass mode-3 same-scope restore or append resumption. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [93-d1c-h1-archive-coverage.md](93-d1c-h1-archive-coverage.md) · [57-restart-checkpoint-and-durability-evidence.md](57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-D14F57A5C96CF403332D-R160-01.** Existing H1 qualification MUST NOT be reused to pass mode-3 same-scope restore or append resumption.

**TEST-D14F57A5C96CF403332D-R160-01 (NotRun; verifies REQ-D14F57A5C96CF403332D-R160-01).** H1 exact-target fixtures pass under existing profile but no mode-3 allocation continuity fixture ran; mode-3 capability stays NotRun.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Proposed H1-ID1 fixtures separate exact full-history verification from read-only cutoff result. Outputs include selected F/E/policy, H, allocation digest and last included physical original independently of eligible terminal receipts and whole archive digests. Mode2 selectors unmodified; no writing or promotion.

### H1-ID1 independent exact historical fixture

Anchor the immediately preceding exact B1-ID1 bundle from 80, StoreID/TenantID 01..10 hex, WriterID 10..1f, client all50, retry epoch1, policy0. WAL8 begins with the exact prior active header and predecessor sealed WAL7; reservation B for ID3 (TxID all31, key B, declaration aborted-items, prior epoch0) at ordinal0 followed by qualified named canceled-before-decision abort reason4 at ordinal1, End ordinal2 with commit interval0/0. WAL10 reserve C for ID4 (TxID all32, key C, declaration items, prior epoch0), Begin ordinal1, catalog mutation2, commit3 position1, End4; original FieldIDs1/2, exact descriptor key and frozen request/digest preserved. WAL11 reserve-only D for ID5 (TxID all33,key D, declaration later-items, prior epoch1), End ordinal1, interval0/0. Full WAL header flags10; footer prefix hashes chain WAL7→8→10→11. All allocations use exact versioned 0x0016; no subsequent visible row, no ordinary writer. H1-ID1 entry recipe: WriterID, file ID, exact byte length, previous sealed digest, full-object H(wal-object,file), first/last commits (0/0,1/1,0/0), full exact sealed object bytes. Concatenate with header and footer, total 2,058 bytes.

| Candidate fixture | Bytes | Raw SHA-256 |
|---|---:|---|
| H1-ID1 header | 104 | e4c1983d33eb5bb03789452c704c4b8b04e7c3897544c767dd874fb2b0ad5907 |
| H1-ID1 request B | 221 | 410650d874a2174a7eaea08c6ba41e56bb92afef933a215b3cf2cd08b91240bd |
| H1-ID1 request C | 213 | 8546b58f4128790df6eb1acf240b606843f99f2889cfda25caab178fc6448d6b |
| H1-ID1 request D | 220 | e2f57da8c2e21c5330c7b9fe877164b0f8c18df9689920fa0be64455aba705bf |
| H1-ID1 WAL8 sealed object | 461 | f96eef8915c2b79f4d603e43bb4dadb0d8aa3c7aaf74abfc7751238320f45e47 |
| H1-ID1 WAL10 sealed object | 798 | 33987bb4ea73e13f3787c21fb897570bdf2d6b0bad0b2f808c74856f730d252f |
| H1-ID1 WAL11 sealed object | 327 | 9f1727a1d8a39c88817f1261796dfa50d288cdf8b6e239a36f3dd6a10445b082 |
| H1-ID1 footer | 32 | 8ae9f7c5143168aeb83a1909efbd9422450ce3e1b1c5cb66714e1162d815010b |
| H1-ID1 full extent | 2058 | 9af53a219b1652eb432fedc162a16326cb6418a3962e7b948888acba5af210d4 |

#### H1-ID1 header

```text
53 44 42 48 53 54 30 31 01 00 01 00 01 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
98 be 6d f1 3d 40 4d 79 b2 66 d9 b6 01 9f 6c 78
dd 5c f0 d8 32 1a e4 ce 2e ee 2f ea f9 dd 94 e1
d3 3d a4 bd 1a 3d 7a a5 96 a1 4f 76 cf 41 fc 2c
e9 d4 27 65 0e ab 16 cb 93 fa f6 e2 99 9a d0 09
03 00 00 00 00 00 00 00
```

#### H1-ID1 request B

```text
08 da 01 06 05 44 31 43 2e 31 07 10 01 02 03 04
05 06 07 08 09 0a 0b 0c 0d 0e 0f 10 07 10 01 02
03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10 03 01
00 08 a9 01 08 a6 01 07 10 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 01 03 02 01 01 07 12 07
10 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
03 01 00 00 00 03 02 01 01 07 72 08 70 03 02 01
01 03 02 01 01 03 02 01 01 06 0d 61 62 6f 72 74
65 64 2d 69 74 65 6d 73 08 53 07 10 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 01 08 3f 08 1c
07 10 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 01 06 02 69 64 03 02 01 01 01 00 08 1f 07 10
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 02
06 05 70 72 69 63 65 03 02 01 02 02 00
```

#### H1-ID1 request C

```text
08 d2 01 06 05 44 31 43 2e 31 07 10 01 02 03 04
05 06 07 08 09 0a 0b 0c 0d 0e 0f 10 07 10 01 02
03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10 03 01
00 08 a1 01 08 9e 01 07 10 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 01 03 02 01 01 07 12 07
10 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
04 01 00 00 00 03 02 01 01 07 6a 08 68 03 02 01
01 03 02 01 01 03 02 01 01 06 05 69 74 65 6d 73
08 53 07 10 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 01 08 3f 08 1c 07 10 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 01 06 02 69 64 03 02
01 01 01 00 08 1f 07 10 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 02 06 05 70 72 69 63 65 03
02 01 02 02 00
```

#### H1-ID1 request D

```text
08 d9 01 06 05 44 31 43 2e 31 07 10 01 02 03 04
05 06 07 08 09 0a 0b 0c 0d 0e 0f 10 07 10 01 02
03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10 03 02
01 01 08 a7 01 08 a4 01 07 10 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 01 03 02 01 01 07 12
07 10 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 05 01 00 00 00 03 02 01 01 07 70 08 6e 03 02
01 01 03 02 01 02 03 02 01 01 06 0b 6c 61 74 65
72 2d 69 74 65 6d 73 08 53 07 10 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 01 08 3f 08 1c 07
10 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
01 06 02 69 64 03 02 01 01 01 00 08 1f 07 10 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 02 06
05 70 72 69 63 65 03 02 01 02 02 00
```

#### H1-ID1 WAL8 sealed object

```text
53 44 42 57 41 4c 30 31 01 00 00 00 40 00 00 00
0a 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
10 11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f
08 00 00 00 00 00 00 00 29 75 95 b2 00 00 00 00
16 00 00 00 8f 00 00 00 00 00 00 00 00 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
31 31 31 31 31 31 31 31 31 31 31 31 31 31 31 31
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 03
01 00 00 00 00 00 00 00 01 02 03 04 05 06 07 08
09 0a 0b 0c 0d 0e 0f 10 0c 00 00 00 06 0a 64 31
63 2e 63 72 65 61 74 65 50 50 50 50 50 50 50 50
50 50 50 50 50 50 50 50 03 00 00 00 07 01 42 34
6f 3d 3a ef d2 ac 46 51 bf 1f 52 f1 27 9f 54 f3
59 24 65 5b 0a 56 cf 16 5e 2c 18 e5 62 03 d8 fe
66 4f b2 15 00 00 00 72 00 00 00 01 00 00 00 00
00 00 00 31 31 31 31 31 31 31 31 31 31 31 31 31
31 31 31 01 02 03 04 05 06 07 08 09 0a 0b 0c 0d
0e 0f 10 01 00 00 00 00 00 00 00 0c 00 00 00 06
0a 64 31 63 2e 63 72 65 61 74 65 50 50 50 50 50
50 50 50 50 50 50 50 50 50 50 50 03 00 00 00 07
01 42 34 6f 3d 3a ef d2 ac 46 51 bf 1f 52 f1 27
9f 54 f3 59 24 65 5b 0a 56 cf 16 5e 2c 18 e5 62
03 d8 04 00 00 e6 90 bb 45 14 00 00 00 50 00 00
00 02 00 00 00 00 00 00 00 01 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 61 23 74 18 6f 68 80
c0 38 36 58 a5 94 6f 6f 3b 32 37 4c e7 c1 45 25
cc 95 f5 fd 06 35 17 b5 8f bb f6 1a 0d 7f 53 7b
dc 46 f9 ac 57 21 3d 6c e0 44 c9 99 f5 22 eb 08
21 cd 5d f4 83 73 a0 2f f3 e8 ca 53 17
```

#### H1-ID1 WAL10 sealed object

```text
53 44 42 57 41 4c 30 31 01 00 00 00 40 00 00 00
0a 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
10 11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f
0a 00 00 00 00 00 00 00 24 18 61 53 00 00 00 00
16 00 00 00 8f 00 00 00 00 00 00 00 00 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
32 32 32 32 32 32 32 32 32 32 32 32 32 32 32 32
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 04
01 00 00 00 00 00 00 00 01 02 03 04 05 06 07 08
09 0a 0b 0c 0d 0e 0f 10 0c 00 00 00 06 0a 64 31
63 2e 63 72 65 61 74 65 50 50 50 50 50 50 50 50
50 50 50 50 50 50 50 50 03 00 00 00 07 01 43 5c
70 7e 24 29 71 14 f8 bd a2 78 d7 a1 04 63 52 74
47 34 b3 10 23 21 a0 c0 3f fb 02 eb 73 80 ab a0
29 38 d1 10 00 00 00 88 00 00 00 01 00 00 00 00
00 00 00 32 32 32 32 32 32 32 32 32 32 32 32 32
32 32 32 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 01 00 00 00 00
00 00 00 5c 70 7e 24 29 71 14 f8 bd a2 78 d7 a1
04 63 52 74 47 34 b3 10 23 21 a0 c0 3f fb 02 eb
73 80 ab 01 01 02 03 04 05 06 07 08 09 0a 0b 0c
0d 0e 0f 10 0c 00 00 00 06 0a 64 31 63 2e 63 72
65 61 74 65 50 50 50 50 50 50 50 50 50 50 50 50
50 50 50 50 03 00 00 00 07 01 43 77 3b 53 71 11
00 00 00 a7 00 00 00 02 00 00 00 00 00 00 00 32
32 32 32 32 32 32 32 32 32 32 32 32 32 32 32 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 01 01
12 00 00 00 07 10 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 04 00 01 6a 00 00 00 08 68 03 02
01 01 03 02 01 01 03 02 01 01 06 05 69 74 65 6d
73 08 53 07 10 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 01 08 3f 08 1c 07 10 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 01 06 02 69 64 03
02 01 01 01 00 08 1f 07 10 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 02 06 05 70 72 69 63 65
03 02 01 02 02 00 6c ff ed ef 13 00 00 00 6c 00
00 00 03 00 00 00 00 00 00 00 32 32 32 32 32 32
32 32 32 32 32 32 32 32 32 32 01 00 00 00 00 00
00 00 01 00 00 00 00 00 00 00 02 00 00 00 00 00
00 00 02 00 00 00 5c 70 7e 24 29 71 14 f8 bd a2
78 d7 a1 04 63 52 74 47 34 b3 10 23 21 a0 c0 3f
fb 02 eb 73 80 ab ed 52 3f 64 78 5f 1b e3 ca 9c
20 46 da f5 af 26 ce 8e 51 f6 ae de 81 60 a8 af
14 af 15 70 59 58 86 14 17 e8 14 00 00 00 50 00
00 00 04 00 00 00 00 00 00 00 03 00 00 00 00 00
00 00 01 00 00 00 00 00 00 00 67 13 ef 69 98 69
70 1e e5 02 48 ca 59 b8 6b 5e c3 0a 62 57 56 a7
38 18 96 9c 1f d2 e1 45 9f d6 a5 97 79 1e eb 11
3f a6 00 07 a0 69 e0 73 de b2 50 27 87 9d af 36
86 d2 8a 6e 4b 8b 5a e7 94 1c b8 2c 3e b0
```

#### H1-ID1 WAL11 sealed object

```text
53 44 42 57 41 4c 30 31 01 00 00 00 40 00 00 00
0a 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
10 11 12 13 14 15 16 17 18 19 1a 1b 1c 1d 1e 1f
0b 00 00 00 00 00 00 00 da 15 6d a1 00 00 00 00
16 00 00 00 8f 00 00 00 00 00 00 00 00 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
33 33 33 33 33 33 33 33 33 33 33 33 33 33 33 33
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 05
01 00 00 00 00 00 00 00 01 02 03 04 05 06 07 08
09 0a 0b 0c 0d 0e 0f 10 0c 00 00 00 06 0a 64 31
63 2e 63 72 65 61 74 65 50 50 50 50 50 50 50 50
50 50 50 50 50 50 50 50 03 00 00 00 07 01 44 d9
69 06 60 5d 21 50 ff 14 31 4e 50 a4 79 fb 7f d1
66 a2 b4 a3 6d b0 fd 7c 1f 0d 57 6b 61 64 41 48
4b fa 39 14 00 00 00 50 00 00 00 01 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 24 28 a0 59 ca 94 ec 82 c1 a0 25 b2 63
ff a4 7d 6c 23 d7 ef cd 0f 59 3f eb 40 36 f6 bd
4c 42 76 f7 b7 82 1a 90 71 f9 ca 29 12 8d 29 f8
fc d1 33 7e 81 e2 1e 08 9d 82 ec 47 94 f0 47 c5
82 0b b2 b5 05 eb b9
```

#### H1-ID1 footer

```text
bb 55 64 93 87 37 3e e3 53 9b 73 81 ee bb 6e 72
9c 48 de 2c bb b4 4e 4a 00 9e 80 ce 1a 01 b4 08
```

| Exact selected cutoff | F | E | H | Observations (A remains unknown) |
|---|---:|---:|---:|---|
| BaseCheckpoint | 0 | 0 | 2 | A unknown |
| AllocationThrough(8,0) | 0 | 0 | 3 | B unknown |
| TerminalThrough(8,1) | 0 | 0 | 3 | B definitely aborted |
| AllocationThrough(10,0) | 0 | 0 | 4 | C unknown |
| CommitThrough(1) | 1 | 1 | 4 | C committed |
| AllocationThrough(11,0) | 1 | 1 | 5 | D unknown |
Every observation is read-only; verify all later records privately before exposure and never reveal their existence in earlier scoped queries. Independent documentary parser verifies member lengths, complete exact predecessor/CRC/terminal and batch digests, frozen requests, allocation order and seven named cut states. Separately reconstructed original three mode2 sealed objects and H1 1,947-byte archive; all ten printed old header/digest values and exact lengths matched. No runtime/provider proof.

Controlling design references: [65-wal-payload-and-chain-encoding.md](65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [77-d1c-b1-archive-byte-format.md](77-d1c-b1-archive-byte-format.md) · [94-d1c-h1-binary-extent.md](94-d1c-h1-binary-extent.md) · [80-d1c-b1-vectors-and-release-gates.md](80-d1c-b1-vectors-and-release-gates.md).

**REQ-D14F57A5C96CF403332D-R162-01.** A cut fixture MUST test cross-extent identity and record-kind substitution before publication, and verify later allocation or receipt existence is not disclosed even if private extent verification succeeded.

**TEST-D14F57A5C96CF403332D-R162-01 (NotRun; verifies REQ-D14F57A5C96CF403332D-R162-01).** NotRun: Use same WriterID/file/ordinal-shaped candidate under a different expected footer or put EndOfSegment at cursor: reject. Compare valid AllocationThrough and TerminalThrough over the same extent; the earlier reserve view exposes only earlier covered allocation/receipt evidence.

**REQ-D14F57A5C96CF403332D-R162-02.** The independent ID1 history fixtures MUST reproduce all three exact sealed WAL vectors and both original and new cutoff semantics; reserve-only files cannot be omitted from continuity, and a full verified private extent is not the selected exposed H.

**TEST-D14F57A5C96CF403332D-R162-02 (NotRun; verifies REQ-D14F57A5C96CF403332D-R162-02).** NotRun: compare full extent and independently verified digest, then omit WAL11; later AllocationThrough fails TargetNotCovered, earlier CommitThrough cannot leak D. Intact extent at CommitThrough(1) yields F1/E1/H4, not H5; AllocationThrough(11,0) yields F1/E1/H5 with unknown D, no writable handle.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 166 — Architecture and owner boundary reconciliation

Documentary clarification only; no new target, dependency, format or qualification. Preserve historical H1 mode2 vector scope. Mode3 H1-ID1 fixture comparison records exact independent expected F/E/policy/H, selected record and allocation digest/cut; full verified covered extent is separate from disclosed cutoff. AllocationThrough does not expose later terminal state or provider/writer readiness. Actual external expected evidence and observation remain unrun.

Controlling design references: [95-d1c-h1-exact-target-restore.md](95-d1c-h1-exact-target-restore.md) · [94-d1c-h1-binary-extent.md](94-d1c-h1-binary-extent.md) · [backup_restore.contract.md](../../tests/integration/backup_restore.contract.md).

**REQ-D14F57A5C96CF403332D-R166-01.** MUST keep mode3 allocation-only target witness separate from logical terminal/visible result and older mode2 vectors.

**TEST-D14F57A5C96CF403332D-R166-01 (NotRun; verifies REQ-D14F57A5C96CF403332D-R166-01).** Proposed NotRun: selected reserve advances H with unchanged F/E, later abort is in verified extent but absent from authorized target disclosure; missing required extent witness refuses.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
