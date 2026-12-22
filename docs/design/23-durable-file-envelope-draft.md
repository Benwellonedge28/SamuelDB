---
document_id: "SDB-DOC-D65BDFA5D3D0B64D271F"
title: "Draft durable file envelope SDB-F1"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/23-durable-file-envelope-draft"
contract_level: 1
design_path: "docs/design/23-durable-file-envelope-draft.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D65BDFA5D3D0B64D271F-R160-01"]
test_ids: ["TEST-D65BDFA5D3D0B64D271F-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "e5ae98ef729d7862b47070b0cd2a866b5cc36e449272e65768925e7726b6f0d5"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8947191b2183587acc3f654a620f0ad68d9779142f05aafc617c10a981ef5f38"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-D65BDFA5D3D0B64D271F-R160-01","test":"TEST-D65BDFA5D3D0B64D271F-R160-01","status":"NotRun"}]
---

# Draft durable file envelope SDB-F1
**Status: proposed.** Freeze the envelope independently from [canonical values](22-canonical-value-profile-draft.md). The design does not certify a medium, OS, or cryptographic suite.

## Prefix
Offsets are zero-based; multibyte header integers are unsigned little-endian. Prefix length is 64 bytes. Format features are bit positions in the appropriate kind's versioned registry.

| Bytes | Field |
|---|---|
| 0–7 | Kind-specific magic: ASCII SDBSEG01 / SDBWAL01 / SDBMAN01 / SDBEXP01 |
| 8–9 | Major format version; initially 1 |
| 10–11 | Minor format version; initially 0 |
| 12–15 | Total header bytes (at least 64), before any frame payload |
| 16–23 | Required feature mask |
| 24–31 | Optional feature mask |
| 32–47 | Store incarnation ID, opaque 16 octets |
| 48–55 | Object ID, unique within incarnation |
| 56–59 | CRC32C of the complete header through total header length, with this field zeroed |
| 60–63 | Reserved, zero for F1 |

Header extension bytes are bounded by profile and independently versioned; unknown required features reject the file. No header extension is currently defined. Do not skip or copy arbitrary optional extensions before a registry entry declares safe skip semantics. Prefix checksum validates structure, not authenticity, and must not be the sole integrity mechanism for authenticated stores.

## Frames
Use 16-byte frame prefix: kind (u16), flags (u16), payload length (u32), ordinal (u64). Payload follows, then CRC32C (u32 little-endian) over frame prefix plus exact stored payload. Unknown flags/kinds reject by default. Physical frame size may be smaller than 4 GiB by profile; this framing limit is not a value size or precision ceiling. Enforce monotonically increasing ordinals within each physical object, with first ordinal zero and no wrap. Larger logical content needs explicit ordered chunk records and a verified manifest root; chunking specification is separate from CV1. An authenticated/encrypted frame additionally uses reviewed AEAD bound to immutable header/file identity, frame kind, ordinal and relevant data scope. The cryptographic suite and nonce allocator must be approved before encrypted write support.
 
## Publication
Writers never mutate published segment/manifest objects in place. WAL segments are explicitly append-only while active. Manifest records current checkpoint/frontier, ordered required file identifiers, incarnation, provider-confirmed integrity and retained log chains. Write the candidate and sync, publish compare-and-replace on the certified provider then apply required directory or metadata barrier. A previously valid manifest remains independently discoverable until successor is durable and all relevant pins are released. A checksum failure reports identity and offset safely and never authorizes silently using an earlier generation that omits an acknowledged prefix.

## Review gates
Test exact byte lengths, endian behavior, CRC at standard vectors, truncated headers, unknown features, overflow, failed sync and stale manifest pointers. Certify filesystem/object-store publication semantics separately. Review the authenticated envelope before naming any encrypted profile supported. Exact manifest payload fields and larger-value chunk descriptors still need freeze.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L23: literal candidate | Review context |
| Scope | L20: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L20: literal candidate | Review context |
| Requirements | L20: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L20: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L26: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L23: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L20: literal candidate | Review context |
| Algorithms | L26: literal candidate | Review context |
| State management | L26: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L20: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L20: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L20: literal candidate | Review context |
| Reliability | L26: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L1: Draft durable file envelope SDB-F1 | Review section |
| Serialization | L5: literal candidate | Review context |
| Compatibility | L20: literal candidate | Review context |
| Extensibility | L20: literal candidate | Review context |
| Configuration | L20: literal candidate | Review context |
| Observability | L26: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L29: literal candidate | Review context |
| Testing | L29: literal candidate | Review context |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L26: literal candidate | Review context |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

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

Provisional IdentityReservationV1 assigns required bit 3 to mode-3 WAL, manifest, and outcome families only. Mode-3 WAL mask 10, manifest/outcome mask 12; segment/chunk unchanged. F1 sizes, checksum fields and old modes untouched.

Controlling design references: [63-g2-durable-format-profile.md](../implementation/63-g2-durable-format-profile.md) · [64-store-bootstrap-and-authority-slots.md](../implementation/64-store-bootstrap-and-authority-slots.md) · [65-wal-payload-and-chain-encoding.md](../implementation/65-wal-payload-and-chain-encoding.md) · [66-manifest-and-checkpoint-payloads.md](../implementation/66-manifest-and-checkpoint-payloads.md).

**REQ-D65BDFA5D3D0B64D271F-R160-01.** The envelope parser MUST intersect family and verified mode before permitting required mask and registered payload kinds; structural recognition is separate from admission.

**TEST-D65BDFA5D3D0B64D271F-R160-01 (NotRun; verifies REQ-D65BDFA5D3D0B64D271F-R160-01).** NotRun: With otherwise candidate-correct objects, try WAL mask 8, WAL mask 12, and manifest mask 10 under mode 3. Refuse each before payload replay; check prior envelopes byte-for-byte.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
