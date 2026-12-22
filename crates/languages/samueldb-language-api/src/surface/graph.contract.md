---
document_id: "SDB-DOC-A335D066A0B8E32EAF3E"
title: "Contract: crates/languages/samueldb-language-api/src/surface/graph.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-language-api/src/surface/graph.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/surface/graph.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/surface/graph.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A335D066A0B8E32EAF3E-R153-01","REQ-A335D066A0B8E32EAF3E-R153-02"]
test_ids: ["TEST-A335D066A0B8E32EAF3E-8280448FF8","TEST-A335D066A0B8E32EAF3E-3A3E996287","TEST-A335D066A0B8E32EAF3E-R153-01","TEST-A335D066A0B8E32EAF3E-R153-02"]
referenced_requirement_ids: []
prior_document_sha256: "503c39d7e3f5c0c0cb1e51693095cf507b7d1778a11b54e0535752cb428ed904"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8585a15b6195ee3cfa14c448a6cfc52de2c4b2d01351d31ec5ed44fd7a51d04e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-A335D066A0B8E32EAF3E-3A3E996287"],"verification":["TEST-A335D066A0B8E32EAF3E-3A3E996287"]}}
paired_requirement_tests: [{"requirement":"REQ-A335D066A0B8E32EAF3E-R153-01","test":"TEST-A335D066A0B8E32EAF3E-R153-01","status":"NotRun"},{"requirement":"REQ-A335D066A0B8E32EAF3E-R153-02","test":"TEST-A335D066A0B8E32EAF3E-R153-02","status":"NotRun"}]
---

# Contract: crates/languages/samueldb-language-api/src/surface/graph.rs

**Proposed Safe Rust source; not implemented.** Owner: language-api. [SDL-G1 profile](../../../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Carry versioned unbound directed pattern, named node/edge roles and property references. No authority or provider handle in its request tree.

## Required acceptance
Reject malformed roles, unsupported orientation, raw scope injection and unsupported path length.

## Exact recursive graph reachability (R074)

Tell apart explicit within-depth semantics from a resource cap on requested closure. No successful complete closure marker based on cap alone. Bind depth and comparator to profile/result; missing coverage or revocation returns no ordinary complete result.

## Typed frontend request boundaries (R081)

Carry left node, edge and right node in declared order with role-specific field references. Apply lexical identity rules to detect alias collisions at request construction, without resolving graph authorities. A legal self-loop produces one edge match downstream; two equal visible projections from parallel edges cannot be deduplicated by the adapter.

## Implementation handoff R088

[Build order and qualification evidence](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input RegisteredGraphSyntax, mandatory alias/edge roles and qualified profile tag; output inert directed graph request. Bind syntax roles without resolving protected graph entities, reject role collisions and unsupported extra patterns, and retain exact projection order. Fixture: a legal directed single edge keeps distinct aliases; an OPTIONAL variant cannot be lowered to mandatory MATCH by hiding a flag.

## Paired interface R090 · C01

[Integration rule C01](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c01) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/parser/graph.contract.md).

C01 consumer of SDL parser/graph. Receive one fully parsed directed pattern with exact role order, verify shape/profile and preserve alias-qualified property references for binder. Do not expand direction, resolve protected graph names or acquire graph ports. Fixture: edge role remains distinct when endpoint kinds are equal; injected direction flip or repeated role refuses before binding.

## Implementation acceptance R097-LANGUAGE-04

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

With SDL-G1 selected, submit IN GRAPH links MATCH (a:Person)-[e:KNOWS]->(b:Person) RETURN b.name, a.name and assert the inert witness identifies directed a/e/b, kinds and projection order b then a. Repeat with the right alias a: assert duplicate alias refusal, no witness and no graph provider access.

## End-to-end schedule R102-L02-1

[Implementation schedule L02](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l02) · [Step 2](../../../../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#end-to-end-schedule-r102-l02-2) · [Step 3](../../../../../crates/languages/samueldb-language-api/src/surface/mod.contract.md#end-to-end-schedule-r102-l02-3). Documentary acceptance only; not executed.

L02 · Step 1 of 3. Stage the qualified SDL-G1 syntax IN GRAPH links MATCH (a:Person)-[e:KNOWS]->(b:Person) RETURN e.weight, b.name. Record the ordered source, edge and target roles and the two qualified projection roles before binding. In a separate injected shape with right alias a, assert conflict refusal, no inert graph handoff and zero graph provider access.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Use the hand-enumerated role tuple source a, edge e, target b and the ordered projection pair e.weight then b.name as the independent comparator. The graph surface owner must attach the admitted inert witness and an alias-collision refusal with provider and binder counters. A witness or downstream invocation after replacing b with a blocks approval, even when both node kinds are Person.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Require the graph parser to deliver one complete registered SDL-G1 pattern with alias-qualified references and source/edge/target roles before creating the graph surface. Give the shared binder the exact directed role order and projection roles, not a graph handle or expanded path. Missing edition proof, repeated roles or direction mismatch stops handoff before graph disclosure or provider access.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

An SDL-G1 pattern with distinct source, edge and target aliases forwards ordered roles; alias collision or wrong edition refuses before graph lookup. A valid bound traversal can return no matches only after authoritative scoped execution, never as a substitute for refusal. Drop rejected shape state without provider access; retry with a corrected, fully parsed pattern and current binder scope.

## Master clause reconciliation R117 M15-006

[Pinned master clause M15-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L796-L796) · [Reconciliation register](../../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-006). Reviewed-partial; design only, runtime NotRun.

For the graph-query interface, the current SDL-G1 surface must carry one exact source/edge/target pattern with explicit alias and direction. The binder, not syntax, qualifies graph identity, member properties and rights; a second edge pattern is not a second implicit traversal or proof that recursive graph execution is enabled.

## Release qualification relevance R122

[Named release boundaries](../../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

SDL-G1 opt-in single-edge property graph reads require their own qualified graph-capable provider, directed alias-role witness and authorized property qualification. G1-V is not SDL-G1 despite similar naming and cannot imply graph access. Duplicate roles, guessed graph lookup or unknown provider proof blocks the route; leave SDL-G1 disabled without substituting document or relation traversal.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Preserve alias-qualified source, edge, target and projection roles using neutral syntactic references; the façade cannot import the graph model or provider to expand traversal. Query binding owns graph identity, policy and rights after frontend proof. Without registered role/edition evidence or independent provider qualification, refuse the graph route instead of guessing direction or scanning.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Under separately qualified SDL-G1 bind IN GRAPH links MATCH (a:Person)-[e:KNOWS]->(b:Person) RETURN e.weight, b.name to an inert directed pattern; control collision a/e/a is rejected before graph lookup even with endpoint kinds equal. Retain the ordered role tuple and projection witnesses, with independently instrumented binder/provider counters distinct from syntactic acceptance.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L73: Dependency and authority boundary R127 | Review section |
| Requirements | L47: literal candidate | Review context |
| Invariants | L59: literal candidate | Review context |
| Dependencies | L49: Build prerequisites and handoff R108 | Review section |
| Data model | L17: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/surface/graph.rs | Review section |
| Behaviour | L9: literal candidate | Review context |
| Integration | L19: Implementation handoff R088 | Review section |
| Concurrency | L17: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L13: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L55: Failure decisions R113 | Review section |
| Recovery | L55: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L67: Release qualification relevance R122 | Review section |
| Observability | L43: Implementation sign-off evidence R104 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-A335D066A0B8E32EAF3E-8280448FF8 | 43 | evidence_group |
| TEST-A335D066A0B8E32EAF3E-3A3E996287 | 79 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L20–25, Implementation handoff R088; L24: Input RegisteredGraphSyntax, mandatory alias/edge roles and qualified profile tag; output inert directed graph request. Bind syntax roles without resolving protected graph entities, reject role collisions and unsupported extra patterns, and retain exact projection order. Fixture: a legal directed single edge keeps distinct aliases; an OPTIONAL variant cannot be lowered to mandatory MATCH by hiding a flag. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L74–79, Dependency and authority boundary R127; L78: Preserve alias-qualified source, edge, target and projection roles using neutral syntactic references; the façade cannot import the graph model or provider to expand traversal. Query binding owns graph identity, policy and rights after frontend proof. Without registered role/edition evidence or independent provider qualification, refuse the graph route instead of guessing direction or scanning.; existing IDs TEST-A335D066A0B8E32EAF3E-3A3E996287 | Review applicability and completeness |
| Failure/recovery | L56–61, Failure decisions R113; L60: An SDL-G1 pattern with distinct source, edge and target aliases forwards ordered roles; alias collision or wrong edition refuses before graph lookup. A valid bound traversal can return no matches only after authoritative scoped execution, never as a substitute for refusal. Drop rejected shape state without provider access; retry with a corrected, fully parsed pattern and current binder scope. | Review applicability and completeness |
| Acceptance evidence | L80–86, Implementation evidence packet R131; L84: Under separately qualified SDL-G1 bind IN GRAPH links MATCH (a:Person)-[e:KNOWS]->(b:Person) RETURN e.weight, b.name to an inert directed pattern; control collision a/e/a is rejected before graph lookup even with endpoint kinds equal. Retain the ordered role tuple and projection witnesses, with independently instrumented binder/provider counters distinct from syntactic acceptance.; existing IDs TEST-A335D066A0B8E32EAF3E-3A3E996287 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Unbound directed pattern and declared left/node/edge roles without graph resolution.

Controlling and related design paths: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [120-sdl-g1-property-graph-profile.md](../../../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [graph.contract.md](../../../samueldb-sdl/src/parser/graph.contract.md).

### Normative behaviour and paired acceptance

**REQ-A335D066A0B8E32EAF3E-R153-01.** MUST retain directed source and destination role identities and refuse duplicate lexical role declarations

**TEST-A335D066A0B8E32EAF3E-R153-01 (NotRun; verifies REQ-A335D066A0B8E32EAF3E-R153-01).** NotRun: submit two roles with the same lexical alias in a directed pattern and assert no neutral pattern produced

**REQ-A335D066A0B8E32EAF3E-R153-02.** MUST keep explicit within-depth request distinct from a resource ceiling for requested closure

**TEST-A335D066A0B8E32EAF3E-R153-02 (NotRun; verifies REQ-A335D066A0B8E32EAF3E-R153-02).** NotRun: construct otherwise identical closure requests with explicit depth and with only resource budget; assert representations disagree

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
