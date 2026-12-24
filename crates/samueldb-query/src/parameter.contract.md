---
document_id: "SDB-DOC-F25DCB46D9EB6FEBBF98"
title: "Rust contract: crates/samueldb-query/src/parameter.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 15
package_revision: 221
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-query/src/parameter.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/parameter.contract.md"
implementation_path: "crates/samueldb-query/src/parameter.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F25DCB46D9EB6FEBBF98-813FFB0E44","REQ-F25DCB46D9EB6FEBBF98-6D2BA34116","REQ-F25DCB46D9EB6FEBBF98-R153-01","REQ-F25DCB46D9EB6FEBBF98-R153-02","REQ-F25DCB46D9EB6FEBBF98-R164-01","REQ-F25DCB46D9EB6FEBBF98-R165-01","REQ-F25DCB46D9EB6FEBBF98-R168-01","REQ-F25DCB46D9EB6FEBBF98-R169-01","REQ-F25DCB46D9EB6FEBBF98-R170-01","REQ-F25DCB46D9EB6FEBBF98-R171-01","REQ-F25DCB46D9EB6FEBBF98-R192-01","REQ-F25DCB46D9EB6FEBBF98-R194-01","REQ-F25DCB46D9EB6FEBBF98-R215-01","REQ-F25DCB46D9EB6FEBBF98-R216-01","REQ-F25DCB46D9EB6FEBBF98-R219-01","REQ-F25DCB46D9EB6FEBBF98-R221-01"]
test_ids: ["TEST-F25DCB46D9EB6FEBBF98-A2E94225D0","TEST-F25DCB46D9EB6FEBBF98-53324E2052","TEST-F25DCB46D9EB6FEBBF98-F6E841C861","TEST-F25DCB46D9EB6FEBBF98-R153-01","TEST-F25DCB46D9EB6FEBBF98-R153-02","TEST-F25DCB46D9EB6FEBBF98-R164-01","TEST-F25DCB46D9EB6FEBBF98-R165-01","TEST-F25DCB46D9EB6FEBBF98-R168-01","TEST-F25DCB46D9EB6FEBBF98-R169-01","TEST-F25DCB46D9EB6FEBBF98-R170-01","TEST-F25DCB46D9EB6FEBBF98-R171-01","TEST-F25DCB46D9EB6FEBBF98-R192-01","TEST-F25DCB46D9EB6FEBBF98-R194-01","TEST-F25DCB46D9EB6FEBBF98-R215-01","TEST-F25DCB46D9EB6FEBBF98-R216-01","TEST-F25DCB46D9EB6FEBBF98-R219-01","TEST-F25DCB46D9EB6FEBBF98-R221-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "87beec249eef36f59f37aab3b846fefacd028fbf5e9a15fd8fa1d043af136ebc"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a9787fa3f4cce0c2a2a4d8bedbf91873b27956aa63dc63c21795105fc6a05405"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F25DCB46D9EB6FEBBF98-813FFB0E44","REQ-F25DCB46D9EB6FEBBF98-6D2BA34116"],"dependency":["TEST-F25DCB46D9EB6FEBBF98-F6E841C861"],"verification":["TEST-F25DCB46D9EB6FEBBF98-F6E841C861"]}}
paired_requirement_tests: [{"requirement":"REQ-F25DCB46D9EB6FEBBF98-R153-01","test":"TEST-F25DCB46D9EB6FEBBF98-R153-01","status":"NotRun"},{"requirement":"REQ-F25DCB46D9EB6FEBBF98-R153-02","test":"TEST-F25DCB46D9EB6FEBBF98-R153-02","status":"NotRun"},{"requirement":"REQ-F25DCB46D9EB6FEBBF98-R164-01","test":"TEST-F25DCB46D9EB6FEBBF98-R164-01","status":"NotRun"},{"requirement":"REQ-F25DCB46D9EB6FEBBF98-R165-01","test":"TEST-F25DCB46D9EB6FEBBF98-R165-01","status":"NotRun"},{"requirement":"REQ-F25DCB46D9EB6FEBBF98-R168-01","test":"TEST-F25DCB46D9EB6FEBBF98-R168-01","status":"NotRun"},{"requirement":"REQ-F25DCB46D9EB6FEBBF98-R169-01","test":"TEST-F25DCB46D9EB6FEBBF98-R169-01","status":"NotRun"},{"requirement":"REQ-F25DCB46D9EB6FEBBF98-R170-01","test":"TEST-F25DCB46D9EB6FEBBF98-R170-01","status":"NotRun"},{"requirement":"REQ-F25DCB46D9EB6FEBBF98-R171-01","test":"TEST-F25DCB46D9EB6FEBBF98-R171-01","status":"NotRun"},{"requirement":"REQ-F25DCB46D9EB6FEBBF98-R192-01","test":"TEST-F25DCB46D9EB6FEBBF98-R192-01","status":"NotRun"},{"requirement":"REQ-F25DCB46D9EB6FEBBF98-R194-01","test":"TEST-F25DCB46D9EB6FEBBF98-R194-01","status":"NotRun"},{"requirement":"REQ-F25DCB46D9EB6FEBBF98-R215-01","test":"TEST-F25DCB46D9EB6FEBBF98-R215-01","status":"Pass"},{"requirement":"REQ-F25DCB46D9EB6FEBBF98-R216-01","test":"TEST-F25DCB46D9EB6FEBBF98-R216-01","status":"Pass"},{"requirement":"REQ-F25DCB46D9EB6FEBBF98-R219-01","test":"TEST-F25DCB46D9EB6FEBBF98-R219-01","status":"Pass"},{"requirement":"REQ-F25DCB46D9EB6FEBBF98-R221-01","test":"TEST-F25DCB46D9EB6FEBBF98-R221-01","status":"NotRun"}]
approved_design_scopes: ["Q0-ORDER1: D4 scoped; runtime NotRun"]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r215_evidence: {"scope":"independent private Q0 structural source fixture; no active Query package","status":"Pass","live_Q0_runtime":"NotRun","broader_maturity":"unchanged"}
r216_evidence: {"scope":"explicit local q0-reference selected source","status":"Pass","broader_maturity":"unchanged"}
---

# Rust contract: crates/samueldb-query/src/parameter.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/parameter.rs` · **Owner:** [query authority](../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../docs/implementation/features/F17.md), [F59](../../../docs/implementation/features/F59.md), [F62](../../../docs/implementation/features/F62.md), [F66](../../../docs/implementation/features/F66.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Parsed parameter slots, supplied exact typed values and bound schema → immutable resolved parameter bindings.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check identity, cardinality, qualifier and casts against the declared numeric context before planning or diagnostics.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Report missing or incompatible parameter safely and do not infer lossy casts from text, host floats or observed values.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A parameter of exact integer 9007199254740993 binds unchanged while an unqualified float cast reports typed refusal.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Frozen prepared invocations across catalog changes (R072)

An explicitly separate Bind yields an immutable invocation packet scoped to unique prepared generation, exact semantic manifest, ordered typed descriptors, session/tenant and packet identity. Preserve absent versus NULL and presentation metadata when declared. Each Bind gets a distinct ticket; no latest-session-parameter slot or current defaults. Binding consumes no data snapshot and grants no mutation authority.

## Query semantics and completion (R080)

Treat typed NULL and omitted binding as distinct. Frozen invocation cannot read later mutable session bindings. Two concurrent exact integers 9007199254740993 and 9007199254740994 are distinct and bound only to their own tickets.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input TypedParameterSlots and OrderedTypedArgs; output immutable parameter bundle for the bound single SQL0 read, not a prepared API. First check slot shape/count and usage type, then qualify exact value or typed Null; do not borrow future session defaults. Drop temporary normalized args on refusal. Fixture: Integer 9007199254740993 unchanged; bare incompatible untyped Null or gapped slots fail.

## Paired interface R090 · C07

[Integration rule C07](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c07) · [Counterpart](../../../crates/samueldb-schema/src/field.contract.md).

C07 consumer of schema/field binding evidence. In SQL0 bind exact supplied slot types against all roles and preserve typed NULL separately from omission; no borrowing row defaults for missing query parameters. Fixture: one compatible Integer used twice succeeds; missing slot or attempts to reuse a slot across incompatible Integer/Decimal contexts refuse before provider I/O.

## Implementation acceptance R096-QUERY-12

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C12 exact argument roles. Qualified SQL0 supplied typed args list [9007199254740993] may bind to repeated $1 uses with identical exact integer context. Control keep args length and use $2 with no $1 or use $1 where qualified contexts conflict; reject prior to scan. Record argument descriptor/slot shape, not projected raw secrets; release private binder storage and retain external transaction.

## End-to-end schedule R101-Q03-1

[Implementation schedule Q03](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q03) · [Step 2](../../../crates/samueldb-query/src/expression.contract.md#end-to-end-schedule-r101-q03-2) · [Step 3](../../../crates/samueldb-query/src/execution/filter.contract.md#end-to-end-schedule-r101-q03-3). Documentary acceptance only; not executed.

Q03 role 1. Qualified SQL0 uses exact positional args for predicate flag AND id=$1; approved typed Integer $1=9007199254740993 binds unchanged, with separately verified flag/ID field-use. Control mark an otherwise present slot untyped or bind same parameter in incompatible exact domain, refuse before scanning despite potential FALSE flag. Record ordered typed argument manifest and release binder scratch on refusal.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For authorized SQL0 collect canonical exact typed Arg(1) identity, role/type checks and scan-call counter. Compare independently parsed Integer 9007199254740993 to actual exact bound value at every $1 occurrence. Control untyped Null, missing ordinal and conflicting type-use must refuse before any provider call; defaulting or rounded conversion fails signoff despite equal rendering.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Use owned exact type and numeric context interfaces after query's established read/effect admission. Return immutable ordered slot evidence to binder without invoking transaction, storage or frontend defaults; frame strings or host float are not inputs for inferred exact typed values. An omitted slot remains missing, a qualified Null remains explicit, and unsupported exact conversion fails before opening data rather than selecting a rounded fallback.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Explicit compatible typed Null can bind to a qualified nullable parameter role, while omitted/gapped or wrong type role fails before provider seek, even when planned cap is zero. Binder releases temporary argument bundle and leaves caller snapshot/pins untouched. Retry only with complete compatible typed args under same valid plan or explicit rebind; do not use display numbers, latest session parameter or implicit default to repair absence.

## Master clause reconciliation R117 M09-066

[Pinned master clause M09-066](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L449-L449) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m09-066). Reviewed-partial; design only, runtime NotRun.

The prepared slot descriptor must reuse the canonical shared type/context identity instead of frontend-local tags; typed Null inherits the declared role, never a separate frontend type. Freeze each prepared Bind ticket's referenced position, expected typing role, declared typed Null and representation requirement separately from invocation fingerprint and data snapshot. If two references to same position require incompatible roles, refuse before normalizing any supplied value into either role rather than preserving a usable subset. Authority to rebind names after material semantic change does not come from a previously accepted packet.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later query/frontend typed bind—SQL0 or other individually admitted frontend—not first G1-V explicit typed API value admission. Require exact 9007199254740993 witness with no conversion, matched contiguous role/slot and typed Null/omission refusal before any provider access. While gated no prepared/placeholder capability; first typed caller inputs remain exact under their own validation, not query bind fallback.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use existing exact types/numeric/binder context and scoped call capabilities to build immutable typed argument evidence after syntactic parsing. Query parameter layer owns neither frontend ambient values nor data cut, and must not import vendor parser or connect to storage to repair absent type/slot. Typed null remains distinct, mismatched/missing roles refuse before execution, no implicit cast or late session-value fallthrough.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Later SQL0 evidence uses repeated positional slot 1 carrying exact Integer 9007199254740993. Compare canonical typed argument identity and both bound use contexts to independent arbitrary-precision fixture. Provide wrong domain/reference gap as controls, requiring no provider seek or effect. Capture approved private parameter shape and role, no literal exposure to public diagnostics; this is not baseline typed API or prepared-handle release.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-011

**Sql0 parameter integer sign width.**

- **Input and exact expected result:** Independently qualified SQL0 over typed source binds $1=9007199254740993 in Integer comparison to row key 9007199254740992 as false for equals and true for greater-than. The exact operand difference 1 witnesses no host-double coercion. Repeated $1 consumes same frozen value
- **Scope, failure and reviewer evidence:** Untyped Null, Decimal supplied to Integer-only same-domain operand, or missing contiguous slot refuses before scan, no automatic cast. Record typed parameter role/digest, exact predicate outcome and zero provider calls on refusal.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L63: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L83: Release qualification relevance R126 | Review section |
| Observability | L59: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F25DCB46D9EB6FEBBF98-813FFB0E44 | 12 | requirement_group |
| REQ-F25DCB46D9EB6FEBBF98-6D2BA34116 | 17 | requirement_group |
| TEST-F25DCB46D9EB6FEBBF98-A2E94225D0 | 22 | evidence_group |
| TEST-F25DCB46D9EB6FEBBF98-53324E2052 | 59 | evidence_group |
| TEST-F25DCB46D9EB6FEBBF98-F6E841C861 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R085; L40: Input TypedParameterSlots and OrderedTypedArgs; output immutable parameter bundle for the bound single SQL0 read, not a prepared API. First check slot shape/count and usage type, then qualify exact value or typed Null; do not borrow future session defaults. Drop temporary normalized args on refusal. Fixture: Integer 9007199254740993 unchanged; bare incompatible untyped Null or gapped slots fail. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check identity, cardinality, qualifier and casts against the declared numeric context before planning or diagnostics.; existing IDs REQ-F25DCB46D9EB6FEBBF98-813FFB0E44, REQ-F25DCB46D9EB6FEBBF98-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R130; L94: Use existing exact types/numeric/binder context and scoped call capabilities to build immutable typed argument evidence after syntactic parsing. Query parameter layer owns neither frontend ambient values nor data cut, and must not import vendor parser or connect to storage to repair absent type/slot. Typed null remains distinct, mismatched/missing roles refuse before execution, no implicit cast or late session-value fallthrough.; existing IDs TEST-F25DCB46D9EB6FEBBF98-F6E841C861 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R113; L76: Explicit compatible typed Null can bind to a qualified nullable parameter role, while omitted/gapped or wrong type role fails before provider seek, even when planned cap is zero. Binder releases temporary argument bundle and leaves caller snapshot/pins untouched. Retry only with complete compatible typed args under same valid plan or explicit rebind; do not use display numbers, latest session parameter or implicit default to repair absence. | Review applicability and completeness |
| Acceptance evidence | L96–101, Implementation evidence packet R131; L100: Later SQL0 evidence uses repeated positional slot 1 carrying exact Integer 9007199254740993. Compare canonical typed argument identity and both bound use contexts to independent arbitrary-precision fixture. Provide wrong domain/reference gap as controls, requiring no provider seek or effect. Capture approved private parameter shape and role, no literal exposure to public diagnostics; this is not baseline typed API or prepared-handle release.; existing IDs TEST-F25DCB46D9EB6FEBBF98-F6E841C861 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F25DCB46D9EB6FEBBF98-813FFB0E44, REQ-F25DCB46D9EB6FEBBF98-6D2BA34116 and existing verification identifiers TEST-F25DCB46D9EB6FEBBF98-F6E841C861 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Parsed immutable slot declarations plus supplied exact values and schema → checked bindings.

Controlling and related design paths: [query.md](../../../docs/implementation/crates/query.md) · [validation.contract.md](language/sql/validation.contract.md) · [expression.contract.md](expression.contract.md).

### Normative behaviour and paired acceptance

**REQ-F25DCB46D9EB6FEBBF98-R153-01.** MUST verify slot cardinality and identity before planning without treating equal values as interchangeable slots

**TEST-F25DCB46D9EB6FEBBF98-R153-01 (NotRun; verifies REQ-F25DCB46D9EB6FEBBF98-R153-01).** NotRun: Provide two declared positions but only first value; verify missing second refuses even if expected values equal.

**REQ-F25DCB46D9EB6FEBBF98-R153-02.** MUST refuse implicit lossy host conversion and preserve exact numeric context

**TEST-F25DCB46D9EB6FEBBF98-R153-02 (NotRun; verifies REQ-F25DCB46D9EB6FEBBF98-R153-02).** NotRun: Supply host float for exact Rational slot absent qualified conversion; verify Inexact/InvalidInput rather than rounded bound value.

### Applicability and remaining decisions

Bind exact parameters, not source interpolation or independent numeric type authority.

**Open before D4:** Actual typed argument and redacted diagnostic integration remains unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Applies only to the selected first G1-V Rust typed one-relation read candidate; no other language/optimizer, format, graph or execution-path semantics are activated.

Controlling design references: [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [357-r053-query-depth-contract.md](../../../docs/implementation/357-r053-query-depth-contract.md).

**REQ-F25DCB46D9EB6FEBBF98-R164-01.** Binding MUST freeze supplied values by declared slot ID, type, cardinality and exact numeric context before planning; omitted, invalid and typed Null remain distinct. The runtime MUST NOT substitute a different slot or narrow through a host float.

**TEST-F25DCB46D9EB6FEBBF98-R164-01 (NotRun; verifies REQ-F25DCB46D9EB6FEBBF98-R164-01).** NotRun: Give two slots with the same decimal display value but different expected type; swap their stable IDs, then omit one. Both invalid forms fail before a source read; exact correctly bound slots remain stable.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 165 — Parallel owner-contract reconciliation

Slot binding is a single in-process request, not prepared-plan re-execution. Borrow only frozen typed parameters; retain mandatory exact declared types including typed Null and reject extra/missing/noncontiguous slots before scan and before any transfer of ownership.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [expression.contract.md](expression.contract.md) · [validation.contract.md](validation.contract.md).

**REQ-F25DCB46D9EB6FEBBF98-R165-01.** Q0 binding MUST use contiguous 1-based slots with exact role/types and a frozen parameter association for the original admitted plan; no implicit mismatch conversion or fill.

**TEST-F25DCB46D9EB6FEBBF98-R165-01 (NotRun; verifies REQ-F25DCB46D9EB6FEBBF98-R165-01).** NotRun: Request expects slots 1/2 BigInteger. Submit slots 1/3 or slot2 typed BigDecimal with same mathematical value. Refuse with no scan; typed BigInteger Null qualifies only for an allowed nullable operand.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed local SQL0-to-G1-V-Q0 intersection only. Full historical SQL0 design and native typed Q0 entry remain unmodified. No new dependencies, provider, public metadata surface or parsed authority granted.

Controlling design references: [98-sql0-binding-and-exact-predicates.md](../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [logical_plan.contract.md](logical_plan.contract.md).

**REQ-F25DCB46D9EB6FEBBF98-R168-01.** MUST freeze exact contiguous 1-based slot bindings once after authorised descriptor typing and before scan. Repeated slot uniformly retains its supplied role, exact type, typed Null and unit-free SQL0 scalar semantics. Reject holes, excess inputs, untyped NULL without context and incompatible repeated use instead of conversion.

**TEST-F25DCB46D9EB6FEBBF98-R168-01 (NotRun; verifies REQ-F25DCB46D9EB6FEBBF98-R168-01).** NotRun: With Integer id and Decimal price, id=$1 OR price=$1 rejects one supplied Integer regardless of short circuit. Supply exact typed Decimal Null to price=$1: predicate yields UNKNOWN on each row; missing or untyped slot refuses before any row traversal.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Candidate SDL-0 edition 0.1 → local G1-V-Q0 only. Existing native Q0, SQL0 bridge, wider SDL design and dependency graph unchanged. No runtime admission or result qualification claimed.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [logical_plan.contract.md](logical_plan.contract.md).

**REQ-F25DCB46D9EB6FEBBF98-R169-01.** MUST map SDL exact case-sensitive named parameter roles to Q0 contiguous 1-based slots in first lexical occurrence order, freeze one declared exact value per name, and reject duplicate, extra, missing, incompatible use or untyped NULL without contextual comparator. No changing SQL0 numbered or native argument behavior.

**TEST-F25DCB46D9EB6FEBBF98-R169-01 (NotRun; verifies REQ-F25DCB46D9EB6FEBBF98-R169-01).** NotRun: Predicate references $A twice and $a once, receiving [A,a] regardless of caller supplied table ordering. Substitute a duplicate A or use one A for Integer id and Decimal price; refuse before scan. Exact typed Decimal Null yields UNKNOWN, not missing slot or coercion.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Proposed SQLJ1-local G1-V narrow reference-only candidate. Preserves broader legacy SQL-J1 and all prior SQL0/SDL0/Q0 cells. No graph expansion, activation or runtime claim.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [validation.contract.md](validation.contract.md).

**REQ-F25DCB46D9EB6FEBBF98-R170-01.** MUST freeze original SQL positional parameter declarations once for both roles under one contiguous slot map; under separately admitted predicate forms neither typed Null nor mismatch may be substituted or input roles rebound.

**TEST-F25DCB46D9EB6FEBBF98-R170-01 (NotRun; verifies REQ-F25DCB46D9EB6FEBBF98-R170-01).** NotRun: Repeated $1 in admitted right-side predicate and left comparison expects incompatible types: refuse before any scan. An admitted typed Null stays explicit Unknown in comparison rather than missing parameter or synthetic unmatched proof.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Proposed G1-V-AGG0 / agg0-global first exact typed local global serial reducer; separate opt-in only. No production activation, format/graph change, broad language function recognition or runtime qualification.

Controlling design references: [aggregation.contract.md](execution/aggregation.contract.md) · [validation.contract.md](validation.contract.md).

**REQ-F25DCB46D9EB6FEBBF98-R171-01.** MUST refuse parameter bindings, optional filter and dynamic reducer/type contexts in this no-predicate candidate. Typed Null to be reduced comes only from the admitted stored field, not substituted from host inputs. No historical parameter rules change.

**TEST-F25DCB46D9EB6FEBBF98-R171-01 (NotRun; verifies REQ-F25DCB46D9EB6FEBBF98-R171-01).** NotRun: Supply an unused typed Integer Null argument to valid COUNT(field) and separately attach a typed filter. Both requests refuse before scan; explicit Null already present in an otherwise admitted row is handled by the reducer, not by argument binding.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

The approved Q0-ORDER1 cell reuses this existing selected source role under the original Q0 typed local boundary plus its specific Rev186–191 obligations where applicable. No change to the earlier qualified profiles, role dependencies or ownership. Review applies to this narrow ordered cell only; actual source/graph and runtime evidence NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [sort.contract.md](execution/sort.contract.md).

**REQ-F25DCB46D9EB6FEBBF98-R192-01.** The selected source role MUST preserve its approved Q0-ORDER1 scope without changing independent baseline behavior.

**TEST-F25DCB46D9EB6FEBBF98-R192-01 (NotRun; verifies REQ-F25DCB46D9EB6FEBBF98-R192-01).** O-56: review selected source role against Doc361 and manifest; wider behavior or a hidden unapproved path fails scoped qualification, even when expected ordered rows agree.


## Revision 194 — Scoped design closure

Exactly one case-sensitive slot for parameter, none for literal; preserve dupes until rejection. Match exact declared Integer/Text/Bytes; exact numeric owner normalizes INT, no bytes/text alias.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [validation.contract.md](validation.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-F25DCB46D9EB6FEBBF98-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-F25DCB46D9EB6FEBBF98-R194-01 (NotRun; verifies REQ-F25DCB46D9EB6FEBBF98-R194-01).** $K supplied $k, duplicate/extra/missing binding or Text for Integer refuses before dispatch.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## R215 — Independent private Q0 source candidate

**REQ-F25DCB46D9EB6FEBBF98-R215-01.** Bind the immutable exact parameter-domain vector in contiguous one-based slots; reject missing/extra/duplicate/mismatched slots or foreign charged backing. Use only explicit nullable Null; require every slot to be referenced in the checked expression.

**TEST-F25DCB46D9EB6FEBBF98-R215-01 (Pass; verifies REQ-F25DCB46D9EB6FEBBF98-R215-01).** Observed in the independent Rust test harness against the exact Rev214 owner libraries: expression::ast_tests::malformed_tree_extra_parameter_and_null_domain_refused. Wrong slot, illegal null, unused slot and malformed expression refuse. Independent complete_pre_authorization_inventory_and_exact_parameter_ownership verifies missing, extra, duplicate, mismatched declared domain and genuinely foreign charged text refusal.

This is evidence for the stated local structural/evaluation helper only, not a live Q0 read, policy or attempt admission, complete result publication, runtime qualification, provider readiness, or a new build/profile selection. Existing document-level NotRun, historical requirements and outstanding gates remain unchanged. The private candidate source and its associated contract are colocated; the separate scratch test harness is not part of the repository source graph.


## R216 — Owner-approved immutable local Q0 static binding

**REQ-F25DCB46D9EB6FEBBF98-R216-01.** Expose inert Q0Domain and Q0Argument; check exact one-based typed slot declarations, nullability, original ledger and complete referenced slot coverage. No coercive fallback or public executable parameter.

**TEST-F25DCB46D9EB6FEBBF98-R216-01 (Pass; verifies REQ-F25DCB46D9EB6FEBBF98-R216-01).** expression::ast_tests::malformed_tree_extra_parameter_and_null_domain_refused passed. Other live request authority remains owner-controlled.

The exact static evaluator design was owner approved; document-level historical statuses and unsupported optional profiles remain unchanged. No release, hosted CI or global runtime qualification follows merely from selected local build.


## Revision 219 — owner-approved untrusted neutral SDL0 ingress

**REQ-F25DCB46D9EB6FEBBF98-R219-01.** NamedArgument MUST be a host-owned immutable case-sensitive ASCII name (without dollar), declared Domain and borrowed exact Value; only selected SDL path exposes it. Query maps lexical first occurrence to contiguous one-based Q0 slots, preserves repeated name association, rejects missing/extra/duplicate/case mismatched binding and relies on existing FrozenParameters for grant ownership and domain validation after complete owner role authorization.

**TEST-F25DCB46D9EB6FEBBF98-R219-01 (Pass; verifies REQ-F25DCB46D9EB6FEBBF98-R219-01, selected local scope only).** sdl_named_materialization_first_source_occurrence_and_exact_case passed: z,x,z occurrences map to 1,2,1 with x,z supplied order, original exact value borrow retained, Z refused. Actual host verified mismatched parameter type, missing, duplicate and extra binding refusal, and exact result.

No broader design maturity, hosted CI, durable/remote execution or source publication follows from this scoped evidence.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-F25DCB46D9EB6FEBBF98-R221-01.** Reuse original exact named argument shape in K1 under explicit separate feature: name without dollar, owner-held exact declared type and borrowed value. K1 validates one exact case-sensitive matched argument or none, nonnull Integer/Text/Bytes, same ledger, no additional argument or coercion.

**TEST-F25DCB46D9EB6FEBBF98-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.
