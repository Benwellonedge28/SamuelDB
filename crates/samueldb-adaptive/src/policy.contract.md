---
document_id: "SDB-DOC-C0E7FE2F62C4122F347D"
title: "Rust contract: crates/samueldb-adaptive/src/policy.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-adaptive/src/policy.rs"
contract_level: 4
design_path: "crates/samueldb-adaptive/src/policy.contract.md"
implementation_path: "crates/samueldb-adaptive/src/policy.rs"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C0E7FE2F62C4122F347D-813FFB0E44","REQ-C0E7FE2F62C4122F347D-6D2BA34116","REQ-C0E7FE2F62C4122F347D-R154-01","REQ-C0E7FE2F62C4122F347D-R154-02"]
test_ids: ["TEST-C0E7FE2F62C4122F347D-A2E94225D0","TEST-C0E7FE2F62C4122F347D-74354F9D29","TEST-C0E7FE2F62C4122F347D-431DB88930","TEST-C0E7FE2F62C4122F347D-R154-01","TEST-C0E7FE2F62C4122F347D-R154-02"]
referenced_requirement_ids: ["F52","F74","P099"]
prior_document_sha256: "52a4e4eb657773a61a8b3704593e9a9f2bb9954e43bb3d1bd81f262de2b06f08"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "24f18269a4d5ae7f40b305a64ac4f4bf2cc8ae1bb38efa33a652253eafed10ae"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C0E7FE2F62C4122F347D-813FFB0E44","REQ-C0E7FE2F62C4122F347D-6D2BA34116"],"dependency":["TEST-C0E7FE2F62C4122F347D-431DB88930"],"verification":["TEST-C0E7FE2F62C4122F347D-431DB88930"]}}
paired_requirement_tests: [{"requirement":"REQ-C0E7FE2F62C4122F347D-R154-01","test":"TEST-C0E7FE2F62C4122F347D-R154-01","status":"NotRun"},{"requirement":"REQ-C0E7FE2F62C4122F347D-R154-02","test":"TEST-C0E7FE2F62C4122F347D-R154-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-adaptive/src/policy.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-adaptive/src/policy.rs` · **Owner:** [adaptive authority](../../../docs/implementation/crates/adaptive.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F52](../../../docs/implementation/features/F52.md), [F74](../../../docs/implementation/features/F74.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authenticated principal, resource and governed epoch → decision/scope/exposure or transformation

This file operates inside the adaptive boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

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

## Comparable adaptive trials and bounded decisions (R079)

Scope approval explicitly to trial versus live promotion, expected dependency and policy generation, expiry, maximum resource usage and effect types. Passing a trial is not permission to publish. Overlapping operator action that changes policy makes the old proposal stale regardless of speedup.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M17-012](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m17-012), [M17-015](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m17-015), [M17-018](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m17-018).

Use distinct gates for showing advice, admitting a shadow experiment, and approving actuation. A viewer cannot promote an index or start compaction under a polymorphic operation; revoke between trial and actuation and verify current authority check prevents effects.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input TypedAdviceAction, actor grant and current policy generation; output stage-specific eligibility without owning effects. Independently check observation, private trial and requested actuation privileges, preserving selected semantics and scope, on each boundary. Fixture: report-only role can view admitted advice, not start a trial; a policy advance between trial and adoption forces reauthorization.

## Paired interface R089 · Q12

[Integration rule Q12](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q12) · [Counterpart](../../../crates/samueldb-adaptive/src/rollback.contract.md).

Q12 · Producer for adaptive rollback. Issue/check only separately scoped rollback eligibility against current grants and action kind; require exact owner and switch generation without granting arbitrary reversion or prior snapshot publication. Fixture: viewing original advice does not authorize undo, and a previous rollback grant revoked in current policy fails.

## Paired interface R093 · Q09

[Integration rule Q09](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q09) · [Counterpart](../../../crates/samueldb-adaptive/src/partition_advisor.contract.md).

Q09 controlling consumer for partition advice consideration. Confirm stage-specific policy, immutable proposal identity, current placement policy and owner generation before granting only the selected stage. Fixture: recommendation display is permitted but does not make live split valid; stale routing generation or changed residency gate blocks proposed actuation.

## Implementation acceptance R096-QUERY-25

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C25 same advice different authority. Scoped actor can read approved advisory artifact but production switch requires separately admitted actuation approval. Positive pressure/advice remains displayable; try reusing view grant at actuation gate as control and require unchanged generation and no side effects. Log exact scope/action/generation decision, not private cross-tenant policy context.

## End-to-end schedule R098-Q07-3

[Implementation schedule Q07](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q07) · [Step 1](../../../crates/samueldb-adaptive/src/recommendation.contract.md#end-to-end-schedule-r098-q07-1) · [Step 2](../../../crates/samueldb-adaptive/src/controllers.contract.md#end-to-end-schedule-r098-q07-2). Documentary acceptance only; not executed.

Q07/3 actuation gate. Verify independently approved scoped operation/current generation and successful shadow evidence before allowing existing owner to consider any switch. In fixture with qualified recommendation and even valid trial but only view permission, no switch and no rollback event. Contradictory trial or stale authority remains ineligible; record permit/refusal detached from mutation authority and preserve prior runtime.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Record distinct advisor-view, shadow-trial and production-actuation decisions with actor scope, operation kind, current generation and unchanged target version in denied controls. Independent allowance matrix verifies that valid advice and a successful trial do not grant switch authority. Time-of-check stale authorization, replaying viewer consent for a switch, or a rollback effect from merely displaying advice blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Use governance-supplied current action scope, stage type and generation evidence plus owner approval, not policy from a candidate's own metrics. Verify review/display, trial and adoption independently, returning only stage-qualified scoped disposition; effect owner still decides. Missing action-class match or stale grant refuses, and a recommendation object cannot be accepted as approval or downgrade policy by feature availability.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Approval for visible advice under current action scope allows only approved read-side use; independent successful shadow and maybe valid actuation scope must still match operation and generation. Mismatch refuses prior to switch, retires provisional approval artifacts and preserves runtime. Retry after current action-specific authorization/owner verification, never replaying viewer consent or older-stage approval.

## Master clause reconciliation R118 M17-024

[Pinned master clause M17-024](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L939-L939) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m17-024). Reviewed-partial; design only, runtime NotRun.

Separately bind authorization for observation, displaying advice, shadow work and live adoption to the scoped owner plus operation kind and expected generation. A later stage must recheck current evidence and cannot inherit rights from earlier review or sample access. Changed policy between shadow completion and switch refuses actuation even when semantic parity and performance gain are verified.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later optional governed advisory/shadow/approved actuation boundaries; G1-V local synthetic scoped authorization is required elsewhere but no adaptive entitlement follows. Require separate permission proof per stage, current scope/generation and explicit owner decision for production switch; successful shadow parity is not approval. Disabled behavior remains no trial or mutation under advice, not suppressing baseline release checks.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume current scoped action policy and grant from governance and approved typed identities/evidence carried by allowed interfaces, not candidate recommendations as self-authorizing rules. Adoption and actual mutation remain with owning service, no catalog/transaction dependency. Stale permission or role mismatch blocks next stage rather than reusing successful observation/approval from a different scope or action.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Exercise distinct observation, advice-view, trial and switch capability checks under one scoped synthetic owner. Independent authorization table permits viewing an artifact but not switching on that view grant; then change owner generation after otherwise valid trial and reject stale adoption proof. Retain actual stage decisions, separate owner grant evidence and zero unexpected transition counters; do not equate an advisory explanation with confirmation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L53: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L1: Rust contract: crates/samueldb-adaptive/src/policy.rs | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L91: Release qualification relevance R123 | Review section |
| Observability | L67: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C0E7FE2F62C4122F347D-813FFB0E44 | 12 | requirement_group |
| REQ-C0E7FE2F62C4122F347D-6D2BA34116 | 17 | requirement_group |
| TEST-C0E7FE2F62C4122F347D-A2E94225D0 | 22 | evidence_group |
| TEST-C0E7FE2F62C4122F347D-74354F9D29 | 67 | evidence_group |
| TEST-C0E7FE2F62C4122F347D-431DB88930 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: Input TypedAdviceAction, actor grant and current policy generation; output stage-specific eligibility without owning effects. Independently check observation, private trial and requested actuation privileges, preserving selected semantics and scope, on each boundary. Fixture: report-only role can view admitted advice, not start a trial; a policy advance between trial and adoption forces reauthorization. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Evaluate current scoped policy, purposes and copy/pin constraints before disclosure; validate output scope; existing IDs REQ-C0E7FE2F62C4122F347D-813FFB0E44, REQ-C0E7FE2F62C4122F347D-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R127; L102: Consume current scoped action policy and grant from governance and approved typed identities/evidence carried by allowed interfaces, not candidate recommendations as self-authorizing rules. Adoption and actual mutation remain with owning service, no catalog/transaction dependency. Stale permission or role mismatch blocks next stage rather than reusing successful observation/approval from a different scope or action.; existing IDs TEST-C0E7FE2F62C4122F347D-431DB88930 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R115; L84: Approval for visible advice under current action scope allows only approved read-side use; independent successful shadow and maybe valid actuation scope must still match operation and generation. Mismatch refuses prior to switch, retires provisional approval artifacts and preserves runtime. Retry after current action-specific authorization/owner verification, never replaying viewer consent or older-stage approval. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R135; L108: Exercise distinct observation, advice-view, trial and switch capability checks under one scoped synthetic owner. Independent authorization table permits viewing an artifact but not switching on that view grant; then change owner generation after otherwise valid trial and reject stale adoption proof. Retain actual stage decisions, separate owner grant evidence and zero unexpected transition counters; do not equate an advisory explanation with confirmation.; existing IDs TEST-C0E7FE2F62C4122F347D-431DB88930 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C0E7FE2F62C4122F347D-813FFB0E44, REQ-C0E7FE2F62C4122F347D-6D2BA34116 and existing verification identifiers TEST-C0E7FE2F62C4122F347D-431DB88930 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Current governance grant, scoped action/stage and evidence → policy-qualified advisory boundary. Design boundary, not a verified Rust API.

Controlling and related design paths: [adaptive.md](../../../docs/implementation/crates/adaptive.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [F52.md](../../../docs/implementation/features/F52.md) · [F74.md](../../../docs/implementation/features/F74.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [419-r088-complete-file-implementation-handoff.md](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md).

### Normative behaviour and paired acceptance

**REQ-C0E7FE2F62C4122F347D-R154-01.** MUST check permissions per stage and purpose before accepting or disclosing advice

**TEST-C0E7FE2F62C4122F347D-R154-01 (NotRun; verifies REQ-C0E7FE2F62C4122F347D-R154-01).** A grant for read-only forecast cannot qualify canary or production activation, even for identical resources. (NotRun).

**REQ-C0E7FE2F62C4122F347D-R154-02.** MUST prevent post-revocation exposure and preserve scope-sensitive redaction

**TEST-C0E7FE2F62C4122F347D-R154-02 (NotRun; verifies REQ-C0E7FE2F62C4122F347D-R154-02).** After grant revoked during second batch, no further sensitive cohort detail released; authorized historical anonymous evidence must not disclose hidden row counts. (NotRun).

### Applicability and remaining decisions

Later governed optional stages. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
