---
document_id: "SDB-DOC-A0F8F3238D6CA74D208E"
title: "ADR 0016: Native SDL, peer interfaces, one typed query authority"
document_type: "architecture-decision"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/decisions/ADR-0016-native-sdl-and-shared-query-ir"
contract_level: 1
design_path: "docs/decisions/ADR-0016-native-sdl-and-shared-query-ir.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A0F8F3238D6CA74D208E-R166-01"]
test_ids: ["TEST-A0F8F3238D6CA74D208E-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "dd82068b5b11a501755a9d1f965e79aee4146d4fc6f6602121624fa61ff30402"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "39c86915bf3d568cbd91c9eaaac8ffd9cf7f6bb830b6a2bf3c541006c6cc885b"
coverage_review: {"role":"architecture-decision","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-A0F8F3238D6CA74D208E-R166-01","test":"TEST-A0F8F3238D6CA74D208E-R166-01","status":"NotRun"}]
---

# ADR 0016: Native SDL, peer interfaces, one typed query authority

**Status:** proposed in Revision 023. **Scope:** architecture only. **Source baseline:** [SamuelDB at 7f3fa817](https://github.com/Benwellonedge28/SamuelDB/commit/7f3fa81720bb4f64adade9c1f4fef7de55958b6e).

## Decision

Design SDL as the native interface; preserve independent SQL, typed Rust and future external adapters. Introduce a bounded neutral frontend vocabulary; one authoritative typed binder/UIR in query governs all frontends after dialect-specific validation. Keep shared policy, catalog, model, resource, exact value and transaction semantics under their existing owners. Adopt provisional versioned grammar in a staged local read profile, not a second engine.

## Alternatives and consequences

SQL-only would simplify early tooling but couple long-term native expression to compatibility dialects. Translating every interface through SDL source would lose semantics and introduce parser/privilege ambiguity. Splitting into many language engines would fragment schema, authorization and verification. The chosen architecture requires explicit mappings, independent conformance suites and real failure modes for unrepresentable operations, while letting the engine stay independent of frontend choice.

[Foundation](../implementation/105-sdl-foundation-and-workspace.md) · [UIR](../implementation/107-sdl-universal-ir-and-authority.md) · [Workspace overlay](../implementation/111-sdl-path-overlay.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L7: literal candidate | Review context |
| Ownership | L1: ADR 0016: Native SDL, peer interfaces, one typed query authority | Review section |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L11: literal candidate | Review context |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L13: literal candidate | Review context |
| Traceability | L11: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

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


## Revision 166 — Architecture and owner boundary reconciliation

Reconciliation only. Preserve existing identifiers, the MSDS schema, selected profiles, source boundaries, proven facts and graph. No design grade, artifact publication, format assignment or runtime qualification follows.

Controlling design references: [98-sql0-binding-and-exact-predicates.md](../implementation/98-sql0-binding-and-exact-predicates.md) · [106-sdl0-grammar-and-type-rules.md](../implementation/106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](../implementation/107-sdl-universal-ir-and-authority.md).

**REQ-A0F8F3238D6CA74D208E-R166-01.** An SDL0/SQL0 reader MUST negotiate explicit frontend edition and preserve inert source/provenance/slot identity, while authorization and selected runtime dispatch remain separate. Unknown edition MUST NOT try a peer language or activate native Rust runtime by mere syntax parity.

**TEST-A0F8F3238D6CA74D208E-R166-01 (NotRun; verifies REQ-A0F8F3238D6CA74D208E-R166-01).** NotRun: Send SQL0-compatible text under unsupported SDL edition; refuse without fallback, then parse valid SDL0 as inert while its executable cell remains disabled.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
