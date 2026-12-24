---
document_id: "SDB-DOC-CE2A50E43CADAD19E71E"
title: "Contract: crates/samueldb-security/src/policy_expression.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-security/src/policy_expression.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/policy_expression.contract.md"
implementation_path: "crates/samueldb-security/src/policy_expression.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CE2A50E43CADAD19E71E-R153-01","REQ-CE2A50E43CADAD19E71E-R153-02","REQ-CE2A50E43CADAD19E71E-R193-01","REQ-CE2A50E43CADAD19E71E-R195-01","REQ-CE2A50E43CADAD19E71E-R196-01","REQ-CE2A50E43CADAD19E71E-R234-01"]
test_ids: ["TEST-CE2A50E43CADAD19E71E-1A9295C6C6","TEST-CE2A50E43CADAD19E71E-F9947EFA6D","TEST-CE2A50E43CADAD19E71E-R153-01","TEST-CE2A50E43CADAD19E71E-R153-02","TEST-CE2A50E43CADAD19E71E-R193-01","TEST-CE2A50E43CADAD19E71E-R195-01","TEST-CE2A50E43CADAD19E71E-R196-01","TEST-CE2A50E43CADAD19E71E-R234-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "002d4e04ce3d6a9bb8b48f90776fbca53f06c6953ac59621cde2cc4242a29f90"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "59aa692b338fdf076f52cd983f35448e33db8a5ebe0d0eaf3c5c27e8d593fae1"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-CE2A50E43CADAD19E71E-F9947EFA6D"],"verification":["TEST-CE2A50E43CADAD19E71E-F9947EFA6D"]}}
paired_requirement_tests: [{"requirement":"REQ-CE2A50E43CADAD19E71E-R153-01","test":"TEST-CE2A50E43CADAD19E71E-R153-01","status":"NotRun"},{"requirement":"REQ-CE2A50E43CADAD19E71E-R153-02","test":"TEST-CE2A50E43CADAD19E71E-R153-02","status":"NotRun"},{"requirement":"REQ-CE2A50E43CADAD19E71E-R193-01","test":"TEST-CE2A50E43CADAD19E71E-R193-01","status":"NotRun"},{"requirement":"REQ-CE2A50E43CADAD19E71E-R195-01","test":"TEST-CE2A50E43CADAD19E71E-R195-01","status":"NotRun"},{"requirement":"REQ-CE2A50E43CADAD19E71E-R196-01","test":"TEST-CE2A50E43CADAD19E71E-R196-01","status":"NotRun"},{"requirement":"REQ-CE2A50E43CADAD19E71E-R234-01","test":"TEST-CE2A50E43CADAD19E71E-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact expression grammar, operator/type rules, meter and policy decision mapping."}
r195_review: {"disposition":"SEC0-FACT-PROJECTION scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["SEC0-FACT-PROJECTION: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-security/src/policy_expression.rs

**Proposed Safe Rust source, not implemented.** Owner: security. [Profile](../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [Publication fence](../../../docs/implementation/174-auth1-live-revocation-and-publication.md) · [Safe Rust](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Evaluate only typed bounded logical predicates over verified provenance; enforce fail-closed Unknown and unordered deny precedence.

## Required acceptance
A01–A05; never treat caller data as a policy fact.

## Attribute provenance and reclassification (R079)

Compile exact required attribute IDs and type revisions. Explicit absent differs from unavailable. Same name, different identity after registry replacement makes plan stale; no coercion from an unrelated fact.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M20-006](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m20-006).

Freeze policy and typed trusted fact provenance during bind; at publication recheck required freshness for facts that may change. An absent fact is not false or a public permissive default; caller text cannot stand in for identity evidence. Verify a late-expired claim cannot release a buffered protected result using its old decision.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ReadPolicyOperand(compiled typed expression slot, admitted claim provenance, evaluation meter) → typed operand or Unknown/typed failure.** Check named issuer, audience and current generation and charge work before comparison. An exact claim compares without coercion; an identical-looking stale or textual surrogate cannot satisfy the typed predicate. No ambient clock access; release staging after decision or refusal.

## Paired interface R090 · D08

[Integration rule D08](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d08) · [Counterpart](../../../crates/samueldb-security/src/policy.contract.md).

**D08 producer → Security Policy (crates/samueldb-security/src/policy.rs).** Evaluate only proved typed and provenance-bound operands under budget. Return three-valued predicate evidence in the policy's current evaluation scope; absent/expired fact becomes Unknown under that profile, not a convenient False. Dispose private fact values after handoff.

## Implementation acceptance R097-OPS-29

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D29.** Compare exact declared integer attribute 1 and threshold 1 from current verified issuer; equality holds in profile. Replace typed operand with text '1' or same integer from stale issuer, and obtain refused/Unknown according to declared typing/provenance behavior. No implicit coercion or outbound audit of private operand value.

## End-to-end schedule R099-O07-1

[Implementation schedule O07](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o07) · [Step 2](../../../crates/samueldb-security/src/policy.contract.md#end-to-end-schedule-r099-o07-2) · [Step 3](../../../crates/samueldb-security/src/authorization.contract.md#end-to-end-schedule-r099-o07-3). Documentary acceptance only; not executed.

**O07 · Evaluate verified operands.** Read one exact typed claim with proved generation/issuer and compare it to registered rule operand. Positive evidence may establish known predicate; missing required fact is Unknown, not false or least restrictive. Release private operand staging after metered evaluation.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Operand provenance sign-off.** Use independent typed fixture for exact integer comparison and verified issuer/generation context. Replace with same-text value or stale issuer proof and compare expected refusal/Unknown before any allowed decision; no implicit coercion or false match. Release internal operand buffers without printing source claims or affecting owner state.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

**Build handoff:** Resolve every required operand from the approved typed fact source, verify exact kind, provenance and generation, and reserve bounded evaluation before applying qualified policy predicates. Give only inert verified predicate evidence to policy owner. Unknown required facts or unsupported conversions remain Unknown/refused, not false or implicit typed/string equivalence; no ambient host fact lookup.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unverified required operand or unsupported conversion permits neither typed comparison success nor a default false where qualification demands Unknown/refusal. Release bounded expression operands and prevent partial implication of allow. Retry with exact typed pinned source and current issuer evidence; no string coercion or ambient fact substitution.

## Master clause reconciliation R118 M20-006

[Pinned master clause M20-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1060-L1060) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m20-006). Reviewed-partial; design only, runtime NotRun.

Attribute predicates shall compare admitted typed facts with specific fact-source scope and generation. A positive user-controlled label cannot satisfy an issuer-attested claim, nor can a previously verified value remain current after its supporting evidence becomes invalid. Preserve qualified Unknown behavior and distinguish an explicit negative source assertion from unavailable evidence before applying policy.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

**Release relevance:** Optional AUTH1 predicate evidence needs actual typed fact/issuer provenance, bounded evaluation and fail-closed Unknown controls. G1-V exact arithmetic alone is not policy runtime qualification. Unsupported facts/operators may not yield permit; keep affected policy route unavailable or refused, and requalify exact type/context mapping before adding capabilities.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Use typed current fact and metered exact predicate evidence within approved core/types/resource seams, not direct caller language, query execution, clock, networking or remote identity provider imports to fill claims. Unsupported operation or unknown mandatory fact yields existing fail-closed treatment. A syntactic match cannot authorize use of a stale or unproved operand.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**Typed ABAC worksheet.** Evaluate exact typed integer claim 7 against admitted matching predicate and compare to independent scalar oracle; paired inputs use stale issuer-generation proof or text value '7'. Record typed refusal/Unknown at expression owner and verify actual policy owner emits no grant from those controls. Capture proof revision, not underlying sensitive data or unsafe operator behavior.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L31: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L75: Dependency and authority boundary R130 | Review section |
| Requirements | L15: P099 · Contract-level requirement audit (R083) | Review section |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L51: Build prerequisites and handoff R112 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L21: Implementation handoff R088 | Review section |
| Behaviour | L31: literal candidate | Review context |
| Integration | L21: Implementation handoff R088 | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L6: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L31: literal candidate | Review context |
| Security | L1: Contract: crates/samueldb-security/src/policy_expression.rs | Review section |
| Errors | L57: Failure decisions R116 | Review section |
| Recovery | L57: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L69: Release qualification relevance R126 | Review section |
| Observability | L45: Implementation sign-off evidence R107 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L15: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-CE2A50E43CADAD19E71E-1A9295C6C6 | 45 | evidence_group |
| TEST-CE2A50E43CADAD19E71E-F9947EFA6D | 81 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L22–27, Implementation handoff R088; L26: **ReadPolicyOperand(compiled typed expression slot, admitted claim provenance, evaluation meter) → typed operand or Unknown/typed failure.** Check named issuer, audience and current generation and charge work before comparison. An exact claim compares without coercion; an identical-looking stale or textual surrogate cannot satisfy the typed predicate. No ambient clock access; release staging after decision or refusal. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L76–81, Dependency and authority boundary R130; L80: **Dependency/authority guard:** Use typed current fact and metered exact predicate evidence within approved core/types/resource seams, not direct caller language, query execution, clock, networking or remote identity provider imports to fill claims. Unsupported operation or unknown mandatory fact yields existing fail-closed treatment. A syntactic match cannot authorize use of a stale or unproved operand.; existing IDs TEST-CE2A50E43CADAD19E71E-F9947EFA6D | Review applicability and completeness |
| Failure/recovery | L58–63, Failure decisions R116; L62: **Failure decisions:** Unverified required operand or unsupported conversion permits neither typed comparison success nor a default false where qualification demands Unknown/refusal. Release bounded expression operands and prevent partial implication of allow. Retry with exact typed pinned source and current issuer evidence; no string coercion or ambient fact substitution. | Review applicability and completeness |
| Acceptance evidence | L82–88, Implementation evidence packet R132; L86: **Typed ABAC worksheet.** Evaluate exact typed integer claim 7 against admitted matching predicate and compare to independent scalar oracle; paired inputs use stale issuer-generation proof or text value '7'. Record typed refusal/Unknown at expression owner and verify actual policy owner emits no grant from those controls. Capture proof revision, not underlying sensitive data or unsafe operator behavior.; existing IDs TEST-CE2A50E43CADAD19E71E-F9947EFA6D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

ReadPolicyOperand evaluates bounded typed predicates over admitted provenance and pinned generation; returns typed operand/Unknown or failure.

Controlling and related design paths: [policy.contract.md](policy.contract.md) · [principal.contract.md](principal.contract.md).

### Normative behaviour and paired acceptance

**REQ-CE2A50E43CADAD19E71E-R153-01.** Operand validation MUST reject caller-supplied lookalike values that lack required issuer provenance.

**TEST-CE2A50E43CADAD19E71E-R153-01 (NotRun; verifies REQ-CE2A50E43CADAD19E71E-R153-01).** NotRun: Provide textual department claim matching required approved fact but no verified issuer binding; assert Unknown rather than true.

**REQ-CE2A50E43CADAD19E71E-R153-02.** Predicate evaluation MUST preserve exact operand types and charge bounded work before comparison.

**TEST-CE2A50E43CADAD19E71E-R153-02 (NotRun; verifies REQ-CE2A50E43CADAD19E71E-R153-02).** NotRun: Compare exact integer 1 against textual "1" with one-short grant for required comparison; assert no coercive permit or unmetered work.

### Applicability and remaining decisions

Expression does not change deny priority or grant policy interpretation; no ambient time.

**Open before D4:** Exact expression encoding and logical meter implementation remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Resolve each operand from its owner-issued typed/provenanced fact and admitted evaluation context, preserving unknown and explicit invalid as distinct from false. Evaluate only admitted exact predicate semantics within supplied logical budget; expression evaluator does not choose policy's final decision order.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [classification.contract.md](classification.contract.md) · [policy_admin.contract.md](policy_admin.contract.md).

**REQ-CE2A50E43CADAD19E71E-R193-01.** Unknown operand and type mismatch may not coerce into affirmative authorization.

**TEST-CE2A50E43CADAD19E71E-R193-01 (NotRun; verifies REQ-CE2A50E43CADAD19E71E-R193-01).** Compare text '1' and exact Integer 1 under equality rule requiring matching types; fail or unknown as defined by owner predicate, never true; missing issuer fact likewise cannot grant.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact expression grammar, operator/type rules, meter and policy decision mapping..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### SEC0-FACT-PROJECTION selected local contract

Own EqUnsigned/EqBoolean local exact typed comparison under immutable expected issuer/audience/generation/slot and one-unit supplied fixture work allowance. Missing, unverified or mismatched basis ⇒ Unknown; exact observation same type compares true/false. Null or unsupported textual marker/type mismatch ⇒ TypeMismatch (no coercion); zero budget refuses before observation access. Return local PredicateFact only, not authorize, issuer verifier, time or grant. No PEX1 call.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [172-auth1-permission-and-policy-decision.md](../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [173-auth1-row-field-and-plan-obligations.md](../../../docs/implementation/173-auth1-row-field-and-plan-obligations.md) · [09-security-and-crypto-profile.md](../../../docs/implementation/09-security-and-crypto-profile.md) · [classification.contract.md](classification.contract.md) · [masking.contract.md](masking.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-CE2A50E43CADAD19E71E-R195-01.** Exact typed evidence MUST remain three-valued with distinct invalid-type and budget refusal; no caller label becomes Permit.

**TEST-CE2A50E43CADAD19E71E-R195-01 (NotRun; verifies REQ-CE2A50E43CADAD19E71E-R195-01).** Expected issuer1/audience2/gen4/slot9; verified Unsigned(7) EqUnsigned(7) ⇒ KnownTrue; value8⇒KnownFalse; stale gen3 or missing verifier⇒Unknown; TextUnsupported⇒TypeMismatch; zero budget refuses.

**Design handoff disposition:** SEC0-FACT-PROJECTION scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-security/src/policy_expression.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SEC0-FACT-PROJECTION. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-CE2A50E43CADAD19E71E-R196-01.** Preserve exact approved role crates/samueldb-security/src/policy_expression.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-CE2A50E43CADAD19E71E-R196-01 (NotRun; verifies REQ-CE2A50E43CADAD19E71E-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-security/src/policy_expression.contract.md membership and scope SEC0-FACT-PROJECTION with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Sterile exact typed operand comparison

**REQ-CE2A50E43CADAD19E71E-R234-01.** Charge one work unit before inspecting fact; unknown, unverified or stale basis returns Unknown; compare exact Boolean/Unsigned only, Null/text/wrong type distinct TypeMismatch. No real source verification or Permit.

**TEST-CE2A50E43CADAD19E71E-R234-01 (NotRun; verifies REQ-CE2A50E43CADAD19E71E-R234-01).** Typed equality/false/type mismatch, wrong basis Unknown, zero work refuses.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.
