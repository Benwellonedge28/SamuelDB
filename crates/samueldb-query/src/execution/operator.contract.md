---
document_id: "SDB-DOC-86DC509C2D02EB513864"
title: "Rust contract: crates/samueldb-query/src/execution/operator.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 216
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/operator.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/operator.contract.md"
implementation_path: "crates/samueldb-query/src/execution/operator.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-86DC509C2D02EB513864-813FFB0E44","REQ-86DC509C2D02EB513864-6D2BA34116","REQ-86DC509C2D02EB513864-R153-01","REQ-86DC509C2D02EB513864-R153-02","REQ-86DC509C2D02EB513864-R164-01","REQ-86DC509C2D02EB513864-R170-01","REQ-86DC509C2D02EB513864-R171-01","REQ-86DC509C2D02EB513864-R172-01","REQ-86DC509C2D02EB513864-R192-01","REQ-86DC509C2D02EB513864-R194-01","REQ-86DC509C2D02EB513864-R215-01","REQ-86DC509C2D02EB513864-R216-01"]
test_ids: ["TEST-86DC509C2D02EB513864-A2E94225D0","TEST-86DC509C2D02EB513864-E3641F06A0","TEST-86DC509C2D02EB513864-765BC025D7","TEST-86DC509C2D02EB513864-R153-01","TEST-86DC509C2D02EB513864-R153-02","TEST-86DC509C2D02EB513864-R164-01","TEST-86DC509C2D02EB513864-R170-01","TEST-86DC509C2D02EB513864-R171-01","TEST-86DC509C2D02EB513864-R172-01","TEST-86DC509C2D02EB513864-R192-01","TEST-86DC509C2D02EB513864-R194-01","TEST-86DC509C2D02EB513864-R215-01","TEST-86DC509C2D02EB513864-R216-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "07e2d122c029199eff22d852502ec76e24282af1cf9d07657ae5e31464cc3f6b"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4d5f5b638e1d853eb293c1f6a4c8878b9124ecb959ea1cace097df4d0afd6145"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-86DC509C2D02EB513864-813FFB0E44","REQ-86DC509C2D02EB513864-6D2BA34116"],"dependency":["TEST-86DC509C2D02EB513864-765BC025D7"],"verification":["TEST-86DC509C2D02EB513864-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-86DC509C2D02EB513864-R153-01","test":"TEST-86DC509C2D02EB513864-R153-01","status":"NotRun"},{"requirement":"REQ-86DC509C2D02EB513864-R153-02","test":"TEST-86DC509C2D02EB513864-R153-02","status":"NotRun"},{"requirement":"REQ-86DC509C2D02EB513864-R164-01","test":"TEST-86DC509C2D02EB513864-R164-01","status":"NotRun"},{"requirement":"REQ-86DC509C2D02EB513864-R170-01","test":"TEST-86DC509C2D02EB513864-R170-01","status":"NotRun"},{"requirement":"REQ-86DC509C2D02EB513864-R171-01","test":"TEST-86DC509C2D02EB513864-R171-01","status":"NotRun"},{"requirement":"REQ-86DC509C2D02EB513864-R172-01","test":"TEST-86DC509C2D02EB513864-R172-01","status":"NotRun"},{"requirement":"REQ-86DC509C2D02EB513864-R192-01","test":"TEST-86DC509C2D02EB513864-R192-01","status":"NotRun"},{"requirement":"REQ-86DC509C2D02EB513864-R194-01","test":"TEST-86DC509C2D02EB513864-R194-01","status":"NotRun"},{"requirement":"REQ-86DC509C2D02EB513864-R215-01","test":"TEST-86DC509C2D02EB513864-R215-01","status":"Pass"},{"requirement":"REQ-86DC509C2D02EB513864-R216-01","test":"TEST-86DC509C2D02EB513864-R216-01","status":"Pass"}]
approved_design_scopes: ["Q0-ORDER1: D4 scoped; runtime NotRun"]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r215_evidence: {"scope":"independent private Q0 structural source fixture; no active Query package","status":"Pass","live_Q0_runtime":"NotRun","broader_maturity":"unchanged"}
r216_evidence: {"scope":"explicit local q0-reference selected source","status":"Pass","broader_maturity":"unchanged"}
---

# Rust contract: crates/samueldb-query/src/execution/operator.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/execution/operator.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../docs/implementation/features/F17.md), [F59](../../../../docs/implementation/features/F59.md), [F62](../../../../docs/implementation/features/F62.md), [F66](../../../../docs/implementation/features/F66.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Qualified operator contract, pinned input evidence and bounded attempt authority → private stage result, completion or failure.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate profile, scope, comparator and required evidence; delegated operator type controls semantics and does not own publication authority.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported for incompatible operator/version, typed terminal failure on bounds

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compare reference and optimized cases with hidden rows and cancellation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Query semantics and completion (R080)

Distinguish mandatory input failure and verified exhaustion under immutable admission. A pending required producer cannot be silently marked EOF after a consumer reaches LIMIT; publication depends on the operator's qualified completion rule.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AttemptGeneration, frozen operator contract and qualified port set; output a private typed stage with distinct completion or failure. Match profile/scope first; then reserve required inputs and output envelope, run only admitted operator, and send completion to owner for final release. Never deduce EOF from worker-channel shutdown. Fixture: successful zero-row stage with verified cover can seal; losing worker output after a tentative full LIMIT cannot.

## Paired interface R091 · J09

[Integration rule J09](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j09) · [Counterpart](../../../../crates/samueldb-query/src/cancellation.contract.md).

J09 consumer of cancellation owner control. Observe cancellation at bounded safe points and release private output and reservations through exact work-generation owner after quiescence; publish only if final gate admits. Fixture: cancel-first discards private completed buffer; candidate cancellation cannot revoke previously admitted output or treat unfinished I/O as a successful drain.

## Implementation acceptance R097-QUERY-13

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D13 boundary fails before publication. Execute admitted exact private operator using expected generation, then alternate deterministic completion/cancel order at gate. Complete-first may admit exactly one immutable prepared envelope; cancel-first discards output, owns drain and cannot refund held I/O charge early. Test stale stop from prior generation has no effect on either schedule. Capture stage generation, publication disposition and actual release evidence separately.

## End-to-end schedule R098-Q04-3

[Implementation schedule Q04](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q04) · [Step 1](../../../../crates/samueldb-query/src/execution/pipeline.contract.md#end-to-end-schedule-r098-q04-1) · [Step 2](../../../../crates/samueldb-query/src/execution/join.contract.md#end-to-end-schedule-r098-q04-2). Documentary acceptance only; not executed.

Q04/3 release evidence. Validate exact join attempt generation, role closure and live release grant before publishing complete bounded output. Control interrupt after L1 hit, before proof closure: cancel/drain, no complete result or partial success. Positive publication records projected occurrence count 1 and completed role set, without disclosing policy-hidden join inputs.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For bounded JPAR private attempt record generation, validated role closure, release state and returned child leases. Independent event schedule allows authenticated complete authorized attempt once; interrupt after first private pair but before required closure, expect no ordinary completion. Accepting tentative prefix, cross-generation worker result, or refund before quiescence blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Use a fully bound operator contract, qualified role cover and caller-owned cut/runtime grants; reserve private intermediate state under engine-owned attempt before executing declared semantics. Return staged typed result or failure only to owning executor/publication boundary. Unsupported approximation or mismatched scope/role rejects stage rather than reinterpreting that class; operator cannot open new data source, refund active leases or publish partial output.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Matching attempt/role with complete required proofs may submit immutable bounded envelope to owner gate. If cancellation wins before gate, or mandatory evidence belongs to different generation, discard private outcome and drain matching work without refunding live buffers/I/O. An already admitted envelope isn't recalled. Retry only fresh admitted same-cut operation under valid rights; no cross-attempt completion reuse or hiding uncertainty in a success marker.

## Master clause reconciliation R121 M08-052

[Pinned master clause M08-052](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L350-L350) · [Reconciliation register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#m08-052). Reviewed-partial; design only, runtime NotRun.

An optional type-specific operator must freeze exact descriptor revision, effect/equality/output roles and qualified resource contract at admission, before accepting work from a provider. A registered type or parseable syntax alone cannot make optional operation executable. Unknown semantics or failed mandatory coverage leaves private scoped refusal; do not dispatch via a similarly shaped base operator or emit tentative bounded data as ordinary success.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later planned query operator execution with per-profile verified semantic/authority handoff. G1-V primary-key APIs aren't general operator runtime. Block release without scoped admission, exact proof completion, bounded shutdown and live gate ownership. Until independently qualified no operator pipeline, ANN substitution, ignored stale scope or completed prefix; capability of one operator does not enable its unstaged combinations.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume bound immutable stage semantics, scoped resource and comparator/authority from allowed query inputs; handler cannot fetch newer schema, switch provider or publish to transport directly. Private stage outcome and verified completion hand off to executor and scoped gate. Invalid role, stale cut or closed channel without proof refuses result and stops owned work; cannot repair by using provider default or implicit empty.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

In bounded LEFT JPAR1 fixture, interrupt after staged L1 pair but before matching right terminal and final gate. Independent plan role oracle labels incomplete, no complete private-to-visible transfer; matching terminal and valid gate produces expected single authorized pair. Retain attempt/cut/gate/disposal timeline and ensure no publication from stale worker token or implicit result cap.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L47: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-86DC509C2D02EB513864-813FFB0E44 | 12 | requirement_group |
| REQ-86DC509C2D02EB513864-6D2BA34116 | 17 | requirement_group |
| TEST-86DC509C2D02EB513864-A2E94225D0 | 22 | evidence_group |
| TEST-86DC509C2D02EB513864-E3641F06A0 | 55 | evidence_group |
| TEST-86DC509C2D02EB513864-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R086; L36: Input AttemptGeneration, frozen operator contract and qualified port set; output a private typed stage with distinct completion or failure. Match profile/scope first; then reserve required inputs and output envelope, run only admitted operator, and send completion to owner for final release. Never deduce EOF from worker-channel shutdown. Fixture: successful zero-row stage with verified cover can seal; losing worker output after a tentative full LIMIT cannot. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate profile, scope, comparator and required evidence; delegated operator type controls semantics and does not own publication authority.; existing IDs REQ-86DC509C2D02EB513864-813FFB0E44, REQ-86DC509C2D02EB513864-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Consume bound immutable stage semantics, scoped resource and comparator/authority from allowed query inputs; handler cannot fetch newer schema, switch provider or publish to transport directly. Private stage outcome and verified completion hand off to executor and scoped gate. Invalid role, stale cut or closed channel without proof refuses result and stops owned work; cannot repair by using provider default or implicit empty.; existing IDs TEST-86DC509C2D02EB513864-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Matching attempt/role with complete required proofs may submit immutable bounded envelope to owner gate. If cancellation wins before gate, or mandatory evidence belongs to different generation, discard private outcome and drain matching work without refunding live buffers/I/O. An already admitted envelope isn't recalled. Retry only fresh admitted same-cut operation under valid rights; no cross-attempt completion reuse or hiding uncertainty in a success marker. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: In bounded LEFT JPAR1 fixture, interrupt after staged L1 pair but before matching right terminal and final gate. Independent plan role oracle labels incomplete, no complete private-to-visible transfer; matching terminal and valid gate produces expected single authorized pair. Retain attempt/cut/gate/disposal timeline and ensure no publication from stale worker token or implicit result cap.; existing IDs TEST-86DC509C2D02EB513864-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-86DC509C2D02EB513864-813FFB0E44, REQ-86DC509C2D02EB513864-6D2BA34116 and existing verification identifiers TEST-86DC509C2D02EB513864-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Qualified operator and pinned bounded attempt evidence → private stage result/completion/failure.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [pipeline.contract.md](pipeline.contract.md) · [policy_barrier.contract.md](policy_barrier.contract.md).

### Normative behaviour and paired acceptance

**REQ-86DC509C2D02EB513864-R153-01.** MUST validate profile and comparator before operator admission

**TEST-86DC509C2D02EB513864-R153-01 (NotRun; verifies REQ-86DC509C2D02EB513864-R153-01).** NotRun: Submit exact-sort operator request with mismatched comparison domain; verify refusal before invoking child stage.

**REQ-86DC509C2D02EB513864-R153-02.** MUST keep private stage output separate from release authority

**TEST-86DC509C2D02EB513864-R153-02 (NotRun; verifies REQ-86DC509C2D02EB513864-R153-02).** NotRun: Produce a valid batch then revoke before publication; verify operator cannot bypass live gate or claim delivered bytes.

### Applicability and remaining decisions

Common execution operator seam, not semantics of each individual operator or policy publication authority.

**Open before D4:** Actual delegation and ownership of work reservations remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Narrow candidate stages: one owner-ordered reference scan, barrier, optional admitted predicate, and exact projection. Stage accepts borrowed qualified row and schema coordinates under attempt identity, produces held/drop disposition plus row or typed failure; it does not mint snapshot/economic authority. Preserve exact primary-key order, no implicit coercion, full row copy or unqualified reorder.

Controlling design references: [347-r051-query-engine-contract.md](../../../../docs/implementation/347-r051-query-engine-contract.md) · [357-r053-query-depth-contract.md](../../../../docs/implementation/357-r053-query-depth-contract.md) · [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [policy_barrier.contract.md](policy_barrier.contract.md).

**REQ-86DC509C2D02EB513864-R164-01.** Operator dispatch MUST preflight declared stage/type/field/evidence compatibility, then advance only from each qualified prior stage and transfer retained output under charged ownership.

**TEST-86DC509C2D02EB513864-R164-01 (NotRun; verifies REQ-86DC509C2D02EB513864-R164-01).** NotRun: Use an authorized scanned row with projected Blob field not admitted by requested scope; reject before that field is inspected for projection. Unsupported operator selected at admission never scans.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 170 — SQL-J1 local exact reference join handoff

Local join stage is admitted separately from Q0. Uses role-tagged owners of exact PK/reference cursors and immutable predicates; no generic optimizer rewrite, alternate plan or result-only qualified value replacement.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [join.contract.md](join.contract.md).

**REQ-86DC509C2D02EB513864-R170-01.** Admission MUST refuse unsupported join kind, type equality mismatch or unavailable typed stage before opening either child cursor.

**TEST-86DC509C2D02EB513864-R170-01 (NotRun; verifies REQ-86DC509C2D02EB513864-R170-01).** NotRun: Submit OUTER FULL or exact-looking Integer versus Decimal equijoin; both refuse with zero scans. INNER exact same-domain and LEFT remain candidate admitted separately.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Only one relation and a finite operator algebra COUNT(*)/COUNT(bound field)/SUM(bound Integer field), ordered specs and no mixed raw field output. The leaf inherits existing owner reference scan, barrier, bounded executor/pipeline; no new stage modules except existing aggregation.rs. Comparator, policy and resource owners unchanged; direct count of descriptor metadata never substitutes for scan.

Controlling design references: [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [347-r051-query-engine-contract.md](../../../../docs/implementation/347-r051-query-engine-contract.md) · [aggregation.contract.md](aggregation.contract.md).

**REQ-86DC509C2D02EB513864-R171-01.** Operator admission MUST reject unsupported aggregate or field type, extra input relation, filter or grouping before scan and preserve repeated requested result slots without accidental de-duplication.

**TEST-86DC509C2D02EB513864-R171-01 (NotRun; verifies REQ-86DC509C2D02EB513864-R171-01).** NotRun: Request SUM(Decimal), DISTINCT count, zero spec list or WHERE: refuse before any scan; ask for COUNT(*) twice and return two ordered count slots from same one scan.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Finite independently selected GROUP0: exact one nullable Integer group field, nonempty ordered reducer list of CountRows, CountField, SumInteger. Group-key (not stored row) role preserves Null-last. Same field may participate in multiple reducers without combining requested slots. No raw fields, conversion comparator, HAVING, filter, extra grouping, join or order clause.

Controlling design references: [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [comparison.contract.md](../../../samueldb-numeric/src/comparison.contract.md) · [aggregation.contract.md](aggregation.contract.md).

**REQ-86DC509C2D02EB513864-R172-01.** Operator MUST validate exact group field and reducer inputs (including CountRows cardinality role) before opening scan, retaining one reference-only stage.

**TEST-86DC509C2D02EB513864-R172-01 (NotRun; verifies REQ-86DC509C2D02EB513864-R172-01).** NotRun: Ask for two grouping fields, Decimal grouping field, nullable Text allowed only as CountField operand, or explicit ORDER BY already matching output. First two and order refuse; Text CountField remains valid when grouped by one nullable Integer.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

The approved Q0-ORDER1 cell reuses this existing selected source role under the original Q0 typed local boundary plus its specific Rev186–191 obligations where applicable. No change to the earlier qualified profiles, role dependencies or ownership. Review applies to this narrow ordered cell only; actual source/graph and runtime evidence NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [sort.contract.md](sort.contract.md).

**REQ-86DC509C2D02EB513864-R192-01.** The selected source role MUST preserve its approved Q0-ORDER1 scope without changing independent baseline behavior.

**TEST-86DC509C2D02EB513864-R192-01 (NotRun; verifies REQ-86DC509C2D02EB513864-R192-01).** O-56: review selected source role against Doc361 and manifest; wider behavior or a hidden unapproved path fails scoped qualification, even when expected ordered rows agree.


## Revision 194 — Scoped design closure

No new query-owned operator/cursor or operator-originated absence; point proof arises only from Transaction.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [validation.contract.md](../validation.contract.md) · [database.contract.md](../../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [model.contract.md](../../../samueldb-model/src/model.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-86DC509C2D02EB513864-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-86DC509C2D02EB513864-R194-01 (NotRun; verifies REQ-86DC509C2D02EB513864-R194-01).** Synthetic operator absence cannot substitute for native proven NotFound.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## R215 — Independent private Q0 source candidate

**REQ-86DC509C2D02EB513864-R215-01.** Prepare ordered projection only from matching allowed cell identities and exact domains. Validate complete list and duplicates before copying; require same original ledger and budget all owned output backing. On failure dispose private partial copies; never expose rows, EOF, result or final authorization.

**TEST-86DC509C2D02EB513864-R215-01 (Pass; verifies REQ-86DC509C2D02EB513864-R215-01).** Observed in the independent Rust test harness against the exact Rev214 owner libraries: projection_exact_roles_and_resource_refusal; projection_second_copy_failure_refunds_all_private_backing; original_layout_frozen_roles_reference_filter_then_projection. Reordered/wrong, missing, null-for-nonnullable, foreign and duplicate inputs refuse. Exact separate allocated Text/Integer copies preserve canonical value and order. Bound admits outer slots and first copy but refuses second; after scope cleanup held quantities exactly restored, and independent sufficiently charged projection works.

This is evidence for the stated local structural/evaluation helper only, not a live Q0 read, policy or attempt admission, complete result publication, runtime qualification, provider readiness, or a new build/profile selection. Existing document-level NotRun, historical requirements and outstanding gates remain unchanged. The private candidate source and its associated contract are colocated; the separate scratch test harness is not part of the repository source graph.


## R216 — Owner-approved immutable local Q0 static binding

**REQ-86DC509C2D02EB513864-R216-01.** Validate exact requested ordered projection and cell domains before copying from owner-supplied authorized projected values. Copy charged values into original attempt grant descendants, no unrelated field. On partial copy failure release all nested scalar and outer row tickets by canonical Transaction helper.

**TEST-86DC509C2D02EB513864-R216-01 (Pass; verifies REQ-86DC509C2D02EB513864-R216-01).** execution::operator::tests::projected_nested_partial_copy_refusal_restores_original_ledger passed for outer capacity plus first child then insufficient second child, exact held restoration, and independent adequate copy.

The exact static evaluator design was owner approved; document-level historical statuses and unsupported optional profiles remain unchanged. No release, hosted CI or global runtime qualification follows merely from selected local build.
