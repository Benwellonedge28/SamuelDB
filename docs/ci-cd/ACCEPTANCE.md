---
document_id: "SDB-DOC-9877D8E91EB5C814D7E8"
title: "CI/CD acceptance evidence and integration cases"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/ACCEPTANCE"
contract_level: 1
design_path: "docs/ci-cd/ACCEPTANCE.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "ad6edfb6ad4df12215e0800d11090c6569461af587e9fcccaa58c107266547e9"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a807ecb91d97cb120a33c6f1b43a56f33df62e04d24427505c9f63ee2aa1c0c0"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# CI/CD acceptance evidence and integration cases

**Revision 137 · design only · all cases NotRun.** These cases define expected behavior of the [workflow topology](PIPELINE.md) and the [128 controlling requirements](../implementation/467-r136-github-workflows-and-cicd-contracts.md). The synthetic values do not describe live accounts, secrets, artifacts, or a working implementation.

## Three records and how to join them

| Record | Minimum input and trust | What a reviewer checks |
|---|---|---|
| Expected execution plan | From reviewed policy and event authority: repository identity, workflow identity/revision, event, candidate tree/commit and base if applicable, phase, target/profile tuples and unique mandatory case/tuple IDs; explicit exclusions and reasons. Record plan identity before any candidate result is accepted. | A planned case cannot be reclassified by a shard that did not run it. Missing diff evidence widens safely or blocks. Cross-compile has no executed-runtime claim. Recomputed expected records use the same reviewed policy and pinned event. |
| Observed job evidence | Run and attempt, independently identified runner/job, exact evaluated checkout and tuple, expected-plan binding, fixture and oracle identities, reached milestones, typed result, artifact digests and sanitized owner observations. A candidate-authored report is evidence input, not authority about its identity or completion. | Compare the exact set of planned and observed mandatory tuple IDs and validate each binding. Do not join by check name, display version, mutable ref, or green process alone. Expected plan is immutable; cancellation or new source invalidates acceptance where required. |
| Effect receipt | Trusted publisher or deployment owner for one effect; binds approved scoped intent, immutable subject, destination, attempt, observed owner milestone, and independently verified outcome or unresolved status. | An effect gate is separate from CI qualification. Preserve an unresolved original operation; no new effect until reconciliation allows it. Read-back is independent of a caller's local “sent” message. |

These are semantic fields, not a workflow API or frozen wire format. Missing and unsupported mandatory inputs block. A negative control needs a trusted observation that the protected boundary was reached or not invoked as specified; missing logs do not prove absence. Design-only D0 evidence never satisfies implementation, host durability, publication, or deployment proof. Test suites backed by disposable doubles can qualify the decision logic exposed to those doubles, not a real external authority or host. A policy-controlled rerun creates a new evidence attempt rather than patching a prior report. Refer to [GitHub required-check troubleshooting](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks) for the platform merge behavior; SamuelDB's internal gate has stricter evidence requirements.

## Eight cross-workflow acceptance cases

| ID / boundary | Positive and changed negative stimulus | Required observation and retained evidence |
|---|---|---|
| JOIN-01 · D0 to merge | Exact docs-only snapshot submits a complete scoped plan and check; change one file from design content to a tracked build input without changing the claimed plan. | Only the first can pass D0. Reclassify/block the second, never reuse the old D0 determination. Keep the trusted change classification, planned check scope and observed emitted context. |
| JOIN-02 · PR to merge queue | Build qualified evidence for synthetic merge-group candidate G; replace the evidence subject with an approved member PR head H. | H must not satisfy G. No success from the aggregate for wrong SHA. Retain expected/actual checkout tuples and independent event reference. |
| JOIN-03 · toolchain to profile result | Exact locked G1-V build and matching native runtime run; change the evidence to an otherwise identical cross-compiled-only target without runtime execution. | Accept the executed G1-V claim only for its native target. Cross-compilation may establish build evidence but cannot supply a G1-V executed test claim. Keep graph snapshot, target, execution type and result custody separate. |
| JOIN-04 · trust to gate report | Trusted gate receives an inert well-formed scoped job record matching independent run metadata; vary the origin of an otherwise convincing artifact to a different job. | First may be accepted as evidence. Negative makes the affected mandatory result incomplete or refused; neither branch executes the artifact. Keep origin check, parse/validation and authorized dispatch observations. |
| JOIN-05 · green check to release | Protected release request attaches matching independently verified same-commit release evidence; change to only an earlier green PR record. | Negative never earns release eligibility and never reaches signing or publication. Keep expected subject, source of test proof, and read-only authorization decision. |
| JOIN-06 · signing to publication | Approved audience and digest match independently verified signed subject; change intended channel after approval without changing bytes. | Signature stays valid but the publication authorization does not. Keep the approved intent and observed channel mismatch; the destination receives no publisher call. |
| JOIN-07 · publication to production | Published artifact has matching immutable digest, exact environment approval and healthy safety prerequisites; vary approval to a different staged environment. | Only exact production approval and independent prerequisites can reach deployment authorization. Keep environment/approval bindings, artifact digest and independent credential/target mutation call counts. |
| JOIN-08 · rollback after ambiguous effect | Failure occurs before mutation in a provisioned test double; move failure injection after a possible target pointer change and withhold definitive readback. | Pre-effect branch may clean up its own staging. Ambiguous branch records original unresolved intent, blocks blind retry or automatic rollback, and does not declare original or replacement active. Keep milestones and readback result; owner reconciliation precedes next effect. |

## Future qualification sequence

1. In a designated fixture repository or local policy harness, exercise D0, candidate-identity rules and the required-check aggregator. Do not configure branch protection against a check that has never been observed on the intended events.
2. Qualify the real target and the actual build closure independently of policy fixtures, then record G1-V outcomes from the exact build. Keep optional features and recovery providers out until they have their own qualifying evidence.
3. Rehearse candidate verification and publication decisions with inert custody fixtures before requesting any real settings changes, signing authority, registry publication, or deployment. Once approved, exercise exact environment loss/rollback conditions under separate scope. The existence of these worksheets authorizes no operation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L31: literal candidate | Review context |
| Scope | L32: literal candidate | Review context |
| Ownership | L13: literal candidate | Review context |
| Does not own | L13: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L13: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L31: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L15: Eight cross-workflow acceptance cases | Review section |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L1: CI/CD acceptance evidence and integration cases | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L32: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L13: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L31: literal candidate | Review context |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L13: literal candidate | Review context |
| Extensibility | L28: Future qualification sequence | Review section |
| Configuration | L13: literal candidate | Review context |
| Observability | L1: CI/CD acceptance evidence and integration cases | Review section |
| Interoperability | L13: literal candidate | Review context |
| Compliance | L13: literal candidate | Review context |
| Testing | L1: CI/CD acceptance evidence and integration cases | Review section |
| Implementation plan | L15: Eight cross-workflow acceptance cases | Review section |
| Acceptance criteria | L1: CI/CD acceptance evidence and integration cases | Review section |
| Traceability | L13: literal candidate | Review context |
| Design decisions | L13: literal candidate | Review context |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L13: literal candidate | Review context |
| References | L13: literal candidate | Review context |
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
| Acceptance evidence | L16–28, Eight cross-workflow acceptance cases; L18: &#124; ID / boundary &#124; Positive and changed negative stimulus &#124; Required observation and retained evidence &#124; | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
