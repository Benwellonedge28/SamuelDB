---
document_id: "SDB-DOC-8ACB80B3D3DC8CB28BFE"
title: "P018: portable protected backup package"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 163
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/254-p018-portable-protected-backup"
contract_level: 3
design_path: "docs/implementation/254-p018-portable-protected-backup.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8ACB80B3D3DC8CB28BFE-R163-01"]
test_ids: ["TEST-8ACB80B3D3DC8CB28BFE-R163-01"]
referenced_requirement_ids: ["F19","F22","F64","P018"]
prior_document_sha256: "bcb74115148ace3db468c2f72c7d3dd41f8cdca374fa88e8adb8b590c9bbb041"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "80246ffb403936120b19bd142bda93d408590fef36c80f692d2d88c85ae9a2da"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-8ACB80B3D3DC8CB28BFE-R163-01","test":"TEST-8ACB80B3D3DC8CB28BFE-R163-01","status":"NotRun"}]
---

# P018: portable protected backup package

**Revision 052:** [Scoped design refinement](354-r052-protected-custody-evidence.md); applies only to the named first profiles.

**F19/F22/F64 candidate.** Backup freezes verified B1 protected cut, immutable manifest and exact retained outcome evidence. Portable descriptor binds archive ID, source incarnation/scope, cut and authenticated root, ordered object byte lengths/digests, required profiles, protected wrappers and proof-context versions. Archive has distinct authorized custody and independently pinned trust. No plaintext keys, embedded credentials or claims that a portable package can self-authorize. Initial package uses a closed verified checkpoint; profiles requiring protected WAL/replay ranges remain separate and must explicitly qualify complete sealed coverage.

Pin source before copying; verify members and new contextual archive wraps and publish root/receipt only after all required dependencies and durable barriers. Recipient negotiates qualified codec/custody, verifies manifest, member proof and decryptability with current authorization, then restores a confined read-only view. Source is not mutated or rerun. No live promotion in this profile; fresh writer/key domain plus independently fenced migration are separate requirements.

Fixtures: approved offline recipient; wrong scope, missing member, wrong wrapper, modified bytes, invalid authority and interrupted archive publication. Missing evidence never yields apparently restorable partial archive.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L5: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L7: literal candidate | Review context |
| Data model | L5: literal candidate | Review context |
| Interfaces | L1: P018: portable protected backup package | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L7: literal candidate | Review context |
| Concurrency | L7: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | L5: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L5: literal candidate | Review context |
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


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected archive design only. Protected portable backup MUST NOT use B1-ID1/H1-ID1 as a protected byte profile or writable relocation path; preserve the separate closed-checkpoint design and hold missing protected profile selection. No new algorithms, archive bytes, dependencies or D4 evidence.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](170-p1r1-authority-backup-and-restore.md) · [354-r052-protected-custody-evidence.md](354-r052-protected-custody-evidence.md).

**REQ-8ACB80B3D3DC8CB28BFE-R163-01.** Protected portable backup MUST NOT use B1-ID1/H1-ID1 as a protected byte profile or writable relocation path; preserve the separate closed-checkpoint design and hold missing protected profile selection.

**TEST-8ACB80B3D3DC8CB28BFE-R163-01 (NotRun; verifies REQ-8ACB80B3D3DC8CB28BFE-R163-01).** Offer a verified mode3 H1-ID1 archive with exact reserves and a historical cursor; protected importer refuses profile substitution and leaves the input unchanged.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
