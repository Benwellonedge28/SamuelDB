---
document_id: "SDB-DOC-306AB0314D0419755DF2"
title: "Schema discovery, quality and lineage"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/27-schema-quality-lineage"
contract_level: 1
design_path: "docs/design/27-schema-quality-lineage.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: ["TEST-306AB0314D0419755DF2-F727EBBDC1"]
referenced_requirement_ids: []
prior_document_sha256: "a1ae2e65daeb2197d2d8179a094d785bde7d51253a766fe16a28a3ebea5dc0d4"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a942e0b4011c1b40a69da70087d1db591496e4d413a8e012ed0d30d4b7ad4f79"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-306AB0314D0419755DF2-F727EBBDC1"]}}
---

# Schema discovery, quality and lineage
**Status: proposed.** Source and inference are observational. Catalog alone approves a schema; ingestion cannot silently replace it. Start with synthetic or explicitly authorized datasets.
 
## Discovery and import
Scan a caller-authorized bounded sample and return candidates with counts, missing fields, observed types, invalid/coerced values, precision candidates and sampling limits. An inferred change is a proposal with old/new fingerprint, reversible transform and explicit review. Never infer currency, integer-to-float conversion, consent, units or time zone from plausible values. Stage with unique import job, source digest, parser/config/version, target catalog epoch and per-record reference. Review a dry run: rows accepted, rejected, possible duplicates, required conversions and unavailable rollback steps. Malformed rows remain in scoped quarantine, not production tables.
 
Use an exact commit key/digest per import batch. Heuristic duplicate detection produces a review list; it does not delete or merge user data. Accepted rows are applied under a qualified transaction or staged with approved atomic publish. A failed job exposes verified frontier and allows resume with the same manifest. When acceptance follows a long staging run, check changed constraints or policies before publish.
 
## Lineage and retention
A lineage edge records input manifest, transform identity and version, output identity, scoped attribution, consent/source class and applicable effective window. Write any required row-level lineage with the authoritative mutation or report explicitly that optional lineage is absent. Enable field-level lineage only with separate budgets. Export must obey authorization independently of source access. Legal hold/retention applies to derived data and scoped rejection files; avoid producing a system-wide correlation identifier that leaks tenant relationships.
 
## Acceptance
Test inference on high-precision, sparse, polymorphic and missing-value data; ensure discovery never edits schema. Re-run a killed import without duplication, reject changed input under reused identity, verify count/digest and prove a user denied on an input cannot learn it via lineage summaries.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L7: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L5: literal candidate | Review context |
| Requirements | L5: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L5: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L1: Schema discovery, quality and lineage | Review section |
| Interfaces | L4: Discovery and import | Review section |
| Behaviour | L5: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L5: literal candidate | Review context |
| Integration | L5: literal candidate | Review context |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L5: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L5: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L7: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L5: literal candidate | Review context |
| Persistence | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Extensibility | L10: literal candidate | Review context |
| Configuration | L5: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance | Review section |
| Traceability | L5: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-306AB0314D0419755DF2-F727EBBDC1 | 12 | evidence_group |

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
| Acceptance evidence | L13–16, Acceptance; L14: Test inference on high-precision, sparse, polymorphic and missing-value data; ensure discovery never edits schema. Re-run a killed import without duplication, reject changed input under reused identity, verify count/digest and prove a user denied on an input cannot learn it via lineage summaries.; existing IDs TEST-306AB0314D0419755DF2-F727EBBDC1 | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
