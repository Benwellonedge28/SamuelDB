---
document_id: "SDB-DOC-FAFC6E97D8C79A7285BF"
title: "Developer ecosystem profiles and deterministic documentation generation"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/46-developer-contracts-and-doc-generation"
contract_level: 3
design_path: "docs/implementation/46-developer-contracts-and-doc-generation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F25","F54","F55","F60","F81"]
prior_document_sha256: "3747981a0bf6d18c016b56ec78dc17f0b6a7b8e5c912db7880ed08ce4219813e"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6172bd0f6cc03d4643b79ecf7d713e1f5d506fd621a9c0212e6d9b67a11007f5"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Developer ecosystem profiles and deterministic documentation generation

**Revision 048:** [Scoped design refinement](325-r048-operator-portability-contract.md); this takes precedence for its named first profiles only.

> **Revision 009 — [Safe Rust only](52-safe-rust-and-contract-governance.md).** Generate C-readable wire protocol docs and typed examples, not linkable ABI, native callbacks or generated FFI. Test process-boundary compatibility.

**F81; G6 after F25/F54/F55/F60.** Existing Rust/C/Python/JS/TS/Java/Go and admin designs are retained and mapped here. This fills generator and frontend delivery obligations, not a second query engine.
 
| Public surface | First deliverable and exactness requirement |
|---|---|
| Rust SDK | Typed embedded/client APIs, scoped transaction handles, exact int/decimal/rational, checked resources and lost ACK lookup. |
| C-compatible wire | Stable W1/REST schema, scoped session and receipt IDs, typed errors and lossless tagged values across a process boundary; no native ABI. |
| Python | Exact int/decimal/fraction representations and cancellation; no float roundtrip for money or arbitrary numerics. |
| JavaScript and TypeScript | Declared typed API and generated type map, tagged values or BigInt, stable cursor and explicit unknown results; no coercion to unsafe JS number. |
| Java and Go | Typed exact decimal/rational or structured equivalent, scoped errors, stream cancellation and close lifecycle. |
| SQL, document, graph, vector and tensor frontends | Common typed IR; publish grammar/operators, constraints, snapshot/precision and unsupported features for each, no silent transformation. |
| REST/stream, CLI, migration and admin | Versioned schemas, credit/cancel, exact serialization, dry-run/plan, read-first privilege and verified durable results. |
| Extension SDK and Studio tools | Manifest compatibility and sandbox contract, schema query preview, explain redaction and qualified effect activation. |
 
Documentation generator inputs: versioned public API/IDL/schema and release-capability manifests, ownership and compatibility tables, approved examples and synthetic fixtures. Walk deterministically sorted stable IDs, emit versioned static API/type/error/capability and CLI reference, query grammar/compatibility, migration notes and examples linked to fixtures. No sample capture from production endpoints; tools redact secrets and only include public types and approved examples. A breaking schema generates explicit migration alert and compatibility evidence, not silently rewritten previous docs. Separate author note from generated reference; reproducible output has source and release digest and fails on broken links, stale generated outputs, duplicate IDs, absent owner or feature claim without acceptance pointer. Doc tooling is optional outside engine core.
 
**C-81:** generate reference twice with identical manifests and compare bytes. Fail fixture for large numeric SDK round-trip, missing TypeScript definition, old/new wire epoch or a claimed feature absent in capability evidence. Documentation cannot qualify an unsupported driver.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L20: literal candidate | Review context |
| Does not own | L22: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L5: literal candidate | Review context |
| Interfaces | L20: literal candidate | Review context |
| Behaviour | L20: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L20: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L5: literal candidate | Review context |
| Errors | L20: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L5: literal candidate | Review context |
| Compatibility | L5: literal candidate | Review context |
| Observability | L20: literal candidate | Review context |
| Testing | L5: literal candidate | Review context |
| Acceptance criteria | L20: literal candidate | Review context |
| Traceability | L20: literal candidate | Review context |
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
