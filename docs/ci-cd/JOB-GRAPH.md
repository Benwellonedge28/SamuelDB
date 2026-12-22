---
document_id: "SDB-DOC-2A1F107450A085FDDFB0"
title: "CI/CD job graph, ownership and stop rules"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/JOB-GRAPH"
contract_level: 1
design_path: "docs/ci-cd/JOB-GRAPH.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "bdb502bc66936b7b29b4aa4d7b22618106e0dc0c4c6867421130b0e8f91344b1"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f6ea06844ccb3f4c5b44ae85c62698b238bf35b5bd754d4ec27a75a14ccc932c"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# CI/CD job graph, ownership and stop rules

**Revision 138 · design only · NotRun.** The keys below are stable logical responsibility names. A future implementation may combine compatible responsibilities inside a job or reusable workflow; it must preserve evidence identity and keep separate jobs whenever permissions, runner trust, phase, credentials or owner authority differ. These are not GitHub job IDs, installed checks, scripts, or YAML. The existing workflow filenames and sole required check in [PIPELINE.md](PIPELINE.md) remain controlling.

## Hard boundaries and launch order

1. **Control-plane admission:** `trust-plan` and `ci-plan` bind the same event and exact candidate subject. Runner capability and source provenance are authorized independently. Required-check decisions come from the protected policy path, not code supplied by the PR. Build and test lanes can run approved untrusted candidate code only inside their disposable, unprivileged sandbox, and send inert evidence.
2. **CI qualification:** D0 permits only trusted documentation/workflow-policy inspection and explicit exclusions. Compile and runtime work require appropriate source/workspace and profile phases. P-SAFE qualification uses source-admission, inspected/generated artifacts and observed-link evidence. If macro/build expansion is needed for inspection, use only an isolated inspection run whose outputs cannot be promoted; gate qualified builds separately. A toolchain and dependency discovery record alone is not proof.
3. **Artifact custody:** Only a protected release path may assemble an eligible release candidate. Package and rebuild run without publish identity. Attestation has a separately scoped identity and is not independently verified by self-report. Publisher acts only after verification and exact publication approval. Read-back belongs to the originally scoped effect, not a retry chosen by a runner.
4. **Environment effects:** Deployment remains disabled absent qualified target, identity, compatibility, recovery and approved effect. Isolate target authorization from general CI and signing. Bind to the verified digest, environment and fenced operation. A read-only observer records effect and readiness separately; after ambiguous publication, resolution runs before any retry or rollback that could cause effects. No individual role can take a green CI result as authority for production.

## Logical owners by workflow

A logical owner may appear under multiple permitted phases where noted. Combining rows across trust zones or inheriting release credentials into a reusable CI helper is forbidden.

| Workflow scope | Job keys | Authority and custody |
|---|---|---|
| check.yml | `ci-plan`, `ci-required`, `case-review` | Planner owns expected records; stable reporter consumes them from protected control logic and reconciles independent metadata. Case review attributes results to the actual scoped owner. No release/deploy credentials. |
| format.yml | `format-check`, `docs-check` | Render or inspect input and emit scoped diagnostics; D0 uses controlled tooling and does not run proposed repository scripts. |
| clippy.yml and the selected build/test callers | `build-resolve`, `build-qualify`, `compile-check`, `clippy-check`, `build-reproduce` | Resolves and records approved toolchain graph, inspects candidate closure, compiles qualified tuple, audits diagnostics, or compares independently produced build evidence. A release-phase repeat uses a different trusted scope from a PR run. |
| test.yml | `unit-test`, `integration-test`, `compatibility-plan`, `compatibility-check`, `migration-review` | Evidence only under admitted targets and named profiles; migration review is read-only compatibility assessment and cannot consume production credentials or commit a migration. |
| fuzz.yml | `fuzz-compile`, `fuzz-smoke` | Bounded fixture and corpus admission, separately recorded compile/execution results, deduplicated synthetic failure evidence. No inference of closure or release qualification from fuzz reachability alone. |
| security.yml or protected platform steward | `trust-plan`, `runner-admit`, `dependency-audit`, `artifact-inspect`, `security-audit`, `incident-review` | Plan and runner decisions protected from candidate input; inspection inert. A responsible incident owner may coordinate containment out of band; do not implement broad automatic writes as security CI. |
| release.yml | `release-plan`, `release-package`, `release-rebuild`, `release-attest`, `release-verify`, `release-publish`, `release-resolve` | Distinguish trusted package selection, reproducibility, signature, independently verified provenance, authorized external publication and authoritative effect lookup. Only a separately approved publisher has the necessary write identity. |
| deploy.yml (not enabled) | `deploy-plan`, `deploy-preflight`, `deploy-promote`, `deploy-observe`, `deploy-resolve`, `deploy-rollback` | Read-only checks before effect authorization, serialized mutating owner, independently scoped observation and explicit receipt. Rollback is an independently authorized, compatibility-tested effect, not free restoration of previous bytes. |

## Required edges and completion

| Producer → consumer | Input binding and emitted evidence | Stop rule |
|---|---|---|
| Trust and plan → lane jobs | Protected event/control revision and candidate SHA/tree; exact applicable tuple and allowed execution boundary. Plan includes explicit controlled exclusions. | Missing plan, unresolved source/runner approval or unknown tuple blocks dispatch; unknown diff must widen safely or block. |
| Lane jobs → required check | One terminal result per expected tuple and attempt from independently observed producer identity, with content hash/evidence references. All proof joins use exact reviewed plan + observed identity, never report filenames. | A missing, canceled, skipped, stale or contradictory mandatory result prevents success. A wholly canceled workflow may not emit its terminal reporter; configure the required check so absence remains blocking. |
| Trusted qualification → release plan | Exact protected source and profile/target tuple, intended audience/channel, independently verified test and build closure evidence and release-kind authorization. | PR green alone, tests from a neighbor build, incomplete host provenance or unapproved audience prevents staging/publish as appropriate. |
| Package/rebuild/attest → release verify → publish | Exact immutable package subject, independent result digest and attestation identity; publish uses a single current exact scoped authorization, an immutable destination and an intended effect ID. | Verification and publication distinct; possible lost response must use original authoritative query. No implicit replacement package or public visibility. |
| Published custody → deploy plan → independently approved effect | Exact attested release subject, named target binding, prior active revision, required host/format/recovery proof, current permission and owner fence. | No deployment job by default. Wrong environment, obsolete approval, unavailable quorum where required or unsafe rollback candidate blocks mutation. |
| Effect owner → observe/resolve → next effect | Owner-issued operation identity and observable milestones, independently verified active artifact and health plus expected schema/provider/placement. | Missing or untrusted evidence leaves original intent unresolved; contain further changes without declaring success, automatic rollback or safe completion. |

This graph expresses dependencies, not a blanket promise of concurrency. Independent verification tuples can run in parallel within grants. Superseding obsolete verification is safe only when no effectful stage exists; required verification remains blocking until a qualified attempt completes. Release/deployment serialization uses the exact effect owner/destination lock as well as CI scheduling. A GitHub workflow group is an orchestration control, not a distributed data fence or proof of completed effects. For job needs, conditional execution and permissions, use [GitHub workflow syntax](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax). For synthetic fixtures and minimum reviewer evidence see [acceptance semantics](ACCEPTANCE.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L8: literal candidate | Review context |
| Ownership | L1: CI/CD job graph, ownership and stop rules | Review section |
| Does not own | L8: literal candidate | Review context |
| Requirements | L1: CI/CD job graph, ownership and stop rules | Review section |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L8: literal candidate | Review context |
| Data model | L8: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L12: Logical owners by workflow | Review section |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L9: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L38: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L7: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | L9: literal candidate | Review context |
| Recovery | L9: literal candidate | Review context |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L38: literal candidate | Review context |
| Compatibility | L8: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L7: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L7: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Implementation plan | L12: Logical owners by workflow | Review section |
| Acceptance criteria | L38: literal candidate | Review context |
| Traceability | L7: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L38: literal candidate | Review context |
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
