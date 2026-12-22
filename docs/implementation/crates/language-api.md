---
document_id: "SDB-DOC-8284BDB8EB8A1AC96B96"
title: "Implementation contract: samueldb-language-api"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-assessed"
component: "language-api"
contract_level: 2
design_path: "docs/implementation/crates/language-api.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-8284BDB8EB8A1AC96B96-R153-01","REQ-8284BDB8EB8A1AC96B96-R153-02"]
test_ids: ["TEST-8284BDB8EB8A1AC96B96-R153-01","TEST-8284BDB8EB8A1AC96B96-R153-02"]
referenced_requirement_ids: []
prior_document_sha256: "a4cdc45587a716bb05b2b84acc3c83b6e5909a4155efe75bebda363c4a660cfc"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1ac32fcc75bc1e2bd99bc52b0422b61f536a8bf94517c5c96fee081568c3223f"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-8284BDB8EB8A1AC96B96-R153-01","test":"TEST-8284BDB8EB8A1AC96B96-R153-01","status":"NotRun"},{"requirement":"REQ-8284BDB8EB8A1AC96B96-R153-02","test":"TEST-8284BDB8EB8A1AC96B96-R153-02","status":"NotRun"}]
---

# Implementation contract: samueldb-language-api

**Proposed path:** `crates/languages/samueldb-language-api/`. **Status:** design only. Gate G1 after neutral port contract and independent profile tests. It is allowed to be a dependency of query and frontends; it cannot import either.

**Allowed direct internal dependencies:** [error](error.md).

Represent explicitly named frontend version request, safe bounded diagnostics, spans and unbound surface operation shape. The frontend port accepts externally scoped budget input; untrusted syntax cannot forge a grant, authority identity or a bound query. Prefer neutral typed request shape over serializing a Rust AST as a public compatibility protocol. No representation ID enables durable writer authority, elevated privileges, implicit adapter fallback, or dynamic execution. Errors include UnsupportedLanguage, UnsupportedEdition, InvalidShape and explicit syntax/resource refusal. Runtime claims and authorization stay with the query/host owner. Path-by-path evidence is in [the overlay](../111-sdl-path-overlay.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L3: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L3: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L3: literal candidate | Review context |
| Data model | L7: literal candidate | Review context |
| Interfaces | L1: Implementation contract: samueldb-language-api | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L7: literal candidate | Review context |
| Scalability | L7: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L7: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L5: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L7: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L3: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Interoperability | L7: literal candidate | Review context |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L7: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L5: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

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


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Neutral frontend request and diagnostic boundary; binder consumes the inert result, not an authorization token.

Controlling and related design paths: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [error.md](error.md) · [111-sdl-path-overlay.md](../111-sdl-path-overlay.md).

### Normative behaviour and paired acceptance

**REQ-8284BDB8EB8A1AC96B96-R153-01.** MUST export only unbound request and diagnostic roles; no frontend may obtain an executable bound plan from this façade

**TEST-8284BDB8EB8A1AC96B96-R153-01 (NotRun; verifies REQ-8284BDB8EB8A1AC96B96-R153-01).** NotRun: inspect public export inventory with a synthetic attempt to import an executable plan or storage handle and assert unavailable

**REQ-8284BDB8EB8A1AC96B96-R153-02.** MUST preserve explicit selected frontend edition and semantic profile through the port, rejecting unsupported required variants without fallback

**TEST-8284BDB8EB8A1AC96B96-R153-02 (NotRun; verifies REQ-8284BDB8EB8A1AC96B96-R153-02).** NotRun: offer a graph pattern to a negotiated relational frontend and verify typed refusal with no replacement query

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
