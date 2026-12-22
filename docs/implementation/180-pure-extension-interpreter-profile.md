---
document_id: "SDB-DOC-4DD5DC495CB1DBC5EFCE"
title: "PEX1: optional pure extension interpreter"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/180-pure-extension-interpreter-profile"
contract_level: 3
design_path: "docs/implementation/180-pure-extension-interpreter-profile.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F53","F63","F83"]
prior_document_sha256: "bb553a3e5538ee2ec72e6bdea852b85a7387d034264f77e4bb5b900ee903ca8f"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "22ae1a1e9e245af2623cfcebd3d4d53b2d4d199bdad122fac404707d3dbca760"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# PEX1: optional pure extension interpreter

**Revision 041:** [Bounded refinement](207-p052-bounded-sdl-pure-procedures.md) adds exact behavior for the applicable profile; provider qualification is independent.

**Design only.** Refines F53; F63 portable functions and F83 SDL do not confer execution authority. Initial provider is a capability-free Safe Rust typed interpreter; no Wasm, native plugins, JIT, FFI, imported callbacks or linked foreign implementation. Require Safe Rust-only dependency closure. Inputs are explicitly projected authorized typed values and immutable constants, never data handles.

A typed program contains manifest profile and codec version, one named entry, ordered argument and result descriptors, a finite indexed expression graph, declared region bounds and explicit numeric context IDs. Canonical nodes use tagged literals, argument reference, field selection, exact integer/rational operations, explicit decimal rescaling, typed comparison, conditional and bounded ordered sequence reduction. Each argument and stored field uses registered type semantics. No implicit casts, pointer references, mutation, arbitrary operators, imported code or eval. Require all expression references to point to lower-indexed nodes; fold body has a separately bounded graph with two typed inputs (accumulator and element) and cannot invoke folds or call itself. Program identity hashes exact canonical admitted bytes, not in-memory graph order or submission filename.

Validation checks node IDs, earlier references, graph uniqueness/canonical encoding, exact parameter/output signatures, qualified type and context IDs, declared iterable bound, result bounds and conservative resources before entry. Reject ill-typed untaken branches at registration. Evaluate only reachable nodes and the chosen conditional branch; pure failures in untaken branches are not observed. Field access cannot discover undeclared keys or request more columns. Inputs and constants are the total universe: no database, file, credential, network, clock, random, dynamic dispatch, transaction or policy API. A validator produces a typed decision value; a transform produces only a typed value. Neither decision nor value overrides security or makes a durable change. Any authorized follow-on write uses the normal coordinator and authorized caller.

Use explicit typed error for zero denominator, invalid operand and unsupported context. No partial output, native fallback or credential allocation on failure. A materialized result refers to the exact program version and operations approved by the caller; future versions may not reinterpret committed records.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: literal candidate | Review context |
| Does not own | L5: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L5: literal candidate | Review context |
| Dependencies | L5: literal candidate | Review context |
| Data model | L5: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L9: literal candidate | Review context |
| Integration | L9: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L7: literal candidate | Review context |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L11: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L7: literal candidate | Review context |
| Compatibility | L7: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
