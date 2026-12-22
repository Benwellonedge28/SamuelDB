---
document_id: "SDB-DOC-D5DD41AEBE4261C5FBAE"
title: "Contract: crates/languages/samueldb-sdl/src/parser/key_lookup.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/parser/key_lookup.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/key_lookup.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/key_lookup.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D5DD41AEBE4261C5FBAE-R153-01","REQ-D5DD41AEBE4261C5FBAE-R153-02"]
test_ids: ["TEST-D5DD41AEBE4261C5FBAE-BED7DE933A","TEST-D5DD41AEBE4261C5FBAE-0DE88809FB","TEST-D5DD41AEBE4261C5FBAE-R153-01","TEST-D5DD41AEBE4261C5FBAE-R153-02"]
referenced_requirement_ids: []
prior_document_sha256: "f9a71c4bc0eb9fa2837312ad1452b7cbf37691c72f0de281d66483f44f15d594"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dbea1ef96d6159665347785ed7f03332d02cc334b11f3f2f2bc6fbdd63cef22f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-D5DD41AEBE4261C5FBAE-0DE88809FB"],"verification":["TEST-D5DD41AEBE4261C5FBAE-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-D5DD41AEBE4261C5FBAE-R153-01","test":"TEST-D5DD41AEBE4261C5FBAE-R153-01","status":"NotRun"},{"requirement":"REQ-D5DD41AEBE4261C5FBAE-R153-02","test":"TEST-D5DD41AEBE4261C5FBAE-R153-02","status":"NotRun"}]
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
