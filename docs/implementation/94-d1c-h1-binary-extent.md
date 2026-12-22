---
document_id: "SDB-DOC-FE79AEC4F76A09971A74"
title: "H1 extent bytes and verification"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 162
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/94-d1c-h1-binary-extent"
contract_level: 3
design_path: "docs/implementation/94-d1c-h1-binary-extent.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-FE79AEC4F76A09971A74-R160-01","REQ-FE79AEC4F76A09971A74-R162-01"]
test_ids: ["TEST-FE79AEC4F76A09971A74-R160-01","TEST-FE79AEC4F76A09971A74-R162-01"]
referenced_requirement_ids: []
prior_document_sha256: "79e50e9fb040e453473342c6ced78c9663fab73b31069fd0ab07f9bc55333075"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bccf4f7ce67289be9e7d7099953355f0947213117f3081f898028cf1c165ff4b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-FE79AEC4F76A09971A74-R160-01","test":"TEST-FE79AEC4F76A09971A74-R160-01","status":"NotRun"},{"requirement":"REQ-FE79AEC4F76A09971A74-R162-01","test":"TEST-FE79AEC4F76A09971A74-R162-01","status":"NotRun"}]
---

# H1 extent bytes and verification

**Candidate only.** Interpret only with [H1 enrollment](93-d1c-h1-archive-coverage.md), the externally selected [B1 archive](77-d1c-b1-archive-byte-format.md) and existing [D1 sealed WAL framing](65-wal-payload-and-chain-encoding.md). Unsigned integers are little-endian. ID is 16 exact octets; D32 is a raw 32-octet digest. H(p,b) = SHA-256 of ASCII SDB1/ + ASCII p + zero byte + b.

| Header offset | Field | Rule |
|---|---|---|
| 0–7 | magic | ASCII SDBHST01 |
| 8–9, 10–11 | major/minor u16 | 1/0 only |
| 12–15 | required flags u32 | zero; any unknown feature is unsupported |
| 16–31 | StoreID | exact B1 and caller binding |
| 32–63 | B1 footer digest | exact original verified B1 bundle digest, not a transport ID or digest of this header |
| 64–95 | base active-header digest | H(h1-base-active, exact 64 B1 active member bytes) |
| 96–99 | member count u32 | nonzero, checked under effective resource grant |
| 100–103 | reserved u32 | zero |

Immediately follow with member entries in **verified chain order**, not sorted by identity. Each 112-byte prefix: WriterID (16), file ObjectID u64, byte length u64, predecessor D32, full sealed WAL D32, first commit position u64, last commit position u64. Exact WAL bytes follow each prefix. Whole-file digest is H(wal-object, complete F1 WAL bytes including its EndOfSegment). For a file with only abort/outcome or no committed decisions, both commit fields zero; actual verified scan must agree. No duplicate identities, no reuse of objects already sealed in B1, no unknown kind/flags, and no empty or active member. Footer is H(h1-extent, header + all prefixes and member bytes), excludes itself, followed by EOF.

## Verify in this order

1. Pin exact expected B1 and H1 digests from authorized custody/fixture declaration, not self-asserted names. If expected evidence is absent, record unverified provenance and do not claim a verified restore. Verify B1 separately. Check H1 lengths, footer, identity, flags, count and storage budget before materializing an ordinary view. Do not create output paths from archive bytes.
2. Require first sealed object header byte-for-byte equal to B1 active header, prefix identities equal to the base active descriptor, predecessor equal to its recorded previous sealed full-object digest. Every later object links to the verified predecessor, even across WriterID transition. Verify each full member length, header, flags, frame ordering, domain-separated hashes and terminal seal. No magic scanning or missing member repair in place.
3. Check commit bounds from actual complete terminal records, next commit beginning at B1’s position + 1 when present, and exact predecessor seal linkage even for files with zero commits. No arithmetic wrap. Conflicting eligible scoped terminal decisions, incompatible flags, bad typed descriptor or unqualified intent mode reject. Validate extension replay end-to-end in an isolated verifier under grant; when resolving a selected cutoff, do not expose later data or outcomes just because later frames checked out.
4. A byte-valid extent is not by itself proof that source wanted these files, or that later writes were archived. Record selection evidence and the externally authorized known frontier/physical cut for reporting. If the caller requests a region beyond present extent, return TargetNotCovered, never nearest-available success.

The sealed archive does not change source file durability, release pins prematurely, authorize writable restore, or guarantee current authorization from historical metadata. No external effects run when verifying or stepping an H1 extent.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L23: literal candidate | Review context |
| Requirements | L16: literal candidate | Review context |
| Invariants | L23: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L20: literal candidate | Review context |
| Interfaces | L20: literal candidate | Review context |
| Behaviour | L22: literal candidate | Review context |
| Integration | L23: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L20: literal candidate | Review context |
| Determinism | L21: literal candidate | Review context |
| Resource safety | L20: literal candidate | Review context |
| Security | L20: literal candidate | Review context |
| Errors | L22: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L3: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L20: literal candidate | Review context |
| Testing | L1: H1 extent bytes and verification | Review section |
| Acceptance criteria | L20: literal candidate | Review context |
| Traceability | L20: literal candidate | Review context |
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
| Acceptance evidence | L2–18, H1 extent bytes and verification; L4: **Candidate only.** Interpret only with [H1 enrollment](93-d1c-h1-archive-coverage.md), the externally selected [B1 archive](77-d1c-b1-archive-byte-format.md) and existing [D1 sealed WAL framing](65-wal-payload-and-chain-encoding.md). Unsigned integers are little-endian. ID is 16 exact octets; D32 is a raw 32-octet digest. H(p,b) = SHA-256 of ASCII SDB1/ + ASCII p + zero byte + b. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Existing H1 binary extents MUST retain their existing byte assignment and MUST NOT qualify candidate mode-3 identity coverage. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [93-d1c-h1-archive-coverage.md](93-d1c-h1-archive-coverage.md) · [57-restart-checkpoint-and-durability-evidence.md](57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-FE79AEC4F76A09971A74-R160-01.** Existing H1 binary extents MUST retain their existing byte assignment and MUST NOT qualify candidate mode-3 identity coverage.

**TEST-FE79AEC4F76A09971A74-R160-01 (NotRun; verifies REQ-FE79AEC4F76A09971A74-R160-01).** Old decoder verifies existing extent checks yet offers no mode-3 scope/origin proof; candidate remains unqualified.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

H1-ID1 uses SDBHST01 with existing header104, prefix112, entry KIND layout; provisional 1.1, flags bit0 only, exact B1-ID1 footer/base active header. Existing h1-base-active, h1-extent and wal-object domains unchanged. First exact B1 active header (mode3 WAL mask10) occurs in its fully sealed member. Follow exact full sealed predecessor chain, including reserve-only and abort-only zero/zero commit intervals. No empty bridge, cross-mode scope or duplicate original identity.

Controlling design references: [65-wal-payload-and-chain-encoding.md](65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [77-d1c-b1-archive-byte-format.md](77-d1c-b1-archive-byte-format.md) · [96-d1c-h1-fixtures-and-qualification.md](96-d1c-h1-fixtures-and-qualification.md).

**REQ-FE79AEC4F76A09971A74-R162-01.** The H1-ID1 reader MUST verify all extent privately, including later records outside requested projection, then apply an exact original cursor. AllocationThrough selects only 0x0016 original scope/kind; TerminalThrough selects only Commit or TxAbort; no EndOfSegment or nearest/current-head substitute.

**TEST-FE79AEC4F76A09971A74-R162-01 (NotRun; verifies REQ-FE79AEC4F76A09971A74-R162-01).** NotRun: Base H1, sealed reserve first and later commit. AllocationThrough selects reserve and returns H2/F0 with no terminal result, never disclosing later commit. Defective later chain member must prevent publishing even earlier requested cut.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
