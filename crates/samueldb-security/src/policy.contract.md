---
document_id: "SDB-DOC-CC5F5A344E61B7122F9B"
title: "Rust contract: crates/samueldb-security/src/policy.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 251
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-security/src/policy.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/policy.contract.md"
implementation_path: "crates/samueldb-security/src/policy.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CC5F5A344E61B7122F9B-9E73E878F3","REQ-CC5F5A344E61B7122F9B-53D0C7ED15","REQ-CC5F5A344E61B7122F9B-R153-01","REQ-CC5F5A344E61B7122F9B-R153-02","REQ-CC5F5A344E61B7122F9B-R158-01","REQ-CC5F5A344E61B7122F9B-R161-01","REQ-CC5F5A344E61B7122F9B-R215-01","REQ-CC5F5A344E61B7122F9B-R225-01","REQ-CC5F5A344E61B7122F9B-R240-01","REQ-CC5F5A344E61B7122F9B-R242-01","REQ-CC5F5A344E61B7122F9B-R250-01","REQ-CC5F5A344E61B7122F9B-R251-01"]
test_ids: ["TEST-CC5F5A344E61B7122F9B-2B1D6194EB","TEST-CC5F5A344E61B7122F9B-1D8A8BD5B9","TEST-CC5F5A344E61B7122F9B-616AA0FBA3","TEST-CC5F5A344E61B7122F9B-R153-01","TEST-CC5F5A344E61B7122F9B-R153-02","TEST-CC5F5A344E61B7122F9B-R158-01","TEST-CC5F5A344E61B7122F9B-R161-01","TEST-CC5F5A344E61B7122F9B-R215-01","TEST-CC5F5A344E61B7122F9B-R225-01","TEST-CC5F5A344E61B7122F9B-R240-01","TEST-CC5F5A344E61B7122F9B-R242-01","TEST-CC5F5A344E61B7122F9B-R250-01","TEST-CC5F5A344E61B7122F9B-R251-01"]
referenced_requirement_ids: ["F21","F22","F23","F70"]
prior_document_sha256: "bfe250d48c4141496710577c5d3c70d25a689eb31fc55b66043f573e238a68bf"
source_revision: "Rev145"
coverage_status: "R161 D1C-ID1 scoped module reconciliation; D4 design disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "dd3a021354bbb941eeb3e99df528191df9078b3ef84fa9fef8e4e3208a4fd3a8"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-CC5F5A344E61B7122F9B-9E73E878F3","REQ-CC5F5A344E61B7122F9B-53D0C7ED15"],"dependency":["TEST-CC5F5A344E61B7122F9B-616AA0FBA3"],"verification":["TEST-CC5F5A344E61B7122F9B-616AA0FBA3"]}}
paired_requirement_tests: [{"requirement":"REQ-CC5F5A344E61B7122F9B-R153-01","test":"TEST-CC5F5A344E61B7122F9B-R153-01","status":"NotRun"},{"requirement":"REQ-CC5F5A344E61B7122F9B-R153-02","test":"TEST-CC5F5A344E61B7122F9B-R153-02","status":"NotRun"},{"requirement":"REQ-CC5F5A344E61B7122F9B-R158-01","test":"TEST-CC5F5A344E61B7122F9B-R158-01","status":"NotRun"},{"requirement":"REQ-CC5F5A344E61B7122F9B-R161-01","test":"TEST-CC5F5A344E61B7122F9B-R161-01","status":"NotRun"},{"requirement":"REQ-CC5F5A344E61B7122F9B-R215-01","test":"TEST-CC5F5A344E61B7122F9B-R215-01","status":"NotRun"},{"requirement":"REQ-CC5F5A344E61B7122F9B-R225-01","test":"TEST-CC5F5A344E61B7122F9B-R225-01","status":"NotRun"},{"requirement":"REQ-CC5F5A344E61B7122F9B-R240-01","test":"TEST-CC5F5A344E61B7122F9B-R240-01","status":"NotRun"},{"requirement":"REQ-CC5F5A344E61B7122F9B-R242-01","test":"TEST-CC5F5A344E61B7122F9B-R242-01","status":"NotRun"},{"requirement":"REQ-CC5F5A344E61B7122F9B-R250-01","test":"TEST-CC5F5A344E61B7122F9B-R250-01","status":"NotRun"},{"requirement":"REQ-CC5F5A344E61B7122F9B-R251-01","test":"TEST-CC5F5A344E61B7122F9B-R251-01","status":"NotRun"}]
r250_prior_document_sha256: "9e53bc6d8b081f59a98aaea02019d00ddf6ab691c41abcadfa98630c3325cc63"
r251_prior_document_sha256: "c4684bc36c3702deed70212d053fac66149bc9df83533705d00e6cf84bc727dd"
---

# Rust contract: crates/samueldb-security/src/policy.rs

**AUTH1 overlay:** [Policy input and decisions](../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [Query obligations](../../../docs/implementation/173-auth1-row-field-and-plan-obligations.md) · [Revocation gate](../../../docs/implementation/174-auth1-live-revocation-and-publication.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-security/src/policy.rs` · **Owner:** [security authority](../../../docs/implementation/crates/security.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../../docs/implementation/features/F21.md), [F22](../../../docs/implementation/features/F22.md), [F23](../../../docs/implementation/features/F23.md), [F70](../../../docs/implementation/features/F70.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authenticated principal, resource and governed epoch → decision/scope/exposure or transformation

This file operates inside the security boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Evaluate current scoped policy, purposes and copy/pin constraints before disclosure; validate output scope

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PolicyDenied, expired or unsupported; redact existence-sensitive metadata

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Revocation blocks further batches and retained anonymous evidence doesn't leak private row
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Attribute provenance and reclassification (R079)

Policy generation pins verified fact registry. Unavailable referenced fact evaluates under AUTH1 Unknown, not stale cached truth; process through existing conservative policy rules rather than implicit permit.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**EvaluatePolicyDecision(bound operation and subject/object, compiled generation, verified facts) → scoped typed decision.** Validate generation and required claim sources before considering effects; apply the owning profile's fail-closed Unknown and deny precedence. Matching permit and deny yields deny under its qualified semantics regardless of input rule order. Dispose evaluation state without emitting a partial allow if evidence is incomplete.

## Paired interface R090 · D08

[Integration rule D08](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d08) · [Counterpart](../../../crates/samueldb-security/src/policy_expression.contract.md).

**D08 consumer ← Policy Expression (crates/samueldb-security/src/policy_expression.rs).** Require predicate evidence bound to the compiled policy and current subject/object scope before applying deny ordering. Known applicable deny defeats permit; Unknown required facts cannot mint an allow. Release evaluation context after resulting decision rather than exporting raw operands.

## Implementation acceptance R097-OPS-28

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D28.** Under qualified policy semantics run same verified facts against one applicable allow and one applicable deny in opposite listing orders. Decision stays deny; a required unverified fact provides no permit by default. On unsupported policy form refuse before owner context creation. Scope/budget ownership ends on every decision path.

## End-to-end schedule R099-O07-2

[Implementation schedule O07](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o07) · [Step 1](../../../crates/samueldb-security/src/policy_expression.contract.md#end-to-end-schedule-r099-o07-1) · [Step 3](../../../crates/samueldb-security/src/authorization.contract.md#end-to-end-schedule-r099-o07-3). Documentary acceptance only; not executed.

**O07 · Decide under qualified rules.** Evaluate current proven predicates within their exact policy generation; known applicable deny remains deny even with a parallel allow rule. Changed policy generation between evaluation and decision invalidates stale evidence; fail closed without permit and free evaluation resources.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Policy order sign-off.** Evaluate opposite listing orders for applicable deny and allow against a manually derived qualified policy oracle. Both deny without raw rule/value disclosure; stale predicate evidence or Unknown mandatory dependency cannot mint a fallback permit. Independently assert no owner context issued and bounded evaluation memory retired.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

**Build handoff:** Accept pinned typed rules and verified facts/provenance, evaluate qualified AUTH1 semantics before projecting an AuthorizationDecision to the admitting owner. A mutable or unproven required claim cannot yield permit; applicability and deny order are those of the admitted profile, never registration order. Decision output cannot construct administrative approval for its own rule changes.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Required fact Unknown or stale generation cannot result in permit under qualified policy; dispose evaluation state without owner context. A definite applicable deny remains deny independent of evaluation list order under the admitted profile. Retrying must obtain valid current typed evidence rather than assume false, drop restrictions or treat prior authorized permit as current authority.

## Master clause reconciliation R121 M20-009

[Pinned master clause M20-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1063-L1063) · [Reconciliation register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#m20-009). Reviewed-partial; design only, runtime NotRun.

Row policy approval must scope every visible materialized row and every allowed inference supported by the qualified read path. An index count, residual predicate, projection or join cannot reveal rows not admitted by that policy simply because final row projection filters them out. If approved view cannot prove permitted behavior for exact requested shape, refuse rather than expose cardinality or fallback to raw scan.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

**Release relevance:** Governed AUTH1 policy evaluation is a distinct candidate scope; first G1-V local synthetic admission and successful expression execution do not prove it. Need typed freshness/provenance, qualified deny/Unknown semantics and live owner integration controls. Leave unavailable where unqualified, never weaken to order-dependent or missing-fact permits; requalify on vocabulary and rule semantic changes.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Use security-local compiled policy and qualified typed claims through core/types/resource, no direct SDL/parser, governance owner or transaction implementations to define alternate evaluation/admission. Only qualified typed current evidence can decide permitted scope; absent required facts fail closed. Rule decision does not publish schema or reflect a privileged write around the transaction owner.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**AUTH1 decision worksheet.** Build two pinned policy orderings for the same verified mock facts, one true allow and one applicable deny; independently evaluate qualified deny dominance and absence of owner grant. Positive permit-only case yields correctly scoped decision, while unknown mandatory fact yields no permissive path. Retain rule IDs/versions and abstract known/unknown evidence without private attribute values.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L87: Dependency and authority boundary R130 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R112 | Review section |
| Data model | L3: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R088 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L49: literal candidate | Review context |
| Determinism | L43: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L1: Rust contract: crates/samueldb-security/src/policy.rs | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L81: Release qualification relevance R126 | Review section |
| Observability | L57: Implementation sign-off evidence R107 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-CC5F5A344E61B7122F9B-9E73E878F3 | 14 | requirement_group |
| REQ-CC5F5A344E61B7122F9B-53D0C7ED15 | 19 | requirement_group |
| TEST-CC5F5A344E61B7122F9B-2B1D6194EB | 24 | evidence_group |
| TEST-CC5F5A344E61B7122F9B-1D8A8BD5B9 | 57 | evidence_group |
| TEST-CC5F5A344E61B7122F9B-616AA0FBA3 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R088; L38: **EvaluatePolicyDecision(bound operation and subject/object, compiled generation, verified facts) → scoped typed decision.** Validate generation and required claim sources before considering effects; apply the owning profile's fail-closed Unknown and deny precedence. Matching permit and deny yields deny under its qualified semantics regardless of input rule order. Dispose evaluation state without emitting a partial allow if evidence is incomplete. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Evaluate current scoped policy, purposes and copy/pin constraints before disclosure; validate output scope; existing IDs REQ-CC5F5A344E61B7122F9B-9E73E878F3, REQ-CC5F5A344E61B7122F9B-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R130; L92: **Dependency/authority guard:** Use security-local compiled policy and qualified typed claims through core/types/resource, no direct SDL/parser, governance owner or transaction implementations to define alternate evaluation/admission. Only qualified typed current evidence can decide permitted scope; absent required facts fail closed. Rule decision does not publish schema or reflect a privileged write around the transaction owner.; existing IDs TEST-CC5F5A344E61B7122F9B-616AA0FBA3 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R115; L74: **Failure decisions:** Required fact Unknown or stale generation cannot result in permit under qualified policy; dispose evaluation state without owner context. A definite applicable deny remains deny independent of evaluation list order under the admitted profile. Retrying must obtain valid current typed evidence rather than assume false, drop restrictions or treat prior authorized permit as current authority. | Review applicability and completeness |
| Acceptance evidence | L94–100, Implementation evidence packet R132; L98: **AUTH1 decision worksheet.** Build two pinned policy orderings for the same verified mock facts, one true allow and one applicable deny; independently evaluate qualified deny dominance and absence of owner grant. Positive permit-only case yields correctly scoped decision, while unknown mandatory fact yields no permissive path. Retain rule IDs/versions and abstract known/unknown evidence without private attribute values.; existing IDs TEST-CC5F5A344E61B7122F9B-616AA0FBA3 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-CC5F5A344E61B7122F9B-9E73E878F3, REQ-CC5F5A344E61B7122F9B-53D0C7ED15 and existing verification identifiers TEST-CC5F5A344E61B7122F9B-616AA0FBA3 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

EvaluatePolicyDecision consumes bound operation/subject/object and compiled generation plus verified fact evidence; returns scoped typed decision.

Controlling and related design paths: [policy_expression.contract.md](policy_expression.contract.md) · [policy_admin.contract.md](policy_admin.contract.md) · [permission.contract.md](permission.contract.md).

### Normative behaviour and paired acceptance

**REQ-CC5F5A344E61B7122F9B-R153-01.** Applicable deny MUST take precedence over permit under the qualified policy semantics regardless of iteration order.

**TEST-CC5F5A344E61B7122F9B-R153-01 (NotRun; verifies REQ-CC5F5A344E61B7122F9B-R153-01).** NotRun: Evaluate same known permit and known deny across two rule orderings; assert identical deny outcomes and no owner admission.

**REQ-CC5F5A344E61B7122F9B-R153-02.** Required Unknown fact MUST NOT become an allow by treating Unknown as convenient false.

**TEST-CC5F5A344E61B7122F9B-R153-02 (NotRun; verifies REQ-CC5F5A344E61B7122F9B-R153-02).** NotRun: Supply eligible subject with missing required tenant fact; assert refusal/unknown under profile rather than emitted grant.

### Applicability and remaining decisions

Policy decides using expression evidence; mutation and physical release are owned separately.

**Open before D4:** Qualified complete policy semantics and typed decision encoding remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 158 — G1-V semantic reconciliation

G1-V policy branch consumes trusted local synthetic scope evidence bound to exact owner/incarnation and current scope revision, exact requested typed action/reference and live admission fence. It returns permit only for complete known matching scoped permission and admitted local profile; mismatched, missing, stale or unsupported required context cannot yield permit. Do not compile, evaluate or administratively mutate policy expressions, infer issuer facts, access policy_expression/policy_admin/policy_fence, or open hosted providers in this profile. Existing AUTH1 predicates, deny/Unknown rule sets and policy publication semantics remain conditional higher-profile requirements. For first G1-V, current local scope revision and lifecycle check are the owner decision, no automatic role widening or remote update. Authorization uses this scoped evidence and separately gates publication, not a production policy engine.

Controlling design references: [permission.contract.md](permission.contract.md) · [authorization.contract.md](authorization.contract.md) · [lib.contract.md](lib.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-CC5F5A344E61B7122F9B-R158-01.** The G1-V local policy branch MUST reject incomplete or stale scoped context without loading excluded AUTH1 evaluator or treating missing evidence as permit.

**TEST-CC5F5A344E61B7122F9B-R158-01 (NotRun; verifies REQ-CC5F5A344E61B7122F9B-R158-01).** NotRun: Provide matching admitted synthetic context and valid action, expect eligible decision; omit current scope revision or advance fence generation prior to decision, expect Denied and no payload/owner dispatch. Spy excluded policy evaluator/admin/hosted credential constructors, zero calls in all paths.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Within the admitted mode3 synthetic branch, policy0 is the explicitly supplied local scope fact, not a universal default or production authorization policy. Validate exact current admitted instance/root, principal/tenant/action/reference and owner-fence observation; current scope can narrow or deny but does not rewrite persisted reservation/terminal evidence. No policy-expression/admin/fence module, time-derived permissions or cross-mode evidence. Permit result is an inert decision consumed by authorization/owner boundary, not a serialized grant or physical proof.

Controlling design references: [permission.contract.md](permission.contract.md) · [authorization.contract.md](authorization.contract.md) · [principal.contract.md](principal.contract.md) · [context.contract.md](../../samueldb-core/src/context.contract.md).

**REQ-CC5F5A344E61B7122F9B-R161-01.** MUST refuse a missing or mismatched synthetic policy0 scope regardless of candidate capability metadata.

**TEST-CC5F5A344E61B7122F9B-R161-01 (NotRun; verifies REQ-CC5F5A344E61B7122F9B-R161-01).** Proposed NotRun: two abstract policy records share epoch 0 but refer to distinct root/incarnation scope; return nondisclosing refusal for mismatched record, retain prior evidence unchanged.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 215 — Immutable host-only Q0 declaration

**REQ-CC5F5A344E61B7122F9B-R215-01.** LocalPolicy MAY carry optional explicit Q0 field policy in the already admitted synthetic local instance. Default construction leaves it absent; ordinary baseline permissions remain unchanged. `with_q0_fields` carries inert immutable facts only, never enables typed queries or interprets a query/SQL/SDL request, and creates no field-use capability. Validate the optional policy during original host principal binding with the supplied metered grant. Dynamic policy activation, hosted issuer, serialization and live provider authorization are excluded.

**TEST-CC5F5A344E61B7122F9B-R215-01.** Actual standalone fixture exercises a host instance with explicit immutable declaration and a separate ordinary Scan/AllMain instance without one; the latter rejects field preauthorization. Actual policy unit covers malformed duplicate declarations and separation of field roles. No new activation or dynamic policy mechanism; whole Q0 behavior remains NotRun.

This scoped local implementation candidate does not qualify the complete Q0 profile or alter previous source/path/owner decisions. Broad runtime evidence remains NotRun.


## Rev225 selected D1C-ID1 authority prerequisite

REQ-CC5F5A344E61B7122F9B-R225-01: The durable policy MUST preserve exact nonzero principal, logical store and scope, validated object grant list and monotonically revoked in-memory policy object. It does not assert persistence, IAM integration or actual root membership.

TEST-CC5F5A344E61B7122F9B-R225-01: Exercise selected profile and prior independent profiles, including scope mismatch and incomplete/invalid observation controls applicable to this owner. Exact local run evidence is retained separately; full durable integration and physical recovery acceptance remain NotRun.


## Revision 240 — Narrow historical point design boundary

**REQ-CC5F5A344E61B7122F9B-R240-01.** Current historical policy owner binds original immutable source identity/lease and current policy generation through Core gate slot. Existing DurablePolicy revoked AtomicBool is not atomic with query transfer and remains unchanged. Proposed historical typed revoke increments original gate generation/marks denied under same lock as transfer; no callback under lock. Historical archived policy epoch only contextual.

**TEST-CC5F5A344E61B7122F9B-R240-01 (NotRun; verifies REQ-CC5F5A344E61B7122F9B-R240-01).** Deterministic revoke-before-transfer vs transfer-before-revoke, old generation cannot reuse permit; independently current policy root/source/tenant/principal must match; no later revoke undoes transferred result.

Controlling proposal: [Temporal master](../../samueldb-temporal/SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.


## Revision 242 — Historical shared revocation gate design (held)

**REQ-CC5F5A344E61B7122F9B-R242-01.** The existing DurablePolicy revoked AtomicBool is specific to the current mode3 policy. Do not use its check-then-release or archived policy snapshot as historical release authority. Historical policy enrollment must bind immutable after-base-commit scope, immutable object/field rights, exact current Security owner/principal and Core policy slot generation. History-source access, key use, point presence and each field projection are independently default-denied; current Get/Scan grants nothing. HistoricalPrincipal::revoke(&self) is proposed to submit the original noncloneable typed Core HistoryPolicySlot to Core::revoke_historical_policy(&HistoryPolicySlot) -> Result<()>. Core alone checks same gate/root and current generation and serializes one-way revocation, attempt cancellation, lifecycle close, source invalidation and final transfer in its common ordered gate. No Security-owned AtomicBool can independently grant or override this decision. Revocation-first ends pending authorization and refuses transfer; transfer-first preserves the already-owned result but later access requires a new current attempt/slot; stale or foreign slot does not mutate the original gate. Overflow or failed gate/custody qualification fences affected owner and cannot permit output. Ordinary DurablePolicy::revoke retains existing scope; it is not a history revocation operation. If policy ownership intentionally shares an epoch with ordinary current policy in a future adapter, explicit common gate mediation before any positive admission is mandatory; do not silently attach historical rights or rely on two unrelated flags.

**TEST-CC5F5A344E61B7122F9B-R242-01 (NotRun documentary obligation; verifies REQ-CC5F5A344E61B7122F9B-R242-01).** Independent current policy revocation test confirms actual current borrowed authorization refuses after revoke. Future integrated gate test revoke-first vs transfer-first, stale/foreign slot, overflow/poison/fenced retention, no result authorization from old DurablePolicy.

Earlier contract body preserved. Actual local verification evidence is separate; historical integration and production qualifications remain held.

### Rev250 — inert ordinary source-scoped historical policy prerequisite

**REQ-CC5F5A344E61B7122F9B-R250-01.** HistoricalSourceCoordinates are inert borrowed-policy metadata of exact StoreID, DurableScope, original provider and qualification generation, source/extent digest and base frontier. HistoricalReadPolicy validates a prospective current principal label, separate policy revision (contextual, not actual Core epoch), inclusive after-base cut window, original immutable ObjectID, exact nonempty key bytes, unique nonzero allowed immutable FieldIDs and independent historical point rights. No source/lease or ordinary authority can be reconstructed from those values. HistoricalReadRequest carries exact source/policy metadata, cut/catalog epoch, object/key and ordered projected subset; require exact metadata compatibility, catalog epoch not beyond cut, complete rights and unique/nonzero allowed field identities. Charge full known policy and request key/field-list extent and deterministic complete membership/duplicate checks without any provider/catalog/presence lookup; same-shaped denied hidden/absent probes cannot encode existence. No arbitrary semantic cap or new serialization/action IDs; Resource owns operational limit and checked errors. The actual Types/source owners still verify canonical key and descriptor and real physical lease; existing ordinary policy current status alone is never historical permission or co-serialized final transfer.

**TEST-CC5F5A344E61B7122F9B-R250-01 (NotRun documentary obligation).** Ordinary D1C metadata unit tests independent rights eight combinations; wrong store/scope/provider/generation/digest/extent/base, policy revision/cut/catalog epoch/object/key/fields; duplicate/zero/missing field checks; separate primary projection; 101 budget-matched hidden/absent denied metadata comparisons, checked ledger cleanup. No ordinary data/source access inferred.

### Rev251 — exact inert restore scope and independent source/target metadata

**REQ-CC5F5A344E61B7122F9B-R251-01.** Bind original operation ID and expected intent digest, exact explicit InspectArchive / ImportNewStore / RelocateSameStore variant, source StoreID/scope/provider/qualification generation/root/writer, archive and optional extent digest, captured manifest generation/digest, commit/catalog/contextual archived-policy frontiers, outcome digest, allocation high-water, coverage and optional sealed tail digest. Inspect cannot accept destination writer policy. Import binds a distinct proposed target StoreID, distinct root coordinates, scoped provider, optional independently proposed writer, independently expected target catalog epoch and exact separately expected mapping digest; no meaning, actual target epoch, or actual identity mint inferred from digest. Relocation binds same StoreID, same provider identity, different root/writer proposal and expected preceding generation plus full predecessor record digest; checked generation successor, no wrap, no CAS/exclusion inferred from metadata. Unequal root labels alone do not prove physical disjointness, unequal target store label does not prove never-issued identity. Actual Registry/Platform/Backup/Transaction owners must separately qualify these facts. Explicit unknown extent or sealed tail differs from a zero digest.

Bind exact current expected governance generation, retention/erasure fence, lineage, hold-coverage and ordered route digests; archived cut policy epoch is contextual, not current actor permission. Source and target separately constructed role-policy facts bind full same scope and each independent current expected principal/revision and mode-specific rights; mismatched operation, variant, source, target, current scope, governance, actor/revision or missing role refuses. Charge each original metadata role comparison in its own work grant; source mismatch performs no target work, no provider lookup or creation. These facts do not establish actual current source authority, export permission, target creation/import authority, retention continuity or residency. No authority reconstructed from old archive policy, read-only inspection, mapping digest or copied receipt. No caller-supplied Boolean can grant writable I/O. In actual future admission exact original immutable authority/lease and co-serialized current grant/target publication mandatory; unqualified modes remain unavailable.

**TEST-CC5F5A344E61B7122F9B-R251-01 (NotRun documentary obligation).** Exhaustive role-right matrix, independently wrong operation/mode/cut/digest/source/target/actor/revision/governance and map/target-catalog-epoch/preceding record; source-equal import, aliased coordinates, equal writer, wrong relocation store/provider and generation overflow reject; source mismatch leaves target work unchanged; missing destination policy and read-only no-upcast; checked resource and deterministic cleanup. No production authority.

## Rev258 private settlement exact policy

`PrivateSettlementPolicy` is a separately provisioned immutable current target policy with one-way revocation and one successful original binding. The full exact original and successor operations, distinct source and target StoreIDs, target tenant/client/scope revision, explicit original settlement identity, fresh import identity, principal/policy revision, successor provider/generation, complete plan/preimage bytes and expected digest MUST match the independently reviewed current selected scope. Same operation identity with a changed digest is not a fresh successor. Unknown, missing, stale, foreign or revoked facts refuse. Require both explicit rights, no ordinary/source grant conversion. Meter borrowed input extent and comparisons against actual grant, no semantic array-size limit, no allocation. Not physical outcome, Resource settlement, role issuance or policy provider. Test right combinations, replay/rebinding, changed exact labels/bytes including digest-equivalent mutation, stale and revoked, foreign source identity and work refusal.

## Rev259 exact fresh private successor policy

`PrivateExecutionScope` reuses inert exact original settlement scope but separately requires entire retained original canonical record, original provider/generation, independent current successor principal/revision and exact fresh nonreused successor incarnation. Prior source StoreID distinct from fresh target; original operation cannot substitute for next or merely change digest. Validate both complete bytes and typed identities, checked extent/work, no semantic size limit, no allocation or direct physical evidence. `PrivateExecutionPolicy` owner provisions only explicit independent purpose rights, immutable scope and one-way revocation, one binding under genuine successor permit. Wrong original/source/actor/revision/record/plan/next operation or exhausted input refuses; metadata alone cannot grant authority. Future-dispatch rights are inert preconditions until actual independently qualified dispatch exists.

## Rev259 approved actual private dispatch authorization — design only

**REQ-CC5F5A344E61B7122F9B-R259-CONT-01.** Security MUST separately provision and revalidate the actual selected private dispatch right under genuine fresh Core exact dispatch/operation permit bound to the same rooted successor claim/lease/instance/provider and original full exact S4 basis, current independently authorized target principal and policy/scope revision, exact original physical/semantic preimage and immutable verified complete plan/first fresh canonical operation. Distinct admission and dispatch rights stay distinct; R259 prospective BoundPrivateExecutionPolicy check alone cannot grant actual effect. Recheck current independent authorization/revocation against actual exact selected dispatch immediately before first possible physical effect. Wrong/stale/foreign original or new owner, altered plan/request/digest/tenant/scope/window/key, revoked policy, missing right, source, ordinary or settlement-only grant refuses; physical retained evidence cannot mint current policy. Exact original unknown effect must not be used to authorize a replacement operation or release; Security owns only current policy and private authorization, not physical barrier, typed terminal, Resource disposition or Registry transfer.

**TEST-CC5F5A344E61B7122F9B-R259-CONT-01 (NotRun).** Actual genuine future private dispatch permit and separate live current target authorization, revocation/stale/foreign actor/owner, wrong immutable full basis/first exact request and all source/ordinary/settlement-only rights refuse before effect; actual private-only authorization is no ordinary write or semantic receipt. Traceability: [Doc79](../../../docs/implementation/79-d1c-restore-and-promotion.md) REQ-2D0056164B90146D16DB-R259-CONT-02/05/06/07; TEST-2D0056164B90146D16DB-R259-CONT-02/04/05.

## Rev260 current one-use selected dispatch policy

`PrivateExecutionPolicy` keeps an independent one-use actual dispatch binding marker, default-off with selected dispatch feature. MUST require already successful original exact successor binding and separately provisioned live dispatch right before marker transition. Prior S5 prospective check is not this transition. Marker cannot reset, clone authority or bind a second dispatch after revocation or uncertainty. Actual same-origin permit, complete reviewed next operation, principal/scope/role revision, original parent/root and full S4 basis/record are checked by bound principal before actual issuance. Policy does not own physical effect, accounting or durable terminal. Test all four independent right combinations, before binding refusal, one successful actual marker at most and revocation before/after.

## Rev261 current post-row private authorization scope

The independently reviewed private postterminal policy retains inert prior execution scope (original/new rooted identity labels, full immutable plan and settlement record), actual committed row coordinates, complete independently expected recovered physical postimage bytes, independently supplied current recovery principal and policy revision. It checks current rights, exact complete observed scope, charged work and full byte equality. Current recovery and retirement rights are independently granted; retirement requires both. Binding and separate retirement selection are nonreusable markers, and revocation fails closed. Prior dispatch revocation does not change already known terminal identity, nor substitute for current recovery authorization. Physical bytes and typed recovered Catalog/Model evidence remain authoritative elsewhere; these borrowed policy expectations are never proof of replay or resource cleanup. Source rights, foreign scopes, old dispatch authorization and malformed/incomplete expected basis do not grant recovery or retirement.

Acceptance: independently test all four right combinations, pre-binding retirement refusal, repeated binding and retirement refusal, revocation, changed actor/revision/record/committed coordinates/complete bytes, underfunded work. Actual static owner tests must additionally use exact live Core permit, roots, independent Native current observation, typed Catalog/Model proof and actual checked disposal. No future row admission or production claim.

## Rev262 current independently scoped plan disposition

The exact reviewed scope retains inert prior rooted/private execution and recovery metadata, original full source-target mapping/preimage and S4 record, actual known row terminal and independently reviewed complete post-retirement image. Independently reviewed committed and total logical stage counts distinguish all complete from the exact first remaining planned operation. Remaining requires full exact next operation ID, canonical request, transaction, checked continued position/physical ordinal, matching target scope and distinct original operation; complete cannot carry a future operation. The actual retained Transaction plan and independent current Native readback supply observed scope, not caller classification or a digest-only substitute. Use checked charge for complete byte comparison, exact current actor/revision and right for the reviewed classification. Bind once to genuine current post-retired Core permit; wrong roster, actor, revision, source/target, operation, expected bytes, phase, revoked/unknown deny without inventing disposition or releasing original debt. No previous policy transfer, future writer, admission, actual dispatch or PublishImport.

Acceptance includes all complete/remaining right combinations, complete/remaining roster contradictions, wrong current actor/revision, changed observed byte preimage, exact next canonical request/transaction/coordinate mismatch and duplicate binding, prior rights nonconversion and underfunded work. Actual linked owner must verify exact retired root and genuine current independent Native physical observation plus independently retained typed roster, not merely policy metadata.

## Rev263 separately current next-owner authorization

The independently reviewed scope retains prior inert exact Remaining whole-plan classification, original rooted source-target complete basis, prior S4 record and committed physical row terminal, independently expected complete current postimage, and exact first remaining canonical operation/TxID/request/position/ordinal. The separately retained prior exact canonical next-operation record is mandatory. Bind independently reviewed fresh current provider, strictly greater generation and lease incarnation, and explicit new admission actor/revision. Complete, missing next record, original identity reuse, stale or changed scope, actor, physical bytes, exact future preimage, wrong right or revoked current policy refuse. The same provider fingerprint MAY qualify under independently reviewed fresh generation and distinct actual owner. Charge whole observed and expected full comparisons; no arbitrary roster limit. Neither prior current authorization nor previously classified next data establish current fresh qualification. Current exact policy and trusted actual Native/Transaction owner observations are rechecked before a nonserving result; no actual future dispatch, writer, ordinary receipt or publication.

Acceptance: exact Remaining and complete refusal, explicit right, fresh generation/incarnation and same-provider fresh case, exact next canonical request/record and physical scope, changed new actor/revision/owner and previous counts refusal, wrong rights/nonconversion, repeat/revoke and underfunded controls. Actual selected host must additionally prove old/current/fresh roots, independent exact physical and typed owner qualification and current recheck.

## Rev264 independent second private dispatch policy

A separate dispatch policy carries exact previous qualification scope as inert provenance, current independently reviewed principal/revision, whole mapped roster and exact canonical next operation, previous physical image and both records. Verify all bytes and typed identities using charged work; refuse empty actor, changed request/record/physical basis, stale owner generation, denied or revoked right. Bind once during Prepared; one-use dispatch issuance during DispatchPending also rechecks current policy. A known earlier review or qualification is not retroactively rewritten. Unknown or refused outcomes do not infer abort or release.
