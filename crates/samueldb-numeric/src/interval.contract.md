---
document_id: "SDB-DOC-F718AB88F11026F6F158"
title: "Rust contract: crates/samueldb-numeric/src/interval.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/interval.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/interval.contract.md"
implementation_path: "crates/samueldb-numeric/src/interval.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-F718AB88F11026F6F158-F7DBDA700C","REQ-F718AB88F11026F6F158-DBDCF8E3CB","REQ-F718AB88F11026F6F158-R148-01","REQ-F718AB88F11026F6F158-R148-02","REQ-F718AB88F11026F6F158-R193-01","REQ-F718AB88F11026F6F158-R194-01","REQ-F718AB88F11026F6F158-R195-01","REQ-F718AB88F11026F6F158-R233-01","REQ-F718AB88F11026F6F158-R235-01"]
test_ids: ["TEST-F718AB88F11026F6F158-14F7D18269","TEST-F718AB88F11026F6F158-880BE89DB8","TEST-F718AB88F11026F6F158-A6A0BF138A","TEST-F718AB88F11026F6F158-R148-01","TEST-F718AB88F11026F6F158-R148-02","TEST-F718AB88F11026F6F158-R193-01","TEST-F718AB88F11026F6F158-R194-01","TEST-F718AB88F11026F6F158-R195-01","TEST-F718AB88F11026F6F158-R233-01","TEST-F718AB88F11026F6F158-R235-01"]
referenced_requirement_ids: ["F44","P001","P002","P099"]
prior_document_sha256: "20b3dfab0e19e69e87210afffb1f82b47977c768a313996439eb52c72cb5b711"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f9ab863ea7b07dd48c9a28fa66ade8dec3923e886b483e03a71f0fa7a3cf247a"
paired_requirement_tests: [{"requirement":"REQ-F718AB88F11026F6F158-R148-01","test":"TEST-F718AB88F11026F6F158-R148-01","status":"NotRun"},{"requirement":"REQ-F718AB88F11026F6F158-R148-02","test":"TEST-F718AB88F11026F6F158-R148-02","status":"NotRun"},{"requirement":"REQ-F718AB88F11026F6F158-R193-01","test":"TEST-F718AB88F11026F6F158-R193-01","status":"NotRun"},{"requirement":"REQ-F718AB88F11026F6F158-R194-01","test":"TEST-F718AB88F11026F6F158-R194-01","status":"NotRun"},{"requirement":"REQ-F718AB88F11026F6F158-R195-01","test":"TEST-F718AB88F11026F6F158-R195-01","status":"NotRun"},{"requirement":"REQ-F718AB88F11026F6F158-R233-01","test":"TEST-F718AB88F11026F6F158-R233-01","status":"NotRun"},{"requirement":"REQ-F718AB88F11026F6F158-R235-01","test":"TEST-F718AB88F11026F6F158-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Select finite/unbounded/split profiles and separate exact endpoint representation/codec, not implicitly enabled."}
r194_review: {"disposition":"D4 candidate within exact named Numeric-local scope; owner approval pending","remaining_gate":"Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation."}
approved_design_scopes: ["IRAT-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-numeric/src/interval.rs

**Revision 042 P002:** [Candidate refinement](../../../docs/implementation/212-p002-disjoint-interval-sets.md). Existing authority remains controlling.

**Revision 042 P001:** [Candidate refinement](../../../docs/implementation/211-p001-unbounded-intervals.md). Existing authority remains controlling.

**Revision 040 controlling candidate:** [Profile](../../../docs/implementation/190-exact-rational-intervals.md) extends the existing contract without changing crate authority.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/interval.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F44](../../../docs/implementation/features/F44.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Numeric value, source/target context and declared resources → checked exact/rounded result

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use typed unit/precision/representation, checked finite computations and explicit rounding/flags

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidValue/Inexact/OutOfBudget; no ambient float or unlimited expansion

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reject unsupported precision and preserve exact synthetic expected value
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact affine uncertainty envelopes (R072)

First measurement envelope is one finite exact closed interval [lo,hi] containing the measured point. Singleton is valid evidence of a singleton range only; Unknown uncertainty is tagged separately and cannot be encoded as [x,x]. Positive affine slope preserves ordering. Do not infer confidence, independence, distribution or covariance from a closed range.

## Exact arithmetic boundaries and executable counterexamples (R081)

If zero belongs to either nonempty operand and zero is a product extremum, include it even when endpoint-pair checks alone find no included witness; for {0}×(1,2), output {0}. Conversely [0,1)∪(1,2] has a hole at 1 and must refuse one-interval union; the separately requested hull may include 1. Excluded zero at divisor boundary is not silently converted into a finite reciprocal.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M10-057](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-057), [M39-057](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-057).

Bind both endpoints under one comparable numerical context and validate containment/ordering before construction. For approximate interval arithmetic outward direction needs explicit qualified endpoint rounding; never use nearest rounding to claim containment. Test exact [1,2]+[−3,−1]=[−2,1]; division over an interval containing zero is outside the qualified exact division domain rather than finite arbitrary output.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

IntersectRationalIntervals takes validated canonical endpoints, own finite or separately negotiated unbounded profile, inclusion flags and grant. Choose maximum lower/minimum upper, using logical AND for inclusions when same bound; if reversed or tied with an open side emit the profile's canonical Empty. Fixture [0,2]∩[2,3] yields singleton [2,2], [0,2)∩[2,3] is Empty, and a closed infinity must refuse input rather than get normalized into an open bound.

## Paired interface R092 · N08

[Integration rule N08](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n08) · [Counterpart](../../../crates/samueldb-numeric/src/measurement_context.contract.md).

N08 → crates/samueldb-numeric/src/measurement_context.contract.md. BuildFiniteClosedUncertainty takes point and validated ordered finite exact endpoints with one numerical context. Require lo≤point≤hi and retain both inclusive endpoints; an explicit unknown-uncertainty variant never enters this interval constructor. Fixture point 2 with [1,3] passes, [3,4] refuses, and a singleton cannot be fabricated from absence of uncertainty evidence.

## Implementation acceptance R094-MODEL-11

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#model). This card is proposed; implementation and runtime observation remain unverified.

In qualified finite exact intervals, (−2,−1]×[2,3) yields (−6,−2] because lower endpoint is unattained and upper attained. Verify tied/zero membership behavior only under its profile; finite division of [1,2] by (0,1] refuses rather than widening to infinity. A separately admitted P001 engine is needed for a valid open-infinite result and no extra endpoint is emitted on failure.

## End-to-end schedule R102-N05-1

[Implementation schedule N05](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n05) · [Step 2](../../../crates/samueldb-types/src/composite.contract.md#end-to-end-schedule-r102-n05-2) · [Step 3](../../../crates/samueldb-numeric/src/digit_count.contract.md#end-to-end-schedule-r102-n05-3). Documentary acceptance only; not executed.

N05 role 1/3 · In optional finite N-INTERVAL1 multiply [−12,−10] by [1,3], yielding exact [−36,−10] with both endpoints attained and canonical rational representation. Stop before validating all comparison products or while budget is exhausted and return no approximate widened interval. A different context or invalid reversed bounds is not normalized into this result.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Qualify finite N-INTERVAL1 multiplication against R102-N05 [−12,−10]×[1,3] with independently enumerated four endpoint products −12,−36,−10,−30. Verify inclusive endpoints [−36,−10], both attained, and exact Rational tag evidence. Control [1,2]÷(0,1] must refuse under finite profile; any implicit unbounded widening, approximate bound, or candidate returned after cancellation blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Consume exact qualified Rational endpoints, inclusion evidence and explicit finite N-INTERVAL1 versus separately qualified unbounded P001 operation. Check endpoint topology/domain and resource admission before evaluating and normalizing results, then hand exact interval/Empty to the typed caller. An excluded zero divisor endpoint can block finite division; no automatic unbounded promotion, implicit wider hull or numeric comparator authorization.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

The finite interval kernel distinguishes canonical Empty from a nonempty divisor containing zero: validate the invalid nonempty divisor even if the numerator is Empty, and refuse rather than returning Empty as an arithmetic shortcut. A divisor touching excluded zero also cannot produce a finite quotient under N-INTERVAL1 with a nonempty numerator. Drop private endpoint work; only an explicit separately qualified P001 request may seek an unbounded result, never automatic retry.

## Master clause reconciliation R118 M10-057

[Pinned master clause M10-057](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L550-L550) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m10-057). Reviewed-partial; design only, runtime NotRun.

For finite exact intersection select maximum lower/minimum upper, combining ties by endpoint inclusion, not by sampling or representational length. Example [0,1]∩(1,2] normalizes Empty, while [0,1]∩[1,2] is singleton [1,1]. Distinguish Empty result from invalid input interval, and check exact work/flags before transfer. Separate P001 unbounded endpoints do not silently qualify finite interval operations.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later N-INTERVAL1 finite Rational candidate: qualified endpoints and interval exactness are separate from first scalar Rational arithmetic. Missing interval descriptor, containment/bounds proof or supported divisor semantics refuses finite operation without widening, sampling or switching to P001 automatically. Exit needs independently checked closed/open, Empty, product extrema and zero-domain controls under [ exact rational intervals](../../../docs/implementation/190-exact-rational-intervals.md); initial scalar gates remain separate.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use existing resource/error edges and canonical Rational operations for exact finite interval proof and owned result; caller supplies separately qualified P001 versus finite profile rather than consulting a registry/storage dependency from numeric. Missing bound or admitted divisor proof refuses whole value; do not widen, transfer a partial interval, or add a types dependency to infer a replacement context.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

V132-INTERVAL-PRODUCT: finite exact N-INTERVAL1 computes [−2,0)×(−3,1]=[−2,6). Independent exact endpoint oracle has lower −2 attained (−2 times 1), upper 6 unattained (−3 excluded). Record canonical bound/inclusion tuple and grant-close trace; treating all endpoint products as included or producing one bound when interrupted blocks this profile. No unbounded/splitting inference.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-NUM-013 · FiniteExactInterval](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-013)
- [TYPE-NUM-014 · UnboundedExactInterval](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-014)
- [TYPE-NUM-015 · ExactDisjointIntervalSet](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-num-015)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: Inputs, outputs and ownership | Review section |
| Ownership | L13: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R129 | Review section |
| Requirements | L18: Behavior and invariants | Review section |
| Invariants | L18: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R110 | Review section |
| Data model | L14: literal candidate | Review context |
| Interfaces | L13: Inputs, outputs and ownership | Review section |
| Behaviour | L18: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R088 | Review section |
| Concurrency | L16: literal candidate | Review context |
| Scalability | L51: literal candidate | Review context |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L23: Failure and safety | Review section |
| Security | L23: Failure and safety | Review section |
| Errors | L23: Failure and safety | Review section |
| Recovery | L83: Failure decisions R113 | Review section |
| Serialization | L115: literal candidate | Review context |
| Compatibility | L95: Release qualification relevance R122 | Review section |
| Observability | L71: Implementation sign-off evidence R104 | Review section |
| Testing | L28: Observable acceptance | Review section |
| Acceptance criteria | L28: Observable acceptance | Review section |
| Traceability | L41: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-F718AB88F11026F6F158-F7DBDA700C | 18 | requirement_group |
| REQ-F718AB88F11026F6F158-DBDCF8E3CB | 23 | requirement_group |
| TEST-F718AB88F11026F6F158-14F7D18269 | 28 | evidence_group |
| TEST-F718AB88F11026F6F158-880BE89DB8 | 71 | evidence_group |
| TEST-F718AB88F11026F6F158-A6A0BF138A | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Optional N-INTERVAL1 finite exact Rational intervals; separately qualified P001 for unbounded; admitted endpoints/inclusion flags and operation → Empty or canonical interval/refusal.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [190-exact-rational-intervals.md](../../../docs/implementation/190-exact-rational-intervals.md) · [211-p001-unbounded-intervals.md](../../../docs/implementation/211-p001-unbounded-intervals.md) · [bigrational.contract.md](bigrational.contract.md) · [comparison.contract.md](comparison.contract.md).

### Normative behaviour and paired verification

**REQ-F718AB88F11026F6F158-R148-01.** MUST preserve inclusion semantics using exact endpoint comparisons. Intersection ties require both bound inclusions; product extrema include an attained zero when either nonempty operand contains zero. Validate all endpoints before operation.

**TEST-F718AB88F11026F6F158-R148-01 (NotRun; verifies REQ-F718AB88F11026F6F158-R148-01).** NotRun: intersect (-1,4] with [4,9) -> [4,4]; [-1,4) with [4,9) -> Empty; product (2,3) and [0,0] -> [0,0] even though first endpoints excluded.

**REQ-F718AB88F11026F6F158-R148-02.** MUST validate nonempty divisor containing zero even for Empty numerator. Finite division by excluded-zero endpoint for nonempty numerator refuses under N-INTERVAL1; do not silently widen, split or select P001.

**TEST-F718AB88F11026F6F158-R148-02 (NotRun; verifies REQ-F718AB88F11026F6F158-R148-02).** NotRun: Empty/[−1,1] refuses invalid divisor rather than Empty; [2,3]/(0,1] refuses finite-scope; [2,3]/[2,4] returns [1/2,3/2]. Reject closed infinity in finite profile.

### Applicability and open decisions

Not G1-V. Types own profile and encoding owns canonical Empty/endpoint bytes; no implicit scalar ordering or approximation.

**Open before D4:** Separate finite/unbounded/split capability review and charged extrema/reciprocal oracle required; broader outward-rounded contexts not claimed.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

For finite rational multiplication evaluate four endpoint products independently under checked comparison; select min/max and mark endpoint included if any attaining corner has both endpoints included, also mark a zero extremum included whenever either nonempty operand contains zero, including a singleton or included endpoint. Validate all operands; if multiplication has an Empty operand, return Empty after input validation. In division validate an invalid or zero-containing divisor even when numerator is Empty, in accordance with R148. In division with a nonempty divisor entirely on one side of zero, reciprocal reverses endpoint order and inclusion; apply multiplication. Reject divisor touching excluded zero for finite nonempty numerator per R148, retaining distinct unbounded/split profile.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [190-exact-rational-intervals.md](../../../docs/implementation/190-exact-rational-intervals.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md).

**REQ-F718AB88F11026F6F158-R193-01.** Interval extrema inclusion MUST be determined by all attaining combinations, not first tied corner.

**TEST-F718AB88F11026F6F158-R193-01 (NotRun; verifies REQ-F718AB88F11026F6F158-R193-01).** (−2,2] × [−1,1] yields [−2,2] because 2·(−1) and 2·1 attain extrema; [0,0] × (1,2) yields [0,0], not Empty. [2,4]/(1,2] yields lower 1 included, upper 4 excluded, exactly [1,4). Empty numerator and divisor [−1,1] still refuses invalid divisor; denominator (0,2] with nonempty [1,1] remains unsupported finite range.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Select finite/unbounded/split profiles and separate exact endpoint representation/codec, not implicitly enabled..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

Three mutually exclusive, separately proposed native mathematical cells: RND-Q1 (private quotient decision), CRAT-LOCAL1 (Numeric-local exact complex rational), IRAT-LOCAL1 (Numeric-local finite rational intervals). No public extension of Types, Query, SDL, SQL, CV1, AP1, persistent storage or default G1-V. Reuse existing private canonical BigInt/BigRational and resource/error-owned types; no foreign FFI, no new file, dependency, provider, code string or wire tag. Owner approval is required for each candidate. Build/runtime NotRun.

Exact selected library cell: inherit existing Rev158 G1-V numeric src roles arithmetic.rs, bigdecimal.rs, bigint.rs, bigrational.rs, comparison.rs, conversion.rs, digit_count.rs, formatting.rs, lib.rs, limb.rs, parsing.rs, precision.rs, sign.rs; append exactly ONE existing leaf (rounding.rs for RND-Q1, complex.rs for CRAT-LOCAL1, interval.rs for IRAT-LOCAL1). Total 14 numeric source roles each. All other optional source files excluded, including other two proposed leaves; ordinary G1-V remains at 13 with all three excluded. Candidate selector names in design only: numeric-rnd-q1, numeric-crat-local1, numeric-irat-local1; each defaults off, implies g1-v in the Numeric target only, rejects joint selection. Numeric direct edges are exactly resource and error, each using existing g1-v, defaults off; no dev/build/proc-macro/external dependency, new target or graph. Reuse existing x86_64-unknown-linux-gnu library target and edition2021; tests in private cfg(test) leaf, no added source path or test target. Actual source and graph not created or observed. Inherited dependency closure: Resource g1-v selects accounting.rs, admission.rs, backpressure.rs (synchronous complete-page admission only), budget.rs, estimate.rs, lib.rs, reservation.rs, usage.rs; excludes priority.rs. Error g1-v selects diagnostic.rs, error.rs, error_category.rs, error_code.rs, error_context.rs, lib.rs, result.rs. Exact normal workspace edges Numeric→Resource, Numeric→Error, Resource→Error; Error→none. Thus 14+8+7=29 existing source roles in each isolated cell (28 inherited, one distinct new Numeric leaf). No host/build/dev/proc-macro/external additions.

Use a currently admitted RequestGrant and immutable borrowed operands. Outer owner first validates handle and scope, action and this exact selected profile, then clock/cancel/lifetime/deadline using existing native order. A local checkpoint observes scope-valid grant/stop, then admits work for actual inspection, semantic validation and arithmetic; no verdict on uninspected inputs. InvalidValue is used for proved malformed domain and the established division_by_zero reason. Withhold incomplete results on Cancelled/Deadline/Expired/ResourceExhausted; Unsupported for admitted scope with an unselected operation/profile. Use checked grant/usize bounds before arithmetic or allocation, and explicit measured retained backing via resource-owned RetainedTicket and ChargedBuffer. Each existing exact BigInt/BigRational primitive consumes charged work and returns owned canonical result or G1vError. Hold child charges across simultaneous intermediate lifetimes; never treat future scratch release as available capacity. Use fallible copies for borrowed results, including zero/one constructors; no infallible allocating Clone. Dispose or settle partially staged owned results before returning tickets; if cleanup unconfirmed retain original custody. Revalidate at final local transfer; release whole result once, never a prefix. Numeric result is not database publication; no network, storage, schema or query authority. No work uses a mutable shared cache; deterministic serial reference arithmetic. No mathematical digit-count ceiling beyond actual resource grant and host capacity.

**Private semantic carrier and signatures:** FiniteInterval=Empty | Bounds {lower:BigRational,upper:BigRational,include_lower:bool,include_upper:bool}; immutable private. Make(l:&Rat,h:&Rat,il:bool,ih:bool,grant)→Result<FiniteInterval,G1vError> compares l,h exactly. l>h→InvalidValue; l=h with either endpoint excluded→Empty, otherwise canonical singleton; l<h retains copied endpoints and flags. All later operations accept only borrowed, qualified canonical FiniteInterval and admitted grant; output is owned interval through same result envelope, except Contains(I:&Interval,x:&Rat,grant)→Result<bool,...>, and Union→Result<UnionResult,...> with private UnionResult=Single(FiniteInterval)|DisjointResult (named existing mathematical disposition, no new shared error code/wire tag). Empty has no endpoint fields. Reuse copy under new grant when output equals input; no ownership alias or partial bounds. Presence of individual endpoints cannot be inferred from raw unknown bytes; no serialized input here.

**Deterministic rules:** Contains compares x against both extents, honoring inclusion at equality; Empty false. Intersection maximum lower/minimum upper; if tied lower or upper, AND corresponding inclusions; if lower>upper or equal with either boundary excluded, Empty (distinct from invalid input Make). Union: Empty identity; sort intervals by lower value and for equal lower honor OR of inclusions; if lower of later interval > upper of earlier then DisjointResult, and if equal, union single interval only if either touching endpoint included. Otherwise overlap; outer min lower/max upper and OR tied inclusions. Handle equal lower values carefully: compare upper to determine outer upper, not choose arrival-dependent result. Hull of nonempty operands uses same outer min/max and OR ties whether disjoint or not; Empty identity, explicit call only. Add lower+lower/upper+upper and AND respective endpoint inclusions. Subtract lower−other.upper and upper−other.lower, AND attaining inclusions, using charged sign-inverted copy and exact addition. Empty arithmetic propagates after validating admitted operand/domain. Multiply evaluate all four rational endpoint products privately, compare extrema exactly, mark inclusion if any tied corner has both its endpoints included. Also include an extremum equal to zero whenever either nonempty operand contains zero (including singleton/included endpoint/interior). Empty multiplication returns Empty. No intermediate interval returned if comparison or extrema proof fails.

**Division precedence:** Both operands must be valid canonical carriers under admitted work. If divisor nonempty, test zero membership first; contains zero → InvalidValue/division_by_zero even for Empty numerator. If divisor Empty, or numerator Empty with otherwise valid nonempty divisor excluding zero, return Empty. Nonempty numerator and divisor with excluded zero endpoint → Unsupported for finite profile (not divide-by-zero or automatic P001). Otherwise divisor entirely positive or negative with both bounds nonzero; construct reciprocal (1/h,1/l, ih,il) by charged exact rational division; multiply under same parent grant. All four products, the retained current extrema and reciprocal temporaries need simultaneous peak accounting until each disposed. A decision or equality of extrema cannot be inferred upon refused comparator work. Return a private pair of endpoints only once result is wholly canonical, retire nonselected products; no total ordering, interval splitting, outward rounding, implicit scalar conversion, infinity or host floats. Source/target wire and type IDs remain separate; no physical serialization.

**Independent oracle IR01–06:** Make(2,1,true,true) invalid; Make(1,1,true,false)=Empty; Make(1,1,true,true) singleton. Contains [1,2), with 1 true,2 false. Intersection [0,1) with [1,2] Empty; union [0,1) with [1,2] = [0,2], union [0,1) with (1,2] = DisjointResult; explicit hull = [0,2]. Equal lower intervals (0,2] and [0,1) union [0,2]. (1,3]+[2,4)=(3,7); (1,3]−[2,4)=(−3,1]. (−2,2]×[−1,1]=[−2,2]; (1,2)×[0,0]=[0,0]. [2,4]/(1,2]=[1,4); [2,4]/[−4,−2]=[−2,−1/2]; Empty/[−1,1] invalid, Empty/(0,1] Empty, [1,2]/Empty Empty, [1,2]/(0,1] Unsupported finite scope. Exhaust product grant or cancel after lower computed, no endpoint prefix or union status published; exact comparisons and child charge conservation checked. All Rust acceptance NotRun.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [error_code.contract.md](../../samueldb-error/src/error_code.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [190-exact-rational-intervals.md](../../../docs/implementation/190-exact-rational-intervals.md) · [bigrational.contract.md](bigrational.contract.md) · [comparison.contract.md](comparison.contract.md) · [arithmetic.contract.md](arithmetic.contract.md) · [lib.contract.md](../../samueldb-resource/src/lib.contract.md) · [lib.contract.md](../../samueldb-error/src/lib.contract.md) · [Cargo.toml.contract.md](../../samueldb-resource/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../samueldb-error/Cargo.toml.contract.md).

**REQ-F718AB88F11026F6F158-R194-01.** IRAT-LOCAL1 MUST produce exact private interval topology and endpoint arithmetic for the named operations, respecting zero membership/Empty/divisor precedence and atomic retained bounds.

**TEST-F718AB88F11026F6F158-R194-01 (NotRun; verifies REQ-F718AB88F11026F6F158-R194-01).** IR01–06: validate exact topology, disjoint vs hull, four corner tie inclusion, positive/negative denominator reciprocals, invalid/nonempty zero divisor vs Empty/excluded-zero cases, cancellation or resource refusal mid-extrema. Compare against independent rational oracle; check absence of partial retained bounds.

**Design handoff disposition:** D4 candidate within exact named Numeric-local scope; owner approval pending.

**Remaining gate:** Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion crates/samueldb-numeric/src/interval.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): IRAT-LOCAL1. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-F718AB88F11026F6F158-R195-01.** Preserve the approved role boundary for IRAT-LOCAL1; do not use its documented handoff to widen the component or assert execution.

**TEST-F718AB88F11026F6F158-R195-01 (NotRun; verifies REQ-F718AB88F11026F6F158-R195-01).** RV195-APPROVAL-interval.contract.md: verify this exact role against Rev194 scope membership IRAT-LOCAL1; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## R233 actual private candidate implementation boundary

An implemented IRAT-LOCAL1 private finite interval leaf retains exact canonical endpoints, inclusion flags, Empty and distinct DisjointResult. Exact comparator determines min/max and tied inclusions (AND for intersection, OR for hull/union), detects touching topology, and compares all four products; zero-member attainment is independent of open corner inclusion. Reciprocal division preserves the approved zero-member / Empty / excluded-zero precedence. Bounded whole output only, with explicit retirement of four product owners and reciprocal scratch. Caller supplies admitted checkpoint; before/result and intermediate product boundaries check cancellation, with no claim of interruption inside existing atomic Numeric kernels. Fixed inline closed enum envelopes deliberately avoid uncharged heap indirection; variable-width backing is Resource-owned and charged. Acceptance: all IR01–06 independent endpoint fixtures, mid-products cancellation and one work unit short of measured complete retained bound output; verify immediate or terminal owner conservation. No unbounded/split interval, rounding, public ordering, profile activation or codec.

REQ-F718AB88F11026F6F158-R233-01 / TEST-F718AB88F11026F6F158-R233-01 — runtime observation remains separate from this contract.


## R235 actual selected local owner integration

Private existing finite interval owner permits only immediate Numeric sibling access to Bounds/FiniteInterval, exact bound fields and make/contains/release for the approved UNIT-MEAS-LOCAL1 shared leaf route. No public reexport, no unconstrained or split interval, no caller-facing ABI. IRAT original behavior and graph preserved.

REQ-F718AB88F11026F6F158-R235-01 / TEST-F718AB88F11026F6F158-R235-01 — runtime observation remains separate from this contract.
