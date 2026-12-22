---
document_id: "SDB-DOC-5C104EE2AD7E5A36DE15"
title: "Release packaging, provenance and custody"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/RELEASE"
contract_level: 1
design_path: "docs/ci-cd/RELEASE.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["P100"]
prior_document_sha256: "82e73d608cc014627427476888f210886e1156c9dcfbc684387a95a84168a6ff"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9214d2dcacb30c55afe7116335869d1df356939400d4b965cfad396544515eb3"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Release packaging, provenance and custody

**Revision 136 · design only · NotRun.** Scope: release.yml. These are contract requirements for future workflow implementation, not executable job definitions. See [workflow topology](PIPELINE.md) for events, required check ownership, and enablement order.

Platform references: [GitHub artifact attestations](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations).

## REL-001

**Release kind separation.**

- **Input:** Any pipeline request or ledger record
- **Required behavior:** Classify the requested result as design-package check, experimental build evidence or explicitly qualified product release; attach kind and scope to every candidate and evidence reference. Repo/PR approval, structural ZIP verification and NotRun worksheets never become runtime or release approvals.
- **Evidence or refusal:** Unknown kind or mismatched scope refuses promotion; the present Markdown-only package may pass design checks only.

## REL-002

**Source identity pin.**

- **Input:** Start of any artifact build or packaging run
- **Required behavior:** Resolve exact approved source commit/tree and, for a design ZIP, pinned baseline blob and staged document inventory; freeze all inputs before starting and record their identities separately.
- **Evidence or refusal:** Refuse moving aliases and source drift; a reproduced old commit does not qualify new source.

## REL-003

**Authorized target matrix.**

- **Input:** Build target selection
- **Required behavior:** Use reviewed allowlist for exact release kind, target, features and policy version, with experiments and every unqualified optional profile disabled by default. Compute resolved features for the target and inspect resolved closure, not manifest intent alone.
- **Evidence or refusal:** Unknown or implicitly promoted combination is unsupported; no replacement host, provider or profile on failure.

## REL-004

**Safe rust entire closure.**

- **Input:** Before admitting any build that will count for release
- **Required behavior:** Require P-SAFE owner-reviewed effective closure for source, dependencies, proc macros, build scripts, generated Rust and tooling within the claimed target; exclude unsafe Rust, native FFI, hidden linkage and unverified overrides.
- **Evidence or refusal:** Unknown closure or forbidden linkage blocks countable release evidence; a local lint pass cannot replace independent closure review.

## REL-005

**Dependency lock and toolchain.**

- **Input:** Dependency resolution or runner/toolchain change
- **Required behavior:** Bind approved lock snapshot, exact compiler/build tools, target settings, flags and allowlisted pinned actions/build environment to candidate record. Use unchanged dependencies and make any resolution or image change reviewable as a new candidate.
- **Evidence or refusal:** Unresolved or modified pin never counts for an older candidate; absence of the planned implementation makes build NotRun, not passed.

## REL-006

**Untrusted build isolation.**

- **Input:** PR, generated content or otherwise untrusted build input
- **Required behavior:** Separate compile/test jobs from authority-bearing publishing work; run with least privilege and no production, signing or publishing credentials, and do not interpret generated artifact files as pipeline instructions.
- **Evidence or refusal:** Isolation loss invalidates evidence from that run; record sanitized denial, not secrets, and do not pass its outputs directly to trusted publication.

## REL-007

**Immutable staging unit.**

- **Input:** Worker produces candidate files
- **Required behavior:** Assign an immutable candidate identity to approved source/target/toolchain plus exact output inventory; stage privately in exclusive namespace and require final complete manifest before a consumer can accept it.
- **Evidence or refusal:** Interrupted or incomplete upload remains private and unidentified by latest-name guesses; stage is not published or deployable.

## REL-008

**Output membership manifest.**

- **Input:** Artifact stage reaches candidate verification
- **Required behavior:** Verify exact expected regular members, normalized safe paths, media kinds, sizes and bytes before counting artifact complete; hash ordered member inventory and whole archive separately.
- **Evidence or refusal:** Reject path traversal, case aliases, duplicates, links, extra/missing or unsupported members, over-budget expansion and truncated input. No opportunistic repair or repack masked as same digest.

## REL-009

**Deterministic design zip.**

- **Input:** Design Markdown package requested
- **Required behavior:** Use the recorded deterministic ZIP convention with lexical member order, fixed eligible metadata and pinned packaging toolchain; include only permitted Markdown documents and compare normalized inventory and exact archive digest.
- **Evidence or refusal:** No Rust sources, binaries or executable workflow bytes in design ZIP; compressor drift may prove equal members only, never exact ZIP equivalence or P100 closure.

## REL-010

**Deterministic product package.**

- **Input:** Executable/package target later eligible
- **Required behavior:** Name deterministic build and compressed-package assumptions separately; normalize declared inputs and supported provenance fields while preserving exact semantic build flags. Bind each shipped executable/data asset and complete product archive to immutable digest.
- **Evidence or refusal:** An archive bundle with equal contents but different bytes is a new candidate or an explicitly described reproducibility limit, not the earlier attested release.

## REL-011

**Independent rebuild check.**

- **Input:** Reproducibility required for target
- **Required behavior:** Reproduce from same immutable source and reviewed inputs in separate clean qualification environment; compare independent outputs and toolchain/context records, not merely downloaded copy or two checksum invocations on shared bytes.
- **Evidence or refusal:** Mismatch or non-independent check blocks exact reproducibility claim. Keep expected/observed digests and safe scope of differences without silently recanonicalizing bytes.

## REL-012

**Profile notrun honesty.**

- **Input:** Results leave verification jobs
- **Required behavior:** Keep Pass, Fail, Skip, NotRun and unsupported outcomes distinct for each mandatory gate, target and fixture. Only actual executed positive/negative evidence from named qualified profile counts; report optional absence without enabling feature.
- **Evidence or refusal:** Required skip, missing evidence or unchecked target blocks release eligibility; synthetic D1C, logical AP1 or G1-V runs cannot substitute for protected, distributed or durable targets.

## REL-013

**Release evidence join.**

- **Input:** Eligibility evaluation for one candidate
- **Required behavior:** Join source, dependency/safety, suite and reproducibility records against exact target/profile and artifact digests; include retained independent reviewer proof and applicable operation/custody/recovery gates.
- **Evidence or refusal:** Do not splice passes from similarly named commits, feature sets, providers or artifacts. Unmatched evidence blocks only scoped claim and leaves prior release unaffected.

## REL-014

**Sbom and license proof.**

- **Input:** Binary/package candidate inventory completed
- **Required behavior:** Bind reviewed dependency inventory/SBOM and license obligations to actual effective built target closure, including bundled assets/build inputs as required by policy. Record release-scoped safety/security/rights decisions without including internal secrets.
- **Evidence or refusal:** Missing review or mismatch to lock/packaged output blocks publication eligibility; a manifest-only SBOM cannot stand in for actual closure.

## REL-015

**Scoped attestation subject.**

- **Input:** Approved attestation request
- **Required behavior:** Require verified authorized attestation issuer and bind exact immutable artifact digest, source commit/tree, build identity, target/profile, toolchain/lock and evidence references. Clearly label design-only/experimental scope; issuance is separate from publication intent.
- **Evidence or refusal:** Attestation absent, stale, unsigned, unverifiable or scoped to another kind/subject cannot elevate candidate, regardless of valid signatures on a neighboring artifact.

## REL-016

**Independent attestation verification.**

- **Input:** Before release decision or artifact handoff
- **Required behavior:** Verify subject and sig/provenance chain under separately pinned trust, checking exact expected source, artifact digest, audience, target and evidence policy before making release claim. Do not derive trust root from artifact or publisher-supplied untrusted fields.
- **Evidence or refusal:** Matching bytes without trusted provenance remain merely bytes; mismatch or revoked trust stops handoff, preserving safe evidence and known prior artifacts.

## REL-017

**Secret free evidence packet.**

- **Input:** Build evidence, logs and manifests assembled
- **Required behavior:** Store only required scoped metadata, digests, reviewer proof and redacted diagnostics in the release candidate evidence packet; keep private paths, tokens, credentials, dataset content and signing material out of artifact, manifest and logs.
- **Evidence or refusal:** A leak or unreviewed metadata field blocks publication and requires owner triage; artifact omission/redaction must not falsify disposition or hide missing proof.

## REL-018

**Candidate release ledger.**

- **Input:** Eligibility decision and repeated requests
- **Required behavior:** Maintain distinct inspectable states for candidate built, independently verified, eligible under named target, explicitly approved for publication and known published. Tie every transition to exact existing identity, policy version and owner evidence.
- **Evidence or refusal:** An eligible or attested candidate is not published; missing or ambiguous decision status is not approval or safe re-publication.

## REL-019

**Audience and channel intent.**

- **Input:** Proposed external artifact availability
- **Required behavior:** Require explicit approval for this artifact digest, intended channel/controller, version label, disclosure audience and attached evidence before effects. Staged files remain private by default; mature/later profiles remain absent or explicitly unsupported.
- **Evidence or refusal:** Generic repo write access, tag or build approval cannot widen audience, publish signed bytes or trigger deployment. Stale approval needs exact owner reconfirmation.

## REL-020

**Atomic no overwrite publish.**

- **Input:** Authorized publishing attempt under exact approved channel
- **Required behavior:** Requalify policy, target digest/identity and provenance immediately before fresh-channel publication with no silent overwrite; verify remote received artifact/evidence under authorized destination. Keep authorized alias matching separate from actual bytes.
- **Evidence or refusal:** Unexpected existing version or changed destination refuses without modifying it. A successful build or minted release label never confirms external availability.

## REL-021

**Publish uncertainty resolution.**

- **Input:** Lost acknowledgement or partial release channel result
- **Required behavior:** Preserve original scoped attempt and digest, inspect authorized channel and reconcile actual exact bytes and audience before stating success, retrying or cleanup; only missing permitted components may be sent after accounted review.
- **Evidence or refusal:** Do not recapture/rebuild under existing label, overwrite unknown remote object, widen visibility or report definitively unpublished without proof.

## REL-022

**Deployment packet boundary.**

- **Input:** Completed and verified publication intended for another workflow
- **Required behavior:** Return immutable published digest, qualified profile and allowed audience, provenance/evidence links and relevant blockers as a handoff to independent deployment authority. This packet never starts deployment or weakens its separate opt-in/change controls.
- **Evidence or refusal:** Publish success, enabled build feature and rollout permission are distinct. Without downstream authorization and separately verified conditions, deploy state stays disabled and unchanged.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L12: literal candidate | Review context |
| Scope | L12: literal candidate | Review context |
| Ownership | L36: literal candidate | Review context |
| Does not own | L12: literal candidate | Review context |
| Requirements | L12: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L33: literal candidate | Review context |
| Invariants | L12: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L28: literal candidate | Review context |
| Data model | L11: literal candidate | Review context |
| Interfaces | L11: literal candidate | Review context |
| Behaviour | L69: literal candidate | Review context |
| Algorithms | L76: literal candidate | Review context |
| State management | L60: literal candidate | Review context |
| Integration | L60: literal candidate | Review context |
| Concurrency | L41: literal candidate | Review context |
| Scalability | L69: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L73: literal candidate | Review context |
| Resource safety | L17: literal candidate | Review context |
| Security | L12: literal candidate | Review context |
| Privacy | L137: literal candidate | Review context |
| Errors | L13: literal candidate | Review context |
| Reliability | L29: literal candidate | Review context |
| Recovery | L108: literal candidate | Review context |
| Persistence | L20: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L28: literal candidate | Review context |
| Extensibility | L28: literal candidate | Review context |
| Configuration | L28: literal candidate | Review context |
| Observability | L12: literal candidate | Review context |
| Interoperability | L155: literal candidate | Review context |
| Compliance | L28: literal candidate | Review context |
| Testing | L12: literal candidate | Review context |
| Implementation plan | L12: literal candidate | Review context |
| Acceptance criteria | L21: literal candidate | Review context |
| Traceability | L12: literal candidate | Review context |
| Design decisions | L131: literal candidate | Review context |
| Risks | L29: literal candidate | Review context |
| Open issues | L12: literal candidate | Review context |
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
