---
document_id: "SDB-DOC-5D18B8E042507416C996"
title: "Typed provider evidence, validated pages and directional compatibility"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/351-r052-native-physical-evidence"
contract_level: 3
design_path: "docs/implementation/351-r052-native-physical-evidence.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F03","F08","F09","F11","F48","F56"]
prior_document_sha256: "aeb2b3fba12e828f24ae5783b87e7ff58166ed5a6351e28e38da7cc1477bd057"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "392ad4a2377f8ce027f0f2aa4908d3f36bb1014be6df8f7b118847a48931dd7e"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Typed provider evidence, validated pages and directional compatibility

**Revision 052 candidate · F03/F08/F09/F11/F48/F56.** Refines [provider contracts](14-storage-provider-qualification.md), [wire and format registry](20-format-and-wire-registries.md), [provider fencing](89-d1c-safe-provider-and-fencing.md) and [persisted integrity](337-r050-persisted-integrity-contract.md).

## Providers report physical evidence, not transaction decisions

A read pins store incarnation, provider generation, exact verified root identity and grant. Complete returns full bytes with rooted object identity; unsupported, unavailable, and integrity failures remain separate. A 7/8-byte read is never successful/truncated, nor replaced by a newer object's bytes. Stage, SyncProof and PublicationEvidence are distinct evidence classes, bound to same immutable object/hash, physical member and fence. Volatile providers expose only volatile classes. The transaction authority alone converts qualified physical evidence to a terminal result after checking governing semantics. Fixture identical in-memory bytes cannot satisfy required SyncProof; an authorized retained read handle can read old bytes under old pin only when root and grant are live.

## Validate path transitions for later COW tree profile

This is a later native B-tree profile, not a new D1C format. Begin each descent at a verified pinned root. Propagate the parent half-open typed key interval and expected child locator, digest and level. Validate exact child identity/digest, one-level decrement, strict separators and context-consistent bounds before iteration. Follow verified parent paths for continuation under same pin; do not trust an unresolved sibling location. Older immutable child generation is valid only where exact digest and locator bind it as current ancestry. A malformed required page fails the result rather than yielding an empty range. Fixture root split at m, checksum-valid left page contains m or links cycle: refuse complete scan without stale-root fallback.

## Read-only compatibility cannot qualify writes

Four independent directions each bind actual immutable bytes/root, producer/reader versions and required flags: old reader/new core-only bytes; old reader/new unknown required feature; new reader/pinned old format; and write-open after read-only qualification. Compare admitted exact values and original scoped outcomes only where qualified; on refusal record equal pre/post directory and zero mutating calls. A matching major with unknown required feature denies before repair. A newer reader with read-only access to old bytes refuses write-open with no new WAL or bootstrap changes.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L7: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L11: literal candidate | Review context |
| Interfaces | L5: Providers report physical evidence, not transaction decisions | Review section |
| Behaviour | L11: literal candidate | Review context |
| Integration | L15: literal candidate | Review context |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L11: literal candidate | Review context |
| Compatibility | L1: Typed provider evidence, validated pages and directional compatibility | Review section |
| Observability | L1: Typed provider evidence, validated pages and directional compatibility | Review section |
| Testing | L1: Typed provider evidence, validated pages and directional compatibility | Review section |
| Acceptance criteria | L1: Typed provider evidence, validated pages and directional compatibility | Review section |
| Traceability | L7: literal candidate | Review context |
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
