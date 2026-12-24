---
document_id: "SDB-DOC-6B13432A67F6987CB97B"
title: "Rust contract: crates/samueldb-query/src/validation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 16
package_revision: 221
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-query/src/validation.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/validation.contract.md"
implementation_path: "crates/samueldb-query/src/validation.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6B13432A67F6987CB97B-F7DBDA700C","REQ-6B13432A67F6987CB97B-DBDCF8E3CB","REQ-6B13432A67F6987CB97B-R153-01","REQ-6B13432A67F6987CB97B-R153-02","REQ-6B13432A67F6987CB97B-R164-01","REQ-6B13432A67F6987CB97B-R168-01","REQ-6B13432A67F6987CB97B-R169-01","REQ-6B13432A67F6987CB97B-R170-01","REQ-6B13432A67F6987CB97B-R171-01","REQ-6B13432A67F6987CB97B-R172-01","REQ-6B13432A67F6987CB97B-R187-01","REQ-6B13432A67F6987CB97B-R192-01","REQ-6B13432A67F6987CB97B-R194-01","REQ-6B13432A67F6987CB97B-R215-01","REQ-6B13432A67F6987CB97B-R216-01","REQ-6B13432A67F6987CB97B-R219-01","REQ-6B13432A67F6987CB97B-R221-JOIN-01","REQ-6B13432A67F6987CB97B-R221-01"]
test_ids: ["TEST-6B13432A67F6987CB97B-14F7D18269","TEST-6B13432A67F6987CB97B-25FC8B2EAD","TEST-6B13432A67F6987CB97B-7D0995E982","TEST-6B13432A67F6987CB97B-R153-01","TEST-6B13432A67F6987CB97B-R153-02","TEST-6B13432A67F6987CB97B-R164-01","TEST-6B13432A67F6987CB97B-R168-01","TEST-6B13432A67F6987CB97B-R169-01","TEST-6B13432A67F6987CB97B-R170-01","TEST-6B13432A67F6987CB97B-R171-01","TEST-6B13432A67F6987CB97B-R172-01","TEST-6B13432A67F6987CB97B-R187-01","TEST-6B13432A67F6987CB97B-R192-01","TEST-6B13432A67F6987CB97B-R194-01","TEST-6B13432A67F6987CB97B-R215-01","TEST-6B13432A67F6987CB97B-R216-01","TEST-6B13432A67F6987CB97B-R219-01","TEST-6B13432A67F6987CB97B-R221-JOIN-01","TEST-6B13432A67F6987CB97B-R221-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "fe7977c40f8d40b11a6535e283ac632a5d9ab39209d027b472d199a20955102b"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a18c9a332d78f3936b09ec2f40dbee64b8fe25dade20093fa299402faceefba3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-6B13432A67F6987CB97B-F7DBDA700C","REQ-6B13432A67F6987CB97B-DBDCF8E3CB"],"dependency":["TEST-6B13432A67F6987CB97B-7D0995E982"],"verification":["TEST-6B13432A67F6987CB97B-7D0995E982"]}}
paired_requirement_tests: [{"requirement":"REQ-6B13432A67F6987CB97B-R153-01","test":"TEST-6B13432A67F6987CB97B-R153-01","status":"NotRun"},{"requirement":"REQ-6B13432A67F6987CB97B-R153-02","test":"TEST-6B13432A67F6987CB97B-R153-02","status":"NotRun"},{"requirement":"REQ-6B13432A67F6987CB97B-R164-01","test":"TEST-6B13432A67F6987CB97B-R164-01","status":"NotRun"},{"requirement":"REQ-6B13432A67F6987CB97B-R168-01","test":"TEST-6B13432A67F6987CB97B-R168-01","status":"NotRun"},{"requirement":"REQ-6B13432A67F6987CB97B-R169-01","test":"TEST-6B13432A67F6987CB97B-R169-01","status":"NotRun"},{"requirement":"REQ-6B13432A67F6987CB97B-R170-01","test":"TEST-6B13432A67F6987CB97B-R170-01","status":"NotRun"},{"requirement":"REQ-6B13432A67F6987CB97B-R171-01","test":"TEST-6B13432A67F6987CB97B-R171-01","status":"NotRun"},{"requirement":"REQ-6B13432A67F6987CB97B-R172-01","test":"TEST-6B13432A67F6987CB97B-R172-01","status":"NotRun"},{"requirement":"REQ-6B13432A67F6987CB97B-R187-01","test":"TEST-6B13432A67F6987CB97B-R187-01","status":"NotRun"},{"requirement":"REQ-6B13432A67F6987CB97B-R192-01","test":"TEST-6B13432A67F6987CB97B-R192-01","status":"NotRun"},{"requirement":"REQ-6B13432A67F6987CB97B-R194-01","test":"TEST-6B13432A67F6987CB97B-R194-01","status":"NotRun"},{"requirement":"REQ-6B13432A67F6987CB97B-R215-01","test":"TEST-6B13432A67F6987CB97B-R215-01","status":"Pass"},{"requirement":"REQ-6B13432A67F6987CB97B-R216-01","test":"TEST-6B13432A67F6987CB97B-R216-01","status":"Pass"},{"requirement":"REQ-6B13432A67F6987CB97B-R219-01","test":"TEST-6B13432A67F6987CB97B-R219-01","status":"Pass"},{"requirement":"REQ-6B13432A67F6987CB97B-R221-JOIN-01","test":"TEST-6B13432A67F6987CB97B-R221-JOIN-01","status":"Pass"},{"requirement":"REQ-6B13432A67F6987CB97B-R221-01","test":"TEST-6B13432A67F6987CB97B-R221-01","status":"NotRun"}]
approved_design_scopes: ["Q0-ORDER1: D4 scoped; runtime NotRun"]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r215_evidence: {"scope":"independent private Q0 structural source fixture; no active Query package","status":"Pass","live_Q0_runtime":"NotRun","broader_maturity":"unchanged"}
r216_evidence: {"scope":"explicit local q0-reference selected source","status":"Pass","broader_maturity":"unchanged"}
---

# Rust contract: crates/samueldb-query/src/validation.rs

**SDL-G1 seam:** SDL-G1 binds immutable graph/kind/property identities and parallel roles under one admitted snapshot; field rights apply to predicates as well as projected properties. [Graph scope contract](../../../docs/implementation/121-sdl-g1-identity-and-policy.md).

**SDL-T1 seam:** Resolve name/type in the selected historical catalogue, then enforce current authorization against stable identities. Source-era grants are not allowed to revive access. [Historical binding](../../../docs/implementation/117-sdl-t1-authorized-snapshot-binding.md).

**Revision 023 SDL seam:** Bind neutral frontend requests using shared types, numeric contexts, canonical comparators, snapshot and current policy; re-derive effect class before execution. [Shared authority](../../../docs/implementation/107-sdl-universal-ir-and-authority.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/validation.rs` · **Owner:** [query authority](../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../docs/implementation/features/F17.md), [F59](../../../docs/implementation/features/F59.md), [F62](../../../docs/implementation/features/F62.md), [F66](../../../docs/implementation/features/F66.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bound plan plus scope, epochs and required capabilities → admission evidence or safe refusal.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify all required predicates, casts, operators and resource profiles at admission and applicable execution boundaries.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Stale schema, denied scope or unsupported plan must fail before local data use, external dispatch or durable effects.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Change collation after plan caching and verify stale admission cannot reach either provider seek or mutation staging.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Frozen prepared invocations across catalog changes (R072)

At Execute select one admitted schema/snapshot and compare full material semantic dependency and effect manifest before opening data. A compatible physical replan reuses exact frozen typed parameters. For effects repeat relevant manifest/fence checks at the authoritative decision; a same-shape CHECK or default function change is not compatible.

## Query semantics and completion (R080)

Validate material dependency closure before provider calls, including required front-end children under LIMIT 0. Opaque carriers may round-trip but cannot compare without an admitted comparator.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input FrontendRequest, pinned catalog and effective authorization; output fully bound validation witness preserving exact semantic generations. Validate all observable operator branches, including LIMIT 0, before provider dispatch; retain snapshot/role identity and refusals. Fixture: denied unprojected order field still fails while allowed cap-zero returns typed empty without scanning.

## Paired interface R089 · Q02

[Integration rule Q02](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q02) · [Counterpart](../../../crates/languages/samueldb-language-api/src/request.contract.md).

Q02 · Consumer of language-api/request. Compare host-selected profile/mode to edition and re-derive effect class and stable bindings independently of the inert surface. Complete policy/type/comparator admission before provider calls even for LIMIT 0. Reject on mismatched required scope or effect, release only binder scratch. Fixture: adding a valid-looking DML tag to a read-only call does not allocate a mutation/replay reservation.

## Implementation acceptance R096-QUERY-11

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C11 stale plan compactor. Approve SQL0 under pinned admitted local read and same typed source layout, note successful bound order role. In otherwise same binding, substitute an incompatible semantic revision for its comparator while preserving displayed field names; refuse before any seek or adapter attempt rather than minting a new snapshot. Capture actual scope, descriptor/comparator generation and zero provider effects on control.

## End-to-end schedule R098-Q01-3

[Implementation schedule Q01](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q01) · [Step 1](../../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#end-to-end-schedule-r098-q01-1) · [Step 2](../../../crates/languages/samueldb-sdl/src/lowering.contract.md#end-to-end-schedule-r098-q01-2). Documentary acceptance only; not executed.

Q01/3 bind. Match Q01 unbound profile and independent authorized pinned read; type and authorize enabled predicate, projected id and implicit ascending primary order before provider access. Control deny the enabled field while keeping projection allowed; no provider seek, read substitute or successful empty. On valid bind emit one sealed read UIR tied to caller pin; failure drops only binder-owned state.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Measure exact bound fields by predicate/projection/order role, typed comparator and immutable snapshot with provider-call counter. Independent SQL0/SDL-0 permission matrix denies enabled predicate or implicit primary ordering even with authorized projection and LIMIT 0. Completing typed empty before full role checks, stale descriptor rebinding or any seek on refusal blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Use the existing catalog view, exact types/comparators and security-provided scoped context before issuing query-owned typed UIR/admission evidence. Parse results or model adapters cannot select the authoritative cut. On denial or semantic revision mismatch drop private binder state before any provider access, with QUERY retaining neither policy modification nor catalog publication authority; refuse unrepresentable semantics instead of using physical layout as type evidence.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Correct parser profile, coherent authorized descriptor and full field-use facts allow typed read bind even where declared LIMIT is 0. Denied order/predicate role, type revision mismatch or mode conflict refuses before provider or replay reservation, releasing validation scratch only. Retry on explicit current authorized bind or reprepare, never downgrade operator, hide denied role behind empty answer or make read handle writable.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Bind all projected, predicate and implicit ordering field roles against the authorized captured descriptor before a zero-row shortcut, establishing exact comparison and parameter commitments. A NULL typed argument cannot resolve an unqualified incompatible comparator by avoiding runtime evaluation. Drop invalid binder state before provider admission and reject stale catalog or policy evidence rather than obtaining a replacement view.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

G1-V requires validated exact typed input and coherent local read/transaction permissions under core/schema owners; generalized query binder here is later for individually qualified frontend modes. Require full pinned semantic/field-use, exact comparison and LIMIT 0 refusal witnesses before advertising it. Until then keep typed baseline checks independent and explicitly refuse unavailable adapter/plan, not use exact Get/Scan success as parser/authorization evidence.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use coherent read input through catalog/transaction and exact type/comparator/security evidence from permitted edges. Query binder owns immutable bound UIR, not the authority to select a new root or derive policy rights from compiler roles. No provider seek before full bind, including read limit zero. Wrong role/descriptor generation refuses rather than consulting unauthorized metadata or rebuilding from current physical layout.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Later SQL0 only: run authorized SELECT label FROM t LIMIT 0 and negative identical output role with denied implicit primary-order use at same qualified local typed cut. Independent permission/limit oracle allows typed empty after full authorization and refuses denied ordering with zero actual seeks in both. Retain dialect/profile manifest separately from G1-V typed coverage; no SQL qualification based only on first-profile lifecycle.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-013

**Sql0 bind no cast shortcut.**

- **Input and exact expected result:** Later SQL0 opted-in bind of Integer key id to typed Integer 9007199254740993 may qualify. Against Decimal 9007199254740993.0, exact mathematical value coincides but no implicit cross-domain SQL0 comparison qualifies. Control LIMIT 0 still requires fully qualified type and order roles
- **Scope, failure and reviewer evidence:** Reject incompatible operand before provider seek even if no result requested; no detached exact conversion authority makes SQL0 CAST syntax available. Record binder type manifest, allowed read pin and actual zero seeks on refusal.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: Inputs, outputs and ownership | Review section |
| Ownership | L13: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R128 | Review section |
| Requirements | L18: Behavior and invariants | Review section |
| Invariants | L18: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R108 | Review section |
| Data model | L3: literal candidate | Review context |
| Interfaces | L13: Inputs, outputs and ownership | Review section |
| Behaviour | L18: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R088 | Review section |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L69: literal candidate | Review context |
| Resource safety | L23: Failure and safety | Review section |
| Security | L23: Failure and safety | Review section |
| Errors | L23: Failure and safety | Review section |
| Recovery | L77: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L89: Release qualification relevance R126 | Review section |
| Observability | L65: Implementation sign-off evidence R106 | Review section |
| Testing | L28: Observable acceptance | Review section |
| Acceptance criteria | L28: Observable acceptance | Review section |
| Traceability | L5: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-6B13432A67F6987CB97B-F7DBDA700C | 18 | requirement_group |
| REQ-6B13432A67F6987CB97B-DBDCF8E3CB | 23 | requirement_group |
| TEST-6B13432A67F6987CB97B-14F7D18269 | 28 | evidence_group |
| TEST-6B13432A67F6987CB97B-25FC8B2EAD | 65 | evidence_group |
| TEST-6B13432A67F6987CB97B-7D0995E982 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R088; L46: Input FrontendRequest, pinned catalog and effective authorization; output fully bound validation witness preserving exact semantic generations. Validate all observable operator branches, including LIMIT 0, before provider dispatch; retain snapshot/role identity and refusals. Fixture: denied unprojected order field still fails while allowed cap-zero returns typed empty without scanning. | Review applicability and completeness |
| Required behaviour | L19–23, Behavior and invariants; L20: Verify all required predicates, casts, operators and resource profiles at admission and applicable execution boundaries.; existing IDs REQ-6B13432A67F6987CB97B-F7DBDA700C, REQ-6B13432A67F6987CB97B-DBDCF8E3CB | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R128; L100: Use coherent read input through catalog/transaction and exact type/comparator/security evidence from permitted edges. Query binder owns immutable bound UIR, not the authority to select a new root or derive policy rights from compiler roles. No provider seek before full bind, including read limit zero. Wrong role/descriptor generation refuses rather than consulting unauthorized metadata or rebuilding from current physical layout.; existing IDs TEST-6B13432A67F6987CB97B-7D0995E982 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R115; L82: Correct parser profile, coherent authorized descriptor and full field-use facts allow typed read bind even where declared LIMIT is 0. Denied order/predicate role, type revision mismatch or mode conflict refuses before provider or replay reservation, releasing validation scratch only. Retry on explicit current authorized bind or reprepare, never downgrade operator, hide denied role behind empty answer or make read handle writable. | Review applicability and completeness |
| Acceptance evidence | L102–107, Implementation evidence packet R131; L106: Later SQL0 only: run authorized SELECT label FROM t LIMIT 0 and negative identical output role with denied implicit primary-order use at same qualified local typed cut. Independent permission/limit oracle allows typed empty after full authorization and refuses denied ordering with zero actual seeks in both. Retain dialect/profile manifest separately from G1-V typed coverage; no SQL qualification based only on first-profile lifecycle.; existing IDs TEST-6B13432A67F6987CB97B-7D0995E982 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-6B13432A67F6987CB97B-F7DBDA700C, REQ-6B13432A67F6987CB97B-DBDCF8E3CB and existing verification identifiers TEST-6B13432A67F6987CB97B-7D0995E982 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bound candidate plan plus scope, pinned epochs and capability evidence → checked admission or safe refusal.

Controlling and related design paths: [query.md](../../../docs/implementation/crates/query.md) · [logical_plan.contract.md](logical_plan.contract.md) · [policy_barrier.contract.md](execution/policy_barrier.contract.md) · [statement.contract.md](statement.contract.md).

### Normative behaviour and paired acceptance

**REQ-6B13432A67F6987CB97B-R153-01.** MUST verify current field-use authorization against stable historic catalog identities before execution

**TEST-6B13432A67F6987CB97B-R153-01 (NotRun; verifies REQ-6B13432A67F6987CB97B-R153-01).** NotRun: Resolve field at historical cut but revoke current predicate permission; refuse before provider despite old permission.

**REQ-6B13432A67F6987CB97B-R153-02.** MUST rederive effect category and profile from bound roles rather than trusting inert frontend tags

**TEST-6B13432A67F6987CB97B-R153-02 (NotRun; verifies REQ-6B13432A67F6987CB97B-R153-02).** NotRun: Mark a write role as read profile in neutral request; validation detects discrepancy and emits no admitted operation.

### Applicability and remaining decisions

Shared query binder/validation owner; current security and catalog/transaction authority are consumed, never replaced.

**Open before D4:** Real typed policy/capability admission and provider zero-call fixture remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Applies only to the selected first G1-V Rust typed one-relation read candidate; no other language/optimizer, format, graph or execution-path semantics are activated.

Controlling design references: [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [357-r053-query-depth-contract.md](../../../docs/implementation/357-r053-query-depth-contract.md).

**REQ-6B13432A67F6987CB97B-R164-01.** Validation MUST bind every field-use, including a guarded never-executed field, against the exact qualified snapshot and current grant before any request-relevant read. Selection or textual equality cannot replace that binding.

**TEST-6B13432A67F6987CB97B-R164-01 (NotRun; verifies REQ-6B13432A67F6987CB97B-R164-01).** NotRun: Bind FALSE AND predicate on an ungranted field: refuse before read, while same tree where field is granted suppresses runtime failure in the unevaluated branch.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed local SQL0-to-G1-V-Q0 intersection only. Full historical SQL0 design and native typed Q0 entry remain unmodified. No new dependencies, provider, public metadata surface or parsed authority granted.

Controlling design references: [98-sql0-binding-and-exact-predicates.md](../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [99-sql0-reference-plan-and-results.md](../../../docs/implementation/99-sql0-reference-plan-and-results.md) · [authorization.contract.md](../../samueldb-security/src/authorization.contract.md).

**REQ-6B13432A67F6987CB97B-R168-01.** MUST keep whole-statement scope, role and types checked before evaluator access even where authorized runtime short-circuit suppresses evaluation. Preserve distinct safe outcome for malformed, unsupported and invalid binding, while owner refusal redacts object/field existence and does not become successful empty.

**TEST-6B13432A67F6987CB97B-R168-01 (NotRun; verifies REQ-6B13432A67F6987CB97B-R168-01).** NotRun: A hidden field under true OR is rejected during role validation. For an authorized branch, false AND may skip a right-side runtime comparator fault when its type is valid; UNKNOWN AND must reach the required branch and preserve its typed fault, not emit empty success.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Candidate SDL-0 edition 0.1 → local G1-V-Q0 only. Existing native Q0, SQL0 bridge, wider SDL design and dependency graph unchanged. No runtime admission or result qualification claimed.

Controlling design references: [107-sdl-universal-ir-and-authority.md](../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [106-sdl0-grammar-and-type-rules.md](../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [authorization.contract.md](../../samueldb-security/src/authorization.contract.md).

**REQ-6B13432A67F6987CB97B-R169-01.** MUST authorize exact dialect-selected input scope and every implicit PK, predicate and projection role against the admitted descriptor before requesting storage. Preserve missing field as structural invalidity and NULL as explicit value; perform no skipped-branch authorization shortcut. Distinguish malformed/unsupported/exact typed binding failure from redacted scope refusal and runtime owner failure.

**TEST-6B13432A67F6987CB97B-R169-01 (NotRun; verifies REQ-6B13432A67F6987CB97B-R169-01).** NotRun: With false AND over a hidden predicate field, refuse binding without disclosing whether field exists. With all roles authorized, an unevaluated right branch yields no runtime error under false AND; UNKNOWN AND evaluates the required right branch and preserves owner refusal.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Proposed SQLJ1-local G1-V narrow reference-only candidate. Preserves broader legacy SQL-J1 and all prior SQL0/SDL0/Q0 cells. No graph expansion, activation or runtime claim.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [authorization.contract.md](../../samueldb-security/src/authorization.contract.md) · [validation.contract.md](../../samueldb-schema/src/validation.contract.md).

**REQ-6B13432A67F6987CB97B-R170-01.** MUST authorize every left/right role, implicit typed PK order key and all guarded references before requesting either side. Require the explicit cross-role equality to use identical admitted scalar type and comparator binding; no collation fallback or cast. Residual/WHERE only when independently admitted and separately retained.

**TEST-6B13432A67F6987CB97B-R170-01 (NotRun; verifies REQ-6B13432A67F6987CB97B-R170-01).** NotRun: Projection hides R.pk but failure to authorize implicit ordered R.pk denies the whole request; false AND on an unauthorized field also denies binding. Change other join operand from Decimal to Rational and refuse exact binding instead of coercing.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Proposed G1-V-AGG0 / agg0-global first exact typed local global serial reducer; separate opt-in only. No production activation, format/graph change, broad language function recognition or runtime qualification.

Controlling design references: [aggregation.contract.md](execution/aggregation.contract.md) · [authorization.contract.md](../../samueldb-security/src/authorization.contract.md) · [validation.contract.md](../../samueldb-schema/src/validation.contract.md).

**REQ-6B13432A67F6987CB97B-R171-01.** MUST require distinct authority for counting rows, reading measured fields and any implicit traversal key use before source access. Independently validate declared SUM input as exact Integer (nullable Integer admitted). No typed projection masks aggregate membership evidence.

**TEST-6B13432A67F6987CB97B-R171-01 (NotRun; verifies REQ-6B13432A67F6987CB97B-R171-01).** NotRun: Actor can count authorized visible rows but lacks permission for measured x. Reject SUM(x) before scan rather than outputting Null; any filter-bearing typed request is unsupported before scan and a valid scoped plain count remains separate.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

G1-V-GROUP0 / agg0-grouped, synthetic typed local serial design only. Existing AGG0 and native/SQL/SDL profiles remain unchanged; no format, dependency, or runtime activation.

Controlling design references: [aggregation.contract.md](execution/aggregation.contract.md) · [validation.contract.md](../../samueldb-schema/src/validation.contract.md) · [authorization.contract.md](../../samueldb-security/src/authorization.contract.md).

**REQ-6B13432A67F6987CB97B-R172-01.** MUST authorize exact grouping use separately from counting rows, reading reducer fields, projecting group key and any independently required ordered traversal; perform all role/descriptor/type checks before scan. No implicit cast or authorization inference from projection eligibility.

**TEST-6B13432A67F6987CB97B-R172-01 (NotRun; verifies REQ-6B13432A67F6987CB97B-R172-01).** NotRun: A nullable Integer field is authorized for an existing aggregate measure and visible projection, but not group use. Refuse its grouped request with no count or field existence detail. A separately granted Decimal field still fails Integer-key preflight.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 187 — Proposed Q0-ORDER1 owner handoff and resource isolation

The proposed binder consumes qualified schema/field evidence for original scope, not live catalog lookups after scanning. Check order FieldId belongs to the admitted Relation and declared Integer, with a nullable flag retained. Check projection and all filter requirements using existing Q0; perform all independent authorization before any scan. An unsupported comparator/direction or order field type is a scope rejection even when a zero-row result would make sorting trivial. No binding eligibility from observed rows or implicit numeric coercion.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [profile.contract.md](profile.contract.md) · [logical_plan.contract.md](logical_plan.contract.md) · [authorization.contract.md](../../samueldb-security/src/authorization.contract.md).

**REQ-6B13432A67F6987CB97B-R187-01.** Ordered validation MUST reject inadmissible key/type/direction or missing authority before scan, independently of relation cardinality.

**TEST-6B13432A67F6987CB97B-R187-01 (NotRun; verifies REQ-6B13432A67F6987CB97B-R187-01).** O-09: request a Decimal key containing only apparent integers or descending direction on an empty relation; refuse before scan, not successful empty.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

The approved Q0-ORDER1 cell reuses this existing selected source role under the original Q0 typed local boundary plus its specific Rev186–191 obligations where applicable. No change to the earlier qualified profiles, role dependencies or ownership. Review applies to this narrow ordered cell only; actual source/graph and runtime evidence NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [sort.contract.md](execution/sort.contract.md).

**REQ-6B13432A67F6987CB97B-R192-01.** The selected source role MUST preserve its approved Q0-ORDER1 scope without changing independent baseline behavior.

**TEST-6B13432A67F6987CB97B-R192-01 (NotRun; verifies REQ-6B13432A67F6987CB97B-R192-01).** O-56: review selected source role against Doc361 and manifest; wider behavior or a hidden unapproved path fails scoped qualification, even when expected ordered rows agree.


## Revision 194 — Scoped design closure

Verify original Read, owner-issued KV identity/name/kind/descriptor and current namespace/key/result-use permissions; key type matches exactly. Never construct raw-name Get or acquire independent catalog/provider.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-6B13432A67F6987CB97B-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-6B13432A67F6987CB97B-R194-01 (NotRun; verifies REQ-6B13432A67F6987CB97B-R194-01).** Same display name in different incarnation/epoch or Relation kind, and denied result rights, each yield zero Get.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## R215 — Independent private Q0 source candidate

**REQ-6B13432A67F6987CB97B-R215-01.** Derive private typed projection and predicate bindings from the borrowed exact owner RecordLayout only after the actual owner has performed field-use preauthorization. Retain layout identity and order, exact type and nullability; validate complete frozen expression and check matched role inventory. No structural check grants a right to scan or reveal.

**TEST-6B13432A67F6987CB97B-R215-01 (Pass; verifies REQ-6B13432A67F6987CB97B-R215-01).** Observed in the independent Rust test harness against the exact Rev214 owner libraries: original_layout_frozen_roles_reference_filter_then_projection; structural_projection_duplicate_unknown_and_unguarded_absence_refuse. Actual fixture owner-derived layout, source role 1, nullable Boolean role 2 and Text role 3 produce exact primary and selected role manifest. Missing projection/guarded predicate roles refuse. No live Security/source operation was used. Full Security owner admission is independently NotRun.

This is evidence for the stated local structural/evaluation helper only, not a live Q0 read, policy or attempt admission, complete result publication, runtime qualification, provider readiness, or a new build/profile selection. Existing document-level NotRun, historical requirements and outstanding gates remain unchanged. The private candidate source and its associated contract are colocated; the separate scratch test harness is not part of the repository source graph.


## R216 — Owner-approved immutable local Q0 static binding

**REQ-6B13432A67F6987CB97B-R216-01.** The fixed evaluator derives exact typed field bindings from the owner-provided immutable original RecordLayout only after independent Transaction/Security preauthorization. Complete typed shape, parameter slots and expression binding MUST pass the fixed evaluator validate hook after field-use authorization and before Transaction marks scan started or opens physical ObjectData/count. Recomputed syntax role inventory, exact declaration and typed expression remain immutable; no new source/pin/permission. In execute, rederive only local borrowed plan state using the same immutable request and layout. Explicitly settle preflight scratch before physical admission and execution scratch before candidate transfer.

**TEST-6B13432A67F6987CB97B-R216-01 (Pass; verifies REQ-6B13432A67F6987CB97B-R216-01).** Observed host q0_invalid_typed_predicate_precedes_member_resource_refusal: authorized Integer field compared with Boolean under short attempt grant, configured 100k member bound and 20k request grant. InvalidValue precedes provider bound refusal; same short grant with valid predicate returns ResourceExhausted, independent adequately funded request yields exact [10,20,30], held resources restored. Source order inspected: Security authorization then static validate then mark_scan_started then PhysicalInventory::open; no direct member-call counter observed.

The exact static evaluator design was owner approved; document-level historical statuses and unsupported optional profiles remain unchanged. No release, hosted CI or global runtime qualification follows merely from selected local build.


## Revision 219 — owner-approved untrusted neutral SDL0 ingress

**REQ-6B13432A67F6987CB97B-R219-01.** The untrusted neutral SDL carrier MUST be revalidated under Query attempt input/work budget before owner metadata or scan: check same-source identity, finite complete backward tree, exact source coverage, each identifier/parameter/literal token and operator spelling, lexical numeric tags, and no omitted WHERE/ORDER/LIMIT or malformed adjacency. Resolved names derive stable IDs only from the existing admitted pinned descriptor, retain syntactic role inventory with absent sentinel independent of hidden identity, and authorize all projection/predicate/implicit PK roles before materializing exact typed values or parameter associations. Existing Numeric owner is sole canonical Integer/Decimal/Rational interpreter and Query reuses private common language value normalization for SQL and SDL without repeating numeric kernels. No caller-created neutral carrier can attest textual parser provenance.

**TEST-6B13432A67F6987CB97B-R219-01 (Pass; verifies REQ-6B13432A67F6987CB97B-R219-01, selected local scope only).** Three independent SDL Query tests passed: forged operator/tag/omitted source and merged keyword refusal, wrong source/low input refusal, named z,x,z order and case mismatch. Actual host five named cases passed including exact numerics, named map, 702 hidden/absent budget comparisons, pre-scan failures and cancellation schedules. Independent SQL-only regression suite and Clippy passed after common helper refactor.

No broader design maturity, hosted CI, durable/remote execution or source publication follows from this scoped evidence.


## Revision 221 — exact local SQL-J1 owner integration

**REQ-6B13432A67F6987CB97B-R221-JOIN-01.** The existing exact SQL/SDL language-values conversion helpers also compile under sqlj1-local, with existing canonical typed Decimal/Integer/text semantics, charged work and no new language package. Join-specific two-role prebind and predicate checks stay in execution/join.rs; no widening of ordinary SQL0 or SDL0 binder/authority, no numeric conversion fallback.

**TEST-6B13432A67F6987CB97B-R221-JOIN-01 (Pass; verifies REQ-6B13432A67F6987CB97B-R221-JOIN-01; local scope).** Selected joined syntax helper case preserves exact names/slots/literals and existing typed Numeric cases; separate SQL0/SDL0 and ordinary typed Query tests passed. Real join descriptor and authorization evidence remains separately required.

Broader SQL-J1 ORDER/LIMIT, cross model, remote/durable, optimizer, partial outputs and hosted publication/CI remain separately gated.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-6B13432A67F6987CB97B-R221-01.** K1 independently rechecks full exact immutable source grammar, same-source spans, lexical atom boundaries and extent under original input/work grant; does not trust a public neutral constructor. Verify exact name and one nonnull typed named argument matching its case, original ledger ownership and admitted key domains. Bind against owner-lent authorized immutable KV descriptor and opaque handle minted by original Transaction owner; compare handle kind, ID and captured epoch, actual stable ID and exact ASCII-fold/quoted UTF-8 namespace, exact key type, copy typed key via existing Numeric/Types owners, reject mismatched key otherwise. No native point call, provider or result authority.

**TEST-6B13432A67F6987CB97B-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.
