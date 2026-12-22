---
document_id: "SDB-DOC-ED9F7BA44AC1063C0A5D"
title: "B1 logical inventory and terminal outcome evidence"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 162
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/78-d1c-backup-state-and-receipts"
contract_level: 3
design_path: "docs/implementation/78-d1c-backup-state-and-receipts.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-ED9F7BA44AC1063C0A5D-R160-01","REQ-ED9F7BA44AC1063C0A5D-R162-01"]
test_ids: ["TEST-ED9F7BA44AC1063C0A5D-R160-01","TEST-ED9F7BA44AC1063C0A5D-R162-01"]
referenced_requirement_ids: []
prior_document_sha256: "bb46d542aef9b2c592683e434a140fa1eea5a088779994168903add07c261cfa"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "97cbece0d59d04274cffeedf0877d82659473b7f8477f2d1782d04e3f51a2779"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-ED9F7BA44AC1063C0A5D-R160-01","test":"TEST-ED9F7BA44AC1063C0A5D-R160-01","status":"NotRun"},{"requirement":"REQ-ED9F7BA44AC1063C0A5D-R162-01","test":"TEST-ED9F7BA44AC1063C0A5D-R162-01","status":"NotRun"}]
---

# B1 logical inventory and terminal outcome evidence

**Revision 065:** Apply the [two-way D1C cross-check](407-r065-d1c-catalog-receipt-reconciliation.md) in addition to independent inventories and capture provenance.

**Revision 055:** [Scoped design refinement](370-r055-backup-restore-depth.md); applies only to the named candidate profiles.

**Revision 049:** [Scoped design refinement](333-r049-operator-job-contract.md); this takes precedence for its named first profiles only.

This is the expected-state comparison for [B1](77-d1c-b1-archive-byte-format.md). It preserves exact CV1 semantics and changes no transaction receipt rules. Commit position and physical cut together name an outcome snapshot. Relative clocks and cache contents are not evidence.

## Canonical inventory

For each list compute H(purpose, u64 count + entries in order), using H as defined in the byte contract. Use the [D1 common LP](65-wal-payload-and-chain-encoding.md) (u32 length + exact bytes) and u64 little-endian for version positions. No compression or lossless-to-lossy casting. Count exactly observed items; no placeholders for missing members. If streaming writers cannot know counts, obtain and pin count by verified first pass then stream second pass and check count again.

| Purpose | Ordered entry bytes |
|---|---|
| b1-catalog | Sorted by raw descriptor ObjectID: ObjectID + u64 creation position + LP(exact CV1 descriptor). |
| b1-rows | Sorted by raw ObjectID then complete CV1 key bytes: ObjectID + LP(key) + u64 committed version + LP(exact inline CV1 value). No tombstones. Physical order is not typed scan order. |
| b1-outcomes | Same scope/epoch/key order as D1 OutcomeEntry: LP(exact verified OutcomeEntry payload), including request digest, TxID, result and origin coordinates. No lookup for an unrelated tenant may expose this material. |

Final state digest = H(b1-state, StoreID + u64 commit position + u64 catalog epoch + u64 policy epoch + Coverage + D32 catalog + D32 rows + D32 outcomes). Coverage is one byte 0 only for validated empty genesis with no terminal evidence, otherwise one byte 1 then the original 16-byte covered WriterID, u64 WAL object ID and u64 last covered ordinal from the verified OutcomeRoot. Absent coverage is not an empty tuple. D1C’s retry window epoch 1 does not roll or prune; B1 refuses any unexpected retirement fences rather than dropping them. Content data, scoped receipt coordinates, physical object digests and backup transport digest remain distinct.

## Evidence reconciliation

- Verify catalog exactness (including creation epoch/scope), live key uniqueness, key/row equality and applicable descriptor for every row before inventorying. Reject semantically invalid required records even if their physical CRC/digests were recomputed. Read-only inspection may expose semantic lookup only after complete structural + state verification; it does not expose corrupt state for regular queries.
- Verify complete eligible outcome coverage from a qualified checkpoint and chain with independent expected frontier/physical anchor carried from capture. A hash comparison simply shows equality to a supplied inventory. A standalone artifact with internally consistent bytes but no trusted expected cut/digest must not claim completeness or freshness against its source. A manifest may have legitimately trimmed older WAL under checkpoint/retention rules; do not interpret trimmed history as allowed missing receipts. Require original/pinned checkpoint evidence for that retained anchor independent of member bytes. Otherwise classify provenance unconfirmed and do not promote.
- Keep abort outcome IDs and origin coordinates, even if user data commit position did not change. A known aborted operation may resolve only against its original, authorized scope; unknown and wrong-digest are different. A missing key is not historical NotAdmitted; backup scope does not authorize extending visibility.
- A B1 restore drill compares two independently opened read-only views against the same expected cut and checks actual typed values and receipt statuses, including exact Decimal/Rational, wide integer, stale caller key and at least one durable abort on non-genesis fixtures. Bundle integrity, logical equality, custody, restore drill and promotion eligibility are recorded separately.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L13: literal candidate | Review context |
| Requirements | L25: literal candidate | Review context |
| Invariants | L26: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L25: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L25: literal candidate | Review context |
| Integration | L28: literal candidate | Review context |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L13: literal candidate | Review context |
| Security | L25: literal candidate | Review context |
| Errors | L25: literal candidate | Review context |
| Recovery | L21: literal candidate | Review context |
| Serialization | L9: literal candidate | Review context |
| Compatibility | L13: literal candidate | Review context |
| Observability | L1: B1 logical inventory and terminal outcome evidence | Review section |
| Testing | L1: B1 logical inventory and terminal outcome evidence | Review section |
| Acceptance criteria | L1: B1 logical inventory and terminal outcome evidence | Review section |
| Traceability | L9: literal candidate | Review context |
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


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Existing backup window and receipt states MUST NOT serve as mode-3 allocation ledger proof solely from publication or transport receipt. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [76-d1c-backup-cut-and-publication.md](76-d1c-backup-cut-and-publication.md) · [57-restart-checkpoint-and-durability-evidence.md](57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-ED9F7BA44AC1063C0A5D-R160-01.** Existing backup window and receipt states MUST NOT serve as mode-3 allocation ledger proof solely from publication or transport receipt.

**TEST-ED9F7BA44AC1063C0A5D-R160-01 (NotRun; verifies REQ-ED9F7BA44AC1063C0A5D-R160-01).** A recipient verifies delivery but cannot inspect required allocation entry; mode-3 comparable status remains unqualified.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1 changes only state digest selection. Under ASCII SDB1/b1-id1-state+00 use prior preimage fields StoreID,F/E/policy u64 LE,Coverage,canonical catalog/rows/outcomes D32 then H[16] BE + allocationDigest D32. Allocation digest uses SDB1/b1-id1-allocation+00, count u64 LE, ordered LP(exact 0x0007 payload incl original locator), LP as existing u32 LE count. Count=H−1 checked; mode2 formula untouched. Bound full reachable reservation records and independently verified cut metadata.

Controlling design references: [65-wal-payload-and-chain-encoding.md](65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [77-d1c-b1-archive-byte-format.md](77-d1c-b1-archive-byte-format.md) · [80-d1c-b1-vectors-and-release-gates.md](80-d1c-b1-vectors-and-release-gates.md).

**REQ-ED9F7BA44AC1063C0A5D-R162-01.** State verification MUST match independently expected F/E/policy,H,allocation digest and physical coverage; include reserve-only, aborted and committed exact ordered identities. Unknown lifecycle never converted into terminal outcome.

**TEST-ED9F7BA44AC1063C0A5D-R162-01 (NotRun; verifies REQ-ED9F7BA44AC1063C0A5D-R162-01).** NotRun: Use F0 with one complete reachable reservation and no terminal. H2,count1 and matching coverage must be present; remove outcome reference or shorten cut and qualification fails even though visible rows and F remain equal.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
