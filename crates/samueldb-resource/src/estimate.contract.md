---
document_id: "SDB-DOC-2724A97D9F5E04F7973D"
title: "Rust contract: crates/samueldb-resource/src/estimate.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 188
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-resource/src/estimate.rs"
contract_level: 4
design_path: "crates/samueldb-resource/src/estimate.contract.md"
implementation_path: "crates/samueldb-resource/src/estimate.rs"
parent_contract: "docs/implementation/crates/resource.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2724A97D9F5E04F7973D-813FFB0E44","REQ-2724A97D9F5E04F7973D-6D2BA34116","REQ-2724A97D9F5E04F7973D-R147-01","REQ-2724A97D9F5E04F7973D-R147-02","REQ-2724A97D9F5E04F7973D-R158-01","REQ-2724A97D9F5E04F7973D-R161-01","REQ-2724A97D9F5E04F7973D-R182-01","REQ-2724A97D9F5E04F7973D-R188-01"]
test_ids: ["TEST-2724A97D9F5E04F7973D-A2E94225D0","TEST-2724A97D9F5E04F7973D-9FC8F8A341","TEST-2724A97D9F5E04F7973D-A565AFE1CA","TEST-2724A97D9F5E04F7973D-R147-01","TEST-2724A97D9F5E04F7973D-R147-02","TEST-2724A97D9F5E04F7973D-R158-01","TEST-2724A97D9F5E04F7973D-R161-01","TEST-2724A97D9F5E04F7973D-R182-01","TEST-2724A97D9F5E04F7973D-R188-01"]
referenced_requirement_ids: ["F02","P099"]
prior_document_sha256: "bebc089a917d89bf59c81da0bccffd15c9f480941b5fb3c4580b108c5686da12"
source_revision: "Rev145"
coverage_status: "Q0-ORDER1 proposal; baseline unchanged"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1ec86777ffe1a0dbfbbdc399a863d02c83ac83fa9a01a477a558c3f881508311"
paired_requirement_tests: [{"requirement":"REQ-2724A97D9F5E04F7973D-R147-01","test":"TEST-2724A97D9F5E04F7973D-R147-01","status":"NotRun"},{"requirement":"REQ-2724A97D9F5E04F7973D-R147-02","test":"TEST-2724A97D9F5E04F7973D-R147-02","status":"NotRun"},{"requirement":"REQ-2724A97D9F5E04F7973D-R158-01","test":"TEST-2724A97D9F5E04F7973D-R158-01","status":"NotRun"},{"requirement":"REQ-2724A97D9F5E04F7973D-R161-01","test":"TEST-2724A97D9F5E04F7973D-R161-01","status":"NotRun"},{"requirement":"REQ-2724A97D9F5E04F7973D-R182-01","test":"TEST-2724A97D9F5E04F7973D-R182-01","status":"NotRun"},{"requirement":"REQ-2724A97D9F5E04F7973D-R188-01","test":"TEST-2724A97D9F5E04F7973D-R188-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-resource/src/estimate.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-resource/src/estimate.rs` · **Owner:** [resource authority](../../../docs/implementation/crates/resource.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../../docs/implementation/features/F02.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed operand or plan shape, cardinality bounds and profile policy yield a conservative admission estimate.

This file operates inside the resource boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check lengths, products and predicted output before allocation; estimate sparse comparison from significant digits rather than expanded presentation text.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unprovable bounds or arithmetic overflow produce a bounded fallback/refusal, not an optimistic unlimited estimate.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** An oversized exponent expansion is refused under a small grant while sparse decimal comparison can be admitted independently.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Memory backing lease and physical identity (R078)

Estimate peak resident capacity as all concurrently held immutable regions plus owned conversion buffers, metadata and pinned old generations. Do not subtract prospective unmap/release or infer hardware persistence from allocator class. Use upper bounds for planning and actual grant accounting for execution.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M05-011](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-011), [M05-012](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-012), [M05-013](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-013), [M05-014](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-014), [M05-015](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-015), [M05-016](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-016), [M05-017](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-017), [M05-018](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-018), [M05-019](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-019), [M05-021](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-021).

Estimate from canonical descriptors and declared cardinality, preserving unknown as unknown rather than fixed arbitrary ceilings. Charge actual allocations, staged edges, postings and routed fragments against the owner after checked calculation; an estimate may triage admission but can never authorize exceeding the grant. Test an underpredicted relationship-heavy workload that refuses before publication instead of dropping edges.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: qualified immutable descriptor, declared extents and approved algorithm footprint. Output: conservative bound or marked incremental/unsupported path. Compute additions, multiplication and conversions with checked capacity before allocating byte buffers; estimates aren't authorization. Use empty range with large maximum to distinguish proof of zero requested interval from absent coverage; unknown extent does not justify arbitrary zero reservation.

## Paired interface R091 · M04

[Integration rule M04](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m04) · [Counterpart](../../../crates/samueldb-resource/src/usage.contract.md).

M04 producer for resource/src/usage: provide safe checked cost bounds or clearly labeled unknown with source operation and accounting generation. Do not register estimate as a charge/allocation or metric of actual consumption. A huge exponent with compact representation has bounded descriptor cost; expanded formatting is a separate estimate that may refuse without rounding the value.

## Implementation acceptance R095-ROOT-10

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-10. Compare exact two equally qualified Decimal operands with enormous exponent and small normalized coefficients; reserve comparator work from actual significant digits and exponent representation bounds rather than approving explicit expansion. A rendering request under fixed output 20 units can refuse independently. Report comparison estimate and actual allocation count, and do not let a value-level estimate confer charge or mutate canonical bytes.

## End-to-end schedule R101-T08-1

[Implementation schedule T08](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t08) · [Step 2](../../../crates/samueldb-distributed/src/query.contract.md#end-to-end-schedule-r101-t08-2) · [Step 3](../../../crates/samueldb-resource/src/usage.contract.md#end-to-end-schedule-r101-t08-3). Documentary acceptance only; not executed.

T08 · Step 1 of 3. Bound expected fan-in for two disjoint shard fragments with projected cardinality two each under a qualified complete-result query. Estimate four row slots and stage before execution; estimate grants no write or cross-tenant authority. Exclude elapsed time from the oracle so retries have deterministic expected observations.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Independently sum the two disjoint T08 fragments, each with declared cardinality two, to obtain exactly four expected row slots without wall-clock inputs. The estimator owner must record input scope, arithmetic and that capacity is estimated/staged before execution. Any writer or cross-tenant permission derived from this estimate, or elapsed-time-dependent expected result, blocks sign-off.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Read typed cardinality hints and execution shape from the exact scoped plan. Compute a conservative bounded demand profile prior to calling the real admission owner, keeping spill or materialization bounds independent. An estimate is no reservation or grant, and missing comparability or unbounded demand cannot permit partial output in a complete-result path.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

A conservative comparable operator estimate may inform admission. If required bounds from execution inputs are incomplete or overflow, refuse an admissibility claim; do not substitute zero cost or permission to return truncated complete-mode results. No real grant was acquired by a mere estimate; retry only when the exact current plan can supply the missing bounds or has been explicitly re-requested under permitted scope.

## Master clause reconciliation R118 M05-026

[Pinned master clause M05-026](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L116-L116) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m05-026). Reviewed-partial; design only, runtime NotRun.

Interpret a plan estimate only within its exact approved resource dimensions and configured scope. A type can support arbitrary precision without promising that this request fits its execution budget. Hand conservative evidence to admission, not a grant; unavailable bounds stop that admission route rather than silently reporting zero cost or choosing approximation.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

G1-V typed bounded scans require actual dimension grants; optional distributed fan-in/adaptation can use comparable estimates only as input to separate admission. An unbounded or incomparable estimate must not authorize dispatch. Keep affected operation stopped until conservative exact-scope bound and independently observed grant are available, never report a partial complete result.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Compute only bounded advisory requests supplied by caller-owned scope and dimensions, using resource/error rather than a direct query or planner edge. The owning execution profile decides whether a plan can proceed under qualified admission. Missing evidence is no safe estimate; it cannot mean zero charge, permission, or partial-result ownership.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

R135-RES05: Give a bounded typed read a deliberately low planning estimate and run it on a fixture whose measured length exceeds the effective grant. Independently calculate row/byte costs and compare them to actual reservation outcomes. The underestimate is never an authorization to process bytes over the grant; retain estimated versus reserved/charged quantities and public refusal/limit results.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-RES-003

**Measure then charge.**

- **Input and exact expected result:** Compare Decimal(1,E) and Decimal(1,E+1) for E=10^45 using their bounded representation. The exact answer is Less without constructing 10^E. Compare against a second request to form Decimal(1,E)+1 with a deliberately insufficient expansion budget.
- **Scope, failure and reviewer evidence:** Retain token counts, limbs, allocation and refusal phase; an estimate is not permission to allocate, and success of comparison does not qualify expansion.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L18: literal candidate | Review context |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L1: Rust contract: crates/samueldb-resource/src/estimate.rs | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | L53: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-resource/src/estimate.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-2724A97D9F5E04F7973D-813FFB0E44 | 12 | requirement_group |
| REQ-2724A97D9F5E04F7973D-6D2BA34116 | 17 | requirement_group |
| TEST-2724A97D9F5E04F7973D-A2E94225D0 | 22 | evidence_group |
| TEST-2724A97D9F5E04F7973D-9FC8F8A341 | 61 | evidence_group |
| TEST-2724A97D9F5E04F7973D-A565AFE1CA | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 147 — reconciled G1-V foundation handoff

This refinement specializes the existing owner contract; it does not replace earlier clauses, invent a stable Rust ABI, enable a profile or claim execution. The Revision 146 MSDS coverage index remains historical review input.

### Interface and authority boundary

Input: typed operand shape and known length/cardinality bounds, operation class, current policy/scope. Output: checked conservative request vector or unknown/unsupported estimate; no hold or execution.

Controlling sources: [G1-V resources/errors/CV1](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [core API and retry authority](../../../docs/implementation/02-core-api-identities.md) · [profile and budget policy](../../../docs/implementation/01-profiles-and-defaults.md) · [G1-V independent fixtures](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [numeric error reconciliation](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [owning crate contract](../../../docs/implementation/crates/resource.md) · [budget boundary](budget.contract.md) · [admission boundary](admission.contract.md) · [accounting boundary](accounting.contract.md).

### Normative behaviour and paired acceptance

**REQ-2724A97D9F5E04F7973D-R147-01.** MUST compute checked bounds for shape-driven cost before allocating (e.g. dimensions product, encoded lengths, worst-case limb work). Distinguish sparse decimal comparisons from materializing huge exponent expansions; overflow/unknown cannot default to zero or authorize unbounded work.

**TEST-2724A97D9F5E04F7973D-R147-01 (NotRun; verifies REQ-2724A97D9F5E04F7973D-R147-01).** Compare normalized coefficient 123 vs 124 with identical huge exponent, using significant-digit bound independent of exponent magnitude; request expansion with tiny budget, refuse materialization. Overflowing row_count × row_width must produce unknown/typed refusal, not wrapped small value.

**REQ-2724A97D9F5E04F7973D-R147-02.** MUST keep estimate advisory; execution must acquire/extend real grant and charge actual measured work. Unknown may permit bounded incremental mode only when explicitly supported, otherwise refuses. Never mark a truncated result complete because estimate was too low.

**TEST-2724A97D9F5E04F7973D-R147-02 (NotRun; verifies REQ-2724A97D9F5E04F7973D-R147-02).** Estimate 2 rows but fixture produces 3 under a 2-row grant; third row must obtain additional permit or refuse/explicit supported pagination. Independent measured charge and output completeness evidence show no uncharged third row.

### Applicability, inherited policy and residual decisions

No query planner/executor, numeric value math, durable storage, security authorization or scheduling. The caller owns typed operands and plan semantics.

- Security/privacy: use existing scoped authorization and redaction guarantees; no broader effect or data disclosure is granted by this module.
- Scalability and performance: dynamic checked budget and exact semantics govern actual work; no invented fixed semantic ceiling or unmeasured SLA.
- Compatibility and serialization: retain previously qualified typed/format identity; encoding or wire ownership stays at the named authority. No new format or code number is allocated.
- Recovery and observability: distinguish actual owner outcome or measured accounting from presentation/telemetry; only the owning scope may release or resolve.

**Open before D4:** Exact cost formulas depend on the qualified operation and provider; actual performance targets require representative measurements.

**Revision history:** R147 adds two scoped mandatory clauses and their corresponding proposed acceptance cases, preserving existing IDs, earlier content and all paths.


## Revision 158 — G1-V semantic reconciliation

### Owner-supplied cost-bound descriptors

The error-only resource dependency ceiling permits no direct numeric, types, encoding, query or model import. Those owners derive conservative shape quantities from their own exact algorithms, then supply resource-owned checked dimension vectors and scope/policy context for estimate validation; resource compares/sums only approved quantity arithmetic. Do not decode an operand or expand a Decimal exponent in this crate. An unknown/overflowing bound refuses absent an explicitly admitted bounded incremental mode and never becomes a zero estimate. Actual work is charged independently by accounting.

Controlling design references: [budget.contract.md](budget.contract.md) · [accounting.contract.md](accounting.contract.md) · [arithmetic.contract.md](../../samueldb-numeric/src/arithmetic.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-2724A97D9F5E04F7973D-R158-01.** MUST consume checked owner-provided dimension vectors without importing domain value representations or materializing their content.

**TEST-2724A97D9F5E04F7973D-R158-01 (NotRun; verifies REQ-2724A97D9F5E04F7973D-R158-01).** NotRun: submit compact Decimal comparison bound from numeric owner with separately unsupported expansion estimate; permit only fitting approved comparison reservation, refuse expansion and assert resource does not invoke numeric coercion or allocate exponent-sized buffer.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

This applies only to the D1C-ID1 mode3 draft; existing G1-V and mode1/2 behaviour, graph, bytes, IDs and authority remain unchanged. Local injected fixtures are design evidence only.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md).

**REQ-2724A97D9F5E04F7973D-R161-01.** Estimate MUST accept checked owner-provided dimension vectors for candidate reservation/retained evidence; an unknown, overflowing, or insufficient retained dimension MUST NOT be treated as zero or create admission.

**TEST-2724A97D9F5E04F7973D-R161-01 (NotRun; verifies REQ-2724A97D9F5E04F7973D-R161-01).** NotRun: Provide a small append estimate and a retained-entry byte multiplication overflow. No synthesized zero, byte materialization, or grant.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 182 — U1-F exact per-file implementation handoff

Estimates may conservatively inform admission based on independently visible bounded metadata but are not an archive parser, a retained capacity ticket, proof of EOF, or permission to allocate from untrusted manifest lengths. Compare planned and actual work independently; no numeric wrap or force-fit to budget.

Controlling design references: [budget.contract.md](budget.contract.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [admission.contract.md](admission.contract.md) · [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-2724A97D9F5E04F7973D-R182-01.** Estimate MUST preserve unknown/unrepresentable resource needs as refusal or explicitly unqualified estimate, never replace exact verification with expected inventory or assume spare grant.

**TEST-2724A97D9F5E04F7973D-R182-01 (NotRun; verifies REQ-2724A97D9F5E04F7973D-R182-01).** complete small fixture observed, but a typed declared member extent would exceed configured host/representation range. Reject estimate/use at checked preflight without allocating declared size; a separate valid estimated five bytes still requires measured extent and independent EOF.


## Revision 188 — Proposed Q0-ORDER1 bounded permutation and evidence

Compute host-representable capacity estimates for staging and two N-index buffers after checked accepted count, but before allocating permutation storage. Overflow or unknown representation costs refuse. For N>=2, ceil(log2 N) passes and no more than N-1 comparisons per pass bound visits, not limb work or storage overhead. Charge actual selected representation capacity plus overhead and each actual work action through Resource. Do not reserve a fixed semantic input-size cap or extrapolate a sample to admit unmeasured backing. N=0/1 need no merge buffers but output costs remain.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [sort.contract.md](../../samueldb-query/src/execution/sort.contract.md) · [budget.contract.md](budget.contract.md) · [accounting.contract.md](accounting.contract.md).

**REQ-2724A97D9F5E04F7973D-R188-01.** Estimate MUST distinguish checked count/work bounds from actual retained allocation and admitted exact numeric work.

**TEST-2724A97D9F5E04F7973D-R188-01 (NotRun; verifies REQ-2724A97D9F5E04F7973D-R188-01).** O-24: check boundary metadata without allocating; reject unrepresentable backing and deny second index reservation before beginning first pass.
