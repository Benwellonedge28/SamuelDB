---
document_id: "SDB-DOC-9F5156E08BBA94B804C6"
title: "Merge and CI validation evidence invalidation"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/VALIDATION-REQUALIFY"
contract_level: 1
design_path: "docs/ci-cd/VALIDATION-REQUALIFY.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "2ae6ed5a6540ebe71d98b0e3c51752ec3eddc2572df8f7ae668052cd6c584424"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cc9fbdeb8553c8212a1b3c665571aa8368160864afad7f4e5c2e3ebe0f36e0ed"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Merge and CI validation evidence invalidation

**Revision 139 · design only · NotRun.** These reopening requirements augment the existing controls, cases and logical job boundaries. See the [evidence invalidation policy](INVALIDATION.md) before applying a narrower requalification.

## REQUALIFY-VAL-001

[Control VAL-001](VALIDATION.md#val-001) · [Acceptance case](VALIDATION-CASES.md#case-val-001) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-001). **NotRun.**

- **Change or observation loss:** PR base SHA advances after prior evaluation, producing different integrated commit/tree though submitted head unchanged
- **Stale proof and retained evidence:** Original integrated required-check proof becomes historical for old base/tree; head-only, same diff or reusable fixture cannot satisfy new exact candidate. Prior run provenance retained for comparison only.
- **Minimum reopening evidence:** Re-resolve repository, base, head and evaluated integration commit, verify checkout, regenerate required plan and obtain current-target lane records before aggregator or merge gate may accept.

## REQUALIFY-VAL-002

[Control VAL-002](VALIDATION.md#val-002) · [Acceptance case](VALIDATION-CASES.md#case-val-002) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-002). **NotRun.**

- **Change or observation loss:** Queue group membership/order or base changes and GitHub assigns a different merge-group SHA
- **Stale proof and retained evidence:** Every previous group-scoped verdict is stale for new group; member PR passes may remain explanatory only and old exact group evidence remains valid only at old identity.
- **Minimum reopening evidence:** Observe current group event/checkout and frozen full-group plan, then collect that group's required accepted results at its configured SHA/context; queue completion blocked until current aggregator decision.

## REQUALIFY-VAL-003

[Control VAL-003](VALIDATION.md#val-003) · [Acceptance case](VALIDATION-CASES.md#case-val-003) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-003). **NotRun.**

- **Change or observation loss:** Expected app/source or required-check context registration changes after existing result was posted
- **Stale proof and retained evidence:** Old result attribution is stale for currently protected context even on identical SHA. Preserve old subject/source/conclusion and policy history; shard and manual-dispatch result remain informational.
- **Minimum reopening evidence:** Verify newly configured expected context/source against actual protected policy; obtain an attributable exact current candidate evaluation and check event under new binding. Block gate adoption/merge while source is ambiguous.

## REQUALIFY-VAL-004

[Control VAL-004](VALIDATION.md#val-004) · [Acceptance case](VALIDATION-CASES.md#case-val-004) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-004). **NotRun.**

- **Change or observation loss:** Final aggregator terminal event is lost, canceled or suppressed after some child records finish
- **Stale proof and retained evidence:** Prior child evidence remains reviewable under exact tuple, but does not represent the missing required result; an older aggregator terminal cannot fill it even if labels coincide.
- **Minimum reopening evidence:** Reestablish eligible aggregator outcome for current candidate/plan/attempt with current terminal applicable records and explicit upstream cancellation/exclusion reasons. Pending remains blocked; do not turn suppression into successful no-op.

## REQUALIFY-VAL-005

[Control VAL-005](VALIDATION.md#val-005) · [Acceptance case](VALIDATION-CASES.md#case-val-005) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-005). **NotRun.**

- **Change or observation loss:** Impact registry, changed-path evidence or configured target/profile set changes after plan frozen
- **Stale proof and retained evidence:** Frozen plan digest and assumptions for applicability no longer justify exclusions or old matrix. Keep previous inventory and reason history; old lane passes remain exact old-plan evidence, not approval of new selected scope.
- **Minimum reopening evidence:** Re-evaluate candidate diff/base and ownership using authoritative registry, issue new plan digest/required cases, and collect exact current plan records before aggregator; broaden only to approved safe matrix or block.

## REQUALIFY-VAL-006

[Control VAL-006](VALIDATION.md#val-006) · [Acceptance case](VALIDATION-CASES.md#case-val-006) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-006). **NotRun.**

- **Change or observation loss:** Stage approval changes from documentary-only to implemented target, or source/manifest appears without corresponding stage approval
- **Stale proof and retained evidence:** Old Markdown verification stays historical design evidence; previous Rust NotRun/inapplicable classifications cannot justify newly applicable build/release claims.
- **Minimum reopening evidence:** Confirm reviewed current stage and actual active targets on candidate, reclassify applicable lanes and run/authenticate required target checks. If stage/manifest conflict persists, block readiness and assert no placeholder/runtime approval.

## REQUALIFY-VAL-007

[Control VAL-007](VALIDATION.md#val-007) · [Acceptance case](VALIDATION-CASES.md#case-val-007) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-007). **NotRun.**

- **Change or observation loss:** Exact cross-target executor or approved matrix feature/profile/mode tuple changes
- **Stale proof and retained evidence:** Coverage for that exact execution or compile cell becomes stale; remaining host/default artifacts or previous compile-only results can be reference inputs, not substitute for required runnable target.
- **Minimum reopening evidence:** Re-pin approved target/mode/features and actual runner capability, replan relevant cells and collect separate compiled and executed evidence at current candidate. Required cells remain Incomplete until matched, blocking aggregate.

## REQUALIFY-VAL-008

[Control VAL-008](VALIDATION.md#val-008) · [Acceptance case](VALIDATION-CASES.md#case-val-008) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-008). **NotRun.**

- **Change or observation loss:** Pinned compiler identity, lock/input digest, resolved dependency closure or generated input differs from observed environment
- **Stale proof and retained evidence:** All dependent results from mismatched lane tuple lose evidentiary eligibility; old logs and dependency graphs retained for diagnosis, not patched to new environment after command.
- **Minimum reopening evidence:** Establish exact approved build-input authority and observe matching checkout and environment before rerunning compile and dependent lint/test/fuzz cells. Any missing approved input blocks row prior to aggregate.

## REQUALIFY-VAL-009

[Control VAL-009](VALIDATION.md#val-009) · [Acceptance case](VALIDATION-CASES.md#case-val-009) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-009). **NotRun.**

- **Change or observation loss:** Required lane record or evidence reference is overwritten, disappears, or preserves lane ID with wrong plan/target/attempt
- **Stale proof and retained evidence:** That terminal record is Incomplete/unusable; independent exact matching records remain reviewable for their original subjects, with conflicting/duplicate versions retained in custody.
- **Minimum reopening evidence:** Recover the immutable attributable original (same accepted attempt and exact tuple) or generate an approved matched replacement with observed owner/case evidence. Recompute aggregate without selecting greener duplicate.

## REQUALIFY-VAL-010

[Control VAL-010](VALIDATION.md#val-010) · [Acceptance case](VALIDATION-CASES.md#case-val-010) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-010). **NotRun.**

- **Change or observation loss:** A required control that supplied positive/refusal witness becomes skipped, canceled, unsupported or loses proof
- **Stale proof and retained evidence:** Previous positive aggregate does not represent current required-row vector. Other valid scoped rows remain retained; platform Success for wrapper is not current control evidence.
- **Minimum reopening evidence:** Observe each missing applicable control under exact candidate/plan or establish independently approved inapplicability and reissue plan as needed. Final required-check stays blocked until all accepted records match.

## REQUALIFY-VAL-011

[Control VAL-011](VALIDATION.md#val-011) · [Acceptance case](VALIDATION-CASES.md#case-val-011) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-011). **NotRun.**

- **Change or observation loss:** Rerun arrives after source/base, fixture revision, selected profile or authoritative gate policy changed
- **Stale proof and retained evidence:** Old attempt proves only historical tuple; original failure and reason remain retained. New attempt counter alone cannot carry old green shards or override a stale candidate digest.
- **Minimum reopening evidence:** Issue new resolved candidate/plan and accepted attempt set for changed tuple, collect all applicable required rows at the current candidate SHA with matching checkout and artifacts, then establish exact final aggregator result.

## REQUALIFY-VAL-012

[Control VAL-012](VALIDATION.md#val-012) · [Acceptance case](VALIDATION-CASES.md#case-val-012) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-012). **NotRun.**

- **Change or observation loss:** Formatter version, formatting policy or active/generated Rust source inventory changes
- **Stale proof and retained evidence:** Prior format outcome stale for changed tuple; old diagnostics remain reference, not assurance new selected files still conform.
- **Minimum reopening evidence:** Pin new formatter and source inventory, prove ownership of generated inputs and rerun non-mutating format check for current candidate. Missing required formatter/ownership blocks format gate; no auto-rewrite.

## REQUALIFY-VAL-013

[Control VAL-013](VALIDATION.md#val-013) · [Acceptance case](VALIDATION-CASES.md#case-val-013) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-013). **NotRun.**

- **Change or observation loss:** Compiler/target flags, selected feature set, build/generated input or target inventory changes
- **Stale proof and retained evidence:** Old exact compile attestation stale for affected tuple; host-default compile and previously executed artifacts retained historically, cannot pretend new target compiled.
- **Minimum reopening evidence:** Observe current selected compile closure including build/test/generated inputs, rerun compile checks and refresh downstream runtime/tooling evidence tied to changed binaries. Block downstream dependent lanes until exact artifact identity exists.

## REQUALIFY-VAL-014

[Control VAL-014](VALIDATION.md#val-014) · [Acceptance case](VALIDATION-CASES.md#case-val-014) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-014). **NotRun.**

- **Change or observation loss:** Pinned Clippy version, lint policy, approved exception kind/expiry or selected feature-target closure changes
- **Stale proof and retained evidence:** Previous lint verdict stale for affected named tuple, and old exception review cannot authorize alternate warning in new file/target. Preserve findings for comparison.
- **Minimum reopening evidence:** Verify actual selected inputs and scoped current exceptions, rerun warnings-denied check on exact candidate and capture only approved suppressions. Required check remains blocked for unresolved findings.

## REQUALIFY-VAL-015

[Control VAL-015](VALIDATION.md#val-015) · [Acceptance case](VALIDATION-CASES.md#case-val-015) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-015). **NotRun.**

- **Change or observation loss:** Documentation source title/anchor, public path mapping, exact API target or example feature evidence changes
- **Stale proof and retained evidence:** Prior link/anchor/companion or Rustdoc check no longer covers affected document and target; old accepted rendered docs and examples remain historical only.
- **Minimum reopening evidence:** Revalidate current exact link targets and companion mapping, and run applicable Rustdocs/examples only for approved present target. Missing target evidence remains NotRun, no fabricated behavior claim; block docs lane on broken link or scope.

## REQUALIFY-VAL-016

[Control VAL-016](VALIDATION.md#val-016) · [Acceptance case](VALIDATION-CASES.md#case-val-016) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-016). **NotRun.**

- **Change or observation loss:** Unit-case manifest, harness binary, selector/filter or approved feature config changes
- **Stale proof and retained evidence:** Previous discovery/results do not prove actual expected new cases ran; same counts and prior logs remain reference but no evidence of substituted/missing names.
- **Minimum reopening evidence:** Rediscover exact case IDs for new binary and filter, match required manifest then actually run selected controls under current tuple. Missing case/observer blocks unit result and aggregate.

## REQUALIFY-VAL-017

[Control VAL-017](VALIDATION.md#val-017) · [Acceptance case](VALIDATION-CASES.md#case-val-017) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-017). **NotRun.**

- **Change or observation loss:** Fixture/oracle digest, phase hook, target profile or current scope/authority changes before integration run completes
- **Stale proof and retained evidence:** Previous expected-versus-observed comparison stale for changed case; a still-valid read fixture does not replace a receipt branch, and expected labels do not count as actual reached gate. Preserve original trace/inputs for diagnosis.
- **Minimum reopening evidence:** Freeze new qualified fixture and exact profile, independently re-establish named positive and negative reached observations, effects/refusals and cleanup. Incomplete remains blocked in integration; do not treat reduced fixture or later mode as equivalent.

## REQUALIFY-VAL-018

[Control VAL-018](VALIDATION.md#val-018) · [Acceptance case](VALIDATION-CASES.md#case-val-018) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-018). **NotRun.**

- **Change or observation loss:** Optimization level, debug/release artifact identity or runner architecture changes for an approved runtime row
- **Stale proof and retained evidence:** Old mode/target execution evidence no longer applies; retain compile-only and other-mode runtime results as precisely labelled reference data, no transitive qualification.
- **Minimum reopening evidence:** Build exact changed binary and run named tests in actual approved mode/runner with independently attributable results. Required missing Release or Debug execution blocks the relevant runtime row, not published success from compilation.

## REQUALIFY-VAL-019

[Control VAL-019](VALIDATION.md#val-019) · [Acceptance case](VALIDATION-CASES.md#case-val-019) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-019). **NotRun.**

- **Change or observation loss:** Fuzz harness entrypoint, pinned tool/dependency closure, target features or required synthetic corpus rules change
- **Stale proof and retained evidence:** Previous harness compile eligibility stale for changed closure/target; old smoke trace references old binary and cannot certify new build. Preserve original proof and artifact digest as history.
- **Minimum reopening evidence:** Reverify audited selected harness/target/closure and compile exact admitted artifact with approved tool; bind new artifact to fuzz-smoke plan. No unsafe/native or production-linked fallback when inputs unavailable.

## REQUALIFY-VAL-020

[Control VAL-020](VALIDATION.md#val-020) · [Acceptance case](VALIDATION-CASES.md#case-val-020) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-020). **NotRun.**

- **Change or observation loss:** Smoke seed digest/list, limits or compiled harness digest changes, or observed replay trace vanishes
- **Stale proof and retained evidence:** Old prior bounded run doesn't prove current scope or planned seeds reached; retain earlier synthetic failures/seeds in restricted custody as reference, not a completed smoke row.
- **Minimum reopening evidence:** Re-establish approved harness/seed set/budget and observe controlled bounded replay plus refusal/crash outcomes for each required seed. Keep unrelated larger coverage unqualified; missing reached trace remains Incomplete.

## REQUALIFY-VAL-021

[Control VAL-021](VALIDATION.md#val-021) · [Acceptance case](VALIDATION-CASES.md#case-val-021) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-021). **NotRun.**

- **Change or observation loss:** Producer/consumer release, profile/codec version, expected allowed operation semantics or golden fixture changes in compatibility matrix
- **Stale proof and retained evidence:** Evidence for changed pair is stale even if same transport labels; preserved old exact pair and refusal may illustrate history but cannot certify new pair or altered protected descriptor.
- **Minimum reopening evidence:** Pin decomposed new pair, declared typed/authority semantics and independent goldens; observe owed positive and forbidden cases plus zero unintended effects. Missing required pair remains blocked.

## REQUALIFY-VAL-022

[Control VAL-022](VALIDATION.md#val-022) · [Acceptance case](VALIDATION-CASES.md#case-val-022) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-022). **NotRun.**

- **Change or observation loss:** Artifact bytes, manifest tuple, expected digest, source provenance class or retention availability falls out of binding
- **Stale proof and retained evidence:** Affected artifact loses accepted custody/evidence; still-accessible logs or reproduced docs ZIP may explain but not recover actual run proof of a different attempt. Never relabel simulated/expected as observed.
- **Minimum reopening evidence:** Recover verified immutable original under exact candidate/attempt with provenance checked, or rerun matching case to produce new attributable evidence. Block dependent signoff/aggregation until references resolve and policy permits custody.

## REQUALIFY-VAL-023

[Control VAL-023](VALIDATION.md#val-023) · [Acceptance case](VALIDATION-CASES.md#case-val-023) · [Job handoff](VALIDATION-HANDOFFS.md#handoff-val-023). **NotRun.**

- **Change or observation loss:** Protected branch policy, check context/source, candidate stage, default queue policy or relevant workflow config changes after acceptance review
- **Stale proof and retained evidence:** Previous governance adoption evidence becomes historical for changed config; design and prior exact branch screenshots do not show currently configured gate or failure handling.
- **Minimum reopening evidence:** Observe newly configured exact context/candidate dispositions across docs/source PR and merge-group where used, with relevant missing/stale/fail-closed controls. Independent authorized owner reviews evidence before assuming mandatory gate; no automatic protection changes.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L42: literal candidate | Review context |
| Scope | L41: literal candidate | Review context |
| Ownership | L67: literal candidate | Review context |
| Does not own | L10: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L178: literal candidate | Review context |
| Architecture | L145: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L65: literal candidate | Review context |
| Data model | L73: literal candidate | Review context |
| Interfaces | L65: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L49: literal candidate | Review context |
| Integration | L7: literal candidate | Review context |
| Concurrency | L65: literal candidate | Review context |
| Scalability | L162: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L59: literal candidate | Review context |
| Security | L42: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L81: literal candidate | Review context |
| Reliability | L90: literal candidate | Review context |
| Recovery | L75: literal candidate | Review context |
| Persistence | L9: literal candidate | Review context |
| Serialization | L98: literal candidate | Review context |
| Compatibility | L41: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L26: literal candidate | Review context |
| Observability | L1: Merge and CI validation evidence invalidation | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L26: literal candidate | Review context |
| Testing | L1: Merge and CI validation evidence invalidation | Review section |
| Implementation plan | L7: literal candidate | Review context |
| Acceptance criteria | L1: Merge and CI validation evidence invalidation | Review section |
| Traceability | L10: literal candidate | Review context |
| Design decisions | L19: literal candidate | Review context |
| Risks | L90: literal candidate | Review context |
| Open issues | L7: literal candidate | Review context |
| References | L7: literal candidate | Review context |
| Revision history | L89: literal candidate | Review context |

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
