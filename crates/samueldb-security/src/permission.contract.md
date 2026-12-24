---
document_id: "SDB-DOC-6E32EA729FDAB3A6666B"
title: "Rust contract: crates/samueldb-security/src/permission.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 17
package_revision: 251
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-security/src/permission.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/permission.contract.md"
implementation_path: "crates/samueldb-security/src/permission.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6E32EA729FDAB3A6666B-813FFB0E44","REQ-6E32EA729FDAB3A6666B-6D2BA34116","REQ-6E32EA729FDAB3A6666B-R153-01","REQ-6E32EA729FDAB3A6666B-R153-02","REQ-6E32EA729FDAB3A6666B-R158-01","REQ-6E32EA729FDAB3A6666B-R161-01","REQ-6E32EA729FDAB3A6666B-R170-01","REQ-6E32EA729FDAB3A6666B-R171-01","REQ-6E32EA729FDAB3A6666B-R172-01","REQ-6E32EA729FDAB3A6666B-R215-01","REQ-6E32EA729FDAB3A6666B-R218-01","REQ-6E32EA729FDAB3A6666B-R219-01","REQ-6E32EA729FDAB3A6666B-R220-01","REQ-6E32EA729FDAB3A6666B-R220-02","REQ-6E32EA729FDAB3A6666B-R221-01","REQ-6E32EA729FDAB3A6666B-R221-02","REQ-6E32EA729FDAB3A6666B-R225-01","REQ-6E32EA729FDAB3A6666B-R240-01","REQ-6E32EA729FDAB3A6666B-R250-01","REQ-6E32EA729FDAB3A6666B-R251-01"]
test_ids: ["TEST-6E32EA729FDAB3A6666B-A2E94225D0","TEST-6E32EA729FDAB3A6666B-55116AEEF9","TEST-6E32EA729FDAB3A6666B-66BC268FF8","TEST-6E32EA729FDAB3A6666B-R153-01","TEST-6E32EA729FDAB3A6666B-R153-02","TEST-6E32EA729FDAB3A6666B-R158-01","TEST-6E32EA729FDAB3A6666B-R161-01","TEST-6E32EA729FDAB3A6666B-R170-01","TEST-6E32EA729FDAB3A6666B-R171-01","TEST-6E32EA729FDAB3A6666B-R172-01","TEST-6E32EA729FDAB3A6666B-R215-01","TEST-6E32EA729FDAB3A6666B-R218-01","TEST-6E32EA729FDAB3A6666B-R219-01","TEST-6E32EA729FDAB3A6666B-R220-01","TEST-6E32EA729FDAB3A6666B-R220-02","TEST-6E32EA729FDAB3A6666B-R221-01","TEST-6E32EA729FDAB3A6666B-R221-02","TEST-6E32EA729FDAB3A6666B-R225-01","TEST-6E32EA729FDAB3A6666B-R240-01","TEST-6E32EA729FDAB3A6666B-R250-01","TEST-6E32EA729FDAB3A6666B-R251-01"]
referenced_requirement_ids: ["F21","F22","F23","F70"]
prior_document_sha256: "75a2a932a6b83739138cf7750fb679963910f8f30fd7a257ce105d82146c17a5"
source_revision: "Rev145"
coverage_status: "R172 GROUP0 typed Integer grouped design; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ae3fcb8e6001e6ef95c3ad6a510a1bb8548bca0e9e9abbeaf2d6892fee3a7110"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-6E32EA729FDAB3A6666B-813FFB0E44","REQ-6E32EA729FDAB3A6666B-6D2BA34116"],"dependency":["TEST-6E32EA729FDAB3A6666B-66BC268FF8"],"verification":["TEST-6E32EA729FDAB3A6666B-66BC268FF8"]}}
paired_requirement_tests: [{"requirement":"REQ-6E32EA729FDAB3A6666B-R153-01","test":"TEST-6E32EA729FDAB3A6666B-R153-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R153-02","test":"TEST-6E32EA729FDAB3A6666B-R153-02","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R158-01","test":"TEST-6E32EA729FDAB3A6666B-R158-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R161-01","test":"TEST-6E32EA729FDAB3A6666B-R161-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R170-01","test":"TEST-6E32EA729FDAB3A6666B-R170-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R171-01","test":"TEST-6E32EA729FDAB3A6666B-R171-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R172-01","test":"TEST-6E32EA729FDAB3A6666B-R172-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R215-01","test":"TEST-6E32EA729FDAB3A6666B-R215-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R218-01","test":"TEST-6E32EA729FDAB3A6666B-R218-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R219-01","test":"TEST-6E32EA729FDAB3A6666B-R219-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R220-01","test":"TEST-6E32EA729FDAB3A6666B-R220-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R220-02","test":"TEST-6E32EA729FDAB3A6666B-R220-02","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R221-01","test":"TEST-6E32EA729FDAB3A6666B-R221-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R221-02","test":"TEST-6E32EA729FDAB3A6666B-R221-02","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R225-01","test":"TEST-6E32EA729FDAB3A6666B-R225-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R240-01","test":"TEST-6E32EA729FDAB3A6666B-R240-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R250-01","test":"TEST-6E32EA729FDAB3A6666B-R250-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R251-01","test":"TEST-6E32EA729FDAB3A6666B-R251-01","status":"NotRun"}]
r218_prior_document_sha256: "52240219210bc10c3e650c455e069f248e1e64ee160544b4b4e5e75cda92c658"
r219_prior_document_sha256: "7b795d43b514758c9192062d13703b5625b2662ea86a6cc756441b9bcb18668a"
r220_prior_document_sha256: "30d73356f6e781cc84b8da431ae38948091ca5d04dd6d9f00e3d141af1c5c3af"
r250_prior_document_sha256: "d367f3e18229a36bf79b924e0633ae40dbf86e953503e9c991e8d402646ea646"
r251_prior_document_sha256: "e6985f4454f27932adccea9bdb42fd8ae5cc01ec246a8ca776f878d2afef86a7"
---

# Rust contract: crates/samueldb-security/src/permission.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-security/src/permission.rs` · **Owner:** [security authority](../../../docs/implementation/crates/security.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F21](../../../docs/implementation/features/F21.md), [F22](../../../docs/implementation/features/F22.md), [F23](../../../docs/implementation/features/F23.md), [F70](../../../docs/implementation/features/F70.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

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

## Attribute provenance and reclassification (R079)

Scope propose, approve, activate and fact-reading privileges separately. An admin proposal label conveys neither approval nor access to original fact values.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**IntersectAdmission(requested capability, verified entitlement, policy scope, resource ceiling) → exact admissible intersection or refusal.** Evaluate operation and distinct subject/audience before consuming the grant. A loan permitting one authorized field cannot widen by joining an unrelated role; unknown delegated effect refuses, leaves grants unchanged and starts no work.

## Paired interface R092 · U11

[Integration rule U11](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u11) · [Counterpart](../../../crates/samueldb-security/src/authorization.contract.md).

**U11 producer → Security Authorization (crates/samueldb-security/src/authorization.rs).** Supply BoundedEntitlementIntersection with current generation, supported operation and exact subject/object/audience scope before acquisition of owner resources. Authorized read with an empty write intersection cannot create write context; release evaluation reservations on denial.

## Implementation acceptance R097-OPS-27

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D27.** Intersection fixture grants subject read+inspect at object A, requested operation read for A and no broader audience. Valid intersection contains read only. Change requested audience/object or refresh into revoked policy generation: no provider admission, retained grant or existence leak. Release temporary claim evidence.

## End-to-end schedule R101-O02-2

[Implementation schedule O02](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o02) · [Step 1](../../../crates/samueldb-cli/src/commands/user.contract.md#end-to-end-schedule-r101-o02-1) · [Step 3](../../../crates/samueldb-security/src/policy_admin.contract.md#end-to-end-schedule-r101-o02-3). Documentary acceptance only; not executed.

**O02 · Constrain live authority.** Check exact grant/revoke entitlement at current epoch, independent of role listing and of privileges that proposed policy would introduce. A read-only actor with valid proposal digest gets no mutation grant. Successful action context retains exact subject and epoch; release evaluation lease on refusal.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

**Permission intersection sign-off.** Enumerate expected rights independently for actual actor, object, audience and governed epoch then compare issued bounded context. Negative asks new audience/write through an older approved read; no broadened grant, resource loan or downstream call. Preserve only allowed denial metadata and release temporary claim evidence.

## Build prerequisites and handoff R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#implementation-order). Design only; NotRun.

**Build handoff:** Compute bounded scope intersection only after verified subject, operation, policy generation and effect admission are known; supply current eligible authorization evidence to requesting owner. Keep read, execution and publication grants distinct. Unknown/stale/effect-mismatched grant denies or refuses, and no privilege is inherited from unrelated role, manifest signer or caller-selected audience.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Wrong effect/object/audience or expired entitlement yields no admissible intersection and retires private evaluation state. Valid execute grant but denied release cannot imply output authorization; drop bounded result staging while leaving owner disposition unchanged. Retry depends on fresh exact effect and disclosure grant, plus original resolution for unknown earlier work.

## Master clause reconciliation R118 M20-007

[Pinned master clause M20-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1061-L1061) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m20-007). Reviewed-partial; design only, runtime NotRun.

Represent effective rights as exact subject, scope, action/effect and disclosure intersections, not a permission string with implicit descendants. A read of a derived representation and a read of its source bytes are distinct actions; the narrower lease cannot be turned into source-key or original-content access. Absent necessary rights refuse without enumerating hidden targets or altering caller authority.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

**Release relevance:** First G1-V admission checks its bounded synthetic local scope; reusable AUTH1 and hosted/protected effects require separate tested authority intersections, revocation and no-publication cases. Unknown action/audience evidence refuses affected operation before dispatch. Requalify exact role/effect/purpose combination before reuse rather than inheriting from read success.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Match admitted typed subject/object/action and policy evidence within security's allowed seams; no direct extension API, registry, server or transaction import to grant permission by probing actual effects. Bounded intersection is separate from provider/effect authority and final publication. Unproved or expired scope refuses before owner context is issued.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

**Entitlement intersection worksheet.** Subject S currently allowed read and inspect on A requests only read; independent fixture policy expects scoped read and no inherited inspect/write permission. Repeat for B, alternate audience or a stale grant generation; no owner-use context may be created. Retain permitted decision classes, checked immutable scope and owner resource-grant counts, not hidden identity attributes or protected rows.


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
| Dependencies | L61: Build prerequisites and handoff R112 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L59: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L1: Rust contract: crates/samueldb-security/src/permission.rs | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R126 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-6E32EA729FDAB3A6666B-813FFB0E44 | 12 | requirement_group |
| REQ-6E32EA729FDAB3A6666B-6D2BA34116 | 17 | requirement_group |
| TEST-6E32EA729FDAB3A6666B-A2E94225D0 | 22 | evidence_group |
| TEST-6E32EA729FDAB3A6666B-55116AEEF9 | 55 | evidence_group |
| TEST-6E32EA729FDAB3A6666B-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/security.md](../../../docs/implementation/crates/security.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R086; L36: **IntersectAdmission(requested capability, verified entitlement, policy scope, resource ceiling) → exact admissible intersection or refusal.** Evaluate operation and distinct subject/audience before consuming the grant. A loan permitting one authorized field cannot widen by joining an unrelated role; unknown delegated effect refuses, leaves grants unchanged and starts no work. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Evaluate current scoped policy, purposes and copy/pin constraints before disclosure; validate output scope; existing IDs REQ-6E32EA729FDAB3A6666B-813FFB0E44, REQ-6E32EA729FDAB3A6666B-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: **Dependency/authority guard:** Match admitted typed subject/object/action and policy evidence within security's allowed seams; no direct extension API, registry, server or transaction import to grant permission by probing actual effects. Bounded intersection is separate from provider/effect authority and final publication. Unproved or expired scope refuses before owner context is issued.; existing IDs TEST-6E32EA729FDAB3A6666B-66BC268FF8 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: **Failure decisions:** Wrong effect/object/audience or expired entitlement yields no admissible intersection and retires private evaluation state. Valid execute grant but denied release cannot imply output authorization; drop bounded result staging while leaving owner disposition unchanged. Retry depends on fresh exact effect and disclosure grant, plus original resolution for unknown earlier work. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R135; L96: **Entitlement intersection worksheet.** Subject S currently allowed read and inspect on A requests only read; independent fixture policy expects scoped read and no inherited inspect/write permission. Repeat for B, alternate audience or a stale grant generation; no owner-use context may be created. Retain permitted decision classes, checked immutable scope and owner resource-grant counts, not hidden identity attributes or protected rows.; existing IDs TEST-6E32EA729FDAB3A6666B-66BC268FF8 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-6E32EA729FDAB3A6666B-813FFB0E44, REQ-6E32EA729FDAB3A6666B-6D2BA34116 and existing verification identifiers TEST-6E32EA729FDAB3A6666B-66BC268FF8 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

IntersectAdmission combines requested capability, verified entitlement, policy scope and resource ceiling into exact admissible grant or refusal.

Controlling and related design paths: [authorization.contract.md](authorization.contract.md) · [policy.contract.md](policy.contract.md) · [principal.contract.md](principal.contract.md).

### Normative behaviour and paired acceptance

**REQ-6E32EA729FDAB3A6666B-R153-01.** Permission intersection MUST NOT widen when unrelated role grants are combined.

**TEST-6E32EA729FDAB3A6666B-R153-01 (NotRun; verifies REQ-6E32EA729FDAB3A6666B-R153-01).** NotRun: Caller has read field A scope and separate write field B role; request write field A and assert empty intersection despite role count.

**REQ-6E32EA729FDAB3A6666B-R153-02.** Delegated effects with unknown scope MUST refuse before consuming quota or owner resources.

**TEST-6E32EA729FDAB3A6666B-R153-02 (NotRun; verifies REQ-6E32EA729FDAB3A6666B-R153-02).** NotRun: Present read loan but omit required delegated audience evidence; assert no context and unchanged budget.

### Applicability and remaining decisions

Permission narrows evidence; authorization binds actual operation and resource.

**Open before D4:** Exact intersection representation and generation fence remain open.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 158 — G1-V semantic reconciliation

For the first G1-V synthetic profile, permission consumes an owner-supplied immutable local scope tuple (exact owner-root and incarnation, synthetic tenant, namespace main, authorized action set and any approved name/object scope restriction, current scope revision), the current phase/operation and independently supplied bounded resource grant. Compare typed identities exactly and require requested action in admitted set and requested name/object scope subset; no union of role labels, wildcard escape, permission from raw identifier, or new effect on mismatch. Immutable preopen candidate carries declared scope only; current live binding is required for per-operation narrowing. A narrowed child can only intersect existing allowed actions/scope and preserve current root/incarnation; empty intersection refuses Denied before protected access or resource reservation. Authority for name-resolution and resolved-object checks follows authorization owner, with same exact scoped basis. Local scope invalidation/close fences future use but permits original cleanup only; no new AUTH1 expression, remote policy reload, delegation or protected disclosure support. Resource quota remains a separate owner decision.

Controlling design references: [principal.contract.md](principal.contract.md) · [authorization.contract.md](authorization.contract.md) · [policy.contract.md](policy.contract.md) · [context.contract.md](../../samueldb-core/src/context.contract.md).

**REQ-6E32EA729FDAB3A6666B-R158-01.** G1-V local permission intersection MUST retain exact incarnation and action/object scope with no widening or hidden quota grant.

**TEST-6E32EA729FDAB3A6666B-R158-01 (NotRun; verifies REQ-6E32EA729FDAB3A6666B-R158-01).** NotRun: Use synthetic live tuple allowing Get/Scan for object A; derive child allowing Get(A), expect eligible. Request Put(A), Get(B), or same Get(A) with another incarnation/generation; all Denied before provider or reserve. Compare scope relation and counters, no mutation or wider parent authority. Cleanup prior original child under close drains only its own reservation.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

For mode3 only evaluate the already admitted synthetic principal/current StoreID-derived tenant, main namespace, policy epoch 0 and retry window 1, exact original current action/identity and scoped grant. Distinguish typed Create admission from historical Resolve of the same original scoped key; a raw known key is never permission. Narrowing validates same current instance and scopes; no wildcard, role union, stale incarnation or prior-mode proof. No policy/credential machinery, serialization of permits or new authority; unauthorized output is nondisclosing. This descriptor is used by the existing owner authorization fixture.

Controlling design references: [authorization.contract.md](authorization.contract.md) · [policy.contract.md](policy.contract.md) · [principal.contract.md](principal.contract.md) · [context.contract.md](../../samueldb-core/src/context.contract.md).

**REQ-6E32EA729FDAB3A6666B-R161-01.** MUST require exact current mode3 synthetic permission scope for separate typed admission and historical lookup, never infer permission from an old token or raw key.

**TEST-6E32EA729FDAB3A6666B-R161-01 (NotRun; verifies REQ-6E32EA729FDAB3A6666B-R161-01).** Proposed NotRun: inert permitted Create scope and unrelated original-key lookup descriptor share a raw key label; the lookup remains denied unless current scoped evidence independently matches, without disclosing an allocation identifier.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 170 — SQL-J1 local exact reference join handoff

Proposed SQLJ1-local G1-V narrow reference-only candidate. Preserves broader legacy SQL-J1 and all prior SQL0/SDL0/Q0 cells. No graph expansion, activation or runtime claim.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [authorization.contract.md](authorization.contract.md) · [catalog.contract.md](../../samueldb-catalog/src/catalog.contract.md).

**REQ-6E32EA729FDAB3A6666B-R170-01.** MUST intersect requested exact role/action/object/field grants without merging self join scopes; permission to project does not imply join, filter or implicit ordering access. Reuse of same relation ID is admissible only with independently proven left/right role bindings.

**TEST-6E32EA729FDAB3A6666B-R170-01 (NotRun; verifies REQ-6E32EA729FDAB3A6666B-R170-01).** NotRun: Authorize L.id ordering and R.id projection only; two aliases of same relation must still be refused for missing R.id ordering, without treating L permission as sufficient.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Restricted proposed typed one-source global reduction using original Q0 and sole Core final gate. No new authority, grouping, HAVING, spill, remote, join, SQL adapter, format or runtime activation claimed here. AGG0 does not admit filters or policy transformation operators; immutable local row visibility and deny-before-scan still apply.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [authorization.contract.md](authorization.contract.md).

**REQ-6E32EA729FDAB3A6666B-R171-01.** Permission checks MUST retain aggregate operand-use, predicate-use, ordering-use and final derived disclosure as distinct requested purposes within existing scoped role/action authority, without interpreting a structural descriptor, matching field name or permission to view an existing projection as aggregate approval. COUNT(*) requests no field value operands but still requires scoped row and ordering permissions.

**TEST-6E32EA729FDAB3A6666B-R171-01 (NotRun; verifies REQ-6E32EA729FDAB3A6666B-R171-01).** NotRun: Permit project amount but deny aggregate-use, and permit aggregate-use but deny final derived output in separate controls. Both aggregate requests refuse and expose neither total nor number of hidden rows.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Proposed agg0-grouped/GROUP0 only: one admitted local typed nullable Integer grouping field; CountRows, CountField and SumInteger semantics belong to Query. Full exact ascending Integer groups then typed Null, one original scoped Q0 result only. No WHERE, spill, parallelism, SQL text, AUTH1/provider activation, index, formats or source changes.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [authorization.contract.md](authorization.contract.md) · [policy_fence.contract.md](policy_fence.contract.md) · [masking.contract.md](masking.contract.md).

**REQ-6E32EA729FDAB3A6666B-R172-01.** Permission MUST distinguish grouping-field use, emitted key/bucket identity and complete group count/disclosure from operand-use and aggregate-only result permission, under existing owner purpose checks with no new action registry. For GROUP0, no WHERE/predicate roles or masking transforms may be added to reinterpret grouping.

**TEST-6E32EA729FDAB3A6666B-R172-01 (NotRun; verifies REQ-6E32EA729FDAB3A6666B-R172-01).** NotRun: Authorize aggregate use of nullable Integer x but deny disclosure of its Null bucket and group keys; GROUP0 refuses instead of returning a redacted or renamed bucket. Previously authorized global reduction remains distinct.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 215 — Explicit independently scoped field roles

**REQ-6E32EA729FDAB3A6666B-R215-01.** An inert Q0 field policy MUST key by exact relation ID and exact within-relation field identity, independently enable row domain enumeration and result disclosure, and require the distinct PrimaryOrder, Predicate and Projection uses. No role derives from another role or from ordinary Scan/AllMain. Unknown relation/role and missing row/disclosure flag refuse; duplicate relation/field identities, reserved/zero identities and empty role assignments are malformed. Validate finite actual lengths and meter all traversed comparisons; no fixed semantic cap, wildcard expansion, result construction, external policy import or grant issuance.

**TEST-6E32EA729FDAB3A6666B-R215-01.** Actual unit `permission::q0_tests::explicit_field_roles_and_all_disclosure_requirements` covers the permitted combination, wrong relation/primary/predicate/projection roles, missing row/disclosure, duplicate field/relation. Actual standalone fixture checks every declared predicate field and denies ungranted branch access before any scan. Integrated actual attempt and final release remain NotRun.

This scoped local implementation candidate does not qualify the complete Q0 profile or alter previous source/path/owner decisions. Broad runtime evidence remains NotRun.


## Revision 218 — exact local SQL0-Q0 owner binding

**REQ-6E32EA729FDAB3A6666B-R218-01.** The common exact relation policy selection checks all declared relations under a charged work bound. Require_relation is a prerequisite only and preserves existing field-use checks: primary ordering, predicate, projection, enumeration and disclosure remain separately authorized. Reserved zero field ID cannot match policy. No broadening from a label or matching numeric ID.

**TEST-6E32EA729FDAB3A6666B-R218-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Selected SQL0-Q0 and native Q0 builds use the same declared policy evaluator. Actual role-denial fixtures compare absent and ungranted fields. General runtime policy qualification remains NotRun.

No new package edges, Core gate, provider activation, runtime release, durable/wire format or general query compatibility is granted by this scoped safe-Rust candidate. Prior clauses and design maturity outside this exact profile remain unchanged.


## Revision 219 — exact local AGG0 aggregate authority

**REQ-6E32EA729FDAB3A6666B-R219-01.** Aggregate permission is a new independent inert role bit 8, not a wire format or grant identity. Existing bits PrimaryOrder=1, Predicate=2, Projection=4 stay unchanged. The existing relation constructor initializes aggregate_rows and disclose_aggregate false; with_aggregate_rights changes only the two named facts. For AGG0, Security MUST require independently admitted enumeration, aggregate row authorization, derived disclosure, primary-order use and every distinct aggregate operand use. Ordinary projection/result rights MUST NOT imply aggregate rights, nor the reverse. COUNT(*) permits zero operands but no other waiver; ordinary empty projection remains invalid. Name-selected AllMain requires a full policy walk and some possible aggregate relation before owner resolution, then exact relation selection independent of ordinary disclosure. Every fixed-policy entry comparison is charged and there is no hardcoded limit. This adds no data/metadata access or grant mint.

**TEST-6E32EA729FDAB3A6666B-R219-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Actual Security unit fixtures aggregate_policy_role_bits_and_independent_disclosure_matrix (16 independent flag combinations plus role and legacy-constructor controls) and aggregate_policy_hidden_absent_exact_error_and_charged_work (33 work allowances, two field/relation error+consumed-work comparisons at each) passed. Both release all retained reservations. Full registered host and live release checks are separate; production qualification remains NotRun.

This amendment applies only to the approved local typed AGG0 selector and same original Q0 final gate. Prior clauses remain intact; GROUP0, SQL/SDL aggregate syntax, durable modes, remote policy, cryptography, provider and hosted activation remain outside scope.


## Revision 220 — exact local GROUP0 Security owner

**REQ-6E32EA729FDAB3A6666B-R220-01.** GROUP0 adds separate inert GroupingKey bit 16, keeping all previous bit assignments. Existing relation constructor defaults group key disclosure, Null-bucket disclosure, group cardinality, group order and group output false. The explicit with_grouped_rights builder changes only those five facts. GROUP0 requires existing row enumeration plus all five new rights, PrimaryOrder, exact GroupingKey and AggregateOperand for every selected unique reducer operand; grouping-key use does not imply its aggregate use, and neither global AGG0 disclosure/rows nor ordinary projection disclosure substitutes for the new grouped result right. COUNT(*) requires no reducer field but still requires grouping/row/key/disclosure. Both full policy walks and exact names/IDs preserve nondisclosing refusal; no fixed cap, role union, serialized code or issuer.

**TEST-6E32EA729FDAB3A6666B-R220-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Actual grouped_policy_complete_independent_rights_and_purposes checks 64 enumeration+group rights combinations, including grouping key also used as reducer requiring both roles, global-only denial and no group-to-global/projection widening. grouped_policy_hidden_absent_work_and_error_equality checks 33 work allowances and 99 exact error+consumed-work comparisons for hidden/missing key, operand and relation. All held accounting returns to zero. Full actual owner scan and release tests are separately tracked.

This amendment applies only to the approved local typed GROUP0 selector and the same original Q0 final gate. Prior owner clauses and other selectors remain intact; no new format, provider, hosting, policy issuer or general production qualification.


## Revision 220 — exact local Q0-ORDER1 Security owner

**REQ-6E32EA729FDAB3A6666B-R220-02.** Q0-ORDER1 adds distinct inert RankingKey bit 32 and disclose_order=false on existing relation construction. Explicit with_order_rights changes only order disclosure. This ordered operation needs the original independently authorized row enumeration and result disclosure; exact PrimaryOrder, all predicate and projection roles, distinct RankingKey even when hidden, plus order disclosure all hold before scan. Ranking permission never derives from projection or predicate and never grants them. Complete charged fixed-policy walks maintain hidden/absent denial equality. No fixed cap, locale, external comparator or serialization introduced.

**TEST-6E32EA729FDAB3A6666B-R220-02 (NotRun for full acceptance; scoped executed evidence recorded separately).** Actual order_policy_separate_ranking_and_disclosure_matrix covers eight enumeration/result/order flag combinations, legacy constructor, missing role, overlapping roles requiring both and preservation of ordinary Q0 rights. order_policy_hidden_absent_work_and_error_equality checks 33 work allowances and 132 exact error+consumed-work comparisons for ranking/predicate/projection and relation. All held reservations are restored. Complete runtime owner qualification is separate.

This amendment applies only to the approved local typed Q0-ORDER1 selector and the same original Q0 final gate. Prior owner clauses and other selectors remain intact; no new format, provider, hosting, policy issuer or general production qualification.


## Revision 221 — SQL-J1 distinct occurrence policies

**REQ-6E32EA729FDAB3A6666B-R221-01.** Q0RelationGrant::with_join_role MUST specify separate inert Q0JoinRoleGrant for Left and Right occurrences. Each grant requires independent enumeration, derived cardinality and output disclosure; a LEFT right occurrence additionally requires null-extension permission. Q0JoinFieldGrant declares independent PrimaryOrder, Equality, Residual, Predicate (WHERE) and Projection uses. No Q0 usage or row/disclose flag implies join rights; same-object self-join requires both grants. Complete fixed policy walks are charged; hidden versus absent ID/field produce the same refusal and charged work for equal request shapes. Role grants validate nonzero field IDs, nonempty uses and no duplicate ID per occurrence. No wire format, registry mutation or semantic field-count cap.

**TEST-6E32EA729FDAB3A6666B-R221-01 (NotRun for full acceptance; scope-specific evidence separate).** join_role_occurrences_and_independent_disclosure_matrix exercises all 16 right-side flags with a separate left grant, including self-join, wrong field purpose and ordinary proof refusal. join_hidden_absent_exact_error_and_work covers both relation/operand pairs under WorkUnits 0..32 (66 comparisons) with exact error/consumption parity and release.

Applies only to the selected local synthetic volatile scope, preserving prior contracts. No production, durable, remote, credential, cryptographic or hosted activation.


## Revision 221 — SDL-K1 independent lookup, key and result rights

**REQ-6E32EA729FDAB3A6666B-R221-02.** Q0RelationGrant::with_k1_rights adds independently default-false lookup, key_use and result disclosure (including verified absence) permissions on an exact logical KV namespace ID. Generic Get, Q0 enumeration and ordinary/aggregate grants do not imply these three facts; successful K1 policy selection does not grant ordinary scan. Complete charged fixed-policy walk treats hidden/excluded and absent namespace IDs equivalently. Physical descriptor/key ownership and existence remain outside policy declarations.

**TEST-6E32EA729FDAB3A6666B-R221-02 (NotRun for full acceptance; scope-specific evidence separate).** k1_namespace_requires_all_three_rights_and_not_scan tests all 8 flag combinations and legacy rights. k1_hidden_absent_exact_work_and_error tests 33 resource budgets with equal complete error and consumption and zero retained reservation.

Applies only to the selected local synthetic volatile scope, preserving prior contracts. No production, durable, remote, credential, cryptographic or hosted activation.


## Rev225 selected D1C-ID1 authority prerequisite

REQ-6E32EA729FDAB3A6666B-R225-01: The selected durable action set MUST remain separate from volatile/Q0 permissions. Explicit flags gate open, reads, writes, creation, point/scan, reserve, commit and resolve; unavailable or incompatible actions deny rather than widening to another profile.

TEST-6E32EA729FDAB3A6666B-R225-01: Exercise selected profile and prior independent profiles, including scope mismatch and incomplete/invalid observation controls applicable to this owner. Exact local run evidence is retained separately; full durable integration and physical recovery acceptance remain NotRun.


## Revision 240 — Narrow historical point design boundary

**REQ-6E32EA729FDAB3A6666B-R240-01.** Proposed historical point rights separate default-false from existing DurableActionSet: source existence/access bound to exact selected archive/lease, immutable object, key-use, presence-disclosure, each projected immutable FieldID. No live Get/Scan, name grants, receipt grant, key-use implying key-project permission, or ordinary archived policy substitution. No wire action IDs assigned.

**TEST-6E32EA729FDAB3A6666B-R240-01 (NotRun; verifies REQ-6E32EA729FDAB3A6666B-R240-01).** Independently deny each permission with identical nondisclosing denial and zero history lookup; key-use yes/project primary no; denied second projected field hides whole result.

Controlling proposal: [Temporal master](../../samueldb-temporal/SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.

### Rev250 — one historical point rights vocabulary

**REQ-6E32EA729FDAB3A6666B-R250-01.** HistoricalPointRight and HistoricalPointRights are inert D1C metadata types for independent Source, KeyUse and Presence; default empty denies each, no live Get/Scan inheritance or public wire action IDs. Projection grants remain an independently checked list of immutable FieldIDs; key-use does not grant projection of primary/key fields. Existing selected historical fixture names alias this one vocabulary and its complete-rights predicate, with no authority widening or duplicate bit semantics. Actual ordinary history enrollment/current revocation and transfer remain held.

**TEST-6E32EA729FDAB3A6666B-R250-01 (NotRun documentary obligation).** Exhaust all eight rights combinations on exact source-scoped inert metadata, reject projection of otherwise key-accessible field unless explicitly granted, prior selected fixture rights regression and ordinary live actions unchanged.

### Rev251 — separate restore purpose rights metadata

**REQ-6E32EA729FDAB3A6666B-R251-01.** Separate inert RestoreSourceRight/Set (Read, Export, RelocateOut) and RestoreTargetRight/Set (Create, Write, Import, RelocateIn) default empty, distinct from ordinary DurableAction, history point and comparison rights. Inspect requires source Read only with no target writer policy; import requires independent source Read+Export and target Create+Import+Write; same-store relocation requires source Read+RelocateOut and target Create+RelocateIn+Write. Neither mode inherits another's rights or a historical credential. Source permission cannot provide destination authority. These are reviewed metadata only, no runtime action/wire IDs or default selection.

**TEST-6E32EA729FDAB3A6666B-R251-01 (NotRun documentary obligation).** Exhaust all 8 source and 16 target combinations in each writer mode, independently reject missing mode-specific rights even when all ordinary actions would be available; inspect eight source combinations, no target permission. Separate actual owner and physical qualification required.

## Rev258 private target purpose separation

`PrivateSettlementRights` represents independently supplied settlement and successor-review rights, both required to authorize private handoff. MUST NOT inherit ordinary DurableAction, restore target create/write/import, source/archive or historical privileges. Missing either right refuses. The successor-review right is not actual successor admission, and grants no publication or ordinary action. Exercise all four combinations; no cross-purpose conversion.

## Rev259 separate successor execution rights

Private successor-admission and future-dispatch purposes are independently provisioned; neither converts from original settlement/ordinary/source/restore/history rights, nor from one another. Actual S5 admission right alone cannot authorize dispatch; future-dispatch review does not grant any effect or writer. Test all four combinations and one-way revoke.

## Rev261 private recovery and retirement purposes

Selected independently supplied recovery and retirement rights remain distinct from original dispatch, source/archive, settlement and ordinary rights. Retirement requires both current recovery and retirement rights; retirement alone cannot grant recovery. The prior dispatch authorization is not converted or reissued. Only the exact current policy bound to the actual selected Core permit is authority.

## Rev262 complete and remaining plan classification

Complete review and remaining-operation review are distinct current purposes, never conversions from dispatch, recovery, retirement, ordinary or source policy. Each right only authorizes the independently and exactly scoped classification, never actual future admission, submission, disclosure, publication or a receipt.

## Rev263 next-owner qualification purpose

The new private selected qualification right independently authorizes only the exact reviewed first remaining stage's fresh current nonserving owner. Earlier plan review, retirement, execution/dispatch and ordinary rights cannot convert to this right, and it is not an actual effect or future dispatch right.

## Rev264 independent second private dispatch right

The selected right is independently provisioned for actual current dispatch of the exact next roster operation, not derived from qualification, review, first dispatch or ordinary rights. A current denied or revoked right must not generate dispatch authorization. No conversion, writer or receipt authority.
