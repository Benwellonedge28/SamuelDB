---
document_id: "SDB-DOC-D5DD41AEBE4261C5FBAE"
title: "Contract: crates/languages/samueldb-sdl/src/parser/key_lookup.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 221
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/languages/samueldb-sdl/src/parser/key_lookup.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/key_lookup.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D5DD41AEBE4261C5FBAE-R153-01","REQ-D5DD41AEBE4261C5FBAE-R153-02","REQ-D5DD41AEBE4261C5FBAE-R193-01","REQ-D5DD41AEBE4261C5FBAE-R194-01","REQ-D5DD41AEBE4261C5FBAE-R195-01","REQ-D5DD41AEBE4261C5FBAE-R221-01"]
test_ids: ["TEST-D5DD41AEBE4261C5FBAE-BED7DE933A","TEST-D5DD41AEBE4261C5FBAE-0DE88809FB","TEST-D5DD41AEBE4261C5FBAE-R153-01","TEST-D5DD41AEBE4261C5FBAE-R153-02","TEST-D5DD41AEBE4261C5FBAE-R193-01","TEST-D5DD41AEBE4261C5FBAE-R194-01","TEST-D5DD41AEBE4261C5FBAE-R195-01","TEST-D5DD41AEBE4261C5FBAE-R221-01"]
referenced_requirement_ids: []
prior_document_sha256: "f9a71c4bc0eb9fa2837312ad1452b7cbf37691c72f0de281d66483f44f15d594"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ae476dbae5d32d3fadcc45da576adb254fbb6da664eb5fc4d994dedcba784978"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-D5DD41AEBE4261C5FBAE-0DE88809FB"],"verification":["TEST-D5DD41AEBE4261C5FBAE-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-D5DD41AEBE4261C5FBAE-R153-01","test":"TEST-D5DD41AEBE4261C5FBAE-R153-01","status":"NotRun"},{"requirement":"REQ-D5DD41AEBE4261C5FBAE-R153-02","test":"TEST-D5DD41AEBE4261C5FBAE-R153-02","status":"NotRun"},{"requirement":"REQ-D5DD41AEBE4261C5FBAE-R193-01","test":"TEST-D5DD41AEBE4261C5FBAE-R193-01","status":"NotRun"},{"requirement":"REQ-D5DD41AEBE4261C5FBAE-R194-01","test":"TEST-D5DD41AEBE4261C5FBAE-R194-01","status":"NotRun"},{"requirement":"REQ-D5DD41AEBE4261C5FBAE-R195-01","test":"TEST-D5DD41AEBE4261C5FBAE-R195-01","status":"NotRun"},{"requirement":"REQ-D5DD41AEBE4261C5FBAE-R221-01","test":"TEST-D5DD41AEBE4261C5FBAE-R221-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"D1 exact key domain and point provider"}
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
approved_design_scopes: ["SDL-K1-local: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-sdl/src/parser/key_lookup.rs

**Proposed Safe Rust source; not implemented.** Owner: sdl. [Document profile](../../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Parse bounded LOOKUP namespace KEY exact atom RETURN VALUE; distinguish literals from typed parameter references.

## Required acceptance
No silent implicit string/index coercion, unknown profile fallback or longer script execution.

## Exact source and dialect boundary (R078)

Accept one scoped lookup grammar and checked placeholder kind syntactically; binder separately verifies key type and authority. An appended delete-like suffix refuses all execution, not only effects after preceding read.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input SDL-K1 tokens and parameter declaration shape; output one inert lookup whose key is Integer, exact Text literal or parameter. Require RETURN VALUE and final EOF. Text "0" stays textual while numeric 0 stays integer; Bytes enters only via typed parameter and NULL has no key-atom route. Collection existence cannot influence the parse verdict.

## Paired interface R091 · J04

[Integration rule J04](../../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j04) · [Counterpart](../../../../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md).

J04 producer for language-api/surface/lookup. Parse the one admitted SDL-K1 lookup shape to EOF, preserve target namespace/key references and requested result role; no recognition of URI paths as store identity. Fixture: one qualified key reference survives intact; trailing unrelated command invalidates entire request, not just its suffix.

## Implementation acceptance R097-LANGUAGE-23

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Parse LOOKUP ratios KEY "one-third" RETURN VALUE; assert a Text atom with exact one-third content, explicit VALUE role and EOF. Change the key token to NULL: assert no admitted key syntax, no lookup candidate and no catalog probe.

## End-to-end schedule R101-L03-2

[Implementation schedule L03](../../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#l03) · [Step 1](../../../../../crates/languages/samueldb-language-api/src/frontend.contract.md#end-to-end-schedule-r101-l03-1) · [Step 3](../../../../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#end-to-end-schedule-r101-l03-3). Documentary acceptance only; not executed.

L03 · Step 2 of 3. Parse the L03 admitted source to exact EOF and preserve ratios, $k and explicit VALUE as one inert lookup. With the profile still enabled, append ; LOOKUP ratios KEY "fallback" RETURN VALUE; assert complete parse refusal and no preparable prefix, object resolution or point-read. Evidence distinguishes an admitted parser's syntax refusal from the prior disabled frontend route.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Use the exact golden lookup shape ratios, parameter $k and result VALUE, under the same qualified K1 profile in both runs. The parser owner must record the accepted syntax and a once-dispatched refusal for appending the second lookup, not confuse that with profile denial before dispatch. Prefix publication, object resolution or point-read activity on failure blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Receive lexer façade tokens only after host selection of SDL-K1. Preserve one logical object, the key's exact literal class or parameter and the explicit RETURN VALUE role through EOF, then provide an inert request to the lookup surface. Missing or unsupported key atom, tail or absent profile stops handoff; never resolve objects or try an alternate key syntax.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

With SDL-K1 selected, LOOKUP ratios KEY $k RETURN VALUE can hand off one inert request. NULL in place of the key or a second appended lookup refuses the whole parse and is not a verified NotFound; no scoped object resolution occurs. Drop partial tokens and restart only with an admitted full statement and current profile, preserving the key class for later authorized binding.

## Master clause reconciliation R119 M39-128

[Pinned master clause M39-128](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2627-L2627) · [Reconciliation register](../../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m39-128). Reviewed-partial; design only, runtime NotRun.

Build only the SDL-K1 syntax side of the key-value adapter: preserve exact Integer or Text literal roles or a typed key parameter and consume RETURN VALUE through EOF. The model binder owns canonical type/codec and scoped absence; the parser cannot inspect a store, coerce key classes or turn unsupported syntax into NotFound.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-K1 requires parser evidence for an explicit key-role class and RETURN VALUE through EOF, plus the KV binder's exact key codec and scoped provider. NULL key or a second lookup accepted as an inert prefix is a release blocker. No K1 entitlement follows from G1-V; disable this native route rather than reinterpreting missing input or using a scan.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use only source-owned tokens and selected SDL-K1 grammar to parse the exact object, key class/reference and VALUE role. Exclude direct KV storage, codec and catalog dependencies here. Invalid atom or incomplete suffix refuses before lookup; the neutral surface and query binder later prove key type and visibility without the parser opening data.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Parse LOOKUP ratios KEY "0" RETURN VALUE as an exact Text atom and explicit VALUE role under selected SDL-K1. Substitute NULL or append a second lookup: refuse syntax, not verified absence or any point read. Retain qualified syntax role, bounded diagnostics and catalogue/provider counts independent of later key binding.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L49: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L11: Exact source and dialect boundary (R078) | Review section |
| Requirements | L43: literal candidate | Review context |
| Invariants | L49: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L6: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L6: literal candidate | Review context |
| Determinism | L61: literal candidate | Review context |
| Resource safety | L53: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R114 | Review section |
| Recovery | L51: Failure decisions R114 | Review section |
| Serialization | L61: literal candidate | Review context |
| Compatibility | L63: Release qualification relevance R123 | Review section |
| Observability | L39: Implementation sign-off evidence R105 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L11: Exact source and dialect boundary (R078) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-D5DD41AEBE4261C5FBAE-BED7DE933A | 39 | evidence_group |
| TEST-D5DD41AEBE4261C5FBAE-0DE88809FB | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Input SDL-K1 tokens and parameter declaration shape; output one inert lookup whose key is Integer, exact Text literal or parameter. Require RETURN VALUE and final EOF. Text "0" stays textual while numeric 0 stays integer; Bytes enters only via typed parameter and NULL has no key-atom route. Collection existence cannot influence the parse verdict. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R127; L74: Use only source-owned tokens and selected SDL-K1 grammar to parse the exact object, key class/reference and VALUE role. Exclude direct KV storage, codec and catalog dependencies here. Invalid atom or incomplete suffix refuses before lookup; the neutral surface and query binder later prove key type and visibility without the parser opening data.; existing IDs TEST-D5DD41AEBE4261C5FBAE-0DE88809FB | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R114; L56: With SDL-K1 selected, LOOKUP ratios KEY $k RETURN VALUE can hand off one inert request. NULL in place of the key or a second appended lookup refuses the whole parse and is not a verified NotFound; no scoped object resolution occurs. Drop partial tokens and restart only with an admitted full statement and current profile, preserving the key class for later authorized binding. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R132; L80: Parse LOOKUP ratios KEY "0" RETURN VALUE as an exact Text atom and explicit VALUE role under selected SDL-K1. Substitute NULL or append a second lookup: refuse syntax, not verified absence or any point read. Retain qualified syntax role, bounded diagnostics and catalogue/provider counts independent of later key binding.; existing IDs TEST-D5DD41AEBE4261C5FBAE-0DE88809FB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Opted-in lookup grammar with typed key syntax and explicit RETURN VALUE ending.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [136-sdl-d1-document-and-hierarchy-profile.md](../../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [lookup.contract.md](../../../samueldb-language-api/src/surface/lookup.contract.md).

### Normative behaviour and paired acceptance

**REQ-D5DD41AEBE4261C5FBAE-R153-01.** MUST distinguish exact integer and quoted text atoms from parameter reference; do not parse text zero as integer zero

**TEST-D5DD41AEBE4261C5FBAE-R153-01 (NotRun; verifies REQ-D5DD41AEBE4261C5FBAE-R153-01).** NotRun: parse Integer zero, quoted zero and a typed key placeholder under selected grammar and compare distinct key tags

**REQ-D5DD41AEBE4261C5FBAE-R153-02.** MUST require RETURN VALUE and complete EOF without exposing a successful prefix when trailing command exists

**TEST-D5DD41AEBE4261C5FBAE-R153-02 (NotRun; verifies REQ-D5DD41AEBE4261C5FBAE-R153-02).** NotRun: append unsupported delete-like suffix to a valid lookup statement and assert no complete lookup result

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Retain the typed lexical atom and parameter reference as different parser outcomes. Consume RETURN VALUE and EOF before returning the neutral lookup shape. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [136-sdl-d1-document-and-hierarchy-profile.md](../../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [422-r091-paired-failure-and-release-review.md](../../../../../docs/implementation/422-r091-paired-failure-and-release-review.md).

**REQ-D5DD41AEBE4261C5FBAE-R193-01.** Retain the typed lexical atom and parameter reference as different parser outcomes; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-D5DD41AEBE4261C5FBAE-R193-01 (NotRun; verifies REQ-D5DD41AEBE4261C5FBAE-R193-01).** A valid exact lookup followed by a second statement is rejected, even if the first key is well typed.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** D1 exact key domain and point provider.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

Use Doc138 exact production: LOOKUP ident KEY key_atom RETURN VALUE [";"] EOF ; key_atom = param | int_lit | string. Pin SDL edition 0.1 and explicit K1 profile; no silent SQL/SDL-Q0 fallback. Existing SDL-0 UTF-8 lexer, ASCII whitespace, ASCII-fold bare identifiers, quoted backticks preserve exact UTF-8 with doubled delimiter, double-quoted string uses doubled quote only. Reject empty/NUL identifiers, comments, script batches or trailing content. Parameter $bare_name is ASCII case sensitive. Tagged INT string accepts optional adjacent ASCII minus and one or more ASCII digits, normalized only by exact owner, no host integer. Literal Text is exact UTF-8, no Unicode normalization; Bytes only typed parameter. No bool/Null/decimal/rational key, naked numeric token, dynamic path, multiget, prefix, WHERE, ORDER/LIMIT, arithmetic, writes or nested expression. One referenced slot or none; host supplies exactly one typed matching argument or none. Duplicate/missing/extra/wrong typed values refuse before point. Parser consumes entire syntax including EOF under scoped source/span/token/work budget; source bytes/token/AST/inert request retained with exact extent/spans and charged backing; privately dispose on refusal. A parameter is a typed host value, never grammar text. Neutral request carries explicit edition/profile, namespace atom and key category with source spans; no authorized descriptor/handle, policy, query execution or runtime result. Binding and executable Get remain downstream. Complete EOF seal is required before releasing one inert lexical candidate; no authority or provider dispatch.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [140-sdl-document-kv-fixtures-and-paths.md](../../../../../docs/implementation/140-sdl-document-kv-fixtures-and-paths.md) · [mod.contract.md](mod.contract.md) · [statement.contract.md](../ast/statement.contract.md) · [lookup.contract.md](../../../samueldb-language-api/src/surface/lookup.contract.md).

**REQ-D5DD41AEBE4261C5FBAE-R194-01.** Parser MUST preserve exact namespace and key kind/span from the complete single K1 production; suffix errors produce no candidate.

**TEST-D5DD41AEBE4261C5FBAE-R194-01 (NotRun; verifies REQ-D5DD41AEBE4261C5FBAE-R194-01).** LOOKUP ratios KEY "one-third" RETURN VALUE; gives one inert lookup. INT "9007199254740993" retains tagged digits. Trailing second command or LIMIT 1 yields no complete candidate and zero point calls.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): SDL-K1-local. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md).

**REQ-D5DD41AEBE4261C5FBAE-R195-01.** Preserve the approved role boundary for SDL-K1-local; do not use its documented handoff to widen the component or assert execution.

**TEST-D5DD41AEBE4261C5FBAE-R195-01 (NotRun; verifies REQ-D5DD41AEBE4261C5FBAE-R195-01).** RV195-APPROVAL-key_lookup.contract.md: verify this exact role against Rev194 scope membership SDL-K1-local; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-D5DD41AEBE4261C5FBAE-R221-01.** Consume entire LOOKUP namespace KEY parameter/tagged INT/string RETURN VALUE [semicolon] EOF on existing SDL scanner under original checked input/work. Contextual K1 keywords do not change existing SDL0 grammar. Reject NUL/empty identifiers via common scanner, wrong atoms, naked numbers, decimal/rational/NULL, malformed tagged integer, comments or trailing statements; no parser fallback. Retain one charged inert request only after whole valid source, with checked cleanup.

**TEST-D5DD41AEBE4261C5FBAE-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.
