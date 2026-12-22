---
document_id: "SDB-DOC-181E71B87EDCC785BD3E"
title: "Deployment and rollback evidence invalidation"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/DEPLOY-REQUALIFY"
contract_level: 1
design_path: "docs/ci-cd/DEPLOY-REQUALIFY.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-181E71B87EDCC785BD3E-R166-01"]
test_ids: ["TEST-181E71B87EDCC785BD3E-R166-01"]
referenced_requirement_ids: []
prior_document_sha256: "117188bb93b32f289500a70ef63a86e85c536a40a900b3385114d999f9018942"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b86dc937d009ef858e909ee70b526ece999f4beb8533c9657702cb7f8b37c6b7"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-181E71B87EDCC785BD3E-R166-01","test":"TEST-181E71B87EDCC785BD3E-R166-01","status":"NotRun"}]
---

# Deployment and rollback evidence invalidation

**Revision 139 · design only · NotRun.** These reopening requirements augment the existing controls, cases and logical job boundaries. See the [evidence invalidation policy](INVALIDATION.md) before applying a narrower requalification.

## REQUALIFY-DEP-001

[Control DEP-001](DEPLOY.md#dep-001) · [Acceptance case](DEPLOY-CASES.md#case-dep-001) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-001). **NotRun.**

- **Change or observation loss:** Custody observes different artifact bytes under the same friendly release label after review.
- **Stale proof and retained evidence:** Original promotion eligibility is stale; retain both digests, provenance assertions and earlier custody decision as distinct records.
- **Minimum reopening evidence:** Require independently verified refused-or-admitted custody for exact candidate bytes and matching provenance before renewed review. Approval and execution remain blocked for the replacement.

## REQUALIFY-DEP-002

[Control DEP-002](DEPLOY.md#dep-002) · [Acceptance case](DEPLOY-CASES.md#case-dep-002) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-002). **NotRun.**

- **Change or observation loss:** A pipeline configuration restore no longer includes the exact administrator enablement generation used for its last qualification.
- **Stale proof and retained evidence:** Prior enablement is no longer current; retain old configuration fingerprint and enablement event only as history.
- **Minimum reopening evidence:** Require current administrator enablement, exact named target and approved policy/approval route under restored configuration. Until then no schedule, role exchange or mutation.

## REQUALIFY-DEP-003

[Control DEP-003](DEPLOY.md#dep-003) · [Acceptance case](DEPLOY-CASES.md#case-dep-003) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-003). **NotRun.**

- **Change or observation loss:** An endpoint moves to another account while keeping the previous environment display name.
- **Stale proof and retained evidence:** Verified target tuple and its authorized routing are stale; retain old tuple and newly claimed owner/account/cluster scope without secrets.
- **Minimum reopening evidence:** Require independent current environment owner and cluster/group verification for the new tuple before planning and approval; no authentication using the old target binding.

## REQUALIFY-DEP-004

[Control DEP-004](DEPLOY.md#dep-004) · [Acceptance case](DEPLOY-CASES.md#case-dep-004) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-004). **NotRun.**

- **Change or observation loss:** Staging policy rotates after approval, before stage role exchange.
- **Stale proof and retained evidence:** Stage approval's policy binding is stale; retain signed approval identity, candidate/plan digest and both policy generations.
- **Minimum reopening evidence:** Require authorized current staging approval for the exact artifact and stage plan under the new generation. Role exchange and staging execution remain blocked.

## REQUALIFY-DEP-005

[Control DEP-005](DEPLOY.md#dep-005) · [Acceptance case](DEPLOY-CASES.md#case-dep-005) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-005). **NotRun.**

- **Change or observation loss:** Production target or its intended rollout cohort changes after production approval while staging evidence still matches.
- **Stale proof and retained evidence:** Production approval cannot transfer; retain independently checked staging result and both production plan fingerprints as distinct evidence.
- **Minimum reopening evidence:** Require fresh production approval tied to changed target/cohort and exact same qualified artifact. Staging may be retained only while its own scope remains valid; production mutation stays blocked.

## REQUALIFY-DEP-006

[Control DEP-006](DEPLOY.md#dep-006) · [Acceptance case](DEPLOY-CASES.md#case-dep-006) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-006). **NotRun.**

- **Change or observation loss:** A role-mapping change collapses stage and production roles into one effective principal.
- **Stale proof and retained evidence:** Previous segregation proof is stale; preserve redacted old/new mapping, grant decision and issued attempt scope.
- **Minimum reopening evidence:** Require independently verified distinct effective scope and enforcement by environment/security owners, then requalify the exact attempt. Do not issue or consume a shared deployment role.

## REQUALIFY-DEP-007

[Control DEP-007](DEPLOY.md#dep-007) · [Acceptance case](DEPLOY-CASES.md#case-dep-007) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-007). **NotRun.**

- **Change or observation loss:** Configured identity issuer changes its accepted audience or rotates trust configuration after validation but before exchange.
- **Stale proof and retained evidence:** Cached claim verification no longer matches current policy; retain non-secret claim-validation outcomes and configuration generation, never bearer material.
- **Minimum reopening evidence:** Obtain a fresh trusted issuer/workload claim binding, audience, environment, approval and current validation result before exchange. No fallback secret or stale token use.

## REQUALIFY-DEP-008

[Control DEP-008](DEPLOY.md#dep-008) · [Acceptance case](DEPLOY-CASES.md#case-dep-008) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-008). **NotRun.**

- **Change or observation loss:** Lease TTL expires or environment security revokes the role while an authorized remote action may be in flight.
- **Stale proof and retained evidence:** Credential validity is lost, but the original operation decision is not erased; retain safe issuance/expiry and immutable original action, target and fence identifiers.
- **Minimum reopening evidence:** Stop new calls. Resolve possible effects under the original identity; only then consider separately authorized continuation with a fresh bounded credential and still-current plan.

## REQUALIFY-DEP-009

[Control DEP-009](DEPLOY.md#dep-009) · [Acceptance case](DEPLOY-CASES.md#case-dep-009) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-009). **NotRun.**

- **Change or observation loss:** Registry lookup returns a different digest under a tag that still has the staged candidate's display version.
- **Stale proof and retained evidence:** Artifact equivalence and the promotion reference are stale; preserve staged/approved/retrieved digest and verified attestation identifiers separately.
- **Minimum reopening evidence:** Re-fetch by immutable approved digest and verify matching provenance and profile; alternatively require fresh custody and approval for different bits. No mutable-tag promotion.

## REQUALIFY-DEP-010

[Control DEP-010](DEPLOY.md#dep-010) · [Acceptance case](DEPLOY-CASES.md#case-dep-010) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-010). **NotRun.**

- **Change or observation loss:** Operator reorders deployment steps after approval or target generation changes before first mutation.
- **Stale proof and retained evidence:** Reviewed plan/fence assumptions are invalid; retain original fingerprint, changed ordered operations and observed target generation.
- **Minimum reopening evidence:** Freeze and re-review current target and ordered plan, attach fresh approval and validate exact fence before execution. No automatic rebase or authorization carryover.

## REQUALIFY-DEP-011

[Control DEP-011](DEPLOY.md#dep-011) · [Acceptance case](DEPLOY-CASES.md#case-dep-011) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-011). **NotRun.**

- **Change or observation loss:** Lease store reply is lost after a request to acquire exclusive target ownership, then another attempt appears.
- **Stale proof and retained evidence:** Client-side lease state is ambiguous; retain both attempt identities, target generation and requested fence/lease evidence separately from observed authority.
- **Minimum reopening evidence:** Consult the lease owner for the original request and current holder. No competing issuance or mutation until an exact authorized current fence is independently verified.

## REQUALIFY-DEP-012

[Control DEP-012](DEPLOY.md#dep-012) · [Acceptance case](DEPLOY-CASES.md#case-dep-012) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-012). **NotRun.**

- **Change or observation loss:** Required directory-barrier evidence is missing after a storage/media change even though readable staged files remain.
- **Stale proof and retained evidence:** Old durable qualification no longer proves the target; preserve former target fingerprint, prior barrier evidence and staged artifact identity without treating readability as durability.
- **Minimum reopening evidence:** Requalify exact store/parent identity, file and directory barriers, writable compatibility and protected recovery on the current configuration. Writer activation remains off.

## REQUALIFY-DEP-013

[Control DEP-013](DEPLOY.md#dep-013) · [Acceptance case](DEPLOY-CASES.md#case-dep-013) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-013). **NotRun.**

- **Change or observation loss:** A committed membership transition occurs between valid quorum observation and rollout or voter identity cannot be confirmed.
- **Stale proof and retained evidence:** Prior quorum evidence applies only to the former configuration; retain old/new committed roster IDs, per-voter observations and current owner.
- **Minimum reopening evidence:** Require a current committed roster, authenticated eligible voter evidence and rollout safety under that exact configuration. Expansion and writer changes stay blocked.

## REQUALIFY-DEP-014

[Control DEP-014](DEPLOY.md#dep-014) · [Acceptance case](DEPLOY-CASES.md#case-dep-014) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-014). **NotRun.**

- **Change or observation loss:** A proposed release adds format-writing behavior while a mixed old/new cohort is still serving.
- **Stale proof and retained evidence:** Previous mixed-version matrix is stale for the new effect; preserve prior approved matrix, actual cohort versions and new mandatory write behavior separately.
- **Minimum reopening evidence:** Verify exact mixed-version read/write/protocol and rollback compatibility with current owners before enabling changed behavior; hold irreversible flags and cohort growth meanwhile.

## REQUALIFY-DEP-015

[Control DEP-015](DEPLOY.md#dep-015) · [Acceptance case](DEPLOY-CASES.md#case-dep-015) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-015). **NotRun.**

- **Change or observation loss:** A scoped health probe loses its authority/source identity after initial cohort activation, before next expansion.
- **Stale proof and retained evidence:** A prior green observation cannot prove current health; retain its exact cohort and generation along with probe-loss time and independent serving route.
- **Minimum reopening evidence:** Require fresh qualified observations for the current cohort, including quorum and policy thresholds, before expansion. Do not infer health from process-up or lack of fresh errors.

## REQUALIFY-DEP-016

[Control DEP-016](DEPLOY.md#dep-016) · [Acceptance case](DEPLOY-CASES.md#case-dep-016) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-016). **NotRun.**

- **Change or observation loss:** Promotion reply disappears after fenced publication might have committed despite an unchanged staging digest.
- **Stale proof and retained evidence:** Private-stage evidence cannot classify the effect; retain exact original operation, expected predecessor, current requested fence and staged digest.
- **Minimum reopening evidence:** Read target-owner decision and committed route for the original identity before exposing success, cleaning the stage or retrying. No second writer or new replacement attempt.

## REQUALIFY-DEP-017

[Control DEP-017](DEPLOY.md#dep-017) · [Acceptance case](DEPLOY-CASES.md#case-dep-017) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-017). **NotRun.**

- **Change or observation loss:** Cancellation is recorded locally before observed dispatch but its dispatch-observation stream has a gap.
- **Stale proof and retained evidence:** Local ordering alone no longer proves non-effect; retain cancellation instant, original operation/fence identity and known observations without a certified terminal label.
- **Minimum reopening evidence:** Verify original authoritative non-effect or actual acceptance and private custody before cleanup; unresolved state blocks both replay and a certified cancellation outcome.

## REQUALIFY-DEP-018

[Control DEP-018](DEPLOY.md#dep-018) · [Acceptance case](DEPLOY-CASES.md#case-dep-018) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-018). **NotRun.**

- **Change or observation loss:** After interruption, the owner lookup endpoint is unavailable and a different scope returns apparent success for a similar operation.
- **Stale proof and retained evidence:** Foreign success cannot resolve the orphaned original; retain original target/authorization scope, attempt identity and distinct untrusted response metadata.
- **Minimum reopening evidence:** Restore authorized lookup to the original target owner and verify terminal decision under exact identity/fence. Do not reuse a different scope, resubmit or claim rollback when unresolved.

## REQUALIFY-DEP-019

[Control DEP-019](DEPLOY.md#dep-019) · [Acceptance case](DEPLOY-CASES.md#case-dep-019) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-019). **NotRun.**

- **Change or observation loss:** Before authorizing reverse transition, a new committed post-cut write appears beyond verified rollback coverage.
- **Stale proof and retained evidence:** Earlier approval and write-preservation witness no longer cover all required history; retain original cut, fresh observed write point and old compatibility evidence.
- **Minimum reopening evidence:** Update authoritative comparison and preservable-write proof through the new cut, verify old runtime and fresh fence, and obtain reapproval. Keep rollback and old-writer activation blocked.

## REQUALIFY-DEP-020

[Control DEP-020](DEPLOY.md#dep-020) · [Acceptance case](DEPLOY-CASES.md#case-dep-020) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-020). **NotRun.**

- **Change or observation loss:** A rollback plan still has a readable old image but loses verified quorum while required members are unavailable.
- **Stale proof and retained evidence:** Readability cannot preserve rollback eligibility; keep prior rollback proof, current member observations and last valid serving ownership.
- **Minimum reopening evidence:** Require exact current quorum/compatibility and renewed owner-authorized reverse plan before any old-image activation. Pause/escalate without weakening fences or guarantees.

## REQUALIFY-DEP-021

[Control DEP-021](DEPLOY.md#dep-021) · [Acceptance case](DEPLOY-CASES.md#case-dep-021) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-021). **NotRun.**

- **Change or observation loss:** Executor completion is recorded but the independent serving observer loses its target binding or reports a different artifact digest.
- **Stale proof and retained evidence:** Executor status does not prove deployment completion; preserve exit result and live observation source/version as separate facts.
- **Minimum reopening evidence:** Obtain fresh authoritative serving identity, approved digest, required health and current ownership/quorum from matching target before reporting completed. Hold rollout publication on mismatch.

## REQUALIFY-DEP-022

[Control DEP-022](DEPLOY.md#dep-022) · [Acceptance case](DEPLOY-CASES.md#case-dep-022) · [Job handoff](DEPLOY-HANDOFFS.md#handoff-dep-022). **NotRun.**

- **Change or observation loss:** Cleanup loses definitive evidence that a staged object was unadopted after a drop in target observation.
- **Stale proof and retained evidence:** Unadopted classification is no longer reliable; preserve original scope, stage digest/ownership, credentials-retirement metadata and existing receipts without secrets.
- **Minimum reopening evidence:** Reconfirm exact target owner's decision and object/attempt protection status before deleting only the unadopted private stage. Credential revocation does not authorize removing decision or rollback evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L26: literal candidate | Review context |
| Scope | L26: literal candidate | Review context |
| Ownership | L26: literal candidate | Review context |
| Does not own | L42: literal candidate | Review context |
| Requirements | L97: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L58: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L97: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L89: literal candidate | Review context |
| Behaviour | L51: literal candidate | Review context |
| Algorithms | L73: literal candidate | Review context |
| State management | L33: literal candidate | Review context |
| Integration | L7: literal candidate | Review context |
| Concurrency | L66: literal candidate | Review context |
| Scalability | L67: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L138: literal candidate | Review context |
| Resource safety | L139: literal candidate | Review context |
| Security | L26: literal candidate | Review context |
| Privacy | L58: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | L145: literal candidate | Review context |
| Recovery | L1: Deployment and rollback evidence invalidation | Review section |
| Persistence | L97: literal candidate | Review context |
| Serialization | L113: literal candidate | Review context |
| Compatibility | L73: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L17: literal candidate | Review context |
| Observability | L1: Deployment and rollback evidence invalidation | Review section |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L19: literal candidate | Review context |
| Testing | L1: Deployment and rollback evidence invalidation | Review section |
| Implementation plan | L7: literal candidate | Review context |
| Acceptance criteria | L1: Deployment and rollback evidence invalidation | Review section |
| Traceability | L10: literal candidate | Review context |
| Design decisions | L10: literal candidate | Review context |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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


## Revision 166 — Architecture and owner boundary reconciliation

Design-only integration boundary. This supplement changes no existing profile selection, runtime behavior, dependencies or recorded evidence.

Controlling design references: [DEPLOY.md](DEPLOY.md) · [HARDWARE_ABSTRACTION.md](../architecture/HARDWARE_ABSTRACTION.md).

**REQ-181E71B87EDCC785BD3E-R166-01.** MUST invalidate target/provider deployment qualification independently from artifact byte tests when environment, writer fencing, or approved driver changes; local design tests cannot authorize production rollout on a new provider.

**TEST-181E71B87EDCC785BD3E-R166-01 (NotRun; verifies REQ-181E71B87EDCC785BD3E-R166-01).** NotRun: Identical release bytes previously qualified in one sandbox are proposed on another filesystem with no barrier proof. Runtime deployment gate remains blocked; artifact verification remains scoped to the unchanged bytes.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
