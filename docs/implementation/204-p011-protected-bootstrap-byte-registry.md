---
document_id: "SDB-DOC-70DE6B204EB016A5A7DE"
title: "P011: protected bootstrap byte registry"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 163
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/204-p011-protected-bootstrap-byte-registry"
contract_level: 3
design_path: "docs/implementation/204-p011-protected-bootstrap-byte-registry.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-70DE6B204EB016A5A7DE-R163-01","REQ-70DE6B204EB016A5A7DE-R163-02"]
test_ids: ["TEST-70DE6B204EB016A5A7DE-R163-01","TEST-70DE6B204EB016A5A7DE-R163-02"]
referenced_requirement_ids: ["P011"]
prior_document_sha256: "451483cb6b00b086feaa689186da5b1e1f1028957971619ae6205de3410529f4"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8f1b6f99e9f57982e837ee384823b1a43c6fde848969ba67ee0839a4cc517735"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-70DE6B204EB016A5A7DE-R163-01","test":"TEST-70DE6B204EB016A5A7DE-R163-01","status":"NotRun"},{"requirement":"REQ-70DE6B204EB016A5A7DE-R163-02","test":"TEST-70DE6B204EB016A5A7DE-R163-02","status":"NotRun"}]
---

# P011: protected bootstrap byte registry

**Candidate P1R1 refinement, not a deployed format.** Provisioning pins trusted root and scope outside the store; this file is not the source of trust. Use a separate bootstrap envelope from D1 Store.meta and the F1 protected object header. It may index a candidate A/B slot but never proves that a slot is current.

## Exact envelope

Header (16 bytes): ASCII SDBBOOT1 (8 bytes), major u16 LE=1, minor u16 LE=0, metadata length u32 LE. Require exactly length octets after header. Metadata records: field ID u16 LE, flags u16 LE, value length u32 LE, exact value. IDs strictly increasing, no zero or duplicate. Bit 0 denotes required; other bits must be zero. In 1.0 require these exact fields, each with bit 0 set; future unknown optional records are admitted only by a registered minor-compatible reader and are included unchanged in authentication.

| ID | Value |
|---|---|
| 1 | Registered ASCII protected profile token P1R1 (4 octets) |
| 2 | Exact nonzero StoreID (16 octets) |
| 3 | Monotonic trusted publication generation (u64 LE, 8 octets) |
| 4 | Slot A=0/B=1 (u8), generation modulo 2 |
| 5 | Exact manifest digest under the pinned P1R1 suite/registry (32 octets) |
| 6 | Exact nonzero proof-context ID from provisioned authority (16 octets) |

Total metadata is 125 octets and file size is 141 for the initial profile; calculate lengths in a checked bounded parser before allocation. Comparison uses the exact encoded envelope, not a reserialization, along with independently pinned issuer/root, scope and current trusted decision. Bind content in the existing protected authority proof using a qualified detached-context mechanism; do not embed a secret, mutable provider alias or dereference instructions supplied by the file. Verified root still supplies manifest custody linkage, vault policy and writer/epoch evidence. If the qualified provider cannot authenticate this exact context or prove current authority, return Unsupported or AuthorityUnavailable; older readable slots cannot rescue live open.

Migration requires an approved previous reader and authorized staged republish via current authority. Do not modify an active slot in place or mark a new generation current locally before trusted decision. Refuse duplicates, truncated lengths, reserved flags/noncanonical ordering, unknown required field, wrong store/slot and one-byte digest change under unchanged proof. Identical semantic field values encoded differently are not the same authenticated envelope.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L18: literal candidate | Review context |
| Does not own | L3: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L3: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L18: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L18: literal candidate | Review context |
| Scalability | L18: literal candidate | Review context |
| Determinism | L20: literal candidate | Review context |
| Resource safety | L18: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L18: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L3: literal candidate | Review context |
| Compatibility | L18: literal candidate | Review context |
| Observability | L18: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected bootstrap verifies its own scope; it does not choose mode3 or certify allocation continuity. Neither a bootstrap descriptor nor a D1C-ID1 authority result is sufficient to authorize protected operation on the other profile. No field or flag assignment.

Independent structural bootstrap fixture, not an authenticated envelope. Existing P011 1.0 only: StoreID=0102030405060708090a0b0c0d0e0f10, G=2, slot0, manifest digest 32 repeated 0x11, proof-context 16 repeated 0x22. Exact 141 bytes (metadata 125):

```text
534442424f4f5431010000007d00000001000100040000005031523102000100100000000102030405060708090a0b0c0d0e0f100300010008000000020000000000000004000100010000000005000100200000001111111111111111111111111111111111111111111111111111111111111111060001001000000022222222222222222222222222222222
```
Structural SHA-256 6266b0828478fdc73366bdd1fd345f1af226af5cdc1a1a7ea19d2f46d1f790ec. The six record offsets (header then value) are 16,28,52,68,77,117; end=141. No proof/tag is provided; syntax alone cannot grant authority. Alter slot at byte 76 to 1 (parity mismatch), field flags at byte 18 to 0, or byte 140 removal; reject each. Any exact envelope with all syntax valid remains unqualified until detached authenticated matching current proof is independently checked.

Controlling design references: [64-store-bootstrap-and-authority-slots.md](64-store-bootstrap-and-authority-slots.md) · [168-p1r1-protected-object-format.md](168-p1r1-protected-object-format.md) · [214-p012-protected-wal-frontier.md](214-p012-protected-wal-frontier.md) · [354-r052-protected-custody-evidence.md](354-r052-protected-custody-evidence.md).

**REQ-70DE6B204EB016A5A7DE-R163-01.** Admission MUST require the explicitly selected registered profile; if separate contexts do not agree in exact expected scope, stop before further provider work; if no combined profile is registered, refuse even if all independent probes succeeded.

**TEST-70DE6B204EB016A5A7DE-R163-01 (NotRun; verifies REQ-70DE6B204EB016A5A7DE-R163-01).** NotRun: Supply two separately structurally acceptable bootstrap and ID1 descriptors and a runner asking to combine them. Unsupported without writer/restore activation; one changed expected store may not fall back to whatever profile survives.

**REQ-70DE6B204EB016A5A7DE-R163-02.** The P011 structural parser MUST consume exactly the 141-byte fixture under the initial envelope registry, without treating valid syntax or its structural SHA as proof.

**TEST-70DE6B204EB016A5A7DE-R163-02 (NotRun; verifies REQ-70DE6B204EB016A5A7DE-R163-02).** NotRun: parse fixture, compare six offsets and exact values, reject parity/required-flag/truncation variants, then independently assert structurally valid original without fresh external proof cannot open the protected store.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
