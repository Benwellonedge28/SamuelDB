---
document_id: "SDB-DOC-1E587783ED2C9D14BD73"
title: "Workflow trust and defensive controls"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/SECURITY"
contract_level: 1
design_path: "docs/ci-cd/SECURITY.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["SEC-001","SEC-002","SEC-003","SEC-004","SEC-005","SEC-006","SEC-007","SEC-008","SEC-009","SEC-010","SEC-011","SEC-012","SEC-013","SEC-014","SEC-015","SEC-016","SEC-017","SEC-018","SEC-019","SEC-020","SEC-021"]
prior_document_sha256: "3de999215163437f686da5c37b396fa94c811d6355218bb4bb7a5e72489eb3c5"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "70b30fb22372cd3cff352c399c216d11be707c66ebcf4ccf586d8a8219f0184b"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Workflow trust and defensive controls

**Revision 136 · design only · NotRun.** Scope: check.yml, security.yml and any reusable caller. These are contract requirements for future workflow implementation, not executable job definitions. See [workflow topology](PIPELINE.md) for events, required check ownership, and enablement order.

Platform references: [GitHub secure use](https://docs.github.com/en/actions/reference/security/secure-use) · [GitHub dependency lockfiles](https://docs.github.com/en/actions/concepts/security/workflow-dependency-lockfiles) · [GitHub dependency caching](https://docs.github.com/en/actions/concepts/workflows-and-actions/dependency-caching).

## SEC-001

**Event trust.**

- **Input:** pull_request or pull request opened from repository branch, fork or bot
- **Required behavior:** Treat all proposed repository contents, generated code, dependencies and workflow-authored metadata as untrusted even after compute approval. Use an isolated no-secret PR lane bound to exact source/merge identities. Contributor identity and fork approval do not elevate trust.
- **Evidence or refusal:** Evidence records event, repository, base, head and tested commit. Unknown event/scope refuses privileged processing.

## SEC-002

**Privileged events.**

- **Input:** pull_request_target, issue_comment, or workflow_run
- **Required behavior:** Do not use privileged events to check out or execute proposed head content, build scripts, local actions or downloaded executables. If separately justified, permit only reviewed base-side metadata operations under least privilege; otherwise disable such triggers.
- **Evidence or refusal:** A metadata run is never implementation qualification. Review trigger classification and prove no execution or credential flow crosses from proposal to privileged context.

## SEC-003

**Manual inputs.**

- **Input:** workflow_dispatch, rerun or externally triggered candidate
- **Required behavior:** Manual invocation and rerun do not promote actor/content trust or rewrite prior tested commit. Match allowlisted ref, workflow source identity and approved purpose before allocating special rights; rederive the scope from current protection evidence.
- **Evidence or refusal:** Reject unexpected ref or changed SHA and record denied selection without disclosing sensitive input. Do not promote result based on UI name or requester alone.

## SEC-004

**Token default.**

- **Input:** every CI job or reusable workflow call
- **Required behavior:** Set explicit minimum token permissions, ordinarily repository content read only or none when no API access is needed. Keep issue/PR mutation, packages, deployments, repository settings and other writes absent from verification jobs unless a narrowly justified separate metadata job is approved.
- **Evidence or refusal:** Record effective scopes per job; fail review on write-all, implicit inheritance or unjustified privilege, not just successful checkout.

## SEC-005

**Token delegation.**

- **Input:** called workflows, third-party actions and script subprocesses
- **Required behavior:** Passing credentials is deny by default. Expose a required capability only to the exact approved job and action and disable persisted checkout credentials unless a narrowly bounded use requires them. Called workflows cannot obtain a broader permission context for convenience.
- **Evidence or refusal:** Trace token recipients and scope in review without revealing values. Reject secret inheritance or continuing a failed check by switching credentials.

## SEC-006

**No ci identity.**

- **Input:** normal verification and PR jobs
- **Required behavior:** No signing keys, production credentials, long-lived PATs, deployment credentials or cloud identity acquisition in these jobs. Use synthetic fixtures and isolated local service identities where needed; real account/production dependencies block that CI test rather than inviting export of secrets.
- **Evidence or refusal:** Check job permission and secret inventory with negative controls; any unexpected credential causes a security stop, not a skipped success.

## SEC-007

**Action origin.**

- **Input:** remote GitHub Actions and reusable workflows
- **Required behavior:** Pin to full immutable commit SHA and record approved upstream repository owner and exact intended commit. Review that revision and transitive tool inputs; mutable tags/branches and display badges are insufficient.
- **Evidence or refusal:** Block unpinned, origin-mismatched or unreviewed action changes. Keep approved revision and review basis together; no silent automatic update.

## SEC-008

**Nested actions.**

- **Input:** composite actions, local actions, downloaded executables and job containers
- **Required behavior:** Resolve transitive actions and external tools to reviewed immutable revisions or digests where applicable. Local actions used in untrusted jobs inherit proposal trust and cannot cross into a privileged job; a pinned wrapper cannot open mutable secondary downloads.
- **Evidence or refusal:** Retain dependency graph of CI inputs; unresolved external action/tool/container input blocks its claim.

## SEC-009

**Dependency policy.**

- **Input:** lockfile, manifest and package resolver changes
- **Required behavior:** Verify exact locked dependency and enabled target/feature graph against the planned direct-edge inventory and P-SAFE source/native closure. Evaluate normal, dev, build, macro, target-specific and generated inputs; safe-looking API alone is not proof.
- **Evidence or refusal:** Conflict with allowlist or unreviewed/unknown node blocks affected gate. Record lock, features, platform and review source, without claiming compiler/OS internals are audited.

## SEC-010

**Advisory snapshot.**

- **Input:** dependency security scan
- **Required behavior:** Use independently approved immutable scanner and date/version-bound advisory snapshot. Distinguish known approved exception from unexamined or failed scan. Scanner approval or clean advisories do not replace source review and P-SAFE proof.
- **Evidence or refusal:** Unavailable scanner, stale snapshot beyond policy or failed scan blocks evidence; record input identity and scope rather than treating missing results as clean.

## SEC-011

**Safe build input.**

- **Input:** build.rs, proc macros, generated inputs, link controls
- **Required behavior:** Treat build scripts and macros as executable job inputs; qualify resolved sources, expansions/generated Rust and link inputs before using them in evidence. No hidden native glue, unsafe lint downgrade or unreviewed plugin allowed.
- **Evidence or refusal:** Unexpected linker object/feature or generated target must fail gate; persist scoped inventory and negative check, never claim sterile supply chain just from lint.

## SEC-012

**Runner isolation.**

- **Input:** pull request checkout or untrusted job
- **Required behavior:** Use ephemeral GitHub-hosted or equivalently approved isolated disposable runner with no internal production access, shared workspace, unattended privileged mounts or credential-bearing service sockets. Approval to spend CI compute does not change isolation requirements.
- **Evidence or refusal:** Record selected runner class and isolation/custody evidence. If isolation cannot be established, do not run, rather than using a reachable trusted runner.

## SEC-013

**Runner reuse.**

- **Input:** trusted runner allocation and teardown
- **Required behavior:** A runner handling untrusted execution must not be reused for trusted work without verified full reprovisioning; separate worker groups, service namespaces and writable volumes. Reap job-specific storage and invalidate temporary identity after normal completion, failure and cancellation.
- **Evidence or refusal:** Show allocation and teardown evidence; unresolved residual workspace or credential prevents subsequent trusted job on that runner.

## SEC-014

**Cache trust.**

- **Input:** optional dependency/cache restore
- **Required behavior:** Treat restored cache bytes as untrusted convenience data; no sensitive material or raw credentials. Separate cache classes by trust, toolchain, OS, feature and lock identity, prevent proposal-created state from becoming trusted executable input, and verify any security-relevant restored items independently.
- **Evidence or refusal:** Cache miss can use verified clean inputs; cache trust mismatch discards. Cache hit does not count as source, dependency, safe-build or security proof.

## SEC-015

**Cache write.**

- **Input:** job finishing with a cache-write path
- **Required behavior:** Require explicit approved write policy per trust domain; PR lanes cannot write a trusted namespace. Do not rely on loose prefixes, default branch scope or restore-key widening as proof of ownership. Disable caching if service cannot enforce intended separation.
- **Evidence or refusal:** Cross-trust reuse or unverified key is denied and recorded with trust class, not sensitive cache data. Preserve clean-build alternative.

## SEC-016

**Artifact input.**

- **Input:** downstream check reviewing PR job results
- **Required behavior:** Consume as inert bounded data with exact job/run/source/profile identity and expected artifact type; reject unvalidated archive paths and never execute transferred binaries in more privileged CI. Trusted provenance is not inferred from filenames, artifact existence or workflow completion alone.
- **Evidence or refusal:** Mismatch or missing digest/schema blocks artifact use. Independently recreate trusted evidence for consequential checks rather than elevating untrusted reports.

## SEC-017

**Event data.**

- **Input:** titles, branch names, comments, matrix labels and external action outputs
- **Required behavior:** Use only typed validated inputs to select allowlisted behavior. Preserve event text as data; do not interpolate cross-boundary values into shell, commands, paths, annotations that change control state or privilege parameters.
- **Evidence or refusal:** Malformed/control-bearing fields produce sanitized refusal with no execution or scope change. Logs echo only approved safe projection.

## SEC-018

**Egress.**

- **Input:** dependencies, external tool downloads or service tests
- **Required behavior:** Allow only approved network destinations and exact needed operations for the job class; bind external content to reviewed immutable identity/checksum. Lock-based offline check or use of approved mirror follows verified inputs, not arbitrary download-on-failure.
- **Evidence or refusal:** Unqualified route or unresolved dependency fails unavailable without weakening network isolation. Never fallback to unknown mirrors.

## SEC-019

**Audit drift.**

- **Input:** workflow, action pin, dependency policy or runner configuration change
- **Required behavior:** Require governed reviewer approval of exact changes to CI control plane; PR validation is not authority to alter token/runner/secret protections. Pin review evidence to current workflow source; re-review changes after approval before trusted use.
- **Evidence or refusal:** Unexpected policy expansion or stale approval blocks use. Record effective settings independently of edited workflow's self-report.

## SEC-020

**Log retention.**

- **Input:** CI logs, diagnostics, report/artifact generation
- **Required behavior:** Publish only approved scoped evidence without secrets, hidden source values, private credentials or owner-internal paths. Redaction is supplemental to non-materialization; negative/failure and canceled jobs get same policy. Define bounded retention and revoke unexpected artifact access.
- **Evidence or refusal:** Suspected credential-bearing output is quarantined, not circulated; avoid dumping environment on failure. Record sanitization/retention decision without leaking data.

## SEC-021

**Incident handoff.**

- **Input:** suspected unauthorized action, runner reuse, secret ingress or source pin tamper
- **Required behavior:** Stop and isolate affected CI scope and preserve minimal authorized evidence for the existing confidential incident/disclosure path. Do not resume from tainted caches/artifacts, widen output audiences or state a clean diagnosis without owner review.
- **Evidence or refusal:** Record affected input/run identities and protective actions. Resume only on reviewed clean runner and reverified inputs through authorized incident closure.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Scope | L13: literal candidate | Review context |
| Ownership | L60: literal candidate | Review context |
| Does not own | L21: literal candidate | Review context |
| Requirements | L12: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L21: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L5: literal candidate | Review context |
| Data model | L29: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L1: Workflow trust and defensive controls | Review section |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L116: literal candidate | Review context |
| Integration | L60: literal candidate | Review context |
| Concurrency | L77: literal candidate | Review context |
| Scalability | L44: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L60: literal candidate | Review context |
| Security | L1: Workflow trust and defensive controls | Review section |
| Privacy | L12: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Reliability | L108: literal candidate | Review context |
| Recovery | L172: literal candidate | Review context |
| Persistence | L13: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L84: literal candidate | Review context |
| Extensibility | L92: literal candidate | Review context |
| Configuration | L73: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Interoperability | L68: literal candidate | Review context |
| Compliance | L73: literal candidate | Review context |
| Testing | L52: literal candidate | Review context |
| Implementation plan | L1: Workflow trust and defensive controls | Review section |
| Acceptance criteria | L92: literal candidate | Review context |
| Traceability | L12: literal candidate | Review context |
| Design decisions | L165: literal candidate | Review context |
| Risks | L92: literal candidate | Review context |
| Open issues | L69: literal candidate | Review context |
| References | L5: literal candidate | Review context |
| Revision history | L60: literal candidate | Review context |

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
