---
document_id: "SDB-DOC-864859F7DB07F75E4EDE"
title: "Rust contract: crates/samueldb-security/src/share_grant.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-security/src/share_grant.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/share_grant.contract.md"
implementation_path: "crates/samueldb-security/src/share_grant.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-864859F7DB07F75E4EDE-813FFB0E44","REQ-864859F7DB07F75E4EDE-6D2BA34116","REQ-864859F7DB07F75E4EDE-R153-01","REQ-864859F7DB07F75E4EDE-R153-02","REQ-864859F7DB07F75E4EDE-R193-01","REQ-864859F7DB07F75E4EDE-R196-01","REQ-864859F7DB07F75E4EDE-R197-01","REQ-864859F7DB07F75E4EDE-R234-01"]
test_ids: ["TEST-864859F7DB07F75E4EDE-A2E94225D0","TEST-864859F7DB07F75E4EDE-FEAEA5B23F","TEST-864859F7DB07F75E4EDE-8FD252933C","TEST-864859F7DB07F75E4EDE-R153-01","TEST-864859F7DB07F75E4EDE-R153-02","TEST-864859F7DB07F75E4EDE-R193-01","TEST-864859F7DB07F75E4EDE-R196-01","TEST-864859F7DB07F75E4EDE-R197-01","TEST-864859F7DB07F75E4EDE-R234-01"]
referenced_requirement_ids: ["F70","SEC-A02"]
prior_document_sha256: "23247ba985383ee27f26e278950a6d15975beb18dd7e6c5a9c213a8bae1bef61"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e72d971a8da1c7062f6758d32c9786fb71753224baf13c74b61754298e3e9f02"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-864859F7DB07F75E4EDE-813FFB0E44","REQ-864859F7DB07F75E4EDE-6D2BA34116"],"dependency":["TEST-864859F7DB07F75E4EDE-8FD252933C"],"verification":["TEST-864859F7DB07F75E4EDE-8FD252933C"]}}
paired_requirement_tests: [{"requirement":"REQ-864859F7DB07F75E4EDE-R153-01","test":"TEST-864859F7DB07F75E4EDE-R153-01","status":"NotRun"},{"requirement":"REQ-864859F7DB07F75E4EDE-R153-02","test":"TEST-864859F7DB07F75E4EDE-R153-02","status":"NotRun"},{"requirement":"REQ-864859F7DB07F75E4EDE-R193-01","test":"TEST-864859F7DB07F75E4EDE-R193-01","status":"NotRun"},{"requirement":"REQ-864859F7DB07F75E4EDE-R196-01","test":"TEST-864859F7DB07F75E4EDE-R196-01","status":"NotRun"},{"requirement":"REQ-864859F7DB07F75E4EDE-R197-01","test":"TEST-864859F7DB07F75E4EDE-R197-01","status":"NotRun"},{"requirement":"REQ-864859F7DB07F75E4EDE-R234-01","test":"TEST-864859F7DB07F75E4EDE-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact share grant encoding and transfer/release fence, recipient proof and delivery resolution."}
r196_review: {"disposition":"SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["SEC1-LOCAL-CUSTODY: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-security/src/share_grant.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-security/src/share_grant.rs` · **Owner:** [security authority](../../../docs/implementation/crates/security.md) · **Origin:** [35-advanced-features-work-packages](../../../docs/implementation/35-advanced-features-work-packages.md).  
**Feature obligations:** [F70](../../../docs/implementation/features/F70.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authenticated principal, resource and governed epoch → decision/scope/exposure or transformation

This file operates inside the security boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Evaluate current scoped policy, purposes and copy/pin constraints before disclosure; validate output scope

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PolicyDenied, expired or unsupported; redact existence-sensitive metadata

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Revocation blocks further batches and retained anonymous evidence doesn't leak private row
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Derived export custody and destination proof (R078)

Receive permission names recipient and exact derivative purpose/artifact class. A transcript grant does not confer original audio, embedded thumbnails, full-source key, or future revisions. Enforce the narrower grant before destination open and release.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**CheckShareUse(immutable share ID, recipient binding, derivative identity/version, live source policy) → narrowed receive context or refusal.** Check recipient and policy generation before reserving transfer resources. Same bytes under a different derivative version or recipient cannot authenticate the requested share; if policy is revoked after staging, no new publication uses a cached grant.

## Paired interface R091 · K06

[Integration rule K06](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k06) · [Counterpart](../../../crates/samueldb-security/src/privacy.contract.md).

**K06 consumer ← Security Privacy (crates/samueldb-security/src/privacy.rs).** Revalidate BoundedPurposeExposure and separate immutable share binding before producing receive context, then check current policy when a batch is released. A transcript grant cannot open original audio or continue after revocation. Dispose transfer staging on mismatch and emit no additional bytes.

## Implementation acceptance R094-OPS-19

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**SEC-A02.** Grant Alice receipt of one governed transcript artifact version only. Alice may receive that artifact under current scope, but Bob, Alice for original audio, or Alice for successor transcript version each gets zero emitted bytes. A revoked grant after staging also yields zero external bytes; release private transfer buffering.

## End-to-end schedule R098-O06-2

[Implementation schedule O06](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o06) · [Step 1](../../../crates/samueldb-security/src/privacy.contract.md#end-to-end-schedule-r098-o06-1) · [Step 3](../../../crates/samueldb-security/src/policy_fence.contract.md#end-to-end-schedule-r098-o06-3). Documentary acceptance only; not executed.

**O06 · Stage exact share.** Require same derivative, recipient and current policy; advance at most one qualified bounded batch to private staging. On recipient/policy change after staging, do not treat an old permission as current or release partial prefix; keep failed evidence private and refund transfer allocation.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Share sign-off.** Trace recipient/auth generation, immutable derivative and artifact-specific purpose at the originating authorization and actual sink gates. Withdraw recipient grant after private staging and independently inspect zero emitted bytes plus released transfer reservations. Prior accepted batches are neither erased nor widened to original content or other recipients by this proof.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Resolve immutable share/recipient/derivative and effective purpose in existing security scope before issuing narrowed receive context to qualified transfer owner. Recheck current authority and custody at release after private staging. Expired or mismatched recipient or derivative blocks transfer rather than inheriting source/original/future access, and no output evidence preserves revoked grants.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Wrong recipient, stale grant or derivative mismatch before transfer has zero destination emissions and releases validation refs. Withdrawal after private staging prevents new publication, retires staging and must not imply already confirmed bytes were recalled. Unknown prior delivery requires original scoped resolution before transfer retries; current output grant remains independently necessary.

## Master clause reconciliation R120 M20-021

[Pinned master clause M20-021](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1075-L1075) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m20-021). Reviewed-partial; design only, runtime NotRun.

Control privacy on each authorized transfer unit rather than relying solely on opening access. Exact recipient, purpose, derivative and current grant are checked against live policy at batch release. Natural end of authorization or policy withdrawal prevents subsequent batches, without reporting prior disclosed data recalled or disclosing how many hidden batches were left.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Governed share or derivative release is optional, not implied by G1-V local classification or W1 authentication. Need exact recipient, current purpose/scope and artifact custody grant plus revoke-before-publication evidence. Absent qualification leave export/share unavailable; do not emit source bytes, hidden counts, old views or future revisions under a cached grant.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Match exact recipient, derivative and purpose using qualified security/core/types evidence; no direct network/SDK, key storage or governance transfer executor edge to realize delivery. Grant evidence is consumed by separately admitted owner release gate. Missing live scope blocks emitted bytes and cannot broaden to source/original artifacts or other recipients.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**Derivative release worksheet.** Separately qualified share fixture names recipient A and exact transcript revision, with test-only source/custody evidence. Valid qualified release produces one governed receipt; requesting original asset, successor revision or different audience, and withdrawing grant after private staging, each yields zero unauthorized bytes. Capture independent sink/event counts and quota retirement, distinguishing confirmed earlier output from denied future release.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-MED-020 · ScopedShareGrant](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-020)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L53: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L1: Rust contract: crates/samueldb-security/src/share_grant.rs | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | L99: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-864859F7DB07F75E4EDE-813FFB0E44 | 12 | requirement_group |
| REQ-864859F7DB07F75E4EDE-6D2BA34116 | 17 | requirement_group |
| TEST-864859F7DB07F75E4EDE-A2E94225D0 | 22 | evidence_group |
| TEST-864859F7DB07F75E4EDE-FEAEA5B23F | 55 | evidence_group |
| TEST-864859F7DB07F75E4EDE-8FD252933C | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R086; L36: **CheckShareUse(immutable share ID, recipient binding, derivative identity/version, live source policy) → narrowed receive context or refusal.** Check recipient and policy generation before reserving transfer resources. Same bytes under a different derivative version or recipient cannot authenticate the requested share; if policy is revoked after staging, no new publication uses a cached grant. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Evaluate current scoped policy, purposes and copy/pin constraints before disclosure; validate output scope; existing IDs REQ-864859F7DB07F75E4EDE-813FFB0E44, REQ-864859F7DB07F75E4EDE-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: **Dependency/authority guard:** Match exact recipient, derivative and purpose using qualified security/core/types evidence; no direct network/SDK, key storage or governance transfer executor edge to realize delivery. Grant evidence is consumed by separately admitted owner release gate. Missing live scope blocks emitted bytes and cannot broaden to source/original artifacts or other recipients.; existing IDs TEST-864859F7DB07F75E4EDE-8FD252933C | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R113; L72: **Failure decisions:** Wrong recipient, stale grant or derivative mismatch before transfer has zero destination emissions and releases validation refs. Withdrawal after private staging prevents new publication, retires staging and must not imply already confirmed bytes were recalled. Unknown prior delivery requires original scoped resolution before transfer retries; current output grant remains independently necessary. | Review applicability and completeness |
| Acceptance evidence | L92–97, Implementation evidence packet R132; L96: **Derivative release worksheet.** Separately qualified share fixture names recipient A and exact transcript revision, with test-only source/custody evidence. Valid qualified release produces one governed receipt; requesting original asset, successor revision or different audience, and withdrawing grant after private staging, each yields zero unauthorized bytes. Capture independent sink/event counts and quota retirement, distinguishing confirmed earlier output from denied future release.; existing IDs TEST-864859F7DB07F75E4EDE-8FD252933C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-864859F7DB07F75E4EDE-813FFB0E44, REQ-864859F7DB07F75E4EDE-6D2BA34116 and existing verification identifiers TEST-864859F7DB07F75E4EDE-8FD252933C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

CheckShareUse consumes immutable share ID, recipient and derivative identity/version with live source policy; returns narrowed receive context or refusal.

Controlling and related design paths: [privacy.contract.md](privacy.contract.md) · [policy_fence.contract.md](policy_fence.contract.md).

### Normative behaviour and paired acceptance

**REQ-864859F7DB07F75E4EDE-R153-01.** Share grant MUST bind exact recipient and derivative version rather than content equality.

**TEST-864859F7DB07F75E4EDE-R153-01 (NotRun; verifies REQ-864859F7DB07F75E4EDE-R153-01).** NotRun: Share derivative version 1 with A; provide identical bytes labelled version 2 or recipient B and assert refused before transport resource allocation.

**REQ-864859F7DB07F75E4EDE-R153-02.** Share publication MUST recheck current source policy after staging and before each eligible release.

**TEST-864859F7DB07F75E4EDE-R153-02 (NotRun; verifies REQ-864859F7DB07F75E4EDE-R153-02).** NotRun: Stage first and second batch while scope active, release first, revoke before second; assert no second bytes/hidden counts and no stale grant use.

### Applicability and remaining decisions

Share grants are not authority over original asset, unrelated recipient or storage.

**Open before D4:** Actual transfer publication fence, evidence encoding and release state remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Issue a scoped derivative grant tied to recipient identity, authorized projection, exact version/cut and originating source policy; queued batches carry that binding to release gate. Grant revocation blocks future transfers without promising deletion of already-disclosed data; a replacement recipient requires new authorization.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [privacy.contract.md](privacy.contract.md) · [policy_fence.contract.md](policy_fence.contract.md).

**REQ-864859F7DB07F75E4EDE-R193-01.** Equal derivative bytes do not transfer a grant to another recipient or version.

**TEST-864859F7DB07F75E4EDE-R193-01 (NotRun; verifies REQ-864859F7DB07F75E4EDE-R193-01).** Batch 1 transferred to A, revoke before queued batch 2 and switch locator to B. No batch 2 or B disclosure; first completed custody remains recorded, cleanup original queue once.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact share grant encoding and transfer/release fence, recipient proof and delivery resolution..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Own local derivative batch proposal state: exact basis and next batch ordinal u64, current positive source and recipient facts. Prepare noncopy plan for exact intent/envelope and ordinal; AdvanceBatch only upon matching prior private TransferObservation and same current basis, checked ordinal+1. Record last transfer identity/sequence to prevent duplicate; scope generation change refuses subsequent batches, earlier observations historical, no actual recipient data or transport. Pin the exact expected ordinal and transfer sequence in private proposal; consume only local fence-created non-copy observation under current full positive release facts, not a caller-constructed scalar.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [policy_admin.contract.md](policy_admin.contract.md) · [policy_fence.contract.md](policy_fence.contract.md) · [privacy.contract.md](privacy.contract.md) · [retention.contract.md](retention.contract.md) · [audit.contract.md](audit.contract.md) · [lib.contract.md](lib.contract.md) · [174-auth1-live-revocation-and-publication.md](../../../docs/implementation/174-auth1-live-revocation-and-publication.md) · [172-auth1-permission-and-policy-decision.md](../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [309-governance-publication-fence-reconciliation.md](../../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [286-p048-signed-audit-records.md](../../../docs/implementation/286-p048-signed-audit-records.md).

**REQ-864859F7DB07F75E4EDE-R196-01.** SEC1 share planner MUST advance once only from exact matched local transfer observation, not output attempt or same bytes.

**TEST-864859F7DB07F75E4EDE-R196-01 (NotRun; verifies REQ-864859F7DB07F75E4EDE-R196-01).** SEC1-S: batch0 prepare, no transfer ⇒ no advance; matching transfer metadata advances to1; replay batch0 refuses. Change recipient or generation before batch1 denies; historical batch0 unchanged.

**Design handoff disposition:** SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-security/src/share_grant.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): SEC1-LOCAL-CUSTODY. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-864859F7DB07F75E4EDE-R197-01.** Preserve exact approved role crates/samueldb-security/src/share_grant.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-864859F7DB07F75E4EDE-R197-01 (NotRun; verifies REQ-864859F7DB07F75E4EDE-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-security/src/share_grant.contract.md membership and scope SEC1-LOCAL-CUSTODY with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Exact local derivative batch advancement

**REQ-864859F7DB07F75E4EDE-R234-01.** Prepare fixed proposal for original full basis, expected batch ordinal, nonzero intent/envelope and monotonic exact transfer sequence. Consume only local fence-created noncopy observation, match all metadata and current source+recipient facts before checked advance; no actual transport.

**TEST-864859F7DB07F75E4EDE-R234-01 (NotRun; verifies REQ-864859F7DB07F75E4EDE-R234-01).** Batch0 no transfer leaves count; exact moved observation advances once; stale scope, replay or wrong envelope refusal leaves next unchanged.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.
