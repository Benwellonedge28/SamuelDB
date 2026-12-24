---
document_id: "SDB-DOC-88AACE80E4896432161A"
title: "Contract: crates/samueldb-security/src/policy_fence.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-security/src/policy_fence.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/policy_fence.contract.md"
implementation_path: "crates/samueldb-security/src/policy_fence.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-88AACE80E4896432161A-R152-01","REQ-88AACE80E4896432161A-R152-02","REQ-88AACE80E4896432161A-R163-01","REQ-88AACE80E4896432161A-R167-01","REQ-88AACE80E4896432161A-R193-01","REQ-88AACE80E4896432161A-R196-01","REQ-88AACE80E4896432161A-R197-01","REQ-88AACE80E4896432161A-R234-01"]
test_ids: ["TEST-88AACE80E4896432161A-5396811B67","TEST-88AACE80E4896432161A-0DE88809FB","TEST-88AACE80E4896432161A-R152-01","TEST-88AACE80E4896432161A-R152-02","TEST-88AACE80E4896432161A-R163-01","TEST-88AACE80E4896432161A-R167-01","TEST-88AACE80E4896432161A-R193-01","TEST-88AACE80E4896432161A-R196-01","TEST-88AACE80E4896432161A-R197-01","TEST-88AACE80E4896432161A-R234-01"]
referenced_requirement_ids: ["SEC-A01"]
prior_document_sha256: "9690db1a6043f1ea45ad4bf2385c5c1ba90e0ccb85d244e398c42026e39be711"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0658f8ec71eb114c91d32a5c8b88457be062bfbf706f26ec8eb575cfb81f23ac"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-88AACE80E4896432161A-0DE88809FB"],"verification":["TEST-88AACE80E4896432161A-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-88AACE80E4896432161A-R152-01","test":"TEST-88AACE80E4896432161A-R152-01","status":"NotRun"},{"requirement":"REQ-88AACE80E4896432161A-R152-02","test":"TEST-88AACE80E4896432161A-R152-02","status":"NotRun"},{"requirement":"REQ-88AACE80E4896432161A-R163-01","test":"TEST-88AACE80E4896432161A-R163-01","status":"NotRun"},{"requirement":"REQ-88AACE80E4896432161A-R167-01","test":"TEST-88AACE80E4896432161A-R167-01","status":"NotRun"},{"requirement":"REQ-88AACE80E4896432161A-R193-01","test":"TEST-88AACE80E4896432161A-R193-01","status":"NotRun"},{"requirement":"REQ-88AACE80E4896432161A-R196-01","test":"TEST-88AACE80E4896432161A-R196-01","status":"NotRun"},{"requirement":"REQ-88AACE80E4896432161A-R197-01","test":"TEST-88AACE80E4896432161A-R197-01","status":"NotRun"},{"requirement":"REQ-88AACE80E4896432161A-R234-01","test":"TEST-88AACE80E4896432161A-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact general release scope/lease representation and sink resolution protocol; local Q0 scope remains separately governed."}
r196_review: {"disposition":"SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["SEC1-LOCAL-CUSTODY: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-security/src/policy_fence.rs

**Proposed Safe Rust source, not implemented.** Owner: security. [Profile](../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [Publication fence](../../../docs/implementation/174-auth1-live-revocation-and-publication.md) · [Safe Rust](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Track effective policy and fact generation; give authorized bounded response gate or typed refusal without exposing old grants.

## Required acceptance
A09–A12; never reuse stale epoch or bypass unknown order.

## Derived export custody and destination proof (R078)

Fence recipient, current classification, exact review, key/custody generation and qualified manifest publication together at existing authority release. Key rotation or withdrawal before release prevents stale publication; unknown prior publish resolves original intent first.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**SealProjection(private candidate, observed scope/fact generations, live response gate) → permitted projection or suppression/refusal.** Compare required generations before assigning release ownership. Change an authorization-relevant fact after buffering but before release: public sink receives neither stale bytes nor provisional count, and the verifier releases private reservation. Previously published facts are not retroactively uncommitted.

## Paired interface R089 · O07

[Integration rule O07](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o07) · [Counterpart](../../../crates/samueldb-observability/src/redaction.contract.md).

**O07 producer → Observability Redaction (crates/samueldb-observability/src/redaction.rs).** Compare the private candidate's captured fact and policy generations with live release evidence before transferring publication ownership. Current candidate can enter its already qualified audience sink; revoked event gets no release lease, and private preparation quota is refunded exactly once.

## Implementation acceptance R094-OPS-18

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**SEC-A01.** Stage candidate under fact/policy generation P, then change its relevant fact before release. Exactly zero staged bytes/counts leave the gate. Unchanged current authorized candidate releases once under its bounded grant; duplicated release attempt cannot reuse a spent grant. Keep prior authoritative effects unchanged.

## End-to-end schedule R098-O06-3

[Implementation schedule O06](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o06) · [Step 1](../../../crates/samueldb-security/src/privacy.contract.md#end-to-end-schedule-r098-o06-1) · [Step 2](../../../crates/samueldb-security/src/share_grant.contract.md#end-to-end-schedule-r098-o06-2). Documentary acceptance only; not executed.

**O06 · Release.** Compare exact recipient, derivative version, observed policy generation and required custody evidence at publication. Unchanged eligible run releases one permitted batch; withdrawal after stage releases zero bytes and no hidden counts. Resolve any original uncertain release before a separately allowed retry; never infer rollback from blocked future batches.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Release-fence signoff.** Record candidate generation, actual release fence evaluation and independently measured allowed sink bytes. Interleave a relevant fact change after staging but before publication; no payload/count escapes and recorded policy reason stays scoped. If rechecking original disposition later, never infer historical rollback from denied future release.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Take current AuthorizationDecision, exact verified fact generations and private output candidate from the owning path. Pass only the permitted bounded projection through the existing AUTH1 release barrier, with no authority transfer to the output renderer. Unknown ordering or mismatched generation suppresses publication; this fence does not reverse prior owner decisions or grant alternate scope.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

**Failure decisions:** Unverified fact or stale scope before release prevents public candidate construction; discard private staging and resubmit only with fresh authorized context. If revocation wins against a prepared publication, emit no new bytes; if release was already confirmed, do not infer undo or grant more. Unknown transfer ordering must resolve original publication under allowed scope before further emission.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/174-auth1-live-revocation-and-publication.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

A release authorization applies to the exact bounded candidate and required current production facts; projected bytes prepared earlier remain private until authorized release. If order between revoke and publication cannot be established by owner/fence, suppress new publication and resolve original disposition where supported. Do not turn revocation into rollback of already committed or already released evidence.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Live governed publication is required wherever a separately qualified AUTH1/W1/protected disclosure claims it, not proof that those profiles follow from G1-V. Require actual gate ordering evidence for revoked epoch before publication and no leaked output, distinct from owner decision. If fence remains unproved, withhold protected/distributed projected release and leave prior owner effects intact.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Security operates on core/types/resource/platform/error inputs; no direct query/server/observability or transaction dependencies to bypass owner result flow. Live release compares exact qualified context and current policy facts before outbound projection, and withholds stale evidence. Receipt commitment stays with owner; refusal cannot reverse confirmed effect or mint another disposition.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**AUTH1 publication worksheet.** Compute eligible private result and pause at owner release gate. One branch releases exactly once while facts remain current; revoke relevant policy fact before release in second branch and observe no public rows/counts. Capture independently measured sink bytes and fence generation comparison, private cleanup counters and any unchanged owner disposition, not staged plaintext.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L19: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R128 | Review section |
| Requirements | L19: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R108 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L11: Derived export custody and destination proof (R078) | Review section |
| Behaviour | L55: literal candidate | Review context |
| Integration | L15: Implementation handoff R086 | Review section |
| Concurrency | L1: Contract: crates/samueldb-security/src/policy_fence.rs | Review section |
| Scalability | L6: literal candidate | Review context |
| Determinism | L49: literal candidate | Review context |
| Resource safety | L19: literal candidate | Review context |
| Security | L1: Contract: crates/samueldb-security/src/policy_fence.rs | Review section |
| Errors | L51: Failure decisions R112 | Review section |
| Recovery | L51: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R122 | Review section |
| Observability | L39: Implementation sign-off evidence R103 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-88AACE80E4896432161A-5396811B67 | 39 | evidence_group |
| TEST-88AACE80E4896432161A-0DE88809FB | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R086; L20: **SealProjection(private candidate, observed scope/fact generations, live response gate) → permitted projection or suppression/refusal.** Compare required generations before assigning release ownership. Change an authorization-relevant fact after buffering but before release: public sink receives neither stale bytes nor provisional count, and the verifier releases private reservation. Previously published facts are not retroactively uncommitted. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R128; L74: **Dependency guard:** Security operates on core/types/resource/platform/error inputs; no direct query/server/observability or transaction dependencies to bypass owner result flow. Live release compares exact qualified context and current policy facts before outbound projection, and withholds stale evidence. Receipt commitment stays with owner; refusal cannot reverse confirmed effect or mint another disposition.; existing IDs TEST-88AACE80E4896432161A-0DE88809FB | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R112; L56: **Failure decisions:** Unverified fact or stale scope before release prevents public candidate construction; discard private staging and resubmit only with fresh authorized context. If revocation wins against a prepared publication, emit no new bytes; if release was already confirmed, do not infer undo or grant more. Unknown transfer ordering must resolve original publication under allowed scope before further emission. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R132; L80: **AUTH1 publication worksheet.** Compute eligible private result and pause at owner release gate. One branch releases exactly once while facts remain current; revoke relevant policy fact before release in second branch and observe no public rows/counts. Capture independently measured sink bytes and fence generation comparison, private cleanup counters and any unchanged owner disposition, not staged plaintext.; existing IDs TEST-88AACE80E4896432161A-0DE88809FB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Release gate consumes the private candidate, exact intended recipient and derivative, captured fact/policy generations, current authorization and qualified release grant. It returns a scoped one-use publication lease or typed suppression/refusal; it does not relabel stale authority or certify that a downstream sink actually delivered.

Related controlling paths: [redaction.contract.md](../../samueldb-observability/src/redaction.contract.md) · [share_grant.contract.md](share_grant.contract.md) · [174-auth1-live-revocation-and-publication.md](../../../docs/implementation/174-auth1-live-revocation-and-publication.md).


**REQ-88AACE80E4896432161A-R152-01.** The gate MUST reject publication when the captured derivative and recipient do not agree with current release evidence, even if the policy generation itself is unchanged.

**TEST-88AACE80E4896432161A-R152-01 (NotRun; verifies REQ-88AACE80E4896432161A-R152-01).** NotRun: Create private export E for recipient A, present otherwise matching release evidence for recipient B at the same policy generation. Observe no publication lease and no exported bytes or counts; then a correctly scoped fresh candidate succeeds.

**REQ-88AACE80E4896432161A-R152-02.** An unknown outcome of attempted publication MUST be resolved under the original release intent before retry, without inferring failure from loss of reply.

**TEST-88AACE80E4896432161A-R152-02 (NotRun; verifies REQ-88AACE80E4896432161A-R152-02).** NotRun: Permit one candidate E, inject lost response after the authoritative sink accepts it, and retry the original intent. Assert the original outcome resolves through its recorded evidence, the sink still has one eligible record, and an unrelated recipient cannot use that evidence.

**Applicability:** Policy/fact freshness and recipient binding govern release ownership. Serialization of payload bytes and durable sink outcomes remains with the authority producing them; an internal lease must not introduce a private-to-public identifier encoding.

**Open before D4:** Exact runtime lease representation, synchronization protocol and authoritative sink outcome interface need implementation evidence. No active release capability is established by this clarification.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected-candidate defensive authority boundary only. Preserve each existing profile. No new policy grammar, cryptographic mechanism, dependency edge, data effect or release authority.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-88AACE80E4896432161A-R163-01.** MUST revalidate current independently scoped release authority at final visibility even if the protected data root remains unchanged. A root/policy observation used during private verification cannot authorize later publication after scope or recipient change. A previously attempted ambiguous publication is resolved only under its original intent, not retried under successor authority.

**TEST-88AACE80E4896432161A-R163-01 (NotRun; verifies REQ-88AACE80E4896432161A-R163-01).** NotRun: Keep identical authenticated archive bytes and root; expire recipient authorization after verification but before visibility. The publication returns scoped refusal and neither data nor later receipt existence; if original publication was attempted with lost reply, use only original-intent resolution.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V-Q0 synthetic local typed reference read only. Transaction owns finish settlement through the same Core lifecycle guard as public close and revocation; Security determines grant sufficiency; Resource owns accounting and ticket custody. Existing cells, formats, graph, and policy engines remain unchanged.

Controlling design references: [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [authorization.contract.md](authorization.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-88AACE80E4896432161A-R167-01.** MUST order local grant revocation and Q0 result ownership transfer under the same owner guard and compare a no-wrap, incarnation-bound scope revision prepared and read without external callbacks. Fence-first denies transfer; transfer-first permits exactly one already-issued result; neither retroactive recall nor later disclosure is inferred. Missing/current basis mismatch fails closed.

**TEST-88AACE80E4896432161A-R167-01 (NotRun; verifies REQ-88AACE80E4896432161A-R167-01).** NotRun: Schedule deterministic ties in both orders: fence-first no result and detached cleanup once; transfer-first exactly one envelope held by recipient, a new operation denied, and later fence cannot reclaim the previously transferred charge.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

A release candidate is private until current owner scope/incarnation binding, grant and selected projection/recipient agree at the existing publication gate. Revocation after ownership transfer cannot retrospectively reclaim recipient custody; revocation before gate denies new transfer. Publication ambiguity resolves by original intent, not another disclosure.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [permission.contract.md](../../samueldb-extension-api/src/permission.contract.md) · [share_grant.contract.md](share_grant.contract.md).

**REQ-88AACE80E4896432161A-R193-01.** No release of a private candidate under stale authorization after fence-first ordering.

**TEST-88AACE80E4896432161A-R193-01 (NotRun; verifies REQ-88AACE80E4896432161A-R193-01).** Private candidate complete, old grant fenced before transfer; prove no recipient custody, detach cleanup once. If transfer preceded fence, recipient custody exists once and no later transfer allowed.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact general release scope/lease representation and sink resolution protocol; local Q0 scope remains separately governed..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Own exclusive local metadata publication guard and moved transfer proposal. Match instance/tenant + generation, expected next sequence, full basis and separate current positive observed release fact, cancellation/closed; only then checked sequence commit and return private transfer observation. Revoke increments generation, closes on overflow, denies prepared old-generation work. No data bytes or live gate; no owner effect outside state.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [policy_admin.contract.md](policy_admin.contract.md) · [privacy.contract.md](privacy.contract.md) · [share_grant.contract.md](share_grant.contract.md) · [retention.contract.md](retention.contract.md) · [audit.contract.md](audit.contract.md) · [lib.contract.md](lib.contract.md) · [174-auth1-live-revocation-and-publication.md](../../../docs/implementation/174-auth1-live-revocation-and-publication.md) · [172-auth1-permission-and-policy-decision.md](../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [309-governance-publication-fence-reconciliation.md](../../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [286-p048-signed-audit-records.md](../../../docs/implementation/286-p048-signed-audit-records.md).

**REQ-88AACE80E4896432161A-R196-01.** SEC1 fence MUST order local metadata transfer and revocation under exclusive state; old scope cannot replay or reclaim prior historical observation.

**TEST-88AACE80E4896432161A-R196-01 (NotRun; verifies REQ-88AACE80E4896432161A-R196-01).** SEC1-F: proposal at gen7 sequence1, revoke then apply ⇒ refuse; apply first ⇒ transfer observation once, later revoke does not change it; duplicate sequence rejects; exhausted generation closes new transfers.

**Design handoff disposition:** SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-security/src/policy_fence.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): SEC1-LOCAL-CUSTODY. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-88AACE80E4896432161A-R197-01.** Preserve exact approved role crates/samueldb-security/src/policy_fence.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-88AACE80E4896432161A-R197-01 (NotRun; verifies REQ-88AACE80E4896432161A-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-security/src/policy_fence.contract.md membership and scope SEC1-LOCAL-CUSTODY with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Exclusive inert metadata transfer and revoke order

**REQ-88AACE80E4896432161A-R234-01.** Owner local exclusive state and moved private proposal bind exact instance/tenant/generation/full basis, next sequence, nonzero intent/envelope and current release fact. Apply records sequence only after exact recheck and no cancellation; revoke closes, increments generation checked or closes on overflow. Noncopy local observation is not delivery.

**TEST-88AACE80E4896432161A-R234-01 (NotRun; verifies REQ-88AACE80E4896432161A-R234-01).** Transfer first versus revoke, duplicate sequence refusal, exhausted generation closed; raw observation construction compile-negative.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.
