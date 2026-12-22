---
document_id: "SDB-DOC-8C62645D1D4084A45F0D"
title: "Release packaging, publishing and custody job handoffs"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 166
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/RELEASE-HANDOFFS"
contract_level: 1
design_path: "docs/ci-cd/RELEASE-HANDOFFS.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8C62645D1D4084A45F0D-R166-01"]
test_ids: ["TEST-8C62645D1D4084A45F0D-R166-01"]
referenced_requirement_ids: ["P100"]
prior_document_sha256: "b9772cabf1d40e6509d0b7c2457d885e958f84a4fd75a472821bbf7d40c9a823"
source_revision: "Rev145"
coverage_status: "R166 architecture and owner evidence reconciliation; scoped dispositions in register"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "beb2862ba719c35bf0c9a5475772ad19a4521fa3f0722e00daad3e5d5fb60911"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-8C62645D1D4084A45F0D-R166-01","test":"TEST-8C62645D1D4084A45F0D-R166-01","status":"NotRun"}]
---

# Release packaging, publishing and custody job handoffs

**Revision 138 · design only · NotRun.** Logical responsibilities, not installed job identifiers. See the [job graph and separation rules](JOB-GRAPH.md) before assigning jobs or reusable workflows.

## HANDOFF-REL-001

[Control REL-001](RELEASE.md#rel-001) · [Acceptance case](RELEASE-CASES.md#case-rel-001). **NotRun.**

- **Logical owner:** `release-plan`.
- **Authoritative input:** Named request kind and allowed scope from request owner, plus current policy defining design, experiment or profile-qualified product claims
- **Decision and output:** Classify kind before allocating artifact work, bind scope to immutable plan, and hand to package/verify only the allowed evidence claims for that kind.
- **Stop and custody:** Unknown/mismatched kind closes prospective plan; no publish or runtime grant from design structural evidence.

## HANDOFF-REL-002

[Control REL-002](RELEASE.md#rel-002) · [Acceptance case](RELEASE-CASES.md#case-rel-002). **NotRun.**

- **Logical owner:** `release-plan`.
- **Authoritative input:** Approved source authorizer supplies exact commit/tree and, for design ZIP, baseline blob and staged Markdown inventory
- **Decision and output:** Resolve every input to immutable identity and verify approved scope before issuing frozen source tuple; package and rebuild accept that tuple rather than latest branch or alias.
- **Stop and custody:** Refuse drift without replacing approved source; dispose private lookup data and make no visible candidate from changed input.

## HANDOFF-REL-003

[Control REL-003](RELEASE.md#rel-003) · [Acceptance case](RELEASE-CASES.md#case-rel-003). **NotRun.**

- **Logical owner:** `release-plan`.
- **Authoritative input:** Policy owner supplies named kind/target/features and allowed combinations; build evidence producer supplies resolved effective target closure
- **Decision and output:** Compare approved tuple against resolved closure, record optional capabilities disabled unless explicitly allowed, and emit exact target matrix plan for package and verify.
- **Stop and custody:** Unsupported combination refuses admission; do not alternate provider/host or widen features. Closure mismatch never becomes eligible candidate.

## HANDOFF-REL-004

[Control REL-004](RELEASE.md#rel-004) · [Acceptance case](RELEASE-CASES.md#case-rel-004). **NotRun.**

- **Logical owner:** `release-verify`.
- **Authoritative input:** P-SAFE owner and independent reviewers supply assessed source/dependency/generated/linkage closure for approved exact target
- **Decision and output:** Match closure to pinned lock/build identity and resolved effective target actually evaluated, then emit scoped safety-evidence verdict to eligibility join. Retain negatives separately.
- **Stop and custody:** Missing review or disallowed unsafe/FFI/linkage blocks eligibility without accepting lint as proof. Preserve bounded evidence; no publish capability.

## HANDOFF-REL-005

[Control REL-005](RELEASE.md#rel-005) · [Acceptance case](RELEASE-CASES.md#case-rel-005). **NotRun.**

- **Logical owner:** `release-plan`.
- **Authoritative input:** Build environment and supply-chain owners supply reviewed lock, compiler/settings/tool identities, pinned actions/build environment
- **Decision and output:** Freeze lock and build identity before package/rebuild; compare submitted input constraints to policy and record exact version-selection tuple.
- **Stop and custody:** Changed pin or absent build receives new-scope review or NotRun status, not credential issuance or previously authorized rebuild.

## HANDOFF-REL-006

[Control REL-006](RELEASE.md#rel-006) · [Acceptance case](RELEASE-CASES.md#case-rel-006). **NotRun.**

- **Logical owner:** `release-plan`.
- **Authoritative input:** Security/runner policy owner supplies approved separation of untrusted build access and publisher scope; execution owner returns observed grant evidence
- **Decision and output:** Bind execution class and no-sign/no-publish grants in plan, route derived build evidence to verification independent of payload instructions, and compare actual attestable job isolation before relying on its findings.
- **Stop and custody:** Unverified or violated isolation stops release use of associated evidence. Contain/refuse untrusted outputs and retain redacted findings only.

## HANDOFF-REL-007

[Control REL-007](RELEASE.md#rel-007) · [Acceptance case](RELEASE-CASES.md#case-rel-007). **NotRun.**

- **Logical owner:** `release-package`.
- **Authoritative input:** release-plan supplies frozen tuple; artifact-producing job supplies scoped output files and required exact inventory
- **Decision and output:** Stage privately in exclusive candidate namespace, check expected outputs then close upload with complete immutable manifest. Return candidate identity and extent only once complete to release-verify/release-rebuild.
- **Stop and custody:** Partial or lost stage result remains nonreleased and reserved to original attempt; no latest-name pickup, remote exposure or deployment eligibility.

## HANDOFF-REL-008

[Control REL-008](RELEASE.md#rel-008) · [Acceptance case](RELEASE-CASES.md#case-rel-008). **NotRun.**

- **Logical owner:** `release-verify`.
- **Authoritative input:** release-package supplies immutable stage and expected manifest; package policy owns admitted members, path/format and bounds
- **Decision and output:** Read privately under exact scope, compare ordered actual members with expected identities, lengths and whole-archive/member digests, then return scoped integral-package evidence.
- **Stop and custody:** Malformed member, alias, truncation or unexpected content quarantines candidate and drains bounded reads. No automatic repair, extraction outside scope or reassignment of digest.

## HANDOFF-REL-009

[Control REL-009](RELEASE.md#rel-009) · [Acceptance case](RELEASE-CASES.md#case-rel-009). **NotRun.**

- **Logical owner:** `release-package`.
- **Authoritative input:** release-plan hands exact Markdown source inventory and declared design ZIP reproducibility profile from package owner
- **Decision and output:** Construct only normalized design Markdown package and record exact archive/member/toolchain identity before handing to release-verify and optional independent rebuild.
- **Stop and custody:** Reject any executable, Rust source, unapproved metadata or format content. Package remains private until authorized and never proves runtime/P100 closure.

## HANDOFF-REL-010

[Control REL-010](RELEASE.md#rel-010) · [Acceptance case](RELEASE-CASES.md#case-rel-010). **NotRun.**

- **Logical owner:** `release-package`.
- **Authoritative input:** release-plan authorizes exact future product artifact kind/target; build owner supplies immutable outputs, semantic flags and normalization/toolchain inputs
- **Decision and output:** Check output provenance inputs, package approved contents using recorded deterministic assumptions, and record shipped member plus full artifact digest as separate evidence for rebuild/verify.
- **Stop and custody:** Different packaged bytes are not earlier artifact; stop drift or record new candidate without reuse of previous attestation/approval. Nothing is published by package.

## HANDOFF-REL-011

[Control REL-011](RELEASE.md#rel-011) · [Acceptance case](RELEASE-CASES.md#case-rel-011). **NotRun.**

- **Logical owner:** `release-rebuild`.
- **Authoritative input:** release-plan provides frozen input tuple and release-package provides candidate digests, without supplying its built output as reproduction input
- **Decision and output:** Independently materialize source and toolchain in clean context, build/package, then return independently observed digest and lineage comparable to intended original.
- **Stop and custody:** Mismatch or dependent rerun cannot count exact reproduction; retain first source and scoped diff proof. Never silently normalize to force equality or overwrite candidate.

## HANDOFF-REL-012

[Control REL-012](RELEASE.md#rel-012) · [Acceptance case](RELEASE-CASES.md#case-rel-012). **NotRun.**

- **Logical owner:** `release-verify`.
- **Authoritative input:** Verification owners supply observed case results, profile/policy and run identity, including all unexecuted/skipped reasons
- **Decision and output:** Join only same target/profile mandatory cases and recorded executed outcomes; emit exact per-gate Pass/Fail/Skip/NotRun/unsupported evidence and verify eligibility independently.
- **Stop and custody:** Missing/Skip/NotRun required gate blocks scoped release; do not fill proof using similar or weaker profile. Ledger remains truthful with no approval changes.

## HANDOFF-REL-013

[Control REL-013](RELEASE.md#rel-013) · [Acceptance case](RELEASE-CASES.md#case-rel-013). **NotRun.**

- **Logical owner:** `release-verify`.
- **Authoritative input:** release-plan frozen tuple, release-package artifact digest, release-rebuild independent comparison, plus safety/conformance/custody reviewer facts
- **Decision and output:** Join evidence against exact source/artifact/target and policy; produce scoped eligible, blocked or unresolved verdict with explicit unmet gates, separate from approval.
- **Stop and custody:** Mismatching or missing item blocks only this candidate’s release scope, preserving old published artifacts and evidence. No transplant of another candidate's pass.

## HANDOFF-REL-014

[Control REL-014](RELEASE.md#rel-014) · [Acceptance case](RELEASE-CASES.md#case-rel-014). **NotRun.**

- **Logical owner:** `release-verify`.
- **Authoritative input:** Approved dependency/rights owners provide reviewed effective target closure, SBOM/license decisions; release-package provides actual bundled bytes inventory
- **Decision and output:** Compare SBOM and required rights obligations to actual built and packed closure, attach review scope and outcome to candidate eligibility evidence.
- **Stop and custody:** Unreviewed component, lock mismatch or missing packaged member in SBOM blocks release. Do not substitute a manifest-only list or expose confidential review fields.

## HANDOFF-REL-015

[Control REL-015](RELEASE.md#rel-015) · [Acceptance case](RELEASE-CASES.md#case-rel-015). **NotRun.**

- **Logical owner:** `release-attest`.
- **Authoritative input:** Authorized issuer policy and exact verified subject from release-plan, release-package and scoped release-verify evidence
- **Decision and output:** Compare approved kind/source/target/artifact digest/lock/build identity and issue scoped attestation for that immutable subject only. Hand signed proof to independent verification, not directly to publishing.
- **Stop and custody:** Issuer or identity mismatch refuses issue; keep signing material at owner boundary. Attestation never authorizes publication or upgrades experimental artifacts.

## HANDOFF-REL-016

[Control REL-016](RELEASE.md#rel-016) · [Acceptance case](RELEASE-CASES.md#case-rel-016). **NotRun.**

- **Logical owner:** `release-verify`.
- **Authoritative input:** release-attest supplies signed proof; separately governed trust policy supplies expected issuer/chain and revocation scope; release-package supplies exact artifact
- **Decision and output:** Independently verify signer chain, trust, subject bytes and scope/target/source against expected policy, then issue scoped provenance verdict to eligibility/publish gate.
- **Stop and custody:** Do not trust issuer labels embedded in artifact or accept different subject proof. Invalid/revoked result blocks handoff, preserving existing published artifacts.

## HANDOFF-REL-017

[Control REL-017](RELEASE.md#rel-017) · [Acceptance case](RELEASE-CASES.md#case-rel-017). **NotRun.**

- **Logical owner:** `release-package`.
- **Authoritative input:** Evidence producers supply scoped metadata/digests and review references; security policy defines permitted fields and redaction requirements
- **Decision and output:** Build private evidence packet with only allowed fields, recording completeness and disposition without embedding private bytes. Send packet and digest through independent release-verify comparison before publish.
- **Stop and custody:** Leak/unreviewed fields block and route to owner triage without printing values or omitting evidence requirements. No public channel push from package.

## HANDOFF-REL-018

[Control REL-018](RELEASE.md#rel-018) · [Acceptance case](RELEASE-CASES.md#case-rel-018). **NotRun.**

- **Logical owner:** `release-verify`.
- **Authoritative input:** release-package/rebuild establish staged/reproduced facts; eligibility owner policy, publication approval owner and release-resolve supply separately evidenced milestones
- **Decision and output:** Record exact candidate identity and scope across verified/eligible transitions and join later owner authorization/proved publish without inferring stronger status from earlier states.
- **Stop and custody:** Unknown or missing transition evidence leaves last proved claim unchanged; ledger updates neither initiate effects nor permit automatic republish.

## HANDOFF-REL-019

[Control REL-019](RELEASE.md#rel-019) · [Acceptance case](RELEASE-CASES.md#case-rel-019). **NotRun.**

- **Logical owner:** `release-plan`.
- **Authoritative input:** Publication authority supplies explicit exact digest, version, channel/controller, permitted audience and approved evidence scope
- **Decision and output:** Bind a separate scoped publication intent to verified candidate before giving it to the isolated release-publish job; link unresolved blockers rather than granting access.
- **Stop and custody:** Generic write access or changed audience/label lacks approval and stops attempt. Stage stays private; stale intent must be renewed by exact owner, never guessed.

## HANDOFF-REL-020

[Control REL-020](RELEASE.md#rel-020) · [Acceptance case](RELEASE-CASES.md#case-rel-020). **NotRun.**

- **Logical owner:** `release-publish`.
- **Authoritative input:** release-plan provides valid scoped publishing intent, release-verify matching eligibility/provenance and release-package immutable bytes; channel owner supplies approved target
- **Decision and output:** Recompare current scope and fresh no-overwrite eligibility, conduct minimal authorized publish, then request matched remote verification for known result evidence.
- **Stop and custody:** Unexpected occupant/changed destination stops without overwrite. Ambiguous side effect transfers original proof to release-resolve; discard only known-private unborrowed stage resources.

## HANDOFF-REL-021

[Control REL-021](RELEASE.md#rel-021) · [Acceptance case](RELEASE-CASES.md#case-rel-021). **NotRun.**

- **Logical owner:** `release-resolve`.
- **Authoritative input:** release-publish supplies original bounded attempt, digest, destination and uncertain result; authorized channel inspection supplies actual readback
- **Decision and output:** Compare exact artifact/application scope and audience at recorded channel, record known published/partial/unresolved with matching evidence, and return only accounted missing authorized components to publish owner if permitted.
- **Stop and custody:** Never recapture bytes, publish a replacement, widen audience or delete uncertain objects; keep the immutable original attempt and staged evidence until ownership reconciles.

## HANDOFF-REL-022

[Control REL-022](RELEASE.md#rel-022) · [Acceptance case](RELEASE-CASES.md#case-rel-022). **NotRun.**

- **Logical owner:** `release-resolve`.
- **Authoritative input:** Matched final publication proof plus verified profile/provenance, explicit approved audience and remaining blocker summary supplied by release-verify/release-plan
- **Decision and output:** Construct read-only release packet naming exact published bytes and scope for separate deployment authority. Return packet as handoff; no downstream job triggered or permission implied.
- **Stop and custody:** Missing final publication/eligibility yields no operational packet. Even verified output leaves deployment disabled absent independently authorized rollout and conditions.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L10: literal candidate | Review context |
| Scope | L10: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L30: literal candidate | Review context |
| Requirements | L64: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L30: literal candidate | Review context |
| Architecture | L129: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L37: literal candidate | Review context |
| Data model | L29: literal candidate | Review context |
| Interfaces | L1: Release packaging, publishing and custody job handoffs | Review section |
| Behaviour | L29: literal candidate | Review context |
| Algorithms | L21: literal candidate | Review context |
| State management | L12: literal candidate | Review context |
| Integration | L1: Release packaging, publishing and custody job handoffs | Review section |
| Concurrency | L38: literal candidate | Review context |
| Scalability | L39: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L92: literal candidate | Review context |
| Resource safety | L48: literal candidate | Review context |
| Security | L10: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L30: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L19: literal candidate | Review context |
| Serialization | L73: literal candidate | Review context |
| Compatibility | L10: literal candidate | Review context |
| Extensibility | L29: literal candidate | Review context |
| Configuration | L10: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L10: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Implementation plan | L1: Release packaging, publishing and custody job handoffs | Review section |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L11: literal candidate | Review context |
| Design decisions | L11: literal candidate | Review context |
| Risks | L39: literal candidate | Review context |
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

Controlling design references: [RELEASE.md](RELEASE.md) · [DEPLOY-HANDOFFS.md](DEPLOY-HANDOFFS.md).

**REQ-8C62645D1D4084A45F0D-R166-01.** MUST bind candidate artifact and exact variant to independently verified gate record and current release approval; design-only archive handoff, digest match or successful CI is not publication or deployment authority.

**TEST-8C62645D1D4084A45F0D-R166-01 (NotRun; verifies REQ-8C62645D1D4084A45F0D-R166-01).** NotRun: A docs-only bundle arrives with all structural checks but an unrun runtime gate and no approval. Keep private candidate handoff, reject active release mark, and do not launch deployment.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
