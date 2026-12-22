---
document_id: "SDB-DOC-2250BEEF18E149DD27B2"
title: "B1 archive wire bytes and exact member set"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 162
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/77-d1c-b1-archive-byte-format"
contract_level: 3
design_path: "docs/implementation/77-d1c-b1-archive-byte-format.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2250BEEF18E149DD27B2-R160-01","REQ-2250BEEF18E149DD27B2-R162-01"]
test_ids: ["TEST-2250BEEF18E149DD27B2-R160-01","TEST-2250BEEF18E149DD27B2-R162-01"]
referenced_requirement_ids: []
prior_document_sha256: "49de875f7c14f58b4acc336748a5bf424ec9f82fbce91ace8743a914730a817b"
source_revision: "Rev145"
coverage_status: "R162 B1-ID1/H1-ID1 read-only candidate reconciliation; scoped D4 disposition recorded separately"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "18c834f3a9c68919f75ed32e4ab05739671d1d1bdda4107d87d190ed799951d0"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-2250BEEF18E149DD27B2-R160-01","test":"TEST-2250BEEF18E149DD27B2-R160-01","status":"NotRun"},{"requirement":"REQ-2250BEEF18E149DD27B2-R162-01","test":"TEST-2250BEEF18E149DD27B2-R162-01","status":"NotRun"}]
---

# B1 archive wire bytes and exact member set

**Candidate only, local offline uncompressed archive.** The archive described here is a future SamuelDB backup format, separate from the ZIP containing the design documents. All multi-byte integers are unsigned little-endian. ID means fixed 16 octets; D32 is raw SHA-256. No payload has an embedded output path. Hash purpose notation H(p, b) means SHA-256 of ASCII SDB1/ followed by ASCII p, one zero octet, then b.

## Header: exactly 136 bytes

| Offset | Field | B1 rule |
|---|---|---|
| 0–7 | magic | ASCII SDBBKP01 |
| 8–9, 10–11 | major/minor u16 | 1/0 only |
| 12–15 | required flags u32 | 0; any other value Unsupported |
| 16–31 | StoreID | Nonzero, equals Store.meta and selected manifest |
| 32–39 | generation u64 | Selected CURRENT generation |
| 40–47 | position u64 | Exact checkpoint commit position |
| 48–55, 56–63 | catalog and policy epochs u64 | Exact checkpoint epochs; policy 0 for D1C |
| 64–95 | manifest digest D32 | Existing SDB1/manifest domain over the selected manifest payload |
| 96–127 | state digest D32 | Independent logical inventory in [state and receipts](78-d1c-backup-state-and-receipts.md) |
| 128–131 | entry count u32 | Exact number of entries, at least four, checked under grant |
| 132–135 | reserved u32 | All zero |

Each entry = Kind u16, flags u16 (zero), WriterID, ObjectID u64, byte length u64, D32 H(b1-member, exact payload), followed by exact payload. Prefix is 68 bytes. Entries are sorted ascending by Kind numeric, raw WriterID bytes, then ObjectID numeric; requires uniqueness. All B1 payloads are nonempty. Authenticate neither name, role nor content through path conventions: derive kind and IDs, cross-check membership below, then decode qualified bytes. Last 32 bytes are H(b1-bundle, exact header and all entry prefix+payload bytes); footer excludes itself. Reject trailing bytes, unknown flags/kinds, noncanonical order, count/length mismatch and incomplete footer. No compression, indexes, padding, links, implicit members or multipart syntax.

| Kind | Role | WriterID/ObjectID rule and cardinality |
|---:|---|---|
| 1 | Store.meta | All-zero ID and 0 sentinel, once, valid mode 2 |
| 2 | Selected CURRENT descriptor | All-zero ID and 0 sentinel, once; slot number checked against generation |
| 3 | Selected F1 manifest | Exact descriptor pair, once |
| 4 | F1 outcome checkpoint | Exact manifest-listed kind-4 pair, once iff required by manifest |
| 5 | F1 row/catalog segment | Exact manifest-listed kind-2 pairs, one per listed immutable member |
| 6 | F1 sealed WAL | Exact manifest-listed kind-5 pairs, one per listed immutable member with verified chain |
| 7 | Header-only active WAL | Exact active descriptor pair, once; member length exactly 64 |

No cross-kind nonzero pair reuse: the selected manifest, immutable objects and active file occupy distinct file identities. Map B1 kinds to physical purposes explicitly; B1 member digests **add to**, not replace, F1 and manifest digest checks. Chunk objects are unsupported in D1C-B1, even if a parser can read their headers. Absent required files are fatal; additional members are also fatal. The reconstructed cut is evaluated from the selected manifest, not by opening the copied descriptor as a live recovery directory. The older CURRENT slot, local lockfile, source paths, caches, credentials and provisioning artifacts are never archived.

## Verification mechanics

Parse from an authorized immutable handle or an exclusively-held staging copy, not an adversary-replaceable path. Enforce typed cardinality/order and reserve bytes/entries/verification work before allocation or touching output. Check fixed lengths and checked additions (never rely on machine integer truncation). Stream large member hashes in bounded chunks; add checked exact length to evidence. Run F1 byte/CRC, scope/capability, semantic and outcome-coverage verification before returning VerifiedArchive. A header presenting the expected store or a correct footer is insufficient. Use [design-only fixtures](80-d1c-b1-vectors-and-release-gates.md) to confirm byte order.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L33: literal candidate | Review context |
| Requirements | L33: literal candidate | Review context |
| Invariants | L33: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L33: literal candidate | Review context |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | L21: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L37: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L37: literal candidate | Review context |
| Security | L37: literal candidate | Review context |
| Errors | L21: literal candidate | Review context |
| Recovery | L33: literal candidate | Review context |
| Serialization | L1: B1 archive wire bytes and exact member set | Review section |
| Compatibility | L33: literal candidate | Review context |
| Observability | L37: literal candidate | Review context |
| Testing | L35: Verification mechanics | Review section |
| Acceptance criteria | L37: literal candidate | Review context |
| Traceability | L33: literal candidate | Review context |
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
| Acceptance evidence | L36–40, Verification mechanics; L38: Parse from an authorized immutable handle or an exclusively-held staging copy, not an adversary-replaceable path. Enforce typed cardinality/order and reserve bytes/entries/verification work before allocation or touching output. Check fixed lengths and checked additions (never rely on machine integer truncation). Stream large member hashes in bounded chunks; add checked exact length to evidence. Run F1 byte/CRC, scope/capability, semantic and outcome-coverage verification before returning Verifie […] | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 is a provisional mode-3 design, separate from released profiles. Existing B1 byte contract MUST remain unchanged and MUST NOT advertise mode-3 support. G1-V, mode 1/2, protected and branch behavior are unchanged. Test is proposed, NotRun.

Controlling design references: [76-d1c-backup-cut-and-publication.md](76-d1c-backup-cut-and-publication.md) · [57-restart-checkpoint-and-durability-evidence.md](57-restart-checkpoint-and-durability-evidence.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [91-d1c-crash-evidence-matrix.md](91-d1c-crash-evidence-matrix.md).

**REQ-2250BEEF18E149DD27B2-R160-01.** Existing B1 byte contract MUST remain unchanged and MUST NOT advertise mode-3 support.

**TEST-2250BEEF18E149DD27B2-R160-01 (NotRun; verifies REQ-2250BEEF18E149DD27B2-R160-01).** Attempt mode-3 same-store restore using unchanged mode-2 B1 profile qualification; refuse capability.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1 uses unchanged SDBBKP01 136-byte header and 68-byte member prefixes, provisional version 1.1 and required flags exactly 1. Mode2 1.0/flags0 byte assignments and seven member kinds unchanged. Kind1 is verified mode3 Store.meta, kind4 is typed mode3 outcome ledger where required; active member remains exactly 64 bytes. Select only by independently trusted expected variant and mode, never by magic sniffing.

Controlling design references: [64-store-bootstrap-and-authority-slots.md](64-store-bootstrap-and-authority-slots.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [78-d1c-backup-state-and-receipts.md](78-d1c-backup-state-and-receipts.md) · [80-d1c-b1-vectors-and-release-gates.md](80-d1c-b1-vectors-and-release-gates.md).

**REQ-2250BEEF18E149DD27B2-R162-01.** A reader MUST reject wrong version/flag/mode before exposing any output or treating a malformed length as a candidate for another decoder. Detached shape can qualify structural inspection only.

**TEST-2250BEEF18E149DD27B2-R162-01 (NotRun; verifies REQ-2250BEEF18E149DD27B2-R162-01).** NotRun: Supply a valid mode2 bundle under a mode3 expectation and variant1.1/flag1 with mode2 Store.meta independently; neither gives qualified state. Change active-header length to 65 and reject exact member shape.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
