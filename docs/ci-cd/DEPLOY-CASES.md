---
document_id: "SDB-DOC-8E1E556726300461249C"
title: "Deployment and rollback acceptance cases"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/DEPLOY-CASES"
contract_level: 1
design_path: "docs/ci-cd/DEPLOY-CASES.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "99da40d2e13ba0ecfaced746607afd8afed875907ff7d4526dfaf67921c97301"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2524448aa0ef6e64dd168bdfb214c1f0145936d4def19b386de2cfa381624915"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Deployment and rollback acceptance cases

**Revision 137 · design only · NotRun.** One documentary acceptance case for each original control. Paired controls use synthetic state and do not involve an actual GitHub run, target, publish channel or credential. Read [evidence custody and inter-workflow cases](ACCEPTANCE.md).

## CASE-DEP-001

[Controlling requirement DEP-001](DEPLOY.md#dep-001). **NotRun.**

- **Paired fixture:** Synthetic candidate A declares digest D1, approved provenance and exact profile R. Negative changes received digest only to D2.
- **Expected observations:** Matching A admits custody evidence but no deployment rights; D2 goes to quarantine with no approval or environment activity.
- **Reviewer evidence:** Retain expected/received digests, custody and quarantine transitions, and zero deployment starts for both cases.

## CASE-DEP-002

[Controlling requirement DEP-002](DEPLOY.md#dep-002). **NotRun.**

- **Paired fixture:** Synthetic first-install state has complete separately issued enablement for target S, administrator policy and approval path. Negative removes only the enablement while preserving a green build.
- **Expected observations:** Positive enables eligibility to request deployment, not an automatic deploy; negative remains disabled, regardless of build success.
- **Reviewer evidence:** Show fake setup transitions, build event and zero credentials, writes or deploy-starts on the disabled path.

## CASE-DEP-003

[Controlling requirement DEP-003](DEPLOY.md#dep-003). **NotRun.**

- **Paired fixture:** Mock target list binds environment S to account A, cluster C, group G and owner O. Negative changes account A to B in the request.
- **Expected observations:** Only exact S/A/C/G/O passes inventory verification. B cannot be inferred or automatically provisioned and refuses before authentication.
- **Reviewer evidence:** Retain expected/actual inventory tuple, no provider sign-in or provisioning calls, and safe denial category.

## CASE-DEP-004

[Controlling requirement DEP-004](DEPLOY.md#dep-004). **NotRun.**

- **Paired fixture:** For candidate D1 and named stage S prepare an independent synthetic stage approval under policy version 4. Negative supplies only the otherwise equivalent production approval.
- **Expected observations:** Only a current stage approval makes S eligible; production evidence does not satisfy staging and no stage execution grant is issued.
- **Reviewer evidence:** Show simulated approval scope/epoch, stage admission decision and zero stage credentials or target mutations for the control.

## CASE-DEP-005

[Controlling requirement DEP-005](DEPLOY.md#dep-005). **NotRun.**

- **Paired fixture:** Pass synthetic stage on digest D1, then add independently approved production plan P on D1. Negative leaves staging success unchanged but removes production approval.
- **Expected observations:** Positive permits production-specific admission checks; negative remains blocked. Neither stage results nor build/release approval substitutes for P authorization.
- **Reviewer evidence:** Retain separate stage and production decisions and zero production identity or mutation on approval absence.

## CASE-DEP-006

[Controlling requirement DEP-006](DEPLOY.md#dep-006). **NotRun.**

- **Paired fixture:** Synthetic attempt requests the stage-only deployment role on S. Negative requests the production deployment role with identical operation and target S.
- **Expected observations:** Stage role may be leased only to that qualified attempt. Production role is denied on S even if its apparent permission is broad enough.
- **Reviewer evidence:** Retain artificial role/scope mapping, scoped issuance and zero target calls using the mismatched principal.

## CASE-DEP-007

[Controlling requirement DEP-007](DEPLOY.md#dep-007). **NotRun.**

- **Paired fixture:** Provide a fake OIDC claim record with expected issuer I, audience A, workload subject W, qualified S context and approved workflow/ref. Negative changes audience to B only.
- **Expected observations:** Positive permits a mock exchange after matching approval; negative yields no credential. Other valid claims cannot repair the audience mismatch.
- **Reviewer evidence:** Review per-claim expected/matched flags and mock exchange counts. No real token, account, provider or credential is used or stored.

## CASE-DEP-008

[Controlling requirement DEP-008](DEPLOY.md#dep-008). **NotRun.**

- **Paired fixture:** The synthetic attempt has a lease expiring at tick 10; compare a scoped action at tick 9 to the otherwise identical action at tick 10.
- **Expected observations:** Before expiry the role may authorize the named operation; at expiry stop all new target calls, not refresh implicitly or reuse credentials on another job.
- **Reviewer evidence:** Retain synthetic lease/clock table, action delegation counts and a non-secret audit preview with no bearer material.

## CASE-DEP-009

[Controlling requirement DEP-009](DEPLOY.md#dep-009). **NotRun.**

- **Paired fixture:** Promote digest D1 signed by expected provenance and bound to approval after staging. Negative presents D2 fetched under the same display tag.
- **Expected observations:** Only D1 proceeds to further approved deploy gates. D2 is refused before target mutation, with no rebuild or mutable-tag fallback.
- **Reviewer evidence:** Record staged/approved/retrieved digests, attestation decision and zero deploy/writer operations for the substitution.

## CASE-DEP-010

[Controlling requirement DEP-010](DEPLOY.md#dep-010). **NotRun.**

- **Paired fixture:** Plan P is approved against target generation g4 and unchanged rollout scope. Negative advances current generation to g5 before execution.
- **Expected observations:** Matching generation permits the planned gated operation; g5 requires a fresh review and cannot silently rebase approval or mutate the target.
- **Reviewer evidence:** Retain approved and observed generations and state, material-change disposition and zero control-side mutations.

## CASE-DEP-011

[Controlling requirement DEP-011](DEPLOY.md#dep-011). **NotRun.**

- **Paired fixture:** In a simulated environment E, attempt A holds an exclusive current deployment fence F. Positive resumes A with F; negative adds competing B with the same observed generation.
- **Expected observations:** Only A can seek execution under F. B waits or refuses, cannot create a second effective lease, and starts zero target operations.
- **Reviewer evidence:** Review independent owner/fence ledger and event trace showing no overlap. No real lease service is used.

## CASE-DEP-012

[Controlling requirement DEP-012](DEPLOY.md#dep-012). **NotRun.**

- **Paired fixture:** A synthetic durable target supplies independently verified exact read/write format compatibility, protected recovery evidence, and its file and directory barrier proofs. Negative removes the directory proof only.
- **Expected observations:** Positive can enter approved durable preflight; negative cannot open or replace the writer and cannot use readable stage files as barrier evidence.
- **Reviewer evidence:** Retain independent compatibility/evidence matrix and zero target writer/routing changes for missing proof.

## CASE-DEP-013

[Controlling requirement DEP-013](DEPLOY.md#dep-013). **NotRun.**

- **Paired fixture:** Use committed synthetic three-member roster A/B/C with independently qualified current responses from A and B. Negative replaces B's qualified response with an equal-looking untrusted advert.
- **Expected observations:** Exact A+B may satisfy the fixture's quorum; A plus advert cannot. Negative halts rollout without changing the serving roster or opening a second writer.
- **Reviewer evidence:** Retain configuration and separately enumerated authorized voters, rejected hint and zero control-side activation.

## CASE-DEP-014

[Controlling requirement DEP-014](DEPLOY.md#dep-014). **NotRun.**

- **Paired fixture:** Proposed coexistence v1/v2 has an independently approved matrix for reads, writes, protocol and role transitions, with rollback guarded. Negative removes mixed-version write compatibility.
- **Expected observations:** Complete matrix may permit approved progression; missing write compatibility blocks it, not downgrade to an undocumented writer or enable irreversible features.
- **Reviewer evidence:** Retain fixture matrix digest, checked allowed capabilities and no writer change/new feature flag for the control.

## CASE-DEP-015

[Controlling requirement DEP-015](DEPLOY.md#dep-015). **NotRun.**

- **Paired fixture:** A one-cohort fake rollout passes health, scoped behavior and resource checks. Negative changes only the initial cohort's functional probe to failure.
- **Expected observations:** Eligible baseline may expand only to the next approved cohort after gates; failed probe halts expansion and cannot report broad production readiness.
- **Reviewer evidence:** Show synthetic cohort membership and gate observations, with no new activation after the failing probe.

## CASE-DEP-016

[Controlling requirement DEP-016](DEPLOY.md#dep-016). **NotRun.**

- **Paired fixture:** A fully copied candidate is private at route epoch 4. Positive adds authoritative promotion decision under current fence; negative lacks that decision with identical bytes/staging health.
- **Expected observations:** Only a known owner decision may advance route and writer. Complete copy alone remains private and cannot serve requests.
- **Reviewer evidence:** Keep independent stage digest and committed route/writer history, recording zero routing changes on the private-only branch.

## CASE-DEP-017

[Controlling requirement DEP-017](DEPLOY.md#dep-017). **NotRun.**

- **Paired fixture:** Cancel before simulated mutation dispatch with private lease L. Positive obtains owner evidence no effects occurred; negative removes that confirmation while keeping dispatch believed absent.
- **Expected observations:** First path can report verified no effect and drain L; second stops safely but withholds certified no-effect until evidence is available. Neither begins a new target call.
- **Reviewer evidence:** Retain cancellation timestamp relative to dispatch, owner's actual proof and cleanup ledger; no external execution is performed.

## CASE-DEP-018

[Controlling requirement DEP-018](DEPLOY.md#dep-018). **NotRun.**

- **Paired fixture:** Simulate application after a target call and drop its reply before cancellation. Positive lookup resolves the original applied decision; negative loses access to that owner's lookup evidence.
- **Expected observations:** First reports prior applied disposition, not reverted. Second retains unresolved original identity, does not resubmit and protects potentially adopted artifacts.
- **Reviewer evidence:** Review independent owner map and client observations, stable request ID and zero replacement attempts/deletions on uncertainty.

## CASE-DEP-019

[Controlling requirement DEP-019](DEPLOY.md#dep-019). **NotRun.**

- **Paired fixture:** An approved reverse plan has old runtime compatibility, fresh fence and verified new-writer receipts 11 and 12. Negative removes preservation evidence for receipt 12.
- **Expected observations:** Complete scenario can enter rollback under the fresh fence; the control blocks before writer switch and retains both necessary histories.
- **Reviewer evidence:** Record independently expected receipt coverage, reverse-plan/fence verification and zero old-writer enablement on the control.

## CASE-DEP-020

[Controlling requirement DEP-020](DEPLOY.md#dep-020). **NotRun.**

- **Paired fixture:** Simulate failed candidate and an otherwise authorized compatible rollback with sufficient qualified quorum. Negative removes one necessary quorum witness while leaving an old image locally available.
- **Expected observations:** Positive may enter verified rollback; negative pauses/escalates and cannot boot that old image or loosen guarantees by default.
- **Reviewer evidence:** Retain equally available artifact, accepted/rejected voter sets and zero new activation in the negative path.

## CASE-DEP-021

[Controlling requirement DEP-021](DEPLOY.md#dep-021). **NotRun.**

- **Paired fixture:** A mock executor exits cleanly. Positive target owner separately confirms approved digest is serving with required current health and authority; negative changes owner evidence to only staged.
- **Expected observations:** Only serving-confirmed path can report deployment completion. The control reports staged or unresolved rather than accepting process exit as readiness.
- **Reviewer evidence:** Retain distinct executor and target observations, exact digest and quorum/owner scope; no real target is operated.

## CASE-DEP-022

[Controlling requirement DEP-022](DEPLOY.md#dep-022). **NotRun.**

- **Paired fixture:** A stopped attempt has expired credential and private stage S. Positive independent owner record proves S unadopted; negative marks it potentially adopted without terminal evidence.
- **Expected observations:** Both revoke/retire the attempt credential. Only proven-private S is cleaned; uncertain S and original operation/provenance evidence remain protected.
- **Reviewer evidence:** Retain synthetic credential-safe audit and ownership/cleanup ledger, including zero unauthorized deletions.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L35: literal candidate | Review context |
| Scope | L9: literal candidate | Review context |
| Ownership | L25: literal candidate | Review context |
| Does not own | L26: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L97: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L57: literal candidate | Review context |
| Interfaces | L18: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L65: literal candidate | Review context |
| State management | L17: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L75: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L121: literal candidate | Review context |
| Security | L35: literal candidate | Review context |
| Privacy | L67: literal candidate | Review context |
| Errors | L122: literal candidate | Review context |
| Reliability | L121: literal candidate | Review context |
| Recovery | L1: Deployment and rollback acceptance cases | Review section |
| Persistence | L97: literal candidate | Review context |
| Serialization | L97: literal candidate | Review context |
| Compatibility | L9: literal candidate | Review context |
| Extensibility | L27: literal candidate | Review context |
| Configuration | L9: literal candidate | Review context |
| Observability | L10: literal candidate | Review context |
| Interoperability | L139: literal candidate | Review context |
| Compliance | L17: literal candidate | Review context |
| Testing | L1: Deployment and rollback acceptance cases | Review section |
| Implementation plan | L17: literal candidate | Review context |
| Acceptance criteria | L1: Deployment and rollback acceptance cases | Review section |
| Traceability | L7: literal candidate | Review context |
| Design decisions | L35: literal candidate | Review context |
| Risks | L121: literal candidate | Review context |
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
