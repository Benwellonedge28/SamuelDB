---
document_id: "SDB-DOC-D074947B8452024C61E9"
title: "Contract: crates/languages/samueldb-language-api/src/surface/expression.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-language-api/src/surface/expression.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/surface/expression.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/surface/expression.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D074947B8452024C61E9-7F3E86DD5E","REQ-D074947B8452024C61E9-R153-01","REQ-D074947B8452024C61E9-R153-02","REQ-D074947B8452024C61E9-R165-01","REQ-D074947B8452024C61E9-R168-01","REQ-D074947B8452024C61E9-R169-01","REQ-D074947B8452024C61E9-R194-01","REQ-D074947B8452024C61E9-R219-01","REQ-D074947B8452024C61E9-R237-01"]
test_ids: ["TEST-D074947B8452024C61E9-822A5B4516","TEST-D074947B8452024C61E9-4BFABAB3C1","TEST-D074947B8452024C61E9-00C5592024","TEST-D074947B8452024C61E9-R153-01","TEST-D074947B8452024C61E9-R153-02","TEST-D074947B8452024C61E9-R165-01","TEST-D074947B8452024C61E9-R168-01","TEST-D074947B8452024C61E9-R169-01","TEST-D074947B8452024C61E9-R194-01","TEST-D074947B8452024C61E9-R219-01","TEST-D074947B8452024C61E9-R237-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "ec18bd6dc8bcd1b53954e83458feef055fdf8cc9b17516adf3332f86a9ec1fba"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6771646c3b33bf484e70a89b440ef47c5ed0e382b11af75a5b863b78ff56d6f9"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-D074947B8452024C61E9-7F3E86DD5E","TEST-D074947B8452024C61E9-822A5B4516"],"dependency":["TEST-D074947B8452024C61E9-00C5592024"],"verification":["TEST-D074947B8452024C61E9-00C5592024"]}}
paired_requirement_tests: [{"requirement":"REQ-D074947B8452024C61E9-R153-01","test":"TEST-D074947B8452024C61E9-R153-01","status":"NotRun"},{"requirement":"REQ-D074947B8452024C61E9-R153-02","test":"TEST-D074947B8452024C61E9-R153-02","status":"NotRun"},{"requirement":"REQ-D074947B8452024C61E9-R165-01","test":"TEST-D074947B8452024C61E9-R165-01","status":"NotRun"},{"requirement":"REQ-D074947B8452024C61E9-R168-01","test":"TEST-D074947B8452024C61E9-R168-01","status":"NotRun"},{"requirement":"REQ-D074947B8452024C61E9-R169-01","test":"TEST-D074947B8452024C61E9-R169-01","status":"NotRun"},{"requirement":"REQ-D074947B8452024C61E9-R194-01","test":"TEST-D074947B8452024C61E9-R194-01","status":"NotRun"},{"requirement":"REQ-D074947B8452024C61E9-R219-01","test":"TEST-D074947B8452024C61E9-R219-01","status":"Pass"},{"requirement":"REQ-D074947B8452024C61E9-R237-01","test":"TEST-D074947B8452024C61E9-R237-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
---

# Contract: crates/languages/samueldb-language-api/src/surface/expression.rs

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: language-api. [Parent contract](../../../../../docs/implementation/crates/language-api.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
Unbound predicate and literal vocabulary.

## Behavior and authority
Carry names, operator, quoted literal syntax, source span and parameter reference; preserve explicit null and future missing/unbound states as distinct.

## Acceptance
Adapters cannot silently map Missing/Unbound to Null; unknown comparison refuses.

## Exact source and dialect boundary (R078)

Freeze per-operator result type and Value/Null/Missing disposition. Null equality may be UNKNOWN per selected profile; unsupported Missing is not false, zero or implicit Null. Require exact explicit conversion authorization/semantics.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M15-030](../../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m15-030).

Keep UNKNOWN distinct from evaluation failure and bind exactness/context before operators. Constant reduction cannot erase a mandatory domain error in the chosen evaluation profile; compare the runtime rejection path of an affected fixture before promoting any rewrite. No default evaluator for unregistered functions.

## Implementation handoff R088

[Build order and qualification evidence](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ProfileTaggedSyntaxNode and span grant; output an inert expression role with ordered operands and explicit null/type-context requirements. Validate opcode class and arity before walking descendants, preserve evaluation order, then hand off semantic checking to the binder. Discard the private node on failure. Fixture: two operands of subtraction retain their order; one operand cannot become an implicit zero.

## Paired interface R093 · Q06

[Integration rule Q06](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q06) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/parser/expression.contract.md).

Q06 consumer of parser expression tree. Carry exact nested order/presence and syntax-level parameter roles to shared binder; retain distinction between missing operand and Null operand. Fixture: valid explicit Null remains one literal role; a malformed node cannot satisfy missing operand by injecting Null or rearranging to make conjunction appear permitted.

## Implementation acceptance R097-LANGUAGE-03

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Feed a profile-admitted comparison carrying explicit Null as its second operand and assert the binder receives one comparison with ordered field then Null-literal roles. Remove the second child without changing the opcode: assert invalid shape, zero binder calls and no synthesized Null.

## End-to-end schedule R102-L03-2

[Implementation schedule L03](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l03) · [Step 1](../../../../../crates/languages/samueldb-sdl/src/parser/expression.contract.md#end-to-end-schedule-r102-l03-1) · [Step 3](../../../../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#end-to-end-schedule-r102-l03-3). Documentary acceptance only; not executed.

L03 · Step 2 of 3. Forward the complete L03 ordered predicate with its explicit null-test role to binding and record both children, never only the FALSE branch. Fault-inject a missing right child into the neutral tree; refuse rather than manufacturing a Null literal or advancing the binder. The parser refusal and malformed-surface control must remain independently distinguishable.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Use an independently enumerated tree with ordered AND children FALSE and IS NULL for L03, comparing role and arity rather than printed text. The surface owner must capture the complete binder input for the good case, and distinct parser-failure and malformed-surface classifications. Any binder call after missing-child injection, invented Null, or premature folding blocks sign-off.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Freeze opcode and arity roles with the SDL parser and shared semantic binder first. The parser supplies complete ordered children, evaluation shape, source spans and syntax-level parameter roles; the neutral expression surface validates structural shape before forwarding all roles to the binder. Missing child, unsupported operator or absent version proof stops forwarding rather than replacing an operand with Null.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

An AND with explicit FALSE and complete IS NULL children can forward both roles for semantics and authorization; a missing child or unsupported opcode refuses before binding, even after FALSE. Do not synthesize Null, return a computed Boolean or emit raw source. Discard the incomplete surface tree and rebuild from complete, same-edition syntax; binding must independently qualify its referenced fields.

## Master clause reconciliation R117 M15-031

[Pinned master clause M15-031](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L860-L860) · [Reconciliation register](../../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-031). Reviewed-partial; design only, runtime NotRun.

Do not implement null semantics by filling in missing AST children. Preserve explicit Null and explicit null-test roles for qualified SDL binding; distinguish model Missing and policy denial where the selected profile uses them. UNKNOWN remains a semantic result and is not a generic parse or evaluation failure.

## Release qualification relevance R122

[Named release boundaries](../../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

The SDL-0 expression handoff is a separate frontend obligation, not a prerequisite for G1-V's programmatic exact values. Require structural precedence, child completeness and explicit Null-versus-absent evidence plus independent binder authority. A missing child accepted as Null or unsupported operation guessed from shape blocks this surface; leave the language route disabled without changing typed-core semantics.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Carry exact operator roles, ordering and literal categories in the neutral expression record without a dependency on the numeric or query executor crate. Qualified query binding consults the canonical type/numeric authorities for actual precision, comparator and runtime truth. Missing operator or exact semantic parity refuses instead of relying on an evaluator implemented in the language API.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Accept the exact tree for FALSE AND id IS NULL and compare independent expectations for root AND and two ordered children. Remove the right child as a seam control; no implicit Null or folding to FALSE and zero binder calls. Retain forwarded tree, incomplete-shape disposition and separate evidence for any later runtime short-circuit.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-LNG-007

**Sdl no cross type coercion.**

- **Input and exact expected result:** Preserve DEC "18446744073709551616.0" as Decimal, not Integer; where declared Integer x is directly compared with that Decimal, the exact binding rule rejects mismatch even though magnitudes agree.
- **Scope, failure and reviewer evidence:** The neutral surface must not insert conversion or ask a provider to guess context. Retain opcode, exact operand tags and authoritative type disposition separately.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope | Review section |
| Ownership | L8: Behavior and authority | Review section |
| Does not own | L8: Behavior and authority | Review section |
| Requirements | L8: Behavior and authority | Review section |
| Invariants | L46: literal candidate | Review context |
| Dependencies | L54: Build prerequisites and handoff R108 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/surface/expression.rs | Review section |
| Behaviour | L8: Behavior and authority | Review section |
| Integration | L24: Implementation handoff R088 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L82: literal candidate | Review context |
| Resource safety | L62: literal candidate | Review context |
| Security | L16: literal candidate | Review context |
| Errors | L60: Failure decisions R113 | Review section |
| Recovery | L60: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L72: Release qualification relevance R122 | Review section |
| Observability | L48: Implementation sign-off evidence R104 | Review section |
| Testing | L11: Acceptance | Review section |
| Acceptance criteria | L11: Acceptance | Review section |
| Traceability | L14: Exact source and dialect boundary (R078) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D074947B8452024C61E9-7F3E86DD5E | 8 | requirement_group |
| TEST-D074947B8452024C61E9-822A5B4516 | 11 | evidence_group |
| TEST-D074947B8452024C61E9-4BFABAB3C1 | 48 | evidence_group |
| TEST-D074947B8452024C61E9-00C5592024 | 84 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L25–30, Implementation handoff R088; L29: Input ProfileTaggedSyntaxNode and span grant; output an inert expression role with ordered operands and explicit null/type-context requirements. Validate opcode class and arity before walking descendants, preserve evaluation order, then hand off semantic checking to the binder. Discard the private node on failure. Fixture: two operands of subtraction retain their order; one operand cannot become an implicit zero. | Review applicability and completeness |
| Required behaviour | L9–11, Behavior and authority; L10: Carry names, operator, quoted literal syntax, source span and parameter reference; preserve explicit null and future missing/unbound states as distinct.; existing IDs REQ-D074947B8452024C61E9-7F3E86DD5E, TEST-D074947B8452024C61E9-822A5B4516 | Review applicability and completeness |
| Ownership/dependency | L79–84, Dependency and authority boundary R126; L83: Carry exact operator roles, ordering and literal categories in the neutral expression record without a dependency on the numeric or query executor crate. Qualified query binding consults the canonical type/numeric authorities for actual precision, comparator and runtime truth. Missing operator or exact semantic parity refuses instead of relying on an evaluator implemented in the language API.; existing IDs TEST-D074947B8452024C61E9-00C5592024 | Review applicability and completeness |
| Failure/recovery | L61–66, Failure decisions R113; L65: An AND with explicit FALSE and complete IS NULL children can forward both roles for semantics and authorization; a missing child or unsupported opcode refuses before binding, even after FALSE. Do not synthesize Null, return a computed Boolean or emit raw source. Discard the incomplete surface tree and rebuild from complete, same-edition syntax; binding must independently qualify its referenced fields. | Review applicability and completeness |
| Acceptance evidence | L85–90, Implementation evidence packet R132; L89: Accept the exact tree for FALSE AND id IS NULL and compare independent expectations for root AND and two ordered children. Remove the right child as a seam control; no implicit Null or folding to FALSE and zero binder calls. Retain forwarded tree, incomplete-shape disposition and separate evidence for any later runtime short-circuit.; existing IDs TEST-D074947B8452024C61E9-00C5592024 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D074947B8452024C61E9-7F3E86DD5E, TEST-D074947B8452024C61E9-822A5B4516 and existing verification identifiers TEST-D074947B8452024C61E9-00C5592024 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Unbound literal, operator, name, parameter and source-span roles.

Controlling and related design paths: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [expression.contract.md](../../../samueldb-sdl/src/parser/expression.contract.md) · [433-r102-complete-end-to-end-coverage-and-first-build.md](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md).

### Normative behaviour and paired acceptance

**REQ-D074947B8452024C61E9-R153-01.** MUST preserve exact quoted literal syntax and parameter-reference identity without converting absent states into a concrete scalar

**TEST-D074947B8452024C61E9-R153-01 (NotRun; verifies REQ-D074947B8452024C61E9-R153-01).** NotRun: construct explicit Null, Missing and parameter reference under a profile that represents each; assert three distinct shapes

**REQ-D074947B8452024C61E9-R153-02.** MUST refuse unsupported comparison rather than normalize it into a known operator or default false

**TEST-D074947B8452024C61E9-R153-02 (NotRun; verifies REQ-D074947B8452024C61E9-R153-02).** NotRun: inject an unregistered comparator into a surface expression; assert no substitute comparison emitted

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Scope is documentary only. Preserve the existing dependency graph, active typed Rust cell, exact scalar owner semantics, all prior modes and companion IDs. This does not enable SQL0, SDL0 or any optional numerical profile.

Controlling design references: [98-sql0-binding-and-exact-predicates.md](../../../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [322-r048-query-index-contract.md](../../../../../docs/implementation/322-r048-query-index-contract.md).

**REQ-D074947B8452024C61E9-R165-01.** Surface expression lowering MUST retain parenthesized operand order and guard occurrence identity while emitting inert typed-purpose descriptors, without attempting evaluation or deriving execution rights.

**TEST-D074947B8452024C61E9-R165-01 (NotRun; verifies REQ-D074947B8452024C61E9-R165-01).** NotRun: Compare FALSE AND a well-formed fallible term with FALSE AND an unsupported comparison token. The first remains inert for later binding; the second refuses at syntax/shape boundary.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed optional frontend-neutral handoff over existing typed Q0 only. No new language, provider, format or dependency allowance, no default build or runtime activation; existing dialect semantics remain distinct.

Controlling design references: [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [111-sdl-path-overlay.md](../../../../../docs/implementation/111-sdl-path-overlay.md) · [07-query-runtime-and-indexes.md](../../../../../docs/implementation/07-query-runtime-and-indexes.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md).

**REQ-D074947B8452024C61E9-R168-01.** Neutral expression MUST preserve ordered operands, original short-circuit structure and Null/Missing distinctions without folding, casting, coercing or evaluating; Query owns exact typing and all-reference authorization, including unexecuted branches.

**TEST-D074947B8452024C61E9-R168-01 (NotRun; verifies REQ-D074947B8452024C61E9-R168-01).** NotRun: False AND rhs retains rhs reference; unauthorized rhs refuses bind, separately qualified rhs is short-circuited at execution, and Missing never turns into NULL.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Proposed SDL-neutral local read composition over existing typed Q0, design only. No new public values, syntax, engine authority, dependency ceiling, wire format, activation or runtime evidence. This clarification does not change existing standalone SDL or SQL dialects.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [111-sdl-path-overlay.md](../../../../../docs/implementation/111-sdl-path-overlay.md) · [07-query-runtime-and-indexes.md](../../../../../docs/implementation/07-query-runtime-and-indexes.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../../samueldb-query/Cargo.toml.contract.md).

**REQ-D074947B8452024C61E9-R169-01.** Inert expression MUST retain admitted finite operator kind/arity, ordered tree children and source extent per occurrence. Unqualified identifier/name uses and raw text/tagged integer/decimal/rational token bodies are checked UTF-8 span references into the one immutable source (including needed opening/closing token extent for strict decoding); Bool/Null literal markers preserve kind, carry no typed runtime Value; parameter ranges preserve exact original name. Query owns exact canonical literal decode/type/field binding under owner rules. No AST serializer, evaluation, canonical value, folded literal, floating conversion or partial tree in this crate.

**TEST-D074947B8452024C61E9-R169-01 (NotRun; verifies REQ-D074947B8452024C61E9-R169-01).** NotRun: DEC "12.30" and RAT "3/4" keep distinct inert tags and exact bytes, and False AND guarded operand retains RHS, without allocation of typed Value. Corrupt range or unsupported future operator fails before returning complete tree.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Only tagged INT/Text or single parameter syntax admitted for K1; no expression evaluation or NULL/Bool key.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [lookup.contract.md](lookup.contract.md) · [key_lookup.contract.md](../../../samueldb-sdl/src/parser/key_lookup.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-D074947B8452024C61E9-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-D074947B8452024C61E9-R194-01 (NotRun; verifies REQ-D074947B8452024C61E9-R194-01).** Point key NULL, arithmetic or comparison rejects before binding.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-D074947B8452024C61E9-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. Tagged exact integer/decimal/rational and parameter spans stay inert; no Value or coercion. sdl0_tags_quotes_and_named_spans_remain_inert passed for INT -001, DEC 12.30 and RAT 2/04.

**TEST-D074947B8452024C61E9-R219-01 (Pass; verifies REQ-D074947B8452024C61E9-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.


## Revision 237 — scoped native candidate

REQ-D074947B8452024C61E9-R237-01: This role MUST preserve graph/document qualified operands and presence predicates, policy exact context/literal predicates, write scalar and guard grammar, unchanged iterative checked resource-bounded reduction. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-D074947B8452024C61E9-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
