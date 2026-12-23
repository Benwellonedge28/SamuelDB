---
document_id: "SDB-DOC-A4FC8FC23346E5301D13"
title: "Rust contract: crates/samueldb-query/src/statement.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 19
package_revision: 221
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-query/src/statement.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/statement.contract.md"
implementation_path: "crates/samueldb-query/src/statement.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A4FC8FC23346E5301D13-C6867AC191","REQ-A4FC8FC23346E5301D13-7DB322AFFE","REQ-A4FC8FC23346E5301D13-R153-01","REQ-A4FC8FC23346E5301D13-R153-02","REQ-A4FC8FC23346E5301D13-R164-01","REQ-A4FC8FC23346E5301D13-R168-01","REQ-A4FC8FC23346E5301D13-R169-01","REQ-A4FC8FC23346E5301D13-R170-01","REQ-A4FC8FC23346E5301D13-R171-01","REQ-A4FC8FC23346E5301D13-R172-01","REQ-A4FC8FC23346E5301D13-R189-01","REQ-A4FC8FC23346E5301D13-R192-01","REQ-A4FC8FC23346E5301D13-R194-01","REQ-A4FC8FC23346E5301D13-R215-01","REQ-A4FC8FC23346E5301D13-R216-01","REQ-A4FC8FC23346E5301D13-R218-01","REQ-A4FC8FC23346E5301D13-R219-01","REQ-A4FC8FC23346E5301D13-R219-AGG-01","REQ-A4FC8FC23346E5301D13-R220-01","REQ-A4FC8FC23346E5301D13-R220-02","REQ-A4FC8FC23346E5301D13-R221-JOIN-01","REQ-A4FC8FC23346E5301D13-R221-01"]
test_ids: ["TEST-A4FC8FC23346E5301D13-1190F25CA0","TEST-A4FC8FC23346E5301D13-E6702D6CA5","TEST-A4FC8FC23346E5301D13-362E510359","TEST-A4FC8FC23346E5301D13-R153-01","TEST-A4FC8FC23346E5301D13-R153-02","TEST-A4FC8FC23346E5301D13-R164-01","TEST-A4FC8FC23346E5301D13-R168-01","TEST-A4FC8FC23346E5301D13-R169-01","TEST-A4FC8FC23346E5301D13-R170-01","TEST-A4FC8FC23346E5301D13-R171-01","TEST-A4FC8FC23346E5301D13-R172-01","TEST-A4FC8FC23346E5301D13-R189-01","TEST-A4FC8FC23346E5301D13-R192-01","TEST-A4FC8FC23346E5301D13-R194-01","TEST-A4FC8FC23346E5301D13-R215-01","TEST-A4FC8FC23346E5301D13-R216-01","TEST-A4FC8FC23346E5301D13-R218-01","TEST-A4FC8FC23346E5301D13-R219-01","TEST-A4FC8FC23346E5301D13-R219-AGG-01","TEST-A4FC8FC23346E5301D13-R220-01","TEST-A4FC8FC23346E5301D13-R220-02","TEST-A4FC8FC23346E5301D13-R221-JOIN-01","TEST-A4FC8FC23346E5301D13-R221-01"]
referenced_requirement_ids: ["F17","F59","F62","F66","P055","P056","P099"]
prior_document_sha256: "130e597c9e5796aa4bdc9ab8b353269fb53621e94dca9b7bb31cc5417e4e6075"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0e8ba3a5deb9497fd8ef20dff1b2a01f736e238af2bc02fd3bdb97ec392478f4"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-A4FC8FC23346E5301D13-C6867AC191","REQ-A4FC8FC23346E5301D13-7DB322AFFE"],"dependency":["TEST-A4FC8FC23346E5301D13-362E510359"],"verification":["TEST-A4FC8FC23346E5301D13-362E510359"]}}
paired_requirement_tests: [{"requirement":"REQ-A4FC8FC23346E5301D13-R153-01","test":"TEST-A4FC8FC23346E5301D13-R153-01","status":"NotRun"},{"requirement":"REQ-A4FC8FC23346E5301D13-R153-02","test":"TEST-A4FC8FC23346E5301D13-R153-02","status":"NotRun"},{"requirement":"REQ-A4FC8FC23346E5301D13-R164-01","test":"TEST-A4FC8FC23346E5301D13-R164-01","status":"NotRun"},{"requirement":"REQ-A4FC8FC23346E5301D13-R168-01","test":"TEST-A4FC8FC23346E5301D13-R168-01","status":"NotRun"},{"requirement":"REQ-A4FC8FC23346E5301D13-R169-01","test":"TEST-A4FC8FC23346E5301D13-R169-01","status":"NotRun"},{"requirement":"REQ-A4FC8FC23346E5301D13-R170-01","test":"TEST-A4FC8FC23346E5301D13-R170-01","status":"NotRun"},{"requirement":"REQ-A4FC8FC23346E5301D13-R171-01","test":"TEST-A4FC8FC23346E5301D13-R171-01","status":"NotRun"},{"requirement":"REQ-A4FC8FC23346E5301D13-R172-01","test":"TEST-A4FC8FC23346E5301D13-R172-01","status":"NotRun"},{"requirement":"REQ-A4FC8FC23346E5301D13-R189-01","test":"TEST-A4FC8FC23346E5301D13-R189-01","status":"NotRun"},{"requirement":"REQ-A4FC8FC23346E5301D13-R192-01","test":"TEST-A4FC8FC23346E5301D13-R192-01","status":"NotRun"},{"requirement":"REQ-A4FC8FC23346E5301D13-R194-01","test":"TEST-A4FC8FC23346E5301D13-R194-01","status":"NotRun"},{"requirement":"REQ-A4FC8FC23346E5301D13-R215-01","test":"TEST-A4FC8FC23346E5301D13-R215-01","status":"Pass"},{"requirement":"REQ-A4FC8FC23346E5301D13-R216-01","test":"TEST-A4FC8FC23346E5301D13-R216-01","status":"Pass"},{"requirement":"REQ-A4FC8FC23346E5301D13-R218-01","test":"TEST-A4FC8FC23346E5301D13-R218-01","status":"NotRun"},{"requirement":"REQ-A4FC8FC23346E5301D13-R219-01","test":"TEST-A4FC8FC23346E5301D13-R219-01","status":"Pass"},{"requirement":"REQ-A4FC8FC23346E5301D13-R219-AGG-01","test":"TEST-A4FC8FC23346E5301D13-R219-AGG-01","status":"NotRun"},{"requirement":"REQ-A4FC8FC23346E5301D13-R220-01","test":"TEST-A4FC8FC23346E5301D13-R220-01","status":"NotRun"},{"requirement":"REQ-A4FC8FC23346E5301D13-R220-02","test":"TEST-A4FC8FC23346E5301D13-R220-02","status":"Pass"},{"requirement":"REQ-A4FC8FC23346E5301D13-R221-JOIN-01","test":"TEST-A4FC8FC23346E5301D13-R221-JOIN-01","status":"Pass"},{"requirement":"REQ-A4FC8FC23346E5301D13-R221-01","test":"TEST-A4FC8FC23346E5301D13-R221-01","status":"NotRun"}]
approved_design_scopes: ["Q0-ORDER1: D4 scoped; runtime NotRun"]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r215_evidence: {"scope":"independent private Q0 structural source fixture; no active Query package","status":"Pass","live_Q0_runtime":"NotRun","broader_maturity":"unchanged"}
r216_evidence: {"scope":"explicit local q0-reference selected source","status":"Pass","broader_maturity":"unchanged"}
r218_prior_document_sha256: "1e92f904b6e4dc7997c84db85d3634ce4f729eb7cf5f6136f3b4d47a957302ab"
---

# Rust contract: crates/samueldb-query/src/statement.rs

**Revision 043 P056:** [Candidate refinement](../../../docs/implementation/240-p056-sparql-read-adapter.md). Existing authority remains controlling.

**Revision 043 P055:** [Candidate refinement](../../../docs/implementation/239-p055-graphql-read-adapter.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/statement.rs` · **Owner:** [query authority](../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../docs/implementation/features/F17.md), [F59](../../../docs/implementation/features/F59.md), [F62](../../../docs/implementation/features/F62.md), [F66](../../../docs/implementation/features/F66.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bounded inert frontend/typed request → scoped bound read or separately routed admitted command; spans remain diagnostic, not authority.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate grammar/type scope before emitting tree; preserve null, missing and literal distinctions

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidInput with redacted safe span; do not execute

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Malformed operator yields syntax error without effects
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Native statement task scope (R063)

The admitted statement owns its child worker set, join handles and result slots, plus its pinned context and parent grant. Child receives immutable checked inputs and private output lease only; never a mutable shared result or authorization to publish. Native execution explicit and target-qualified; no externally hosted scheduler acting as query authority. Dispatch bounded workers after successful resource admission. Failed spawn releases that reserved owner's slot once, and fails stage or chooses independently admitted exact serial path without publishing partial data. Parent remains outstanding until all relevant children terminate and cleanup is accounted.

## Frozen prepared invocations across catalog changes (R072)

Separate Prepared, Bound, Reserved and terminal outcomes. Consume a one-use invocation ticket only at scoped reservation and prevent rebinding it. Deallocate invalidates unused tickets and future reservations; already reserved reads keep their exact admitted snapshot/resources subject to current authorization. Old handle identity never revives after reprepare.

## Exact observations and bounded native execution (R082)

Keep admitted statement identity, frozen bindings and output/effect class immutable through dispatch. Before a no-longer-admissible request executes, reject without reparsing source against a newer schema, widening read to write, or inventing a terminal effect result. Fixture: a legacy alias retargeted after preparation does not let the old token observe the replacement ID, and lost durable outcome goes to the original scoped resolution path, not a fresh execution.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M15-030](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m15-030).

Bind explicit result kind, ordered/unordered multiplicity, absence and error semantics, effect mode, and comparison/rounding context before dispatch. Reject a mandatory unknown comparator rather than choosing worker arrival order. Private syntax failure produces no provider call.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AdmittedSurfaceStatement and caller mode; output sealed single-use read plan or separate admitted command dispatch. Validate complete statement kind, profile, required role/argument coverage and scope before effects. Abort binder-owned resources on failure. Fixture: a parsed write cannot complete via read plan, even if projection looks like an ordinary read result.

## Paired interface R089 · Q03

[Integration rule Q03](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q03) · [Counterpart](../../../crates/samueldb-query/src/logical_plan.contract.md).

Q03 · Producer for logical_plan. Separate versioned syntax tree from scoped bound statement; only after complete authorized bindings pass immutable ordered operator roles, actual effect class, snapshot and semantic manifest to logical plan. Unknown role/failed binding yields no logical-plan input. Fixture: one-shot qualified SQL0 read produces BoundRead; parsed write never goes into read-shaped UIR.

## Implementation acceptance R097-QUERY-31

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D31 syntax accepted, effect denied. Given complete qualified SDL-W1-shaped inert request sent with host read-only mode, bind path must refuse effect without starting data/provider write or retry reservation; comparable authorized SDL-0 read can bind if its own independent profile matches. Record outer authenticated mode and derived action class separately, never infer authorization from well-formed syntax.

## End-to-end schedule R101-Q01-2

[Implementation schedule Q01](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q01) · [Step 1](../../../crates/samueldb-query/src/profile.contract.md#end-to-end-schedule-r101-q01-1) · [Step 3](../../../crates/samueldb-query/src/language/sql/mod.contract.md#end-to-end-schedule-r101-q01-3). Documentary acceptance only; not executed.

Q01 role 2. Match R and admission witness while classifying one fully parsed scoped read SELECT id FROM t LIMIT 0. Bind exact object/projection and implicit primary ordering independently of limit. Control pass an effectful statement or substituted reader generation under same witness; refuse sealed read classification and release binder scratch, no fallback mode.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Capture complete statement variant, host-selected effect mode, admission generation and separately derived bound read/command role. Independent fixture sees SELECT id FROM t LIMIT 0 as read, never as permission shortcut, and write-shaped syntax under read-only host as refusal. Creating a replay reservation, unbound execution or treating stale reader generation as valid blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Depend inward on the selected qualified profile, scoped catalog bindings and typed value/transaction contracts, not a concrete parser runtime or physical connector. Lower one complete inert request to a bound semantic read or an owner-routed command, preserving ordered roles, effect class and captured cut. Grammar success is not admission; reject mismatched semantics before handing off and do not open a replacement session or reserve an effect for a read-only call.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Complete scoped admitted read becomes single matched query bind, whereas parsed effectful form under read-only caller or reader generation mismatch refuses without mutation/replay reservation. Drop private syntax/binding state, leave unaffected caller pin available. Retry with host-selected authorized statement/mode after fresh role validation, not reusing read grant for write or changing original selected capability because syntax succeeded.

## Master clause reconciliation R119 M39-149

[Pinned master clause M39-149](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2654-L2654) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m39-149). Reviewed-partial; design only, runtime NotRun.

Distinguish syntax tree, scoped authorized statement binding and immutable executable UIR/command dispatch. Preserve pinned cut, exact field and ordered role semantics and derived effect class across owner handoff; inert effect form cannot be executed through read plan merely because their visible projections coincide or a parser parsed it fully.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later typed frontend statement binding only under independently opted-in SQL0/SDL or authorized write path. G1-V supports direct typed operations with scope guards but SQL-shaped form does not activate planner or imply durability. Require measured derived-effect versus host-mode refusal and complete role/profile proof before dispatch. Until gated ready no parsed prefix execution, no effect reservation on read syntax and no dialect autodetection.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Accept complete inert program through selected frontend or approved optional language-api, bind typed roles using authorized catalog/transaction/security and hand effectful intent to its actual owner. No direct frontend parser runtime or provider action from statement classification. Unknown source/effect mismatch or invalid cut stops before seek and does not re-enter through another language or same-shaped result.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Model explicitly admitted SQL0 bounded single read SELECT id FROM t LIMIT 0 under an independently qualified local typed source and approved primary ordering. An independent ownership/type check expects inert parse, scoped bound read and zero provider scan after admitted empty; injecting write-shaped inert surface within same read-only mode must produce no mutation/replay reservation and no bound read. Retain edition/profile, caller read-pin identity, derived effect class and adapter-owned cleanup evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L103: Dependency and authority boundary R128 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L79: Build prerequisites and handoff R108 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L49: Implementation handoff R088 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Determinism | L71: literal candidate | Review context |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L85: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L97: Release qualification relevance R126 | Review section |
| Observability | L73: Implementation sign-off evidence R106 | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L43: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A4FC8FC23346E5301D13-C6867AC191 | 16 | requirement_group |
| REQ-A4FC8FC23346E5301D13-7DB322AFFE | 21 | requirement_group |
| TEST-A4FC8FC23346E5301D13-1190F25CA0 | 26 | evidence_group |
| TEST-A4FC8FC23346E5301D13-E6702D6CA5 | 73 | evidence_group |
| TEST-A4FC8FC23346E5301D13-362E510359 | 109 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L50–55, Implementation handoff R088; L54: Input AdmittedSurfaceStatement and caller mode; output sealed single-use read plan or separate admitted command dispatch. Validate complete statement kind, profile, required role/argument coverage and scope before effects. Abort binder-owned resources on failure. Fixture: a parsed write cannot complete via read plan, even if projection looks like an ordinary read result. | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Validate grammar/type scope before emitting tree; preserve null, missing and literal distinctions; existing IDs REQ-A4FC8FC23346E5301D13-C6867AC191, REQ-A4FC8FC23346E5301D13-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L104–109, Dependency and authority boundary R128; L108: Accept complete inert program through selected frontend or approved optional language-api, bind typed roles using authorized catalog/transaction/security and hand effectful intent to its actual owner. No direct frontend parser runtime or provider action from statement classification. Unknown source/effect mismatch or invalid cut stops before seek and does not re-enter through another language or same-shaped result.; existing IDs TEST-A4FC8FC23346E5301D13-362E510359 | Review applicability and completeness |
| Failure/recovery | L86–91, Failure decisions R116; L90: Complete scoped admitted read becomes single matched query bind, whereas parsed effectful form under read-only caller or reader generation mismatch refuses without mutation/replay reservation. Drop private syntax/binding state, leave unaffected caller pin available. Retry with host-selected authorized statement/mode after fresh role validation, not reusing read grant for write or changing original selected capability because syntax succeeded. | Review applicability and completeness |
| Acceptance evidence | L110–116, Implementation evidence packet R134; L114: Model explicitly admitted SQL0 bounded single read SELECT id FROM t LIMIT 0 under an independently qualified local typed source and approved primary ordering. An independent ownership/type check expects inert parse, scoped bound read and zero provider scan after admitted empty; injecting write-shaped inert surface within same read-only mode must produce no mutation/replay reservation and no bound read. Retain edition/profile, caller read-pin identity, derived effect class and adapter-owned clean […]; existing IDs TEST-A4FC8FC23346E5301D13-362E510359 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-A4FC8FC23346E5301D13-C6867AC191, REQ-A4FC8FC23346E5301D13-7DB322AFFE and existing verification identifiers TEST-A4FC8FC23346E5301D13-362E510359 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bounded inert request → typed read or separately routed command admission.

Controlling and related design paths: [query.md](../../../docs/implementation/crates/query.md) · [mod.contract.md](language/mod.contract.md) · [validation.contract.md](validation.contract.md).

### Normative behaviour and paired acceptance

**REQ-A4FC8FC23346E5301D13-R153-01.** MUST preserve scope and effect distinction instead of trusting frontend-supplied command tag

**TEST-A4FC8FC23346E5301D13-R153-01 (NotRun; verifies REQ-A4FC8FC23346E5301D13-R153-01).** NotRun: Request read-only host envelope with inert mutation label; reject unauthorized routing without command effects.

**REQ-A4FC8FC23346E5301D13-R153-02.** MUST preserve explicit Null, Missing and literal differences until typed binding

**TEST-A4FC8FC23346E5301D13-R153-02 (NotRun; verifies REQ-A4FC8FC23346E5301D13-R153-02).** NotRun: Input a declared explicit Null role and a missing required operand; assert first retained as typed role and second refuses, not translated to Null.

### Applicability and remaining decisions

Statement dispatch and roles, not source parser claim of binding or durable effect identity.

**Open before D4:** Actual typed command port and read route integration remains unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Applies only to the selected first G1-V Rust typed one-relation read candidate; no other language/optimizer, format, graph or execution-path semantics are activated.

Controlling design references: [357-r053-query-depth-contract.md](../../../docs/implementation/357-r053-query-depth-contract.md).

**REQ-A4FC8FC23346E5301D13-R164-01.** The statement facade MUST accept only a typed single-relation read shape and MUST return either a private bound descriptor or typed refusal; no caller-provided effect flag, raw field handle, serialization token or proof of authority becomes executable by construction.

**TEST-A4FC8FC23346E5301D13-R164-01 (NotRun; verifies REQ-A4FC8FC23346E5301D13-R164-01).** NotRun: Feed a structurally valid request containing an unsupported side-effect flag or stale scope; no read root handed to evaluator and no default empty result.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed local SQL0-to-G1-V-Q0 intersection only. Full historical SQL0 design and native typed Q0 entry remain unmodified. No new dependencies, provider, public metadata surface or parsed authority granted.

Controlling design references: [97-sql0-dialect-and-entry.md](../../../docs/implementation/97-sql0-dialect-and-entry.md) · [98-sql0-binding-and-exact-predicates.md](../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [validation.contract.md](validation.contract.md).

**REQ-A4FC8FC23346E5301D13-R168-01.** MUST accept only whole-input inert parser output tagged as this opted-in candidate along the existing already-admitted host/Q0 port. Independently classify supported syntax and effect; no raw executable handle, caller-provided scope token, storage call or mode fallback follows parse success.

**TEST-A4FC8FC23346E5301D13-R168-01 (NotRun; verifies REQ-A4FC8FC23346E5301D13-R168-01).** NotRun: A role-valid host submits syntactically valid SELECT plus a second statement, then a standalone admitted SELECT under a stale host scope. Neither creates bound executable output or invokes a provider; native typed statement behavior is unaffected.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Candidate SDL-0 edition 0.1 → local G1-V-Q0 only. Existing native Q0, SQL0 bridge, wider SDL design and dependency graph unchanged. No runtime admission or result qualification claimed.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [frontend.contract.md](../../languages/samueldb-language-api/src/frontend.contract.md).

**REQ-A4FC8FC23346E5301D13-R169-01.** MUST treat complete neutral inert syntax as neither executable authority nor authorization. Binder classifies exact one-relation read shape with explicit ordered projection and optional supported predicate, and asks only existing host-borrowed Q0 port to bind it. No Query→SDL parser dependency, execution of prefix or source-span trust.

**TEST-A4FC8FC23346E5301D13-R169-01 (NotRun; verifies REQ-A4FC8FC23346E5301D13-R169-01).** NotRun: Supply recognized SELECT-shaped inert object followed by disallowed second statement, then independently supply externally serialized UIR with forged authority flags. Both refuse; a valid host-forwarded object still needs preauthorized exact descriptor and guard.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Proposed SQLJ1-local G1-V narrow reference-only candidate. Preserves broader legacy SQL-J1 and all prior SQL0/SDL0/Q0 cells. No graph expansion, activation or runtime claim.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-A4FC8FC23346E5301D13-R170-01.** MUST classify only a complete explicitly enabled SQLJ1-local single statement with explicit INNER or LEFT JOIN, explicit distinct AS aliases and qualified projection. Inert syntax cannot mint a second Read or wider lookup. Wider SQLJ1 ORDER/LIMIT and unsupported joins refuse without running an executable prefix; a malformed suffix remains malformed.

**TEST-A4FC8FC23346E5301D13-R170-01 (NotRun; verifies REQ-A4FC8FC23346E5301D13-R170-01).** NotRun: A valid explicit self join without wider clauses follows private binding; omitted JOIN kind, trailing second statement, and valid LIMIT 0 must not invoke either input scan.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Proposed G1-V-AGG0 / agg0-global first exact typed local global serial reducer; separate opt-in only. No production activation, format/graph change, broad language function recognition or runtime qualification.

Controlling design references: [aggregation.contract.md](execution/aggregation.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [profile.contract.md](profile.contract.md).

**REQ-A4FC8FC23346E5301D13-R171-01.** MUST admit only an explicitly selected typed local global reducer request and single existing RelationID capability. COUNT(*) is an explicit row-membership measure, not wildcard projection or callable-name recognition. COUNT(field) and SUM(field) require explicit exact role, typed field identity and existing scope. Reject implicit conversion to SQL/SDL, projection of ordinary source fields, grouping, windows, DISTINCT and nested aggregation.

**TEST-A4FC8FC23346E5301D13-R171-01 (NotRun; verifies REQ-A4FC8FC23346E5301D13-R171-01).** NotRun: A typed COUNT(*) succeeds in the authorized test cell with no source field outputs. Passing projection *, ordinary source field with SUM, or SQL COUNT text fails before scan without affecting native Q0.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

G1-V-GROUP0 / agg0-grouped, synthetic typed local serial design only. Existing AGG0 and native/SQL/SDL profiles remain unchanged; no format, dependency, or runtime activation.

Controlling design references: [aggregation.contract.md](execution/aggregation.contract.md) · [profile.contract.md](profile.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-A4FC8FC23346E5301D13-R172-01.** MUST admit exactly one typed local grouping field and explicit nonempty ordered AGG0 reducer-role list under separately requested G1-V-GROUP0 / agg0-grouped. Reject missing or multiple group fields, predicates, HAVING, ORDER BY, SQL/SDL forms, wildcard projection, and dynamic reducers; COUNT(*) remains the existing typed row-count marker.

**TEST-A4FC8FC23346E5301D13-R172-01 (NotRun; verifies REQ-A4FC8FC23346E5301D13-R172-01).** NotRun: Send an otherwise valid Integer-group plan with a constant-true predicate and then a two-field grouping plan; both refuse before owner scan. Unmodified AGG0 still admits its separate global one-row request.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 189 — Proposed Q0-ORDER1 typed scope and host handoff

Use a distinct inert typed statement shape for this proposal: one existing Relation identity, one explicit Integer order FieldId, optional existing Q0 predicate and ordered nonempty unique projection. Fixed ASC NULLS LAST, no external comparator, join, aggregation, offset, limit, dynamic expression or SQL/SDL input. Statement values convey desired semantics only; bound policy and original read authority arise separately.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [lib.contract.md](lib.contract.md) · [validation.contract.md](validation.contract.md).

**REQ-A4FC8FC23346E5301D13-R189-01.** Statement MUST keep ordered typed request inert until independently admitted and reject mixed candidate operators.

**TEST-A4FC8FC23346E5301D13-R189-01 (NotRun; verifies REQ-A4FC8FC23346E5301D13-R189-01).** O-33: request both one key order and COUNT or LIMIT, even with empty relation; no scan.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

The approved Q0-ORDER1 cell reuses this existing selected source role under the original Q0 typed local boundary plus its specific Rev186–191 obligations where applicable. No change to the earlier qualified profiles, role dependencies or ownership. Review applies to this narrow ordered cell only; actual source/graph and runtime evidence NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [sort.contract.md](execution/sort.contract.md).

**REQ-A4FC8FC23346E5301D13-R192-01.** The selected source role MUST preserve its approved Q0-ORDER1 scope without changing independent baseline behavior.

**TEST-A4FC8FC23346E5301D13-R192-01 (NotRun; verifies REQ-A4FC8FC23346E5301D13-R192-01).** O-56: review selected source role against Doc361 and manifest; wider behavior or a hidden unapproved path fails scoped qualification, even when expected ordered rows agree.


## Revision 194 — Scoped design closure

Select one neutral PointKV shape, reject relation/DDL/document; syntax completion is not key or owner admission.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [validation.contract.md](validation.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-A4FC8FC23346E5301D13-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-A4FC8FC23346E5301D13-R194-01 (NotRun; verifies REQ-A4FC8FC23346E5301D13-R194-01).** Mixed envelope includes extra candidate: no prepared Get and no fallback.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## R215 — Independent private Q0 source candidate

**REQ-A4FC8FC23346E5301D13-R215-01.** Construct only inert one-object explicit projection with optional typed frozen predicate. Reject empty, duplicate or zero projected IDs and impossible parameter clause without predicate. Collect every syntactic predicate field-use in stable first encounter order before any descriptor lookup; do not resolve names or establish permissions.

**TEST-A4FC8FC23346E5301D13-R215-01 (Pass; verifies REQ-A4FC8FC23346E5301D13-R215-01).** Observed in the independent Rust test harness against the exact Rev214 owner libraries: original_layout_frozen_roles_reference_filter_then_projection; structural_projection_duplicate_unknown_and_unguarded_absence_refuse. A guarded never-evaluated role is still present once; requested output order is preserved and empty/duplicate projection, unknown or missing role cannot progress into a valid derived layout. Independent complete_pre_authorization_inventory_and_exact_parameter_ownership covers repeated references in lexical order [role3,role2,role4], zero identities and parameters with absent predicate.

This is evidence for the stated local structural/evaluation helper only, not a live Q0 read, policy or attempt admission, complete result publication, runtime qualification, provider readiness, or a new build/profile selection. Existing document-level NotRun, historical requirements and outstanding gates remain unchanged. The private candidate source and its associated contract are colocated; the separate scratch test harness is not part of the repository source graph.


## R216 — Owner-approved immutable local Q0 static binding

**REQ-A4FC8FC23346E5301D13-R216-01.** Public Q0Statement accepts immutable one-object, nonempty explicit ordered projection and optional typed predicate only; it provides frozen structural intent, not a source token. The fixed executor asks the complete preauthorization field-use inventory before owner descriptor access; guard evaluation never suppresses requested role coverage.

**TEST-A4FC8FC23346E5301D13-R216-01 (Pass; verifies REQ-A4FC8FC23346E5301D13-R216-01).** statement::tests::collects_all_roles_before_binding_guarded_or_repeated_references passed, including duplicate, zero and empty projection, missing predicate for parameters, exact encounter-order guarded roles. Live owner scope check independent.

The exact static evaluator design was owner approved; document-level historical statuses and unsupported optional profiles remain unchanged. No release, hosted CI or global runtime qualification follows merely from selected local build.


## Revision 218 — exact local SQL0-Q0 owner binding

**REQ-A4FC8FC23346E5301D13-R218-01.** Under the default-off sql0-q0 selector, from_sql0 accepts an independent inert ObjectRef and expected stable relation ID plus complete eligible ParsedSql and borrowed typed parameters. It rejects excluded complete syntax before owner admission and retains no raw metadata or credential. The ID is checked again against the actual pinned descriptor, never authority. Typed Q0Statement::new and query_q0 remain unchanged.

**TEST-A4FC8FC23346E5301D13-R218-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Existing selected host tests exercise explicit construction, valid and unsupported syntax, wrong stable ID, aliases and typed Q0 regression. Broader SQL/SDL/API qualification NotRun.

No new package edges, Core gate, provider activation, runtime release, durable/wire format or general query compatibility is granted by this scoped safe-Rust candidate. Prior clauses and design maturity outside this exact profile remain unchanged.


## Revision 219 — owner-approved untrusted neutral SDL0 ingress

**REQ-A4FC8FC23346E5301D13-R219-01.** The explicit from_sdl0_neutral constructor MUST retain the original borrowed selected relation, expected stable identity, neutral source and separate named typed argument borrow. Reject nonrelation/zero or mismatched handle identity and mixed SQL/SDL scope without reaching metadata. No new typed values, owner capabilities or row result authority from neutral construction; Query preflight rechecks exact entire admitted source ranges, shape and lexical markers.

**TEST-A4FC8FC23346E5301D13-R219-01 (Pass; verifies REQ-A4FC8FC23346E5301D13-R219-01, selected local scope only).** Actual host tests exercised static SDL entry and typed Q0 result, missing/extra/duplicate arguments, named ordering, denial and cancellation; Query tests sdl_rechecks_forged_tags_operator_and_omitted_source and sdl_neutral_uses_no_unchecked_source_extent_or_foreign_ranges independently refused forged data.

No broader design maturity, hosted CI, durable/remote execution or source publication follows from this scoped evidence.


## Revision 219 — typed AGG0 approved owner interface

**REQ-A4FC8FC23346E5301D13-R219-AGG-01.** Agg0Statement borrows an explicit existing relation selector and nonempty ordered Agg0Reducer list, no predicate, arguments, SQL/SDL or ordinary projection. Construct unique operand IDs by first occurrence using checked work and charged backing; CountRows requests no operand; reject zero operand ID before scanner. Duplicate reducers remain separate results. Owner preauthorizes the exact aggregate role before descriptor binding; schema/field identity is not permission.

**TEST-A4FC8FC23346E5301D13-R219-AGG-01 (NotRun; verifies REQ-A4FC8FC23346E5301D13-R219-AGG-01).** agg0_exact_intent_and_synthetic_backing_shape_are_disjoint verifies one operand ID across repeated requests; actual aggregate owner acceptance and invalid/hidden request tests independently verify pre-scan refusal.

Local charged first-occurrence operand test passed; real authority and pre-scan denial remain separate owner evidence.

This is the narrow approved typed local global aggregate cell. Broader GROUP0, parallel, spill, SQL/SDL aggregate, durable and hosted evidence remain separate.


## Revision 220 — exact GROUP0 narrow typed owner handoff

**REQ-A4FC8FC23346E5301D13-R220-01.** Group0Statement borrows exactly one existing relation selector and one nonzero grouping field ID, nonempty ordered reducer list, and explicit per-attempt table capacity hint C. No predicate, parameters, ORDER BY, SQL/SDL, wildcard or grouping combinations. The grouped-only selector does not enable global. COUNT(*) has no operand, and a key independently requested as COUNT(key) or SUM(key) stays in the unique operand role inventory; duplicate reducer outputs remain ordered and separate. Group key type is checked against the authorized pinned nullable Integer descriptor; table capacity is a measured resource reservation under the exact original attempt, not a semantic cap. Mixed aggregate/text selections are refused rather than reinterpreted.

**TEST-A4FC8FC23346E5301D13-R220-01 (NotRun; verifies REQ-A4FC8FC23346E5301D13-R220-01; scoped).** Local group0_request_exact_selector_and_separate_same_key_operand passed malformed grouping key and empty reducer refusal, exact selector, COUNT(*) empty operand inventory and same-key explicit operand inventory. Actual Security role denial/pre-scan type check and mixed-host evidence remain independently required.

Broader grouped SQL/SDL, window, sorting, spill, remote/durable, parallel and hosted CI/release remain separately gated.


## Revision 220 — selected Q0-ORDER1 fixed measured permutation implementation

**REQ-A4FC8FC23346E5301D13-R220-02.** Order1Statement MUST carry one borrowed native relation request, one nonzero ranking FieldID, nonempty ordered projection and optional native Q0 predicate/parameters; fixed ASC NULLS LAST. Explicit finite accepted-stage capacity and separate output Quantities are resource hints, never LIMIT/semantic cap. No generic comparison function, aggregation, SQL/SDL, index or new authority. Mixed optional language/aggregate/ordered ingress refuses without altering typed Q0 base.

**TEST-A4FC8FC23346E5301D13-R220-02 (Pass; verifies REQ-A4FC8FC23346E5301D13-R220-02, selected Query scope only).** Selected q0-order1 compile, private sort unit fixtures and all-target Clippy passed. Actual host pre-scan scope and ranking-policy controls remain separately assessed.

No wider ordering capability, durable/remote provider, hosted CI or repository publication follows from this evidence. Prior broad historical maturity/runtime status unchanged.

**Combined optional scope:** all five optional constructors explicitly refuse any of the other four selected feature cells before scope or metadata access; ordinary typed Q0 remains independent. No union graph is qualified.


## Revision 221 — exact local SQL-J1 owner integration

**REQ-A4FC8FC23346E5301D13-R221-JOIN-01.** SqlJ1Statement is one inert borrowed complete eligible join AST, two explicit object selectors/expected stable IDs and the existing ordered typed argument list; relation names in parsed FROM never become lookup selectors. Exact same stable object ID may denote two nonaliasing role bindings. Explicit AS roles mandatory and distinct, LEFT/INNER only, no ORDER/LIMIT or feature combination. All six optional constructors reject other selected feature cells; existing ordinary typed Q0 unchanged.

**TEST-A4FC8FC23346E5301D13-R221-JOIN-01 (Pass; verifies REQ-A4FC8FC23346E5301D13-R221-JOIN-01; local scope).** Local join_both_predicates_share_exact_parameter_inventory_and_validate_unreachable_branch and join_same_field_bytes_in_distinct_roles_and_left_output_schema passed. Actual scoped owner preflight evidence follows.

Actual selected native host actual_sqlj1_role_denials_even_empty_left_and_broader_refusal, actual_sqlj1_typed_slot_projection_and_budget_refusals, actual_sqlj1_distinct_hidden_absent_pairs_keep_equal_budget_and_custody pass; role/metadata/slot refusals preserve original read and no output.

Broader SQL-J1 ORDER/LIMIT, cross model, remote/durable, optimizer, partial outputs and hosted publication/CI remain separately gated.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-A4FC8FC23346E5301D13-R221-01.** K1Statement carries expected nonzero nonreserved stable KV ID, one inert LocalLookup and existing exact named typed argument slice. No caller ObjectRef or raw-name fallback is admitted; Transaction alone mints an exact opaque handle from original captured authorized KV descriptor. Construction confers no authorization and has no scan/predicate/schema or result path.

**TEST-A4FC8FC23346E5301D13-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


**Combined Rev221 optional scope:** SQL-J1 and SDL-K1-local selected constructors reject each other and every other optional cell; all five prior optional constructors now reject either new feature before scope/metadata. Native typed Q0 remains the shared foundation. K1 request no longer carries a caller ObjectRef; actual opaque issued handle comes from Transaction and is checked by Query binding.
