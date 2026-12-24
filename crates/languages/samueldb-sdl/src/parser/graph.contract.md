---
document_id: "SDB-DOC-6D1C31BB676897C7B9DE"
title: "Contract: crates/languages/samueldb-sdl/src/parser/graph.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/parser/graph.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/graph.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/graph.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6D1C31BB676897C7B9DE-R153-01","REQ-6D1C31BB676897C7B9DE-R153-02","REQ-6D1C31BB676897C7B9DE-R193-01","REQ-6D1C31BB676897C7B9DE-R195-01","REQ-6D1C31BB676897C7B9DE-R196-01","REQ-6D1C31BB676897C7B9DE-R237-01"]
test_ids: ["TEST-6D1C31BB676897C7B9DE-BED7DE933A","TEST-6D1C31BB676897C7B9DE-0DE88809FB","TEST-6D1C31BB676897C7B9DE-R153-01","TEST-6D1C31BB676897C7B9DE-R153-02","TEST-6D1C31BB676897C7B9DE-R193-01","TEST-6D1C31BB676897C7B9DE-R195-01","TEST-6D1C31BB676897C7B9DE-R196-01","TEST-6D1C31BB676897C7B9DE-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "28f3f9f062390abe4351bf30d0048eaf044ed18dba02ec5ccaac5ec242f26b0c"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f8c287a42b121a133dee4e10796c9a983d9a522ccf6f6c0e43aebf3146043552"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-6D1C31BB676897C7B9DE-0DE88809FB"],"verification":["TEST-6D1C31BB676897C7B9DE-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-6D1C31BB676897C7B9DE-R153-01","test":"TEST-6D1C31BB676897C7B9DE-R153-01","status":"NotRun"},{"requirement":"REQ-6D1C31BB676897C7B9DE-R153-02","test":"TEST-6D1C31BB676897C7B9DE-R153-02","status":"NotRun"},{"requirement":"REQ-6D1C31BB676897C7B9DE-R193-01","test":"TEST-6D1C31BB676897C7B9DE-R193-01","status":"NotRun"},{"requirement":"REQ-6D1C31BB676897C7B9DE-R195-01","test":"TEST-6D1C31BB676897C7B9DE-R195-01","status":"NotRun"},{"requirement":"REQ-6D1C31BB676897C7B9DE-R196-01","test":"TEST-6D1C31BB676897C7B9DE-R196-01","status":"NotRun"},{"requirement":"REQ-6D1C31BB676897C7B9DE-R237-01","test":"TEST-6D1C31BB676897C7B9DE-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"G1 one-edge grammar and coherent graph-view activation"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-G1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-sdl/src/parser/graph.rs

**Proposed Safe Rust source; not implemented.** Owner: sdl. [SDL-G1 profile](../../../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Parse full SDL-G1 IN GRAPH/MATCH/RETURN statement and optional qualified graph predicate under bounded syntax, without evaluating or reading graph.

## Required acceptance
Reject wrong arrows, missing labels, duplicate roles, OPTIONAL/quantifiers and script suffix before execution.

## Explicit SDL registry and inert syntax (R079)

Represent orientation and role variables exactly. Reversed is not undirected. Reject unadmitted multi-hop or variable-length form rather than executing an admitted one-hop prefix.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input SDL-G1 stream and source extent; output one directed graph pattern with ordered aliases/edge kind and typed predicate syntax. Expect exactly the three mandatory aliases and matching punctuation, detect normalized alias duplication before handing off. A→B with distinct aliases accepts syntactically; repeating the left alias for the edge refuses and performs no catalog lookup. Reversed source direction is a different pattern, not auto-normalized.

## Paired interface R090 · C01

[Integration rule C01](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c01) · [Counterpart](../../../../../crates/languages/samueldb-language-api/src/surface/graph.contract.md).

C01 producer for language-api/surface/graph. Emit complete directed SDL-G1 syntax roles only after profile, pairwise alias distinction, required node/edge kinds, and exact EOF are checked. Keep declared source/edge/target order and predicate/spans. Fixture: one admitted directed pattern hands off once; repeated alias or trailing MATCH yields no inert request, never an evaluated empty graph.

## Implementation acceptance R096-QUERY-21

[Evidence protocol and card register](../../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C21 alias conflict. Qualified SDL-G1 single directed pattern with aliases A,E,B emits exactly one inert directed pattern, independent of whether endpoint kinds are equal. Reuse alias A for edge role and require syntax/role refusal before graph lookup. Record inert variant and bounded diagnostic, no provider open or inferred undirected fallback.

## End-to-end schedule R100-Q02-1

[Implementation schedule Q02](../../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q02) · [Step 2](../../../../../crates/samueldb-query/src/language/graph/mod.contract.md#end-to-end-schedule-r100-q02-2) · [Step 3](../../../../../crates/samueldb-query/src/execution/graph_match.contract.md#end-to-end-schedule-r100-q02-3). Documentary acceptance only; not executed.

Q02 role 1. In selected SDL-G1 parse directed one-edge pattern with distinct aliases l,e,r and projection containing one approved endpoint property. Freeze source/target/edge order before handing off; control collide aliases or append second MATCH outside profile, refuse before graph lookup and drop fragment.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use the fixture tuple l/e/r with exact edge direction and its qualified endpoint property projection as the comparator for admitted Q02. The graph parser owner must preserve the full AST witness and separate controls for duplicate alias and appended second MATCH. Any graph lookup, partial AST release or normalization that reorders endpoint roles blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Take a completed edition-scoped token stream from the lexer façade under SDL-G1. Confirm a single mandatory directed pattern with distinct aliases and qualified projection roles, seal EOF, then offer source/edge/target order to the neutral graph surface for independent binding. Unsupported arrows, duplicate aliases or additional MATCH stop the parse without lookup or expansion.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A complete selected SDL-G1 pattern with distinct aliases and directed edge yields only ordered inert roles; a repeated alias, reversed/unsupported arrow or a second MATCH yields no completed tree. A later empty graph result needs independent binding and authorized enumeration. Discard partial roles without graph reads or provider expansion; retry by parsing corrected whole source under a freshly admitted profile.

## Master clause reconciliation R118 M15-022

[Pinned master clause M15-022](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L847-L847) · [Reconciliation register](../../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m15-022). Reviewed-partial; design only, runtime NotRun.

For the existing SDL-G1 traversal slice preserve the explicitly directed single edge and distinct aliases through complete EOF. The master traversal requirement does not add recursion, pattern quantifiers or second MATCH to G1. Route proof, graph scope and authorization remain independent rather than inferred from path syntax.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-G1 requires the parser owner's exact single directed-edge shape and role/EOF evidence, followed by independently qualified graph binding. Duplicate aliases, unsupported arrows or a second MATCH yielding a valid-looking prefix stop release. G1-V's volatile relational capability is not graph proof; keep SDL-G1 disabled without substituting a relational or recursive route.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Construct one selected SDL-G1 pattern from scoped tokens alone, then offer the exact inert pattern to the neutral surface. Do not depend on graph storage/model traversal or query to fill aliases and verify endpoints. Incomplete directed roles or unsupported grammar prevents handoff; graph schema, scope and enumeration are independent downstream proofs.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

With SDL-G1 selected parse IN GRAPH links MATCH (a:Person)-[e:KNOWS]->(b:Person) RETURN b.name, a.name. Compare directed a/e/b and b-then-a projections to the fixture. Duplicate alias or append second MATCH independently; no inert graph result or provider call. Retain syntax shape, edition and exact EOF controls.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L61: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R127 | Review section |
| Requirements | L25: literal candidate | Review context |
| Invariants | L25: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | L19: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L6: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L6: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L53: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R114 | Review section |
| Recovery | L51: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R123 | Review section |
| Observability | L39: Implementation sign-off evidence R105 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-6D1C31BB676897C7B9DE-BED7DE933A | 39 | evidence_group |
| TEST-6D1C31BB676897C7B9DE-0DE88809FB | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Input SDL-G1 stream and source extent; output one directed graph pattern with ordered aliases/edge kind and typed predicate syntax. Expect exactly the three mandatory aliases and matching punctuation, detect normalized alias duplication before handing off. A→B with distinct aliases accepts syntactically; repeating the left alias for the edge refuses and performs no catalog lookup. Reversed source direction is a different pattern, not auto-normalized. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R127; L74: Construct one selected SDL-G1 pattern from scoped tokens alone, then offer the exact inert pattern to the neutral surface. Do not depend on graph storage/model traversal or query to fill aliases and verify endpoints. Incomplete directed roles or unsupported grammar prevents handoff; graph schema, scope and enumeration are independent downstream proofs.; existing IDs TEST-6D1C31BB676897C7B9DE-0DE88809FB | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R114; L56: A complete selected SDL-G1 pattern with distinct aliases and directed edge yields only ordered inert roles; a repeated alias, reversed/unsupported arrow or a second MATCH yields no completed tree. A later empty graph result needs independent binding and authorized enumeration. Discard partial roles without graph reads or provider expansion; retry by parsing corrected whole source under a freshly admitted profile. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R132; L80: With SDL-G1 selected parse IN GRAPH links MATCH (a:Person)-[e:KNOWS]->(b:Person) RETURN b.name, a.name. Compare directed a/e/b and b-then-a projections to the fixture. Duplicate alias or append second MATCH independently; no inert graph result or provider call. Retain syntax shape, edition and exact EOF controls.; existing IDs TEST-6D1C31BB676897C7B9DE-0DE88809FB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Selected G1 graph pattern syntax with directed roles and EOF; no traversal.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [120-sdl-g1-property-graph-profile.md](../../../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [graph.contract.md](../../../samueldb-language-api/src/surface/graph.contract.md).

### Normative behaviour and paired acceptance

**REQ-6D1C31BB676897C7B9DE-R153-01.** MUST preserve admitted orientation exactly and reject unsupported undirected or multi-hop interpretation

**TEST-6D1C31BB676897C7B9DE-R153-01 (NotRun; verifies REQ-6D1C31BB676897C7B9DE-R153-01).** NotRun: parse admitted directed pattern and modified reversed arrow form; assert distinct representation or registered refusal, never equivalence

**REQ-6D1C31BB676897C7B9DE-R153-02.** MUST refuse repeated or unsupported role syntax before graph lookup and without returning a prefix match

**TEST-6D1C31BB676897C7B9DE-R153-02 (NotRun; verifies REQ-6D1C31BB676897C7B9DE-R153-02).** NotRun: append an additional unqualified variable-length hop to otherwise valid one-hop G1 form and assert no syntax dispatch

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Allocate role records in lexical order and reject a repeated role before returning complete AST. The one-edge shape is not expanded to an arbitrary-length traversal by parser recursion. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [120-sdl-g1-property-graph-profile.md](../../../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md).

**REQ-6D1C31BB676897C7B9DE-R193-01.** Allocate role records in lexical order and reject a repeated role before returning complete AST; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-6D1C31BB676897C7B9DE-R193-01 (NotRun; verifies REQ-6D1C31BB676897C7B9DE-R193-01).** A valid single-edge prefix followed by another edge or unsupported clause produces no dispatched plan.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** G1 one-edge grammar and coherent graph-view activation.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-G1-syntax: Standalone positive inert library subcell, not a database capability. Consume explicit edition 0.1 + chosen named syntax-profile selector and one exact UTF-8 source under admitted parse/source/output/work budget. Use existing one SDL lexer/parser; accept ASCII whitespace, case folding of keywords/bare identifiers and exact doubled delimiter quoted tokens per Doc106; parameter names case-sensitive. Validate grammar and EOF, hold candidate privately until complete; no fallback to another grammar or partial prefix. Use typed discriminated syntax records, original byte spans and lexical parameter occurrences; lower to one neutral unbound request under existing language-api owner; no model values/host typed arguments bound by syntax, no descriptor, provider, policy, receipt, cursor or result authority. AST/neutral output preserves lexical kind, explicit optionality and source provenance. Separate source/token/AST/output backing and charged caller scope; checked/fallible storage, no partial output when resource/cancel/refusal; no semantic count limit. Actual selected syntax-only crate graph, source code and fixtures remain NotRun. Retain graph atom, ordered from/edge/to roles+labels, direction, optional qualified property predicate, ordered projection and cap. Alias duplicate by role invalid, not duplicate node label. One edge only; no quantifiers, wildcard, OPTIONAL, reverse or multi-edge pattern. Graph syntax namespace and property roles are inert, no adjacency acquisition. Role-specific: Own selected grammar parse and EOF sealing; lower through existing shared role.

Specific parser observation: return only this profile’s sealed syntax candidate after the terminal token/EOF. Verify each grammar-specific atom and original UTF-8 byte span before lowering; no typed binding performed here.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [120-sdl-g1-property-graph-profile.md](../../../../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../samueldb-language-api/Cargo.toml.contract.md) · [graph.contract.md](../../../samueldb-language-api/src/surface/graph.contract.md).

**REQ-6D1C31BB676897C7B9DE-R195-01.** This role MUST produce only the complete profile-specific syntax/neutral artifact, preserving all explicit fields and independent refusal cases.

**TEST-6D1C31BB676897C7B9DE-R195-01 (NotRun; verifies REQ-6D1C31BB676897C7B9DE-R195-01).** Parser graph: Positive parse IN GRAPH social MATCH (a:Person)-[e:Knows]->(b:Person) RETURN a.name,b.name; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example IN GRAPH social MATCH (a:Person)-[e:Knows]->(b:Person) RETURN a.name,b.name LIMIT 2; negative IN GRAPH social MATCH (a:Person)-[a:Knows]->(b:Person) RETURN b.name; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun. Capture exactly one selected parser dispatch, original token extent/spans and complete syntax node discriminant on the positive case; illegal suffix produces zero sealed nodes.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-sdl/src/parser/graph.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-G1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-6D1C31BB676897C7B9DE-R196-01.** Preserve exact approved role crates/languages/samueldb-sdl/src/parser/graph.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-6D1C31BB676897C7B9DE-R196-01 (NotRun; verifies REQ-6D1C31BB676897C7B9DE-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-sdl/src/parser/graph.contract.md membership and scope SDL-G1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — scoped native candidate

REQ-6D1C31BB676897C7B9DE-R237-01: This role MUST preserve explicit graph identity and distinct qualified from/edge/to role aliases and labels, one directed edge and ordered graph field projection and predicate, including MISSING. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-6D1C31BB676897C7B9DE-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
