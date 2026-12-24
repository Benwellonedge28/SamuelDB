---
document_id: "SDB-DOC-F39F30A21F2C4880235B"
title: "Rust contract: crates/samueldb-query/src/execution/join.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 221
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/join.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/join.contract.md"
implementation_path: "crates/samueldb-query/src/execution/join.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F39F30A21F2C4880235B-9E73E878F3","REQ-F39F30A21F2C4880235B-53D0C7ED15","REQ-F39F30A21F2C4880235B-R153-01","REQ-F39F30A21F2C4880235B-R153-02","REQ-F39F30A21F2C4880235B-R169-01","REQ-F39F30A21F2C4880235B-R170-01","REQ-F39F30A21F2C4880235B-R221-JOIN-01"]
test_ids: ["TEST-F39F30A21F2C4880235B-2B1D6194EB","TEST-F39F30A21F2C4880235B-48C4A42302","TEST-F39F30A21F2C4880235B-A6A0BF138A","TEST-F39F30A21F2C4880235B-R153-01","TEST-F39F30A21F2C4880235B-R153-02","TEST-F39F30A21F2C4880235B-R169-01","TEST-F39F30A21F2C4880235B-R170-01","TEST-F39F30A21F2C4880235B-R221-JOIN-01"]
referenced_requirement_ids: ["F17","F59","P099"]
prior_document_sha256: "97d9c4b2151626e5715348949247a9e4edbdd65351430c3bde3d24b1bb08d4ae"
source_revision: "Rev145"
coverage_status: "R170 SQL-J1 local scoped design handoff; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0a2a5e14a01f9557a76258af9f5aaf128bf97dd3e64111f08bd5ad39ca586b2b"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-F39F30A21F2C4880235B-9E73E878F3","REQ-F39F30A21F2C4880235B-53D0C7ED15"],"dependency":["TEST-F39F30A21F2C4880235B-A6A0BF138A"],"verification":["TEST-F39F30A21F2C4880235B-A6A0BF138A"]}}
paired_requirement_tests: [{"requirement":"REQ-F39F30A21F2C4880235B-R153-01","test":"TEST-F39F30A21F2C4880235B-R153-01","status":"NotRun"},{"requirement":"REQ-F39F30A21F2C4880235B-R153-02","test":"TEST-F39F30A21F2C4880235B-R153-02","status":"NotRun"},{"requirement":"REQ-F39F30A21F2C4880235B-R169-01","test":"TEST-F39F30A21F2C4880235B-R169-01","status":"NotRun"},{"requirement":"REQ-F39F30A21F2C4880235B-R170-01","test":"TEST-F39F30A21F2C4880235B-R170-01","status":"NotRun"},{"requirement":"REQ-F39F30A21F2C4880235B-R221-JOIN-01","test":"TEST-F39F30A21F2C4880235B-R221-JOIN-01","status":"Pass"}]
---

# Rust contract: crates/samueldb-query/src/execution/join.rs

**SQL-J1 seam:** In SQL-J1 count qualifying ON matches before WHERE. Null-extend only if LEFT and no source match passed ON; preserve multiplicity and pair order. [Join design](../../../../docs/implementation/102-sqlj1-join-execution-and-order.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/execution/join.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../docs/implementation/features/F17.md), [F59](../../../../docs/implementation/features/F59.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Two authorized typed streams and scoped join predicate → output pairs respecting multiplicity and qualified frontier.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use qualified equality/hash only under matching domains, apply residual UNKNOWN as non-match and retain duplicates unless operator declares otherwise.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject missing coherent frontier or unsupported comparator, or use qualified bounded reference join instead of approximate merge.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Left keys [1,1] and right keys [1,1] produce four authorized pairs, while NULL residual produces none.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## JPAR1 exact parallel equijoin (R065)

Consume role-tagged authoritative partition streams and a frozen EqualityKey/comparator pair. Bucket candidates undergo exact equality recheck, then ON. Store one had-ON bit per left occurrence across the entire right-page scan, set it before WHERE, and never reset it between pages. LEFT NULL-key occurrences skip matching, not validation or WHERE. Closure requires a complete right witness or explicit NULL-key proof. Emit canonical pair identities; duplicate projections do not collapse. The feature-specific NULL-residual example above means no **real matches**; LEFT may still synthesize one row per left occurrence.

## Endpoint-version temporal range joins (R073)

Return matched immutable edge/endpoint version IDs and exact clipped range. Sort by (start,end,scoped edge ID,edge version,left version,right version) using registered comparator. Do not coalesce adjacent equal projections or dedup across versions. A sweep/index path must match the authoritative triple oracle, including known gaps and complete coverage.

## Query semantics and completion (R080)

Keep ON match independent of WHERE acceptance. A left occurrence whose sole right ON match fails WHERE is not NULL-extended; one with no authorized ON match is processed with NULL extension. Distinguish network redelivery from duplicate logical right rows.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-011](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-011), [M15-004](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m15-004).

In the first local equijoin profile assign left and right stable occurrence IDs before projection. For one shared nonnull key with two authorized left and three authorized right occurrences, INNER produces six pairs; deduplicating projection before pairing gives a wrong result even if all six projections equal. At qualified LEFT closure synthesize only for left occurrences without any ON-TRUE match; neither remote join nor new join type is implied.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input JPAR1 admitted left/right occurrence streams, EqualityKey, frozen ON/WHERE and coverage plan; output private verified pairs and LEFT extensions. Route NULL-key left occurrences to their separate disposition, test exact key then ON for every tile, set had-ON before WHERE, and close only after mandatory role coverage. On failure release own page/pair reservations after quiescence. Fixture: sole ON-TRUE pair filtered by WHERE yields no synthetic NULL-right row; a verified empty right role does yield one left extension.

## Paired interface R089 · Q08

[Integration rule Q08](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q08) · [Counterpart](../../../../crates/samueldb-query/src/execution/pipeline.contract.md).

Q08 · Consumer of pipeline. Verify both role proofs before successful closure; maintain had-ON state across all right tiles for the owning left page, before WHERE. Tie row identities to logical occurrences rather than delivery order. Fixture: covered empty right yields LEFT extension; unverified right silence yields no ordinary result and no extension, even if an outer scan has a private left row.

## Implementation acceptance R094-QUERY-15

[Evidence protocol and card register](../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A15 match before WHERE. Qualified optional JPAR1 left id L and right id R agree on key and ON, but WHERE excludes the real pair; output zero for L, not a synthetic NULL-right row. In control with verified empty right source, same left gets a NULL extension if its post-join predicate admits it. Keep occurrence and had-ON witness within private attempt, and distinguish authenticated empty from missing right evidence.

## End-to-end schedule R098-Q04-2

[Implementation schedule Q04](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q04) · [Step 1](../../../../crates/samueldb-query/src/execution/pipeline.contract.md#end-to-end-schedule-r098-q04-1) · [Step 3](../../../../crates/samueldb-query/src/execution/operator.contract.md#end-to-end-schedule-r098-q04-3). Documentary acceptance only; not executed.

Q04/2 match state. Consume verified left/right pages under same attempt, compare typed equality then ON, retain had-ON for each left over whole right extent. In fixture L1/R1 passes WHERE; L2/R1 matches ON but fails WHERE, so staged output is one pair and no L2 synthetic extension. If Q04 lacks mandatory right terminal, no ordinary LEFT result despite private known pairs or candidate limit; release own page and pair buffers on failure.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For optional JPAR1 signoff record actual (left occurrence,right occurrence) pairs, per-left ON-before-WHERE state, and covered side/page roles for the two-left fixture. Independently enumerate the authorized Cartesian pairs, apply ON, form LEFT extensions, then apply WHERE. A synthetic L2 extension after its real match was filtered, an accepted missing right terminal, or any private pair released on mandatory proof failure blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Use already bound equality context plus role-tagged authorized streams and complete pinned coverage from pipeline. Keep ON match state, multiplicity and WHERE projection private within attempt, release to owning execution gate after both roles covered; no link to concrete index/provider. Unavailable mandatory role, stale comparator or insufficient resource cover stops join and drains owned tiles instead of synthesizing LEFT extensions from unknown right input.

## Failure decisions R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

If verified right role is fully empty, the admitted LEFT join may privately produce one NULL-right extension per approved left occurrence then evaluate WHERE. If right terminal proof is absent or belongs to another attempt, executor refuses normal completion and no extension may be inferred, even after valid early pairs. Drain owned readers and scratch, retaining charges through physical release while caller transaction owner remains unchanged.

## Master clause reconciliation R117 M09-011

[Pinned master clause M09-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L369-L369) · [Reconciliation register](../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m09-011). Reviewed-partial; design only, runtime NotRun.

For the admitted tiled LEFT equijoin, bind each left output candidate's closure to the immutable left occurrence plus ordered expected right tile-ordinal set, not merely its key or projected row. Two equal left keys must not share had-ON or completion state. A verified right page reused by separate left tiles can satisfy each visitation only through that tile's own admitted visit evidence; do not treat equal content or one tile's closure as covering the other.

## Release qualification relevance R122

[Named release boundaries](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later named join profile SQL-J1/JPAR1 only where separately admitted; not required for SQL-free G1-V or even SQL0. Need exact ON/WHERE distinction, NULL extension, pair multiplicity, profile-specific closure and authorized cleanup evidence. Until qualified refuse join requests or retain separately admitted reference only where equivalent; typed Get/Scan does not imply relational joins.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume admitted typed logical join and role-qualified input streams through existing query/catalog/model/index abstractions, with no concrete storage or dispatcher dependency. Join owns private pair/NULL-extension staging; executor/final security fence owns release. Missing mandatory right/left role proof or wrong comparator refuses completion, not a synthetic extension or partial rows even if provider cursor signals EOF.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Optional JPAR1 two left occurrences L1/L2 match ON against R1; only L1 passes post-join WHERE. Independent ordered LEFT reference outputs L1/R1 only, not synthetic NULL for L2. Delete a verified required right terminal/page in barrier-controlled fixture: no normal bounded prefix. Reviewer retains per-role completion, ON/WHERE outcomes scoped to synthetic occurrence identities and actual worker/page retirement.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-016

**Join wide exact key dedup guard.**

- **Input and exact expected result:** Qualified optional exact equijoin left one occurrence each for k=2^60 and k=2^60+1, right two occurrences for k=2^60+1. Independent typed pair oracle gives exactly two INNER pairs, both from second left key; any key hashing or display equality cannot collapse neighbors or duplicate occurrences
- **Scope, failure and reviewer evidence:** Missing right mandatory closure or wrong comparison domain refuses ordinary completion; no host-float merge or early output shortcut. Evidence includes role/occurrence identities and qualifier, not only projected output texts.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R086 | Review section |
| Concurrency | L29: JPAR1 exact parallel equijoin (R065) | Review section |
| Scalability | L20: literal candidate | Review context |
| Determinism | L31: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L83: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L33: Endpoint-version temporal range joins (R073) | Review section |
| Observability | L71: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L41: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F39F30A21F2C4880235B-9E73E878F3 | 14 | requirement_group |
| REQ-F39F30A21F2C4880235B-53D0C7ED15 | 19 | requirement_group |
| TEST-F39F30A21F2C4880235B-2B1D6194EB | 24 | evidence_group |
| TEST-F39F30A21F2C4880235B-48C4A42302 | 71 | evidence_group |
| TEST-F39F30A21F2C4880235B-A6A0BF138A | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L48–53, Implementation handoff R086; L52: Input JPAR1 admitted left/right occurrence streams, EqualityKey, frozen ON/WHERE and coverage plan; output private verified pairs and LEFT extensions. Route NULL-key left occurrences to their separate disposition, test exact key then ON for every tile, set had-ON before WHERE, and close only after mandatory role coverage. On failure release own page/pair reservations after quiescence. Fixture: sole ON-TRUE pair filtered by WHERE yields no synthetic NULL-right row; a verified empty right role doe […] | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Use qualified equality/hash only under matching domains, apply residual UNKNOWN as non-match and retain duplicates unless operator declares otherwise.; existing IDs REQ-F39F30A21F2C4880235B-9E73E878F3, REQ-F39F30A21F2C4880235B-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L102–107, Dependency and authority boundary R127; L106: Consume admitted typed logical join and role-qualified input streams through existing query/catalog/model/index abstractions, with no concrete storage or dispatcher dependency. Join owns private pair/NULL-extension staging; executor/final security fence owns release. Missing mandatory right/left role proof or wrong comparator refuses completion, not a synthetic extension or partial rows even if provider cursor signals EOF.; existing IDs TEST-F39F30A21F2C4880235B-A6A0BF138A | Review applicability and completeness |
| Failure/recovery | L84–89, Failure decisions R112; L88: If verified right role is fully empty, the admitted LEFT join may privately produce one NULL-right extension per approved left occurrence then evaluate WHERE. If right terminal proof is absent or belongs to another attempt, executor refuses normal completion and no extension may be inferred, even after valid early pairs. Drain owned readers and scratch, retaining charges through physical release while caller transaction owner remains unchanged. | Review applicability and completeness |
| Acceptance evidence | L108–113, Implementation evidence packet R132; L112: Optional JPAR1 two left occurrences L1/L2 match ON against R1; only L1 passes post-join WHERE. Independent ordered LEFT reference outputs L1/R1 only, not synthetic NULL for L2. Delete a verified required right terminal/page in barrier-controlled fixture: no normal bounded prefix. Reviewer retains per-role completion, ON/WHERE outcomes scoped to synthetic occurrence identities and actual worker/page retirement.; existing IDs TEST-F39F30A21F2C4880235B-A6A0BF138A | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-F39F30A21F2C4880235B-9E73E878F3, REQ-F39F30A21F2C4880235B-53D0C7ED15 and existing verification identifiers TEST-F39F30A21F2C4880235B-A6A0BF138A are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Two authorized typed streams and scoped join predicate → multiplicity-preserving pairs and qualified frontier.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [filter.contract.md](filter.contract.md) · [rules.contract.md](../optimizer/rules.contract.md).

### Normative behaviour and paired acceptance

**REQ-F39F30A21F2C4880235B-R153-01.** MUST count only TRUE ON matches and null-extend LEFT rows solely when no source match passes ON

**TEST-F39F30A21F2C4880235B-R153-01 (NotRun; verifies REQ-F39F30A21F2C4880235B-R153-01).** NotRun: One left row, right rows with FALSE and UNKNOWN ON; assert exactly one null-extended row.

**REQ-F39F30A21F2C4880235B-R153-02.** MUST preserve duplicate qualifying matches and refuse incompatible equality projection

**TEST-F39F30A21F2C4880235B-R153-02 (NotRun; verifies REQ-F39F30A21F2C4880235B-R153-02).** NotRun: Two right rows qualify same key: assert two pairs; repeat incompatible comparator and assert reference or typed refusal, not approximate merge.

### Applicability and remaining decisions

SQL-J1 or other independently qualified join profile; no implicit parallel or provider guarantee.

**Open before D4:** Independent comparator parity and coherent frontier evidence remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Existing SQL-J1 candidate, not active. Preserve Q0 one-relation contract, prior SQL0/SDL authority and legacy fixture meanings. No source or graph additions are proposed.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [103-sqlj1-plan-parity-and-failures.md](../../../../docs/implementation/103-sqlj1-plan-parity-and-failures.md).

**REQ-F39F30A21F2C4880235B-R169-01.** The join operator MUST use only injected qualified immutable role iterators; keep per-left matched-ON state independent from WHERE and bind right exhaustion to that exact outer key, right role and same parent. Closing a right child with uncertain drain cannot synthesize EOF or authorize publication.

**TEST-F39F30A21F2C4880235B-R169-01 (NotRun; verifies REQ-F39F30A21F2C4880235B-R169-01).** NotRun: Two outer rows share an equal join key: left A has an exhausted right scan with zero matches, B sees a lost right close after an invalid/missing page. The witness for A cannot null-extend B and no partial success escapes.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Selected existing join.rs only adds stage for this local execution cell; JPAR1, temporal and mixed workloads remain strictly separate. Inputs: role-distinct immutable descriptors and cursor recipes bound to one Transaction attempt, typed identical-domain equijoin and optional ON residual and WHERE, preauthorized explicit typed projection, child grants. Child right cursor reused only by closing then freshly starting at original right role/PK beginning per left; no provider requery at head. Internal per-left had_on starts false, flips on exact equality True plus residual True before WHERE, persists across right pages. Unknown equality/residual is no real match; no cast or omitted-page optimization. Complete deterministic output left PK then right PK; duplicate projections retained.

Controlling design references: [102-sqlj1-join-execution-and-order.md](../../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [103-sqlj1-plan-parity-and-failures.md](../../../../docs/implementation/103-sqlj1-plan-parity-and-failures.md) · [104-sqlj1-goldens-and-qualification.md](../../../../docs/implementation/104-sqlj1-goldens-and-qualification.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [pipeline.contract.md](pipeline.contract.md).

**REQ-F39F30A21F2C4880235B-R170-01.** Join MUST retain existing staged pairs privately and never synthesize a LEFT extension until demanded right EOF and checked drain; observed right row containing a stored nullable field remains real and distinguishable via right PK when projected.

**TEST-F39F30A21F2C4880235B-R170-01 (NotRun; verifies REQ-F39F30A21F2C4880235B-R170-01).** NotRun: Across two right pages, one real ON match rejected by WHERE then only nonmatches: no synthetic row. Repeat with zero real ON and complete right scan: exactly one virtual extension. Fail right drain on second left after staging multiple pairs: no public output.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 221 — exact local SQL-J1 owner integration

**REQ-F39F30A21F2C4880235B-R221-JOIN-01.** Retain separate role/field/purpose identity for equality and all residual/WHERE/projection references, canonical SQL role names and expected relation IDs, resolve only owner-lent immutable selected descriptors. Validate both exact declared join domains and every predicate node/contiguous typed parameter slot globally across ON and WHERE, including unreachable branches. One nested left-PK/right-PK walk over original Transaction replay scanner: equality True then residual True sets had_on before WHERE, UNKNOWN never matches; synthetic right NULL extension only after right EOF and checked finish_outer drain when no ON True; apply WHERE once to synthetic. No right traversal for actual empty left, with both-role owner admission already required. Stage every matching occurrence as distinct charged row; grow by actual demand with checked preallocation and moves only, no Cartesian product or semantic cap. Output schema retains exact qualified alias/field labels, stable field IDs and right result nullable for LEFT; one metadata envelope even zero rows, separate from Q0/aggregate. Original read, clock, authorization, drain and final transfer remain Transaction/Core-owned. Every error discards existing prefix/values with checked cleanup; no public result prefix, fallback, reordering or deduplication.

**TEST-F39F30A21F2C4880235B-R221-JOIN-01 (Pass; verifies REQ-F39F30A21F2C4880235B-R221-JOIN-01; local scope).** Four selected local kernel/structural cases pass: exact shared parameter inventory and incompatible/unused argument refusal, same raw field ID distinct qualified role and LEFT schema nullability, exact-demand charged duplicate-preserving row movement with refused budget clearing prefix. Preauthorization role-use deduplication compares public normalized field spelling only, including missing sentinel names, so distinct absent fields retain distinct inventory slots and the same charged work as distinct discovered IDs. Regression join_pre_authorization_name_inventory_is_spelling_based_not_discovered_ids passed exact slots/work equality. The selected Query suite has 25 units and 1 clone compile-negative doctest; all-target -D warnings pass. Actual scoped host evidence is recorded below; the broader historical design vectors remain distinct.

Actual registered selected native cases actual_sqlj1_lj1_to_lj6_exact_order_null_extension_and_same_cut, actual_sqlj1_self_join_different_roles_and_replay_refusal, actual_sqlj1_role_denials_even_empty_left_and_broader_refusal, actual_sqlj1_cancellation_keeps_one_original_transfer_and_restores_backing, actual_sqlj1_typed_slot_projection_and_budget_refusals and actual_sqlj1_distinct_hidden_absent_pairs_keep_equal_budget_and_custody all pass against the genuine original Transaction scanner. Exact matched-before-WHERE/Null-extension/order, same-cut, two independent role uses, typed refusal, budget/hidden-absent nondisclosure and cancellation/transfer custody are observed. Do not infer every broader historical LJ or hosted test from these six named scoped tests; no wider provider/release credit.

Broader SQL-J1 ORDER/LIMIT, cross model, remote/durable, optimizer, partial outputs and hosted publication/CI remain separately gated.
