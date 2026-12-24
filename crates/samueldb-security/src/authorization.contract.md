---
document_id: "SDB-DOC-66629A68F913EAA5B08A"
title: "Rust contract: crates/samueldb-security/src/authorization.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 31
package_revision: 252
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-security/src/authorization.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/authorization.contract.md"
implementation_path: "crates/samueldb-security/src/authorization.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-66629A68F913EAA5B08A-C6867AC191","REQ-66629A68F913EAA5B08A-7DB322AFFE","REQ-66629A68F913EAA5B08A-R153-01","REQ-66629A68F913EAA5B08A-R153-02","REQ-66629A68F913EAA5B08A-R158-01","REQ-66629A68F913EAA5B08A-R160-01","REQ-66629A68F913EAA5B08A-R162-01","REQ-66629A68F913EAA5B08A-R163-01","REQ-66629A68F913EAA5B08A-R164-01","REQ-66629A68F913EAA5B08A-R167-01","REQ-66629A68F913EAA5B08A-R170-01","REQ-66629A68F913EAA5B08A-R171-01","REQ-66629A68F913EAA5B08A-R172-01","REQ-66629A68F913EAA5B08A-R187-01","REQ-66629A68F913EAA5B08A-R215-01","REQ-66629A68F913EAA5B08A-R216-01","REQ-66629A68F913EAA5B08A-R218-01","REQ-66629A68F913EAA5B08A-R219-01","REQ-66629A68F913EAA5B08A-R220-01","REQ-66629A68F913EAA5B08A-R220-02","REQ-66629A68F913EAA5B08A-R221-01","REQ-66629A68F913EAA5B08A-R221-02","REQ-66629A68F913EAA5B08A-R225-01","REQ-66629A68F913EAA5B08A-R240-01","REQ-66629A68F913EAA5B08A-R241-01","REQ-66629A68F913EAA5B08A-R242-01","REQ-66629A68F913EAA5B08A-R243-01","REQ-66629A68F913EAA5B08A-R244-01","REQ-66629A68F913EAA5B08A-R245-01","REQ-66629A68F913EAA5B08A-R247-01","REQ-66629A68F913EAA5B08A-R248-01","REQ-66629A68F913EAA5B08A-R249-01","REQ-66629A68F913EAA5B08A-R250-01","REQ-66629A68F913EAA5B08A-R252-01"]
test_ids: ["TEST-66629A68F913EAA5B08A-1190F25CA0","TEST-66629A68F913EAA5B08A-AACBDF48C5","TEST-66629A68F913EAA5B08A-B707C7B799","TEST-66629A68F913EAA5B08A-R153-01","TEST-66629A68F913EAA5B08A-R153-02","TEST-66629A68F913EAA5B08A-R158-01","TEST-66629A68F913EAA5B08A-R160-01","TEST-66629A68F913EAA5B08A-R162-01","TEST-66629A68F913EAA5B08A-R163-01","TEST-66629A68F913EAA5B08A-R164-01","TEST-66629A68F913EAA5B08A-R167-01","TEST-66629A68F913EAA5B08A-R170-01","TEST-66629A68F913EAA5B08A-R171-01","TEST-66629A68F913EAA5B08A-R172-01","TEST-66629A68F913EAA5B08A-R187-01","TEST-66629A68F913EAA5B08A-R215-01","TEST-66629A68F913EAA5B08A-R216-01","TEST-66629A68F913EAA5B08A-R218-01","TEST-66629A68F913EAA5B08A-R219-01","TEST-66629A68F913EAA5B08A-R220-01","TEST-66629A68F913EAA5B08A-R220-02","TEST-66629A68F913EAA5B08A-R221-01","TEST-66629A68F913EAA5B08A-R221-02","TEST-66629A68F913EAA5B08A-R225-01","TEST-66629A68F913EAA5B08A-R240-01","TEST-66629A68F913EAA5B08A-R241-01","TEST-66629A68F913EAA5B08A-R242-01","TEST-66629A68F913EAA5B08A-R243-01","TEST-66629A68F913EAA5B08A-R244-01","TEST-66629A68F913EAA5B08A-R245-01","TEST-66629A68F913EAA5B08A-R247-01","TEST-66629A68F913EAA5B08A-R248-01","TEST-66629A68F913EAA5B08A-R249-01","TEST-66629A68F913EAA5B08A-R250-01","TEST-66629A68F913EAA5B08A-R252-01"]
referenced_requirement_ids: ["F21","F23","F82","P045","P099"]
prior_document_sha256: "486c4955ee88e6ba6b2d2fc7107f4259e93cbe2c35919e6687e63c04a628fc37"
source_revision: "Rev145"
coverage_status: "Q0-ORDER1 proposal; baseline unchanged"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ace53738c7bbdb6daee149367b26825e36e3590aec5236cfcd68698d16ff8389"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-66629A68F913EAA5B08A-C6867AC191","REQ-66629A68F913EAA5B08A-7DB322AFFE"],"dependency":["TEST-66629A68F913EAA5B08A-B707C7B799"],"verification":["TEST-66629A68F913EAA5B08A-B707C7B799"]}}
paired_requirement_tests: [{"requirement":"REQ-66629A68F913EAA5B08A-R153-01","test":"TEST-66629A68F913EAA5B08A-R153-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R153-02","test":"TEST-66629A68F913EAA5B08A-R153-02","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R158-01","test":"TEST-66629A68F913EAA5B08A-R158-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R160-01","test":"TEST-66629A68F913EAA5B08A-R160-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R162-01","test":"TEST-66629A68F913EAA5B08A-R162-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R163-01","test":"TEST-66629A68F913EAA5B08A-R163-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R164-01","test":"TEST-66629A68F913EAA5B08A-R164-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R167-01","test":"TEST-66629A68F913EAA5B08A-R167-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R170-01","test":"TEST-66629A68F913EAA5B08A-R170-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R171-01","test":"TEST-66629A68F913EAA5B08A-R171-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R172-01","test":"TEST-66629A68F913EAA5B08A-R172-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R187-01","test":"TEST-66629A68F913EAA5B08A-R187-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R215-01","test":"TEST-66629A68F913EAA5B08A-R215-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R216-01","test":"TEST-66629A68F913EAA5B08A-R216-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R218-01","test":"TEST-66629A68F913EAA5B08A-R218-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R219-01","test":"TEST-66629A68F913EAA5B08A-R219-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R220-01","test":"TEST-66629A68F913EAA5B08A-R220-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R220-02","test":"TEST-66629A68F913EAA5B08A-R220-02","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R221-01","test":"TEST-66629A68F913EAA5B08A-R221-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R221-02","test":"TEST-66629A68F913EAA5B08A-R221-02","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R225-01","test":"TEST-66629A68F913EAA5B08A-R225-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R240-01","test":"TEST-66629A68F913EAA5B08A-R240-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R241-01","test":"TEST-66629A68F913EAA5B08A-R241-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R242-01","test":"TEST-66629A68F913EAA5B08A-R242-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R243-01","test":"TEST-66629A68F913EAA5B08A-R243-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R244-01","test":"TEST-66629A68F913EAA5B08A-R244-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R245-01","test":"TEST-66629A68F913EAA5B08A-R245-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R247-01","test":"TEST-66629A68F913EAA5B08A-R247-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R248-01","test":"TEST-66629A68F913EAA5B08A-R248-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R249-01","test":"TEST-66629A68F913EAA5B08A-R249-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R250-01","test":"TEST-66629A68F913EAA5B08A-R250-01","status":"NotRun"},{"requirement":"REQ-66629A68F913EAA5B08A-R252-01","test":"TEST-66629A68F913EAA5B08A-R252-01","status":"NotRun"}]
r218_prior_document_sha256: "390964682ec5ce385132bf76d49483f4b034193bd03fde14df556f5a8dc9e84a"
r219_prior_document_sha256: "dd718bacd8ac6197874fdf53ac8802f976b87565eda4c3435f985f8f3fd39f61"
r220_prior_document_sha256: "8d049cb2f4a942eb5b351c037b8d92ac657542305398715d882ec52b861ee8f1"
r248_prior_document_sha256: "30808b6292bf590587a322d63e639e380f603610e550b187d09a8ecc4e7670e3"
r249_prior_document_sha256: "58e6e2476eda8863c679163d4f83e33ec70600a2ca03b13d9adf43f71989a4e2"
r250_prior_document_sha256: "3b1e8b97e1419d0832dd80ceeea5fc9cba1102c35ebd25fecfa70c4922cc8b6c"
---

# Rust contract: crates/samueldb-security/src/authorization.rs

**Revision 045 P045:** [Candidate refinement](../../../docs/implementation/283-p045-separation-of-approval.md). Existing authority remains controlling.

**AUTH1 overlay:** [Policy input and decisions](../../../docs/implementation/172-auth1-permission-and-policy-decision.md) · [Query obligations](../../../docs/implementation/173-auth1-row-field-and-plan-obligations.md) · [Revocation gate](../../../docs/implementation/174-auth1-live-revocation-and-publication.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-security/src/authorization.rs` · **Owner:** [security authority](../../../docs/implementation/crates/security.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../../docs/implementation/features/F21.md), [F23](../../../docs/implementation/features/F23.md), [F82](../../../docs/implementation/features/F82.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Trusted principal, requested operation/scope, policy version and execution boundary → bounded permit, mask plan or denial

This file operates inside the security boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Evaluate deny precedence and required obligations at admission, reauthorize before output or durable effect when epoch changed; never let prior query plan, index, backup or replay authorize new release.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PolicyDenied; StalePolicy; ReauthenticationRequired; ScopeUnavailable.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Revoke grant after binding but before commit; new write is denied. Already committed decision stays true but receipt/data disclosure is independently scoped.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Attribute provenance and reclassification (R079)

Decision evidence binds current scope/action, classification revision and fact frontier. Recheck dependencies at ordinary admission and release, never reuse a boolean cached result from a different frontier.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M20-005](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m20-005), [M20-009](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m20-009).

Resolve only role bindings qualifying the tenant, scope and action, then apply row authorization at the owning boundary. Same role label across tenants cannot transfer authority. A row excluded from an authorized count cannot affect disclosed result or timing-independent page metadata; a row read grant does not authorize update.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**AuthorizeUse(verified principal, operation, immutable object context, policy snapshot) → scoped decision.** Bind policy-relative object and fact revisions before interpreting an effect. Authorization for inspect cannot satisfy apply even when both share object identity. On a denied or unsupported pair acquire no provider lease and emit no existence-sensitive details.

## Paired interface R092 · U11

[Integration rule U11](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u11) · [Counterpart](../../../crates/samueldb-security/src/permission.contract.md).

**U11 consumer ← Security Permission (crates/samueldb-security/src/permission.rs).** Validate intersection against actual immutable operation context, current policy and output scope before producing gated owner use. Same grant presented for different object or action refuses with no resource loan. Return authorization context without assuming that projected data is already deliverable.

## Paired interface R093 · U09

[Integration rule U09](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#u09) · [Counterpart](../../../crates/samueldb-security/src/lib.contract.md).

**U09 producer → Security Library (crates/samueldb-security/src/lib.rs).** Offer bounded opaque authorization context for exact subject/object/action under current policy; only separately approved evidence projections are inspectable. Authenticated lookup without action grant yields no owner-use capability; free the evaluation lease.

## Implementation acceptance R097-OPS-23

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D23.** Current principal may read object A under immutable context but has no write grant or scope for B. Read A yields one narrowed owner context; write A and read B yield none even with matching display alias. Track zero provider reservations on refusals; valid read context is released after use.

## End-to-end schedule R099-O07-3

[Implementation schedule O07](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o07) · [Step 1](../../../crates/samueldb-security/src/policy_expression.contract.md#end-to-end-schedule-r099-o07-1) · [Step 2](../../../crates/samueldb-security/src/policy.contract.md#end-to-end-schedule-r099-o07-2). Documentary acceptance only; not executed.

**O07 · Bind operation context.** Use same subject, object, action and epoch to create one bounded context for valid permitted read. Unknown evidence, deny or changing request to write receives no owner context/reservation. Transport or cached policy output cannot substitute authority, and context disposal changes no committed records.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Use grant sign-off.** Observe permission owner resolution and actual owner-context/provider acquisition separately. One current read for exact subject/object can obtain a bounded context; same display alias, wrong object version, or applying permission to write fails before provider reservation. Public denial cannot disclose hidden row existence or a reusable grant.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

**Build handoff:** Bind verified PrincipalContext, immutable requested object/action/scope and current policy/facts before forming an AuthorizationDecision. Give only bounded context to the admitting query/transaction/runtime owner, retaining live disclosure checks for output. Prior principal display label, stale facts or unknown required permission never provides owner execution capability.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Missing verified subject, wrong action/object or unknown required policy fact refuses before owner reservation and closes evaluation context. Revocation after accepted work denies future scoped release as applicable without deciding or rewriting earlier effects. Retry only with current exact authority and original disposition lookup where work may already be accepted.

## Master clause reconciliation R119 M20-004

[Pinned master clause M20-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1058-L1058) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m20-004). Reviewed-partial; design only, runtime NotRun.

Authorizing a delegated call requires exact calling actor, effective subject, target object generation and requested effect; delegated scope can only narrow the current owner's admissible operation rights. Evaluating one tenant/object cannot establish cross-tenant applicability. Pass a bounded owner-use context rather than a reusable permission for later results; release-stage checks remain separate.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** G1-V needs explicit scoped local owner authorization under its admitted synthetic profile, not a claim of hosted identity/authentication. Optional AUTH1/W1 deployment needs exact trusted facts, current scope and fail-closed controls at its own boundary. Absent current evidence, refuse affected scope/effect before dispatch, not silently admit an anonymous/default profile.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Security owns PrincipalContext, AuthorizationDecision and bounded scope under core/types/resource/platform/error; no direct query/catalog/transaction/server dependency to create owner work. Verify exact generation and grant before returning authorization evidence to service. Unresolved required facts block dispatch and publication, not permissive fallback, and decision object cannot settle owner mutation.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Use explicitly supplied synthetic local identity/scope for G1-V, then on same admitted handle request forbidden tenant/object/effect. Independently inspect owner dispatch and reservation counts; exact test allows supported scoped read and zero denied owner work. Review notes bind synthetic grant and lifecycle and explicitly leave hosted authentication, persistent custody and composite AUTH1 routes unqualified.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R129 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R112 | Review section |
| Data model | L5: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L21: Failure and safety | Review section |
| Security | L1: Rust contract: crates/samueldb-security/src/authorization.rs | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L83: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L95: Release qualification relevance R122 | Review section |
| Observability | L71: Implementation sign-off evidence R107 | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-66629A68F913EAA5B08A-C6867AC191 | 16 | requirement_group |
| REQ-66629A68F913EAA5B08A-7DB322AFFE | 21 | requirement_group |
| TEST-66629A68F913EAA5B08A-1190F25CA0 | 26 | evidence_group |
| TEST-66629A68F913EAA5B08A-AACBDF48C5 | 71 | evidence_group |
| TEST-66629A68F913EAA5B08A-B707C7B799 | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: **AuthorizeUse(verified principal, operation, immutable object context, policy snapshot) → scoped decision.** Bind policy-relative object and fact revisions before interpreting an effect. Authorization for inspect cannot satisfy apply even when both share object identity. On a denied or unsupported pair acquire no provider lease and emit no existence-sensitive details. | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Evaluate deny precedence and required obligations at admission, reauthorize before output or durable effect when epoch changed; never let prior query plan, index, backup or replay authorize new release.; existing IDs REQ-66629A68F913EAA5B08A-C6867AC191, REQ-66629A68F913EAA5B08A-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L102–107, Dependency and authority boundary R129; L106: **Dependency/authority guard:** Security owns PrincipalContext, AuthorizationDecision and bounded scope under core/types/resource/platform/error; no direct query/catalog/transaction/server dependency to create owner work. Verify exact generation and grant before returning authorization evidence to service. Unresolved required facts block dispatch and publication, not permissive fallback, and decision object cannot settle owner mutation.; existing IDs TEST-66629A68F913EAA5B08A-B707C7B799 | Review applicability and completeness |
| Failure/recovery | L84–89, Failure decisions R116; L88: **Failure decisions:** Missing verified subject, wrong action/object or unknown required policy fact refuses before owner reservation and closes evaluation context. Revocation after accepted work denies future scoped release as applicable without deciding or rewriting earlier effects. Retry only with current exact authority and original disposition lookup where work may already be accepted. | Review applicability and completeness |
| Acceptance evidence | L108–114, Implementation evidence packet R131; L112: **First-build evidence:** Use explicitly supplied synthetic local identity/scope for G1-V, then on same admitted handle request forbidden tenant/object/effect. Independently inspect owner dispatch and reservation counts; exact test allows supported scoped read and zero denied owner work. Review notes bind synthetic grant and lifecycle and explicitly leave hosted authentication, persistent custody and composite AUTH1 routes unqualified.; existing IDs TEST-66629A68F913EAA5B08A-B707C7B799 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-66629A68F913EAA5B08A-C6867AC191, REQ-66629A68F913EAA5B08A-7DB322AFFE and existing verification identifiers TEST-66629A68F913EAA5B08A-B707C7B799 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

AuthorizeUse binds verified principal, actual operation, immutable object context and current policy snapshot to opaque scoped owner use.

Controlling and related design paths: [permission.contract.md](permission.contract.md) · [principal.contract.md](principal.contract.md) · [policy.contract.md](policy.contract.md).

### Normative behaviour and paired acceptance

**REQ-66629A68F913EAA5B08A-R153-01.** Inspection authorization MUST NOT grant apply on same object even under identical principal.

**TEST-66629A68F913EAA5B08A-R153-01 (NotRun; verifies REQ-66629A68F913EAA5B08A-R153-01).** NotRun: Present inspect-only grant for object O to apply caller; assert refused and no owner/provider lease acquired.

**REQ-66629A68F913EAA5B08A-R153-02.** A grant MUST bind exact object and action within current policy generation; matching role alone is insufficient.

**TEST-66629A68F913EAA5B08A-R153-02 (NotRun; verifies REQ-66629A68F913EAA5B08A-R153-02).** NotRun: Re-present eligible read grant for O1 as read of O2 in same role; assert no capability and no existence-sensitive details.

### Applicability and remaining decisions

Authorization is admission evidence, not delivery, persistence or commit evidence.

**Open before D4:** Actual owner-use lease and current policy synchronization protocol remain unverified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 158 — G1-V semantic reconciliation

For G1-V local typed operations, evaluate already admitted principal/incarnation, lifecycle, exact operation family and synthetic scope before examining protected payload or looking up a catalog object. For CreateRelation/CreateKV, authority is namespace main + exact create action, not a nonexistent object or raw-ID constructor; catalog owner validates declarations/uniqueness separately. For ObjectRef ExactName, first gate exact authorized namespace/name-lookup scope and requested action, then model/catalog resolve exact UTF-8 name privately using pinned descriptor cut; before any typed row/key or provider data access or externally observable result, check resolved object identity/action against same live scope. For owner-issued opaque object handle, verify bound incarnation/kind/scope before lookup directly. If name or resolved object falls outside admitted scope, return nondisclosing Denied, not NotFound, count, schema or different detail. Only already authorized lookup can return typed absence. No new raw identifier, hosted attribution, policy expression or dynamic policy activation. Good private scope/permit does not authorize an unapproved effect simply because a write token is held.

Controlling design references: [permission.contract.md](permission.contract.md) · [context.contract.md](../../samueldb-core/src/context.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [object.contract.md](../../samueldb-catalog/src/object.contract.md).

**REQ-66629A68F913EAA5B08A-R158-01.** G1-V authorization MUST separate namespace/name lookup admission, exact object action binding, and create-in-namespace permission without leaking unauthorized object existence.

**TEST-66629A68F913EAA5B08A-R158-01 (NotRun; verifies REQ-66629A68F913EAA5B08A-R158-01).** NotRun: Admit synthetic read of allowed relation A under main and name lookup only there; present unauthorized exact name B and unknown foreign name C, both Denied before protected row access, no metadata distinction. For name lookup independently allowed in a qualified scope, privately resolve A and verify exact object action before Get. A principal with namespace create action but no write on A can stage a valid new declaration under main, yet Put A remains Denied.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### ID1 synthetic durable scope
Use exact provisioned principal, StoreID-derived tenant, main namespace, policy epoch 0 and retry-window 1 only in this candidate. Validate explicit create permission and exact original scoped key before protected lookup or allocation/preflight; do not expose previously reserved ObjectID or digest on denied lookup. Recheck live qualified authorization/fence before reservation submission and terminal work; already durable burn survives subsequent revocation or close. Current authority for historical Resolve is separately checked on the current admitted instance using same original StoreID/tenant/client/window/action identity, not old process incarnation or knowledge of a raw key. Scope loss fences future admission, permits only owner-retained cleanup and preserves already established durable observations under permitted disclosure. No production credentials, secret keys or dynamic authorization features activated.

Controlling design references: [permission.contract.md](permission.contract.md) · [retry.contract.md](../../samueldb-transaction/src/retry.contract.md) · [object_id.contract.md](../../samueldb-catalog/src/object_id.contract.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md).

**REQ-66629A68F913EAA5B08A-R160-01.** ID1 authorization MUST check current scope before revealing reservation or historical terminal evidence and must not rewind an already qualified allocation when permission expires.

**TEST-66629A68F913EAA5B08A-R160-01 (NotRun; verifies REQ-66629A68F913EAA5B08A-R160-01).** NotRun: reserve ObjectID2 for authorized local key A then fence/revoke; current foreign or stale scope receives no reservation/receipt detail. After qualified reopen with current permitted matching scope recognize same reservation only, H stays2 and eligible new create selects3.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Synthetic B1-ID1/H1-ID1 archive candidate only; not a runtime qualification or format freeze. The previous 1.0 mode 2 and other protected paths are unchanged.

Controlling design references: [77-d1c-b1-archive-byte-format.md](../../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [94-d1c-h1-binary-extent.md](../../../docs/implementation/94-d1c-h1-binary-extent.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md).

**REQ-66629A68F913EAA5B08A-R162-01.** MUST verify current exact authorized source/artifact and target scope before lookup, independently verify historical full extent in private and recheck authorization immediately before projected result publication. Snapshot or proof validity cannot substitute for current permission.

**TEST-66629A68F913EAA5B08A-R162-01 (NotRun; verifies REQ-66629A68F913EAA5B08A-R162-01).** NotRun: Begin permitted AllocationThrough; revoke scope after private verification. No historical rows, H, archive cut metadata or receipt-existence signal reaches the revoked caller.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected-candidate defensive authority boundary only. Preserve each existing profile. No new policy grammar, cryptographic mechanism, dependency edge, data effect or release authority.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-66629A68F913EAA5B08A-R163-01.** MUST distinguish authorization to inspect protected metadata, custody lease eligibility, and release of the qualified view, all bound to exact current scope and owner proof. An authorized read-only release cannot confer writer authority, and historical permission cannot substitute for current grant.

**TEST-66629A68F913EAA5B08A-R163-01 (NotRun; verifies REQ-66629A68F913EAA5B08A-R163-01).** NotRun: Provide authorized metadata view for archive A and historical grant for archive B; request restored data from B. Never use A proof or older B grant, and emit no partial view or protected existence witness.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

Separate opt-in G1-V typed reference query only; existing G1-V API and selectors are unchanged. Local host authorization MUST bind exact relation, projection scope and pinned query lease; revalidate live scope before releasing staged output, never infer scope from successful Scan or same display names. No executable code or production activation.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-66629A68F913EAA5B08A-R164-01.** Local host authorization MUST bind exact relation, projection scope and pinned query lease; revalidate live scope before releasing staged output, never infer scope from successful Scan or same display names.

**TEST-66629A68F913EAA5B08A-R164-01 (NotRun; verifies REQ-66629A68F913EAA5B08A-R164-01).** Revoke projected field grant after the last read but before publish; return the appropriate refusal without rows or success metadata.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V-Q0 synthetic local typed reference read only. Transaction owns finish settlement through the same Core lifecycle guard as public close and revocation; Security determines grant sufficiency; Resource owns accounting and ticket custody. Existing cells, formats, graph, and policy engines remain unchanged.

Controlling design references: [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [policy_fence.contract.md](policy_fence.contract.md).

**REQ-66629A68F913EAA5B08A-R167-01.** MUST bind local synthetic grant to exact host instance/incarnation, actor, relation, action, predicate-field and projected-field roles, attempt/pin and admitted immutable scope revision. Only the current same-owner guard observation can validate that revision at transfer; do not call an authorization provider under the guard or use copied approval as fresh authority.

**TEST-66629A68F913EAA5B08A-R167-01 (NotRun; verifies REQ-66629A68F913EAA5B08A-R167-01).** NotRun: Projection grant covers field A but not a predicate on B: refuse before scanning even with same display-name field. With both roles granted, revoke revision 7 under owner guard before Finish; qualified scan remains private and no result appears.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Proposed SQLJ1-local G1-V narrow reference-only candidate. Preserves broader legacy SQL-J1 and all prior SQL0/SDL0/Q0 cells. No graph expansion, activation or runtime claim.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [validation.contract.md](../../samueldb-query/src/validation.contract.md).

**REQ-66629A68F913EAA5B08A-R170-01.** MUST bind both descriptor roles and full field-use grants to the same current authorized owner state before either scan; at final handoff revalidate the combined grant under existing owner guard. A descriptor’s successful structural check or left-side authorization is not right-side permission. Redact hidden absence and denied details.

**TEST-66629A68F913EAA5B08A-R170-01 (NotRun; verifies REQ-66629A68F913EAA5B08A-R170-01).** NotRun: Grant L and R projection but revoke R join-key role before publication after both scans qualify privately. No staged count, row, column or side-specific existence diagnostic is released.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Restricted proposed typed one-source global reduction using original Q0 and sole Core final gate. No new authority, grouping, HAVING, spill, remote, join, SQL adapter, format or runtime activation claimed here. AGG0 does not admit filters or policy transformation operators; immutable local row visibility and deny-before-scan still apply.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [permission.contract.md](permission.contract.md) · [policy_fence.contract.md](policy_fence.contract.md).

**REQ-66629A68F913EAA5B08A-R171-01.** Security authorization MUST preauthorize exact admitted relation row domain, existing key-order use, all predicate fields and explicit operands under aggregate-use semantics, and permitted derived-result disclosure within the same current local grant revision before scan. COUNT(*) counts only admitted row domain and is not a wildcard field projection or a substitute for denied scope; dynamic rows suppressed by governing policy remain genuinely noneligible, but an unauthorized request is denied, not empty.

**TEST-66629A68F913EAA5B08A-R171-01 (NotRun; verifies REQ-66629A68F913EAA5B08A-R171-01).** NotRun: A principal authorized for row-domain aggregate and ordering but not salary may obtain COUNT(*) under admitted grant; COUNT(salary), AVG outside profile, or hidden salary predicate does not scan. Revoke valid grant after drain before finish: no result, not COUNT zero.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Proposed agg0-grouped/GROUP0 only: one admitted local typed nullable Integer grouping field; CountRows, CountField and SumInteger semantics belong to Query. Full exact ascending Integer groups then typed Null, one original scoped Q0 result only. No WHERE, spill, parallelism, SQL text, AUTH1/provider activation, index, formats or source changes.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [permission.contract.md](permission.contract.md) · [policy_fence.contract.md](policy_fence.contract.md).

**REQ-66629A68F913EAA5B08A-R172-01.** GROUP0 authorization MUST before scan bind exact local actor/incarnation, captured relation/cut, scope revision, row visibility domain, implicit source key-order use, typed grouping-field use, emitted key/NULL-bucket identity, group existence/cardinality/order and each requested CountRows/CountField/SumInteger disclosure. Refuse whole requested projection if required grant is unavailable; do not substitute redaction, drop groups, or invoke hosted/external AUTH1. At final same Core gate revalidate revision; parameterized eligibility is local only.

**TEST-66629A68F913EAA5B08A-R172-01 (NotRun; verifies REQ-66629A68F913EAA5B08A-R172-01).** NotRun: Principal may read total CountRows and field value but denied distinct-group existence: refuse before scan, not empty. Same authorized request after later revocation before final release produces no group/key/count, even with valid EOF and owner drain.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 187 — Proposed Q0-ORDER1 owner handoff and resource isolation

For this proposed cell, authorize relative ranking disclosure on the bound Integer FieldId even when it is not emitted. Retain original row visibility domain, implicit primary-key order use, filter and projected fields, actor/incarnation and policy generation. Do not infer ranking permission from projection permission or a display alias. Capture the original grant alongside the attempt and revalidate at the existing single Core publication gate. A denial never degrades to unsorted or redacted substitute output.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [validation.contract.md](../../samueldb-query/src/validation.contract.md).

**REQ-66629A68F913EAA5B08A-R187-01.** Authorization MUST cover both the hidden sort key and final order disclosure without weakening existing Q0 visibility and release gates.

**TEST-66629A68F913EAA5B08A-R187-01 (NotRun; verifies REQ-66629A68F913EAA5B08A-R187-01).** O-10: actor may project label but not rank by score. Refuse before scan; in separately authorized run revoke after sorting and before Core Finish, observe no label order.


## Revision 215 — Security Q0 field preauthorization only

**REQ-66629A68F913EAA5B08A-R215-01.** Before any payload scan, the already admitted synthetic host principal MUST obtain independent ordinary Scan/object authorization and explicit exact row-enumeration and result-disclosure permission plus the distinct primary-order, all predicate and ordered projection field uses. Authoritative descriptor observations remain owner supplied; raw layout and cut metadata MUST NOT create an attempt/pin. Capture the exact current Read invocation by borrow, owner/incarnation via independently projected live identity, original type capability context and cut scope/catalog/frontier, complete immutable field specs and ordered uses. On recheck all these bindings MUST match and the original lifecycle permit MUST still be current. Compare the full immutable ordered request and descriptor, with metered work and no allocation, serialization, hidden data read or result publication. The resulting opaque non-cloneable `AuthorizedQ0Fields` is explicitly **preauthorization**, not a qualified attempt/pin grant, scan permission alone, final gate evidence or release claim. Integration remains blocked on exact owner-issued attempt/pin and original request-retention lineage, independent of field-role checks.

**TEST-66629A68F913EAA5B08A-R215-01.** Actual local candidate fixture `current_opaque_principal_exact_scope_action_and_lookup_order` uses real Core/Registry invocation and a synthetic owner descriptor: valid primary/predicate/two ordered projected fields preauthorize, wrong role/unreachable predicate field, granted but absent descriptor field, empty and duplicate projection, foreign type context, changed cut/scope/layout and reordered projection refuse. Ordinary Scan/AllMain lacks Q0 permission. The `AuthorizedQ0Fields` compile-fail doctest rejects Clone. No provider scan, actual pin or output transfer occurs in this fixture; full attempt-bound revocation/final release evidence remains NotRun.

This scoped local implementation candidate does not qualify the complete Q0 profile or alter previous source/path/owner decisions. Broad runtime evidence remains NotRun.


## Revision 216 — Exact static owner attempt field grant

**REQ-66629A68F913EAA5B08A-R216-01.** The static selected Q0 owner MUST move complete current field preauthorization into `AuthorizedQ0AttemptFields` only after checking original opaque Core attempt and operation identity, exact frozen cut including scope revision, exact owner relation descriptor and admitted local actor/context. Retain an opaque owner-issued attempt identity projection, not a copied raw tuple or mutable borrow of the physical attempt itself. The original borrowed operation remains distinct from physical scan and release. On every live recheck match the exact registered attempt identity, original current operation and cut, the exact owner-issued attempt resource lineage (same-ledger sibling or fresh grant refused), then current field-use/ordered request and complete immutable descriptor; validate attempt eligibility again before returning. An equal historical cut, same child with later attempt, another owner, substituted layout, changed request, sealed or fenced lifecycle MUST NOT authorize access. The real Transaction owner separately validates the original provider pin and exact physical inventory and settles drain; this grant MUST NOT construct final release evidence or claim pin/EOF satisfaction from cut metadata. Current local immutable actor/permission revision is checked under the existing owner boundary, never an external provider callback under Core gate. No ordinary Scan widening, raw-ID reconstruction, dynamic hosted policy, serialization, or result transfer.

**TEST-66629A68F913EAA5B08A-R216-01.** Selected compile-fail test refuses cloning the attempt field grant. Actual scoped host tests `q0_real_owner_exact_order_pinned_cut_and_independent_charged_attempts`, `q0_scan_and_all_main_without_q0_policy_are_denied`, `q0_projection_does_not_imply_predicate_authority` and `q0_predicate_does_not_imply_primary_order_authority` exercise the explicit roles through the actual owner entry. The repeated valid attempt path and foreign ledger refusal are observed; direct same-cut wrong-attempt substitution and physical borrow instrumentation remain separate controls, not implied by these tests. Exact provider pin and final transfer remain independent evidence, not implied by field authorization. Refer to separate verified register for exact executed subsets; full production qualification remains NotRun.

This refinement applies only to the approved explicitly selected static synthetic Q0 owner. Existing G1-V semantics, document identities and unqualified profiles remain unchanged.


## Revision 218 — exact local SQL0-Q0 owner binding

**REQ-66629A68F913EAA5B08A-R218-01.** Before a SQL0-Q0 stable-reference lookup, precheck_q0_reference MUST validate the current original Read/Scan permit and explicit Q0 relation membership with enumeration/disclosure policy. Independent host name selection is policy-only; validate_expected_id compares the exact expected stable ID against that original policy constraint. Authorize_resolved checks actual Catalog name, identity and ID before detailed Model projection; complete field-role/attempt authorization still precedes physical access. None of the new methods returns independent scan authority.

**TEST-66629A68F913EAA5B08A-R218-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Integrated wrong stable ID, absent relation, protected field and wrong original scope controls exercise refusal without alternate scan. Host qualification and broader privacy evidence outside scoped tests remain NotRun.

No new package edges, Core gate, provider activation, runtime release, durable/wire format or general query compatibility is granted by this scoped safe-Rust candidate. Prior clauses and design maturity outside this exact profile remain unchanged.


## Revision 219 — exact local AGG0 aggregate authority

**REQ-66629A68F913EAA5B08A-R219-01.** Authorization MUST return only the move-only AuthorizedQ0AggregateAttemptFields proof from the exact current registered attempt, current Read/Scan permit, immutable owner descriptor, pinned scope/catalog/frontier stamp, original type context, complete ordered unique operand list and exact attempt resource lineage. Security prechecks already permitted exact-name constraints internally without exposing their ID; for AllMain it first checks possible aggregate membership and requires actual ID membership before detailed Model projection. These prechecks are not data-access permission. Field roles, including PrimaryOrder and independent aggregate-only row/derived-disclosure, must authorize before inspecting descriptor field membership. Missing and unauthorized fields refuse as Denied; duplicate operand inventory becomes InvalidValue only after all roles and descriptor presence are checked. No ordinary projection proof may serve as aggregate proof and no fields may be serialized. On every scanner recheck, exact original operation pointer, actual attempt identity, lineage, stamp, owner, original type/layout, primary-order field and complete operand list MUST still match; meter all finite comparisons and revalidate eligibility before returning. Provider pin, EOF/drain, physical decoding, output construction, final gate and release remain respective owner responsibilities.

**TEST-66629A68F913EAA5B08A-R219-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Actual compile-fail doctests reject aggregate proof cloning, conversion to ordinary Q0 attempt fields, and private attempt identity extraction. Separate Security policy tests cover independent roles and refusal. Recheck on actual registered provider attempt, scan cancellation and final transfer evidence belong to the integrated host register; complete production/runtime qualification remains NotRun.

This amendment applies only to the approved local typed AGG0 selector and same original Q0 final gate. Prior clauses remain intact; GROUP0, SQL/SDL aggregate syntax, durable modes, remote policy, cryptography, provider and hosted activation remain outside scope.


## Revision 220 — exact local GROUP0 Security owner

**REQ-66629A68F913EAA5B08A-R220-01.** The distinct move-only AuthorizedQ0GroupedAttemptFields must bind exact operation and registered attempt, actual owner observation, exact stamp and original grant lineage, complete immutable field layout/types, PrimaryOrder, grouping key and ordered aggregate operands before any physical borrow. Policy-only lookup and stable-relation prechecks use only exact grouped membership and no descriptor authority. Grouping-key role, all aggregate operand roles, enumeration, key/Null-bucket identity, cardinality/order and final group disclosure must all authorize before field membership, type validation or scan. Hidden or absent roles refuse; no redacted bucket, partial group result or authority from global AGG0. Rechecks on original provider scanner match original permit pointer, attempt witness, grant lineage, exact immutable type/layout/role request and key, then current attempt. No public permit, raw pin or final gate authority.

**TEST-66629A68F913EAA5B08A-R220-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Actual compile-fail controls reject grouped proof clone, conversion to either ordinary projection or global aggregate authorization, and private attempt extraction. Separate Security unit role/budget tests passed; dynamic owner, cancellation and sole transfer tests are separate evidence.

This amendment applies only to the approved local typed GROUP0 selector and the same original Q0 final gate. Prior owner clauses and other selectors remain intact; no new format, provider, hosting, policy issuer or general production qualification.


## Revision 220 — exact local Q0-ORDER1 Security owner

**REQ-66629A68F913EAA5B08A-R220-02.** Distinct move-only AuthorizedQ0OrderAttemptFields binds the original exact Read/Scan permit, registered attempt/lineage, actual owner observation, pinned stamp, immutable original layout/types and exact complete projection/predicate/ranking role lists. Policy-only name and stable-ID prechecks only admit lookup where independent order disclosure and original row/result rights could hold. All roles including hidden ranking key must authorize before inspecting descriptor field membership/type or starting physical scan. Recheck exact permit pointer, original attempt, lineage, same stamp/layout/primary/owner and ordered lists/key at scanner checkpoints; no new read, pin, ranking authority from a projection, comparator or alternate final gate. Refuse entire result, never substitute unsorted output.

**TEST-66629A68F913EAA5B08A-R220-02 (NotRun for full acceptance; scoped executed evidence recorded separately).** Actual compile-fail controls reject ordered proof clone, conversion to ordinary projection proof, and private attempt extraction. Actual Security policy fixtures exercised eight independent flag combinations, all requested roles and budget/refusal equality. Original-owner runtime and cancellation/release tests are separate evidence.

This amendment applies only to the approved local typed Q0-ORDER1 selector and the same original Q0 final gate. Prior owner clauses and other selectors remain intact; no new format, provider, hosting, policy issuer or general production qualification.


## Revision 221 — SQL-J1 exact role attempt

**REQ-66629A68F913EAA5B08A-R221-01.** AuthorizedQ0JoinAttemptFields MUST bind the independently authorized Left or Right occurrence to the original registered Join attempt class, same current Read/Scan operation pointer, attempt identity, pin stamp, complete immutable owner layout/type context, grant lineage and exact equality, residual, WHERE and projection requests. Each side is prechecked before owner metadata; its role-specific complete field purpose authorization precedes layout membership. No type or duplicate diagnostic or physical read may precede both role authorizations. A single relation in two occurrences MUST receive both independently authorized role proofs, not duplicated generic authority. Recheck all exact inputs and current attempt on each owner traversal. Neither role proof is a standalone query, pin or final publication right.

**TEST-66629A68F913EAA5B08A-R221-01 (NotRun for full acceptance; scope-specific evidence separate).** Two compile-negative controls reject private identity extraction and conversion to ordinary Q0; policy fixtures test both same-object occurrence grants independently. Full integrated dual-source, complete EOF/drain and cancellation acceptance remains independently evidenced.

Applies only to the selected local synthetic volatile scope, preserving prior contracts. No production, durable, remote, credential, cryptographic or hosted activation.


## Revision 221 — SDL-K1 exact namespace point attempt

**REQ-66629A68F913EAA5B08A-R221-02.** AuthorizedK1Point MUST bind the originally admitted registered Point class, exact Get operation, actual owner observation, exact name/ID and immutable snapshot stamp, original current attempt identity and grant lineage. Explicit namespace lookup, key use and disclosure rights MUST all authorize before metadata/key resolution. The proof provides only a checked borrow of the original Get object authorization for native loading; it cannot prove key codec, descriptor ownership, point completion, NotFound or release. Recheck exact operation pointer, attempt identity, lineage, owner, name/ID and stamp. Ordinary, AGG0, GROUP0 and ORDER1 attempt authorizations and rechecks MUST reject both Join and Point classes. Query, Model, Transaction and Core retain their exact binding, physical point proof/drain and final transfer responsibilities.

**TEST-66629A68F913EAA5B08A-R221-02 (NotRun for full acceptance; scope-specific evidence separate).** Two compile-negative controls reject private point identity extraction and conversion into ordinary Q0 attempt proof. Separate Security policy tests exercise independent rights and hidden/absent refusal; actual registered point read evidence and cancellation are independent integrated tests.

Applies only to the selected local synthetic volatile scope, preserving prior contracts. No production, durable, remote, credential, cryptographic or hosted activation.


## Rev225 selected D1C-ID1 authority prerequisite

REQ-66629A68F913EAA5B08A-R225-01: A durable action MUST check the current original attempt, exact phase, grant and policy. Object access MUST separately check authorized lookup name and exact observed ObjectID; name-only precheck is not a disclosure grant. Resolve remaining unknown outcome requires current policy and original scope, not a new write. No local policy proof qualifies physical storage or release.

TEST-66629A68F913EAA5B08A-R225-01: Exercise selected profile and prior independent profiles, including scope mismatch and incomplete/invalid observation controls applicable to this owner. Exact local run evidence is retained separately; full durable integration and physical recovery acceptance remain NotRun.


## Revision 240 — Narrow historical point design boundary

**REQ-66629A68F913EAA5B08A-R240-01.** Existing DurableAuthorization validates live attempt and object only. Proposed separate HistoricalReadAuthority + HistoricalPointPermit borrows exact Core HistoryCommitAttempt, original current Security policy slot, same source/lease/ledger/policy generation. authorize_point prechecks immutable object/fields, key use and presence rights before lookup; revalidate same owner and postlookup descriptor mapping. Core owns final witness mint and shared historical gate; Security typed revoke submits same gate generation transition. No old policy bool or live Get/Scan replacement. Concrete proposed signatures/ownership in Temporal master; held interface review.

**TEST-66629A68F913EAA5B08A-R240-01 (NotRun; verifies REQ-66629A68F913EAA5B08A-R240-01).** Hidden/absent identical denial with zero source calls; wrong ledger/attempt, stale generation, missing projection/key/presence, foreign source adapter/ID refuse. Revoke-first vs transfer-first test at shared gate.

Controlling proposal: [Temporal master](../../samueldb-temporal/SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.


## Revision 241 — Local private historical policy prerequisites

**REQ-66629A68F913EAA5B08A-R241-01.** Test-only owner fixture retains independent original in-memory Source reference, scope identity, incarnation, policy generation and base/extent digest/cut, original policy and exact request borrow, real Resource attempt lineage. A same-label foreign source or policy or equal request on another fixture attempt cannot reuse permit. Explicit complete independent history/key-use/presence rights and per-immutable-field projection checked before any provider lookup. Meter input extent and compare full policy field extent and ordered unique projection without early hidden-vs-absent difference. Refuse invalid/nonselected cut, empty key or projection, unknown/duplicate fields, same-ledger independent attempt, stale policy, cancellation/revocation/invalidation. No backend call or result. Source metadata and canonical-key bytes here are inert fixture inputs, not verified archive/typed-key custody, and no live Core history attempt is available. Revalidation checks local revocation, not atomic release; no actual authorization intended.

**TEST-66629A68F913EAA5B08A-R241-01 (NotRun documentary obligation; verifies REQ-66629A68F913EAA5B08A-R241-01).** Five scoped unit tests: 8 independent rights combinations, independent primary projection, 26 budget/hidden-absent pairs, same-label foreign source/policy and independent same-ledger attempts, duplicate/unknown/empty projection and equivalent request reuse, cut/epoch/cancellation/revocation/invalidation. Existing runtime authorization unchanged; qualified historical source and common gate still NotRun.

Earlier contract body preserved. Actual local verification evidence is tracked separately; no production qualification.


## Revision 242 — Historical typed authorization composition review (held)

**REQ-66629A68F913EAA5B08A-R242-01.** The actual Rev242 independent existing DurablePrincipal host controls and prior private isolated historical-policy fixture intentionally do not compose into live history permission. Core gate fixture remains test-private; Recovery/StorageAPI historical source evidence is diagnostic only. Proposed callable shape for future exact approved owner integration: HistoricalPrincipal::authorize_point<'p>(&'p self, attempt: &'p Core::HistoryCommitAttempt<'p,'ledger>, request: &'p HistoryPointRequest<'ledger>, grant: &mut RequestGrant<'ledger>) -> Result<HistoricalPointPermit<'p,'ledger>>; HistoricalPointPermit::revalidate(&self, attempt: &Core::HistoryCommitAttempt<'_,'ledger>, grant: &RequestGrant<'ledger>) -> Result<()>. Types/lifetimes are design names, not declared APIs. No arbitrary public registration, no copied historical/live read token. Core provides opaque same-gate slot/attempt source and policy generation, original root/identity and lineage checks, not raw public permission flags. Security retains exact original immutable policy and request borrow, independently checks explicit history-source/key-use/presence/all projection rights before provider/descriptor existence lookup, checks complete declared field mapping only after successful preauthorization, and revalidates original checked evidence against same gate before private result preparation. Authorize and revalidate return a narrow noncloneable borrow, not final transfer authority, no data or serialized token.

A future reviewed concrete host invokes Security precheck, then the approved source owner, then exact Query projection and completion, and hands private still-charged result to Core's sole transfer gate. Core owns release witness mint from registered policy/source slot and exact candidate custody; an arbitrary Security callback or raw positive value must not mint witness. Core must not import Security; a static reviewed host composition is the only permissible bridge. Separate existing DurablePrincipal::authorize_lookup positive Get is not historical proof. Current epoch/source invalidation or revocation races after precheck are linearized solely under Core gate at final transfer; no callback under gate. Hidden vs absent always nondisclosing rejection before lookup on unauthorized ids; actual exact historical typed field admission and shared gate still held.

**TEST-66629A68F913EAA5B08A-R242-01 (NotRun documentary obligation; verifies REQ-66629A68F913EAA5B08A-R242-01).** Actual independent existing current policy identity/revoke comparison; prior private historical role tests preserved. Future integrated tests with original current historical slot/lease, current gate revocation, hidden/absent backend call counters, exact original field/descriptor/typed key/project and late revoke refusal.

Earlier contract body preserved. Actual local verification evidence is separate; historical integration and production qualifications remain held.


## Revision 243 — Actual counted diagnostic fixture authorization and typed revocation

**REQ-66629A68F913EAA5B08A-R243-01.** Bind exact consumed noncloneable Core HistoryFixturePolicySlot and original DurablePrincipal identity to separate immutable HistoricalFixturePolicy fields. Rights independently default-denied (Source, KeyUse, Presence); explicit each projected immutable ID. Gate attempt owns immutable HistoryFixturePoint with source/extent digests, target commit, canonical key and ordered fields; no caller substitute. Precheck exact same original registered slot, original identity and grant lineage, current Core gate and live original identity-owner status. Validate complete bounded policy/request lists and no duplicate/zero IDs; ensure exact after-base immutable object and permitted cut range, charge checked input and exact metered complete scans including hidden-vs-absent denial. Preserve previous private fixture as oracle using same inert evaluator (no duplicate field semantics). Permit borrows exact authority and original attempt; check ptr identity, same slot and grant at revalidation. HistoricalPointFixtureAuthority::revoke submits original slot typed event to shared counted Core diagnostic gate. No actual qualified source, no provider or row, no Core release witness; fixture output remains diagnostic, not production. Core trusted static host adapter qualification remains held; raw policy/provenance/bytes here are inert local fixture facts. Original ordinary DurablePolicy::revoke distinct from historical gate; full production shared current policy epoch still held.

**TEST-66629A68F913EAA5B08A-R243-01 (NotRun documentary obligation; verifies REQ-66629A68F913EAA5B08A-R243-01).** Independent actual selected external host: two actual Core Registry roots, foreign identical-label principal, 8 rights combinations, primary projection and hidden/absent no differing work, same-point separate registrations/lineage, revoke-first diagnostic refused vs diagnostic transfer-first, exact source invalidation denies borrowed permit. Existing eleven scoped unit tests and five compile-negative doctests; strict Clippy and ordinary profile regression.

Older contract body preserved. Local scoped actual verification evidence is separate; no production qualification.


## Revision 244 — One original positive diagnostic permission issuance

**REQ-66629A68F913EAA5B08A-R244-01.** The selected counted historical fixture authority consumes a distinct move-only Core policy slot. A private one-shot atomic latch permits at most one positive noncloneable permission issuance on the exact original authority/attempt. Verify original current identity, Core slot/attempt/grant and complete inert independent field-policy check first; resource or access refusal before issuance does not consume the latch. A competing issuance can win only once by compare_exchange. Recheck current scope after atomic claim; if a revocation/current-owner refusal wins during issuance, conservatively burn the claim rather than return/substitute a second permission. Repeated revalidation of the original borrowed permit remains allowed subject to current exact registration/lineage; no alternate equal permit may be minted for the same source lease. Historical fixture authority remains diagnostic; original source qualification and shared production-current policy enrollment remain held. No new dependencies, public signatures, ordinary permissions or output.

**TEST-66629A68F913EAA5B08A-R244-01 (NotRun documentary obligation; verifies REQ-66629A68F913EAA5B08A-R244-01).** Actual retained nonempty B1/H1 source selected exact continuation commit; linked actual Core counted registration, Security precheck and concrete source lease. Before fix repeated positive authorization incorrectly succeeds; after fix refuse with same Denied class, underfunded first precheck does not consume claim, two concurrent sibling grants of one original lineage compete for one issuance, revalidate winner repeatedly, observe/complete original exact source. All independent rights masks; hidden primary vs absent field equal error and charged precheck work with no source lease. Two byte-equivalent but separately counted registrations and source leases reject foreign permit, attempt and unrelated grant before source observation at zero additional charged work; both original leases retain their own valid one-shot observation. Typed revocation/source invalidation/cancellation before observation deny original permit and zero additional source work. Previous actual scoped fixtures and strict Clippy.

Earlier contract body preserved. Actual local evidence tracked separately. No production qualification or live permission widening.


## Revision 245 — Current original owner revocation mirrored into exact diagnostic gate

**REQ-66629A68F913EAA5B08A-R245-01.** Retain exact original issued AttemptLineage in private one-shot OnceLock (single successful set, no alternate issuance). Before any mirrored refusal, check original immutable slot/attempt/principal and grant lineage/current gate; unrelated or foreign or unfunded calls cannot revoke rightful slot. A genuine observed revocation of that exact already-bound ordinary identity owner causes the original history fixture slot's typed revoke before returning Denied on a funded current permit revalidation. Detached recheck_current_owner(prepared, grant) after the Core attempt has consumed the original marker requires prior issued original lineage, same exact moved prepared candidate/registration via PolicySlot::recheck_prepared, one checked work unit, exact original current immutable principal identity and ordinary owner status, then same prepared recheck. Observed original-owner revocation invokes original fixture slot's shared gate before denial. No arbitrary caller claim, no source lookup, no actual provider drain, no policy success inferred from source bytes. Exact foreign prepared or grant denied without mutation; insufficient original work denies before detached mirror. Security current alone cannot infer source correctness; physical Native observation and final source/provider cleanup remain separate owner work. Temporal fixture host performs both exact final rechecks before diagnostic marker finish. An ordinary policy revoke occurring after final check is not serialized atomically with marker movement; production historical enrollment/current co-revocation and real release remain held. Existing ordinary policy API unchanged.

**TEST-66629A68F913EAA5B08A-R245-01 (NotRun documentary obligation; verifies REQ-66629A68F913EAA5B08A-R245-01).** Actual nonempty B1/H1 retained Native fixture with exact Core counted slot, Security permit and completed original source lease: old ordinary identity-owner revoke before prepare, original current permit revalidate mirrors gate and Core prepare refuses; foreign/unfunded grant does not invalidate; old owner revoke after prepared and exact detached check invalidates gate and diagnostic finish refuses; independently prepared equal point with original grant refuses without mutating original; after completed Native source and prepared marker, actual physical CURRENT changed, Security current remains independently positive, source final recheck denies and invalidates slot, Security then refuses and diagnostic finish refused. Rerun previous concurrent sibling issuance one winner, failed precheck retry, complete origin lease and old controls. Strict Clippy; no production authority.

Earlier contract body preserved. Actual local verification evidence is separate; no production qualification.

## Revision 247 — Private dual-cut compatibility predicate and destination boundary

**REQ-66629A68F913EAA5B08A-R247-01.** Existing selected fixture-only HistoricalPointFixturePermit::check_comparison_pair is an inert pre-observation compatibility predicate, not a new action or comparison permission. Revalidate both exact original independently issued current point permissions and their separately admitted grant lineages; require the same actual original Security principal borrow, same Core instance/provider/generation/store and current DurableScope, distinct counted attempts, identical original source and extent digest coordinates/base frontier, identical immutable relation ObjectID, canonical key bytes and ordered projected FieldIDs, strictly increasing same-source commits. Charge each original request's complete checked comparison extent to its own grant and revalidate both after the complete comparison. Do not equate byte-identical requests, provider labels or independent Registry roots. Each request's catalog epoch may differ; actual original descriptor creation and full canonical typed descriptor compatibility must be verified separately by the source/Query owners. Individual authorized reads, this inert predicate and comparison of private exact values cannot independently authorize disclosure of a comparison, historical change, hidden existence, direction, timing or derived difference. The concrete static host must call the predicate before observing either side, retain both exact current and source proofs, and refuse the entire pending comparison if either side fails; no public output or common paired release gate admitted. A future public comparison requires separately approved explicit comparison and derived-result rights plus one actual jointly bound final current/retention/release gate on both originals, not two sequential successful point markers.

Fresh disjoint archive staging remains private diagnostic target preparation. A point permit gives no export, destination-stage, overwriting, writer, restore or promotion right. Fresh destination enrollment requires separately approved exact target root/parent/namespace identity that is distinct from original source and pinned to the same original attempt, destination-specific create/stage purpose, independently authorized complete source extent and per-field/object custody; actual conditional no-overwrite, checked file/parent barriers and independent readback are necessary physical evidence but not current destination permission or publication authority. A copied digest, caller-supplied path/alias or prior verification is not current source or destination policy. Denied/revoked/missing target authority before creation refuses, never inspects or modifies unauthorized target; after already authorized possible publication with unknown outcome, preserve exact original attempt/identity and checked cleanup/resolve under original authority. No runtime destination or comparison authority admitted by this note.

**TEST-66629A68F913EAA5B08A-R247-01 (NotRun documentary obligation; verifies REQ-66629A68F913EAA5B08A-R247-01).** Independent actual selected Core/Registry/Security host with two same-label actual roots and separate original principals: positive compatible same-owner original attempts; independently valid but foreign root, wrong source/extent/base/cut/object/key/projection, swapped or underfunded grant and revoked later permission refuse whole pair; original other permit remains current; no provider/backend or result invoked. Future actual typed comparison and disjoint destination state/permission tests require exact owner enrollment, typed descriptor values, fresh target grant, no-overwrite and common current release before any ordinary disclosure or publication.

Earlier contract body preserved; actual local evidence separate. No public policy registration, dependency, production qualification or destination promotion.

## Rev248 — known paired refusal and retained dual diagnostic current checks

**REQ-66629A68F913EAA5B08A-R248-01.** The prior statement about no paired release gate remains the prohibition on common *production* historical comparison disclosure authority: Core now has an isolated fixture-only counted paired diagnostic gate; the Security compatibility predicate does not itself create, authorize, or release that gate's result. Each side MUST first independently issue its exact current point permit, then pass the same-original-principal comparison predicate before either provider's admission or source observation. A distinct Security principal object independently bound through the same ordinary open permit on the same exact Registry instance is not the same original principal, and MUST NOT be accepted as the paired owner. A missing projected field or incompatible original principal MUST refuse the whole comparison before either provider starts. Where neither original side has begun work, the concrete Core paired gate may record the explicit known diagnostic refusal and settle both originals; a refusal, revoked permission or cancelled attempt is not evidence that any already-started provider work drained.

After both actual independently retained source fences and original prepared markers are held, recheck each original Security owner against its own exact prepared token and lineage grant before the single paired diagnostic terminal. A foreign or swapped prepared token, foreign grant, or unfunded same-lineage check MUST fail without authorizing or invalidating the other original. An exact funded observation of the genuine old ordinary policy revocation MUST mirror the associated still-pending fixture slot's revocation; the paired Core diagnostic gate then refuses both markers. A typed fixture slot revoke or cancellation that wins the joint gate also refuses the complete pair. Retention remains independently owed for each provider until exact postterminal checked release; refusal or transfer of diagnostic disposition does not release either physical fence. This selected static fixture does not serialize ordinary DurablePolicy revocation itself with the terminal transition, and does not authorize a comparison result, derived change, presence, data publication, export/restore, encryption, or live historical read. A future ordinary release still requires explicit comparison/projected-result rights and co-serialized original current-policy/source/retention authority; neither current ordinary point rights nor two independent successful current checks are equivalent.

**TEST-66629A68F913EAA5B08A-R248-01 (NotRun documentary obligation; verifies REQ-66629A68F913EAA5B08A-R248-01).** Use actual original counted Core pair and two independently retained native sources; reject missing field and independently valid same-root different principal before provider admission; prove explicit known refusal and checked settlement with no provider debt. After both physical lock acquisitions and prepared markers, exercise swapped prepareds/grants and zero WorkUnits then correct original funded checks; original pair remains eligible. Revoke actual ordinary policy after both locks; foreign and unfunded checks refuse without mirroring, exact funded original check mirrors and whole pair refuses; physical lock contenders must continue to fail before the separate exact terminal release of each original retained fence. Verify checked settlement and no hidden ordinary result. Test evidence is recorded separately and does not qualify public comparison or production release.

### Rev249 — explicit selected equality-only comparison entitlement

The existing point rights and exact comparison compatibility predicate do not authorize a derived result. Only in the selected static historical fixture, an independently scoped equality-only policy must exactly match original source and extent digest, base frontier, earlier and later commit, object, canonical key and ordered projected fields; policy metadata is inert. The moved opaque original Core comparison slot must be bound to the two original independently issued point permissions and exact root grants, not any same-lineage sibling. The same actual borrowed current Security principal is mandatory. Verify both originals before either provider starts, charge complete checked policy comparison extent under both grants, and fail closed if any check refuses. No alternate slot, synthetic Boolean, point permit or current ordinary policy label can mint this entitlement.

The move-only derived permission binds exactly one retained one-element Boolean backing owned and calculated by the trusted static comparison host, matching original left attempt lineage and both original root grants. The Security owner checks only its shape and opaque BufferCustody identity, not the Boolean value, calculation, interpretation or publication. Empty/multi-element, foreign and substituted backing or same-lineage sibling grants refuse; one-shot admission forbids replacing the original recorded custody even with byte-equivalent content. The permission MUST actually recheck both original current Security owners after both exact Core prepared tokens, under exact original grant roots, and verify the paired current slot again. An observed original ordinary-policy revocation is mirrored into its associated fixture slot; a derived typed revocation linearizes under the same paired Core gate. No late foreign or underfunded check can create an authorization or substitute current evidence.

Only the exact genuine move-only terminal marker from the eligible paired disclosure-specific Core terminal, complete actual detached current checks and exact originally bound Boolean backing can permit acceptance of the marker. Acceptance consumes it; wrong marker/backing, omitted final check or a diagnostic-only finish cannot be substituted. The trusted fixture host still must independently verify both actual checked postterminal retention releases and original registration settlements before observing its own one Boolean. Security returns no data; no ordinary/public result, row, field, direction, difference, presence, export, promotion or runtime authority exists. The typed slot revocation versus joint terminal is result-first or revoke-first under one gate; a prior winning terminal is not retroactively changed by a later typed revoke. Ordinary DurablePolicy revocation remains separately observed, not co-serialized with the fixture terminal; a production general disclosure gate and ordinary comparison rights remain held.

**REQ-66629A68F913EAA5B08A-R249-01.** Exact separately scoped equality right, both original current point authorities, exact moved comparison slot and root grants before provider; one bound one-element answer custody with complete actual prepared-owner checks, exact terminal marker and trusted host both independent postterminal drains/settlement before private Boolean observation. No ordinary result authorization.
**TEST-66629A68F913EAA5B08A-R249-01 (NotRun documentary obligation).** Actual counted same-root two-point host: empty/wrong comparison entitlement, source, key, cut, projection, object, swapped/sibling grants; wrong answer shape/backing, duplicate bind, typed revoke; actual paired host after both retained fences: omitted or wrong prepared check, wrong terminal/backing (including same-lineage sibling), revoke-first, result-first, both exact physical release and refusal cleanup. Separate actual logs, no production admission.

### Rev250 — selected single point projection custody; ordinary authority remains held

**REQ-66629A68F913EAA5B08A-R250-01.** Historical point rights use the one ordinary inert HistoricalPointRights vocabulary (legacy fixture names are aliases), not duplicated raw bit authority. Within the existing selected private historical-point-policy-fixture only, require original one-shot point authority and exact root grant before binding one privately produced projection backing from the same attempt lineage. Inspect only shape (zero length for possible absence/tombstone or exact original projected count) and opaque BufferCustody, never field/value semantics or presence inference. The actual Query owner verifies exact selected field/type/row state; no arbitrary buffer constitutes semantic output. Bind once, reject same-lineage sibling grants, malformed shape, foreign or substitute backing. After actual original prepared-current-owner check with exact root grant, exact original slot provenance may be offered to Core. A late typed revoke may still allow original slot provenance to settle known refusal, never infer successful transfer. Actual original Security policy slot and source/retention obligations remain distinct. Consume only genuine matching Core point terminal and same charged backing after final check; no data returned by Security. The trusted static host must separately complete actual checked postterminal source release and original registration settlement before observing its own projection. Existing diagnostic-only finish and comparison behavior remain distinct. Ordinary source-scoped policy metadata prerequisite is not an activated historical runtime policy.

**TEST-66629A68F913EAA5B08A-R250-01 (NotRun documentary obligation).** Selected exact original host: malformed/foreign/sibling/duplicate backing and grant rejection; omitted final current check cannot accept selected result marker; typed revoke-first known refusal and result-first prior terminal preservation; exact original backing only and no implied absence. Actual Query typed field and Native release/settlement independently verified; synthetic Resource marker test does not qualify physical provider.


## Revision 252 — Explicit independent selected B1 history-point policy

**REQ-66629A68F913EAA5B08A-R252-01.** Existing selected historical-point policy bind exclusively admits explicit Core H1 kind and strict nonzero extent/later commit. B1-only bind_b1 requires independently supplied exact expected nonzero StoreID/B1 footer, exact positive commit and catalog epoch, explicit Core B1 kind, no extent and base==commit. No ordinary H1 policy or output receipt may substitute. Complete source/key-use/presence/every requested field rights and exact original current principal/root/attempt/lineage checks still required before provider access. Exact immutable B1 scope checked again at permit issuance, paired comparison remains H1-only. Current owner and retained source terminal/actual cleanup remain independently required, no production archived authority or hidden existence disclosure.

**TEST-66629A68F913EAA5B08A-R252-01 (NotRun in design; verifies REQ-66629A68F913EAA5B08A-R252-01).** Actual linked nonempty B1 checkpoint F6/E2 with original native database absent: exact independent B1 scope and full projected rights permit selected private typed field only after retained source terminal and actual disposal/registration settlement; missing field rights hidden-vs-absent equally denied before physical source; wrong footer/catalog epoch, H1 bind substitute, late revocation, actual archive mutation deny. Existing H1 and comparison suites remain supported. Scoped local evidence separate.

## Rev257 approved private-only settlement/handoff responsibility (design only)
**REQ-66629A68F913EAA5B08A-R257-SETTLE-01.** Doc79 SETTLE-01/06 private new-store handoff requires independent authority of the actual fresh target StoreID and private import identity, complete original settlement operation and current target principal/tenant/client/scope revision, selected exact plan/next preimage, target policy revision and provider qualification. Distinguish private settlement authorization (no writer), selected private execution authorization and later separate PublishImport/ordinary discovery. Reject generic ordinary rights, source/archive grants, stale revisions, foreign import/target/owner, revoked subject or changed operation/roster. Recheck current target policy before quarantine/transfer and after exclusive physical successor reacquisition before any selected effect. Authorization authorizes only its scope and cannot prove actual original terminal, provider drain, outcome, Resource accounting, Registry transfer or physical nonoverlap. No production policy provider or new enum/action activation in this docs-only refinement.
**TEST-66629A68F913EAA5B08A-R257-SETTLE-01 (NotRun; proposed runtime acceptance).** Applicable Doc79 TEST-2D0056164B90146D16DB-R257-SETTLE-01 through -05 controls; verify exact positive owner evidence, foreign/stale/conflicting/incomplete and unknown refusal, uninterrupted ordinary exclusion and no public receipt, with every claimed cleanup and local handoff checked independently. Existing Rev257 runtime remains unchanged; no production or successor writer qualification inferred.

## Rev258 selected authorization prerequisite implementation note

Exact selected private settlement policy checking is implemented only in the original `DurablePrincipal` and separately provisioned `PrivateSettlementPolicy` owners, not this ordinary authorization module. It verifies actual selected Core permit lineage and complete exact reviewed private target scope and current owner revocation. It supplies no ordinary `DurableAction`, source authority, original physical proof, accounting outcome or successor admission. Doc79 S5, publication and production proof remain held.

## Rev259 successor-only current policy refinement

Actual selected private successor Security authorization belongs to independent policy and opaque successor binding, not this ordinary authorization module. It reuses exact inert previous handoff context but cannot transfer original or source authority. S5 current checks establish only local private non-serving qualification prerequisite; future dispatch requires its own current permit and authorization, no public receipt/writer or production proof.

## Rev260 actual selected private dispatch refinement

The exact original fresh private dispatch authorization belongs solely to bound private successor principal and independent private execution policy, not this ordinary authorization module. Genuine selected Prepared/DispatchPending phase and exact one-use rights; ordinary actions and old S5 prospective checks cannot substitute. Current authorization before possible effect and before positive actual outcome is checked; denial never invents physical outcome or clears original unresolved claim.
