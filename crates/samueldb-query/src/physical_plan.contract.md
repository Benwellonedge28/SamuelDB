---
document_id: "SDB-DOC-F4A287E7343F356EB3D1"
title: "Rust contract: crates/samueldb-query/src/physical_plan.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 10
package_revision: 216
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/physical_plan.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/physical_plan.contract.md"
implementation_path: "crates/samueldb-query/src/physical_plan.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F4A287E7343F356EB3D1-813FFB0E44","REQ-F4A287E7343F356EB3D1-6D2BA34116","REQ-F4A287E7343F356EB3D1-R153-01","REQ-F4A287E7343F356EB3D1-R153-02","REQ-F4A287E7343F356EB3D1-R164-01","REQ-F4A287E7343F356EB3D1-R186-01","REQ-F4A287E7343F356EB3D1-R188-01","REQ-F4A287E7343F356EB3D1-R192-01","REQ-F4A287E7343F356EB3D1-R194-01","REQ-F4A287E7343F356EB3D1-R215-01","REQ-F4A287E7343F356EB3D1-R216-01"]
test_ids: ["TEST-F4A287E7343F356EB3D1-A2E94225D0","TEST-F4A287E7343F356EB3D1-82B97136A0","TEST-F4A287E7343F356EB3D1-F61641013B","TEST-F4A287E7343F356EB3D1-R153-01","TEST-F4A287E7343F356EB3D1-R153-02","TEST-F4A287E7343F356EB3D1-R164-01","TEST-F4A287E7343F356EB3D1-R186-01","TEST-F4A287E7343F356EB3D1-R188-01","TEST-F4A287E7343F356EB3D1-R192-01","TEST-F4A287E7343F356EB3D1-R194-01","TEST-F4A287E7343F356EB3D1-R215-01","TEST-F4A287E7343F356EB3D1-R216-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "5663006c1b0fb152aee432ffe83403be3b514cffb0a4d572c727d73b48b27868"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "90ea5a2e38a87dc61c3cc06be696b936a7f0fad4b6dc1c0cff95349fec03a6ae"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F4A287E7343F356EB3D1-813FFB0E44","REQ-F4A287E7343F356EB3D1-6D2BA34116"],"dependency":["TEST-F4A287E7343F356EB3D1-F61641013B"],"verification":["TEST-F4A287E7343F356EB3D1-F61641013B"]}}
paired_requirement_tests: [{"requirement":"REQ-F4A287E7343F356EB3D1-R153-01","test":"TEST-F4A287E7343F356EB3D1-R153-01","status":"NotRun"},{"requirement":"REQ-F4A287E7343F356EB3D1-R153-02","test":"TEST-F4A287E7343F356EB3D1-R153-02","status":"NotRun"},{"requirement":"REQ-F4A287E7343F356EB3D1-R164-01","test":"TEST-F4A287E7343F356EB3D1-R164-01","status":"NotRun"},{"requirement":"REQ-F4A287E7343F356EB3D1-R186-01","test":"TEST-F4A287E7343F356EB3D1-R186-01","status":"NotRun"},{"requirement":"REQ-F4A287E7343F356EB3D1-R188-01","test":"TEST-F4A287E7343F356EB3D1-R188-01","status":"NotRun"},{"requirement":"REQ-F4A287E7343F356EB3D1-R192-01","test":"TEST-F4A287E7343F356EB3D1-R192-01","status":"NotRun"},{"requirement":"REQ-F4A287E7343F356EB3D1-R194-01","test":"TEST-F4A287E7343F356EB3D1-R194-01","status":"NotRun"},{"requirement":"REQ-F4A287E7343F356EB3D1-R215-01","test":"TEST-F4A287E7343F356EB3D1-R215-01","status":"Pass"},{"requirement":"REQ-F4A287E7343F356EB3D1-R216-01","test":"TEST-F4A287E7343F356EB3D1-R216-01","status":"Pass"}]
approved_design_scopes: ["Q0-ORDER1: D4 scoped; runtime NotRun"]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r215_evidence: {"scope":"independent private Q0 structural source fixture; no active Query package","status":"Pass","live_Q0_runtime":"NotRun","broader_maturity":"unchanged"}
r216_evidence: {"scope":"explicit local q0-reference selected source","status":"Pass","broader_maturity":"unchanged"}
---

# Rust contract: crates/samueldb-query/src/physical_plan.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/physical_plan.rs` · **Owner:** [query authority](../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../docs/implementation/features/F17.md), [F59](../../../docs/implementation/features/F59.md), [F62](../../../docs/implementation/features/F62.md), [F66](../../../docs/implementation/features/F66.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed logical plan and qualified provider/operator evidence → executable operator graph and declared terminal semantics.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Select reference or optimized operators only under compatible comparison, snapshot, exactness and authorization, with explicit ownership of pins and spill.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Replan with a qualified reference only when semantics survive, otherwise refuse before reporting complete output.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Force an unavailable index generation and verify exact reference output parity or explicit error without normal completion.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Complete federated observations (R074)

If remote equivalence or allowed capability changes mid-read, close/discard, do not transparently broaden scan. A separate attempt may use same source cut only with independently admitted exact endpoint, allowed fields/operator and new budget. A narrow authorization does not grant full-scan or alternate credential forwarding.

## Exact binary SQL set operations (R077)

Reference groups full authorized operand streams under checked bounds. Hash/sort/spill must preserve each role count, exact canonical representatives and complete failure coverage. Never omit right verification for a seemingly empty or nonmatching left input.

## Query semantics and completion (R080)

Record each input role, qualified schema and exact completion proof per edge. If required right completion is missing from INTERSECT, an empty provisional result is not successful. Logical duplicates are not physical retransmissions.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AuthorizedBoundPlan, AttemptCut and provider witnesses; output eligible immutable stage graph without new authority. For each node compare exact semantic and scope/coverage basis, then retain fallback edge only for separately admitted same-cut execution before ordinary release. Drop mismatched acquired handles first. Fixture: candidate superset plus exact residual and evidence may serve safely; a cheap remote filter with false-negative potential cannot.

## Paired interface R089 · Q07

[Integration rule Q07](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q07) · [Counterpart](../../../crates/samueldb-index-api/src/index_error.contract.md).

Q07 · Consumer of index_error. Treat typed ineligibility as a prepublication plan decision, not a successful result. Close/retain the exact old lease per returned ownership status, then independently recheck reference alternative at original cut. Fixture: loss of final index page can lead to an authorized same-cut lookup or explicit refusal; never a fabricated empty answer or a latest-snapshot retry.

## Implementation acceptance R096-QUERY-09

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C09 expected role cannot migrate. Two optional federated read inputs have same schema but authenticated roles L and R at different source cuts; an eligible plan with complete proofs preserves both roles and non-global consistency class. Substitute L proof to satisfy R using same shape and values; refuse rather than merge. Keep plan fingerprint and role/cut proofs; drop stage handles without broadening outbound requests.

## End-to-end schedule R098-Q05-3

[Implementation schedule Q05](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q05) · [Step 1](../../../crates/samueldb-query/src/federation.contract.md#end-to-end-schedule-r098-q05-1) · [Step 2](../../../crates/samueldb-query/src/execution/distributed.contract.md#end-to-end-schedule-r098-q05-2). Documentary acceptance only; not executed.

Q05/3 no weakening on loss. Only release composed result through selected exact coverage/profile gate after Q05 proof. Lost source witness requires refusal or a separately authorized complete same-cut plan before any ordinary output; never fetch extra data/alternative endpoint under old egress scope. Observation evidence labels first run per-source and complete, control incomplete/refused without dropped-source success.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Record selected stage graph, expected independently scoped source roles and cuts, required terminal proofs and reference alternative basis. Compare qualified per-source results by independent concatenation only when both A and B cover certify completion. Missing source must not broaden outbound predicate/fields or invent current snapshot; scope widening, global label or completed partial result blocks signoff.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Construct scoped physical variants from immutable typed UIR, admitted resource estimates and index-api candidate/evidence ports. The authorized reference remains separately available where admitted; make no direct connection to storage engines, scheduler globals or provider import. Acquire actual execution leases at run admission, not template build. Missing same-cut coverage/equivalence refuses the candidate; it cannot change result semantics or rebase to latest.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

An eligible exact private graph can retain same-cut provider/refinement path only with all role/scoped proof clauses. On stale generation or incompatible comparator, detach tentative provider lease and re-evaluate already authorized original-cut reference before ordinary release. Retry cannot switch to a broader connector scan, rebase snapshot or substitute approximation; if no qualified route remains, return explicit refusal and retire private outputs.

## Master clause reconciliation R119 M17-026

[Pinned master clause M17-026](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L941-L941) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m17-026). Reviewed-partial; design only, runtime NotRun.

A safe plan explicitly sequences scoped input admission, private stage ownership, mandatory role/cut coverage and downstream release. Retrying by reference requires valid same-cut authorization and independent coverage; existence of reference code does not grant a source lease. No candidate failure may silently change the requested operation contract or source authority.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later query plan variants only after independently qualified UIR and actual selected profile, original cut/scope, candidate coverage and alternative proof. G1-V reference owner doesn't require plans for joins/distribution or approximate operators. While gated no guessed plan execution, new read cut or broad connector access; in eligible later profile retain admitted same-cut reference or explicit refusal.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Construct bounded physical alternatives through permitted model/index-api/transaction/resource and security interfaces; injected providers supply actual capabilities without linking concrete engines. Query plans choose eligible operators, not wider egress/scope, and do not encode a live provider lease into cached template. Unqualified proof fails before execution or routes independently eligible same-cut reference, never latest or approximate fallback.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Use optional composed plan with expected source roles A at a and B at b, A one approved row x and B fully verified empty; independent proof-role matrix allows per-source result [x] only with both roles covered. In control substitute duplicate A or stale B proof despite matching projected shape; no successful completion or broader outbound request. Keep ordered graph/role manifest, selected eligibility, result class and actual owned handle disposal without claiming cross-source global cut.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | L33: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L75: Failure decisions R114 | Review section |
| Serialization | L97: literal candidate | Review context |
| Compatibility | L87: Release qualification relevance R126 | Review section |
| Observability | L63: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F4A287E7343F356EB3D1-813FFB0E44 | 12 | requirement_group |
| REQ-F4A287E7343F356EB3D1-6D2BA34116 | 17 | requirement_group |
| TEST-F4A287E7343F356EB3D1-A2E94225D0 | 22 | evidence_group |
| TEST-F4A287E7343F356EB3D1-82B97136A0 | 63 | evidence_group |
| TEST-F4A287E7343F356EB3D1-F61641013B | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R086; L44: Input AuthorizedBoundPlan, AttemptCut and provider witnesses; output eligible immutable stage graph without new authority. For each node compare exact semantic and scope/coverage basis, then retain fallback edge only for separately admitted same-cut execution before ordinary release. Drop mismatched acquired handles first. Fixture: candidate superset plus exact residual and evidence may serve safely; a cheap remote filter with false-negative potential cannot. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Select reference or optimized operators only under compatible comparison, snapshot, exactness and authorization, with explicit ownership of pins and spill.; existing IDs REQ-F4A287E7343F356EB3D1-813FFB0E44, REQ-F4A287E7343F356EB3D1-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R128; L98: Construct bounded physical alternatives through permitted model/index-api/transaction/resource and security interfaces; injected providers supply actual capabilities without linking concrete engines. Query plans choose eligible operators, not wider egress/scope, and do not encode a live provider lease into cached template. Unqualified proof fails before execution or routes independently eligible same-cut reference, never latest or approximate fallback.; existing IDs TEST-F4A287E7343F356EB3D1-F61641013B | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R114; L80: An eligible exact private graph can retain same-cut provider/refinement path only with all role/scoped proof clauses. On stale generation or incompatible comparator, detach tentative provider lease and re-evaluate already authorized original-cut reference before ordinary release. Retry cannot switch to a broader connector scan, rebase snapshot or substitute approximation; if no qualified route remains, return explicit refusal and retire private outputs. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R134; L104: Use optional composed plan with expected source roles A at a and B at b, A one approved row x and B fully verified empty; independent proof-role matrix allows per-source result [x] only with both roles covered. In control substitute duplicate A or stale B proof despite matching projected shape; no successful completion or broader outbound request. Keep ordered graph/role manifest, selected eligibility, result class and actual owned handle disposal without claiming cross-source global cut.; existing IDs TEST-F4A287E7343F356EB3D1-F61641013B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F4A287E7343F356EB3D1-813FFB0E44, REQ-F4A287E7343F356EB3D1-6D2BA34116 and existing verification identifiers TEST-F4A287E7343F356EB3D1-F61641013B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bound typed logical plan and qualified operator/provider evidence → executable scoped graph.

Controlling and related design paths: [query.md](../../../docs/implementation/crates/query.md) · [logical_plan.contract.md](logical_plan.contract.md) · [plan_selection.contract.md](optimizer/plan_selection.contract.md) · [spill.contract.md](execution/spill.contract.md).

### Normative behaviour and paired acceptance

**REQ-F4A287E7343F356EB3D1-R153-01.** MUST preserve logical exactness, comparator, snapshot and authorization through provider selection

**TEST-F4A287E7343F356EB3D1-R153-01 (NotRun; verifies REQ-F4A287E7343F356EB3D1-R153-01).** NotRun: Suggest provider with same projection but mismatched cut; assert candidate excluded and no executable graph from it.

**REQ-F4A287E7343F356EB3D1-R153-02.** MUST retain explicit pin and spill ownership, refuse normal completion when no qualified plan remains

**TEST-F4A287E7343F356EB3D1-R153-02 (NotRun; verifies REQ-F4A287E7343F356EB3D1-R153-02).** NotRun: Exhaust eligible spill reservation and remove qualified reference path; assert typed plan refusal rather than unowned spill/materialization.

### Applicability and remaining decisions

Physical operator graph ownership; not final publication or provider activation.

**Open before D4:** Actual lease/reservation and logical equivalence checks remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Applies only to the selected first G1-V Rust typed one-relation read candidate; no other language/optimizer, format, graph or execution-path semantics are activated.

Controlling design references: [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [347-r051-query-engine-contract.md](../../../docs/implementation/347-r051-query-engine-contract.md) · [357-r053-query-depth-contract.md](../../../docs/implementation/357-r053-query-depth-contract.md).

**REQ-F4A287E7343F356EB3D1-R164-01.** Physical selection MUST choose fully qualified reference scan unless preflight independently proves exact index ownership, scope/root/comparer generation, complete candidates, authoritative recheck, deterministic reference order and no loss of reachable failures. A fallback is a separate pre-execution admission with its own grant; after read/evaluation begins never restart or blend outputs from another candidate.

**TEST-F4A287E7343F356EB3D1-R164-01 (NotRun; verifies REQ-F4A287E7343F356EB3D1-R164-01).** NotRun: Offer a stale generation index and a valid reference grant: only reference may start. Then inject index-path read failure after an approved path begins: report failure, no reference retry or complete output.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 186 — Proposed Q0-ORDER1 exact local ranking

The isolated candidate reference plan is original full scan → existing filter → private exact key and projection staging → ordered permutation → complete projected output → Core finish. Filtered encounters assign the private ordinal in observed primary order. No index shortcut, limit pushdown, local spill, parallel merge, or planner substitution belongs to this cell. Confirm complete original scanning and drain, then use only checked bounded owned buffers under resource authority.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [logical_plan.contract.md](logical_plan.contract.md) · [sort.contract.md](execution/sort.contract.md) · [executor.contract.md](execution/executor.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-F4A287E7343F356EB3D1-R186-01.** The reference physical plan MUST retain its full original coverage requirement, including when some prefix already determines displayed rows.

**TEST-F4A287E7343F356EB3D1-R186-01 (NotRun; verifies REQ-F4A287E7343F356EB3D1-R186-01).** O-03: cancel at the last source read after a sortable prefix; no success, no replacement cursor, no output.


## Revision 188 — Proposed Q0-ORDER1 bounded permutation and evidence

In the proposed reference cell, freeze the accepted occurrence count only at actual closed source proof after filter semantics. Establish N=0/1 as exact rather than estimated cases. The two-buffer reference route of sort.contract is the only selected algorithm for N>=2; a cost prediction, index order or already monotonic prefix cannot replace it. Output is prepared only after final complete permutation; no public continuation, limit or early-stop.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [sort.contract.md](execution/sort.contract.md) · [plan_selection.contract.md](optimizer/plan_selection.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-F4A287E7343F356EB3D1-R188-01.** The candidate plan MUST use the same reference sequence for every eligible nontrivial input, including already sorted data and odd-length runs.

**TEST-F4A287E7343F356EB3D1-R188-01 (NotRun; verifies REQ-F4A287E7343F356EB3D1-R188-01).** O-20 and O-21: empty/singleton require source closure; seven already-ordered rows still fund all required reference passes.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

The approved Q0-ORDER1 cell reuses this existing selected source role under the original Q0 typed local boundary plus its specific Rev186–191 obligations where applicable. No change to the earlier qualified profiles, role dependencies or ownership. Review applies to this narrow ordered cell only; actual source/graph and runtime evidence NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [sort.contract.md](execution/sort.contract.md).

**REQ-F4A287E7343F356EB3D1-R192-01.** The selected source role MUST preserve its approved Q0-ORDER1 scope without changing independent baseline behavior.

**TEST-F4A287E7343F356EB3D1-R192-01 (NotRun; verifies REQ-F4A287E7343F356EB3D1-R192-01).** O-56: review selected source role against Doc361 and manifest; wider behavior or a hidden unapproved path fails scoped qualification, even when expected ordered rows agree.


## Revision 194 — Scoped design closure

K1 does not choose physical alternative; qualified native point path only, no optimization/index/provider fallback.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [validation.contract.md](validation.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-F4A287E7343F356EB3D1-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-F4A287E7343F356EB3D1-R194-01 (NotRun; verifies REQ-F4A287E7343F356EB3D1-R194-01).** Only range provider available cannot qualify K1.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## R215 — Independent private Q0 source candidate

**REQ-F4A287E7343F356EB3D1-R215-01.** Select only a structural reference plan containing the original logical plan, with no index selection/fallback, source access or current authorization. Selection must not alter primary field, predicate or projection order.

**TEST-F4A287E7343F356EB3D1-R215-01 (Pass; verifies REQ-F4A287E7343F356EB3D1-R215-01).** Observed in the independent Rust test harness against the exact Rev214 owner libraries: original_layout_frozen_roles_reference_filter_then_projection. Wrapped reference plan retains exact layout identity and ordered projection before private filter/project; no provider call performed.

This is evidence for the stated local structural/evaluation helper only, not a live Q0 read, policy or attempt admission, complete result publication, runtime qualification, provider readiness, or a new build/profile selection. Existing document-level NotRun, historical requirements and outstanding gates remain unchanged. The private candidate source and its associated contract are colocated; the separate scratch test harness is not part of the repository source graph.


## R216 — Owner-approved immutable local Q0 static binding

**REQ-F4A287E7343F356EB3D1-R216-01.** The selected owner-static evaluator uses reference-only logical plan lowering. No optional index or fallback after current read start; original owner scanner controls ordered exact input coverage.

**TEST-F4A287E7343F356EB3D1-R216-01 (Pass; verifies REQ-F4A287E7343F356EB3D1-R216-01).** Observed host q0_real_owner_exact_order_pinned_cut_and_independent_charged_attempts and fault actual_q0_close_wins_after_prepared_scan_drain_before_final_transfer / actual_q0_clock_unavailable_after_prepared_scan_drain_before_final_transfer. The selected reference scan retains original ordering; when close or clock denial wins after drain there is no staged-prefix result published. No indexed fallback enabled.

The exact static evaluator design was owner approved; document-level historical statuses and unsupported optional profiles remain unchanged. No release, hosted CI or global runtime qualification follows merely from selected local build.
