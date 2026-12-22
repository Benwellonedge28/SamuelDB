---
document_id: "SDB-DOC-6E32EA729FDAB3A6666B"
title: "Rust contract: crates/samueldb-security/src/permission.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 172
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-security/src/permission.rs"
contract_level: 4
design_path: "crates/samueldb-security/src/permission.contract.md"
implementation_path: "crates/samueldb-security/src/permission.rs"
parent_contract: "docs/implementation/crates/security.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6E32EA729FDAB3A6666B-813FFB0E44","REQ-6E32EA729FDAB3A6666B-6D2BA34116","REQ-6E32EA729FDAB3A6666B-R153-01","REQ-6E32EA729FDAB3A6666B-R153-02","REQ-6E32EA729FDAB3A6666B-R158-01","REQ-6E32EA729FDAB3A6666B-R161-01","REQ-6E32EA729FDAB3A6666B-R170-01","REQ-6E32EA729FDAB3A6666B-R171-01","REQ-6E32EA729FDAB3A6666B-R172-01"]
test_ids: ["TEST-6E32EA729FDAB3A6666B-A2E94225D0","TEST-6E32EA729FDAB3A6666B-55116AEEF9","TEST-6E32EA729FDAB3A6666B-66BC268FF8","TEST-6E32EA729FDAB3A6666B-R153-01","TEST-6E32EA729FDAB3A6666B-R153-02","TEST-6E32EA729FDAB3A6666B-R158-01","TEST-6E32EA729FDAB3A6666B-R161-01","TEST-6E32EA729FDAB3A6666B-R170-01","TEST-6E32EA729FDAB3A6666B-R171-01","TEST-6E32EA729FDAB3A6666B-R172-01"]
referenced_requirement_ids: ["F21","F22","F23","F70"]
prior_document_sha256: "8191e492cbd13c11a759dd650e7db8b621ace536487ea1e84045a95d2c9cabec"
source_revision: "Rev145"
coverage_status: "R172 GROUP0 typed Integer grouped design; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ae3fcb8e6001e6ef95c3ad6a510a1bb8548bca0e9e9abbeaf2d6892fee3a7110"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-6E32EA729FDAB3A6666B-813FFB0E44","REQ-6E32EA729FDAB3A6666B-6D2BA34116"],"dependency":["TEST-6E32EA729FDAB3A6666B-66BC268FF8"],"verification":["TEST-6E32EA729FDAB3A6666B-66BC268FF8"]}}
paired_requirement_tests: [{"requirement":"REQ-6E32EA729FDAB3A6666B-R153-01","test":"TEST-6E32EA729FDAB3A6666B-R153-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R153-02","test":"TEST-6E32EA729FDAB3A6666B-R153-02","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R158-01","test":"TEST-6E32EA729FDAB3A6666B-R158-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R161-01","test":"TEST-6E32EA729FDAB3A6666B-R161-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R170-01","test":"TEST-6E32EA729FDAB3A6666B-R170-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R171-01","test":"TEST-6E32EA729FDAB3A6666B-R171-01","status":"NotRun"},{"requirement":"REQ-6E32EA729FDAB3A6666B-R172-01","test":"TEST-6E32EA729FDAB3A6666B-R172-01","status":"NotRun"}]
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
