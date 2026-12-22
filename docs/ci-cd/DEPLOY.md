---
document_id: "SDB-DOC-F4432B81D80A12726728"
title: "Controlled delivery, deployment and rollback"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/DEPLOY"
contract_level: 1
design_path: "docs/ci-cd/DEPLOY.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "196298884c97b029138d767f6e1fcc1e977683f3e0913e2d492bff68dd90f5d0"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "022a46d2ff3dc1b9b29df7560edd85e9c7de9a2cdcb8d90c7f73f46f114179fd"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Controlled delivery, deployment and rollback

**Revision 136 · design only · NotRun.** Scope: proposed deploy.yml, disabled by default. These are contract requirements for future workflow implementation, not executable job definitions. See [workflow topology](PIPELINE.md) for events, required check ownership, and enablement order.

Platform references: [GitHub OIDC](https://docs.github.com/en/actions/concepts/security/openid-connect) · [GitHub deployment environments](https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments).

## DEP-001

**Release custody only.**

- **Input:** Candidate created and offered to deployment intake
- **Required behavior:** Accept only immutable artifact identity, approved provenance and the exact release-profile handoff; acceptance transfers evidence, not permission to deploy.
- **Evidence or refusal:** Missing custody or differing digest leaves the candidate quarantined; record expected and received identifiers.

## DEP-002

**Disabled by default.**

- **Input:** New installation, first build or restored pipeline configuration
- **Required behavior:** Keep delivery execution disabled until a qualified environment binding, administrator-defined policy and explicit approval path exist. A completed build must not trigger a first deployment.
- **Evidence or refusal:** Control observes zero environment changes, runtime credentials and deploy starts after an ordinary build.

## DEP-003

**Target inventory.**

- **Input:** Named deployment target requested
- **Required behavior:** Verify exact environment identity, owner, account/endpoint, intended cluster/group and approved role bindings against explicit configuration; no guessed hosted accounts, default environments or auto-provisioning.
- **Evidence or refusal:** Missing or conflicting target refuses before authentication; retain redacted resolved-target evidence.

## DEP-004

**Stage approval.**

- **Input:** Candidate eligible for a named staging environment
- **Required behavior:** Require a staging-specific approval of exact artifact, target, profile and deployment plan under the staging environment's policy before issuing execution scope.
- **Evidence or refusal:** Production approval or build verification cannot satisfy staging; log owning approval and actual target without secrets.

## DEP-005

**Production approval.**

- **Input:** Staging results and a production deployment request exist
- **Required behavior:** Require separate production approval pinned to the exact same promotion artifact and a current production plan. Passing staging is only an input to review and cannot authorize production itself.
- **Evidence or refusal:** Unapproved promotion yields no production identity or mutation; retain independent stage and prod dispositions.

## DEP-006

**Segregated deployment identity.**

- **Input:** An authorized deployment attempt requests identity
- **Required behavior:** Use only the approved deployment role for that environment, distinct from build, artifact publication, staging/prod peers and application runtime. Keep each role limited to this intended operation scope.
- **Evidence or refusal:** Cross-environment or unrelated-role attempt is denied before a target call; retain role binding and denial category.

## DEP-007

**Oidc claim binding.**

- **Input:** Deployment requests a short-lived role credential via configured OIDC
- **Required behavior:** Verify configured issuer, exact audience, authorized workload identity/subject, environment and permitted ref or workflow conditions before exchanging. OIDC token possession alone is not approval.
- **Evidence or refusal:** Wrong issuer/audience/subject/environment or missing current approval yields no credentials; record verification outcome without raw tokens.

## DEP-008

**Short lived credential custody.**

- **Input:** A role credential is issued to a qualified attempt
- **Required behavior:** Restrict its audience, TTL and use to the attempted target and operation; never persist it in artifacts, diagnostic logs or downstream jobs. Revalidate scope/expiry before further changes.
- **Evidence or refusal:** Expired/revoked credentials stop new calls; retain safe issuance/expiry metadata, not bearer values.

## DEP-009

**Artifact binding.**

- **Input:** Approved staged artifact is promoted or deployed
- **Required behavior:** Verify immutable digest, signed provenance and target-profile compatibility again. Deploy the exact approved artifact without rebuilding, resolving a mutable tag or substituting a same-version archive.
- **Evidence or refusal:** Program aborts before mutation on mismatch; retain artifact and attestation identifiers plus validation decision.

## DEP-010

**Plan fingerprint.**

- **Input:** A reviewed deployment plan reaches execution
- **Required behavior:** Compare current target generation and intended operations to the approved fingerprint; any material target, configuration, blast-radius or order change requires fresh review.
- **Evidence or refusal:** Stale plan cannot be silently rebased; retain expected and observed generations and reasons.

## DEP-011

**Change intake lock.**

- **Input:** Two attempts seek control of the same environment
- **Required behavior:** Bind a single scoped deployment lease/fence for release mutation and keep it associated with attempt identity and target generation. Do not treat a lost lock reply as new ownership.
- **Evidence or refusal:** Concurrent attempt refuses or waits under policy; preserve ownership evidence before any retry or fence replacement.

## DEP-012

**Preflight durability.**

- **Input:** A release targets a durable storage profile
- **Required behavior:** Verify owner-approved exact read/write format compatibility, relevant durability qualification, protected recovery evidence and the migration/cutover plan where applicable before changing the serving writer.
- **Evidence or refusal:** Readable files or matching software version do not prove writable compatibility; missing proof blocks activation.

## DEP-013

**Preflight cluster.**

- **Input:** A stage targets replicated or distributed operation
- **Required behavior:** Require authenticated committed membership, independent quorum/health proof and a rollout plan preserving required availability and single-writer fences. Process-up counts and discovery hints are not quorum.
- **Evidence or refusal:** Disputed membership, loss of qualified quorum or uncertain fence stops rollout; preserve serving ownership and diagnostic evidence.

## DEP-014

**Rolling mixed version gate.**

- **Input:** Old and candidate versions will coexist during rollout
- **Required behavior:** Qualify the exact mixed-version matrix for protocols, data reads, writes, role transitions and rollback; do not enable new irreversible behavior while old owners remain in the admitted path.
- **Evidence or refusal:** Unqualified combination blocks progression; retain full topology/version/coexistence decision rather than downgrading semantics.

## DEP-015

**Progressive rollout.**

- **Input:** Preflight passes for the specifically approved plan
- **Required behavior:** Activate only the declared initial cohort and evaluate current health, scoped functional checks and error/latency bounds before expanding. Recheck quorum and compatibility at every relevant step.
- **Evidence or refusal:** A failed check halts expansion; preserve actual old/new owner matrix and affected scope without claiming production readiness.

## DEP-016

**Private stage is not publish.**

- **Input:** Copy, staging, preparation or backup completes
- **Required behavior:** Keep staged output isolated until authoritative promotion explicitly commits the intended target/route under its current fence. Staged bytes, health or progress percentage do not establish serving activation.
- **Evidence or refusal:** Missing publish decision leaves private stage or unresolved outcome; record committed route separately from stage progress.

## DEP-017

**Cancellation before effect.**

- **Input:** Cancellation arrives before authorized target mutation
- **Required behavior:** Stop new work, release only private owned credentials, leases and temporary stage where safe, and certify no target effect only when the owning system verifies it.
- **Evidence or refusal:** Preserve target unchanged evidence and safe cleanup ledger; do not equate job cancellation with external completion.

## DEP-018

**Cancellation after possible effect.**

- **Input:** Cancellation or disconnect follows possible target mutation
- **Required behavior:** Stop further actions when safe, preserve original deployment identity and target witness, and query the owning system for disposition before retrying or cleaning potentially adopted artifacts.
- **Evidence or refusal:** Unresolved result remains explicit; never claim reverted, assume no effect or resubmit under a replacement identity.

## DEP-019

**Rollback eligibility.**

- **Input:** Health or operator requests rollback
- **Required behavior:** Require an authorized rollback plan, verified compatible old runtime, preserved required writes, and a fresh current target fence. Revert only the verified scope and compare outcome against authoritative state.
- **Evidence or refusal:** Irreversible format change, missing history or unresolved original promotion blocks rollback; retain current valid owner and protected recovery evidence.

## DEP-020

**Rollback no automatic downgrade.**

- **Input:** Rollback candidate fails a compatibility or quorum gate
- **Required behavior:** Pause and escalate through the approved operator path; preserve durable and replica safety rather than booting the last reachable image, stripping feature flags or allowing simultaneous writers.
- **Evidence or refusal:** Retain objective blocker and checked candidate set; no new activation or promise of restored service without proof.

## DEP-021

**Deployment completion.**

- **Input:** The deployment executor reports done
- **Required behavior:** Independently verify exact artifact is serving at the intended scoped target, required profile checks hold and ownership/quorum facts are current. Separate candidate staged, activated, healthy and expected rollback-readiness claims.
- **Evidence or refusal:** A command exit, API acceptance or job completion alone is not success; record actual target state or uncertainty.

## DEP-022

**Delivery audit and cleanup.**

- **Input:** Deployment completes, refuses, is cancelled or becomes unresolved
- **Required behavior:** Keep immutable non-secret operation, approval, artifact and target provenance plus per-stage decision and owned cleanup evidence. Revoke attempt credentials and clean only resources known private and unadopted.
- **Evidence or refusal:** Do not delete original receipts, rollback proof or protected history to clear the run; list unresolved owners and retained protection.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L36: literal candidate | Review context |
| Scope | L12: literal candidate | Review context |
| Ownership | L28: literal candidate | Review context |
| Does not own | L20: literal candidate | Review context |
| Requirements | L12: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L20: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L13: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L84: literal candidate | Review context |
| State management | L33: literal candidate | Review context |
| Integration | L12: literal candidate | Review context |
| Concurrency | L89: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | L124: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L141: literal candidate | Review context |
| Security | L5: literal candidate | Review context |
| Privacy | L180: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Reliability | L93: literal candidate | Review context |
| Recovery | L1: Controlled delivery, deployment and rollback | Review section |
| Persistence | L68: literal candidate | Review context |
| Serialization | L100: literal candidate | Review context |
| Compatibility | L12: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L12: literal candidate | Review context |
| Observability | L12: literal candidate | Review context |
| Interoperability | L141: literal candidate | Review context |
| Compliance | L20: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation plan | L12: literal candidate | Review context |
| Acceptance criteria | L12: literal candidate | Review context |
| Traceability | L12: literal candidate | Review context |
| Design decisions | L77: literal candidate | Review context |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L117: literal candidate | Review context |
| References | L5: literal candidate | Review context |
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
