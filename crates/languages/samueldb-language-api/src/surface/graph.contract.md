---
document_id: "SDB-DOC-A335D066A0B8E32EAF3E"
title: "Contract: crates/languages/samueldb-language-api/src/surface/graph.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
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
requirement_ids: ["REQ-A335D066A0B8E32EAF3E-R153-01","REQ-A335D066A0B8E32EAF3E-R153-02","REQ-A335D066A0B8E32EAF3E-R193-01","REQ-A335D066A0B8E32EAF3E-R195-01","REQ-A335D066A0B8E32EAF3E-R196-01","REQ-A335D066A0B8E32EAF3E-R237-01"]
test_ids: ["TEST-A335D066A0B8E32EAF3E-8280448FF8","TEST-A335D066A0B8E32EAF3E-3A3E996287","TEST-A335D066A0B8E32EAF3E-R153-01","TEST-A335D066A0B8E32EAF3E-R153-02","TEST-A335D066A0B8E32EAF3E-R193-01","TEST-A335D066A0B8E32EAF3E-R195-01","TEST-A335D066A0B8E32EAF3E-R196-01","TEST-A335D066A0B8E32EAF3E-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "503c39d7e3f5c0c0cb1e51693095cf507b7d1778a11b54e0535752cb428ed904"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "194d743c341b64ccce75476afb437039330b78d23d1e7267b101209753e7dfcb"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-A335D066A0B8E32EAF3E-3A3E996287"],"verification":["TEST-A335D066A0B8E32EAF3E-3A3E996287"]}}
paired_requirement_tests: [{"requirement":"REQ-A335D066A0B8E32EAF3E-R153-01","test":"TEST-A335D066A0B8E32EAF3E-R153-01","status":"NotRun"},{"requirement":"REQ-A335D066A0B8E32EAF3E-R153-02","test":"TEST-A335D066A0B8E32EAF3E-R153-02","status":"NotRun"},{"requirement":"REQ-A335D066A0B8E32EAF3E-R193-01","test":"TEST-A335D066A0B8E32EAF3E-R193-01","status":"NotRun"},{"requirement":"REQ-A335D066A0B8E32EAF3E-R195-01","test":"TEST-A335D066A0B8E32EAF3E-R195-01","status":"NotRun"},{"requirement":"REQ-A335D066A0B8E32EAF3E-R196-01","test":"TEST-A335D066A0B8E32EAF3E-R196-01","status":"NotRun"},{"requirement":"REQ-A335D066A0B8E32EAF3E-R237-01","test":"TEST-A335D066A0B8E32EAF3E-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"SDL-G1 exact bound graph view and endpoint/policy fence"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-G1-syntax: D4 scoped; runtime NotRun"]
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


## Revision 193 — Remaining source-companion contract reconciliation

Store the origin role, directed edge role and target role as distinct lexical slots; retain both ends when they have the same node label. Alias uniqueness applies to roles, not labels. Binding, visibility and endpoint incidence remain outside this request. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [120-sdl-g1-property-graph-profile.md](../../../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [419-r088-complete-file-implementation-handoff.md](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md).

**REQ-A335D066A0B8E32EAF3E-R193-01.** Store the origin role, directed edge role and target role as distinct lexical slots; retain both ends when they have the same node label; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-A335D066A0B8E32EAF3E-R193-01 (NotRun; verifies REQ-A335D066A0B8E32EAF3E-R193-01).** Two distinct aliases with label Person survive normalization, but a duplicate alias or reverse-direction substitution does not reach binding.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** SDL-G1 exact bound graph view and endpoint/policy fence.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-G1-syntax: Own only the positively constructible selected inert neutral variant. Retain graph atom, ordered from/edge/to roles+labels, direction, optional qualified property predicate, ordered projection and cap. Alias duplicate by role invalid, not duplicate node label. One edge only; no quantifiers, wildcard, OPTIONAL, reverse or multi-edge pattern. Graph syntax namespace and property roles are inert, no adjacency acquisition. Neutral record preserves edition/profile and original span provenance, cannot carry executable handle; valid artifact produced without owner dispatch.

Specific carrier observation: downstream neutral graph variant has explicit grammar tags and original occurrence order, not an AST-owned authority token or inferred bound descriptor.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [120-sdl-g1-property-graph-profile.md](../../../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [graph.contract.md](../../../samueldb-sdl/src/parser/graph.contract.md).

**REQ-A335D066A0B8E32EAF3E-R195-01.** Neutral variant MUST retain exact syntax discriminants and explicit roles without synthesizing authority or defaults.

**TEST-A335D066A0B8E32EAF3E-R195-01 (NotRun; verifies REQ-A335D066A0B8E32EAF3E-R195-01).** Neutral graph carrier: using the complete syntax fixture, inspect exact discriminant, role/field order and span correspondence at the lower-to-neutral boundary, not scanner or parser counts. An injected wrong variant/profile, omitted required neutral field or fabricated authority slot must not be admitted. Shared syntax fixtures: Positive parse IN GRAPH social MATCH (a:Person)-[e:Knows]->(b:Person) RETURN a.name,b.name; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example IN GRAPH social MATCH (a:Person)-[e:Knows]->(b:Person) RETURN a.name,b.name LIMIT 2; negative IN GRAPH social MATCH (a:Person)-[a:Knows]->(b:Person) RETURN b.name; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-language-api/src/surface/graph.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-G1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-A335D066A0B8E32EAF3E-R196-01.** Preserve exact approved role crates/languages/samueldb-language-api/src/surface/graph.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-A335D066A0B8E32EAF3E-R196-01 (NotRun; verifies REQ-A335D066A0B8E32EAF3E-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-language-api/src/surface/graph.contract.md membership and scope SDL-G1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — scoped native candidate

REQ-A335D066A0B8E32EAF3E-R237-01: This role MUST preserve explicit graph identity and distinct qualified from/edge/to role aliases and labels, one directed edge and ordered graph field projection and predicate, including MISSING. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-A335D066A0B8E32EAF3E-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
