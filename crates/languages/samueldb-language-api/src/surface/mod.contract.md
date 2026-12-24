---
document_id: "SDB-DOC-47EEA2BA899986FEB2CC"
title: "Contract: crates/languages/samueldb-language-api/src/surface/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 10
package_revision: 237
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/languages/samueldb-language-api/src/surface/mod.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/surface/mod.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/surface/mod.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-47EEA2BA899986FEB2CC-7F3E86DD5E","REQ-47EEA2BA899986FEB2CC-R153-01","REQ-47EEA2BA899986FEB2CC-R153-02","REQ-47EEA2BA899986FEB2CC-R168-01","REQ-47EEA2BA899986FEB2CC-R169-01","REQ-47EEA2BA899986FEB2CC-R194-01","REQ-47EEA2BA899986FEB2CC-R219-01","REQ-47EEA2BA899986FEB2CC-R221-01","REQ-47EEA2BA899986FEB2CC-R236-01","REQ-47EEA2BA899986FEB2CC-R237-01"]
test_ids: ["TEST-47EEA2BA899986FEB2CC-822A5B4516","TEST-47EEA2BA899986FEB2CC-E2D51FA9E8","TEST-47EEA2BA899986FEB2CC-9F9797D6C9","TEST-47EEA2BA899986FEB2CC-R153-01","TEST-47EEA2BA899986FEB2CC-R153-02","TEST-47EEA2BA899986FEB2CC-R168-01","TEST-47EEA2BA899986FEB2CC-R169-01","TEST-47EEA2BA899986FEB2CC-R194-01","TEST-47EEA2BA899986FEB2CC-R219-01","TEST-47EEA2BA899986FEB2CC-R221-01","TEST-47EEA2BA899986FEB2CC-R236-01","TEST-47EEA2BA899986FEB2CC-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "e9fe42f9c26a4badb37e114e4931bf0250842107f8070bf81b1815ef6b873f21"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d160bcb8be6b400ddf8629181f8ec5a71a91e18dbe18e44e7242a27a9ee47323"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-47EEA2BA899986FEB2CC-7F3E86DD5E","TEST-47EEA2BA899986FEB2CC-822A5B4516"],"dependency":["TEST-47EEA2BA899986FEB2CC-9F9797D6C9"],"verification":["TEST-47EEA2BA899986FEB2CC-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-47EEA2BA899986FEB2CC-R153-01","test":"TEST-47EEA2BA899986FEB2CC-R153-01","status":"NotRun"},{"requirement":"REQ-47EEA2BA899986FEB2CC-R153-02","test":"TEST-47EEA2BA899986FEB2CC-R153-02","status":"NotRun"},{"requirement":"REQ-47EEA2BA899986FEB2CC-R168-01","test":"TEST-47EEA2BA899986FEB2CC-R168-01","status":"NotRun"},{"requirement":"REQ-47EEA2BA899986FEB2CC-R169-01","test":"TEST-47EEA2BA899986FEB2CC-R169-01","status":"NotRun"},{"requirement":"REQ-47EEA2BA899986FEB2CC-R194-01","test":"TEST-47EEA2BA899986FEB2CC-R194-01","status":"NotRun"},{"requirement":"REQ-47EEA2BA899986FEB2CC-R219-01","test":"TEST-47EEA2BA899986FEB2CC-R219-01","status":"Pass"},{"requirement":"REQ-47EEA2BA899986FEB2CC-R221-01","test":"TEST-47EEA2BA899986FEB2CC-R221-01","status":"NotRun"},{"requirement":"REQ-47EEA2BA899986FEB2CC-R236-01","test":"TEST-47EEA2BA899986FEB2CC-R236-01","status":"NotRun"},{"requirement":"REQ-47EEA2BA899986FEB2CC-R237-01","test":"TEST-47EEA2BA899986FEB2CC-R237-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
---

# Contract: crates/languages/samueldb-language-api/src/surface/mod.rs

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: language-api. [Parent contract](../../../../../docs/implementation/crates/language-api.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
Neutral unbound operation shape.

## Behavior and authority
Represent Read and explicitly versioned future command shape tags; validate closed structural records before binder. No claimed catalog IDs or trust assertions.

## Acceptance
Unknown operation/version refuses; forged capability cannot mint a bound plan.

## Explicit SDL registry and inert syntax (R079)

Version tagged surface variants and preserve typed distinctions across lowering. Unknown required graph variant refuses and is distinct from a known empty read; never substitute generic no-op.

## Implementation handoff R088

[Build order and qualification evidence](../../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input FrontendProfile and InertSurfaceVariant; output selected syntax grammar/handler identity under the allowlisted registry. Reject unavailable/unknown or wrong-profile variant before handing off to the binder, and do not choose a neighboring operation based on similar fields. Fixture: graph shape cannot be passed as document lookup; importing module starts no runtime.

## Paired interface R093 · Q02

[Integration rule Q02](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q02) · [Counterpart](../../../../../crates/languages/samueldb-language-api/src/lib.contract.md).

Q02 consumer of language-api façade configuration. Match each neutral variant to configured profile/edition, then construct inert request with required role metadata; no default enum case forwarding to a similarly shaped effect. Fixture: optional module missing returns unsupported; write-looking bytes cannot instantiate read lookup by dropping required tags.

## Implementation acceptance R097-LANGUAGE-08

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Install SDL-G1 and pass a matching graph variant: assert exactly one inert graph handoff with its edition tag. Pass the identical variant tagged SDL-D1: assert unsupported/profile mismatch, neither document nor graph binder invoked, and no default no-op result.

## End-to-end schedule R102-L02-3

[Implementation schedule L02](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l02) · [Step 1](../../../../../crates/languages/samueldb-language-api/src/surface/graph.contract.md#end-to-end-schedule-r102-l02-1) · [Step 2](../../../../../crates/languages/samueldb-language-api/src/surface/spatial.contract.md#end-to-end-schedule-r102-l02-2). Documentary acceptance only; not executed.

L02 · Step 3 of 3. Route the two valid controls only under their own frozen grammar registrations; record one matching graph handoff and one matching spatial handoff, independently. Exchange the two variants' profile tags without editing their bodies. Each must refuse before binder with no route based on similar field names or apparent request purpose.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Drive the frozen graph/spatial dispatch matrix from harness constants: the diagonal routes each matching shape once and both swapped tags yield zero routes. The neutral-surface owner must record both actual registrations, dispatches and negative binder counters. A successful cross-tag handoff, speculative provider access or downgrade to generic read blocks sign-off.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

First establish the neutral variant allowlist from host-selected language API metadata. Then check each complete frontend variant against its frozen profile and pass only its inert qualified role structure to the corresponding binder destination. An absent profile/handler or mismatched variant stops this route before binding; selecting another variant because its field layout resembles the input is not permitted.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A complete graph or spatial variant matching the frozen selected registration may transfer once to its own binder. A switched tag, absent handler or stale edition stops early with a safe failure and no request body disclosure, catalogue access or fallback route. Discard the private variant on failure; redispatch only after a fresh host selection and complete matching parse.

## Master clause reconciliation R118 M15-030

[Pinned master clause M15-030](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L858-L858) · [Reconciliation register](../../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m15-030). Reviewed-partial; design only, runtime NotRun.

Treat the master's explicit semantic definitions as an admission rule: only a registered variant with the same edition and semantic roles may reach its controlling binder. A graph Missing predicate cannot become a SQL Null check, and unsupported variant/edition refuses before shaping an outcome; no default rewriting to an inert neighboring variant.

## Release qualification relevance R122

[Named release boundaries](../../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Enable only neutral variants with their own frozen named profile, such as SDL-0 or independently qualified SDL-SP1; typed G1-V entry does not advertise any variant automatically. Require matching exact dispatch and identity evidence per route. Cross-tag binding or a default effect route is a red stop; omit the unqualified registration without routing that shape into a neighboring handler.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use the host's supplied immutable profile registry and neutral request types to validate variant matches; error remains the only direct internal crate dependency. Do not import profile implementations or query binders for dynamic selection. A missing handler or wrong-profile shape is refused at the route boundary and cannot be adapted by choosing a similar effect variant.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Use independently registered graph and spatial variants, then exchange their profile tags while preserving body shapes. Expect each qualified original to reach only its own binder and no calls on either cross-tag control. Retain a handwritten route matrix, frozen edition selections and observed dispatch/provider counters.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope | Review section |
| Ownership | L8: Behavior and authority | Review section |
| Does not own | L8: Behavior and authority | Review section |
| Requirements | L8: Behavior and authority | Review section |
| Invariants | L16: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R108 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/surface/mod.rs | Review section |
| Behaviour | L8: Behavior and authority | Review section |
| Integration | L18: Implementation handoff R088 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L56: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L54: Failure decisions R113 | Review section |
| Recovery | L54: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R122 | Review section |
| Observability | L42: Implementation sign-off evidence R104 | Review section |
| Testing | L11: Acceptance | Review section |
| Acceptance criteria | L11: Acceptance | Review section |
| Traceability | L20: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-47EEA2BA899986FEB2CC-7F3E86DD5E | 8 | requirement_group |
| TEST-47EEA2BA899986FEB2CC-822A5B4516 | 11 | evidence_group |
| TEST-47EEA2BA899986FEB2CC-E2D51FA9E8 | 42 | evidence_group |
| TEST-47EEA2BA899986FEB2CC-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R088; L23: Input FrontendProfile and InertSurfaceVariant; output selected syntax grammar/handler identity under the allowlisted registry. Reject unavailable/unknown or wrong-profile variant before handing off to the binder, and do not choose a neighboring operation based on similar fields. Fixture: graph shape cannot be passed as document lookup; importing module starts no runtime. | Review applicability and completeness |
| Required behaviour | L9–11, Behavior and authority; L10: Represent Read and explicitly versioned future command shape tags; validate closed structural records before binder. No claimed catalog IDs or trust assertions.; existing IDs REQ-47EEA2BA899986FEB2CC-7F3E86DD5E, TEST-47EEA2BA899986FEB2CC-822A5B4516 | Review applicability and completeness |
| Ownership/dependency | L73–78, Dependency and authority boundary R127; L77: Use the host's supplied immutable profile registry and neutral request types to validate variant matches; error remains the only direct internal crate dependency. Do not import profile implementations or query binders for dynamic selection. A missing handler or wrong-profile shape is refused at the route boundary and cannot be adapted by choosing a similar effect variant.; existing IDs TEST-47EEA2BA899986FEB2CC-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R113; L59: A complete graph or spatial variant matching the frozen selected registration may transfer once to its own binder. A switched tag, absent handler or stale edition stops early with a safe failure and no request body disclosure, catalogue access or fallback route. Discard the private variant on failure; redispatch only after a fresh host selection and complete matching parse. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R132; L83: Use independently registered graph and spatial variants, then exchange their profile tags while preserving body shapes. Expect each qualified original to reach only its own binder and no calls on either cross-tag control. Retain a handwritten route matrix, frozen edition selections and observed dispatch/provider counters.; existing IDs TEST-47EEA2BA899986FEB2CC-9F9797D6C9 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-47EEA2BA899986FEB2CC-7F3E86DD5E, TEST-47EEA2BA899986FEB2CC-822A5B4516 and existing verification identifiers TEST-47EEA2BA899986FEB2CC-9F9797D6C9 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Registered closed versioned surface tags; dispatch of inert shape only.

Controlling and related design paths: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [lib.contract.md](../lib.contract.md) · [433-r102-complete-end-to-end-coverage-and-first-build.md](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md).

### Normative behaviour and paired acceptance

**REQ-47EEA2BA899986FEB2CC-R153-01.** MUST refuse an unknown required operation tag even when fields match a registered read variant

**TEST-47EEA2BA899986FEB2CC-R153-01 (NotRun; verifies REQ-47EEA2BA899986FEB2CC-R153-01).** NotRun: give an unfamiliar tag with valid read field layout and assert no fallback Read record

**REQ-47EEA2BA899986FEB2CC-R153-02.** MUST validate declared version against its registered shape before handing any required operation to binder

**TEST-47EEA2BA899986FEB2CC-R153-02 (NotRun; verifies REQ-47EEA2BA899986FEB2CC-R153-02).** NotRun: pair a current profile with an unsupported shape revision and assert bounded refusal and zero binder calls

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed optional frontend-neutral handoff over existing typed Q0 only. No new language, provider, format or dependency allowance, no default build or runtime activation; existing dialect semantics remain distinct.

Controlling design references: [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [111-sdl-path-overlay.md](../../../../../docs/implementation/111-sdl-path-overlay.md) · [07-query-runtime-and-indexes.md](../../../../../docs/implementation/07-query-runtime-and-indexes.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md).

**REQ-47EEA2BA899986FEB2CC-R168-01.** Neutral registry MUST forward only an explicitly eligible single base Relation projection/filter shape to Query consideration; preserve source-order projection and modifiers. Never drop LIMIT, sort, wildcard, graph, history, join or effect semantics to fit Q0. Unknown or nonselected shape remains typed refusal or separately scoped profile, not an alternate read.

**TEST-47EEA2BA899986FEB2CC-R168-01 (NotRun; verifies REQ-47EEA2BA899986FEB2CC-R168-01).** NotRun: Submit eligible base named-field syntax, then recognized SDL LIMIT and graph with same alias. Only first reaches Q0 eligibility; even it grants no scan until Query/owner admission.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Proposed SDL-neutral local read composition over existing typed Q0, design only. No new public values, syntax, engine authority, dependency ceiling, wire format, activation or runtime evidence. This clarification does not change existing standalone SDL or SQL dialects.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [111-sdl-path-overlay.md](../../../../../docs/implementation/111-sdl-path-overlay.md) · [07-query-runtime-and-indexes.md](../../../../../docs/implementation/07-query-runtime-and-indexes.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../../samueldb-query/Cargo.toml.contract.md).

**REQ-47EEA2BA899986FEB2CC-R169-01.** Selected surface MUST be a complete single base-relation read with one inert relation-name occurrence, nonempty source-ordered explicit field-name projection and optional inert predicate, bound to one explicit SDL edition and same input. Verify grammar end; preserve quoted/bare identifier role and restrictions. Reject or route outside this cell any explicit ORDER BY, LIMIT, alternate model, joins, wildcard, write or suffix without stripping it. Query revalidates stable FieldIDs, scoped permissions and uniqueness after binding before Q0.

**TEST-47EEA2BA899986FEB2CC-R169-01 (NotRun; verifies REQ-47EEA2BA899986FEB2CC-R169-01).** NotRun: FROM items WHERE a = $z SELECT b,a lowers ordered inert projection b,a. Same text with ORDER BY a, LIMIT 1 or trailing statement does not turn into the same local read path. Two lexical names resolving to same actual FieldID refuse in owning Query.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Select only PointKV neutral variant and shared inert syntax; no other request branch converted to point lookup.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [lookup.contract.md](lookup.contract.md) · [key_lookup.contract.md](../../../samueldb-sdl/src/parser/key_lookup.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-47EEA2BA899986FEB2CC-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-47EEA2BA899986FEB2CC-R194-01 (NotRun; verifies REQ-47EEA2BA899986FEB2CC-R194-01).** DocumentPath injected into K1 branch remains unsupported, cannot become text key.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-47EEA2BA899986FEB2CC-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. Only names and finite predicate node kinds; no graph, lookup, write or other model surface. Actual selected/off check and finite source inventory passed.

**TEST-47EEA2BA899986FEB2CC-R219-01 (Pass; verifies REQ-47EEA2BA899986FEB2CC-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-47EEA2BA899986FEB2CC-R221-01.** Export exact lookup syntax shape only under neutral-sdl-k1-local, alongside prior common Atom and Name roles. No result, descriptor, canonical typed key or policy state.

**TEST-47EEA2BA899986FEB2CC-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


## Revision 236 independently selected syntax-only candidate

REQ-47EEA2BA899986FEB2CC-R236-01: This role MUST preserve selector-controlled module registration, no unconditional admission of other profiles. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-47EEA2BA899986FEB2CC-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.


## Revision 237 — scoped native candidate

REQ-47EEA2BA899986FEB2CC-R237-01: This role MUST preserve conditional role registration and one source graph per selected cell; no extra ordinary or test target. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-47EEA2BA899986FEB2CC-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
