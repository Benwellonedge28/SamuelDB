---
document_id: "SDB-DOC-59832AEE238FAADD2EC0"
title: "Contract: tests/integration/sparse_views_and_ocr_exports.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "tests/integration/sparse_views_and_ocr_exports.rs"
contract_level: 5
design_path: "tests/integration/sparse_views_and_ocr_exports.contract.md"
implementation_path: "tests/integration/sparse_views_and_ocr_exports.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-59832AEE238FAADD2EC0-R154-01","REQ-59832AEE238FAADD2EC0-R154-02","REQ-59832AEE238FAADD2EC0-R193-01","REQ-59832AEE238FAADD2EC0-R196-01","REQ-59832AEE238FAADD2EC0-R197-01"]
test_ids: ["TEST-59832AEE238FAADD2EC0-440AC05233","TEST-59832AEE238FAADD2EC0-134CFBC260","TEST-59832AEE238FAADD2EC0-6053FC4EE0","TEST-59832AEE238FAADD2EC0-R154-01","TEST-59832AEE238FAADD2EC0-R154-02","TEST-59832AEE238FAADD2EC0-R193-01","TEST-59832AEE238FAADD2EC0-R196-01","TEST-59832AEE238FAADD2EC0-R197-01"]
referenced_requirement_ids: ["P039","P040","P091","P099"]
prior_document_sha256: "50a84492b2270b94f2039b4450edc6c827f82068ea51c75cd966da0776907838"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "806504623fc29325b5624dc355b84e4cefd174d4c22eecd1bf0dae914ee71046"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-59832AEE238FAADD2EC0-6053FC4EE0"],"verification":["TEST-59832AEE238FAADD2EC0-6053FC4EE0"]}}
paired_requirement_tests: [{"requirement":"REQ-59832AEE238FAADD2EC0-R154-01","test":"TEST-59832AEE238FAADD2EC0-R154-01","status":"NotRun"},{"requirement":"REQ-59832AEE238FAADD2EC0-R154-02","test":"TEST-59832AEE238FAADD2EC0-R154-02","status":"NotRun"},{"requirement":"REQ-59832AEE238FAADD2EC0-R193-01","test":"TEST-59832AEE238FAADD2EC0-R193-01","status":"NotRun"},{"requirement":"REQ-59832AEE238FAADD2EC0-R196-01","test":"TEST-59832AEE238FAADD2EC0-R196-01","status":"NotRun"},{"requirement":"REQ-59832AEE238FAADD2EC0-R197-01","test":"TEST-59832AEE238FAADD2EC0-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"P039/P040/P091 sparse tensor, materialized view and OCR export evidence."}
r196_review: {"disposition":"Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun","remaining_gate":"columnar materialized views and OCR export evidence held."}
approved_design_scopes: ["VERIFY-SPARSE_VIEWS_AND_OCR_EXPORTS: D4 scoped; runtime NotRun"]
---

# Contract: tests/integration/sparse_views_and_ocr_exports.rs

**Proposed test source, design only.** Owner: testkit. [P039](../../docs/implementation/255-p039-coo-sparse-tensor.md) · [P040](../../docs/implementation/256-p040-columnar-materialized-views.md) · [P091](../../docs/implementation/257-p091-ocr-export-evidence.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Exact-cut materialized view selection (R075)

W8 total 10 and W9 total 12. ExactAt(8) returns 10 via retained manifest or same-cut reference; if neither retained, refuse, never 12. Admit W8 then activate W9, retry stale predecessor CAS and revoke during W8 output: no mixed stripes, stale publish or post-revocation success.

## Sparse reshape by exact ordinal (R077)

Reshape [2,3]→[3,2] with fill 7, explicit (0,1)=0 and (1,2)=5. Expect (0,1)=0,(2,1)=5 and (1,0)=7. Missing source chunk refuses. [0,4]→[2,0] is valid empty, []↔[1] maps singleton, []→[0] refuses.

## Independent integration oracles (R082)

For sparse shape [2,2] with absent fill 7 and explicit zero at (1,0), export both semantic distinctions under authorized exact profile. Mark missing source coverage as failure even if an unrelated materialized view is current. OCR derived omission must be explicit, not represented as an empty but supposedly complete source.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M08-029](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-029), [M08-030](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-030), [M08-031](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-031), [M31-008](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-008).

For the sparse fixture, verify axes/order, exact declared fill and separately certified chunk coverage before marking an empty view exact. Check rank-two [0,2] vs scalar and a missing nonempty required chunk, with no invented zero when completeness fails. This comparison concerns tensor representation only and does not qualify OCR or a hardware executable path.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

For view grouping at W8, data groups are (A,7),(A,3),(B,2); expected A=10,B=2. At W9 move second A contribution to B and compare A=7,B=5 only at W9. Keeping W8 active alone never satisfies ExactAt(W9); with W9 backfill staged, deny final publication if base cut evidence changes. Emit group totals, exact requested/bound cuts, and authorized fallback or refusal.

## Paired interface R091 · L10

[Integration rule L10](../../docs/implementation/422-r091-paired-failure-and-release-review.md#l10) · [Counterpart](../../tests/integration/forecast_explain_rebuild.contract.md).

L10 view half: exact sum/count for the same W and W+1 inputs must be (9,3) and (12,3). An ExactAt(W) request with only W+1 active may use authorized same-cut reference or refuse, never return 12 as W. OCR export/custody remains separately qualified and unproved by view parity.

## Implementation acceptance R095-TESTS-23

[Evidence protocol and card register](../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B23 setup: eligible exact sparse shape [2,2], fill 7, explicit coordinate (1,1)=0. Stage export under qualified typed profile but lose required source chunk witness before final completeness. No successful complete sparse artifact even when element count equals expected manifest. Keep lineage pin until stage drain and distinguish required absence from explicit omission under separately authorized mode. Emit shape/explicit/fill or scoped incomplete.

## End-to-end schedule R100-V06-3

[Implementation schedule V06](../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v06) · [Step 1](../../tests/integration/forecast_explain_rebuild.contract.md#end-to-end-schedule-r100-v06-1) · [Step 2](../../tests/integration/adaptive_shadow_and_rollback.contract.md#end-to-end-schedule-r100-v06-2). Documentary acceptance only; not executed.

V06 independent observable: authorized view at exact W must return typed sum/count (15,3) or refuse when same-cut proof unavailable, not (18,3). Corresponding explicitly admitted forecast mean is 5, independently evidence-bound to W provenance. Distinguish serving an old exact retained manifest from silently changing cut; separate absence of source proof and public output count. OCR/export capabilities are not established. Scenario NotRun.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R100-V06-3 retain exact view target, independently frozen W and W+1 evidence, and requested-versus-published cut attribution. Compare (15,3) only at W, refuse unproved W rather than returning (18,3), and treat forecast mean 5 as separate admitted evidence. Missing source completeness or release attribution is Incomplete; this exact-view run cannot populate OCR/export qualification rows.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Separate optional runner prerequisites: samueldb-query/src/execution/incremental_view.rs for qualified exact view cut and samueldb-model/src/media/revision.rs for distinct approved OCR lineage. Build independent W/W+1 and approved derivative fixtures before respective query/export paths, then publish per-profile evidence to owners. One target's missing completeness or provenance hook blocks only that lane; no cross-proof substitution.

## Failure decisions R116

[Failure decisions and implementation gate](../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

R100-V06-3: typed exact-cut W view may emit (15,3) or refuse absent proof, never W+1 (18,3) in its place. Reached wrong-cut result or ordinary completion from partial stripes is Fail. Missing requested/bound cut, actual recipient or completeness proof is Incomplete. Preserve source/view version witnesses, release only isolated staging and rerun same-cut control; no inference of OCR capability.

## Master clause reconciliation R120 M46-005

[Pinned master clause M46-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2907-L2907) · [Reconciliation register](../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m46-005). Reviewed-partial; design only, runtime NotRun.

For an analytics candidate input to DuckDB comparison, use predeclared exact grouped sum/count from W with independent result witness, and record execution versus view materialization timing separately. Compare only equivalent admitted snapshot semantics, types, result multiplicity and scope; if one engine answers a prebuilt view and other rebuilds from source, use distinct labelled datasets/timing scopes, not a direct success-rate claim. OCR remains outside this analytical workload.

## Release qualification relevance R126

[Scoped implementation decision](../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Later separate exact sparse, exact-cut view and governed OCR/export profiles; query/model/governance owners qualify independent scoped evidence for each. Missing same-cut view proof refuses instead of later materialization, and missing derivative/export provenance refuses instead of exposing raw source or unexplained omissions. Requalify changed view/axis/processor/custody metadata; one eligible view/codec run never grants either export or OCR.

## Dependency and authority boundary R130

[Complete boundary register](../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

For exact view consume only admitted source-cut proof through samueldb-query/src/execution/incremental_view.rs; independently governed OCR/export evidence requires authorized lineage in samueldb-model/src/media/revision.rs. Test fixture cannot combine the two into a new authority or substitute a latest tile as exact historical proof. Missing coverage/slot/cut observer blocks relevant lane; neither valid view nor archive bytes qualifies derivative custody.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR24 fixture: at W grouped values A:[7,3], B:[2], exact sum/count A=(10,2),B=(2,1); W+1 moves 3 to B so A=(7,1),B=(5,2). ExactAt(W) returns W only or scoped refusal if unproved, never materialized W+1. Preserve admitted view/cut record and independent grouped oracle. OCR export lineage reviewed under separate profile, not inferred from view correctness. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L80: Dependency and authority boundary R130 | Review section |
| Does not own | L80: Dependency and authority boundary R130 | Review section |
| Requirements | L20: P099 · Contract-level requirement audit (R084) | Review section |
| Invariants | L10: literal candidate | Review context |
| Dependencies | L56: Build prerequisites and handoff R109 | Review section |
| Data model | L42: literal candidate | Review context |
| Interfaces | L1: Contract: tests/integration/sparse_views_and_ocr_exports.rs | Review section |
| Behaviour | L30: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/sparse_views_and_ocr_exports.rs | Review section |
| Concurrency | L72: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L42: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L62: Failure decisions R116 | Review section |
| Recovery | L62: Failure decisions R116 | Review section |
| Serialization | L78: literal candidate | Review context |
| Compatibility | L74: Release qualification relevance R126 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/sparse_views_and_ocr_exports.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L20: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-59832AEE238FAADD2EC0-440AC05233 | 5 | evidence_group |
| TEST-59832AEE238FAADD2EC0-134CFBC260 | 50 | evidence_group |
| TEST-59832AEE238FAADD2EC0-6053FC4EE0 | 86 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L27–32, Implementation handoff R086; L31: For view grouping at W8, data groups are (A,7),(A,3),(B,2); expected A=10,B=2. At W9 move second A contribution to B and compare A=7,B=5 only at W9. Keeping W8 active alone never satisfies ExactAt(W9); with W9 backfill staged, deny final publication if base cut evidence changes. Emit group totals, exact requested/bound cuts, and authorized fallback or refusal. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L81–86, Dependency and authority boundary R130; L85: For exact view consume only admitted source-cut proof through samueldb-query/src/execution/incremental_view.rs; independently governed OCR/export evidence requires authorized lineage in samueldb-model/src/media/revision.rs. Test fixture cannot combine the two into a new authority or substitute a latest tile as exact historical proof. Missing coverage/slot/cut observer blocks relevant lane; neither valid view nor archive bytes qualifies derivative custody.; existing IDs TEST-59832AEE238FAADD2EC0-6053FC4EE0 | Review applicability and completeness |
| Failure/recovery | L63–68, Failure decisions R116; L67: R100-V06-3: typed exact-cut W view may emit (15,3) or refuse absent proof, never W+1 (18,3) in its place. Reached wrong-cut result or ordinary completion from partial stripes is Fail. Missing requested/bound cut, actual recipient or completeness proof is Incomplete. Preserve source/view version witnesses, release only isolated staging and rerun same-cut control; no inference of OCR capability. | Review applicability and completeness |
| Acceptance evidence | L87–93, Implementation evidence packet R134; L91: WR24 fixture: at W grouped values A:[7,3], B:[2], exact sum/count A=(10,2),B=(2,1); W+1 moves 3 to B so A=(7,1),B=(5,2). ExactAt(W) returns W only or scoped refusal if unproved, never materialized W+1. Preserve admitted view/cut record and independent grouped oracle. OCR export lineage reviewed under separate profile, not inferred from view correctness. NotRun.; existing IDs TEST-59832AEE238FAADD2EC0-6053FC4EE0 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Sparse/view/OCR fixture verifies explicit sparse fill/zero, exact retained cut, and independently stated OCR evidence coverage.

Controlling and related design paths: [255-p039-coo-sparse-tensor.md](../../docs/implementation/255-p039-coo-sparse-tensor.md) · [256-p040-columnar-materialized-views.md](../../docs/implementation/256-p040-columnar-materialized-views.md) · [257-p091-ocr-export-evidence.md](../../docs/implementation/257-p091-ocr-export-evidence.md).

### Normative behaviour and paired acceptance

**REQ-59832AEE238FAADD2EC0-R154-01.** Sparse export MUST preserve explicit zero distinct from absent fill and avoid densifying through implicit semantics.

**TEST-59832AEE238FAADD2EC0-R154-01 (NotRun; verifies REQ-59832AEE238FAADD2EC0-R154-01).** NotRun: For shape [2,2] fill 7, store explicit (1,0)=0 and compare coordinates; assert zero retained and omitted (0,0) reads fill 7.

**REQ-59832AEE238FAADD2EC0-R154-02.** Exact view selection MUST NOT substitute newer materialization or treat omitted OCR source coverage as complete.

**TEST-59832AEE238FAADD2EC0-R154-02 (NotRun; verifies REQ-59832AEE238FAADD2EC0-R154-02).** NotRun: Request W8 where expected total 10 and only W9 total 12 retained; require same-cut reference or refusal. With OCR source omitted, assert incomplete rather than empty complete.

### Applicability and remaining decisions

P039/P040/P091 qualification remains separate and synthetic.

**Open before D4:** Actual sparse format, exact view retention and OCR verification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Each oracle uses frozen source, dimensions or view inputs; projected metadata cannot authorize publication. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [255-p039-coo-sparse-tensor.md](../../docs/implementation/255-p039-coo-sparse-tensor.md) · [256-p040-columnar-materialized-views.md](../../docs/implementation/256-p040-columnar-materialized-views.md) · [257-p091-ocr-export-evidence.md](../../docs/implementation/257-p091-ocr-export-evidence.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [417-r086-optional-profile-implementation-handoff.md](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md).

**REQ-59832AEE238FAADD2EC0-R193-01.** Unsupported sparse shape or corrupted provenance MUST not be silently repaired to a valid-looking output.

**TEST-59832AEE238FAADD2EC0-R193-01 (NotRun; verifies REQ-59832AEE238FAADD2EC0-R193-01).** Shape (2,2), entries (0,1)=3; out-of-shape (2,0) refused. Independent view sum 2+3 then retract 2 ->3. OCR span [0,3) for abc cannot be exported as source-bound if page/asset identity differs. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** P039/P040/P091 sparse tensor, materialized view and OCR export evidence..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

MODEL-COO1-lookup-pure exact supplied sparse tensor coordinate lookup only. New independently proposed verification-only attachment: existing source tests/integration/sparse_views_and_ocr_exports.rs as one private child module of crates/samueldb-model/src/tensor/sparsity.rs only in its native existing selected library/unit test invocation under cfg(test) and exact named selector model-coo1-lookup-pure (default-off, no combined selectors). Path relative to declaring source directory ../../../../tests/integration/sparse_views_and_ocr_exports.rs; confirm actual compiler source path resolves exactly to existing repository path, no relocation. Existing approved owner semantic cell, selected normal/dev/build transitive graph and inline unit fixtures unchanged; this is exactly one additional source path ONLY in private test compilation. Not an independent Cargo integration target despite directory name, never ordinary runtime façade/export, no new package/edge/target or public/private-to-public bypass. The test child uses owner-approved existing private or public interface, fixtures and scoped resource inputs, not production calls or duplicate owner algorithm. Exact scope selection checked before execution; for graph changed or missing observer return incomplete rather than assume pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [sparsity.contract.md](../../crates/samueldb-model/src/tensor/sparsity.contract.md).

**REQ-59832AEE238FAADD2EC0-R196-01.** Canonical sparse lookup MUST distinguish exact stored value and declared fill, reject duplicate/out-of-shape entries.

**TEST-59832AEE238FAADD2EC0-R196-01 (NotRun; verifies REQ-59832AEE238FAADD2EC0-R196-01).** NotRun: Owner R195 fixture entries [([0,1],9),([1,2],-1)] fill7: [1,0] returns7, [0,1] returns9; duplicate or stored fill7 rejects. Independent coordinate map and dimension bounds; no dense allocation or view/asset output. Preserve independently prepared expected observation and actual selected unit identity; no provider or runtime result claim.

**Design handoff disposition:** Scoped positive verification design candidate over already approved semantic fixture cell; explicit new test inclusion/target design approval pending; NotRun.

**Remaining gate:** columnar materialized views and OCR export evidence held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion tests/integration/sparse_views_and_ocr_exports.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): VERIFY-SPARSE_VIEWS_AND_OCR_EXPORTS. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-59832AEE238FAADD2EC0-R197-01.** Preserve exact approved role tests/integration/sparse_views_and_ocr_exports.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-59832AEE238FAADD2EC0-R197-01 (NotRun; verifies REQ-59832AEE238FAADD2EC0-R197-01).** RV197-APPROVAL: compare exact tests/integration/sparse_views_and_ocr_exports.contract.md membership and scope VERIFY-SPARSE_VIEWS_AND_OCR_EXPORTS with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — approved fixture-only graph correction

Exercise actual selected Model owner fixture in model-coo1-lookup-pure + model-fixture-verification, through original Resource-funded host and Core/Registry reviewed context. Previous independent host vectors are retained as literal expectations; no new independent runtime qualification or duplicate evidence count.

The explicit owner-approved verification graph is separate from ordinary and default selections. Local execution evidence remains separate from release qualification (NotRun). No live authority, unsupported scope or new production capability.
