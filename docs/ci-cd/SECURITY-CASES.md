---
document_id: "SDB-DOC-DD3ACC47F61D38FF9771"
title: "Workflow trust and defensive controls acceptance cases"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/SECURITY-CASES"
contract_level: 1
design_path: "docs/ci-cd/SECURITY-CASES.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["SEC-001","SEC-002","SEC-003","SEC-004","SEC-005","SEC-006","SEC-007","SEC-008","SEC-009","SEC-010","SEC-011","SEC-012","SEC-013","SEC-014","SEC-015","SEC-016","SEC-017","SEC-018","SEC-019","SEC-020","SEC-021"]
prior_document_sha256: "03727ea2027733585060d59b2b6e3a66b00c1bd7fc4df61d2d76559380ca5d6f"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "415fc5e0bd91bb598563d076a3befad5ebfe79d6dd2aa9adf4c9bcaf771b78e9"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Workflow trust and defensive controls acceptance cases

**Revision 137 · design only · NotRun.** One documentary acceptance case for each original control. Paired controls use synthetic state and do not involve an actual GitHub run, target, publish channel or credential. Read [evidence custody and inter-workflow cases](ACCEPTANCE.md).

## CASE-SEC-001

[Controlling requirement SEC-001](SECURITY.md#sec-001). **NotRun.**

- **Paired fixture:** Positive: ordinary synthetic PR check records base B, proposed H and exactly tested merge M in an isolated credential-free lane. Negative: remove tested commit identity M while leaving the same trusted-looking contributor label.
- **Expected observations:** Positive elicits an untrusted scoped verification record only, not promotion. Negative is blocked for ambiguous subject identity even if repository and human labels match.
- **Reviewer evidence:** Compare run-subject provenance to independently constructed B/H/M manifest and operator-approved event class. No privileged job, secret or published artifact in either branch.

## CASE-SEC-002

[Controlling requirement SEC-002](SECURITY.md#sec-002). **NotRun.**

- **Paired fixture:** Positive: separately justified target-side metadata operation uses reviewed base program and treats proposed branch description solely as data. Negative: same requested metadata operation designates a proposed executable input instead of the reviewed base input.
- **Expected observations:** Positive may read the scoped metadata only. Negative refuses before execution or transfer into elevated context; accepted PR state does not make proposed executable trusted.
- **Reviewer evidence:** Compare pinned program provenance and simulated process/checkout plan with approved base record. No proposed code execution, write elevation or secrets in fixture output.

## CASE-SEC-003

[Controlling requirement SEC-003](SECURITY.md#sec-003). **NotRun.**

- **Paired fixture:** Positive: manual validation request matches approved immutable commit A and workflow revision W. Negative: change requested commit to B while retaining identical display branch name and approval.
- **Expected observations:** Only A may enter authorized lane. B refuses despite matching label; prior approval cannot silently transfer.
- **Reviewer evidence:** Compare exact request/approval subject and decision records using independent immutable IDs; no runner with special rights starts for B and no old evidence is relabeled.

## CASE-SEC-004

[Controlling requirement SEC-004](SECURITY.md#sec-004). **NotRun.**

- **Paired fixture:** Positive: verification job receives only contents read at its effective boundary. Negative: give same job repository write permissions in the modeled effective grant.
- **Expected observations:** Positive passes least-privilege review that only concerns this job. Negative blocks before scheduled use; job success cannot compensate for rights expansion.
- **Reviewer evidence:** Compare independently specified permission table to effective grant artifact, not authored intent. Synthetic review has no API writes or repository changes.

## CASE-SEC-005

[Controlling requirement SEC-005](SECURITY.md#sec-005). **NotRun.**

- **Paired fixture:** Positive: approved scoped call forwards only non-secret input and no ambient caller credentials. Negative: flip to blanket credential inheritance for same callee and purpose.
- **Expected observations:** Positive retains caller restrictions; negative refuses delegation review even if callee claims not to use secrets.
- **Reviewer evidence:** Review caller-to-callee recipient map with fixture capability labels, plus checkout retention policy. No real credential values, authorization or onward transfer.

## CASE-SEC-006

[Controlling requirement SEC-006](SECURITY.md#sec-006). **NotRun.**

- **Paired fixture:** Positive: ordinary PR verification uses synthetic identity label and local test-only capability. Negative: replace synthetic identity with requested production credential class while keeping test target fixed.
- **Expected observations:** Positive remains an isolated test. Negative is a security stop before materializing credential, not a skipped-pass or a substituted live call.
- **Reviewer evidence:** Compare declared and effective identity inventories from fixture control and deny counters. No production API connection, actual credential retrieval or sign-in.

## CASE-SEC-007

[Controlling requirement SEC-007](SECURITY.md#sec-007). **NotRun.**

- **Paired fixture:** Positive: reviewed action owner O and exact immutable full-length revision R match independently approved origin record. Negative: replace revision with display tag T for same owner.
- **Expected observations:** Positive satisfies only immutable origin gate. Negative blocks despite same advertised version, no checkout fallback or runtime invocation.
- **Reviewer evidence:** Compare approved source digest/revision and requested resolution in evidence table. Fixture never downloads or executes action code.

## CASE-SEC-008

[Controlling requirement SEC-008](SECURITY.md#sec-008). **NotRun.**

- **Paired fixture:** Positive: approved outer component has complete resolved immutable nested action and container inputs. Negative: one nested tool has unresolved mutable origin while outer pin remains pristine.
- **Expected observations:** Positive may be assessed across all declared inputs; negative leaves nested supply chain unqualified rather than inheriting trust from wrapper.
- **Reviewer evidence:** Review independent normalized transitive inventory and explicit unknown node. No tool/container startup, unknown download or claimed complete provenance.

## CASE-SEC-009

[Controlling requirement SEC-009](SECURITY.md#sec-009). **NotRun.**

- **Paired fixture:** Positive: actual lock/profile closure lists only reviewed allowed direct/target/macro dependencies. Negative: enable one optional fixture feature that adds an unreviewed transitive build dependency.
- **Expected observations:** Positive crosses dependency policy only, not runtime readiness. Negative blocks target qualification while unrelated met profiles retain their own evidence.
- **Reviewer evidence:** Compare independent expected closure with observed resolved edges and feature coordinates. Do not compile code, silently disable the feature for a misleading pass, or treat safe-looking API as proof.

## CASE-SEC-010

[Controlling requirement SEC-010](SECURITY.md#sec-010). **NotRun.**

- **Paired fixture:** Positive: synthetic scan record ties exact lock to approved scanner version and allowed advisory revision. Negative: substitute unapproved/stale advisory revision without altering scan result.
- **Expected observations:** Positive within policy may satisfy advisory evidence only. Negative is unavailable/unqualified despite identical clean text.
- **Reviewer evidence:** Review independently dated snapshot identity and expected evidence join. No actual network scan or mutation of the lock; clean scan is not a source audit.

## CASE-SEC-011

[Controlling requirement SEC-011](SECURITY.md#sec-011). **NotRun.**

- **Paired fixture:** Positive: modeled target closure includes reviewed build/macro generation and permitted linkage inventory. Negative: an unexpected unreviewed native object enters the link declaration under same safe root lint.
- **Expected observations:** Positive can satisfy source/linkage review for exact fixture. Negative fails Safe Rust closure; compiled root lints would not override.
- **Reviewer evidence:** Compare expansion/output/link plan with an independent allowed file class set; no native object is built, loaded or tested. Record denied scope rather than claims about compiler internals.

## CASE-SEC-012

[Controlling requirement SEC-012](SECURITY.md#sec-012). **NotRun.**

- **Paired fixture:** Positive: proposed untrusted job assigned to declared disposable runner with no internal mount/network. Negative: model one shared writable volume in same assignment.
- **Expected observations:** Positive passes only runner placement control; negative blocks placement, not reroute to another credentialed or persistent host.
- **Reviewer evidence:** Compare allocated boundary to independent runner policy plus absence of mount/endpoint grants. No machine attachment, provisioning or execution in fixture.

## CASE-SEC-013

[Controlling requirement SEC-013](SECURITY.md#sec-013). **NotRun.**

- **Paired fixture:** Positive: trusted job uses verified fresh runner instance after discarded prior disposable runner. Negative: same physical runner state is reused without reprovisioning evidence.
- **Expected observations:** Positive can qualify assignment after independent isolation check. Negative refuses trusted schedule despite previous job nominally succeeding.
- **Reviewer evidence:** Review fixture allocation, teardown and clean identity sequence and an explicit lack of residue on positive. No actual runner or retired storage is reused.

## CASE-SEC-014

[Controlling requirement SEC-014](SECURITY.md#sec-014). **NotRun.**

- **Paired fixture:** Positive: optional cache restore is scoped to approved trust class and locked inputs, verified as convenience. Negative: same artifact contents are labeled as produced in another trust class.
- **Expected observations:** Positive restore may supply nonauthoritative data after independent verification. Negative discards cache and uses only separately qualified clean inputs, or reports unavailable.
- **Reviewer evidence:** Compare independent domain and lock binding to requested cache metadata; no secret bytes, executable promotion or runtime restore in worksheet.

## CASE-SEC-015

[Controlling requirement SEC-015](SECURITY.md#sec-015). **NotRun.**

- **Paired fixture:** Positive: allowlisted trusted job targets approved exact cache-write domain. Negative: change producer trust to proposal lane, keeping target key/domain.
- **Expected observations:** Positive can be authorized only within registered domain. Negative write denied without a prefix fallback or copying result into another trusted namespace.
- **Reviewer evidence:** Review effective write policy, mock operation counters and unchanged trusted cache record. No actual cache writes/read API nor security proof from a cache hit.

## CASE-SEC-016

[Controlling requirement SEC-016](SECURITY.md#sec-016). **NotRun.**

- **Paired fixture:** Positive: a review step reads bounded inert artifact with exact digest, test run, expected type and source binding. Negative: change only source binding to unrelated run/revision.
- **Expected observations:** Positive may summarize scoped claim but cannot execute artifact. Negative rejects before reading/using its content for trusted assurance.
- **Reviewer evidence:** Independent approved artifact identity table and safe metadata parse record; no archive extraction, executable use or release promotion.

## CASE-SEC-017

[Controlling requirement SEC-017](SECURITY.md#sec-017). **NotRun.**

- **Paired fixture:** Positive: permitted external event field maps to one allowlisted data option. Negative: replace its value with a syntactically unrecognized control-shaped fixture label, without including executable payload.
- **Expected observations:** Positive selects ordinary bounded option. Negative sanitizes/refuses and cannot affect invocation, privilege, paths or control stream.
- **Reviewer evidence:** Compare typed permitted input grammar and denied routing counters; no shell code or actual workflow injection artifacts are produced.

## CASE-SEC-018

[Controlling requirement SEC-018](SECURITY.md#sec-018). **NotRun.**

- **Paired fixture:** Positive: test dependency metadata names an approved mirror and exact immutable artifact digest. Negative: change only destination to unapproved mirror, leaving label and digest offer identical.
- **Expected observations:** Positive may qualify that fetch plan under separately checked availability. Negative blocks egress without default downloading elsewhere or declaring success.
- **Reviewer evidence:** Compare fixture allowlist and simulated outbound decision; no network requests or credentials, and no dependence on display mirror name alone.

## CASE-SEC-019

[Controlling requirement SEC-019](SECURITY.md#sec-019). **NotRun.**

- **Paired fixture:** Positive: approved CI policy revision and current proposed trusted-use revision are exact same input identity. Negative: replace current revision after review with different token-permission declaration.
- **Expected observations:** Positive passes control-plane review binding. Negative invalidates approval and requires exact re-review before activation regardless of successful PR verification.
- **Reviewer evidence:** Compare independent protection/approval record and effective permission delta; no actual change to rulesets, workflows, permissions or review status.

## CASE-SEC-020

[Controlling requirement SEC-020](SECURITY.md#sec-020). **NotRun.**

- **Paired fixture:** Positive: projected diagnostic uses synthetic safe fields and bounded retention. Negative: include an undeclared credential-shaped placeholder field with no real secret value.
- **Expected observations:** Positive safe artifact may enter approved evidence audience. Negative suppresses/quarantines visibility and retires buffer, not rely on best-effort masking or widen access.
- **Reviewer evidence:** Compare inspected permitted projection and audience/retention decisions from independent fixture. No actual secret material or file publication; failure logs get same policy.

## CASE-SEC-021

[Controlling requirement SEC-021](SECURITY.md#sec-021). **NotRun.**

- **Paired fixture:** Positive: synthetic CI incident remains stopped until owner records reviewed clean identity and reverified inputs through closure. Negative: omit clean-runner proof while keeping suggested restart and artifact list unchanged.
- **Expected observations:** Positive may authorize review of a fresh run within exact restored scope, not retroactive clean status. Negative stays isolated/stopped and cannot consume tainted artifacts.
- **Reviewer evidence:** Retain safe owner approval chain, affected run identities and absence of rerun/promotion in negative. No actual incident notification, external disclosure or runner changes.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L41: literal candidate | Review context |
| Scope | L73: literal candidate | Review context |
| Ownership | L57: literal candidate | Review context |
| Does not own | L26: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L90: literal candidate | Review context |
| Invariants | L59: literal candidate | Review context |
| Architecture | L65: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L73: literal candidate | Review context |
| Data model | L10: literal candidate | Review context |
| Interfaces | L17: literal candidate | Review context |
| Behaviour | L1: Workflow trust and defensive controls acceptance cases | Review section |
| Algorithms | L11: literal candidate | Review context |
| State management | L18: literal candidate | Review context |
| Integration | L41: literal candidate | Review context |
| Concurrency | L73: literal candidate | Review context |
| Scalability | L129: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L65: literal candidate | Review context |
| Security | L1: Workflow trust and defensive controls acceptance cases | Review section |
| Privacy | L11: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | L163: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L9: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L58: literal candidate | Review context |
| Extensibility | L73: literal candidate | Review context |
| Configuration | L43: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Interoperability | L137: literal candidate | Review context |
| Compliance | L43: literal candidate | Review context |
| Testing | L1: Workflow trust and defensive controls acceptance cases | Review section |
| Implementation plan | L1: Workflow trust and defensive controls acceptance cases | Review section |
| Acceptance criteria | L1: Workflow trust and defensive controls acceptance cases | Review section |
| Traceability | L7: literal candidate | Review context |
| Design decisions | L27: literal candidate | Review context |
| Risks | L163: literal candidate | Review context |
| Open issues | L7: literal candidate | Review context |
| References | L7: literal candidate | Review context |
| Revision history | L25: literal candidate | Review context |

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
