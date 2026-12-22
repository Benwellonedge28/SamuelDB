---
document_id: "SDB-DOC-B02FD7F22DE3548FE988"
title: "Concrete physical and wire registries"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/20-format-and-wire-registries"
contract_level: 3
design_path: "docs/implementation/20-format-and-wire-registries.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-B02FD7F22DE3548FE988-EC8D5A788D"]
referenced_requirement_ids: []
prior_document_sha256: "d586429a656f04484f6102522a0791f75f00499ec81ff9fcc3ebf8d7ea6b67fd"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a358f657c928eff09758a089503f57f156b3ac729e438ac9b3b5d6bdefe1cd64"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-B02FD7F22DE3548FE988-EC8D5A788D"]}}
---

# Concrete physical and wire registries

**Revision 052:** [Scoped design refinement](351-r052-native-physical-evidence.md); applies only to the named first profiles.

**Revision 050:** [Scoped design refinement](337-r050-persisted-integrity-contract.md); this takes precedence for its named first profiles only.

**Revision 041:** [Bounded refinement](204-p011-protected-bootstrap-byte-registry.md) adds exact behavior for the applicable profile; provider qualification is independent.

**Revision 039:** [Candidate profile supplement](184-w1-capability-negotiation.md) narrows the initial gate without silently enabling previously unsupported capabilities.

**Revision 037 controlling protected format:** [P1R1](168-p1r1-protected-object-format.md) uses required bits 0 and 8, immutable key-slot identity, and off-object contextual wrapping. The inline-wrapped bit-0-only P1 text below is a superseded historical sketch, not a supported format. [Rotation](169-p1r1-key-registry-and-rotation.md) and [authority/restore](170-p1r1-authority-backup-and-restore.md) control current lifecycle and publication.

**Revision 013 D1C:** candidate bootstrap byte 56 value 2 assigns a versioned synthetic semantic profile as defined in [D1C](70-d1c-typed-embedded-profile.md). It is not enabled by mode 1 and does not affect W1.

**Revision 012 D1:** the [profile](63-g2-durable-format-profile.md) extends the provisional registry for the synthetic fixture profile: WAL bit 1 for abort evidence; manifest/outcome bit 2 for outcome checkpoints; no P1 fallback. Existing W1 wire registry is unchanged.

**Owners:** encoding/WAL/security/protocol. This sheet supplements 03, 04, 09 and 10, and closes byte-stream ambiguities for the first implementation profiles. Persist these proposed IDs in test goldens; they are not already shipping versions.

## File mode and record details
F1 file version 1.0: required bit 0 denotes P1 encrypted payload. The proposed WAL-only AbortEvidenceV1 required bit 1 and associated frame are allocated in the [Revision 011 terminal-outcome registry](56-terminal-outcome-and-wal-decision-format.md) for the candidate test profile; readers without that support and all unknown required bits reject. This is not a shipped format assignment. Optional bits initially none; reject unknown frame flags. In P1 header extension immediately after byte 63: u16 suite (1 = ChaCha20-Poly1305), 16-byte opaque key reference, u32 wrapped-key byte count, wrapped key bytes. No free-form remaining header padding. Store.meta/CURRENT trusted bootstrap must also be authenticated under protected profile: provider installs trusted scope descriptor with authorized key/signer; hash binds scope, store, generation and manifest digest; resolve only through trusted credential. First no-encryption development store may use CRC/SHA verification but advertises no confidentiality or adversarial integrity. Refuse protected store with missing key extension/trust proof.
 
Each encrypted frame has 16-byte prefix and stored payload = ciphertext + fixed 16-byte tag; prefix payload length includes tag. Compute AAD as ASCII SDB-F1-P1 then a zero octet, SHA-256(header bytes as stored), 16-byte scope ID, and exact frame prefix. Nonce ordinal encoding is as in 09. CRC32C is calculated over prefix plus stored payload; CRC uses Castagnoli reflected polynomial 0x82F63B78, init and xorout 0xffffffff, canonical "123456789" check 0xe3069283; use a reviewed implementation and independent vector. In unencrypted mode frame payload length is exact logical byte count. Compare stored and decoded lengths against reserved grant. File kind magic determines permitted record types. Domain-specific hash purposes are manifest, WAL-batch, segment, chunk and request; each domain uses exactly ASCII "SDB1/" plus its lowercase purpose and a zero separator, then the canonical bytes. Never truncate a digest in equality decisions; optional human displays can abbreviate only visually.
 
Manifest descriptor digest uses exact Manifest payload in 03. Stored-object digest uses exact file bytes under "segment" or "chunk" purpose when relevant. For canonical WAL batches prefix the batch with the exact SHA-256 digest of the F1 WAL header bytes as stored, then the ordered sequence of [kind u16 little-endian, ordinal u64 little-endian, logical payload length u32 little-endian, plaintext logical payload] for Begin, Mutation and Intent. A transaction batch stays within one WAL file: rotate before appending a batch that does not fit; refuse an oversized transaction with ResourceExhausted unless a later qualified multi-segment format is enabled; then Commit refers to this digest and its own durable decision at that ordinal. The WAL frame's standalone CRC covers stored bytes as usual. For error-free adjacent ordinals, full F1 frame byte length is 16 + payload length + 4, with checked addition. Reject mixed encrypted and plaintext frames in the same P1 file. Genesis [checkpoint position zero, no sealed predecessor, active start ordinal zero] uses all-zero hash only where explicitly marked sentinel; digest of an empty domain is not all zeros.
 
## W1 map field registry
- Hello: required version_min, version_max, max_frame, features_required, features_optional; optional client_name (bounded and never authorization). Chosen: version, max_frame, features, session_id, profile_epoch. Authentication transfers only approved credential/proof for the negotiated identity method, nullable only for explicit authenticated embedded port not public network.
- Request: operation, arguments, tenant/resource references, deadline_budget_ms, requested_profile; op_key, retry_window and request_digest required for replayable mutations. Request digest uses a normalized CV1 map of operation, tenant, typed arguments, schema and policy-bound effect scope; exclude live request ID, trace ID and deadline. Assert inbound typed normalization before trusting digest.
- Result: outcome_kind, snapshot_or_commit_pos, typed value or receipt. Error: class, safe_detail, advice, optional scoped correlation, optional Resolve token. StreamOpen: typed output/schema descriptor and profile; Data: ordinal, batch, bookended transaction mark if feed; Credit: byte and batch count; StreamEnd: outcome and authorized frontier. Cursor opaque authoritatively backed by server or signed by approved scope; no embedded credentials.
- Reserved flag bits equal zero; unknown critical options fail. CV1 map order applies on all schemas. Numeric IDs/positions use tag 03 with nonnegative bounded range in outer logical schema. Callers cannot choose display transformations in the physical store. For compatibility, a minor revision may add explicitly optional fields; old readers reject when requirements cannot be met. Export gets distinct envelope kind and semantic profile version.
 
## Acceptance boundaries
Add fixed-length endian vectors, AEAD AAD mutation rejection, ordinal reset only under fresh file-key, tool-independent CRC reference, golden manifest zero sentinels, frame len too short and compression/extra payload refused with safely classified error. Validate incompatible client/server pairs and wire+SDK byte-level round trip before freezing versions.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L20: literal candidate | Review context |
| Ownership | L24: literal candidate | Review context |
| Does not own | L22: literal candidate | Review context |
| Requirements | L20: literal candidate | Review context |
| Invariants | L22: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L20: literal candidate | Review context |
| Interfaces | L22: literal candidate | Review context |
| Behaviour | L20: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L27: literal candidate | Review context |
| Determinism | L22: literal candidate | Review context |
| Resource safety | L28: literal candidate | Review context |
| Security | L17: literal candidate | Review context |
| Errors | L20: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L1: Concrete physical and wire registries | Review section |
| Compatibility | L20: literal candidate | Review context |
| Observability | L28: literal candidate | Review context |
| Testing | L32: Acceptance boundaries | Review section |
| Acceptance criteria | L32: Acceptance boundaries | Review section |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-B02FD7F22DE3548FE988-EC8D5A788D | 32 | evidence_group |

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
| Acceptance evidence | L33–36, Acceptance boundaries; L34: Add fixed-length endian vectors, AEAD AAD mutation rejection, ordinal reset only under fresh file-key, tool-independent CRC reference, golden manifest zero sentinels, frame len too short and compression/extra payload refused with safely classified error. Validate incompatible client/server pairs and wire+SDK byte-level round trip before freezing versions.; existing IDs TEST-B02FD7F22DE3548FE988-EC8D5A788D | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
