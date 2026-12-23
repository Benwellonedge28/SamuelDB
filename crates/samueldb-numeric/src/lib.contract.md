---
document_id: "SDB-DOC-EDBD56E9BE88499CE136"
title: "Rust contract: crates/samueldb-numeric/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-numeric/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-numeric/src/lib.contract.md"
implementation_path: "crates/samueldb-numeric/src/lib.rs"
parent_contract: "docs/implementation/crates/numeric.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EDBD56E9BE88499CE136-813FFB0E44","REQ-EDBD56E9BE88499CE136-6D2BA34116","REQ-EDBD56E9BE88499CE136-R148-01","REQ-EDBD56E9BE88499CE136-R148-02","REQ-EDBD56E9BE88499CE136-R194-01","REQ-EDBD56E9BE88499CE136-R195-01","REQ-EDBD56E9BE88499CE136-R214-01","REQ-EDBD56E9BE88499CE136-R216-01","REQ-EDBD56E9BE88499CE136-R223-01","REQ-EDBD56E9BE88499CE136-R235-01"]
test_ids: ["TEST-EDBD56E9BE88499CE136-A2E94225D0","TEST-EDBD56E9BE88499CE136-DCB9B47944","TEST-EDBD56E9BE88499CE136-73CFC5ACB1","TEST-EDBD56E9BE88499CE136-R148-01","TEST-EDBD56E9BE88499CE136-R148-02","TEST-EDBD56E9BE88499CE136-R194-01","TEST-EDBD56E9BE88499CE136-R195-01","TEST-EDBD56E9BE88499CE136-R214-01","TEST-EDBD56E9BE88499CE136-R216-01","TEST-EDBD56E9BE88499CE136-R223-01","TEST-EDBD56E9BE88499CE136-R235-01"]
referenced_requirement_ids: ["F05","F06","F07","F44","P003","P004","P006","P099"]
prior_document_sha256: "d5036c0f15d4ff009e39ec9f4bd155599ca0a51d5663b4a9905f4213dfc63cba"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2970ed9120289ffe3e2ea5a5e68e38dfe1ff75ad2b440d3082c026dc78b79e11"
paired_requirement_tests: [{"requirement":"REQ-EDBD56E9BE88499CE136-R148-01","test":"TEST-EDBD56E9BE88499CE136-R148-01","status":"NotRun"},{"requirement":"REQ-EDBD56E9BE88499CE136-R148-02","test":"TEST-EDBD56E9BE88499CE136-R148-02","status":"NotRun"},{"requirement":"REQ-EDBD56E9BE88499CE136-R194-01","test":"TEST-EDBD56E9BE88499CE136-R194-01","status":"NotRun"},{"requirement":"REQ-EDBD56E9BE88499CE136-R195-01","test":"TEST-EDBD56E9BE88499CE136-R195-01","status":"NotRun"},{"requirement":"REQ-EDBD56E9BE88499CE136-R214-01","test":"TEST-EDBD56E9BE88499CE136-R214-01","status":"Pass"},{"requirement":"REQ-EDBD56E9BE88499CE136-R216-01","test":"TEST-EDBD56E9BE88499CE136-R216-01","status":"NotRun"},{"requirement":"REQ-EDBD56E9BE88499CE136-R223-01","test":"TEST-EDBD56E9BE88499CE136-R223-01","status":"NotRun"},{"requirement":"REQ-EDBD56E9BE88499CE136-R235-01","test":"TEST-EDBD56E9BE88499CE136-R235-01","status":"NotRun"}]
r194_review: {"disposition":"D4 candidate within exact named Numeric-local scope; owner approval pending","remaining_gate":"Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation."}
r195_review: {"disposition":"D4 candidate scoped as specified; owner approval pending","remaining_gate":"Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified."}
r214_evidence: {"scope":"G1-V N10 explicit HalfEven refusal only","status":"Pass","positive_rounded_profile":"NotRun","broader_maturity":"unchanged"}
---

# Rust contract: crates/samueldb-numeric/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-numeric/src/lib.rs` · **Owner:** [numeric authority](../../../docs/implementation/crates/numeric.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F05](../../../docs/implementation/features/F05.md), [F06](../../../docs/implementation/features/F06.md), [F07](../../../docs/implementation/features/F07.md), [F44](../../../docs/implementation/features/F44.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the numeric boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for numeric; bind declared sibling modules (arithmetic, bigdecimal, bigfloat, bigint, bigrational, comparison, complex, conversion, digit_count, expression and other declared peers), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Numeric façade, canonical text and expression boundaries (R082)

Export exact operations and explicitly selected rounded contexts without adaptive fallback across the API boundary. Failing an exact operation with ResourceLimit cannot trigger automatic BigFloat conversion, and compiling a context-specific module does not qualify it for a default database profile. Check same value through façade and its owning qualified kernel under the same descriptor and grant.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M10-068](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-068), [M10-071](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m10-071), [M39-066](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-066), [M39-068](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-068), [M39-069](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-069), [M40-016](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m40-016).

Associate each admitted public numeric operation with reproducible seeded oracle cases, context and expected typed success/failure. Compare exact logical results and canonical encoding where applicable, including identity, distributivity within declared budget and explicit zero/domain failures; do not use implementation output as its own oracle. Compiled façade evidence without independent behavioral parity does not qualify a provider or broaden numerical support.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M01-008](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m01-008), [M04-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m04-003), [M05-046](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-046), [M06-011](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-011), [M56-008](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-008), [M57-019](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-019).

Every admitted interface for exact data calls the same registered arithmetic and comparison semantics with explicit descriptor and resources. Cross-frontend oracle 9007199254740993 plus 1 must remain exactly 9007199254740994. If a selected wire adapter has only binary64, refuse rather than weakening a calculation or installing an adapter-private comparator. Accuracy at one schema/profile cannot certify another domain without its qualification.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindNumericOperation takes explicit type operation and numeric context plus Safe Rust provider qualification and grant. Distinguish exact, opt-in rounded, interval and deferred-symbolic outputs; check the chosen semantic operation before target dispatch. Fixture 1/3 exact Decimal conversion refuses NonTerminating when proved and must not quietly redispatch as rounded or deferred; an unsupported backend edition never grants power by being compiled in.

## Paired interface R092 · N10

[Integration rule N10](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n10) · [Counterpart](../../../crates/samueldb-numeric/src/symbolic.contract.md).

N10 ← crates/samueldb-numeric/src/symbolic.contract.md. OpenQualifiedSymbolicEvaluation requires explicit admitted evaluation context, verified inert graph and authorized budget. Do not materialize on value fetch, or convert an exact arithmetic exhaustion into symbolic execution automatically. Fixture valid deferred product can be transported unchanged while operation remains disabled; unqualified call returns refusal with no child evaluation.

## Implementation acceptance R097-MODEL-24

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

Call G1-V exact Integer division 20/6 under the admitted DivRem route, observing q=3,r=2 and original input identity. Request optional rounded float conversion with no rounded profile: unsupported before arithmetic/provider effects, not silent use of host Float and not a new exact division. Cancel after charge but before full output leaves no result grant transferred.

## End-to-end schedule R101-N01-2

[Implementation schedule N01](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n01) · [Step 1](../../../crates/samueldb-numeric/src/symbolic.contract.md#end-to-end-schedule-r101-n01-1) · [Step 3](../../../crates/samueldb-numeric/src/expression.contract.md#end-to-end-schedule-r101-n01-3). Documentary acceptance only; not executed.

N01 role 2/3 · Explicitly request separately qualified P006 evaluation of validated N01 DAG, exact binding x=2/3 and derivative variable x. Verify enabled exact derivative profile, authorizations and complete paired output grant before handing request to expression evaluation. Ordinary symbolic transport or numerical-scalar access cannot implicitly evaluate, and absent qualification gives no node callback.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R101-N01 capture the enabled, explicitly requested P006 derivative route and independently expected two-component result (4/9,4/3) at x=2/3, with admitted rules and output grant identifiers. Run the same graph under scalar-only or inert-carrier-only admission: require Unsupported before expression handler invocation and zero committed/output derivative state. Import-time evaluation or quiet dispatch to finite differences blocks qualification.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build the public numeric surface only over the existing resource/error prerequisites, with exact scalar operations first and each rounded, symbolic, interval or scientific path separately qualified. Bind operation/domain before kernel dispatch and return owned value/status to typed consumers. A feature flag, import or eligible unrelated kernel is not capability proof; unavailable operation refuses rather than invoking host arithmetic.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A qualified exact operation can return its exact result or typed domain/budget refusal; optional rounded/derivative support compiled but not admitted cannot handle that refusal by implicit dispatch. Keep original input ownership and clean only private operation work, with zero calls to unqualified provider. Retry under explicit eligible operation/context and valid grant, not a weaker fallback selected by the public façade.

## Master clause reconciliation R120 M10-002

[Pinned master clause M10-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L468-L468) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m10-002). Reviewed-partial; design only, runtime NotRun.

Keep exact and rounded numerical outputs distinguishable at dispatch and consumer handoff. A finite binary result with Inexact flag from separately qualified P003 can be stored or compared only where that domain is admitted; it does not satisfy an exact Decimal/Rational operation merely because displayed digits agree. Exact resource/domain refusal cannot automatically open rounded execution, and a rounded result cannot erase context identity by being projected as a generic number.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required for exposing only bounded reference exact scalar operations to qualified consumers. Unqualified dispatch, automatic rounded fallback or missing exactness/refusal proof blocks first numerical handoff; importing numeric cannot activate optional kernels. Exit after exact canonical/domain/resource parity of admitted kernel set under [86 g1v exact numeric kernels](../../../docs/implementation/86-g1v-exact-numeric-kernels.md), with optional interval, symbolic and rounded operations still separately gated.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Keep numeric direct edge surface resource/error; public exact/rounded/interval/symbolic operations consume explicit qualified context and expose owned mathematical results/status to upper layers, not store, protocol or application authority. Do not pull types/encoding/model/control paths into numeric facade imports. Unsupported scope blocks dispatch even if code is linked or a broader caller would have permitted another route.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-NUMERIC-ROUTE: approved exact DivRem(11,4) returns (2,3), independently verified by 11=2×4+3 with remainder in bounds. Under same first capability set request unqualified P004 conjugation: no optional result or backend call. Reviewer retains effective feature/profile/caller inputs, observed dispatch count and typed outcomes; merely compiling an optional module is not evidence it may run.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R115 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R124 | Review section |
| Observability | L67: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-EDBD56E9BE88499CE136-813FFB0E44 | 12 | requirement_group |
| REQ-EDBD56E9BE88499CE136-6D2BA34116 | 17 | requirement_group |
| TEST-EDBD56E9BE88499CE136-A2E94225D0 | 22 | evidence_group |
| TEST-EDBD56E9BE88499CE136-DCB9B47944 | 67 | evidence_group |
| TEST-EDBD56E9BE88499CE136-73CFC5ACB1 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Numeric crate root exposes only owning exact scalar and explicitly qualified optional domain/context operations; no side-effect during import.

Controlling and related design paths: [numeric.md](../../../docs/implementation/crates/numeric.md) · [86-g1v-exact-numeric-kernels.md](../../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [308-numeric-error-and-scale-reconciliation.md](../../../docs/implementation/308-numeric-error-and-scale-reconciliation.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [05-numeric-algorithms.md](../../../docs/implementation/05-numeric-algorithms.md) · [precision.contract.md](precision.contract.md) · [arithmetic.contract.md](arithmetic.contract.md) · [conversion.contract.md](conversion.contract.md) · [bigfloat.contract.md](bigfloat.contract.md).

### Normative behaviour and paired verification

**REQ-EDBD56E9BE88499CE136-R148-01.** MUST bind only declared sibling modules and approved narrow public surfaces, direct dependencies limited to resource/error. Do not expose unchecked mutable limbs, ambient arithmetic providers, storage/schema/catalog or codec helpers as numeric authority.

**TEST-EDBD56E9BE88499CE136-R148-01 (NotRun; verifies REQ-EDBD56E9BE88499CE136-R148-01).** NotRun: minimal G1-V build graph confirms only admitted numeric→resource/error direct edges; negative compile tests attempt unchecked sign/limb ownership and feature-disabled P003 operation through default façade; no provider startup on import.

**REQ-EDBD56E9BE88499CE136-R148-02.** MUST honor caller-selected exact operation/profile and keep optional P003/P004/P005/P006, interval and measurement profiles disabled unless individually qualified. Resource/refusal cannot trigger weaker precision or substitute feature/provider.

**TEST-EDBD56E9BE88499CE136-R148-02 (NotRun; verifies REQ-EDBD56E9BE88499CE136-R148-02).** NotRun: exact Decimal 2/3 refuses NonTerminating; instrument dispatch proving zero calls to rounded/dyadic/symbolic providers. Optional explicitly admitted P004 pair accepted only through its qualified profile.

### Applicability and open decisions

Core/type/codec consumers bind scope and serialize; numeric exposes mathematical result and status only, no persistence, authorization or application coupling.

**Open before D4:** Concrete public API snapshot, profile flags and verified Safe Rust target graph remain pending; no source implementation or ABI frozen.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 157 — G1-V semantic reconciliation

### Rev157 first-profile module admission register

For the explicit first G1-V library cell, the eligible planned source module set (relative to this crate src directory, with .rs suffix) is: `arithmetic.rs`, `bigdecimal.rs`, `bigint.rs`, `bigrational.rs`, `comparison.rs`, `conversion.rs`, `digit_count.rs`, `formatting.rs`, `lib.rs`, `limb.rs`, `parsing.rs`, `precision.rs`, `sign.rs`. Exclude from this cell: `bigfloat.rs`, `complex.rs`, `expression.rs`, `interval.rs`, `measurement_context.rs`, `rounding.rs`, `symbolic.rs`, `units.rs`. Exact Integer/Decimal/Rational kernels and exact parse, format, compare, division and conversions only; precision describes exact work or refusal, never computes rounded result. Rounding module excluded; N10 Unsupported plus observed refusal, not a positive precision result. This is an owner-constrained proposed module admission set, not an observed module import graph or an instruction to implement an entire shared module. Restrict each included shared module to the stated first-profile branch; expose only the qualified re-exports and keep internal helpers private. Explicitly cfg-exclude other files and non-G1-V code paths from this cell. If an included module requires an excluded module, an unreviewed import or an absent helper, stop before changing the graph and reconcile the owning port; do not remove a required fixture or add a default feature to make the build pass. The actual Rust module/import/target graph, cfgs, compilation and behavioral acceptance remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [numeric.md](../../../docs/implementation/crates/numeric.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [arithmetic.contract.md](arithmetic.contract.md) · [bigdecimal.contract.md](bigdecimal.contract.md) · [bigint.contract.md](bigint.contract.md) · [bigrational.contract.md](bigrational.contract.md) · [comparison.contract.md](comparison.contract.md) · [conversion.contract.md](conversion.contract.md) · [digit_count.contract.md](digit_count.contract.md) · [formatting.contract.md](formatting.contract.md) · [limb.contract.md](limb.contract.md) · [parsing.contract.md](parsing.contract.md) · [precision.contract.md](precision.contract.md) · [sign.contract.md](sign.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 158 — G1-V semantic reconciliation

The first selected native G1-V façade exposes checked constructors for the existing private numeric BigInt, BigDecimal and BigRational carriers; exact borrowed-operand kernels/return ownership in arithmetic/comparison/conversion, and the specifically admitted strict ASCII Integer lexical entry in parsing. Optional rounded, BigFloat, interval, symbolic, P009, NUMTEXT1 and DECINT1 paths remain absent or explicit Unsupported when called in this selected profile; compiling shared planning helpers is not qualification. No convenience public From/Into or implicit allocation/conversion may bypass exact constructor and resource-owner grant, and no infallible allocating Clone of numeric carriers. Return shared error-owner G1vError and exact retained resource ownership; types consumes these same numeric owner values without constructing an alternative numeric carrier. Numeric direct selected dependencies remain resource/error; no core, encoding or model backedge. Public symbol names here are contract responsibilities, not a claim of actual source/ABI.

Controlling design references: [arithmetic.contract.md](arithmetic.contract.md) · [bigint.contract.md](bigint.contract.md) · [bigdecimal.contract.md](bigdecimal.contract.md) · [bigrational.contract.md](bigrational.contract.md) · [parsing.contract.md](parsing.contract.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `arithmetic.rs`, `bigdecimal.rs`, `bigint.rs`, `bigrational.rs`, `comparison.rs`, `conversion.rs`, `digit_count.rs`, `formatting.rs`, `lib.rs`, `limb.rs`, `parsing.rs`, `precision.rs`, `sign.rs`. Exclude from this cell: `bigfloat.rs`, `complex.rs`, `expression.rs`, `interval.rs`, `measurement_context.rs`, `rounding.rs`, `symbolic.rs`, `units.rs`. Role: Exact Integer/Decimal/Rational constructs, strict ASCII lexical entry and named kernels only; no wider numeric/formatted profile or rounding. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [arithmetic.contract.md](arithmetic.contract.md) · [bigdecimal.contract.md](bigdecimal.contract.md) · [bigint.contract.md](bigint.contract.md) · [bigrational.contract.md](bigrational.contract.md) · [comparison.contract.md](comparison.contract.md) · [conversion.contract.md](conversion.contract.md) · [digit_count.contract.md](digit_count.contract.md) · [formatting.contract.md](formatting.contract.md) · [limb.contract.md](limb.contract.md) · [parsing.contract.md](parsing.contract.md) · [precision.contract.md](precision.contract.md) · [sign.contract.md](sign.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 194 — Scoped design closure

Three mutually exclusive, separately proposed native mathematical cells: RND-Q1 (private quotient decision), CRAT-LOCAL1 (Numeric-local exact complex rational), IRAT-LOCAL1 (Numeric-local finite rational intervals). No public extension of Types, Query, SDL, SQL, CV1, AP1, persistent storage or default G1-V. Reuse existing private canonical BigInt/BigRational and resource/error-owned types; no foreign FFI, no new file, dependency, provider, code string or wire tag. Owner approval is required for each candidate. Build/runtime NotRun.

Exact selected library cell: inherit existing Rev158 G1-V numeric src roles arithmetic.rs, bigdecimal.rs, bigint.rs, bigrational.rs, comparison.rs, conversion.rs, digit_count.rs, formatting.rs, lib.rs, limb.rs, parsing.rs, precision.rs, sign.rs; append exactly ONE existing leaf (rounding.rs for RND-Q1, complex.rs for CRAT-LOCAL1, interval.rs for IRAT-LOCAL1). Total 14 numeric source roles each. All other optional source files excluded, including other two proposed leaves; ordinary G1-V remains at 13 with all three excluded. Candidate selector names in design only: numeric-rnd-q1, numeric-crat-local1, numeric-irat-local1; each defaults off, implies g1-v in the Numeric target only, rejects joint selection. Numeric direct edges are exactly resource and error, each using existing g1-v, defaults off; no dev/build/proc-macro/external dependency, new target or graph. Reuse existing x86_64-unknown-linux-gnu library target and edition2021; tests in private cfg(test) leaf, no added source path or test target. Actual source and graph not created or observed. Inherited dependency closure: Resource g1-v selects accounting.rs, admission.rs, backpressure.rs (synchronous complete-page admission only), budget.rs, estimate.rs, lib.rs, reservation.rs, usage.rs; excludes priority.rs. Error g1-v selects diagnostic.rs, error.rs, error_category.rs, error_code.rs, error_context.rs, lib.rs, result.rs. Exact normal workspace edges Numeric→Resource, Numeric→Error, Resource→Error; Error→none. Thus 14+8+7=29 existing source roles in each isolated cell (28 inherited, one distinct new Numeric leaf). No host/build/dev/proc-macro/external additions.

No new public re-exports. In each selected private cell, expose the named mathematical helper only within Numeric and same-leaf private unit fixtures. Operation admission precedes payload inspection; a private helper consumes the same admitted grant and existing native error result. Do not reexport another leaf or accept candidate selector flags from an ordinary database profile. An arithmetic refusal cannot dispatch to any optional leaf unless its operation was originally admitted; baseline remains unchanged.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [rounding.contract.md](rounding.contract.md) · [complex.contract.md](complex.contract.md) · [interval.contract.md](interval.contract.md) · [lib.contract.md](../../samueldb-resource/src/lib.contract.md) · [lib.contract.md](../../samueldb-error/src/lib.contract.md) · [Cargo.toml.contract.md](../../samueldb-resource/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../samueldb-error/Cargo.toml.contract.md).

**REQ-EDBD56E9BE88499CE136-R194-01.** Numeric facade MUST preserve exact 13-role G1-V contract and keep each selected candidate private, with independent dispatch admission.

**TEST-EDBD56E9BE88499CE136-R194-01 (NotRun; verifies REQ-EDBD56E9BE88499CE136-R194-01).** Compile-surface future fixture attempts public import of ComplexPair and IntervalValue under default G1-V and under candidate library cells: unavailable as public surface. In private CRAT-LOCAL1 fixture valid addition succeeds while a rounding or interval call remains unselected. No provider activation.

**Design handoff disposition:** D4 candidate within exact named Numeric-local scope; owner approval pending.

**Remaining gate:** Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Candidate design closure

Candidate selector matrix: numeric-bf-local1→bigfloat,rounding; numeric-dag-ad-local1→symbolic,expression; numeric-unit-meas-local1→units,measurement_context,interval. Use existing x86_64-unknown-linux-gnu, edition2021, default-off g1-v Numeric baseline 13 source roles (arithmetic, bigdecimal, bigint, bigrational, comparison, conversion, digit_count, formatting, lib, limb, parsing, precision, sign) plus only listed existing optional leaves for this candidate, all other optional siblings cfg-excluded. Numeric→Resource, Numeric→Error; Resource→Error; Error→none, all existing g1-v dependency profiles defaults disabled; no build/dev/proc-macro/external edges or new targets. Resource 8 roles accounting, admission, backpressure (synchronous complete-page only), budget, estimate, lib, reservation, usage; Error 7 diagnostic, error, error_category, error_code, error_context, lib, result. Actual graph and runtime NotRun. Candidate selector defaults off and is mutually exclusive with other optional Numeric cells; selecting a shared leaf privately inside this candidate does not enable a prior approved selector or broaden another cell. Private fixture and kernel exposure only; public G1-V surface unchanged. Source/manifest not created.

Facade owner: candidate calls are available only to typed private fixture/kernel handoff; on unselected mode no dispatch. No public reexports of local types or constructors. Verify baseline callable surface separately from selected source count.

Controlling design references: [numeric.md](../../../docs/implementation/crates/numeric.md) · [bigfloat.contract.md](bigfloat.contract.md) · [symbolic.contract.md](symbolic.contract.md) · [expression.contract.md](expression.contract.md) · [units.contract.md](units.contract.md) · [measurement_context.contract.md](measurement_context.contract.md).

**REQ-EDBD56E9BE88499CE136-R195-01.** New selector MUST be separately admitted, only selected modules compiled, and default/public surface remains unchanged.

**TEST-EDBD56E9BE88499CE136-R195-01 (NotRun; verifies REQ-EDBD56E9BE88499CE136-R195-01).** BF-LOCAL1 privately returns rounded 13/8→3/2; ordinary G1-V public import of LocalBF and default rounded conversion remain unavailable. DAG-AD-LOCAL1 cannot invoke measurement leaf, UNIT-MEAS-LOCAL1 cannot invoke symbolic leaf; no public carrier reexport/provider action. Rust NotRun.

**Design handoff disposition:** D4 candidate scoped as specified; owner approval pending.

**Remaining gate:** Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## R214 — Named N10 exact-only refusal

**REQ-EDBD56E9BE88499CE136-R214-01.** Under the existing default-off g1-v feature, re-export only conversion::{DecimalQuantizationRequest, quantize_decimal} for the dedicated N10 refusal and retain all existing exact kernel exports. MUST NOT include rounding.rs or expose rounded value/flags, another profile selector, a Core capability change or any new dependency edge. No new source path, manifest or optional feature is introduced. A typed operation intent is not a supported capability offer.

**TEST-EDBD56E9BE88499CE136-R214-01 (Pass; verifies REQ-EDBD56E9BE88499CE136-R214-01).** Observed public owner import of DecimalQuantizationRequest and quantize_decimal from the existing named Cargo integration target numeric_roundtrip; the explicit HalfEven request executes the unsupported boundary, not an approximation. Native Numeric target (27 unit tests, one compile-fail doctest) and strict Clippy on Numeric and embedded all-targets pass at R214. Other optional numeric profiles remain NotRun.

Full-document historical statuses remain independent of this scoped native observation. No positive quantization or rounded status is qualified.


## Revision 216 — Numeric owner exact nested custody observation

**REQ-EDBD56E9BE88499CE136-R216-01.** The existing Numeric façade MUST expose the read-only exact-attempt comparison on selected BigInt/BigDecimal/BigRational owner values, recurse through all retained child tickets and keep canonical zero distinction precise. Resource owns AttemptLineage; Numeric may compare its own backing but MUST NOT mint result envelope, authorize transfer or use same-ledger identity as replacement. No graph/wire/default/compute profile change.

**TEST-EDBD56E9BE88499CE136-R216-01.** Actual `tests::exact_attempt_lineage_rejects_same_ledger_mixed_numeric_members` verifies genuine descendant, sibling, mixed compound, foreign and zero distinctions with unchanged comparisons and checked explicit cleanup. Scoped unit and strict Clippy run independently; broad runtime evidence remains NotRun.

The specific scoped local checks do not assert overall production qualification or mutate existing profile activation; broad runtime evidence remains NotRun.


## Revision 223 — Scoped D1C-ID1 foundation candidate

**REQ-EDBD56E9BE88499CE136-R223-01.** D1C-ID1 selects existing exact Integer, Decimal and Rational kernels with unchanged canonical values, strict ASCII input, fallible arithmetic and original grant custody; wider type/rounding branches remain absent. No new semantic limits or durable identity issuance. Existing test module now runs under both exact independent selectors.

**TEST-EDBD56E9BE88499CE136-R223-01 (verifies REQ-EDBD56E9BE88499CE136-R223-01).** Run existing wide arithmetic, exact normalization, parse/format and resource refusal fixtures under d1c-id1 and g1-v; no duplicate implementation. Runtime/host qualification and actual durable transaction acceptance remain NotRun.


## R235 actual selected local owner integration

Existing approved Rev233/234 private leaf sources now attach under exact named default-off selectors in ordinary owner manifest, with mutually exclusive cells and no public re-export. RND and BF share private rounding owner; IRAT and UNIT share private interval owner; this does not activate the other optional selector. All baseline reexports, N10 Unsupported public quantization and ordinary G1-V/D1C role sets remain unchanged. The intentionally private roots have no admitted public caller; localized dead-code allowances are only for these candidate modules.

REQ-EDBD56E9BE88499CE136-R235-01 / TEST-EDBD56E9BE88499CE136-R235-01 — runtime observation remains separate from this contract.
