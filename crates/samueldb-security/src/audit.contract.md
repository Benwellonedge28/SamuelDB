---
document_id: "SDB-DOC-47F2F5202A3EB46ED9B0"
title: "Rust contract: crates/samueldb-security/src/audit.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-security/src/audit.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/audit.contract.md"
implementation_path: "crates/samueldb-security/src/audit.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-47F2F5202A3EB46ED9B0-9E73E878F3","REQ-47F2F5202A3EB46ED9B0-53D0C7ED15","REQ-47F2F5202A3EB46ED9B0-R153-01","REQ-47F2F5202A3EB46ED9B0-R153-02","REQ-47F2F5202A3EB46ED9B0-R163-01","REQ-47F2F5202A3EB46ED9B0-R193-01","REQ-47F2F5202A3EB46ED9B0-R196-01","REQ-47F2F5202A3EB46ED9B0-R197-01","REQ-47F2F5202A3EB46ED9B0-R234-01"]
test_ids: ["TEST-47F2F5202A3EB46ED9B0-2B1D6194EB","TEST-47F2F5202A3EB46ED9B0-23B65ECCE3","TEST-47F2F5202A3EB46ED9B0-2097E7EB35","TEST-47F2F5202A3EB46ED9B0-R153-01","TEST-47F2F5202A3EB46ED9B0-R153-02","TEST-47F2F5202A3EB46ED9B0-R163-01","TEST-47F2F5202A3EB46ED9B0-R193-01","TEST-47F2F5202A3EB46ED9B0-R196-01","TEST-47F2F5202A3EB46ED9B0-R197-01","TEST-47F2F5202A3EB46ED9B0-R234-01"]
referenced_requirement_ids: ["F21","F22","F23","F70","P048","P099"]
prior_document_sha256: "0bd1ee0f8be81aa6631b298c09f11553a063c33b73de917f8704881e012700de"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f7d0d560e7c2437ac2cbfabaffdb4d3fa86f89a9e07675c8a75822c65899671b"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-47F2F5202A3EB46ED9B0-9E73E878F3","REQ-47F2F5202A3EB46ED9B0-53D0C7ED15"],"dependency":["TEST-47F2F5202A3EB46ED9B0-2097E7EB35"],"verification":["TEST-47F2F5202A3EB46ED9B0-2097E7EB35"]}}
paired_requirement_tests: [{"requirement":"REQ-47F2F5202A3EB46ED9B0-R153-01","test":"TEST-47F2F5202A3EB46ED9B0-R153-01","status":"NotRun"},{"requirement":"REQ-47F2F5202A3EB46ED9B0-R153-02","test":"TEST-47F2F5202A3EB46ED9B0-R153-02","status":"NotRun"},{"requirement":"REQ-47F2F5202A3EB46ED9B0-R163-01","test":"TEST-47F2F5202A3EB46ED9B0-R163-01","status":"NotRun"},{"requirement":"REQ-47F2F5202A3EB46ED9B0-R193-01","test":"TEST-47F2F5202A3EB46ED9B0-R193-01","status":"NotRun"},{"requirement":"REQ-47F2F5202A3EB46ED9B0-R196-01","test":"TEST-47F2F5202A3EB46ED9B0-R196-01","status":"NotRun"},{"requirement":"REQ-47F2F5202A3EB46ED9B0-R197-01","test":"TEST-47F2F5202A3EB46ED9B0-R197-01","status":"NotRun"},{"requirement":"REQ-47F2F5202A3EB46ED9B0-R234-01","test":"TEST-47F2F5202A3EB46ED9B0-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact signed audit record representation and durable evidence/append protocol."}
r196_review: {"disposition":"SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["SEC1-LOCAL-CUSTODY: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-security/src/audit.rs

**Revision 045 P048:** [Candidate refinement](../../../docs/implementation/286-p048-signed-audit-records.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-security/src/audit.rs` · **Owner:** [security authority](../../../docs/implementation/crates/security.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../../docs/implementation/features/F21.md), [F22](../../../docs/implementation/features/F22.md), [F23](../../../docs/implementation/features/F23.md), [F70](../../../docs/implementation/features/F70.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authoritative operation decision, principal scope, event tag and commit/receipt pointer → redacted append-only audit event

This file operates inside the security boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Record actual decision, authorized actor and coverage frontier without inputs/secrets; distinguish locally durable record from externally signed checkpoint; idempotent retry links prior operation rather than duplicating durable fact.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
AuditUnavailable; AuditScopeDenied; DecisionUnverified.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Lost response after commit resolves original audit pointer; denied receipt lookup reveals neither another tenant’s commit nor operation existence.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Redacted signed evidence without private linkage (R077)

Keep canonical full audit chain, leaf and payload digests inside the private verifier. Sign outward allowlisted projection separately with unguessable fresh audience-scoped receipt identity, schema/profile, scope and only explicitly approved frontier. Never expose private digest/root, public salt, detached private signature or hidden count as projection evidence.

## Attribute provenance and reclassification (R079)

In the same authority decision record exact old/new generations and classified reason code without secret claim values or previous payload. Allow historical verification only within independent current audit rights.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M20-016](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m20-016).

Record approved event classes with scope, authoritative disposition and permitted opaque correlation. Separate audit persistence from client logging; the log is not proof of a write absent corresponding authority. Revoked export rights redact or refuse audit disclosure without rewriting committed evidence or exposing hidden totals.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**ProjectAuditFact(owner decision pointer, event type, scoped subject projection, current policy, budget) → governed fact or nonpublication.** Verify authoritative decision before rendering data; uncertain transport outcome cannot assert a terminal fact. An audit-only policy may emit an allowed commitment reference without the subject's display properties. Exhausting audit projection quota leaves owner disposition unchanged and cannot produce a fabricated successful append.

## Paired interface R091 · K11

[Integration rule K11](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k11) · [Counterpart](../../../crates/samueldb-observability/src/logging.contract.md).

**K11 consumer ← Observability Logging (crates/samueldb-observability/src/logging.rs).** Optional correlation projection enriches audit only after independent authority decision and current scoped projection admission. Synthetic success-looking log without owner receipt must not become committed audit fact. Reject unauthorized context and release projection buffer.

## Paired interface R093 · U10

[Integration rule U10](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u10) · [Counterpart](../../../crates/samueldb-cli/src/commands/status.contract.md).

**U10 producer → CLI Status (crates/samueldb-cli/src/commands/status.rs).** Offer permitted status projection with exact authority disposition, scope and separate source audit role. Audit inclusion is not necessarily current action authority, and a correlated local status event is not commit evidence. Current policy redaction precedes delivery; dispose private record buffer.

## Implementation acceptance R095-OPS-22

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B22.** Feed authorized terminal effect evidence plus legitimate local correlation; audit owner may append according to approved event class and exact original decision. Feed only success-shaped local log entry with the same correlation: zero terminal audit facts. Dispose projection buffers under denied disclosure without modifying original operation state.

## End-to-end schedule R101-O01-3

[Implementation schedule O01](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o01) · [Step 1](../../../crates/samueldb-cli/src/commands/schema.contract.md#end-to-end-schedule-r101-o01-1) · [Step 2](../../../apps/samueldb-admin/src/workflow_runner.contract.md#end-to-end-schedule-r101-o01-2). Documentary acceptance only; not executed.

**O01 · Record governed decision.** Accept only independently checked owner result for exact K; record permitted correlated evidence once where supported and no terminal audit fact on unresolved delivery. A workflow cursor advance alone supplies no commit authority. Dispose private audit projection even if sink closes.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Audit evidence sign-off.** Independently compare actual owner terminal disposition with append evidence under scoped policy. A success-shaped local application log and matching visible correlation cannot produce authoritative terminal audit fact. Denied audit projection writes zero visible data and releases private buffers while original owner disposition remains unchanged.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

**Build handoff:** Receive exact owner decision evidence, approved scoped event classification and accountable append context before constructing governed audit fact. Send its authorized projection separately to read/export consumers; public exposure must not precede authorization. An app log or response correlation never establishes committed effect or substitutes for authority absent a decision; keep uncertain outcomes explicitly uncertain.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unsupported scope or absent owner decision cannot produce authoritative terminal audit fact; local success log survives only as separately scoped observation where permitted. Failed rendering or delivery after confirmed qualified append does not erase owner evidence or allow duplicate append. Resolve exact audit observation through owner if ambiguous; discard private projection before another authorized view.

## Master clause reconciliation R118 M20-016

[Pinned master clause M20-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1070-L1070) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m20-016). Reviewed-partial; design only, runtime NotRun.

Separate immutable audit occurrence identity from user-visible audit projection identifier and authorization to resolve private source. Replaying export of one permitted projection does not append a second owner occurrence or grant access to hidden source links. Capture exact owner decision where allowed; observational telemetry or client response loss cannot add verified commit/abort facts.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

**Release relevance:** Qualification traces for G1-V local operations do not certify governed persistent audit. Separate optional audit gate requires genuine authorized decision ownership, scoped projection and inability to fabricate terminal fact from app/transport logs. Keep unsupported audit claims/exports unavailable without effect denial inference; requalify after scope, authority or persistent evidence format changes.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Build scoped audit fact from verified supplied owner disposition and own policy/types; no direct transaction/WAL/observability dependency to reconstruct commits from logs or storage internals. Missing terminal evidence permits no terminal fact, and refused projection never exposes raw context. Audit presence alone cannot authorize downstream action or receipt fabrication.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Governed audit worksheet.** Controlled owner issues one verified terminal decision under scope A and one separate success-looking telemetry event only. Capture authorized append result and independent owner effect/decision traces. Only owner decision can support terminal audit record; scope B or revoked projection exposes no hidden fact. Retain allowed event/projection identities and absence-of-second-append witness, not raw bodies.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L103: Dependency and authority boundary R129 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L79: Build prerequisites and handoff R112 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L47: literal candidate | Review context |
| Determinism | L31: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L1: Rust contract: crates/samueldb-security/src/audit.rs | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L85: Failure decisions R116 | Review section |
| Serialization | L101: literal candidate | Review context |
| Compatibility | L97: Release qualification relevance R126 | Review section |
| Observability | L29: Redacted signed evidence without private linkage (R077) | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-security/src/audit.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-47F2F5202A3EB46ED9B0-9E73E878F3 | 14 | requirement_group |
| REQ-47F2F5202A3EB46ED9B0-53D0C7ED15 | 19 | requirement_group |
| TEST-47F2F5202A3EB46ED9B0-2B1D6194EB | 24 | evidence_group |
| TEST-47F2F5202A3EB46ED9B0-23B65ECCE3 | 73 | evidence_group |
| TEST-47F2F5202A3EB46ED9B0-2097E7EB35 | 109 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R086; L48: **ProjectAuditFact(owner decision pointer, event type, scoped subject projection, current policy, budget) → governed fact or nonpublication.** Verify authoritative decision before rendering data; uncertain transport outcome cannot assert a terminal fact. An audit-only policy may emit an allowed commitment reference without the subject's display properties. Exhausting audit projection quota leaves owner disposition unchanged and cannot produce a fabricated successful append. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Record actual decision, authorized actor and coverage frontier without inputs/secrets; distinguish locally durable record from externally signed checkpoint; idempotent retry links prior operation rather than duplicating durable fact.; existing IDs REQ-47F2F5202A3EB46ED9B0-9E73E878F3, REQ-47F2F5202A3EB46ED9B0-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L104–109, Dependency and authority boundary R129; L108: **Dependency/authority guard:** Build scoped audit fact from verified supplied owner disposition and own policy/types; no direct transaction/WAL/observability dependency to reconstruct commits from logs or storage internals. Missing terminal evidence permits no terminal fact, and refused projection never exposes raw context. Audit presence alone cannot authorize downstream action or receipt fabrication.; existing IDs TEST-47F2F5202A3EB46ED9B0-2097E7EB35 | Review applicability and completeness |
| Failure/recovery | L86–91, Failure decisions R116; L90: **Failure decisions:** Unsupported scope or absent owner decision cannot produce authoritative terminal audit fact; local success log survives only as separately scoped observation where permitted. Failed rendering or delivery after confirmed qualified append does not erase owner evidence or allow duplicate append. Resolve exact audit observation through owner if ambiguous; discard private projection before another authorized view. | Review applicability and completeness |
| Acceptance evidence | L110–116, Implementation evidence packet R133; L114: **Governed audit worksheet.** Controlled owner issues one verified terminal decision under scope A and one separate success-looking telemetry event only. Capture authorized append result and independent owner effect/decision traces. Only owner decision can support terminal audit record; scope B or revoked projection exposes no hidden fact. Retain allowed event/projection identities and absence-of-second-append witness, not raw bodies.; existing IDs TEST-47F2F5202A3EB46ED9B0-2097E7EB35 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-47F2F5202A3EB46ED9B0-9E73E878F3, REQ-47F2F5202A3EB46ED9B0-53D0C7ED15 and existing verification identifiers TEST-47F2F5202A3EB46ED9B0-2097E7EB35 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authoritative operation decision and scoped actor, exact receipt pointer and coverage frontier yield append-only private audit event or refusal.

Controlling and related design paths: [policy_fence.contract.md](policy_fence.contract.md) · [authorization.contract.md](authorization.contract.md) · [286-p048-signed-audit-records.md](../../../docs/implementation/286-p048-signed-audit-records.md).

### Normative behaviour and paired acceptance

**REQ-47F2F5202A3EB46ED9B0-R153-01.** An audit record MUST distinguish local durable event from externally signed checkpoint and from transaction effect evidence.

**TEST-47F2F5202A3EB46ED9B0-R153-01 (NotRun; verifies REQ-47F2F5202A3EB46ED9B0-R153-01).** NotRun: Create durable local log record with no signed checkpoint or commit receipt; assert neither external attestation nor committed-effect status.

**REQ-47F2F5202A3EB46ED9B0-R153-02.** Original operation identity MUST resolve prior audit pointer after lost response without duplicating durable event.

**TEST-47F2F5202A3EB46ED9B0-R153-02 (NotRun; verifies REQ-47F2F5202A3EB46ED9B0-R153-02).** NotRun: Commit an audit append, drop reply, retry identical operation identity; assert one event and same pointer; different tenant cannot resolve it.

### Applicability and remaining decisions

Public signed projection uses independent audience-scoped release and cannot expose private chain linkage.

**Open before D4:** Qualified signature and durable append protocol remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected-candidate defensive authority boundary only. Preserve each existing profile. No new policy grammar, cryptographic mechanism, dependency edge, data effect or release authority.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-47F2F5202A3EB46ED9B0-R163-01.** MUST retain only approved scoped intent/outcome and disclose no protected payload or unauthorised root, lease, or later receipt existence. A lost publication reply preserves one original-intent audit link without automatically treating it as success or retrying its effect.

**TEST-47F2F5202A3EB46ED9B0-R163-01 (NotRun; verifies REQ-47F2F5202A3EB46ED9B0-R163-01).** NotRun: With an ambiguous outcome and revoked inspection grant, capture a restricted original-intent pointer. The caller must not learn whether any protected receipt or later generation exists.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 193 — Remaining source-companion contract reconciliation

Create audit intent with exact operation identity and authorized evidence projection; append outcome link only from corresponding owner proof. Lost append reply preserves original audit intent and resolution key; no second event inferred from matching human-readable fields. Sink/render status stays separate from durable evidence.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [logging.contract.md](../../samueldb-observability/src/logging.contract.md) · [policy_admin.contract.md](policy_admin.contract.md).

**REQ-47F2F5202A3EB46ED9B0-R193-01.** Audit link must identify actual owner outcome and not claim commit from log delivery.

**TEST-47F2F5202A3EB46ED9B0-R193-01 (NotRun; verifies REQ-47F2F5202A3EB46ED9B0-R193-01).** Two operations have identical labels; one confirmed and one unresolved. Render only corresponding scoped outcome; lost append reply resolved by original audit identity, no duplicate or payload leakage.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact signed audit record representation and durable evidence/append protocol..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Own bounded private unsigned metadata ledger, caller-owned initialized Option<Record> slots and used count. Exact instance/tenant/basis/operation and event kind. Validate Intent Unknown/no receipt, proven Outcome only known terminal with required receipt for committed/aborted; unresolved outcome reports Pending without append. Scan used prefix under precharged count, same op/kind and full record returns existing index; conflicting exact key refuses; Outcome needs existing matching Intent. Capacity/checked used increment before mutation, no overwrite, no raw payload/secret or signatures/persistence. Initialize all slots None and internal used=0 through private owner constructor; retain exclusive borrow, no caller supplied used count. Used prefix is initialized records, suffix None; capacity/checked used increment before writing next slot.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [policy_admin.contract.md](policy_admin.contract.md) · [policy_fence.contract.md](policy_fence.contract.md) · [privacy.contract.md](privacy.contract.md) · [share_grant.contract.md](share_grant.contract.md) · [retention.contract.md](retention.contract.md) · [lib.contract.md](lib.contract.md) · [174-auth1-live-revocation-and-publication.md](../../../docs/implementation/174-auth1-live-revocation-and-publication.md) · [172-auth1-permission-and-policy-decision.md](../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [309-governance-publication-fence-reconciliation.md](../../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [286-p048-signed-audit-records.md](../../../docs/implementation/286-p048-signed-audit-records.md).

**REQ-47F2F5202A3EB46ED9B0-R196-01.** SEC1 audit MUST append one intent and one proven terminal outcome at most per operation, idempotent on exact re-observation and distinct from durable signature evidence.

**TEST-47F2F5202A3EB46ED9B0-R196-01 (NotRun; verifies REQ-47F2F5202A3EB46ED9B0-R196-01).** SEC1-AUD: add Intent K, repeat identical returns its index, Pending adds nothing, known Commit with receipt R yields Outcome once; changed receipt conflict. Capacity=1 with intent present rejects outcome without overwrite.

**Design handoff disposition:** SEC1-LOCAL-CUSTODY scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-security/src/audit.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): SEC1-LOCAL-CUSTODY. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [security.md](../../../docs/implementation/crates/security.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-47F2F5202A3EB46ED9B0-R197-01.** Preserve exact approved role crates/samueldb-security/src/audit.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-47F2F5202A3EB46ED9B0-R197-01 (NotRun; verifies REQ-47F2F5202A3EB46ED9B0-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-security/src/audit.contract.md membership and scope SEC1-LOCAL-CUSTODY with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Precharged exclusive unsigned audit metadata

**REQ-47F2F5202A3EB46ED9B0-R234-01.** Caller-owned slots initialized only after checked full-extent allowance, used count private and exclusive. Precharge used prefix, compare full records and key; exact repeat idempotent, conflict refusing, unknown outcome pending without append, known outcome needs matching intent and required receipt. Checked capacity before mutation. No signed/durable record.

**TEST-47F2F5202A3EB46ED9B0-R234-01 (NotRun; verifies REQ-47F2F5202A3EB46ED9B0-R234-01).** One-short init unchanged, exact repeat same index, pending no append, known terminal once, changed receipt conflict, capacity refuses unchanged.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.
