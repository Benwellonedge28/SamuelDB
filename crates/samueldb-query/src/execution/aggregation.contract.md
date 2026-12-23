---
document_id: "SDB-DOC-E0C3B936D9E6FC479649"
title: "Rust contract: crates/samueldb-query/src/execution/aggregation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 220
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/aggregation.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/aggregation.contract.md"
implementation_path: "crates/samueldb-query/src/execution/aggregation.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E0C3B936D9E6FC479649-C6867AC191","REQ-E0C3B936D9E6FC479649-7DB322AFFE","REQ-E0C3B936D9E6FC479649-R153-01","REQ-E0C3B936D9E6FC479649-R153-02","REQ-E0C3B936D9E6FC479649-R171-01","REQ-E0C3B936D9E6FC479649-R172-01","REQ-E0C3B936D9E6FC479649-R218-01","REQ-E0C3B936D9E6FC479649-R219-01","REQ-E0C3B936D9E6FC479649-R220-01"]
test_ids: ["TEST-E0C3B936D9E6FC479649-1190F25CA0","TEST-E0C3B936D9E6FC479649-0D13250ACB","TEST-E0C3B936D9E6FC479649-2097E7EB35","TEST-E0C3B936D9E6FC479649-R153-01","TEST-E0C3B936D9E6FC479649-R153-02","TEST-E0C3B936D9E6FC479649-R171-01","TEST-E0C3B936D9E6FC479649-R172-01","TEST-E0C3B936D9E6FC479649-R218-01","TEST-E0C3B936D9E6FC479649-R219-01","TEST-E0C3B936D9E6FC479649-R220-01"]
referenced_requirement_ids: ["F17","F47","F69","P054","P099"]
prior_document_sha256: "6a4942d7c6dd6fe079dd9a7ec4325e32fb4634cb558398144d691386dda3da4a"
source_revision: "Rev145"
coverage_status: "R172 GROUP0 typed Integer grouped design; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "23d5761d30e760c58eb3782785f1f06b6ac27aa9f48fdb8f6908a276a9ba64c9"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E0C3B936D9E6FC479649-C6867AC191","REQ-E0C3B936D9E6FC479649-7DB322AFFE"],"dependency":["TEST-E0C3B936D9E6FC479649-2097E7EB35"],"verification":["TEST-E0C3B936D9E6FC479649-2097E7EB35"]}}
paired_requirement_tests: [{"requirement":"REQ-E0C3B936D9E6FC479649-R153-01","test":"TEST-E0C3B936D9E6FC479649-R153-01","status":"NotRun"},{"requirement":"REQ-E0C3B936D9E6FC479649-R153-02","test":"TEST-E0C3B936D9E6FC479649-R153-02","status":"NotRun"},{"requirement":"REQ-E0C3B936D9E6FC479649-R171-01","test":"TEST-E0C3B936D9E6FC479649-R171-01","status":"NotRun"},{"requirement":"REQ-E0C3B936D9E6FC479649-R172-01","test":"TEST-E0C3B936D9E6FC479649-R172-01","status":"NotRun"},{"requirement":"REQ-E0C3B936D9E6FC479649-R218-01","test":"TEST-E0C3B936D9E6FC479649-R218-01","status":"Pass"},{"requirement":"REQ-E0C3B936D9E6FC479649-R219-01","test":"TEST-E0C3B936D9E6FC479649-R219-01","status":"Pass"},{"requirement":"REQ-E0C3B936D9E6FC479649-R220-01","test":"TEST-E0C3B936D9E6FC479649-R220-01","status":"Pass"}]
---

# Rust contract: crates/samueldb-query/src/execution/aggregation.rs

**Revision 042 P054:** [Candidate refinement](../../../../docs/implementation/222-p054-exact-sql-grouping.md). Existing authority remains controlling.

**SDL-TS1 seam:** SDL-TS1 distinguishes zero-valued exact sums, null-only buckets and genuinely empty buckets; a coverage gap cannot yield an ordinary aggregate. [Qualification](../../../../docs/implementation/144-sdl-ts1-fixtures-and-paths.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/execution/aggregation.rs` · **Owner:** [query authority](../../../../docs/implementation/crates/query.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F17](../../../../docs/implementation/features/F17.md), [F47](../../../../docs/implementation/features/F47.md), [F69](../../../../docs/implementation/features/F69.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed group keys, rows and exact numeric context → grouped aggregate output with qualified counts and SUM.

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Preserve bag multiplicity and SQL NULL handling, checkpoint state only under supported profile and never narrow exact sums to float.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
On unqualified types or exhausted spill, return typed failure instead of a partial total or default zero.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** For values NULL,3,3, COUNT(*) is 3, COUNT(value) is 2, SUM is 6, and empty SUM is NULL.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## PAR-LOCAL-AGG1 exact integer grouping (R063 candidate)

Admit exact arbitrary-width Integer COUNT and SUM only in this first parallel grouped-query profile. Worker partial state contains authorized group equality identity, canonical representative, row count, nonnull count, seen-nonnull and exact sum plus verified coverage, not user output. Merge each planned part once in plan ordinal with exact additions, OR seen, and existing least canonical representative. An ungrouped empty input yields one result row, grouped absent groups no row; SUM is Null only if no nonnull values globally, never a default zero. No AVG, DISTINCT, float or independently rounded worker state. Pure-total typed inputs and sufficient worst-case bounds required; any failed mandatory part gives no normal result. Do not declare whichever error finished first to be serial parity. Fixture [huge,Null] and [−huge,Null] in opposite arrival orders yield counts 4/2 and SUM exact zero. All-Null gives Null, and insufficient intermediate budget refuses even if mathematical final value is zero.

## Exact binary SQL set operations (R077)

For exact nonnegative counts L,R use L+R, min(L,R), max(L−R,0) for ALL; DISTINCT uses presence union, intersection, left exclusion. UNION ALL retains every representation; other forms select least complete canonical representative from union of both contributors for UNION DISTINCT or from left for INTERSECT/EXCEPT, repeating to required count. Not a claim of vendor-specific duplicate representation.

## Query semantics and completion (R080)

Track nonnull presence independently of exact partial sum. NULL-only produces NULL and [7,−7] produces 0. A late failed required partition cannot produce a normal successful envelope merely because an earlier group was complete.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-012](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-012), [M09-040](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-040).

Pin aggregate input type, group equality and exact reducer before processing relational groups or time buckets. For the authorized rows [NULL,7,−7] require COUNT(rows)=3, COUNT(value)=2 and SUM=0; for an all-NULL group require SUM=NULL. Record complete input coverage separately; a lost partition must refuse rather than treating it as an empty contribution. Rounded/distributed reductions need their own profile.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input PAR-LOCAL-AGG1 exact Integer group comparator, expected part set and charged partials; output private merged groups with exact COUNT and SUM. Validate scope/group roles, combine each verified part once in ordinal order with exact addition, preserve Null and representative rules, then seal. Discard private results on missing part or overflow of work grant. Fixture: [+N,NULL] and [−N] yield COUNT*=3, COUNT(value)=2 and SUM=0 regardless of arrival; a failed second part cannot yield a normal group.

## Paired interface R093 · Q15

[Integration rule Q15](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q15) · [Counterpart](../../../../crates/samueldb-query/src/reproducibility.contract.md).

Q15 producer for reproducibility validation. Seal result with typed exact occurrence counts, null states, ordered/unordered profile and completed coverage; keep work/failure disposition separately. Fixture: ungrouped empty emits COUNT 0 and SUM Null; a missing part emits no complete aggregation, even if private numbers match.

## Implementation acceptance R096-QUERY-13

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C13 exact post-merge NULL. In optional PAR-LOCAL-AGG1 feed two covered partitions A=[NULL,9],B=[−9,NULL] under frozen exact Integer group context. Complete merged evidence yields COUNT(rows)=4, COUNT(nonnull)=2, SUM=0 regardless of arrival. Change one partition to all Null plus omit required B proof; must refuse, not reduce private partials to Null or zero. Include partition identities/decision and sealed complete output only when covered.

## End-to-end schedule R102-Q04-2

[Implementation schedule Q04](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#q04) · [Step 1](../../../../crates/samueldb-query/src/execution/recursive.contract.md#end-to-end-schedule-r102-q04-1) · [Step 3](../../../../crates/samueldb-query/src/execution/mod.contract.md#end-to-end-schedule-r102-q04-3). Documentary acceptance only; not executed.

Q04 role 2. Run an independent optional PAR-LOCAL-AGG1 attempt N in the same test harness, with verified exact partitions [7,NULL] and [−7]. Stage COUNT(rows)=3 and SUM=0 only once both mandatory roles are covered. Control present G's previously verified graph EOF as N's missing part: reject wrong attempt/result class, release N-owned scratch, never report successful zero or NULL because another operator finished.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Record qualified part identities, exact row/nonnull counts, per-part sums and final complete result for independently fired PAR-LOCAL-AGG1. Use an integer reference fold over [7,NULL,−7] for COUNT 3, nonnull 2, SUM 0 and over all Nulls for Null SUM. A reused graph EOF, counted duplicate part, or output before complete part coverage is a failure even if final displayed sum coincides.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Accept exact admitted reducer and scope, verified ordered part identities and authorized input values; reserve checked buffers before folding. Return completed private group states only after mandatory cover, then allow executor to publish typed output. A part with wrong attempt or absent required completion cannot be silently combined or skipped; avoid approximate/host-float fallback when exact intermediate budget fails.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Complete admitted exact partitions can merge [7,NULL] and [−7] into row count 3 and SUM zero; Null-only remains distinct. Missing role, contradictory duplicate proof or insufficient exact intermediate budget blocks normal aggregate even if private final number would happen be zero. Release owned partials and drain before refund; retry via fresh admitted exact attempt at same cut, not rounded fallback, partial result or reuse of incomplete worker summary.

## Master clause reconciliation R117 M09-012

[Pinned master clause M09-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L370-L370) · [Reconciliation register](../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m09-012). Reviewed-partial; design only, runtime NotRun.

Use normalized exact Integer meaning and the frozen typed group identity independently of presentation when validating partial completion. A partial with nonnull count zero must carry the empty SUM state; numeric zero in a purported nonempty aggregate cannot substitute for empty even when final display would be Null. Validate this invariant before merging counts, preserve grouped versus ungrouped mode, and refuse inconsistent partial rather than masking it in final result.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later optional exact serial/parallel aggregation; PAR-LOCAL-AGG1 is explicitly qualified beyond initial typed G1-V and SQL0. Require complete partition identity, exact independent Integer reference counts/sums with all-Null vs zero, failure/resource-release proof. While gated refuse group reducers, and no rounded/partially sealed aggregate path claims equivalence or activates native workers.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use exact query-bound reducer, numeric/types interfaces and authorized typed input role evidence; no direct worker implementation or floating backend under a default feature. Exact reducer verifies every required part and owns private scratch; approved execution/policy gate owns output. Incomparable contexts, lost cover or exceeded exact work budget refuse without switching to rounded values or partial sums.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Optional exact PAR-LOCAL-AGG1 fixture A=[7,NULL], B=[−7] under complete scoped proofs. Independent exact fold yields COUNT rows 3, nonnull 2, SUM 0, and verifies all-NULL alternative SUM Null. Inject duplicate A or substitute graph attempt EOF for B: neither counts B nor releases success. Keep part identities, merger exact state, typed outcome and returned worker scratch proof.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-015

**Later grp cancellation exact.**

- **Input and exact expected result:** Admitted PAR-LOCAL-AGG1 Integer group: A=[2^100+3,NULL], B=[−2^100]. Independent fold COUNT(*)=3, COUNT(value)=2, SUM=3 despite arbitrarily large signed intermediates. Complete both authorized parts before releasing; all-Null alternative yields Null SUM, not zero
- **Scope, failure and reviewer evidence:** Underfunded exact intermediate storage or absent part refuses even if predicted final small; no float/rounded reduction. Save per-part exact values/result or scoped digests and absence of complete output on failure.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L103: Dependency and authority boundary R127 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L79: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L49: Implementation handoff R086 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | L33: literal candidate | Review context |
| Determinism | L33: literal candidate | Review context |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L85: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L97: Release qualification relevance R124 | Review section |
| Observability | L73: Implementation sign-off evidence R103 | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L43: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E0C3B936D9E6FC479649-C6867AC191 | 16 | requirement_group |
| REQ-E0C3B936D9E6FC479649-7DB322AFFE | 21 | requirement_group |
| TEST-E0C3B936D9E6FC479649-1190F25CA0 | 26 | evidence_group |
| TEST-E0C3B936D9E6FC479649-0D13250ACB | 73 | evidence_group |
| TEST-E0C3B936D9E6FC479649-2097E7EB35 | 109 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L50–55, Implementation handoff R086; L54: Input PAR-LOCAL-AGG1 exact Integer group comparator, expected part set and charged partials; output private merged groups with exact COUNT and SUM. Validate scope/group roles, combine each verified part once in ordinal order with exact addition, preserve Null and representative rules, then seal. Discard private results on missing part or overflow of work grant. Fixture: [+N,NULL] and [−N] yield COUNT*=3, COUNT(value)=2 and SUM=0 regardless of arrival; a failed second part cannot yield a normal g […] | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Preserve bag multiplicity and SQL NULL handling, checkpoint state only under supported profile and never narrow exact sums to float.; existing IDs REQ-E0C3B936D9E6FC479649-C6867AC191, REQ-E0C3B936D9E6FC479649-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L104–109, Dependency and authority boundary R127; L108: Use exact query-bound reducer, numeric/types interfaces and authorized typed input role evidence; no direct worker implementation or floating backend under a default feature. Exact reducer verifies every required part and owns private scratch; approved execution/policy gate owns output. Incomparable contexts, lost cover or exceeded exact work budget refuse without switching to rounded values or partial sums.; existing IDs TEST-E0C3B936D9E6FC479649-2097E7EB35 | Review applicability and completeness |
| Failure/recovery | L86–91, Failure decisions R114; L90: Complete admitted exact partitions can merge [7,NULL] and [−7] into row count 3 and SUM zero; Null-only remains distinct. Missing role, contradictory duplicate proof or insufficient exact intermediate budget blocks normal aggregate even if private final number would happen be zero. Release owned partials and drain before refund; retry via fresh admitted exact attempt at same cut, not rounded fallback, partial result or reuse of incomplete worker summary. | Review applicability and completeness |
| Acceptance evidence | L110–115, Implementation evidence packet R133; L114: Optional exact PAR-LOCAL-AGG1 fixture A=[7,NULL], B=[−7] under complete scoped proofs. Independent exact fold yields COUNT rows 3, nonnull 2, SUM 0, and verifies all-NULL alternative SUM Null. Inject duplicate A or substitute graph attempt EOF for B: neither counts B nor releases success. Keep part identities, merger exact state, typed outcome and returned worker scratch proof.; existing IDs TEST-E0C3B936D9E6FC479649-2097E7EB35 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E0C3B936D9E6FC479649-C6867AC191, REQ-E0C3B936D9E6FC479649-7DB322AFFE and existing verification identifiers TEST-E0C3B936D9E6FC479649-2097E7EB35 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Admitted typed bag and exact numeric context → exact grouped counters and sums.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [spill.contract.md](spill.contract.md) · [time_buckets.contract.md](time_buckets.contract.md).

### Normative behaviour and paired acceptance

**REQ-E0C3B936D9E6FC479649-R153-01.** MUST retain multiplicity and SQL NULL distinctions under the qualified aggregate

**TEST-E0C3B936D9E6FC479649-R153-01 (NotRun; verifies REQ-E0C3B936D9E6FC479649-R153-01).** NotRun: Group [NULL, 7, 7, -14]; assert nonnull count 3 and exact sum zero, distinct from null-only group.

**REQ-E0C3B936D9E6FC479649-R153-02.** MUST fail explicitly if protected accumulator or spill budget is exhausted rather than returning partial total

**TEST-E0C3B936D9E6FC479649-R153-02 (NotRun; verifies REQ-E0C3B936D9E6FC479649-R153-02).** NotRun: Inject spill exhaustion after receiving two values of a three-value group; verify no successful total or default zero.

### Applicability and remaining decisions

Exact SQL or independently qualified SDL-TS1 aggregation; no floating narrowing or missing coverage completion.

**Open before D4:** Exact oracle and spill exhaustion tests remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

First local typed global G1-V-AGG0 (agg0-global) candidate only, independently opt-in, no SQL/SDL, WHERE, group, window, DISTINCT, order, spill or parallel. Borrow one authorized immutable G1-V relation Read; consume every qualified source row once in owner order. Input nonempty ordered typed aggregate list: COUNT(*) exact nonnegative arbitrary-width Integer increments once per visible authoritative occurrence; COUNT(field) same result type counts non-Null admitted Q0 scalar values; SUM(field) only exact Integer, nullable result, accumulate exact arbitrary-width signed sum. Missing field/invalid carrier is typed failure, not Null. Physical duplicates by legitimate distinct keys count separately; repeated aggregate outputs preserve requested column order/multiplicity. CompleteAggregate is a disjoint one-row carrier with synthetic positional output slots, never stored FieldIds, while borrowing the same generic Q0 owner transfer and charged result envelope. Empty authorized complete input emits one row with each COUNT zero, each SUM typed Null; all-Null produces same SUM Null, possibly nonzero row count. Track seen-nonnull independently of sum, so [+x,-x] yields exact zero. No row for an unqualified/failed attempt.

Controlling design references: [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [87-g1v-resources-errors-and-cv1.md](../../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [bigint.contract.md](../../../samueldb-numeric/src/bigint.contract.md) · [budget.contract.md](../../../samueldb-resource/src/budget.contract.md).

**REQ-E0C3B936D9E6FC479649-R171-01.** Reducer MUST use checked resource-accounted Numeric exact addition for each visited input, preserve a private charged accumulator and result slots, and expose only a complete one-row qualified result after Q0 owner finish.

**TEST-E0C3B936D9E6FC479649-R171-01 (NotRun; verifies REQ-E0C3B936D9E6FC479649-R171-01).** NotRun: Ordered requests COUNT(*), SUM(i), COUNT(i), SUM(i); inputs two distinct keys with i=3 and one with Null yields [3,6,2,6]. Also empty [0,typed Null,0,typed Null] and [very large n,-n] gives exact zero; deny intermediate limb grant before cancellation-to-zero and return no aggregate row.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

GROUP0 (agg0-grouped), separate default-off typed volatile relation aggregation, uses one nullable Integer group key. CompleteGroupedAggregate has ordered synthetic positional columns: key then request-ordered CountRows, CountField and SumInteger slots, retaining repeated requests separately and allocating no FieldIds. CountRows and nonnull CountField exact arbitrary-width nonnegative Integer; CountField only existing admitted Q0 scalar operands, SumInteger exact signed Integer or typed Null when no nonnull operand. Null key is one group, ordered after numeric Integer keys; no intrinsic Null equality rewrite or ordering change in other profiles. Empty qualified source emits zero groups; equal mathematical zero with seen nonnull stays exact zero. Distinct PK occurrences count independently. Maintain a private capacity-checked ascending vector of entries each containing a charge-owned key and reducer state. Read input key as a borrow, use checked fallible manual lower-bound search with exact existing Numeric comparator on integers and explicit Null-last comparison; check low+(high-low)/2 and each inspected key/comparison grant, not infallible binary_search_by or user callback. On equal update exact counts/sum by resource-accounted arithmetic with private temporary results; do not copy existing key. On absent: compute checked new length, index and shift work, prove spare already reserved table backing and reserve owned key/reducers before insertion, then move entries in order without allocation, comparison or cloning in the shift. First GROUP0 uses the fixed-per-attempt admitted measured backing specified in the handoff. No table growth during the scan; full table refuses a new group, while existing group updates remain eligible separately. Unqualified excess never enters the vector or output. Key/accumulator/result backing lifetimes remain separately charged; no arbitrary semantic cap. Final projection walks same vector and moves backing/admitted owned values into charged result; if a distinct copy is needed it must be separately reserved and bounded. No final sort, spill, hash, callback or parallel merge.

Controlling design references: [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [87-g1v-resources-errors-and-cv1.md](../../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [comparison.contract.md](../../../samueldb-numeric/src/comparison.contract.md) · [bigint.contract.md](../../../samueldb-numeric/src/bigint.contract.md) · [reservation.contract.md](../../../samueldb-resource/src/reservation.contract.md) · [budget.contract.md](../../../samueldb-resource/src/budget.contract.md).

**REQ-E0C3B936D9E6FC479649-R172-01.** The GROUP0 reducer MUST consume authorized rows once; use exact nullable Integer equality, checked lower-bound and preflight slot capacity/shift/limb work before effects, maintain stable ascending numeric order and publish only complete checked groups through owner finish.

**TEST-E0C3B936D9E6FC479649-R172-01 (NotRun; verifies REQ-E0C3B936D9E6FC479649-R172-01).** NotRun: Rows arrive keys Null, +N, -2, +N, -2 with reducers i Null,3,7,-3,-7. Expect group order -2,+N,Null, CountRows 2/2/1, CountField 2/2/0, SUM 0/0/typed Null. Then deny shift or owned-key grant for new -3 before a populated prefix; no private partial update accepted or public groups. Compare empty complete zero groups, no invented Null group.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 218 — isolated AGG0 exact reducer candidate (not activated)

The scoped R171 global reducer is implemented as a private scratch candidate. This
is not a new package, feature, authorization, active query mode, or complete
result-transfer class. The local test inclusion is deliberately absent from the
cumulative selected runtime candidate until the real owner integration exists.

**REQ-E0C3B936D9E6FC479649-R218-01.** A nonempty ordered reducer list MUST be
validated against the already-authorized unique input slots, retain count and
sum state in charged vectors and Numeric limbs of the exact attempt, and reject
foreign ledger/attempt use, missing carriers and incompatible declared domains.
Use BigInt addition for both row/non-Null counts and signed Integer SUM; do not
promote, narrow, merge duplicates or infer a number from missing input.
Null SUM denotes no non-Null occurrence and differs from an observed exact
zero. CountField counts false, zero and empty values as non-Null. Consume each
private state on observation; any refusal drains all previous and partial
updates, not merely the last mutation. Private positional output owns a
checked exact-sized row buffer, independent of the source; this is not a stored
FieldId or CompleteAggregate publication. Any result staging refusal drains
both remaining state and staged nested values. Do not expose a partial count
or aggregate. Cleanup failures supersede ordinary refusal. Numeric/Resource
remain the arithmetic and allocation owners.

**TEST-E0C3B936D9E6FC479649-R218-01 (Pass; verifies REQ-E0C3B936D9E6FC479649-R218-01,
isolated reducer scope only).** Eight local Rust tests in the temporary
test-only module inclusion passed under the existing selected Q0 dependency
closure on Linux x86_64 Rust 1.97.1. They cover ordered repeated reducers and
multiplicity, exact empty/all-Null outputs, all six scalar domains for COUNT,
a signed 2^100 cancellation, count arithmetic above u64 using an expressly
injected private count (not a physical 2^64-row scan), invalid/missing and
nonnullable Null input, required intermediate memory refusal, partial row and
result staging memory refusal, and foreign ledger and sibling-attempt refusal.
Original resources were checked released. Selected Query Clippy all-targets
-D warnings also passed. These tests exercise the private kernel, not the
real scanner, authorization gate, aggregate result class, owner cancellation
race, or native host entry.

Remaining integration: an approved disjoint CompleteAggregate transfer
representation, original read/attempt relationship and positional output
contract, authoritative exhaustive scanner and drain proof for zero or more
input fields, original cancellation checkpoints, sole Core transfer and nested
custody, and exact selected default-off agg0-global graph. R171 end-to-end
tests, GROUP0 and broader aggregate modes remain NotRun; no feature,
dependency, workspace, main branch, runtime profile or hosted CI changed.


## Revision 219 — typed AGG0 approved owner interface

**REQ-E0C3B936D9E6FC479649-R219-01.** The approved AGG0 owner interface now selects this reducer through the static Agg0ReferenceExecutor. Bind exact field IDs from the preauthorized owner role inventory, check declared Integer SUM and every scalar domain, and use only actual lending aggregate operands (no structural row count or predicate vectors). Checkpoint at original scanner boundaries and settle every lending row before next/checkpoint. Stage distinct CompleteAggregate=Vec<opaque AggregateOutputRow> containing exactly one charged synthetic row, charged ordered descriptors, and owned values; descriptors carry zero-based checked u64 position, Integer type and nullable iff SUM. CountField repeated roles remain distinct. Outer retained metadata, row ticket, descriptor and scalar descendants are checked against same exact lineage. Resource or cleanup failure drains all private state and must not release partial output. Only original Transaction may prove exhausted/drained scan and Core may transfer; the reducer never asserts completion. Explicit consuming release_aggregate disposes nested values and exact tickets.

**TEST-E0C3B936D9E6FC479649-R219-01 (Pass; verifies REQ-E0C3B936D9E6FC479649-R219-01; local scope).** Run the eight existing reducer kernel tests plus agg0_exact_intent_and_synthetic_backing_shape_are_disjoint (typed positions and shape tamper refusal) and agg0_nested_sibling_ticket_cannot_be_sealed_as_complete (same-ledger sibling scalar refused after charged row staging). Actual registered-host/clock and owner gate evidence is separately required.

Pass in selected Query scope: all ten AGG0 units (eight original arithmetic/custody cases plus synthetic metadata/tamper and same-ledger nested sibling refusal) pass. Actual aggregate Query suite: 23 units + 1 compile-negative doctest; selected Clippy all targets -D warnings pass. Independent actual native host/scanner/drain/cancel/transfer and hosted qualification remain separately evidenced.

This is the narrow approved typed local global aggregate cell. Broader GROUP0, parallel, spill, SQL/SDL aggregate, durable and hosted evidence remain separate.


## Revision 220 — exact GROUP0 narrow typed owner handoff

**REQ-E0C3B936D9E6FC479649-R220-01.** Group0Prepared contains immutable ordered reducer/operand bindings and key ID plus a fixed measured charged table of exactly the caller-selected capacity C, preallocated on exact original lineage before physical scan. C=0 is legal, equal keys still update at full C while absent new keys refuse. Only nullable declared Integer group field admitted. Compare exact Numeric integers via checked lower bound, Null last; validate every visited key/operand and checked shift/index/limb budget. Precharge shift and reserve private owned key/reducer state before any existing entry movement. Use adjacent ownership swaps within initialized measured capacity; no allocation, comparator, clone or destructor during shift, no final sort. Equal group update preserves existing key. Private state consumes same authoritative row once; refusal destroys prior prefix. Stage existing ascending entries by moving charged key and reducer values into ordered synthetic rows; outer one envelope always includes charged schema independent of data row count (zero groups on empty, no invented group). Each output row holds exactly key first, request-ordered exact COUNT/SUM, repeated positions preserved. Schema key/SUM nullable Integer, COUNT nonnullable Integer. Validate strict key order and same nested lineage before sole original owner transfer; all failure paths settle remaining private state and staged rows, no prefix release.

**TEST-E0C3B936D9E6FC479649-R220-01 (Pass; verifies REQ-E0C3B936D9E6FC479649-R220-01; scoped).** Seven selected GROUP0 kernel/typed tests passed: wide signed/null-last ordered repeated reducers and exact zero/NULL; fixed full table repeated key and new-key refusal; C=0 empty schema and first-row refusal; separately exhausted shift charge and owned-key allocation cleanup; second output group budget refusal with no prefix; tamper order and sibling nested scalar denial; exact selector/nonzero key/nonempty reducer and distinct same-key operand role inventory. Selected Query total 20 units +1 compile-fail doctest, all-target Clippy -D warnings passed. Ordinary AGG0/SQL0/SDL0/Q0 regression suites passed. This does not qualify actual Security, physical exhaustion/drain, cancellation race or Core gate; those remain separately evidenced.

Broader grouped SQL/SDL, window, sorting, spill, remote/durable, parallel and hosted CI/release remain separately gated.
