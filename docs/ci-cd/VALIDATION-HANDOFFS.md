---
document_id: "SDB-DOC-36BDA79A01D1ED025714"
title: "Merge and CI validation job handoffs"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/VALIDATION-HANDOFFS"
contract_level: 1
design_path: "docs/ci-cd/VALIDATION-HANDOFFS.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "79a5022025dc684eaf8755378098b1b831abe346d39ab35c652bc85d51aa6c2f"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1a7c578605ad3d502eb8e9824bd149e847eafea3a0939d93a67a1fac67007cea"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Merge and CI validation job handoffs

**Revision 138 · design only · NotRun.** Logical responsibilities, not installed job identifiers. See the [job graph and separation rules](JOB-GRAPH.md) before assigning jobs or reusable workflows.

## HANDOFF-VAL-001

[Control VAL-001](VALIDATION.md#val-001) · [Acceptance case](VALIDATION-CASES.md#case-val-001). **NotRun.**

- **Logical owner:** `ci-plan`.
- **Authoritative input:** Configured PR event from workflow entrypoint, protected-base policy from repository owner, and actual immutable checkout identity from source-preparation step
- **Decision and output:** Resolve candidate repository/base/head/integrated tree before impact selection; compare actual checkout with resolved candidate; emit authoritative candidate tuple to ci-required and all lane consumers.
- **Stop and custody:** Wrong or unresolved checkout blocks plan and retains observed versus intended IDs; no lane may tick against proposed head alone.

## HANDOFF-VAL-002

[Control VAL-002](VALIDATION.md#val-002) · [Acceptance case](VALIDATION-CASES.md#case-val-002). **NotRun.**

- **Logical owner:** `ci-plan`.
- **Authoritative input:** Merge-group checks request from configured queue entrypoint, new group SHA/tree from GitHub, and qualified validation policy from repository owner
- **Decision and output:** Bind sole evaluated composite before selecting cases; mark superseded group evidence ineligible; emit group-bound plan and expected check context to ci-required.
- **Stop and custody:** A missing/replaced group stops adjudication for that candidate; previous member PR or group artifacts remain history only and cannot satisfy the new queue request.

## HANDOFF-VAL-003

[Control VAL-003](VALIDATION.md#val-003) · [Acceptance case](VALIDATION-CASES.md#case-val-003). **NotRun.**

- **Logical owner:** `ci-required`.
- **Authoritative input:** Protected required-context registration from repository administrator, expected reporting source and exact evaluated SHA from ci-plan
- **Decision and output:** Verify emitted terminal result and receipt attribution against registration before recording qualifying conclusion; separate stable required context from producer shard status; preserve source and commit identity.
- **Stop and custody:** Wrong/ambiguous context or source is blocked; don't attempt protective rule mutation or substitute another event's green status; retain attribution for reviewer.

## HANDOFF-VAL-004

[Control VAL-004](VALIDATION.md#val-004) · [Acceptance case](VALIDATION-CASES.md#case-val-004). **NotRun.**

- **Logical owner:** `ci-required`.
- **Authoritative input:** Terminal plan or plan-error from ci-plan, raw completion state from each planned lane or platform execution record
- **Decision and output:** Collect even when producers fail/skip/cancel, adjudicate according to booked applicability, and write stable required context with exact blocker and which lanes remain unavailable.
- **Stop and custody:** Platform no-run or missing reporter remains pending/blocked; preserve cancellation/suppression evidence and no synthetic positive to clear the check.

## HANDOFF-VAL-005

[Control VAL-005](VALIDATION.md#val-005) · [Acceptance case](VALIDATION-CASES.md#case-val-005). **NotRun.**

- **Logical owner:** `ci-plan`.
- **Authoritative input:** Verified diff/base/candidate tree from source-preparation, authoritative scope/target registry and design/implementation stage from approved policy
- **Decision and output:** Freeze required case identities, matrix tuples and positive/negative controls before spawning any lane; issue plan digest and documented optional exclusion rationale to ci-required.
- **Stop and custody:** Unknown diff/ownership or incompatible registry is blocked unless plans can safely widen to approved applicable matrix; no downstream lane self-authorizes docs-only skip.

## HANDOFF-VAL-006

[Control VAL-006](VALIDATION.md#val-006) · [Acceptance case](VALIDATION-CASES.md#case-val-006). **NotRun.**

- **Logical owner:** `ci-plan`.
- **Authoritative input:** Explicit approved design stage, source/companion inventory and current manifest-existence witness from stage owner
- **Decision and output:** Classify design-document and artifact checks as applicable, record rust compilation/execution lanes absent or NotRun with reason before issuing plan; emit stage proof binding exact tree.
- **Stop and custody:** No placeholder source or invented minimum Rust run; a missing approved stage decision blocks classification rather than using an empty implementation plan to pass.

## HANDOFF-VAL-007

[Control VAL-007](VALIDATION.md#val-007) · [Acceptance case](VALIDATION-CASES.md#case-val-007). **NotRun.**

- **Logical owner:** `ci-plan`.
- **Authoritative input:** Supported target/mode/profile tuples from build owners and qualified execution environment from runner registry
- **Decision and output:** Issue separate compile and execution cells with explicit mode, expected cases and resource class; retain excluded optional profile reason per row before dispatch.
- **Stop and custody:** Missing execution platform maps to partial plan with blocker even when compile support exists; no host default or weaker feature substitute.

## HANDOFF-VAL-008

[Control VAL-008](VALIDATION.md#val-008) · [Acceptance case](VALIDATION-CASES.md#case-val-008). **NotRun.**

- **Logical owner:** `compile-check`.
- **Authoritative input:** Pinned toolchain/lock/build config and approved resolved closure from build authority; actual checkout/tool observations from runner setup
- **Decision and output:** Validate actual compiler, Cargo, features/target, closure and generated inputs before compile; emit matched environment witness reusable only for that exact plan cell to ci-required.
- **Stop and custody:** Mismatch or unavailable verified input stops invocation/acceptance at that target; do not auto-update lock, fetch replacement inputs or reuse stale generated sources.

## HANDOFF-VAL-009

[Control VAL-009](VALIDATION.md#val-009) · [Acceptance case](VALIDATION-CASES.md#case-val-009). **NotRun.**

- **Logical owner:** `ci-required`.
- **Authoritative input:** Frozen required rows from ci-plan and independently attributable terminal records/evidence references from each lane owner
- **Decision and output:** Join records on exact candidate/tree, plan, case, target/profile and accepted attempt; detect conflicting, missing or duplicate terminals, then emit per-lane assessment with evidence references.
- **Stop and custody:** Reject ambiguous or nonmatching records and retain each version/raw class without selecting greener logs; an unmaterialized evidence artifact leaves Incomplete.

## HANDOFF-VAL-010

[Control VAL-010](VALIDATION.md#val-010) · [Acceptance case](VALIDATION-CASES.md#case-val-010). **NotRun.**

- **Logical owner:** `ci-required`.
- **Authoritative input:** Applicable lane manifest from ci-plan plus evaluated positive/refusal records and reviewed allowed exclusions from legitimate owners
- **Decision and output:** Compute non-green outcome if any required row is failed, incomplete, unsupported or missing; preserve proof of exactly met qualified rows and first actionable blocker with counts.
- **Stop and custody:** No wrapper success, skip or neutral result can clear an unmet mandatory row. Release/result evidence stays blocked until exact applicable controls meet policy.

## HANDOFF-VAL-011

[Control VAL-011](VALIDATION.md#val-011) · [Acceptance case](VALIDATION-CASES.md#case-val-011). **NotRun.**

- **Logical owner:** `ci-plan`.
- **Authoritative input:** Rerun request and original attempt history from workflow controller, current candidate/base/config identity from validated entrypoint
- **Decision and output:** Determine whether tuple is unchanged before selecting rerun rows; assign attempt identity and send explicit carried/inapplicable/invalidated case set to ci-required.
- **Stop and custody:** Changed commit, base, fixture, profile or authoritative policy requires new plan where affected; preserve superseded result and retry reason, never erase failed attempts for green history.

## HANDOFF-VAL-012

[Control VAL-012](VALIDATION.md#val-012) · [Acceptance case](VALIDATION-CASES.md#case-val-012). **NotRun.**

- **Logical owner:** `format-check`.
- **Authoritative input:** Approved formatting tool/version and applicable owned/generated source inventory from compile-check and ci-plan
- **Decision and output:** Check exact files read-only, emit formatter policy/target evidence and bounded differing path list, and reverify evaluated tree unchanged before reporting.
- **Stop and custody:** Observed differences Fail; unavailable generator/tool/manifest is Incomplete. Do not rewrite source or merge unreviewed local formatting.

## HANDOFF-VAL-013

[Control VAL-013](VALIDATION.md#val-013) · [Acceptance case](VALIDATION-CASES.md#case-val-013). **NotRun.**

- **Logical owner:** `compile-check`.
- **Authoritative input:** Selected compile cells from ci-plan and actual pinned environment/closure verification from build authority
- **Decision and output:** Compile approved workspace/all-targets and named extra target/features separately; enumerate what actually compiled including build/test/generated inputs and attach typed evidence per cell.
- **Stop and custody:** Missing expected include/target or compile error blocks that cell; no interpretation of successful compiler output as executed test, safe closure or feature runtime availability.

## HANDOFF-VAL-014

[Control VAL-014](VALIDATION.md#val-014) · [Acceptance case](VALIDATION-CASES.md#case-val-014). **NotRun.**

- **Logical owner:** `clippy-check`.
- **Authoritative input:** Exact compile/environment evidence from compile-check, lint configuration and explicit owner-approved scoped exceptions
- **Decision and output:** Run configured workspace/all-targets check for intended tuple with warnings denied, attribute each finding or valid exception, and retain lint version/digest and bounded output.
- **Stop and custody:** Unapproved warning or omitted target blocks lane. Do not relax lint during rerun or represent lint completion as independent Safe Rust proof.

## HANDOFF-VAL-015

[Control VAL-015](VALIDATION.md#val-015) · [Acceptance case](VALIDATION-CASES.md#case-val-015). **NotRun.**

- **Logical owner:** `docs-check`.
- **Authoritative input:** Evaluated docs/package inventory from ci-plan, approved API target list/companion map and build availability from owner
- **Decision and output:** Validate exact companion ownership, link/anchor resolution and Markdown-only stage rules; add target-qualified public API/docs/examples check only when applicable. Emit distinct documentation and example build/run results.
- **Stop and custody:** Broken links or misleading results block docs check. Unavailable implementation keeps rustdoc or example execution NotRun per stage; no placeholder code or generated pass.

## HANDOFF-VAL-016

[Control VAL-016](VALIDATION.md#val-016) · [Acceptance case](VALIDATION-CASES.md#case-val-016). **NotRun.**

- **Logical owner:** `unit-test`.
- **Authoritative input:** Expected case manifest from owner and compiled exact artifact/target from compile-check
- **Decision and output:** Discover executable case identities before exercising them, compare expected, then report actual per-case result/count under exact runtime tuple and trusted fixture inputs.
- **Stop and custody:** Unexpected zero, missing required case or unobserved outcome is Incomplete/Fail as evidence supports, not pass from shell success. Bounded logs and fixture IDs retained.

## HANDOFF-VAL-017

[Control VAL-017](VALIDATION.md#val-017) · [Acceptance case](VALIDATION-CASES.md#case-val-017). **NotRun.**

- **Logical owner:** `integration-test`.
- **Authoritative input:** Qualified profile/artifact/port evidence from compile-check and owner-approved independent oracle, phase/negative fixture and target plan from ci-plan
- **Decision and output:** Pin input lineage before running, observe named owner controls and expected result/denial independently, emit exact scope and runtime effects without mixing G1-V/D1C/other profile rows.
- **Stop and custody:** Missed hook, unauthorized scope drift or unresolved authority is non-passing with bounded fixture retained. Unsupported optional capability remains explicitly excluded where plan permits.

## HANDOFF-VAL-018

[Control VAL-018](VALIDATION.md#val-018) · [Acceptance case](VALIDATION-CASES.md#case-val-018). **NotRun.**

- **Logical owner:** `integration-test`.
- **Authoritative input:** Separate debug and release runtime row definitions from ci-plan and exact compiled artifacts from compile-check
- **Decision and output:** Check artifact/build mode identity before each execution, measure named cases separately, and return independent result IDs and environment proofs for both modes.
- **Stop and custody:** Missing required release execution is Incomplete even with compile/debug success; preserve compile-only classification and prevent evidence substitution across opt-levels or targets.

## HANDOFF-VAL-019

[Control VAL-019](VALIDATION.md#val-019) · [Acceptance case](VALIDATION-CASES.md#case-val-019). **NotRun.**

- **Logical owner:** `fuzz-compile`.
- **Authoritative input:** Approved harness/target/seed families from fixture owner, qualified selected build and dependency closure from compile-check
- **Decision and output:** Verify exact harness dependencies and offline test-only entry target, compile and emit artifact identity/tool provenance for fuzz-smoke consumption without beginning replay.
- **Stop and custody:** Missing or unqualified harness dependency fails/blocks build as appropriate; do not substitute unsafe/native or production-linked harness, and do not label compile artifact as smoke result.

## HANDOFF-VAL-020

[Control VAL-020](VALIDATION.md#val-020) · [Acceptance case](VALIDATION-CASES.md#case-val-020). **NotRun.**

- **Logical owner:** `fuzz-smoke`.
- **Authoritative input:** Exact qualified harness build from fuzz-compile, bounded deterministic seeds/oracles and work/grant policy from fixture owner
- **Decision and output:** Replay planned cases only in offline synthetic scope; report actual reached seeds, budget, expected/result classes and minimized bounded counterexample IDs separately.
- **Stop and custody:** Missing reached case, no replay or lost execution trace means Incomplete; observed crash/wrong result fails. Retain safe bounded repro custody without reaching connected targets.

## HANDOFF-VAL-021

[Control VAL-021](VALIDATION.md#val-021) · [Acceptance case](VALIDATION-CASES.md#case-val-021). **NotRun.**

- **Logical owner:** `compatibility-check`.
- **Authoritative input:** Approved pairwise producer/consumer format/API/version and authoritative allowed semantics matrix, actual compile/execution tuple and trusted fixture vectors
- **Decision and output:** Validate exact expected accept/refuse and no side effects for each applicable pair, separating exact values, authority and byte evidence before emitting per-pair gates.
- **Stop and custody:** Missing required pair/fingerprint or Unsupported on mandatory positive cell blocks that compatibility claim; no narrowing to display equivalence or widening support to untested pairs.

## HANDOFF-VAL-022

[Control VAL-022](VALIDATION.md#val-022) · [Acceptance case](VALIDATION-CASES.md#case-val-022). **NotRun.**

- **Logical owner:** `ci-required`.
- **Authoritative input:** Content-addressed observed artifacts and provenance metadata emitted by named lane owners, with candidate/attempt accepted by ci-plan
- **Decision and output:** Verify references and provenance kinds against frozen tuple before accepting evidence; preserve redacted bounded diagnostic material and report unavailable artifact status.
- **Stop and custody:** Wrong/missing digest, cross-attempt artifact, lapsed retention or mismatched proof class leaves blocked evidence. Do not copy secrets, mix documentary with observed artifacts, or promise runtime readiness from uploaded ZIP.

## HANDOFF-VAL-023

[Control VAL-023](VALIDATION.md#val-023) · [Acceptance case](VALIDATION-CASES.md#case-val-023). **NotRun.**

- **Logical owner:** `case-review`.
- **Authoritative input:** Approved required-context/ruleset proposal from repository steward and independently observed fixture/control records from ci-required and lane owners
- **Decision and output:** Compare planned versus observed docs, source PR and merge-group where used, including stale, missing, failed and skipped evidence; hand completed review disposition to repository authority, not a config change.
- **Stop and custody:** Missing required scenario or observed fail-closed record blocks adoption recommendation. Keep actual authority/configuration changes out of review job; retain reviewer and exact approved tuple.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L46: literal candidate | Review context |
| Scope | L19: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L21: literal candidate | Review context |
| Requirements | L11: literal candidate | Review context |
| Definitions | L183: literal candidate | Review context |
| Design principles | L129: literal candidate | Review context |
| Invariants | L102: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L172: literal candidate | Review context |
| Data model | L37: literal candidate | Review context |
| Interfaces | L1: Merge and CI validation job handoffs | Review section |
| Behaviour | L11: literal candidate | Review context |
| Algorithms | L11: literal candidate | Review context |
| State management | L37: literal candidate | Review context |
| Integration | L1: Merge and CI validation job handoffs | Review section |
| Concurrency | L73: literal candidate | Review context |
| Scalability | L110: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L181: literal candidate | Review context |
| Resource safety | L38: literal candidate | Review context |
| Security | L46: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L37: literal candidate | Review context |
| Reliability | L102: literal candidate | Review context |
| Recovery | L38: literal candidate | Review context |
| Persistence | L29: literal candidate | Review context |
| Serialization | L108: literal candidate | Review context |
| Compatibility | L64: literal candidate | Review context |
| Extensibility | L47: literal candidate | Review context |
| Configuration | L10: literal candidate | Review context |
| Observability | L20: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L10: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Implementation plan | L1: Merge and CI validation job handoffs | Review section |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L10: literal candidate | Review context |
| Design decisions | L11: literal candidate | Review context |
| Risks | L174: literal candidate | Review context |
| Open issues | L7: literal candidate | Review context |
| References | L7: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
