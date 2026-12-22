---
document_id: "SDB-DOC-A3DA0574850E81D27A2B"
title: "Trust and defensive controls evidence invalidation"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/SECURITY-REQUALIFY"
contract_level: 1
design_path: "docs/ci-cd/SECURITY-REQUALIFY.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["SEC-001","SEC-002","SEC-003","SEC-004","SEC-005","SEC-006","SEC-007","SEC-008","SEC-009","SEC-010","SEC-011","SEC-012","SEC-013","SEC-014","SEC-015","SEC-016","SEC-017","SEC-018","SEC-019","SEC-020","SEC-021"]
prior_document_sha256: "7eb1f03edab676a2408da149d350a1ce71d3ed77922601232b426c50776b434b"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "99e0dae75621f520a7f30a2d245e13e86260eb57582677059ad8039a0f69f687"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Trust and defensive controls evidence invalidation

**Revision 139 · design only · NotRun.** These reopening requirements augment the existing controls, cases and logical job boundaries. See the [evidence invalidation policy](INVALIDATION.md) before applying a narrower requalification.

## REQUALIFY-SEC-001

[Control SEC-001](SECURITY.md#sec-001) · [Acceptance case](SECURITY-CASES.md#case-sec-001) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-001). **NotRun.**

- **Change or observation loss:** Event class, base/head repository identity, tested merge SHA or protected-source trust policy changes
- **Stale proof and retained evidence:** Prior job subject and trust disposition become stale for the new run. Keep run provenance and prior scoped findings as historical references, not proof of a replacement subject or elevated trust.
- **Minimum reopening evidence:** Require current immutable event/base/head/tested identity and trust matrix match; block runner elevation, privileged artifact consumption and any implementation qualification attached to the stale subject.

## REQUALIFY-SEC-002

[Control SEC-002](SECURITY.md#sec-002) · [Acceptance case](SECURITY-CASES.md#case-sec-002) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-002). **NotRun.**

- **Change or observation loss:** Privileged trigger purpose, trusted base workflow SHA or boundary between metadata and proposed executable inputs changes
- **Stale proof and retained evidence:** Prior metadata-only scope/effective permission proof no longer authorizes scheduling. Keep reviewed old plan as an isolated historical record, not authority to execute new content.
- **Minimum reopening evidence:** Require explicit current trigger allowlist, trusted program origin and evidence of inert proposal inputs; block privileged checkout, custody access and trusted follow-on jobs.

## REQUALIFY-SEC-003

[Control SEC-003](SECURITY.md#sec-003) · [Acceptance case](SECURITY-CASES.md#case-sec-003) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-003). **NotRun.**

- **Change or observation loss:** Manual request changes selected immutable ref or workflow version; reviewer approval withdrawn or ambiguous
- **Stale proof and retained evidence:** Original actor/scope approval stays historical and cannot be copied even if branch display names or purpose text match.
- **Minimum reopening evidence:** Require fresh approval bound to current ref, workflow revision and supported action before special rights or protected rerun; do not relabel prior passed status.

## REQUALIFY-SEC-004

[Control SEC-004](SECURITY.md#sec-004) · [Acceptance case](SECURITY-CASES.md#case-sec-004) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-004). **NotRun.**

- **Change or observation loss:** Effective repository/job/caller token permissions change or cannot be verified
- **Stale proof and retained evidence:** Prior job permission review is stale even if declared syntax is unchanged. Keep former per-job permission table for comparison only.
- **Minimum reopening evidence:** Recompute minimum required and actual effective permissions for exact current workflow and caller chain; block any job needing token and trusted admission until verified.

## REQUALIFY-SEC-005

[Control SEC-005](SECURITY.md#sec-005) · [Acceptance case](SECURITY-CASES.md#case-sec-005) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-005). **NotRun.**

- **Change or observation loss:** Caller/callee revision, intended recipient, credential lifetime or checkout persistence policy changes
- **Stale proof and retained evidence:** Previously authorized delegation applies only to old recipient scope, not new transitive action or longer retention. Retain reviewed recipient map without credential values as reference.
- **Minimum reopening evidence:** Verify exact current delegation and nonpersistence/cleanup evidence. Block credential materialization and delegated job execution when evidence is missing.

## REQUALIFY-SEC-006

[Control SEC-006](SECURITY.md#sec-006) · [Acceptance case](SECURITY-CASES.md#case-sec-006) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-006). **NotRun.**

- **Change or observation loss:** Verification environment secret inventory, cloud identity eligibility or runner credential sources change
- **Stale proof and retained evidence:** Prior no-identity evidence becomes stale for changed environment. Keep old synthetic test scope only; never retain any accidentally observed credential.
- **Minimum reopening evidence:** Independently demonstrate absence of protected credentials/identity acquisition in current CI class before dispatch. Block verification execution or quarantine outputs if unexpected materialization is suspected.

## REQUALIFY-SEC-007

[Control SEC-007](SECURITY.md#sec-007) · [Acceptance case](SECURITY-CASES.md#case-sec-007) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-007). **NotRun.**

- **Change or observation loss:** Upstream action owner, immutable SHA or reviewed artifact/source association changes
- **Stale proof and retained evidence:** Previous code-review decision and origin attestation only cover exact approved revision; old digest and review may serve as comparison, not new authorization.
- **Minimum reopening evidence:** Reverify immutable approved origin and reviewed source/graph for exact revision before action invocation or associated proof. Mutable/unverified association blocks run.

## REQUALIFY-SEC-008

[Control SEC-008](SECURITY.md#sec-008) · [Acceptance case](SECURITY-CASES.md#case-sec-008) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-008). **NotRun.**

- **Change or observation loss:** Any reachable composite action, binary/tool digest, image digest, or local action trust class changes
- **Stale proof and retained evidence:** Prior transitive inventory approval becomes incomplete; unchanged outer pin is historical evidence only and cannot approve the altered reachable input.
- **Minimum reopening evidence:** Resolve current full nested closure, ownership and immutable identities; block downstream build/security claims and privileged composition if any required node remains unreviewed.

## REQUALIFY-SEC-009

[Control SEC-009](SECURITY.md#sec-009) · [Acceptance case](SECURITY-CASES.md#case-sec-009) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-009). **NotRun.**

- **Change or observation loss:** Resolved lock, feature/target combination, allowlist or relevant dependency review policy changes
- **Stale proof and retained evidence:** Old closure attests previous resolved graph only. Reusable source review may remain reference for identical nodes, but cannot satisfy current target closure or newly reachable build/optional dependencies.
- **Minimum reopening evidence:** Recompute resolved exact closure and compare allowed edges and P-SAFE sources including build/macro/generated inputs. Block affected profile/build proof until qualification is complete.

## REQUALIFY-SEC-010

[Control SEC-010](SECURITY.md#sec-010) · [Acceptance case](SECURITY-CASES.md#case-sec-010) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-010). **NotRun.**

- **Change or observation loss:** Scanner version, advisory snapshot freshness, lock identity or exception expiry changes
- **Stale proof and retained evidence:** Old clean/approved result is time- and subject-bound; retain old scan/snapshot records for history, not a clean statement about current inputs.
- **Minimum reopening evidence:** Re-run or obtain exact approved current scan and exception decision; block affected dependency-security claim and downstream qualification on missing/unavailable evidence.

## REQUALIFY-SEC-011

[Control SEC-011](SECURITY.md#sec-011) · [Acceptance case](SECURITY-CASES.md#case-sec-011) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-011). **NotRun.**

- **Change or observation loss:** Build script, proc macro, generated source provenance, link inputs or toolchain selection changes
- **Stale proof and retained evidence:** Old compile/safe-closure evidence no longer covers actual generation/linkage. Retain previous reviewed input inventory only; workspace lint success does not carry over.
- **Minimum reopening evidence:** Verify new source/generator/expanded/link inventories under exact selected closure and negative control before accepting Safe Rust evidence. Block runtime or package qualification for unknown/unapproved inputs.

## REQUALIFY-SEC-012

[Control SEC-012](SECURITY.md#sec-012) · [Acceptance case](SECURITY-CASES.md#case-sec-012) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-012). **NotRun.**

- **Change or observation loss:** Runner image/class, mount/network isolation policy or workspace persistence configuration changes
- **Stale proof and retained evidence:** Prior boundary attestation is stale for a new runner environment even if job names and workflow hashes match. Keep old placement records as scoped history.
- **Minimum reopening evidence:** Require fresh allowed runner identity and no protected mount/credential/network proof before checkout or execution. Unverifiable isolation blocks trusted and untrusted allocations as applicable.

## REQUALIFY-SEC-013

[Control SEC-013](SECURITY.md#sec-013) · [Acceptance case](SECURITY-CASES.md#case-sec-013) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-013). **NotRun.**

- **Change or observation loss:** Reprovisioning record missing, non-ephemeral runner changes trust class, or teardown/credential invalidation not witnessed
- **Stale proof and retained evidence:** Old clean status cannot authorize reuse after intervening execution; retain run and lifecycle IDs only as reference and isolate potentially residual state.
- **Minimum reopening evidence:** Require reviewed fresh runner/state and cleanup/identity retirement evidence. Block reuse, cache/artifact transfer to trusted work and downstream qualification until resolved.

## REQUALIFY-SEC-014

[Control SEC-014](SECURITY.md#sec-014) · [Acceptance case](SECURITY-CASES.md#case-sec-014) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-014). **NotRun.**

- **Change or observation loss:** Cache key/profile/lock, producer trust class, or verifier policy mismatch
- **Stale proof and retained evidence:** Previously restored bytes become untrusted convenience input with no carryforward of prior validation; retain cache metadata for diagnosis only.
- **Minimum reopening evidence:** Require compatible scope plus independent approved verify checks for restored items, or use clean verified inputs. Block evidence claims based on unverifiable cache contents or protected data transfer.

## REQUALIFY-SEC-015

[Control SEC-015](SECURITY.md#sec-015) · [Acceptance case](SECURITY-CASES.md#case-sec-015) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-015). **NotRun.**

- **Change or observation loss:** Cache namespace/write privileges or producer trust classification changes
- **Stale proof and retained evidence:** Prior write permission no longer evidences authorized publication to current domain; old key policy is reference only.
- **Minimum reopening evidence:** Revalidate exact trust separation and effective write mode before enabling writes. If unsupported, disable cache write/cache and prevent trusted consumption of uncertain earlier entries.

## REQUALIFY-SEC-016

[Control SEC-016](SECURITY.md#sec-016) · [Acceptance case](SECURITY-CASES.md#case-sec-016) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-016). **NotRun.**

- **Change or observation loss:** Artifact producer/run/job/source/profile identity, digest, required schema or reader audience changes
- **Stale proof and retained evidence:** Earlier bounded inspection does not authorize the altered artifact or broader audience; retain approved metadata and disposition only, not untrusted payload for later execution.
- **Minimum reopening evidence:** Reverify exact binding, permitted type/paths and read scope before downstream consumption. Block trusted processing, promotion and execution when custody is missing.

## REQUALIFY-SEC-017

[Control SEC-017](SECURITY.md#sec-017) · [Acceptance case](SECURITY-CASES.md#case-sec-017) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-017). **NotRun.**

- **Change or observation loss:** Event data provenance, allowed selector grammar or workflow trust policy changes
- **Stale proof and retained evidence:** Prior parsed or accepted value no longer proves admissibility under current route; keep sanitized validation outcome as reference, not an executable selector or accepted privilege.
- **Minimum reopening evidence:** Revalidate exact versioned typed selector against current allowlist before process, path or permission selection. Leave unknown external data inert and block affected job route.

## REQUALIFY-SEC-018

[Control SEC-018](SECURITY.md#sec-018) · [Acceptance case](SECURITY-CASES.md#case-sec-018) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-018). **NotRun.**

- **Change or observation loss:** Approved egress destinations, commands/service scope, content digest or mirror identity changes
- **Stale proof and retained evidence:** Prior network approval and verified byte binding cannot authorize new destination or mutable content; retain immutable old origin and hash only as scoped reference.
- **Minimum reopening evidence:** Require exact current egress allowance and verified content identity, or use separately approved offline evidence. Block fetch and qualification instead of trying unapproved mirrors.

## REQUALIFY-SEC-019

[Control SEC-019](SECURITY.md#sec-019) · [Acceptance case](SECURITY-CASES.md#case-sec-019) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-019). **NotRun.**

- **Change or observation loss:** Workflow/action pin, token, runner, cache, secret or protection policy revision changes after approval
- **Stale proof and retained evidence:** Old CI control-plane review is stale; former effective policy can support diff only and reviewed PR evidence cannot activate new rules.
- **Minimum reopening evidence:** Require independent current effective configuration and exact revision approval before trusted use. Block privileged jobs/downstream release evidence from altered or unidentified configuration.

## REQUALIFY-SEC-020

[Control SEC-020](SECURITY.md#sec-020) · [Acceptance case](SECURITY-CASES.md#case-sec-020) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-020). **NotRun.**

- **Change or observation loss:** Diagnostic schema, failure-output projection, audience or retention policy changes, or report is suspected sensitive
- **Stale proof and retained evidence:** Old sanitization/audience review cannot approve changed data; retain safe identifiers and quarantine suspected artifact. Do not expose previous full output as review evidence to wider audience.
- **Minimum reopening evidence:** Recheck current permitted projection and access/retention for success/failure/canceled paths before publishing. Block affected artifacts, forwarding and trusted reuse until custody resolved.

## REQUALIFY-SEC-021

[Control SEC-021](SECURITY.md#sec-021) · [Acceptance case](SECURITY-CASES.md#case-sec-021) · [Job handoff](SECURITY-HANDOFFS.md#handoff-sec-021). **NotRun.**

- **Change or observation loss:** New incident evidence, missing clean runner/input witness, or owner withdraws restart authorization
- **Stale proof and retained evidence:** Prior provisional recovery conclusion is stale; preserve isolated bounded incident evidence as history only. Previously stopped/quarantined inputs remain ineligible absent independent verification.
- **Minimum reopening evidence:** Require updated authorized incident closure, clean runner and clean pinned input evidence. Block rerun/reuse, downstream promotion and disclosure until owner approves exact restored scope.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L17: literal candidate | Review context |
| Scope | L18: literal candidate | Review context |
| Ownership | L18: literal candidate | Review context |
| Does not own | L26: literal candidate | Review context |
| Requirements | L35: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L91: literal candidate | Review context |
| Invariants | L50: literal candidate | Review context |
| Architecture | L67: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L19: literal candidate | Review context |
| Data model | L18: literal candidate | Review context |
| Interfaces | L25: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L75: literal candidate | Review context |
| State management | L106: literal candidate | Review context |
| Integration | L7: literal candidate | Review context |
| Concurrency | L73: literal candidate | Review context |
| Scalability | L130: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L43: literal candidate | Review context |
| Security | L1: Trust and defensive controls evidence invalidation | Review section |
| Privacy | L49: literal candidate | Review context |
| Errors | L123: literal candidate | Review context |
| Reliability | L161: literal candidate | Review context |
| Recovery | L170: literal candidate | Review context |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L25: literal candidate | Review context |
| Extensibility | L74: literal candidate | Review context |
| Configuration | L9: literal candidate | Review context |
| Observability | L1: Trust and defensive controls evidence invalidation | Review section |
| Interoperability | L139: literal candidate | Review context |
| Compliance | L9: literal candidate | Review context |
| Testing | L1: Trust and defensive controls evidence invalidation | Review section |
| Implementation plan | L7: literal candidate | Review context |
| Acceptance criteria | L1: Trust and defensive controls evidence invalidation | Review section |
| Traceability | L9: literal candidate | Review context |
| Design decisions | L10: literal candidate | Review context |
| Risks | L161: literal candidate | Review context |
| Open issues | L7: literal candidate | Review context |
| References | L7: literal candidate | Review context |
| Revision history | L27: literal candidate | Review context |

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
