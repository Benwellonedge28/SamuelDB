---
document_id: "SDB-DOC-14A092569EAAE68145C9"
title: "Deployment and rollback job handoffs"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/DEPLOY-HANDOFFS"
contract_level: 1
design_path: "docs/ci-cd/DEPLOY-HANDOFFS.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "e394bb16fe5d777f6ebf2d8c6f6aac28a6cf28d8158be3cadcd858d45981de54"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "02ac728d45dbb2931d87eb3e980c6f636fb6e39e07edc44e5d3713c18a75555b"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Deployment and rollback job handoffs

**Revision 138 · design only · NotRun.** Logical responsibilities, not installed job identifiers. See the [job graph and separation rules](JOB-GRAPH.md) before assigning jobs or reusable workflows.

## HANDOFF-DEP-001

[Control DEP-001](DEPLOY.md#dep-001) · [Acceptance case](DEPLOY-CASES.md#case-dep-001). **NotRun.**

- **Logical owner:** `deploy-plan`.
- **Authoritative input:** Release custody owner supplies immutable artifact, provenance and exact profile manifest; plan owner controls deployment intake.
- **Decision and output:** Verify manifest, provenance and digest before retaining candidate custody record; emit an inert plan input for review, not execution authority.
- **Stop and custody:** Quarantine mismatch or missing proof, preserve originals, and do not request environment credentials or plan approval for a different artifact.

## HANDOFF-DEP-002

[Control DEP-002](DEPLOY.md#dep-002) · [Acceptance case](DEPLOY-CASES.md#case-dep-002). **NotRun.**

- **Logical owner:** `deploy-plan`.
- **Authoritative input:** Environment administrator supplies explicit enablement, named target configuration and approved policy; build owner supplies completion only.
- **Decision and output:** Evaluate enablement independently of build result and record eligible-to-plan versus disabled; hand only explicitly enabled plans to preflight.
- **Stop and custody:** Absent enablement or environment policy ends planning; do not schedule execution or create runtime credentials.

## HANDOFF-DEP-003

[Control DEP-003](DEPLOY.md#dep-003) · [Acceptance case](DEPLOY-CASES.md#case-dep-003). **NotRun.**

- **Logical owner:** `deploy-plan`.
- **Authoritative input:** Environment administration owns exact target identity, owner role, endpoint/account identity and cluster/group configuration.
- **Decision and output:** Compare all requested target facts against the approved inventory, freeze one target tuple into the plan and emit non-secret resolved scope proof.
- **Stop and custody:** Unknown or conflicting identity stops before credential acquisition; no discovery-based substitution or provisioning.

## HANDOFF-DEP-004

[Control DEP-004](DEPLOY.md#dep-004) · [Acceptance case](DEPLOY-CASES.md#case-dep-004). **NotRun.**

- **Logical owner:** `deploy-preflight`.
- **Authoritative input:** Staging environment approval owner supplies scoped approval for the exact candidate digest, target, profile and plan version.
- **Decision and output:** Verify staging disposition against the frozen plan before authorizing any eligibility for role exchange; retain stage-specific approval evidence.
- **Stop and custody:** Missing or stale staging approval stops preflight. Production authorization cannot be moved across the boundary; no credentials or stage mutation.

## HANDOFF-DEP-005

[Control DEP-005](DEPLOY.md#dep-005) · [Acceptance case](DEPLOY-CASES.md#case-dep-005). **NotRun.**

- **Logical owner:** `deploy-promote`.
- **Authoritative input:** Production environment approval owner supplies current approval tied to exact production plan and candidate; observer supplies scoped staging outcome only.
- **Decision and output:** Check eligible staging outcome then independently verify production approval against current target and artifact before permitting production role consumption.
- **Stop and custody:** No distinct valid production approval means no lease or mutation; retain staging evidence without treating it as authorization.

## HANDOFF-DEP-006

[Control DEP-006](DEPLOY.md#dep-006) · [Acceptance case](DEPLOY-CASES.md#case-dep-006). **NotRun.**

- **Logical owner:** `deploy-preflight`.
- **Authoritative input:** Environment/security owners supply approved operation-role binding and role boundary evidence for this target; identity service owns credential issuance.
- **Decision and output:** Verify role separation from build, release, application runtime and other environments. Emit exact authorized role scope for the attempt before any requested exchange.
- **Stop and custody:** Shared, unverified or foreign role fails closed, with no privileged credential request or operation against target.

## HANDOFF-DEP-007

[Control DEP-007](DEPLOY.md#dep-007) · [Acceptance case](DEPLOY-CASES.md#case-dep-007). **NotRun.**

- **Logical owner:** `deploy-preflight`.
- **Authoritative input:** Identity authority supplies trusted issuer and scoped workload claims contract; environment policy supplies approved workload/ref/environment and current approval.
- **Decision and output:** Verify issuer, audience, subject, exact workload binding and policy before asking the owner to exchange for a narrowly scoped role. Store only category and role binding.
- **Stop and custody:** Claim drift or absence stops exchange; omit raw tokens and any secret values from evidence and preserve denial without fallback credential type.

## HANDOFF-DEP-008

[Control DEP-008](DEPLOY.md#dep-008) · [Acceptance case](DEPLOY-CASES.md#case-dep-008). **NotRun.**

- **Logical owner:** `deploy-promote`.
- **Authoritative input:** Identity issuer supplies short-lived attempt-bound role credential and expiry; operation owner supplies exact target and authorized action.
- **Decision and output:** Bind only the eligible credential to the named operation and recheck scope and expiry before use and each newly authorized change. Emit credential-safe lifecycle metadata.
- **Stop and custody:** Stop new calls on expiration or revocation; retire owned credential material and preserve any started operation for resolution without implicit refresh.

## HANDOFF-DEP-009

[Control DEP-009](DEPLOY.md#dep-009) · [Acceptance case](DEPLOY-CASES.md#case-dep-009). **NotRun.**

- **Logical owner:** `deploy-promote`.
- **Authoritative input:** Release custody and staging observer provide approved immutable digest and provenance for the staged object; promotion owner receives current target plan.
- **Decision and output:** Reverify exact artifact, attestation and target-profile compatibility against approval immediately before activation. Emit digest/attestation and target binding evidence.
- **Stop and custody:** A digest or provenance mismatch prevents target calls; no rebuild, mutable tag, same-version artifact or fallback package may replace it.

## HANDOFF-DEP-010

[Control DEP-010](DEPLOY.md#dep-010) · [Acceptance case](DEPLOY-CASES.md#case-dep-010). **NotRun.**

- **Logical owner:** `deploy-promote`.
- **Authoritative input:** Plan owner supplies approved fingerprint; target owner supplies current target generation and effective operation scope.
- **Decision and output:** Compare generation, target/configuration, approved order and blast radius before mutation. Emit matching-plan witness or safe material-change classification.
- **Stop and custody:** Drift stops activation and requires a fresh plan and approval; do not update the approved fingerprint or consume a different target's lease.

## HANDOFF-DEP-011

[Control DEP-011](DEPLOY.md#dep-011) · [Acceptance case](DEPLOY-CASES.md#case-dep-011). **NotRun.**

- **Logical owner:** `deploy-promote`.
- **Authoritative input:** Deployment lease/fence authority owns exclusive mutation ownership, attempt identity and generation for the exact target.
- **Decision and output:** Acquire and verify the original attempt's current scoped fence before dispatch, then retain ownership witness for each change and later resolution.
- **Stop and custody:** Unknown or competing lease means no start and no new identity retry. Preserve uncertain grant for owner verification rather than stealing or extending it.

## HANDOFF-DEP-012

[Control DEP-012](DEPLOY.md#dep-012) · [Acceptance case](DEPLOY-CASES.md#case-dep-012). **NotRun.**

- **Logical owner:** `deploy-preflight`.
- **Authoritative input:** Storage/recovery owners supply exact read/write format coverage, durable capability proof, protected recovery evidence and any required migration fence plan.
- **Decision and output:** Check compatibility and protected recovery scope against candidate and target before marking durable preflight eligible. Emit per-profile read/write/recovery proof and exclusions.
- **Stop and custody:** Readable bytes or version labels cannot fill missing proof; block writer activation and retain original storage/recovery custody.

## HANDOFF-DEP-013

[Control DEP-013](DEPLOY.md#dep-013) · [Acceptance case](DEPLOY-CASES.md#case-dep-013). **NotRun.**

- **Logical owner:** `deploy-preflight`.
- **Authoritative input:** Cluster/consensus owners supply exact committed configuration, authenticated voter/current-owner evidence and qualified quorum/health verdict.
- **Decision and output:** Check rollout against the current roster, quorum requirement and writer fence before declaring distributed preflight eligible. Emit current generation and verified admitted group witness.
- **Stop and custody:** Disputed membership or insufficient quorum stops advance; preserve serving owner and exclude discovery hints from required counts.

## HANDOFF-DEP-014

[Control DEP-014](DEPLOY.md#dep-014) · [Acceptance case](DEPLOY-CASES.md#case-dep-014). **NotRun.**

- **Logical owner:** `deploy-preflight`.
- **Authoritative input:** Compatibility and deployment owners supply the exact old/new coexistence capability matrix, protocol/storage rules, viable rollback profile and observed starting topology.
- **Decision and output:** Evaluate coexistence for every approved rollout transition and retain the allowed capability set, withholding irreversible features while old owners participate.
- **Stop and custody:** Missing or incompatible matrix cell blocks advancement; do not weaken durability, consistency or protocol requirements to continue.

## HANDOFF-DEP-015

[Control DEP-015](DEPLOY.md#dep-015) · [Acceptance case](DEPLOY-CASES.md#case-dep-015). **NotRun.**

- **Logical owner:** `deploy-observe`.
- **Authoritative input:** Promotion owner supplies exact activated cohort identity; scoped health, functional and cluster authorities supply current measurements and quorum evidence.
- **Decision and output:** Compare current cohort against approved thresholds and topology, emit an explicit proceed/hold verdict to promotion, and update the independently verified owner matrix.
- **Stop and custody:** Failed check stops expansion without declaring completion; retain affected scope and evidence for cancellation/resolution/rollback owners.

## HANDOFF-DEP-016

[Control DEP-016](DEPLOY.md#dep-016) · [Acceptance case](DEPLOY-CASES.md#case-dep-016). **NotRun.**

- **Logical owner:** `deploy-promote`.
- **Authoritative input:** Staging owner supplies verified complete private candidate and intended route; authoritative target owner alone supplies committed publication under a current fence.
- **Decision and output:** Transfer only approved stage into a fenced promotion attempt and report staged, published or unresolved according to target-owner decision. Emit route/owner generation separate from byte-copy progress.
- **Stop and custody:** No publication decision means no claimed serving transition. Preserve possibly adopted stage and original attempt evidence for resolution.

## HANDOFF-DEP-017

[Control DEP-017](DEPLOY.md#dep-017) · [Acceptance case](DEPLOY-CASES.md#case-dep-017). **NotRun.**

- **Logical owner:** `deploy-resolve`.
- **Authoritative input:** Cancellation reaches the attempt owner; executor and target owner supply dispatch and independent no-effect proof or its absence.
- **Decision and output:** Stop new work before effect and verify target remains unchanged before asserting no effect. Settle only attempt-owned credentials, leases and stages proved private.
- **Stop and custody:** Without trustworthy no-effect proof keep disposition uncertain, retain indispensable evidence and do not send a replacement operation.

## HANDOFF-DEP-018

[Control DEP-018](DEPLOY.md#dep-018) · [Acceptance case](DEPLOY-CASES.md#case-dep-018). **NotRun.**

- **Logical owner:** `deploy-resolve`.
- **Authoritative input:** An interrupted attempted application supplies original operation identity, intended artifact/target/fence and target ledger lookup capability.
- **Decision and output:** Freeze additional changes, seek authoritative disposition under the original identity and record known-applied, proven non-effect or unresolved without inference from job status.
- **Stop and custody:** Unavailable decision protects possibly adopted artifacts and original custody. No new identity replay, false revert, or cleanup of uncertain resources.

## HANDOFF-DEP-019

[Control DEP-019](DEPLOY.md#dep-019) · [Acceptance case](DEPLOY-CASES.md#case-dep-019). **NotRun.**

- **Logical owner:** `deploy-rollback`.
- **Authoritative input:** Rollback approval owner supplies exact reverse plan; storage and target owners supply verified old runtime compatibility, preserved writes and fresh reverse fence.
- **Decision and output:** Check required post-cut histories, original disposition and current ownership before a separately authorized reverse transition. Emit independently observed outcome under original recorded rollback scope.
- **Stop and custody:** Missing write coverage, incompatibility or uncertain promotion blocks reversal; retain histories and current valid owner without forced downgrade.

## HANDOFF-DEP-020

[Control DEP-020](DEPLOY.md#dep-020) · [Acceptance case](DEPLOY-CASES.md#case-dep-020). **NotRun.**

- **Logical owner:** `deploy-rollback`.
- **Authoritative input:** Rollback preconditions come from storage compatibility, quorum and target owners, with current authorization from the approved operator.
- **Decision and output:** If either compatibility or quorum cannot be established, emit blocked escalation with current owner and needed evidence. Do not select a reachable old image from artifact availability alone.
- **Stop and custody:** Maintain serving protection and prevent second writer or unapproved downgrade; keep candidate/owner evidence until a newly qualified plan is reviewed.

## HANDOFF-DEP-021

[Control DEP-021](DEPLOY.md#dep-021) · [Acceptance case](DEPLOY-CASES.md#case-dep-021). **NotRun.**

- **Logical owner:** `deploy-observe`.
- **Authoritative input:** Target runtime and authority owners supply actual serving digest, health and required profile/quorum facts; executor reports operation status only.
- **Decision and output:** Independently compare observed serving scope to approval and classify complete only with exact artifact/profile and current readiness evidence. Emit staged, activated and healthy facts separately.
- **Stop and custody:** Clean process exit with missing runtime proof is not success; retain unresolved or non-serving disposition and do not broaden activation from it.

## HANDOFF-DEP-022

[Control DEP-022](DEPLOY.md#dep-022) · [Acceptance case](DEPLOY-CASES.md#case-dep-022). **NotRun.**

- **Logical owner:** `deploy-resolve`.
- **Authoritative input:** Attempt owner supplies credential/lease ledger and artifact/operation provenance; target authority supplies which objects are adopted or uncertain.
- **Decision and output:** Record non-secret audit and retire owned temporary authority. Remove only resources proved private and unadopted under the attempt's scope; emit cleanup ownership and remaining protection evidence.
- **Stop and custody:** Uncertain adoption keeps receipt, stage and protected histories intact. A cleanup failure must not be hidden by erasing evidence or reopening target mutation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L28: literal candidate | Review context |
| Scope | L10: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L39: literal candidate | Review context |
| Requirements | L109: literal candidate | Review context |
| Definitions | L48: literal candidate | Review context |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L201: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L11: literal candidate | Review context |
| Interfaces | L1: Deployment and rollback job handoffs | Review section |
| Behaviour | L11: literal candidate | Review context |
| Algorithms | L29: literal candidate | Review context |
| State management | L38: literal candidate | Review context |
| Integration | L1: Deployment and rollback job handoffs | Review section |
| Concurrency | L100: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L165: literal candidate | Review context |
| Security | L29: literal candidate | Review context |
| Privacy | L29: literal candidate | Review context |
| Errors | L138: literal candidate | Review context |
| Reliability | L102: literal candidate | Review context |
| Recovery | L1: Deployment and rollback job handoffs | Review section |
| Persistence | L109: literal candidate | Review context |
| Serialization | L109: literal candidate | Review context |
| Compatibility | L10: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L10: literal candidate | Review context |
| Observability | L38: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L19: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Implementation plan | L1: Deployment and rollback job handoffs | Review section |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L38: literal candidate | Review context |
| Design decisions | L11: literal candidate | Review context |
| Risks | L201: literal candidate | Review context |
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
