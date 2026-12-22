---
document_id: "SDB-DOC-9E9405A107C7ED9E8B28"
title: "H1: sealed history extension for local D1C backup"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 162
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/93-d1c-h1-archive-coverage"
contract_level: 3
design_path: "docs/implementation/93-d1c-h1-archive-coverage.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-9E9405A107C7ED9E8B28-R160-01","REQ-9E9405A107C7ED9E8B28-R162-01"]
test_ids: ["TEST-9E9405A107C7ED9E8B28-R160-01","TEST-9E9405A107C7ED9E8B28-R162-01"]
referenced_requirement_ids: []
prior_document_sha256: "f47710f6c0247c013fdfb810a9ff92f8ea78d3b228a9cd3cffabf210fbdced00"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "41dd3b68edb3b096fdeec1f61b170ab8420a8e25588b53d6427a5ec636c43a21"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-9E9405A107C7ED9E8B28-R160-01","test":"TEST-9E9405A107C7ED9E8B28-R160-01","status":"NotRun"},{"requirement":"REQ-9E9405A107C7ED9E8B28-R162-01","test":"TEST-9E9405A107C7ED9E8B28-R162-01","status":"NotRun"}]
---

# H1: sealed history extension for local D1C backup

**Revision 047:** [Scoped design refinement](314-r047-storage-recovery-authority.md); this takes precedence for its named first profiles only.

**Revision 020 proposal, design only.** H1 extends a verified [B1 checkpoint archive](76-d1c-backup-cut-and-publication.md) with a contiguous sequence of sealed D1C WAL files. It enables bounded restore to a named commit or terminal physical cursor inside verified coverage. It does not create a live standby, generic wall-clock PITR, production backup, protected archive, import or writable promotion. Disk layouts and B1 bytes are unchanged. The two archives are inputs to future backup software, not extra binaries in this documentation ZIP.

## Inputs, state and scope

| Operation | Requires | Result |
|---|---|---|
| Enroll | Authorized source and B1 verified base; compare StoreID, profile mode, manifest lineage, frozen receipt coverage and selected active header under the source fence | Retention pin on the B1 branch and required WAL continuation; no claim that additional commits are already recoverable |
| Extend | Scope, prior enrollment, qualified current ancestry and verified sealed files | New immutable H1 cumulative prefix from the same B1 anchor; publish only after checked copy and destination barriers |
| Describe | Verified base+extent expected digests and current authorization | Exact clock-independent covered frontier, available compatible terminal cursor range, explicit omissions |
| InspectAt | Authorized exact target within verified coverage; independent staging and budget | Read-only restored state and eligible historical receipts at the cutoff, never ordinary writable Ready |

The planned source is one synthetic local store with the existing mode-2 single-writer semantics, no archive pruning of eligible retry window or partial-frame truncation. StoreID is not on its own proof of a single history; bind the exact B1 bundle footer and source-authorized ancestry. The scope includes current authorization for restore inspection and historical record/receipt exposure, not archived policy alone.

## Capture, progress and retention

1. Begin with the B1 active header and its predecessor from the selected manifest. The first H1 member must be the **same active file identity**, exact header bytes and expected predecessor, now sealed under verified D1 rules. Require scope proof that the archived objects were admitted as the contiguous chain on that source. Reject a successor chosen only by name, ID proximity, newer time or local checksum.
2. If the B1 active header-only file was replaced without a seal, H1 version 1 has no empty-replacement bridge. Start a newer B1 base. Do not invent a fake seal or arbitrarily connect a new first WriterID/ObjectID. After the admitted first member, follow verified full-object predecessor digests and monotonically consecutive committed positions; include abort-only members even when first/last commit positions are zero. May capture safe verified retirement of a fully framed old WAL under the qualified writer takeover protocol, without inventing logical writes.
3. A complete prefix may be exported as a new immutable version of an extent: same initial base, all prior member bytes present and unchanged in original order, new sealed members appended in order. H1 transfer is cumulative; physical dedup, remote shipping, staging resumption and general incremental chain semantics are separate designs. Do not update a previously verified extent in place. Hold source pins through a fresh staged copy and an independent verification pass; publish using the B1 staging/file/directory barrier contract.
4. A lagging archive records the last **published** terminal/commit coverage, not the live commit frontier or a promised recovery objective. Pin resources under explicit quotas; if needed, pause archive admissions, report measured lag and escalate via policy, never silently drop a required segment or report latest coverage. Forced retention release is an explicit authorized departure from that enrollment; earlier completed artifacts keep their own covered horizons, but extension requires a provable continuous chain or a new base.
5. Archived captures use raw sealed bytes only. Required corruption, gap, fork or missing externally trusted scope evidence refuses verified publication/restore. A cryptographic hash is not source authorization or freshness. Verified H1 only augments its named B1 base; B1 exact checkpoint restore remains independently available.

[PostgreSQL’s continuous archiving guidance](https://www.postgresql.org/docs/18/continuous-archiving.html) motivates retaining an uninterrupted WAL sequence and explicit history/target provenance. H1 deliberately selects a narrower verified commit/cursor subset, not PostgreSQL’s time-target or timeline semantics.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, state and scope | Review section |
| Ownership | L16: literal candidate | Review context |
| Does not own | L23: literal candidate | Review context |
| Requirements | L20: literal candidate | Review context |
| Invariants | L23: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L16: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L20: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L16: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L23: literal candidate | Review context |
| Security | L16: literal candidate | Review context |
| Errors | L20: literal candidate | Review context |
| Recovery | L16: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L21: literal candidate | Review context |
| Observability | L16: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L20: literal candidate | Review context |
| Traceability | L16: literal candidate | Review context |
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

D1C-ID1 is a provisional mode-3 design, separate from released profiles. History coverage MUST NOT infer absence of ID reservation from a covered logical commit range; H1 remains held without any byte change. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [57-restart-checkpoint-and-durability-evidence.md](57-restart-checkpoint-and-durability-evidence.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-9E9405A107C7ED9E8B28-R160-01.** History coverage MUST NOT infer absence of ID reservation from a covered logical commit range; H1 remains held without any byte change.

**TEST-9E9405A107C7ED9E8B28-R160-01 (NotRun; verifies REQ-9E9405A107C7ED9E8B28-R160-01).** An extent reports zero committed transactions but includes known reserve 02; missing that evidence blocks mode-3 equivalence.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 design candidate only; current D1C-ID1, G1-V and B1/H1 mode2 remain unchanged. No source authority, reclaim or writable historical promotion.

Controlling design references: [flush.contract.md](../../crates/samueldb-wal/src/flush.contract.md) · [95-d1c-h1-exact-target-restore.md](95-d1c-h1-exact-target-restore.md).

**REQ-9E9405A107C7ED9E8B28-R162-01.** H1-ID1 enrollment MUST bind exact verified mode3 B1-ID1 footer and base-active header bytes, verify complete sealed source ancestry including no missing reserve-only member and no empty structural bridge, and publish immutable copied bytes from private staging only after checked file and same-parent directory evidence. Existing H1 v1.0 is unchanged.

**TEST-9E9405A107C7ED9E8B28-R162-01 (NotRun; verifies REQ-9E9405A107C7ED9E8B28-R162-01).** NotRun: Use B1 active A then reserve-only B and commit C. A replacement active H with identical F and E, an omitted B, or failed directory publication independently prevents qualified new extent; old extent remains unchanged.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
