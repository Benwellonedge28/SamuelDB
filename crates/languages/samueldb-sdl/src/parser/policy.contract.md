---
document_id: "SDB-DOC-CAC43CDD391A93730FC6"
title: "Contract: crates/languages/samueldb-sdl/src/parser/policy.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-sdl/src/parser/policy.rs"
contract_level: 4
design_path: "crates/languages/samueldb-sdl/src/parser/policy.contract.md"
implementation_path: "crates/languages/samueldb-sdl/src/parser/policy.rs"
parent_contract: "docs/implementation/crates/sdl.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CAC43CDD391A93730FC6-R153-01","REQ-CAC43CDD391A93730FC6-R153-02"]
test_ids: ["TEST-CAC43CDD391A93730FC6-F7A86C685F","TEST-CAC43CDD391A93730FC6-BED7DE933A","TEST-CAC43CDD391A93730FC6-F64E85B391","TEST-CAC43CDD391A93730FC6-R153-01","TEST-CAC43CDD391A93730FC6-R153-02"]
referenced_requirement_ids: []
prior_document_sha256: "62289822bdab4aa671f741fce21648ff93c35445a54b7885e8b3dbd0c5959a90"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e63c307bab662ae240fea5310f2929de51683409ebdb3fa1291665c7ee426921"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-CAC43CDD391A93730FC6-F64E85B391"],"verification":["TEST-CAC43CDD391A93730FC6-F64E85B391"]}}
paired_requirement_tests: [{"requirement":"REQ-CAC43CDD391A93730FC6-R153-01","test":"TEST-CAC43CDD391A93730FC6-R153-01","status":"NotRun"},{"requirement":"REQ-CAC43CDD391A93730FC6-R153-02","test":"TEST-CAC43CDD391A93730FC6-R153-02","status":"NotRun"}]
---

# Contract: crates/languages/samueldb-sdl/src/parser/policy.rs

**Proposed Safe Rust source, not implemented.** Owner: sdl. [Design](../../../../../docs/implementation/176-sdl-pol1-syntax.md) · [Qualification](../../../../../docs/implementation/189-parallel-profile-qualification-matrix.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Parse native policy candidate to EOF under a pinned edition.

## Acceptance
L01/L03: reject illegal syntax and scopes; no effects.

## Explicit SDL registry and inert syntax (R079)

Parse effect, condition and target as inert explicit categories and require EOF. Unknown or omitted decision grants nothing; a valid policy followed by garbage yields no proposal.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input SDL-POL1 candidate and bounded source span; output inert ordered rules, role/principal and action identities with typed predicate shapes. Require rule separators and reject unregistered effect/action text; no provider calls, policy registry mutation, or candidate activation. Empty allowed rule list is syntax, not permission; a syntactically valid candidate with no administration grant must still be denied.

## Paired interface R091 · J02

[Integration rule J02](../../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j02) · [Counterpart](../../../../../crates/languages/samueldb-language-api/src/surface/policy.contract.md).

J02 producer for language-api/surface/policy. Emit a versioned inert policy form only from a fully admitted grammar and exact EOF; retain named declared rules and ordered syntax without evaluating protected facts or minting decisions. Fixture: valid one-policy syntax goes to binder; extra commands or unsupported effect clauses leave no partial policy request.

## Implementation acceptance R097-LANGUAGE-27

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Parse POLICY view ON main.items { ALLOW ROW_READ TO ROLE main.reader; DENY DELETE_OLD TO ROLE main.reader; }; assert ordered effects, both registered actions and inert target; policy registry calls remain zero. Replace DELETE_OLD with WRITE_ALL: assert unknown action refusal, no completed candidate and no deployment.

## End-to-end schedule R102-L05-1

[Implementation schedule L05](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l05) · [Step 2](../../../../../crates/languages/samueldb-language-api/src/surface/policy.contract.md#end-to-end-schedule-r102-l05-2) · [Step 3](../../../../../crates/languages/samueldb-sdl/src/lowering/write.contract.md#end-to-end-schedule-r102-l05-3). Documentary acceptance only; not executed.

L05 · Step 1 of 3. Parse POLICY editor ON main.items { ALLOW UPDATE_NEW TO ROLE main.writer WHEN NEW.enabled = TRUE; }; only under SDL-POL1. Assert ordered ALLOW/action/role/fact syntax and exact EOF with no policy write. Append a valid SDL-W1 block after the declaration: refuse the whole input, producing neither policy candidate nor mutation.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Compare L05 with the fixed candidate tuple main.items, ordered ALLOW UPDATE_NEW, main.writer and NEW.enabled = TRUE. The parser owner must retain one inert candidate for the baseline and no completed candidate or mutation when a valid separate W1 block is appended. A policy write, prefix acceptance or dispatch to the W1 route blocks sign-off.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Receive same-edition bounded tokens after the host selects SDL-POL1. Build ordered rules, action and subject/fact roles to exact EOF, then pass only an inert declaration to the policy surface; administration resolves stable roles and live authority separately. Invalid action or second command stops the whole candidate; no effect activation or alternate W1 dispatch.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A complete SDL-POL1 UPDATE_NEW declaration may hand off ordered inert action, subject and fact roles. An unknown action or concatenated W1 transaction yields no declaration or write; even valid syntax does not activate policy or reveal protected facts. Retire private parse state and retry only the corrected declaration under its selected profile; later administration independently validates live grants and policy epoch.

## Master clause reconciliation R119 M20-005

[Pinned master clause M20-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1059-L1059) · [Reconciliation register](../../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m20-005). Reviewed-partial; design only, runtime NotRun.

Under separately admitted SDL-POL1, keep a ROLE reference and the named action as syntax until trusted AUTH1 binding resolves role identity and administration independently grants a policy change. The source text cannot create a role membership, impersonate its principal or apply a policy, including when the declaration is syntactically complete.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

SDL-POL1 is contingent on the SDL parser's complete action/role/fact witness and separately qualified AUTH1 administration. Unknown action or appended transaction syntax accepted as a partial declaration blocks release; syntax must never activate policy. G1-V does not enable native policy authoring; leave the route disabled rather than applying the valid-looking prefix.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Build ordered SDL-POL1 syntax from source-bound lexer tokens using the existing language-api, error and resource boundary. No direct security or catalog edge may evaluate facts, resolve roles or activate a policy in parsing. The policy surface receives an inert declaration; AUTH1 and administration independently bind authority. Unknown action or incomplete EOF refuses without a candidate.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Under SDL-POL1 parse POLICY editor ON main.items { ALLOW UPDATE_NEW TO ROLE main.writer WHEN NEW.enabled = TRUE; }; as an inert declaration with explicit NEW fact and exact EOF. Append a valid W1 block or replace UPDATE_NEW with unregistered WRITE_ALL: no policy or mutation AST survives. Retain grammar dispatch, declaration shape and zero policy/transaction effects.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R128 | Review section |
| Requirements | L19: literal candidate | Review context |
| Invariants | L67: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | L19: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R086 | Review section |
| Behaviour | L9: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L19: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L53: literal candidate | Review context |
| Security | L1: Contract: crates/languages/samueldb-sdl/src/parser/policy.rs | Review section |
| Errors | L51: Failure decisions R114 | Review section |
| Recovery | L51: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R123 | Review section |
| Observability | L39: Implementation sign-off evidence R105 | Review section |
| Testing | L8: Acceptance | Review section |
| Acceptance criteria | L8: Acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-CAC43CDD391A93730FC6-F7A86C685F | 8 | evidence_group |
| TEST-CAC43CDD391A93730FC6-BED7DE933A | 39 | evidence_group |
| TEST-CAC43CDD391A93730FC6-F64E85B391 | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/sdl.md](../../../../../docs/implementation/crates/sdl.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Input SDL-POL1 candidate and bounded source span; output inert ordered rules, role/principal and action identities with typed predicate shapes. Require rule separators and reject unregistered effect/action text; no provider calls, policy registry mutation, or candidate activation. Empty allowed rule list is syntax, not permission; a syntactically valid candidate with no administration grant must still be denied. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R128; L74: Build ordered SDL-POL1 syntax from source-bound lexer tokens using the existing language-api, error and resource boundary. No direct security or catalog edge may evaluate facts, resolve roles or activate a policy in parsing. The policy surface receives an inert declaration; AUTH1 and administration independently bind authority. Unknown action or incomplete EOF refuses without a candidate.; existing IDs TEST-CAC43CDD391A93730FC6-F64E85B391 | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R114; L56: A complete SDL-POL1 UPDATE_NEW declaration may hand off ordered inert action, subject and fact roles. An unknown action or concatenated W1 transaction yields no declaration or write; even valid syntax does not activate policy or reveal protected facts. Retire private parse state and retry only the corrected declaration under its selected profile; later administration independently validates live grants and policy epoch. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R131; L80: Under SDL-POL1 parse POLICY editor ON main.items { ALLOW UPDATE_NEW TO ROLE main.writer WHEN NEW.enabled = TRUE; }; as an inert declaration with explicit NEW fact and exact EOF. Append a valid W1 block or replace UPDATE_NEW with unregistered WRITE_ALL: no policy or mutation AST survives. Retain grammar dispatch, declaration shape and zero policy/transaction effects.; existing IDs TEST-CAC43CDD391A93730FC6-F64E85B391 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Pinned POL1 policy syntax creating inert ordered rules and explicit effects.

Controlling and related design paths: [sdl.md](../../../../../docs/implementation/crates/sdl.md) · [176-sdl-pol1-syntax.md](../../../../../docs/implementation/176-sdl-pol1-syntax.md) · [189-parallel-profile-qualification-matrix.md](../../../../../docs/implementation/189-parallel-profile-qualification-matrix.md).

### Normative behaviour and paired acceptance

**REQ-CAC43CDD391A93730FC6-R153-01.** MUST reject unknown rule effect or action before constructing a complete proposal, not supply a default permit or deny

**TEST-CAC43CDD391A93730FC6-R153-01 (NotRun; verifies REQ-CAC43CDD391A93730FC6-R153-01).** NotRun: substitute an unregistered action token into otherwise valid policy rule and assert no complete proposal

**REQ-CAC43CDD391A93730FC6-R153-02.** MUST consume exact policy syntax and keep ordered separators; malformed trailing rule cannot publish earlier candidate

**TEST-CAC43CDD391A93730FC6-R153-02 (NotRun; verifies REQ-CAC43CDD391A93730FC6-R153-02).** NotRun: append incomplete rule to a valid first rule and verify zero activation or accepted partial policy object

### Applicability and remaining decisions

Restricted to the existing sdl owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
