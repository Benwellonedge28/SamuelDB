---
document_id: "SDB-DOC-B0D6E6E6AA1F5F425BD6"
title: "B1 byte vectors, restore fault matrix and implementation gates"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 162
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/80-d1c-b1-vectors-and-release-gates"
contract_level: 3
design_path: "docs/implementation/80-d1c-b1-vectors-and-release-gates.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B0D6E6E6AA1F5F425BD6-R160-01","REQ-B0D6E6E6AA1F5F425BD6-R162-01","REQ-B0D6E6E6AA1F5F425BD6-R162-02"]
test_ids: ["TEST-B0D6E6E6AA1F5F425BD6-R160-01","TEST-B0D6E6E6AA1F5F425BD6-R162-01","TEST-B0D6E6E6AA1F5F425BD6-R162-02"]
referenced_requirement_ids: []
prior_document_sha256: "7fbdf23985c48c56207cc8bb50d55adbd604b9e4f830e86662dde9106aabac15"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f5b438496b52fda3878c68c0daa9b300363010f7dda8f7d21740cc80d82a737e"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-B0D6E6E6AA1F5F425BD6-R160-01","test":"TEST-B0D6E6E6AA1F5F425BD6-R160-01","status":"NotRun"},{"requirement":"REQ-B0D6E6E6AA1F5F425BD6-R162-01","test":"TEST-B0D6E6E6AA1F5F425BD6-R162-01","status":"NotRun"},{"requirement":"REQ-B0D6E6E6AA1F5F425BD6-R162-02","test":"TEST-B0D6E6E6AA1F5F425BD6-R162-02","status":"NotRun"}]
---

# B1 byte vectors, restore fault matrix and implementation gates

**Design only.** The golden archive is empty D1C genesis; test nonempty semantics with [the D1C typed trace](74-d1c-semantic-vectors.md) and exactly four committed positions plus one durable abort. This is a handoff for implementation, not observed engine behavior.

## Reproducible empty genesis fixture

StoreID octets 01…10 hex and provider ID sixteen 20 hex octets, matching D1C V1. WriterID bytes 10…1f hex; manifest ObjectID 1, active WAL ObjectID 7. Manifest generation, committed position, catalog/policy epochs and all counts are zero; no outcomes or immutable objects. Active starts ordinal 0, previous digest all zero, with an F1 WAL header and no frames. Use exact verified F1 and A/B encoding; no placeholder padding. D32 values below are raw bytes in archive, hex only for presentation.

| Item | Golden result |
|---|---|
| Header size / bundle size incl. footer | `136 / 909 bytes` |
| Exact header | `534442424b50303101000000000000000102030405060708090a0b0c0d0e0f100000000000000000000000000000000000000000000000000000000000000000e682c36f86e7aa02e9cd4f58f9bbfae5269893eea395fad1e740f8ff4b8d68bbcb1cee5d463c3deec19f0405e4dd1f7d1220a902d08875b756034b6869e9ea790400000000000000` |
| Manifest payload digest | `e682c36f86e7aa02e9cd4f58f9bbfae5269893eea395fad1e740f8ff4b8d68bb` |
| Empty catalog root | `7cb590d53369f9434da1dbb26750efdfd95dd8e8bc99e992f87ad065f7dd544a` |
| Empty rows root | `c8f3545d295138616da1a54a7351cb2e20b0a22d657eeafe77b7c0bc97cd267f` |
| Empty outcomes root | `ef45480d25172333529aaa5adc291f85cc145cac6e8ff68bf6f6b43e6ae23d3d` |
| Final state digest | `cb1cee5d463c3deec19f0405e4dd1f7d1220a902d08875b756034b6869e9ea79` |
| Member 1: 68 bytes; member digest | `e1d63b62d40ebaa5a2e50b8e41ce02d6e8da5d863c5fa04de23ee0d6e868cc7d` |
| Member 2: 100 bytes; member digest | `ec4f5320ba43baa627764ebe3b69a3b798896d7e15472f45cc01c482ddac2c17` |
| Member 3: 237 bytes; member digest | `6b4bd16f0d1fb83a2dff7b7fd1670bf573794e2fb716336ebae8e04abd826f74` |
| Member 7: 64 bytes; member digest | `b781ed6e4c4198e5ab1ec1f3c4168f4624d0df1adef459cd7ed0535a596a0357` |
| Bundle footer | `b66c7162ea706ee2fb325c66304879e18a3396e6efb3f9a7a373009d159434e7` |
 
An independent pack reader must observe the expected member sequence 1, 2, 3, 7 and exact payload sizes shown above, accept the footer, and reconstruct genesis while refusing to fabricate a previous known receipt. The mode-2 bootstrap and all manifest/slot cross-checks remain mandatory. The cut is genesis only: an empty data state after abort cannot use this fixture as a substitute.

## Nonempty and failure scenarios

| Case | Fault or setup | Required assertion |
|---|---|---|
| B1-01 | Capture after D1C trace F (4 committed positions and a durable abort), append a later write after source admission resumes. | Includes B/F eligible decisions and excludes later write. Same logical frontier with missing abort must fail evidence comparison. |
| B1-02 | Copy source active file while the writer appends instead of copying the pinned header. | Never publish a B1 bundle; active member must be exactly the verified empty header copied under the exclusion gate. |
| B1-03 | Alter entry length, truncate footer, append byte, change order, add extra object, duplicate member or give wrong kind the correct bytes. | Structural verification fails; no ordinary read-only restore or promotion. |
| B1-04 | Remove one required semantic row or replace a decimal with a superficially equivalent noncanonical value, recompute archive digests. | Comparison to trusted original digest or required semantic validation fails. No promotion. |
| B1-05 | Cut before publication, after stage sync, and after rename but before parent barrier. | No published-success receipt before barrier; uncertain final name is reverified, existing output never overwritten. Pin release after abort does not delete existing user backups. |
| B1-06 | Burst memory/input demand exceeds budget. | ResourceExhausted, bounded allocations, no partial ordinary restore. Re-run without tampering and compare source unchanged. |
| B1-07 | Restore drill on private scratch twice with no writer grant. | Same typed values, counts, receipt statuses and state root; independent second open cannot rely on first process cache. Write rejects with no effects. |
| B1-08 | Same commit frontier but additional acknowledged abort after archive; relocation requested. | Final source re-capture differs in outcome coverage, so stale archive is refused or replaced by a newly verified final cut. |
| B1-09 | Attempt simultaneous source/target startup; inject CAS ambiguity, lost fence or crash at each transfer phase. | At most one admitted writer. No target before final grant, no source after transfer. Unsupported environment remains read-only. |
| B1-10 | Valid structure and locally recomputed digest with no independently expected cut/custody. | No eligibility or completeness claim, regardless of parser success. |
| B1-11 | Restore target provider ID differs; attempt to patch Store.meta. | Refuse existing-mode promotion. Provider migration/import is separate; original archive not rewritten. |

## Implementation gates

1. [Backup capture](../../crates/samueldb-backup/src/backup.contract.md) and [snapshot pin](../../crates/samueldb-backup/src/snapshot.contract.md): interleave writes, no post-cut leakage, no uncovered terminal abort. Model evidence first.
2. [Archive codec](../../crates/samueldb-backup/src/archive.contract.md) and [verification](../../crates/samueldb-backup/src/verification.contract.md): independent encoder/decoder, accepted genesis goldens and nonempty fixtures, budgets, manifest/cut mismatch and replay proof.
3. [Restore implementation](../../crates/samueldb-backup/src/restore.contract.md) and [integration drill](../../tests/integration/backup_restore.contract.md): read-only restore independent of any writable provider, typed known/unknown outcome cross-check, no external callbacks. Qualify output media for actual durability before promising it.
4. For same-store relocation, require an independent measured fencing test including stale handles, I/O in flight, CAS and both root startup races on the claimed provider. Without proof, Verify/InspectRestore may qualify but Promote does not. Benchmarks report archive bytes, latency, resource peaks and observed restore time under a named synthetic workload; these are not production RPO/RTO commitments. No additional planned Rust paths.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L24: literal candidate | Review context |
| Requirements | L24: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L46: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L3: literal candidate | Review context |
| Concurrency | L44: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L5: Reproducible empty genesis fixture | Review section |
| Resource safety | L44: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L26: Nonempty and failure scenarios | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L7: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L3: literal candidate | Review context |
| Testing | L5: Reproducible empty genesis fixture | Review section |
| Acceptance criteria | L24: literal candidate | Review context |
| Traceability | L44: literal candidate | Review context |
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
| Failure/recovery | L27–42, Nonempty and failure scenarios; L29: &#124; Case &#124; Fault or setup &#124; Required assertion &#124; | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Existing B1 vectors MUST retain bytes and expected results; distinct mode-3 provider eligibility is not inferred. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [76-d1c-backup-cut-and-publication.md](76-d1c-backup-cut-and-publication.md) · [57-restart-checkpoint-and-durability-evidence.md](57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-B0D6E6E6AA1F5F425BD6-R160-01.** Existing B1 vectors MUST retain bytes and expected results; distinct mode-3 provider eligibility is not inferred.

**TEST-B0D6E6E6AA1F5F425BD6-R160-01 (NotRun; verifies REQ-B0D6E6E6AA1F5F425BD6-R160-01).** Pass unchanged B1 fixture with omitted mode-3 allocation evidence: report original result only.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Keep old mode2 goldens unchanged; define a separate proposed review lane for B1-ID1. Recompute raw member/bundle digest domains unchanged over selected variant bytes; check digest roles and exact independent expected cut, no new primitive.

### B1-ID1 independent reserve-only candidate fixture

Reuse the exact Rev160 ID1-A, P, O, N, H and I fixture byte strings from 67; these are mode3 Store.meta, selected CURRENT.B, generation1 manifest, outcome object9, sealed WAL7, active header8. Ordered archive kind/pair list: (1, zero,0), (2,zero,0), (3,WriterID,2), (4,WriterID,9), (6,WriterID,7), (7,WriterID,8). No segments because F/E/policy are zero; H2 and allocation ledger count1, physical coverage WAL7 ordinal1, original reserve A unknown (not a terminal receipt). Generate exact 68-byte member prefix with declared payload lengths, H(b1-member,payload), flags0 and listed pair; concatenate after header and before footer. Independent expected state/cut comes from the synthetic fixture declaration, not from archive self-hash. This produces the complete 2,009-byte candidate bundle. All old B1 mode2 fields and 909-byte golden fixture remain unchanged.

| Candidate fixture | Bytes | Raw SHA-256 |
|---|---:|---|
| B1-ID1 header | 136 | 24736565e364df21bcdf1ca2eef14870fa978fd3f5fd239bec70a527fbf88d98 |
| B1-ID1 allocation digest | 32 | 4eb92f6515da908d73be3f9a3211a5495f4ea8eeaad8a2465fe64ff3354dba26 |
| B1-ID1 state digest | 32 | e7e79756e078ba589503231e5c3b57e2ead9719ceb154fd33a18d6b90bfce83b |
| B1-ID1 footer | 32 | b951d295608d7bef35a7e1362ec423353c395c9aeae1f772e2b315f55ef1f99a |
| B1-ID1 full bundle | 2009 | c6575bb9ca6ecd3475180d8cba5dab8189efe8307327c84a3026fa76b3466658 |

#### B1-ID1 header

```text
53 44 42 42 4b 50 30 31 01 00 01 00 01 00 00 00
01 02 03 04 05 06 07 08 09 0a 0b 0c 0d 0e 0f 10
01 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00
38 c1 c7 49 4c 2d 4b da b8 ce f5 2f 89 d4 d3 04
5f ec cf 7f 43 be 99 e7 3c 8a e5 95 07 29 91 fd
71 18 e2 ee 27 7c 88 b3 4f 92 b9 35 a8 b7 f3 48
e3 53 fe 6a 46 a0 09 0f 1e 1d af 8b e1 52 34 4c
06 00 00 00 00 00 00 00
```

#### B1-ID1 allocation digest

```text
bf f8 b8 3e 66 11 19 e6 7b 2a cc b7 bf ce 40 47
af 54 ef 82 55 8c e4 04 58 e9 cc af a8 ae d2 ed
```

#### B1-ID1 state digest

```text
71 18 e2 ee 27 7c 88 b3 4f 92 b9 35 a8 b7 f3 48
e3 53 fe 6a 46 a0 09 0f 1e 1d af 8b e1 52 34 4c
```

#### B1-ID1 footer

```text
98 be 6d f1 3d 40 4d 79 b2 66 d9 b6 01 9f 6c 78
dd 5c f0 d8 32 1a e4 ce 2e ee 2f ea f9 dd 94 e1
```

Independent documentary checks: complete mode3 member closure, exact mode3 OutcomeRoot/AllocationEntry, original coverage and checked H2 state preimage, archive raw hashes and footer. Reconstructed the original 909-byte mode2 B1 golden independently and matched all eleven printed header/domain/member/footer values. Actual encoder/decoder, provider, capture, publication and restore acceptance remain NotRun.

Controlling design references: [77-d1c-b1-archive-byte-format.md](77-d1c-b1-archive-byte-format.md) · [78-d1c-backup-state-and-receipts.md](78-d1c-backup-state-and-receipts.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [67-g2-durable-golden-vectors.md](67-g2-durable-golden-vectors.md).

**REQ-B0D6E6E6AA1F5F425BD6-R162-01.** Mode3 fixture qualification MUST track covered reservations and safe private publication separately from member/whole digest correctness; no real provider pass.

**TEST-B0D6E6E6AA1F5F425BD6-R162-01 (NotRun; verifies REQ-B0D6E6E6AA1F5F425BD6-R162-01).** NotRun: Compare clean genesis H1/count0/coverage0 and non-genesis reserve-only F0/H2 with outcome; validate exact role separately. Feed correctly shaped archive with no trusted expected cut: structural-only; wrong H/cut leaves no published output.

**REQ-B0D6E6E6AA1F5F425BD6-R162-02.** The B1-ID1 independent fixture MUST reproduce the exact 2,009-byte bundle and trusted cut with H2 but F/E/policy zero, not mistake reserve-only for clean genesis or a terminal outcome.

**TEST-B0D6E6E6AA1F5F425BD6-R162-02 (NotRun; verifies REQ-B0D6E6E6AA1F5F425BD6-R162-02).** NotRun: independently compare all member lengths and digests, header, state and footer; remove allocation entry or detach expected cut and refuse qualified state. Legacy B1 909-byte fixture must retain original profile meaning.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
