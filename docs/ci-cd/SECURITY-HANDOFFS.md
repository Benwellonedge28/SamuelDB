---
document_id: "SDB-DOC-30EAA7A3796F55C50C44"
title: "Trust and defensive controls job handoffs"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/SECURITY-HANDOFFS"
contract_level: 1
design_path: "docs/ci-cd/SECURITY-HANDOFFS.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["SEC-001","SEC-002","SEC-003","SEC-004","SEC-005","SEC-006","SEC-007","SEC-008","SEC-009","SEC-010","SEC-011","SEC-012","SEC-013","SEC-014","SEC-015","SEC-016","SEC-017","SEC-018","SEC-019","SEC-020","SEC-021"]
prior_document_sha256: "670da380f0cbf1adcac16d0c0d95857cc7ed067ff18a87950360eb82a93346c4"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "770e53088d920bd196be6137e8677f6489c693e1884655f9bef8b195bd794b27"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Trust and defensive controls job handoffs

**Revision 138 · design only · NotRun.** Logical responsibilities, not installed job identifiers. See the [job graph and separation rules](JOB-GRAPH.md) before assigning jobs or reusable workflows.

## HANDOFF-SEC-001

[Control SEC-001](SECURITY.md#sec-001) · [Acceptance case](SECURITY-CASES.md#case-sec-001). **NotRun.**

- **Logical owner:** `trust-plan`.
- **Authoritative input:** GitHub event/run identity and source/base/merge evidence, with repository policy owner trust matrix
- **Decision and output:** Resolve immutable subject and originating event then label trust separately from contributor approval. Emit lane-admissibility record bound to tested commit, workflow SHA and exact event.
- **Stop and custody:** Unknown subject or event blocks privileged and verification claims; no runner handed trusted work or credentials from a tentative plan.

## HANDOFF-SEC-002

[Control SEC-002](SECURITY.md#sec-002) · [Acceptance case](SECURITY-CASES.md#case-sec-002). **NotRun.**

- **Logical owner:** `trust-plan`.
- **Authoritative input:** Reviewed base-side workflow identity and administrative allowlist of privileged metadata-only purposes
- **Decision and output:** Before any allocation, verify trigger, reviewed executable provenance and named metadata-only action. Emit approved execution domain; proposal content remains data and cannot be promoted to program input.
- **Stop and custody:** Unsupported trigger path stops before checkout or artifact transfer; leave privileged secrets and verified owner grants private.

## HANDOFF-SEC-003

[Control SEC-003](SECURITY.md#sec-003) · [Acceptance case](SECURITY-CASES.md#case-sec-003). **NotRun.**

- **Logical owner:** `trust-plan`.
- **Authoritative input:** Exact selected ref/commit, workflow revision and matching current approval from repository control owner
- **Decision and output:** Check identity and scope of requested/manual/rerun action against approval, then recompute required lane at requested immutable subject. Emit approval binding and independent prior-run disposition if needed.
- **Stop and custody:** No approval carryover to changed subject; unavailable current owner policy stops, without silently translating ref or rerunning as privileged.

## HANDOFF-SEC-004

[Control SEC-004](SECURITY.md#sec-004) · [Acceptance case](SECURITY-CASES.md#case-sec-004). **NotRun.**

- **Logical owner:** `trust-plan`.
- **Authoritative input:** Allowed job API operation set from CI policy and effective repository/workflow job permission declarations
- **Decision and output:** Intersect purpose with minimum scoped permissions and compare actual effective set, not just authored syntax. Emit reviewed permission coverage for specific job/call chain before admitting one job.
- **Stop and custody:** Unexpected write or unresolved inherited permission blocks job; no compensating broader token or secret retention.

## HANDOFF-SEC-005

[Control SEC-005](SECURITY.md#sec-005) · [Acceptance case](SECURITY-CASES.md#case-sec-005). **NotRun.**

- **Logical owner:** `trust-plan`.
- **Authoritative input:** Caller/callee contract, explicit recipient grants and checkout credential retention setting from owning workflow review
- **Decision and output:** Verify each needed credential transfer, exact audience and safe lifetime before admitting call; compare callee capabilities to original caller plan. Emit recipients/scope policy with no actual values.
- **Stop and custody:** Fallthrough delegation, secret inheritance or unjustified persisted checkout credentials blocks call; do not widen caller token to restore execution.

## HANDOFF-SEC-006

[Control SEC-006](SECURITY.md#sec-006) · [Acceptance case](SECURITY-CASES.md#case-sec-006). **NotRun.**

- **Logical owner:** `runner-admit`.
- **Authoritative input:** Job trust/capability plan, runner/environment admission configuration and governed secret inventory
- **Decision and output:** Verify verification job requests only synthetic/local test identities and has no withheld production/signing/deployment mechanism. Emit admitted non-sensitive credential class and runner/subject binding.
- **Stop and custody:** Unknown secret ingress or identity path stops allocation; do not materialize or dump sensitive values, preserve only bounded approved refusal evidence.

## HANDOFF-SEC-007

[Control SEC-007](SECURITY.md#sec-007) · [Acceptance case](SECURITY-CASES.md#case-sec-007). **NotRun.**

- **Logical owner:** `dependency-audit`.
- **Authoritative input:** Approved upstream action origin and reviewed exact commit identity supplied by repository configuration owner
- **Decision and output:** Resolve exact upstream revision and match immutable reviewed pin before treating action as admitted. Emit origin/revision review record including intended purpose, not just label/tag.
- **Stop and custody:** Mutable, mismatched or unreviewed input blocks action; no automatic pin substitution, execution or unofficial mirror.

## HANDOFF-SEC-008

[Control SEC-008](SECURITY.md#sec-008) · [Acceptance case](SECURITY-CASES.md#case-sec-008). **NotRun.**

- **Logical owner:** `dependency-audit`.
- **Authoritative input:** Reviewed local/remote action and tool/container dependency inventory from exact workflow revision
- **Decision and output:** Enumerate nested execution inputs and verify immutable reviewed source/identity, propagating proposal trust for local actions. Emit transitive inventory with explicit unknowns, separate from build proof.
- **Stop and custody:** Unknown nested input prevents execution/qualification; no privileged transfer, network fallback or promotion through pinned wrapper.

## HANDOFF-SEC-009

[Control SEC-009](SECURITY.md#sec-009) · [Acceptance case](SECURITY-CASES.md#case-sec-009). **NotRun.**

- **Logical owner:** `dependency-audit`.
- **Authoritative input:** Resolved lock/target/feature closure and approved crate dependency/P-SAFE review evidence
- **Decision and output:** Compare actual closure and direct-edge allowlists before build/proof claim. Review normal, test, build, macro, generated and target-specific inputs; emit scoped reviewed/unreviewed coverage and exact build subject identity.
- **Stop and custody:** Unknown/prohibited edges block affected lane; no dropping features to manufacture pass or claiming trusted platform internals audited.

## HANDOFF-SEC-010

[Control SEC-010](SECURITY.md#sec-010) · [Acceptance case](SECURITY-CASES.md#case-sec-010). **NotRun.**

- **Logical owner:** `dependency-audit`.
- **Authoritative input:** Approved scanner identity, advisory snapshot and policy/exception register; exact evaluated lock/profile
- **Decision and output:** Confirm tool and timely snapshot, run independent interpretation of fixture result per policy and distinguish reviewed exception from no result. Emit source identities and evidence availability alongside finding class.
- **Stop and custody:** Missing/stale scanner evidence or unapproved finding blocks claim rather than clean output. Preserve governed scan evidence without elevating it to source review.

## HANDOFF-SEC-011

[Control SEC-011](SECURITY.md#sec-011) · [Acceptance case](SECURITY-CASES.md#case-sec-011). **NotRun.**

- **Logical owner:** `dependency-audit`.
- **Authoritative input:** Build-script, proc-macro, expanded/generated source and linkage inventories tied to resolved project input
- **Decision and output:** Compare execution/generation inputs and resulting project link/feature scope to reviewed Safe Rust closure. Emit traceable allowed graph and qualification decision; root lint is only one contributor.
- **Stop and custody:** Unexpected generation/link evidence or prohibited target blocks downstream proof; isolate untrusted executable outputs rather than loading or transferring them.

## HANDOFF-SEC-012

[Control SEC-012](SECURITY.md#sec-012) · [Acceptance case](SECURITY-CASES.md#case-sec-012). **NotRun.**

- **Logical owner:** `runner-admit`.
- **Authoritative input:** Scoped trust plan and independently attested runner class, network/storage isolation policy and image identity
- **Decision and output:** Check disposable restricted runner and exact permitted mounts/endpoints before checkout or job startup. Emit job-bound isolated placement evidence, collecting only approved metadata.
- **Stop and custody:** Unavailable isolation or wrong runner class refuses allocation; no use of internal persistent runner as convenience fallback.

## HANDOFF-SEC-013

[Control SEC-013](SECURITY.md#sec-013) · [Acceptance case](SECURITY-CASES.md#case-sec-013). **NotRun.**

- **Logical owner:** `runner-admit`.
- **Authoritative input:** Independent runner allocator/teardown records, trust-domain assignment and reprovisioning identity
- **Decision and output:** Require fresh approved state for next trusted use and verify cleanup for canceled/failed jobs as well as successful ones. Emit retired versus re-provisioned capacity evidence.
- **Stop and custody:** Uncertain residual storage/identity blocks reuse, quarantine held workspace and close ephemeral credentials. Do not transfer prior job's state into next owner.

## HANDOFF-SEC-014

[Control SEC-014](SECURITY.md#sec-014) · [Acceptance case](SECURITY-CASES.md#case-sec-014). **NotRun.**

- **Logical owner:** `artifact-inspect`.
- **Authoritative input:** Approved cache read policy, exact key trust/profile/lock context and restored byte identity
- **Decision and output:** Classify restore as untrusted convenience; check allowed source, scoped key and independent verification before use. Emit cache handling metadata separate from build security and source proof.
- **Stop and custody:** Mismatch discards cache and reverts only to verified clean inputs if available; no sensitive data in cache, no adoption as executable trust proof.

## HANDOFF-SEC-015

[Control SEC-015](SECURITY.md#sec-015) · [Acceptance case](SECURITY-CASES.md#case-sec-015). **NotRun.**

- **Logical owner:** `runner-admit`.
- **Authoritative input:** Declared write policy and segregated trust domains from cache service config and per-job plan
- **Decision and output:** Compare effective writer rights to approved producer and exact namespace; bind write allowance before job; record allowed/disabled mode. Do not rely on broad restore prefixes or weak mutable names to preserve separation.
- **Stop and custody:** If service cannot enforce intended separation, disable writes or caching; no cross-trust publication or reuse as trusted immutable evidence.

## HANDOFF-SEC-016

[Control SEC-016](SECURITY.md#sec-016) · [Acceptance case](SECURITY-CASES.md#case-sec-016). **NotRun.**

- **Logical owner:** `artifact-inspect`.
- **Authoritative input:** Exact artifact producer/run/job/source/profile identity and approved expected inert schema
- **Decision and output:** Check custody, digest, bounded path/schema and allowed reader first, then inspect only permitted inert facts. Emit accepted scope/findings or quarantine reason distinct from runtime qualification.
- **Stop and custody:** Mismatch stops consumption; don't execute an artifact or extract proposed unsafe paths into trusted workspace. Keep unauthorized artifacts private.

## HANDOFF-SEC-017

[Control SEC-017](SECURITY.md#sec-017) · [Acceptance case](SECURITY-CASES.md#case-sec-017). **NotRun.**

- **Logical owner:** `trust-plan`.
- **Authoritative input:** Event data and typed input policy from reviewed workflow definition
- **Decision and output:** Normalize only approved typed selectors using allowlists, keeping other event field values as inert bounded data. Emit distinct chosen scope/mode and sanitized input validation result.
- **Stop and custody:** Invalid selection refuses before process/privilege decision; no uncontrolled shell/path/control fields, no echo of suppressed data.

## HANDOFF-SEC-018

[Control SEC-018](SECURITY.md#sec-018) · [Acceptance case](SECURITY-CASES.md#case-sec-018). **NotRun.**

- **Logical owner:** `runner-admit`.
- **Authoritative input:** Allowlisted exact destinations/operations and pinned mirrors/content scopes from approved network policy
- **Decision and output:** Bind admitted job egress to exact dependency/tool requirements and verify that alternate sources cannot silently expand it. Emit destination-class and immutable input proof rather than sensitive route details.
- **Stop and custody:** Unverified or blocked destination stops fetch/qualification with qualified offline alternative only when available; no fallback mirror, leaks or broadened runner access.

## HANDOFF-SEC-019

[Control SEC-019](SECURITY.md#sec-019) · [Acceptance case](SECURITY-CASES.md#case-sec-019). **NotRun.**

- **Logical owner:** `security-audit`.
- **Authoritative input:** Current approved control-plane configuration, workflow source and independent repository protection observations
- **Decision and output:** Compare reviewed exact inputs to current effective trigger/token/runner/secret policies before accepting trusted CI use; emit diff/approval and provenance record. Keep PR self-description inert.
- **Stop and custody:** Unexpected expansion or stale approval refuses qualification; do not apply governance changes from job or repair with higher privilege.

## HANDOFF-SEC-020

[Control SEC-020](SECURITY.md#sec-020) · [Acceptance case](SECURITY-CASES.md#case-sec-020). **NotRun.**

- **Logical owner:** `artifact-inspect`.
- **Authoritative input:** Per-case permitted diagnostic schema and recipient/retention policy, plus evidence of actual emitted logs/artifacts
- **Decision and output:** Check bounded safe projection and approved access before retaining or sharing; non-materialization precedes masking. Emit projection/retention scope and withheld evidence identifiers only.
- **Stop and custody:** Potential credential-bearing output quarantines affected evidence; no external forwarding, environment dump or reused failed buffer.

## HANDOFF-SEC-021

[Control SEC-021](SECURITY.md#sec-021) · [Acceptance case](SECURITY-CASES.md#case-sec-021). **NotRun.**

- **Logical owner:** `incident-review`.
- **Authoritative input:** Authorized incident record, affected run/input identities and owner-reviewed clean runner/input proof
- **Decision and output:** Stop and scope custody first, collect minimal approved evidence and route via confidential owner path. Resume decisions bind restored scope explicitly; emit remediation evidence without a clean claim about prior runs.
- **Stop and custody:** Absent authorized closure and clean-state proof remains stopped; close exposed leases and prohibit tainted caches/artifacts or unapproved disclosure.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L29: literal candidate | Review context |
| Scope | L29: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L20: literal candidate | Review context |
| Requirements | L29: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L101: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L19: literal candidate | Review context |
| Data model | L11: literal candidate | Review context |
| Interfaces | L1: Trust and defensive controls job handoffs | Review section |
| Behaviour | L11: literal candidate | Review context |
| Algorithms | L38: literal candidate | Review context |
| State management | L119: literal candidate | Review context |
| Integration | L1: Trust and defensive controls job handoffs | Review section |
| Concurrency | L82: literal candidate | Review context |
| Scalability | L57: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L20: literal candidate | Review context |
| Security | L1: Trust and defensive controls job handoffs | Review section |
| Privacy | L39: literal candidate | Review context |
| Errors | L21: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L191: literal candidate | Review context |
| Persistence | L11: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L21: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L10: literal candidate | Review context |
| Observability | L10: literal candidate | Review context |
| Interoperability | L183: literal candidate | Review context |
| Compliance | L10: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Implementation plan | L1: Trust and defensive controls job handoffs | Review section |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L10: literal candidate | Review context |
| Design decisions | L11: literal candidate | Review context |
| Risks | L147: literal candidate | Review context |
| Open issues | L7: literal candidate | Review context |
| References | L7: literal candidate | Review context |
| Revision history | L28: literal candidate | Review context |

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
