---
document_id: "SDB-DOC-CCCF34FFDDF031885788"
title: "Contract: crates/languages/samueldb-language-api/src/surface/policy.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-language-api/src/surface/policy.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/surface/policy.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/surface/policy.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CCCF34FFDDF031885788-R153-01","REQ-CCCF34FFDDF031885788-R153-02"]
test_ids: ["TEST-CCCF34FFDDF031885788-F7A86C685F","TEST-CCCF34FFDDF031885788-521A5466F5","TEST-CCCF34FFDDF031885788-F64E85B391","TEST-CCCF34FFDDF031885788-R153-01","TEST-CCCF34FFDDF031885788-R153-02"]
referenced_requirement_ids: []
prior_document_sha256: "ff9fe8769aeae403de00e06b437bef11254f3319f74de7463396027c4d3e604c"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ffafea6b0afb5d09fe5b3f580a154ae4b272c92022ef1e456b1f35ce578b8b55"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-CCCF34FFDDF031885788-F64E85B391"],"verification":["TEST-CCCF34FFDDF031885788-F64E85B391"]}}
paired_requirement_tests: [{"requirement":"REQ-CCCF34FFDDF031885788-R153-01","test":"TEST-CCCF34FFDDF031885788-R153-01","status":"NotRun"},{"requirement":"REQ-CCCF34FFDDF031885788-R153-02","test":"TEST-CCCF34FFDDF031885788-R153-02","status":"NotRun"}]
---

# Contract: crates/languages/samueldb-language-api/src/surface/policy.rs

**Proposed Safe Rust source, not implemented.** Owner: language-api. [Design](../../../../../docs/implementation/177-sdl-pol1-evaluation-and-auth1.md) · [Qualification](../../../../../docs/implementation/189-parallel-profile-qualification-matrix.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Carry typed unbound policy candidate and explicit dependency references without principal authority.

## Acceptance
L02/L03: typed parameters cannot mint trusted facts.

## Explicit SDL registry and inert syntax (R079)

Keep proposed declaration, stable expected revision and requested activation effect separate. Translation does not rebase. Stale expected generation cannot activate despite syntax and type success.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input inert normalized policy plus exact expected epoch, scope and approved dependency context; output inert administration proposal or typed validation failure. Validate action-specific role use and stable IDs before proposing. Evaluation and applying a policy are separate authorities; an approved static parse cannot mutate live policy. Test a revoked admin between preview and apply and retain prior binding unchanged.

## Paired interface R091 · J02

[Integration rule J02](../../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j02) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/parser/policy.contract.md).

J02 consumer of SDL parser/policy. Verify profile-scoped inert shapes, preserving named roles and ordered expressions; downstream owner must independently authorize policy change. Fixture: syntactically valid rule with an out-of-scope fact may be represented inertly but cannot become a valid decision; an injected Permit token cannot authorize its own application.

## Implementation acceptance R097-LANGUAGE-09

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Accept one typed AUTH1-compatible proposal with ordered rules, administrative context and expected epoch 7; assert it remains inert and the live epoch remains 7 at preview. Advance authority to epoch 8 before applying that proposal: assert stale refusal, epoch 8 unchanged and no implicit rebase or activation.

## End-to-end schedule R102-L05-2

[Implementation schedule L05](../../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l05) · [Step 1](../../../../../crates/languages/samueldb-sdl/src/parser/policy.contract.md#end-to-end-schedule-r102-l05-1) · [Step 3](../../../../../crates/languages/samueldb-sdl/src/lowering/write.contract.md#end-to-end-schedule-r102-l05-3). Documentary acceptance only; not executed.

L05 · Step 2 of 3. Submit the complete L05 syntax with a trusted role reference and expected policy epoch 4 to the inert policy-proposal boundary. Assert proposal roles still carry action UPDATE_NEW and the NEW.enabled fact, but proposal generation leaves live policy/catalog and caller grants unchanged. Revoke administration before apply in the control; the existing state remains unchanged and no write authority follows.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Use a manually defined UPDATE_NEW and NEW.enabled proposal expectation and compare the before/after live epoch-4 policy and grant snapshots for the preview. The policy surface owner must record the proposal plus the independently controlled administrative revocation and denied apply. Any changed live policy, granted write ability or automatic rebasing after denial blocks sign-off.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

The SDL-POL1 parser must produce a complete ordered inert declaration before consuming this boundary. Pair it with exact expected epoch, stable role references and approved dependency context, validate roles, and pass only an inert proposal to policy administration. Missing authority context stops proposal admission; independent administration still owns live authorization and epoch before any activation.

## Failure decisions R112

[Design review rules](../../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

A complete matching SDL-POL1 declaration and expected epoch may produce an inert proposal, not permissions. An otherwise valid proposal with stale expected epoch or revoked admin must not activate or leak protected policy facts. Retire attempt-local proposal state; a separately authorized fresh proposal against the current epoch may proceed, but replaying the old proposal cannot rebase or inherit a former permit.

## Local profile reconciliation R121

[Controlling local design](../../../../../docs/implementation/177-sdl-pol1-evaluation-and-auth1.md) · [Per-file source and profile register](../../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Keep OLD and NEW fact references distinct and action-scoped through typed policy handoff, including UPDATE_OLD versus UPDATE_NEW. Do not rewrite an unavailable fact into Null, false or a live Permit. Qualified AUTH1 binding owns action/fact compatibility and current policy evaluation; the surface neither evaluates protected facts nor authenticates a subject from syntax.

## Release qualification relevance R122

[Named release boundaries](../../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

SDL-POL1 depends on independently qualified AUTH1 and an independently authorized administration boundary; G1-V does not imply native policy declarations. Require inert ordered action/role/fact handoff, stable tenant dependencies and separate live activation authority. If proposal preview or stale epoch can change policy, block the route; leave the feature unregistered while maintaining existing policy enforcement.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Represent the SDL-POL1 subject, action, fact and dependency references using the existing inert neutral port, not a direct security/catalog dependency. Current AUTH1 policy and administration owners resolve role references and authorize activation. If those owners or required scope proofs are unavailable, keep the declaration inert and refuse executable handoff; syntax cannot issue a Permit or role grant.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Use a valid typed SDL-POL1 proposal for UPDATE_NEW with NEW.enabled and expected epoch 4. Preview must leave live epoch and caller grants unchanged; rotate policy or revoke admin before attempted activation and check denial leaves the live state unchanged. Record inert proposal provenance and separate AUTH1/administration decisions; parser text and an apparent Permit are not release evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L19: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R126 | Review section |
| Requirements | L25: literal candidate | Review context |
| Invariants | L55: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R108 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/surface/policy.rs | Review section |
| Behaviour | L19: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L1: Contract: crates/languages/samueldb-language-api/src/surface/policy.rs | Review section |
| Errors | L51: Failure decisions R112 | Review section |
| Recovery | L51: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R122 | Review section |
| Observability | L39: Implementation sign-off evidence R104 | Review section |
| Testing | L8: Acceptance | Review section |
| Acceptance criteria | L8: Acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-CCCF34FFDDF031885788-F7A86C685F | 8 | evidence_group |
| TEST-CCCF34FFDDF031885788-521A5466F5 | 39 | evidence_group |
| TEST-CCCF34FFDDF031885788-F64E85B391 | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: Input inert normalized policy plus exact expected epoch, scope and approved dependency context; output inert administration proposal or typed validation failure. Validate action-specific role use and stable IDs before proposing. Evaluation and applying a policy are separate authorities; an approved static parse cannot mutate live policy. Test a revoked admin between preview and apply and retain prior binding unchanged. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R126; L74: Represent the SDL-POL1 subject, action, fact and dependency references using the existing inert neutral port, not a direct security/catalog dependency. Current AUTH1 policy and administration owners resolve role references and authorize activation. If those owners or required scope proofs are unavailable, keep the declaration inert and refuse executable handoff; syntax cannot issue a Permit or role grant.; existing IDs TEST-CCCF34FFDDF031885788-F64E85B391 | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R112; L56: A complete matching SDL-POL1 declaration and expected epoch may produce an inert proposal, not permissions. An otherwise valid proposal with stale expected epoch or revoked admin must not activate or leak protected policy facts. Retire attempt-local proposal state; a separately authorized fresh proposal against the current epoch may proceed, but replaying the old proposal cannot rebase or inherit a former permit. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R131; L80: Use a valid typed SDL-POL1 proposal for UPDATE_NEW with NEW.enabled and expected epoch 4. Preview must leave live epoch and caller grants unchanged; rotate policy or revoke admin before attempted activation and check denial leaves the live state unchanged. Record inert proposal provenance and separate AUTH1/administration decisions; parser text and an apparent Permit are not release evidence.; existing IDs TEST-CCCF34FFDDF031885788-F64E85B391 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Inert typed policy candidate, revision and untrusted dependency references.

Controlling and related design paths: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [177-sdl-pol1-evaluation-and-auth1.md](../../../../../docs/implementation/177-sdl-pol1-evaluation-and-auth1.md) · [189-parallel-profile-qualification-matrix.md](../../../../../docs/implementation/189-parallel-profile-qualification-matrix.md).

### Normative behaviour and paired acceptance

**REQ-CCCF34FFDDF031885788-R153-01.** MUST preserve expected generation as supplied; do not silently rebase a candidate on newer policy state

**TEST-CCCF34FFDDF031885788-R153-01 (NotRun; verifies REQ-CCCF34FFDDF031885788-R153-01).** NotRun: construct policy candidate at generation 7 with observed generation 8 later; assert original generation remains 7 in the proposal

**REQ-CCCF34FFDDF031885788-R153-02.** MUST separate declaration text from any trusted principal fact or activation status

**TEST-CCCF34FFDDF031885788-R153-02 (NotRun; verifies REQ-CCCF34FFDDF031885788-R153-02).** NotRun: supply policy parameters claiming administrator and assert no trusted authorization field created

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
