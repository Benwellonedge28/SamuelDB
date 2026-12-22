---
document_id: "SDB-DOC-164A4C3B3CE0548195F0"
title: "P1R1: immutable protected storage objects"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 197
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/168-p1r1-protected-object-format"
contract_level: 3
design_path: "docs/implementation/168-p1r1-protected-object-format.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-164A4C3B3CE0548195F0-R163-01","REQ-164A4C3B3CE0548195F0-R197-01"]
test_ids: ["TEST-164A4C3B3CE0548195F0-R163-01","TEST-164A4C3B3CE0548195F0-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "445f7e7cab581dbd22e712488939d3bffffc6ce6e9cf50083e98cdb4f6d6f760"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "950e6c4507a9b7fd9bccd2ac3d4a775255e67a252a3f0c81c641b833733f24a0"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-164A4C3B3CE0548195F0-R163-01","test":"TEST-164A4C3B3CE0548195F0-R163-01","status":"NotRun"},{"requirement":"REQ-164A4C3B3CE0548195F0-R197-01","test":"TEST-164A4C3B3CE0548195F0-R197-01","status":"NotRun"}]
r197_review: {"disposition":"Scoped positive P1R1-FRAME0 structural design candidate; approval pending, actual provider/runtime NotRun","remaining_gate":"P1R1-FRAME0 positive private structural framing and AAD/nonce scope candidate pending exact owner approval. Actual Security-owned ChaCha20-Poly1305 provider full P-SAFE closure, authenticated payload/seal/write qualification, live key/randomness/freshness and full P1R1 activation remain held and NotRun; no positive authenticated result claimed."}
---

# P1R1: immutable protected storage objects

**Revision 052:** [Scoped design refinement](354-r052-protected-custody-evidence.md); applies only to the named first profiles.

**Revision 050:** [Scoped design refinement](337-r050-persisted-integrity-contract.md); this takes precedence for its named first profiles only.

**Design only.** P1R1 is the first rotatable protected-native format candidate, not enabled by D1/D1C and not compatible with the earlier inline-wrapped P1 sketch. Preserve its ChaCha20-Poly1305 suite and existing F1 prefix/endian authority. This tranche does not qualify crypto implementations or storage providers. Confidentiality scope is logical payload and independently protected registry contents, not file counts, sizes, access patterns, or approved opaque bootstrap identifiers. Unprotected spill, temporary plaintext, plaintext WAL, crash dumps containing payload, and persistent plaintext key material are forbidden for enabled P1R1.

## File header and frame bytes

Proposed F1 required bit 8 denotes P1R1; require it together with protected bit 0. The bit-0-only inline-wrap sketch is unshipped; refuse it under P1R1. Old readers reject bit 8. No format sniffing, guessed key profile, or fallback to D1. Base 64-byte F1 header is unchanged; after byte 63, P1R1 adds 36 immutable octets: offsets 64–65 = little-endian suite 1, 66–67 = little-endian extension length 36, 68–83 = nonzero opaque cryptographic scope ID, 84–99 = nonzero opaque DEK slot ID. Consume exactly 100 header bytes. Scope maps to provisioned store/tenant custody authority; file identity comes from the protected authority and immutable base header. A DEK slot ID is not a native path, provider alias or permission token. No KEK version, wrapped data key or mutable registry generation in file bytes.

Frame prefix and ordinal follow F1. Stored length includes fixed 16-byte authentication tag; prefix CRC32C remains over prefix plus stored ciphertext/tag, screening only accidental corruption. Use AAD = ASCII SDB-F1-P1R1 + one zero octet + SHA-256(exact 100 header octets) + 16-byte scope ID + exact 16-byte stored frame prefix. Nonce = 4 zero octets + ordinal as 8-byte unsigned big-endian integer. Validate structure, permitted kind/ordinal, tag length, budget, expected identity and exact root-backed wrapper **before** decryption. Verify complete tag before handing any plaintext to decoder. Zero-length logical payload allowed only by the controlling F1 object kind. No extra bytes, compression or partial plaintext return by guess. Canonical writer/reader and official known answer vectors must independently agree with [RFC 8439](https://www.rfc-editor.org/rfc/rfc8439.html#section-2.8).

## Nonce and custody invariants

Use a freshly generated 256-bit DEK for each physical object under a qualified cryptographic randomness and anti-clone lifecycle. At most one encryption attempt per ordinal under that key. Before invoking seal, consume the ordinal in-process; on an uncertain seal, abort that live writer object, never re-encrypt the ordinal. Buffered *already sealed* bytes may be retransmitted unchanged only to the same authorized offset through a qualified idempotent write protocol. Restart, clone, repair, writer-fence loss and any storage continuity uncertainty force a fresh writer object and fresh key; former file is read-only. Recover only the independently established committed prefix, never promote staged or undecidable records. An unknown tail must not be trimmed or reused without separate qualification. The ordinal maximum cannot wrap; capacity and cryptographic per-key usage are enforced with an earlier admitted profile budget via qualified provider.

Live keys are opaque bounded handles. A qualified provider must either execute the cipher internally or supply keys via reviewed private in-process handles with narrowly scoped lifetime and no public byte export. Use independent qualification evidence for deterministic framing, nonce uniqueness, random generation, dependency/build/target closure, process memory exposure, and storage barriers. Generic AEAD APIs or the design's nonce arithmetic alone do not qualify snapshot/VM cloning or entropy. Unavailable evidence means disabled capability.

Storage-native owns immutable file framing and provider I/O; security owns custody and suite admission; transaction/recovery decide durable publication and cut. Compare ciphertext membership and digest only against the current authenticated authority. A valid tag does not establish freshness or authority. Contextual wrapper linkage and rotation are defined separately in [key lifecycle](169-p1r1-key-registry-and-rotation.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L17: literal candidate | Review context |
| Requirements | L15: Nonce and custody invariants | Review section |
| Invariants | L15: Nonce and custody invariants | Review section |
| Dependencies | L19: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L11: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L13: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L13: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | L17: literal candidate | Review context |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L11: literal candidate | Review context |
| Observability | L19: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L19: literal candidate | Review context |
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


## Revision 163 — Protected storage, authority and durable identity reconciliation

P1R1 records and D1C-ID1 allocation evidence are independently scoped draft corridors. The protecting owner must not authenticate a frame and then hand it to the mode3 decoder as if that proved shared authority. An explicit future cross-owner bridge would have to bind immutable verified protection context, expected selected profile and original store/writer scope, exact frame extent, allocation provenance/coverage and authorized outcome; no such bridge is assigned.

Controlling design references: [63-g2-durable-format-profile.md](63-g2-durable-format-profile.md) · [65-wal-payload-and-chain-encoding.md](65-wal-payload-and-chain-encoding.md) · [204-p011-protected-bootstrap-byte-registry.md](204-p011-protected-bootstrap-byte-registry.md) · [214-p012-protected-wal-frontier.md](214-p012-protected-wal-frontier.md) · [354-r052-protected-custody-evidence.md](354-r052-protected-custody-evidence.md).

**REQ-164A4C3B3CE0548195F0-R163-01.** Current readers MUST fail closed on a requested combined profile before protected-frame or ID1 replay dispatch, without mode substitution.

**TEST-164A4C3B3CE0548195F0-R163-01 (NotRun; verifies REQ-164A4C3B3CE0548195F0-R163-01).** NotRun: Offer an ID1 mode3 synthetic reservation with a separately successful protected-context fixture from a different scope. Combined open is Unsupported; no typed payload returned, no allocation or durable effects.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 197 — Candidate design closure

### P1R1-FRAME0 proposed private structural fixture subcell and independent known-answer
This subcell verifies actual existing F1/P1R1 header/frame structure, CRC and derived exact AAD/nonce for public synthetic captured segment frame; no new bytes/format assignment, no authenticated production payload or real key access. Exact shape SDBSEG01, major1 minor0, length100, required mask0x101, optional0, suite1 extension36, expected original context; one isolated SegmentEntry frame kind2 flags0. Other protected object kinds, real source/current trusted root/key/AEAD/writer/public activation remain held. See protected_frame for exact positive algorithm, no weakening of P1R1 operational authority. Separate Encoding raw100 header SHA/CRC selector proposed; no existing profile graph transfer.

Independent nonsecret inert fixture values: store incarnation 11 repeated16, object ID9, scope22 repeated16, slot33 repeated16, ordinal0. Exact 100-byte header hex:
    5344425345473031010000006400000001010000000000000000000000000000111111111111111111111111111111110900000000000000c95b423300000000010024002222222222222222222222222222222233333333333333333333333333333333
Header CRC32C 0x33425bc9 (stored c95b4233). Raw SHA-256 exact header bytes:
    0e42166767e309a35d8e5232bb81be05fbbc94e79f1e9e70520b1dd1a17e3cd1
Prefix 16 bytes:
    02000000150000000000000000000000
AAD76:
    5344422d46312d50315231000e42166767e309a35d8e5232bb81be05fbbc94e79f1e9e70520b1dd1a17e3cd12222222222222222222222222222222202000000150000000000000000000000
Nonce12:
    000000000000000000000000
Public fixture key (never real DEK/never reuse for live writes):
    000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f
Opaque five-byte fixture AEAD plaintext (not valid typed SegmentEntry proof):
    0703616263
Independently calculated standard ChaCha20-Poly1305 ciphertext||tag (21 bytes):
    1fbb2353ce29357249a957987bb90c093015d79d00
Complete frame 41 bytes (CRC32C 0x6a6d2aee stored ee2a6d6a):
    020000001500000000000000000000001fbb2353ce29357249a957987bb90c093015d79d00ee2a6d6a
Documentary oracle generated using an already present host Python cryptography 50.0.0 AEAD library and independent CRC32C/SHA calculation; verified host decrypt equality and standard CRC 123456789=0xe3069283. This host library is **not** selected for SamuelDB, not a P-SAFE candidate and this calculation is not an actual Rust implementation/acceptance test, provider authorization or confirmation of operational P1R1. Only structural header/frame/AAD output considered in P1R1-FRAME0. Future independently qualified safe provider must establish actual authenticated known-answer and official RFC8439 parity; prior P1R1 nonce/custody/uncertain writer rules unchanged. Actual safe complete provider not selected; no protected key or real source examined.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [protected_frame.contract.md](../../crates/samueldb-storage-native/src/protected_frame.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-storage-native/Cargo.toml.contract.md) · [checksum.contract.md](../../crates/samueldb-storage-native/src/checksum.contract.md) · [checksum.contract.md](../../crates/samueldb-encoding/src/checksum.contract.md) · [23-durable-file-envelope-draft.md](../design/23-durable-file-envelope-draft.md) · [20-format-and-wire-registries.md](20-format-and-wire-registries.md).

**REQ-164A4C3B3CE0548195F0-R197-01.** Doc168 MUST preserve existing P1R1 format/authority while distinguishing positive private structural metadata and independent fixture oracle from actual authenticated implementation/provider.

**TEST-164A4C3B3CE0548195F0-R197-01 (NotRun; verifies REQ-164A4C3B3CE0548195F0-R197-01).** PF-197-DOC: independently compare literal100-byte header,41-byte frame,76-byte AAD and 12-byte nonce; valid/recomputed CRC supplies only StructuralFramingVerified not actual authenticated payload. Actual P-SAFE provider and Rust known-answer NotRun.

**Design handoff disposition:** Scoped positive P1R1-FRAME0 structural design candidate; approval pending, actual provider/runtime NotRun.

**Remaining gate:** P1R1-FRAME0 positive private structural framing and AAD/nonce scope candidate pending exact owner approval. Actual Security-owned ChaCha20-Poly1305 provider full P-SAFE closure, authenticated payload/seal/write qualification, live key/randomness/freshness and full P1R1 activation remain held and NotRun; no positive authenticated result claimed..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
