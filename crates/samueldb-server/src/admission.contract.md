---
document_id: "SDB-DOC-7738849DEB57AF3D7FE9"
title: "Rust contract: crates/samueldb-server/src/admission.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-server/src/admission.rs"
contract_level: 4
design_path: "crates/samueldb-server/src/admission.contract.md"
implementation_path: "crates/samueldb-server/src/admission.rs"
parent_contract: "docs/implementation/crates/server.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7738849DEB57AF3D7FE9-813FFB0E44","REQ-7738849DEB57AF3D7FE9-6D2BA34116","REQ-7738849DEB57AF3D7FE9-R154-01","REQ-7738849DEB57AF3D7FE9-R154-02","REQ-7738849DEB57AF3D7FE9-R193-01","REQ-7738849DEB57AF3D7FE9-R195-01","REQ-7738849DEB57AF3D7FE9-R196-01","REQ-7738849DEB57AF3D7FE9-R196-02","REQ-7738849DEB57AF3D7FE9-R235-01","REQ-7738849DEB57AF3D7FE9-R236-01"]
test_ids: ["TEST-7738849DEB57AF3D7FE9-A2E94225D0","TEST-7738849DEB57AF3D7FE9-1865E8E7DD","TEST-7738849DEB57AF3D7FE9-26A923AB66","TEST-7738849DEB57AF3D7FE9-R154-01","TEST-7738849DEB57AF3D7FE9-R154-02","TEST-7738849DEB57AF3D7FE9-R193-01","TEST-7738849DEB57AF3D7FE9-R195-01","TEST-7738849DEB57AF3D7FE9-R196-01","TEST-7738849DEB57AF3D7FE9-R196-02","TEST-7738849DEB57AF3D7FE9-R235-01","TEST-7738849DEB57AF3D7FE9-R236-01"]
referenced_requirement_ids: ["F21","F24","F25","F26","P099"]
prior_document_sha256: "73a8dbbace22f5708e92c1a279fcfc844d8615dfdfe349ce6b0d5491fca3dee8"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ecadecdd46155bef2dba56e4b9b6812548fbf7b342917f125b0759445e038eb9"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-7738849DEB57AF3D7FE9-813FFB0E44","REQ-7738849DEB57AF3D7FE9-6D2BA34116"],"dependency":["TEST-7738849DEB57AF3D7FE9-26A923AB66"],"verification":["TEST-7738849DEB57AF3D7FE9-26A923AB66"]}}
paired_requirement_tests: [{"requirement":"REQ-7738849DEB57AF3D7FE9-R154-01","test":"TEST-7738849DEB57AF3D7FE9-R154-01","status":"NotRun"},{"requirement":"REQ-7738849DEB57AF3D7FE9-R154-02","test":"TEST-7738849DEB57AF3D7FE9-R154-02","status":"NotRun"},{"requirement":"REQ-7738849DEB57AF3D7FE9-R193-01","test":"TEST-7738849DEB57AF3D7FE9-R193-01","status":"NotRun"},{"requirement":"REQ-7738849DEB57AF3D7FE9-R195-01","test":"TEST-7738849DEB57AF3D7FE9-R195-01","status":"NotRun"},{"requirement":"REQ-7738849DEB57AF3D7FE9-R196-01","test":"TEST-7738849DEB57AF3D7FE9-R196-01","status":"NotRun"},{"requirement":"REQ-7738849DEB57AF3D7FE9-R196-02","test":"TEST-7738849DEB57AF3D7FE9-R196-02","status":"NotRun"},{"requirement":"REQ-7738849DEB57AF3D7FE9-R235-01","test":"TEST-7738849DEB57AF3D7FE9-R235-01","status":"NotRun"},{"requirement":"REQ-7738849DEB57AF3D7FE9-R236-01","test":"TEST-7738849DEB57AF3D7FE9-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact admission context type, resource lease transfer and qualified endpoint profile remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation","remaining_gate":"Owner approval of isolated actual local service composition design and app package/feature/direct-edge choices; actual W1 standalone network/provider/credential deployment remains unqualified, all source/build/host acceptance NotRun."}
approved_design_scopes: ["SERVER-LIFE0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-server/src/admission.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-server/src/admission.rs` · **Owner:** [server authority](../../../docs/implementation/crates/server.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../../docs/implementation/features/F21.md), [F24](../../../docs/implementation/features/F24.md), [F25](../../../docs/implementation/features/F25.md), [F26](../../../docs/implementation/features/F26.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Principal, redacted operation class, declared units, resource policy and readiness → tenant reservation/lease or denial

This file operates inside the server boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check readiness, policy and independent concurrency/byte/work caps before expensive decode/execution as applicable; separate recovery lane, account and refund once even on cancel or partial stream.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
OverQuota; ScopeDenied; NotReady; Cancelled.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Two tenants saturate their own quotas without starving reserved recovery; oversized request allocates no admitted query work.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Generation-bound cancellation and effect resolution (R075)

Keep a bounded generation tombstone/fence until earlier transport admissions drain. Target matching requires the full active identity, never raw request number or durable operation key across reconnect. Unknown or foreign-target cancellation is opaque. If cancel wins before ownership handoff, prove locally never dispatched and invoke no engine owner.

## Service drain and separate restart readiness (R078)

Hold exact generation gate through handoff. Freeze new admissions before closing queues; admitted owners keep original leases and budgets. Queued but unadmitted work may receive scoped pre-effect Draining only when its handoff has provably not happened.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M53-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-003), [M53-016](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-016).

Require the same authenticated purpose, operation, scope and profile checks for every consumer. A claimed application name is neither an entitlement nor a shortcut to privileged procedures, and no provider selection may branch on the consumer brand.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**AdmitRequest(bound session, parsed request, epoch snapshot, resource root) → opaque owner context or safe refusal.** Recheck exact operation capability/scope, reserve bounded child resources, then hand off. An authorized small request obtains one reservation; a forbidden write or refused reservation hands off nothing and does not change epochs. Release after handoff cannot annul a decision.

## Paired interface R090 · D07

[Integration rule D07](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d07) · [Counterpart](../../../crates/samueldb-server/src/session.contract.md).

**D07 consumer ← Server Session (crates/samueldb-server/src/session.rs).** Revalidate scoped state against the requested operation and current owner profile before reserving resources. A bound read with credit reaches dispatch; a write on a read-only view refuses without a child reservation, even if the original un-narrowed identity previously held write.

## Implementation acceptance R094-OPS-10

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**SERVER-A01.** Set parent resource budget 10 and admissible requests each costing 6 at the same cut. One can hold its reservation, not both. An otherwise cheap request with wrong tenant/action gets no owner dispatch regardless of available quota. After the admitted request's release, accounting must permit an eligible later request without a leaked token.

## End-to-end schedule R098-O03-3

[Implementation schedule O03](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o03) · [Step 1](../../../crates/samueldb-protocol/src/framing.contract.md#end-to-end-schedule-r098-o03-1) · [Step 2](../../../crates/samueldb-protocol/src/handshake.contract.md#end-to-end-schedule-r098-o03-2). Documentary acceptance only; not executed.

**O03 · Admit.** Check bound generation/action after handshake and reserve one bounded application context. Current authorized session can dispatch once; raw complete frame, stale binding and incomplete handshake each dispatch zero and allocate no owner reservation. Retire admitted resources independently of later decision evidence.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Admission signoff.** At the actual admission boundary capture resolved credential/profile generation, reservation counter and owner dispatch count for one accepted request. Repeat with correctly parsed frame but no session context, then expired generation; both record zero reservation transfer and zero owner dispatch. A harness returning synthetic Denied without entering the boundary proves nothing.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Obtain protocol's checked request context and security's PrincipalContext/AuthorizationDecision before reserving operation resources and entering the qualified transaction/query owner. Keep the bounded admission grant private to the owner handoff until retirement. Parsing, endpoint readiness or an inert request body cannot substitute for scope; a missing grant means zero owner dispatch.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unsupported capability, stale session or exhausted budget refuses before handing owner context, releasing partial reservation. After successful dispatch an admission wrapper experiencing cancel cannot claim noneffect; retire only its lease and obtain owner's disposition when authorized. Retry through current scope and original effect resolution rather than spending another reservation blindly.

## Master clause reconciliation R119 M53-013

[Pinned master clause M53-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3050-L3050) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m53-013). Reviewed-partial; design only, runtime NotRun.

Consumer tenant isolation remains an engine boundary for qualified remote routes, not a convention based on an application name or caller-supplied labels. Admission checks actual bound tenant, action and resource/profile scope before creating owner work, then applies current permitted output scope separately. Missing or stale tenant evidence yields no owner dispatch despite trusted consumer branding.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Hosted W1 admission is not the first G1-V local admission path. It needs qualified transport/session, current policy, valid operation profile and bounded owner handoff evidence independently measured under denied scope or expired admission. Lacking any, block dispatch and do not advertise reachable operation merely because codec/server compiled or socket opened.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Use authorized security PrincipalContext and qualified protocol Request plus real query/transaction owner seams already allowed. No CLI/client/registry import to infer grants or install a missing provider; bounded owner context handed only after current admission check. Missing scope/reservation/profile refuses with zero owner dispatch and no substituted weaker route.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**Hosted admission worksheet.** Under qualified W1 plus current AUTH1, one valid session/scope/resource request reaches typed owner once. Separate controls keep identical parsed envelope but remove session grant or revoke action while queued. Independently inspect owner calls and reservation transfers, both zero in controls. Retain chosen profile, policy and connection generations and returned accounting, not access token or hidden row data.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-012

**Server exact admission.**

- **Input and exact expected result:** Use separately admitted W1 typed input Integer 9007199254740993 under current session, comparing forwarded canonical value with independent oracle. Exact request shape and successful decode alone cannot create scope.
- **Scope, failure and reviewer evidence:** Denied tenant, exhausted allocation or missing exact profile refuses with zero owner dispatch and releases request reservation. Audit qualified type and admission state solely in scoped evidence without logging raw sensitive numeric input.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | L115: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R114 | Review section |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R123 | Review section |
| Observability | L65: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-7738849DEB57AF3D7FE9-813FFB0E44 | 12 | requirement_group |
| REQ-7738849DEB57AF3D7FE9-6D2BA34116 | 17 | requirement_group |
| TEST-7738849DEB57AF3D7FE9-A2E94225D0 | 22 | evidence_group |
| TEST-7738849DEB57AF3D7FE9-1865E8E7DD | 65 | evidence_group |
| TEST-7738849DEB57AF3D7FE9-26A923AB66 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/server.md](../../../docs/implementation/crates/server.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R085; L46: **AdmitRequest(bound session, parsed request, epoch snapshot, resource root) → opaque owner context or safe refusal.** Recheck exact operation capability/scope, reserve bounded child resources, then hand off. An authorized small request obtains one reservation; a forbidden write or refused reservation hands off nothing and does not change epochs. Release after handoff cannot annul a decision. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check readiness, policy and independent concurrency/byte/work caps before expensive decode/execution as applicable; separate recovery lane, account and refund once even on cancel or partial stream.; existing IDs REQ-7738849DEB57AF3D7FE9-813FFB0E44, REQ-7738849DEB57AF3D7FE9-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R130; L100: **Dependency/authority guard:** Use authorized security PrincipalContext and qualified protocol Request plus real query/transaction owner seams already allowed. No CLI/client/registry import to infer grants or install a missing provider; bounded owner context handed only after current admission check. Missing scope/reservation/profile refuses with zero owner dispatch and no substituted weaker route.; existing IDs TEST-7738849DEB57AF3D7FE9-26A923AB66 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R114; L82: **Failure decisions:** Unsupported capability, stale session or exhausted budget refuses before handing owner context, releasing partial reservation. After successful dispatch an admission wrapper experiencing cancel cannot claim noneffect; retire only its lease and obtain owner's disposition when authorized. Retry through current scope and original effect resolution rather than spending another reservation blindly. | Review applicability and completeness |
| Acceptance evidence | L102–107, Implementation evidence packet R132; L106: **Hosted admission worksheet.** Under qualified W1 plus current AUTH1, one valid session/scope/resource request reaches typed owner once. Separate controls keep identical parsed envelope but remove session grant or revoke action while queued. Independently inspect owner calls and reservation transfers, both zero in controls. Retain chosen profile, policy and connection generations and returned accounting, not access token or hidden row data.; existing IDs TEST-7738849DEB57AF3D7FE9-26A923AB66 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-7738849DEB57AF3D7FE9-813FFB0E44, REQ-7738849DEB57AF3D7FE9-6D2BA34116 and existing verification identifiers TEST-7738849DEB57AF3D7FE9-26A923AB66 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Current principal, declared resource units and server readiness produce scoped reservation or denial.

Controlling and related design paths: [server.md](../../../docs/implementation/crates/server.md).

### Normative behaviour and paired acceptance

**REQ-7738849DEB57AF3D7FE9-R154-01.** MUST reserve and charge concurrency, work and byte caps independently before expensive admission, with separate recovery lane

**TEST-7738849DEB57AF3D7FE9-R154-01 (NotRun; verifies REQ-7738849DEB57AF3D7FE9-R154-01).** NotRun: exhaust one tenant work budget while bytes remain and submit new expensive operation; assert OverQuota without query allocation, recovery lane remains eligible

**REQ-7738849DEB57AF3D7FE9-R154-02.** MUST refund reservation exactly once across cancellation and partial-stream teardown, avoiding leak or double return

**TEST-7738849DEB57AF3D7FE9-R154-02 (NotRun; verifies REQ-7738849DEB57AF3D7FE9-R154-02).** NotRun: cancel work then receive duplicate teardown callback; compare lease counters with pre-admission state and assert no over-refund

### Applicability and remaining decisions

Only the existing server owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

After frame/session admission and before owner call, bind immutable requested capability and current policy epoch to one scoped context; acquire child budget atomically with publication of context, retain custody on ambiguous handoff. Revalidation on publication is separate from owner mutation admission.

Readiness: targeted design refinement only. Exact admission context type, resource lease transfer and qualified endpoint profile remain open. No activation or implementation conformance is claimed.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [10-wire-sdk-and-studio.md](../../../docs/implementation/10-wire-sdk-and-studio.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [187-w1-independent-qualification.md](../../../docs/implementation/187-w1-independent-qualification.md).

**REQ-7738849DEB57AF3D7FE9-R193-01.** Server request admission MUST issue no owner context when scope/right or resource hold fails before handoff.

**TEST-7738849DEB57AF3D7FE9-R193-01 (NotRun; verifies REQ-7738849DEB57AF3D7FE9-R193-01).** Authorized read matches session but cannot acquire measured resource reservation; no owner call. Grant released after private cancellation exactly once, no fabricated transaction outcome.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact admission context type, resource lease transfer and qualified endpoint profile remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Grant synthetic one-exchange slot only while Ready, session current, rights/marker valid; budget-marker failure unchanged; handoff event separately tracked.

Scoped only to SERVER-LIFE0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [363-r054-connection-lifecycle-contract.md](../../../docs/implementation/363-r054-connection-lifecycle-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [184-w1-capability-negotiation.md](../../../docs/implementation/184-w1-capability-negotiation.md) · [185-w1-authenticated-session-binding.md](../../../docs/implementation/185-w1-authenticated-session-binding.md).

**REQ-7738849DEB57AF3D7FE9-R195-01.** Admission model MUST reject unauthorized or unready request before slot admission.

**TEST-7738849DEB57AF3D7FE9-R195-01 (NotRun; verifies REQ-7738849DEB57AF3D7FE9-R195-01).** SL0-03 exact read candidate, revoke prehandoff no dispatch.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-server/src/admission.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SERVER-LIFE0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-7738849DEB57AF3D7FE9-R196-01.** Preserve exact approved role crates/samueldb-server/src/admission.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-7738849DEB57AF3D7FE9-R196-01 (NotRun; verifies REQ-7738849DEB57AF3D7FE9-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-server/src/admission.contract.md membership and scope SERVER-LIFE0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Check actual current local service gate and exact owner Read profile/context before Core BeginRead with original Resource grant; return admitted synchronous call state only under live owner; one call marker, no independent auth token or resource owner.

Controlling design references: [server.md](../../../docs/implementation/crates/server.md) · [368-r054-first-server-handoff.md](../../../docs/implementation/368-r054-first-server-handoff.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [main.contract.md](../../../apps/samueldb-server/src/main.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-7738849DEB57AF3D7FE9-R196-02.** Local admission MUST let Core evaluate scope/grants and never make a raw fixture eligibility flag sufficient.

**TEST-7738849DEB57AF3D7FE9-R196-02 (NotRun; verifies REQ-7738849DEB57AF3D7FE9-R196-02).** SL1-03 actual denied/foreign scope returns error with zero private data read.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of isolated actual local service composition design and app package/feature/direct-edge choices; actual W1 standalone network/provider/credential deployment remains unqualified, all source/build/host acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-7738849DEB57AF3D7FE9-R235-01: Require Ready current connected session, exact request ID/rights and synthetic policy/resource marker before one private slot; no actual grant.

TEST-7738849DEB57AF3D7FE9-R235-01: SL0-02/04 denied write or drained admission. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.


## Revision 236 — Selected local implementation

Check actual owner lifecycle, ordinary typed capability and absence of specialized profile before private local dispatch. Original grant goes unchanged to Core; no caller-set readiness or bypass.

**REQ-7738849DEB57AF3D7FE9-R236-01.** Preserve the original approved scoped owner path and fail closed outside its selected contract.

**TEST-7738849DEB57AF3D7FE9-R236-01 (NotRun contractual register; verifies REQ-7738849DEB57AF3D7FE9-R236-01).** Reproduce the exact selected and negative observations above against actual owners. Local execution evidence is recorded separately; this amendment makes no production/hosted readiness assertion.
