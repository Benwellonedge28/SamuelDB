---
document_id: "SDB-DOC-DE91BC5F8508A44AD7D4"
title: "CI/CD evidence invalidation and reopening policy"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/INVALIDATION"
contract_level: 1
design_path: "docs/ci-cd/INVALIDATION.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DE91BC5F8508A44AD7D4-R166-01"]
test_ids: ["TEST-DE91BC5F8508A44AD7D4-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "f30fc4a1ecef63ec8491dad9a88d3055618d2cbbf4d813060f7830ea190d2821"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7df4758c3b7d8082566198bb8ffe7b56a2effd160a5778edf939a7360b947e4c"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-DE91BC5F8508A44AD7D4-R166-01","test":"TEST-DE91BC5F8508A44AD7D4-R166-01","status":"NotRun"}]
---

# CI/CD evidence invalidation and reopening policy

**Revision 139 · design only · NotRun.** Use this policy with the [job graph](JOB-GRAPH.md), [evidence join](ACCEPTANCE.md) and the [128 per-control decisions](../implementation/470-r139-cicd-evidence-invalidation-and-requalification.md). Historical artifacts can be trustworthy descriptions of a past run without being current proof. Do not delete past evidence to make compliance appear clean, but treat a stale or quarantined record as ineligible for a new decision.

## Bind identities before computing impact

| Identity component | What a change disqualifies |
|---|---|
| Repository, workflow identity/revision, enforcement-policy version and trusted issuer or deployment account | All proofs whose source separation, decision rules or owner identity depend on the previous binding. Re-review the exact enforcement path, not just successful application-test output. |
| Candidate SHA/tree and event/base or merge-group identity | All required results for the changed candidate. Old results remain history even when payloads happen to be byte-identical. Immutable source inputs can be referenced in a new attestation only after current verification; a report from another candidate is not reissued as an executed result. |
| Target, toolchain, lock/pin digests, resolved features, runner trust and generated/linked inputs | Build closure, executed suite and artifact claims depending on that tuple. A changed test harness can invalidate its observations without claiming that a previously published artifact’s bytes changed. |
| Test fixture, independent oracle, accepted failure classification or supported profile revision | Results that rely on the prior observation or oracle. Reconstruct expectation independently; never regenerate a changed expected result solely from the new implementation. |
| Release subject, audience/channel, signing trust and exact publication approval | Eligibility for affected publication and subsequent delivery. Preserve confirmed original release records; do not silently replace bytes, labels, audience or registry state. |
| Environment, base active deployment/schema, approval, health/recovery snapshot, owner fence or exact deployment intent | Affected target preflight, promotion or rollback permission. Past completion does not permit a new mutation. A potentially in-flight effect must be resolved at the original authoritative scope. |

## Compute the minimum safe reopening work

1. **Record the change or observation loss.** Compare independent, typed identity/proof references under the current authority. Missing trustworthy metadata is not equality. Mark the previous decision ineligible and record causes, impacted claims, lanes and downstream consumers; never mutate an original evidence packet. Quarantine when trust may be compromised.
2. **Traverse required producer dependencies.** Invalidate direct consumers that depended on a changed artifact, condition or missing witness; continue to the required check, release or deployment gates that depend on them. A broader control-plane change may require the full applicable plan. An unchanged row can remain eligible only within the exact same approved subject and attempt policy, when all of its inputs, authorities and required dependencies are independently proven unchanged and still current. No result from a previous attempt or different SHA is mixed into a new attempt's required set.
3. **Choose the narrowest truthful new evidence.** Separate rereading a trusted immutable subject, executing a new build/test, re-verifying provenance under new trust, obtaining fresh human approval, and resolving a possibly completed effect. Each solves a different missing fact. An unchanged toolchain blob can be verified again, but is not proof that a test ran. Approval never replaces runtime evidence. If dependency impact is unknown, grow to the complete applicable gate or block; never shrink to a docs-only result.
4. **Reopen only after exact revalidation.** Create a new authorized plan/attempt where required; admit only in-scope outputs. Store the reason for invalidation, evidence lineage, existing receipt custody, required new records, and independently verified successor disposition. Do not alter GitHub state, rescind releases, or trigger retries by virtue of a Markdown change.

## Examples by effect boundary

| Changed fact | What to do next | What must not happen |
|---|---|---|
| Merge-group SHA changes after all PR checks pass | Replan and obtain mandatory check/context evidence for the new group. Keep old PR evidence as history. | No reuse of another group's green status. |
| Same SHA, new dependency advisory invalidates an approved package | Re-evaluate dependency and release qualification under the new reviewed advisory snapshot; preserve original artifact and approvals as historical references. | No “same bytes therefore still releasable” inference. |
| Same package bytes, different proposed registry audience | Revalidate qualifying subject and get fresh exact publication intent; previous authorization cannot cover the new channel. | No publish, move or broader disclosure before approval. |
| Receipt missing after a possible registry write | Resolve the original immutable destination and intent against the authoritative publisher, read-only where possible. Hold before any second attempt. | No guessed failure, version overwrite or duplicate request. |
| Compatible staged target is replaced or the owner fence expires after rollout begins | Keep the exact attempt and custody; observe/reconcile owner state, then obtain an eligible successor plan/approval if further action is justified. | No reported rollback, automatic promotion or alternate target based on runner status. |

This document does not assert expiry scheduling or any GitHub/host/registry configuration. Retention and ownership are governed by the design controls. Platform semantics for required checks remain distinct from this internal proof policy; see the [GitHub required check reference](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L21: literal candidate | Review context |
| Scope | L23: Examples by effect boundary | Review section |
| Ownership | L18: literal candidate | Review context |
| Does not own | L23: Examples by effect boundary | Review section |
| Requirements | L19: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L18: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L19: literal candidate | Review context |
| Data model | L18: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L18: literal candidate | Review context |
| State management | L21: literal candidate | Review context |
| Integration | L18: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L1: CI/CD evidence invalidation and reopening policy | Review section |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L1: CI/CD evidence invalidation and reopening policy | Review section |
| Observability | L1: CI/CD evidence invalidation and reopening policy | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L1: CI/CD evidence invalidation and reopening policy | Review section |
| Testing | L1: CI/CD evidence invalidation and reopening policy | Review section |
| Implementation plan | L20: literal candidate | Review context |
| Acceptance criteria | L1: CI/CD evidence invalidation and reopening policy | Review section |
| Traceability | L18: literal candidate | Review context |
| Design decisions | L18: literal candidate | Review context |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L33: literal candidate | Review context |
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


## Revision 166 — Architecture and owner boundary reconciliation

Design-only integration boundary. This supplement changes no existing profile selection, runtime behavior, dependencies or recorded evidence.

Controlling design references: [JOB-GRAPH.md](JOB-GRAPH.md) · [CONFORMANCE-REQUALIFY.md](CONFORMANCE-REQUALIFY.md) · [RELEASE-REQUALIFY.md](RELEASE-REQUALIFY.md).

**REQ-DE91BC5F8508A44AD7D4-R166-01.** MUST invalidate applicable test evidence when source revision, selected graph, exact toolchain/target, vector oracle or provider basis changes, preserving unrun/skipped/failed statuses separately. Exact unaffected evidence may retain its original scope, not be relabeled as fresh.

**TEST-DE91BC5F8508A44AD7D4-R166-01 (NotRun; verifies REQ-DE91BC5F8508A44AD7D4-R166-01).** NotRun: Only the exact vector oracle changes; prior successful format conformance remains historical, new gate is NotRun, and unrelated previously qualified structural check is not silently rewritten or canceled.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
