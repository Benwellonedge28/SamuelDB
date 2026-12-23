---
document_id: "SDB-DOC-2A2C6111AC6C8BA18E43"
title: "Rust contract: crates/samueldb-query/src/execution/sort.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 220
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/sort.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/sort.contract.md"
implementation_path: "crates/samueldb-query/src/execution/sort.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2A2C6111AC6C8BA18E43-813FFB0E44","REQ-2A2C6111AC6C8BA18E43-6D2BA34116","REQ-2A2C6111AC6C8BA18E43-R153-01","REQ-2A2C6111AC6C8BA18E43-R153-02","REQ-2A2C6111AC6C8BA18E43-R186-01","REQ-2A2C6111AC6C8BA18E43-R188-01","REQ-2A2C6111AC6C8BA18E43-R190-01","REQ-2A2C6111AC6C8BA18E43-R192-01","REQ-2A2C6111AC6C8BA18E43-R220-01"]
test_ids: ["TEST-2A2C6111AC6C8BA18E43-A2E94225D0","TEST-2A2C6111AC6C8BA18E43-1865E8E7DD","TEST-2A2C6111AC6C8BA18E43-26A923AB66","TEST-2A2C6111AC6C8BA18E43-R153-01","TEST-2A2C6111AC6C8BA18E43-R153-02","TEST-2A2C6111AC6C8BA18E43-R186-01","TEST-2A2C6111AC6C8BA18E43-R188-01","TEST-2A2C6111AC6C8BA18E43-R190-01","TEST-2A2C6111AC6C8BA18E43-R192-01","TEST-2A2C6111AC6C8BA18E43-R220-01"]
referenced_requirement_ids: ["F17","F59","F62","F66"]
prior_document_sha256: "cb600f3d843542cef500245b6945a261f2f94734e5dd33b0730860cd06f97a2e"
source_revision: "Rev145"
coverage_status: "Q0-ORDER1 approved design scope; no activation"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4c27da7fe2dac965e347ab5a632687d40d3c7a26ee0740fd6772f57451f3522a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-2A2C6111AC6C8BA18E43-813FFB0E44","REQ-2A2C6111AC6C8BA18E43-6D2BA34116"],"dependency":["TEST-2A2C6111AC6C8BA18E43-26A923AB66"],"verification":["TEST-2A2C6111AC6C8BA18E43-26A923AB66"]}}
paired_requirement_tests: [{"requirement":"REQ-2A2C6111AC6C8BA18E43-R153-01","test":"TEST-2A2C6111AC6C8BA18E43-R153-01","status":"NotRun"},{"requirement":"REQ-2A2C6111AC6C8BA18E43-R153-02","test":"TEST-2A2C6111AC6C8BA18E43-R153-02","status":"NotRun"},{"requirement":"REQ-2A2C6111AC6C8BA18E43-R186-01","test":"TEST-2A2C6111AC6C8BA18E43-R186-01","status":"NotRun"},{"requirement":"REQ-2A2C6111AC6C8BA18E43-R188-01","test":"TEST-2A2C6111AC6C8BA18E43-R188-01","status":"NotRun"},{"requirement":"REQ-2A2C6111AC6C8BA18E43-R190-01","test":"TEST-2A2C6111AC6C8BA18E43-R190-01","status":"NotRun"},{"requirement":"REQ-2A2C6111AC6C8BA18E43-R192-01","test":"TEST-2A2C6111AC6C8BA18E43-R192-01","status":"NotRun"},{"requirement":"REQ-2A2C6111AC6C8BA18E43-R220-01","test":"TEST-2A2C6111AC6C8BA18E43-R220-01","status":"Pass"}]
approved_design_scopes: ["Q0-ORDER1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/execution/sort.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/execution/sort.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../docs/implementation/features/F17.md), [F59](../../../../docs/implementation/features/F59.md), [F62](../../../../docs/implementation/features/F62.md), [F66](../../../../docs/implementation/features/F66.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Admitted ordered result contract, comparator and authorized input/run evidence → private sorted result or failure.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use the exact declared comparison and coverage semantics; do not substitute approximate order for an exact sort.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported for incompatible operator/version, typed terminal failure on bounds

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compare reference and optimized cases with hidden rows and cancellation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## PAR-LOCAL-MERGE1 (R062 candidate)

Merge only one complete verified run per planned distinct range with same scope, snapshot, comparator bundle/direction/null rules, ordinal and generation. Validate monotonic runs and full coverage before ordered LIMIT release even if early runs already contain k rows. Required deterministic paging needs a declared authorized total row order; no hidden unauthorized tie key, bytes, worker ID or arrival used. Missing run, stage failure, unsupported tie proof or exhausted quota refuses or invokes separately eligible serial reference. Fixture reversing worker arrival for equal scores preserves ordered stable tie IDs; late corrupted run cannot be hidden by a successful early truncated result.

## Spill run graph and sealed-result paging (R064)

Require exactly one verified scope/coverage universe and one qualified descriptor/comparator bundle at every sort/merge pass, including stable authorized ties and explicit NULL placement. Keep lineage identity independent of rank order; even byte-identical copied run is not movable across attempt/tenant/pass. Verify whole mandatory run graph before reporting ordinary complete LIMIT. Late bad run or I/O failure refuses with no apparently completed prefix.

Optional separately negotiated sealed paging may issue opaque continuation only after verifying a complete retained ordered result. Cursor binds execution incarnation, result generation, snapshot/current policy and next output ordinal, never file name, worker offset, raw key or newly read snapshot. Same valid token returns same page/successor without advancing a mutable producer watermark; a lost run, generation change or revoked grant refuses. Previous authorized output is not recalled. Fixture [1:a,1:b,2:c], size1: replay second token yields b and same successor; after revocation or replacement it gives no page. No G1-V/SQL0 paging capability is added here.

## Query semantics and completion (R080)

Order NULL according to declared placement independently of direction. DESC NULLS FIRST on [NULL,2,1] starts with NULL. Where paging needs a stable authorized total order, absence of an eligible tie key prevents cursor issuance.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input PAR-LOCAL-MERGE1 run-plan and explicit total authorized comparator; output sealed ordered result or bound failure. Verify runs' scope, covered partitions and monotonicity before merge, choose next by pinned tie semantics independent of producer order, and gate release after coverage and policy. Cancel readers and retire scratch only under owning leases. Fixture: two equal ranks keyed a,b emit a then b regardless of arrival; LIMIT 1 cannot hide a late malformed required run.

## Paired interface R091 · J08

[Integration rule J08](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j08) · [Counterpart](../../../../crates/samueldb-query/src/execution/spill.contract.md).

J08 consumer of execution/spill. Before bounded merge verify every required sealed run under same approved comparator, covered partition set and explicit NULL/tie rules; release each read lease before cleanup ownership can finish. Fixture: reverse arrival preserves total typed ordering; damaged suffix of a mandatory run refuses even when early rows fill LIMIT.

## Implementation acceptance R094-QUERY-14

[Evidence protocol and card register](../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A14 late run proof. Under optional PAR-LOCAL-MERGE1 prepare two verified runs (rank1,a),(rank1,b) and (rank2,c), swap worker arrival, and retain a as first result with authorized stable tie order. Control corrupt mandatory second-run suffix: no ordinary LIMIT 1 even if a is already buffered. Record exact descriptor, expected coverage, run proof dispositions and disposal status.

## End-to-end schedule R098-Q03-2

[Implementation schedule Q03](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q03) · [Step 1](../../../../crates/samueldb-query/src/execution/spill.contract.md#end-to-end-schedule-r098-q03-1) · [Step 3](../../../../crates/samueldb-query/src/cancellation.contract.md#end-to-end-schedule-r098-q03-3). Documentary acceptance only; not executed.

Q03/2 merge. Consume Q03 only with required full verified run graph; merge under ascending rank then authorized stable identifier, independent of arrival. Positive LIMIT 1 stages a privately after full cover. Missing/corrupt R1 suffix refuses completed output despite prior tentative a; cancel owned merge and drop read leases before predecessor retirement. Stage immutable result and resource disposition separately.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For optional PAR-LOCAL-MERGE1 capture comparator/tie contract, exact covered runs, actual ordered occurrences and release position under reversed run arrival. Sort the canonical authorized input pairs independently; both actual runs must match [a,b,c] with the registered ascending rank/stable-key comparator. A successful LIMIT 1 using missing/corrupt mandatory suffix proof blocks qualification despite a correct first key.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require exact admitted comparator/null/tie bundle and verified same-cut run graph supplied through private execution/spill contracts. Merge into private bounded typed result only with full mandatory coverage, then hand off to publication owner; no arbitrary raw file or foreign runtime use. Corrupt late run, unavailable total tie policy or stale ownership refuses ordered completion, preserving scratch charges until real disposal.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

All expected ordered runs with matching comparator/cut and verified suffix may yield private stable bounded result, then require normal release gate. If late run prefix appears enough for LIMIT but required suffix is corrupt, no complete result; stop owned merge readers and retain spill charges until actual disposal. Retry only under new authorized attempt on same still-qualified cut with exact reference/budget, never partial success or unsafe scratch substitution.

## Master clause reconciliation R117 M09-070

[Pinned master clause M09-070](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L453-L453) · [Reconciliation register](../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m09-070). Reviewed-partial; design only, runtime NotRun.

Charge retained sealed sort result and comparator proof to exact scoped paging resource owner even between page requests. For separately admitted sealed paging, distinguish logical tie order from cursor identity by pinning the declared comparer and complete order proof at initial seal. A resumed page may begin at an ordinal inside equal visible-key run only if the authorized total tie order remains the original comparator/identity bundle; do not reconstruct a tie boundary by scanning rows equal to the last displayed key. Expiry of charge-backed retention refuses subsequent resume; a grant for a newly built equal-sorted result does not revive the old ordinal.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later SORT/PAR-LOCAL-MERGE1 requires independent admitted comparator, authorized stable total tie and complete typed run coverage; G1-V LV6 reference logical primary-key order does not imply arbitrary ORDER BY or spill sorting. Until measured gating, no sorted pages from unresolved run sets or optional sort dispatch; use only admitted typed reference scan under budget.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use bound comparator/type and scoped temporary-run interface from admitted query/resource paths; no direct filesystem/codec/protection runtime dependency. Query sort privately merges verified runs, independent owner holds custody and final gate controls publication. Missing required run or unauthorized tie key refuses ordered result, not implicit host sort fallback or leaking raw temporary paths.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

For separately qualified protected PAR-LOCAL-MERGE1, use (1,b),(1,a),(2,c) over two same-cut verified runs. Independent lexicographic (rank,authorized tie ID) oracle yields a,b,c across reversed worker arrival; LIMIT 1 is a only with complete run proof. Corrupt mandatory late suffix: refuse ordinary a. Keep immutable run graph/cover, public release status and lease/charge disposal trace, not just displayed page.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-017

**Large bound sort count.**

- **Input and exact expected result:** Optional qualified exact ordered run fixture Integer ranks [2^100+1,−2^100,2^100] with otherwise valid ties. Independently ascending gives −2^100,2^100,2^100+1; LIMIT 2 selects first two only after profile-required verified run cover. Large rank is not host-sized output count
- **Scope, failure and reviewer evidence:** A requested exact LIMIT beyond granted result capacity refuses before narrowing to platform length; corrupt mandatory suffix blocks success. Keep exact compared ranks/comparator, cover and release event, not display-rounded scores.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L51: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R113 | Review section |
| Serialization | L99: literal candidate | Review context |
| Compatibility | L89: Release qualification relevance R124 | Review section |
| Observability | L65: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-2A2C6111AC6C8BA18E43-813FFB0E44 | 12 | requirement_group |
| REQ-2A2C6111AC6C8BA18E43-6D2BA34116 | 17 | requirement_group |
| TEST-2A2C6111AC6C8BA18E43-A2E94225D0 | 22 | evidence_group |
| TEST-2A2C6111AC6C8BA18E43-1865E8E7DD | 65 | evidence_group |
| TEST-2A2C6111AC6C8BA18E43-26A923AB66 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L42–47, Implementation handoff R086; L46: Input PAR-LOCAL-MERGE1 run-plan and explicit total authorized comparator; output sealed ordered result or bound failure. Verify runs' scope, covered partitions and monotonicity before merge, choose next by pinned tie semantics independent of producer order, and gate release after coverage and policy. Cancel readers and retire scratch only under owning leases. Fixture: two equal ranks keyed a,b emit a then b regardless of arrival; LIMIT 1 cannot hide a late malformed required run. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Use the exact declared comparison and coverage semantics; do not substitute approximate order for an exact sort.; existing IDs REQ-2A2C6111AC6C8BA18E43-813FFB0E44, REQ-2A2C6111AC6C8BA18E43-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L96–101, Dependency and authority boundary R128; L100: Use bound comparator/type and scoped temporary-run interface from admitted query/resource paths; no direct filesystem/codec/protection runtime dependency. Query sort privately merges verified runs, independent owner holds custody and final gate controls publication. Missing required run or unauthorized tie key refuses ordered result, not implicit host sort fallback or leaking raw temporary paths.; existing IDs TEST-2A2C6111AC6C8BA18E43-26A923AB66 | Review applicability and completeness |
| Failure/recovery | L78–83, Failure decisions R113; L82: All expected ordered runs with matching comparator/cut and verified suffix may yield private stable bounded result, then require normal release gate. If late run prefix appears enough for LIMIT but required suffix is corrupt, no complete result; stop owned merge readers and retain spill charges until actual disposal. Retry only under new authorized attempt on same still-qualified cut with exact reference/budget, never partial success or unsafe scratch substitution. | Review applicability and completeness |
| Acceptance evidence | L102–107, Implementation evidence packet R132; L106: For separately qualified protected PAR-LOCAL-MERGE1, use (1,b),(1,a),(2,c) over two same-cut verified runs. Independent lexicographic (rank,authorized tie ID) oracle yields a,b,c across reversed worker arrival; LIMIT 1 is a only with complete run proof. Corrupt mandatory late suffix: refuse ordinary a. Keep immutable run graph/cover, public release status and lease/charge disposal trace, not just displayed page.; existing IDs TEST-2A2C6111AC6C8BA18E43-26A923AB66 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-2A2C6111AC6C8BA18E43-813FFB0E44, REQ-2A2C6111AC6C8BA18E43-6D2BA34116 and existing verification identifiers TEST-2A2C6111AC6C8BA18E43-26A923AB66 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized input/run coverage and exact comparator → private ordered results.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [spill.contract.md](spill.contract.md) · [physical_plan.contract.md](../physical_plan.contract.md).

### Normative behaviour and paired acceptance

**REQ-2A2C6111AC6C8BA18E43-R153-01.** MUST preserve exact declared ordering and multiplicity across qualified runs

**TEST-2A2C6111AC6C8BA18E43-R153-01 (NotRun; verifies REQ-2A2C6111AC6C8BA18E43-R153-01).** NotRun: Sort exact integers beyond floating precision and two equal keys; verify mathematical order and retained occurrences, using declared tie policy.

**REQ-2A2C6111AC6C8BA18E43-R153-02.** MUST refuse mismatched comparator or incomplete run evidence before complete result

**TEST-2A2C6111AC6C8BA18E43-R153-02 (NotRun; verifies REQ-2A2C6111AC6C8BA18E43-R153-02).** NotRun: Create two expected sorted runs but omit one; assert typed noncompletion rather than sorted partial data.

### Applicability and remaining decisions

Sort semantics only; protected temporary medium belongs to spill.

**Open before D4:** Run merge parity and resource cleanup remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 186 — Proposed Q0-ORDER1 exact local ranking

For Q0-ORDER1, sort index positions, not borrowed records, using the admitted bounded run-width algorithm in Doc07. Comparator reads immutable paid Integer keys and ordinals; distinguish exact equal numeric values from encoded equality. NULL is last, including after any negative or positive Integer; NULL/NULL peers use original encounter. Sorting never owns Core transfer, filesystem access, or external spill and does not return internal key/ordinal values.

Controlling design references: [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [physical_plan.contract.md](../physical_plan.contract.md) · [executor.contract.md](executor.contract.md) · [budget.contract.md](../../../samueldb-resource/src/budget.contract.md) · [reservation.contract.md](../../../samueldb-resource/src/reservation.contract.md).

**REQ-2A2C6111AC6C8BA18E43-R186-01.** The private sort MUST preserve every occurrence and require admitted comparison and staging work, retaining numeric rank and original tie order.

**TEST-2A2C6111AC6C8BA18E43-R186-01 (NotRun; verifies REQ-2A2C6111AC6C8BA18E43-R186-01).** O-04: two byte-identical projected rows at the same rank both survive; deny exact comparison work in a later merge pass and assert no transferred prefix.


## Revision 188 — Proposed Q0-ORDER1 bounded permutation and evidence

### Exact local permutation construction (Q0-ORDER1 proposal)

Use this private algorithm only after the original accepted-occurrence staging has frozen and original source closure is proved. Every staged entry has the inherited typed projection and one exact Integer or explicit typed NULL key. The occurrence index equals its checked accepted encounter ordinal. It is local to the attempt, not a public row handle. No general sort service or persistent state is implied.

Let N be the number of accepted occurrences. Represent it and all index offsets in the actual checked host representation. For N=0 no permutation positions exist; for N=1 the single index 0 is implicit. In either case still prepare the complete charged output and require the same final owner gate. For N>=2 reserve two buffers with enough actual capacity for N indices each, including their checked representation costs, before constructing the first identity index sequence. Work for initialization and writes is independently admitted.

For each pass of width w (initially 1): at first unprocessed position l, compute a = l + min(w,N-l) and b = a + min(w,N-a), with checked arithmetic. Read only the two existing contiguous sorted runs [l,a) and [a,b); select their next lowest ranked index with exact comparison, selecting left on equality, and write to the same coverage interval in the other buffer. When one run is exhausted, write the remainder of the other with admitted work. Advance l to b, not l+2*w. The complete next buffer comprises all N distinct in-range positions, each exactly once. Only after every interval completes and its count equals N does the next buffer become the input. The just-read buffer remains allocated and held, becomes scratch for the next pass, and is never again treated as a completed output independently. Advance width to w + min(w,N-w), until width equals N. Do not double an unchecked counter or rely on saturated offsets to silently skip a run.

Each pass preserves the permutation by consuming each input position once and emitting each exactly once; each output interval is increasing by exact (NULL-last, Integer, ordinal) rank because selecting the smallest current head maintains the merge invariant. The width sequence increases strictly until N and has at most ceil(log2 N) passes for N>=2. It costs O(N log N) index visits and at most N-1 comparisons per pass; actual comparison cost includes Integer limb inspection, and exact arithmetic and retained payload costs depend on admitted representation. These bounds are not fixed grants. The proposal permits no semantic row cap, scratch spill, dropped occurrence, alternate comparator, partial result, or fallback after failure. Stop at checked cancellation and work boundaries; if a pass is interrupted, discard incomplete scratch and do not mark its coverage complete.

After final pass, visit exactly the final permutation in order, populate one projection-only output with admitted backing, and verify initialized occurrence count N against original accepted count. In the reference route, privately copy the projected values into the separately funded output, without moving live row/ordinal/key storage into the recipient. Keep old staging charged while copying. Only after all necessary input, scratch and projection construction obligations are properly settled may Core move the already prepared result. If allocation or copy fails, cleanup both the partial output and original paid backing; zero transferred rows. No array-position identity, hidden key, sort scratch or arbitrary diagnostic content may enter the public result.

Controlling design references: [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [physical_plan.contract.md](../physical_plan.contract.md) · [executor.contract.md](executor.contract.md) · [budget.contract.md](../../../samueldb-resource/src/budget.contract.md) · [reservation.contract.md](../../../samueldb-resource/src/reservation.contract.md) · [estimate.contract.md](../../../samueldb-resource/src/estimate.contract.md).

**REQ-2A2C6111AC6C8BA18E43-R188-01.** The proposed reference sort MUST construct one complete index permutation with controlled pass coverage, checked endpoints, exact stable comparison and no exposure of interrupted output.

**TEST-2A2C6111AC6C8BA18E43-R188-01 (NotRun; verifies REQ-2A2C6111AC6C8BA18E43-R188-01).** O-21: assert all three complete seven-row passes against Doc07, including the odd tail; O-22 interrupted pass cannot authorize a permutation.


## Revision 190 — Proposed Q0-ORDER1 measured logical backing

Before identity indices for N>=2, adopt both independently qualified fixed buffers under original entitlement and their actual capacities. No unsafe uninitialized buffer access; initialize only via safe admitted writes/append within checked capacity. For later pass the scratch role overwrites initialized index positions without allocation; no initialized length is inferred from capacity. On excess returned capacity in either buffer, neither partial nor old identity sequence is a valid output.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [memory.contract.md](../../../samueldb-platform/src/memory.contract.md) · [accounting.contract.md](../../../samueldb-resource/src/accounting.contract.md) · [reservation.contract.md](../../../samueldb-resource/src/reservation.contract.md).

**REQ-2A2C6111AC6C8BA18E43-R190-01.** Sort MUST validate both fixed buffer capacities before first permutation work and distinguish initialized length from retained capacity.

**TEST-2A2C6111AC6C8BA18E43-R190-01 (NotRun; verifies REQ-2A2C6111AC6C8BA18E43-R190-01).** O-45: stage N=7, second returned capacity unexpectedly excessive; no identity/pass writes and no output; both private buffers disposed once.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

Approved scope D4 applies only to the sequential volatile Q0-ORDER1 reference described in Rev186–191. This existing sort leaf owns the checked fixed-buffer index permutation, exact comparator integration and private projection materialization contract. The scope excludes generic sorting, SQL syntax, spill, parallel/distributed execution and protected storage. All broad maturity/status fields remain scoped separately. Runtime and compiled evidence NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md).

**REQ-2A2C6111AC6C8BA18E43-R192-01.** The selected source role MUST preserve its approved Q0-ORDER1 scope without changing independent baseline behavior.

**TEST-2A2C6111AC6C8BA18E43-R192-01 (NotRun; verifies REQ-2A2C6111AC6C8BA18E43-R192-01).** O-56: review selected source role against Doc361 and manifest; wider behavior or a hidden unapproved path fails scoped qualification, even when expected ordered rows agree.


## Revision 220 — selected Q0-ORDER1 fixed measured permutation implementation

**REQ-2A2C6111AC6C8BA18E43-R220-01.** The narrow ordered leaf MUST stage accepted occurrence per checked fixed slot with independently copied ranking Integer/Null and ordered typed projection. Actual stage capacity admitted pre-scan, accepted slot overflow refuses before key/projection copy, filtered rows consume no slots. Pre-split separate result entitlement and exact checked two-index maximum memory (no physical scratch for N<=1). After actual owner drain, verify attempt lineage, stable exact Integer ascending/Null-last and original accepted ordinal using two measured buffers. Initialize identity only after both reservations; merge checked endpoints through complete passes, no uninitialized read or growth. Materialize separately funded projection values in exact final index order while original stage remains charged; drop scratch/key/old stage outside gate; failure discards entire candidate. No prefix, hidden fields, generic comparator, spill, public key/ordinal, or owner authority inferred.

**TEST-2A2C6111AC6C8BA18E43-R220-01 (Pass; verifies REQ-2A2C6111AC6C8BA18E43-R220-01, selected Query scope only).** order1_exact_three_permutation_passes_and_checked_endpoints, order1_second_buffer_refusal_precedes_identity_or_comparison_work, order1_interrupted_pass_refuses_and_empty_singleton_need_no_index_buffer, and order1_materialization_retains_only_independent_projection_backing all passed. Exact seven-row vectors (widths 1,2,4), checked near-usize endpoints, second scratch budget refusal before identity/comparison work, synthetic interrupted pass and zero/singleton no buffer allocation, exact D,G,C,F,A,B,E and independent recipient custody verified. Actual allocator excess injection and live source/cancel/transfer remain separately scoped.

No wider ordering capability, durable/remote provider, hosted CI or repository publication follows from this evidence. Prior broad historical maturity/runtime status unchanged.
