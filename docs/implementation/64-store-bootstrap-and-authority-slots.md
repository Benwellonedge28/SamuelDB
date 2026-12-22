---
document_id: "SDB-DOC-EB996A99706323D19F8C"
title: "D1 bootstrap and A/B authority slots"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/64-store-bootstrap-and-authority-slots"
contract_level: 3
design_path: "docs/implementation/64-store-bootstrap-and-authority-slots.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EB996A99706323D19F8C-R159-01","REQ-EB996A99706323D19F8C-R160-01"]
test_ids: ["TEST-EB996A99706323D19F8C-R159-01","TEST-EB996A99706323D19F8C-R160-01"]
referenced_requirement_ids: []
prior_document_sha256: "fc8d2bf0ecd2f1ed68a252c6ed42b28b3b294f396f33bd2e4ad3bc248077faa6"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5a23a8c40ed99239138faa86d8e4754de0f3787b6611355661346c752d759366"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-EB996A99706323D19F8C-R159-01","test":"TEST-EB996A99706323D19F8C-R159-01","status":"NotRun"},{"requirement":"REQ-EB996A99706323D19F8C-R160-01","test":"TEST-EB996A99706323D19F8C-R160-01","status":"NotRun"}]
---

# D1 bootstrap and A/B authority slots

**Revision 051:** [Scoped design refinement](346-r051-wal-checkpoint-contract.md); applies only to the named first profiles.
 
**Scope:** qualified local, single writer, synthetic D1 media. Mutable runtime metadata must not redefine store identity. Use the [profile](63-g2-durable-format-profile.md) and [qualified open/recovery](57-restart-checkpoint-and-durability-evidence.md). Multi-byte integers are unsigned little-endian unless otherwise declared. IDs 16 octets, opaque; zero is never a real StoreID or WriterID; any nil sentinel is explicitly contextual. Check exact lengths, overflow, bounds and verified path/identity before allocation or opening members.
 
## Store metadata, exactly 68 bytes
| Offset | Field | D1 validation |
|---|---|---|
| 0–7 | ASCII SDBMETA1 | Dedicated magic; not an F1 file. |
| 8–9 / 10–11 | Major / minor, u16 | 1 / 0 only. |
| 12–15 | Required bootstrap flags, u32 | 0 for D1; unknown rejected. |
| 16–31 | StoreID | Nonzero, pinned throughout this directory. |
| 32–47 | Provisioned provider ID | Nonzero; identity from approved registry, not path or host name. |
| 48–55 | Required local capability mask, u64 | Bit 0 qualified file barrier, bit 1 qualified directory/metadata barrier, bit 2 qualified exclusive writer fence; D1 fixture requires all three = 7. No assumption provider honors them: qualify separately. |
| 56 | Mode, u8 | 1 = D1 synthetic/unprotected. Other modes reject. |
| 57–63 | Reserved = 0 | Any nonzero discards unsupported metadata. |
| 64–67 | CRC32C | Covers exactly bytes 0–63. |
 
Store.meta is immutable for this writable identity. A changed storage/profile meaning requires controlled migration to a freshly verified generation/store authority under the compatibility contract. Its name and directory are trusted bootstrap inputs; created files are not proof they were authorized. Before first Ready establish exclusive ownership, stable store identity and published verified genesis. If interrupted before known valid genesis, never open a partial new store as an existing ready store; require explicit authorized cleanup or restart in a new empty directory, not overwrite original partially created evidence.
 
## CURRENT.A / CURRENT.B descriptors, exactly 100 bytes
| Offset | Field | D1 validation |
|---|---|---|
| 0–7 | ASCII SDBCUR01 | Dedicated descriptor; not F1. |
| 8–9 / 10–11 | Major/minor, u16 | 1 / 0. |
| 12 | Slot number | 0 for CURRENT.A, 1 for CURRENT.B; equals generation modulo 2. |
| 13 / 14–15 | Flags u8 / reserved u16 | all zero. |
| 16–31 | StoreID | Exact match to Store.meta. |
| 32–39 | Manifest generation u64 | Genesis 0; monotonic successor without wrap. |
| 40–55 / 56–63 | Manifest writer ID / object ID u64 | Exact match to manifest envelope/authorized writer; resource identity, not a business clock. |
| 64–95 | Manifest payload digest | SHA-256 of exact manifest payload preimage under SDB1/manifest followed by 0x00; excludes file header/frame checksums; no truncated comparison. |
| 96–99 | CRC32C | Covers exactly bytes 0–95. |
 
Names are generated under the approved root: manifest name man-{generation}, nonpadded decimal; expected generation/store/writer/object and hashes cross-check descriptor + manifest. Authority descriptor does not move commit visibility by itself. At checkpoint order stage/sync referenced files → stage/sync manifest → write/sync temp slot → atomic rename in qualified directory → parent/metadata barrier → declare successor eligible and only then permit safe reclamation. Never overwrite both slots or mutate existing file in place as qualified replacement. Following a failure, distinguish an uncommitted/partial staging file from a durable authority descriptor pointing to missing or corrupted required contents. A valid newer descriptor with broken references is **not** permission to choose older and discard known durable history. Uncertain selected authority quarantines unless preserved chain and independently validated evidence prove correct frontier. Slots/checksums alone cannot detect arbitrary rollback, forgery or media that did not honor its stated durability; threat model is explicit synthetic local. Protected metadata authentication stays separately gated.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: literal candidate | Review context |
| Ownership | L1: D1 bootstrap and A/B authority slots | Review section |
| Does not own | L1: D1 bootstrap and A/B authority slots | Review section |
| Requirements | L5: literal candidate | Review context |
| Invariants | L5: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L35: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L5: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L5: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L5: literal candidate | Review context |
| Serialization | L5: literal candidate | Review context |
| Compatibility | L5: literal candidate | Review context |
| Observability | L5: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L35: literal candidate | Review context |
| Traceability | L5: literal candidate | Review context |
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


## Revision 159 — G2-D1/D1C durable candidate reconciliation

The blanket “Other modes reject” is the mode-1-only rule, not a contradiction that requires a new format. Mode 2 has only the separately negotiated candidate parser; byte 56 does not grant provider authority.

Controlling design references: [63-g2-durable-format-profile.md](63-g2-durable-format-profile.md) · [70-d1c-typed-embedded-profile.md](70-d1c-typed-embedded-profile.md).

**REQ-EB996A99706323D19F8C-R159-01.** A mode-1-only reader MUST reject mode 2 as Unsupported; a dual-profile reader MUST select the independently requested and verified matching profile; neither may retry the other decoder or flip mode in place.

**TEST-EB996A99706323D19F8C-R159-01 (NotRun; verifies REQ-EB996A99706323D19F8C-R159-01).** NotRun: present exact candidate mode-2 metadata to a mode-1-only reader and then to a mode-2-aware reader asked for mode 1. Both refuse with no writer opened; the matching profile can proceed only through separate provider/genesis checks.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

New distinct store only: candidate byte 56 = 3, reserved bytes 57–63 stay zero, unchanged capability mask 7, required bootstrap flags zero; CRC32C still covers bytes 0–63. Verified context remains separate from provider and writer qualification.

Controlling design references: [23-durable-file-envelope-draft.md](../design/23-durable-file-envelope-draft.md) · [63-g2-durable-format-profile.md](63-g2-durable-format-profile.md) · [66-manifest-and-checkpoint-payloads.md](66-manifest-and-checkpoint-payloads.md) · [70-d1c-typed-embedded-profile.md](70-d1c-typed-embedded-profile.md).

**REQ-EB996A99706323D19F8C-R160-01.** Mode 3 MUST be admitted only by independently selected fresh bootstrap and valid authority; edited legacy metadata cannot migrate old storage or confer continuity.

**TEST-EB996A99706323D19F8C-R160-01 (NotRun; verifies REQ-EB996A99706323D19F8C-R160-01).** NotRun: For the dedicated fresh mode-3 synthetic sample validate byte 56 and reserved zeroes; present a mode-2 directory with candidate-mode metadata and no allocation proof. Refuse authority even if metadata is structurally valid.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
