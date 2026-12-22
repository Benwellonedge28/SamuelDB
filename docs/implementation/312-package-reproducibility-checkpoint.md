---
document_id: "SDB-DOC-5129E163895279701F98"
title: "P100 · Independent package-rebuild checkpoint"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/312-package-reproducibility-checkpoint"
contract_level: 3
design_path: "docs/implementation/312-package-reproducibility-checkpoint.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P099","P100"]
prior_document_sha256: "393eee63018b08e0f7bddf13f2dd2b6c38efa921a433592001029cba49d2ac6c"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "88ffd53dddc1cf4f9171b3f28385bd0df2db374e81be7197a1b80d38c4e058fb"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# P100 · Independent package-rebuild checkpoint

**Revision 046 · structural checkpoint only.** This check applies to the cumulative candidate archive delivered with the audit. It does not waive the incomplete P099 depth audit or claim product or runtime release readiness.

## Reproduction profile

Use the exact frozen source identified in the [master trace](MASTER-DESIGN-TRACE.md), the retained prior ZIP, and the current Markdown directory. Check the source Git blob digest via SHA-1 over Git's blob header and raw bytes; check archive integrity using SHA-256 and ZIP CRC. Source bytes are inputs to verification, not archive additions. Keep paths relative, case-unique and regular; reject Rust source, binary files, unsafe archive paths, duplicate entries and broken local links. Ensure every prior archive member remains represented. Compare every Rust index path to the literal architecture tree and to the exact documented sibling; distinguish planned test sources from delivered Markdown.

## Independent rebuild and final acceptance

Enumerate Markdown entries in stable lexical order, normalize ZIP metadata to the existing 2026-12-16 UTC midnight profile, use stored mode 0100644 and DEFLATE level 9, and independently rebuild from both the staged directory and the extracted published ZIP. Require the same member bytes and deterministic archive bytes on the documented toolchain; if another compressor generates different valid bytes, compare an uncompressed member digest inventory and don't claim byte equivalence. Verify candidate cases and recheck migration references for revised profiles, recording missing cases as findings rather than interpreting a link as evidence.

Final gate remains open until substantive clause disposition is complete, migration and fixture coverage are independently adjudicated for every accepted profile, the source pin is reconfirmed, and no unresolved gap is reclassified solely to finish a count.

## Revision 046 checkpoint results

The frozen master matched its stored Git blob. Both ZIP creation paths produced the same archive bytes using Python 3.12.16 zipfile with zlib 1.4. There were 1,377 Markdown members with all 1,364 R045 paths preserved, 1,403 distinct clause records, and 670 exact Rust companion mappings. Of those, 669 refer to planned sources and one is the explicit historical C path, retained as a trace and not an instruction to create a Rust ABI. Manifest and CRC checks agreed with the architecture tree. These structural results are separate from P100 final closure.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L11: literal candidate | Review context |
| Resource safety | L13: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L9: Independent rebuild and final acceptance | Review section |
| Acceptance criteria | L9: Independent rebuild and final acceptance | Review section |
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
| Acceptance evidence | L10–15, Independent rebuild and final acceptance; L12: Enumerate Markdown entries in stable lexical order, normalize ZIP metadata to the existing 2026-12-16 UTC midnight profile, use stored mode 0100644 and DEFLATE level 9, and independently rebuild from both the staged directory and the extracted published ZIP. Require the same member bytes and deterministic archive bytes on the documented toolchain; if another compressor generates different valid bytes, compare an uncompressed member digest inventory and don't claim byte equivalence. Verify candid […] | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
