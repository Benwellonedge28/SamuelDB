---
document_id: "SDB-DOC-91F36C73B5B439F02510"
title: "Numeric algorithms and exact conversion"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 194
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/05-numeric-algorithms"
contract_level: 3
design_path: "docs/implementation/05-numeric-algorithms.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-91F36C73B5B439F02510-R194-01"]
test_ids: ["TEST-91F36C73B5B439F02510-1742424ADF","TEST-91F36C73B5B439F02510-R194-01"]
referenced_requirement_ids: []
prior_document_sha256: "90241a6f22f10a5143e98cf20c6c366c52d66f3b8de1810f309505e792152af8"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e4102f0fcdc5131816e4fdb117923334d727c9d2d7a3cf242f6c67381b2c8660"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"verification":["TEST-91F36C73B5B439F02510-1742424ADF"]}}
paired_requirement_tests: [{"requirement":"REQ-91F36C73B5B439F02510-R194-01","test":"TEST-91F36C73B5B439F02510-R194-01","status":"NotRun"}]
r194_review: {"disposition":"D4 candidate within exact named Numeric-local scope; owner approval pending","remaining_gate":"Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation."}
---

# Numeric algorithms and exact conversion

**Revision 081:** [Exact integer identities](../../crates/samueldb-numeric/src/bigint.contract.md), [bounded limb arithmetic](../../crates/samueldb-numeric/src/limb.contract.md) and [typed metric order](../../crates/samueldb-model/src/vector/metric.contract.md) add independently calculable edge cases.

**Revision 018:** [G1-V reference kernels](86-g1v-exact-numeric-kernels.md) define exact fallible operations for the first slice and preserve the existing broader numerical design.
**Owners:** numeric, types, codec. **G1:** implement integer, decimal, rational and context. Advanced domains only through separate negotiated flags.

- Integer constructors parse ASCII optional leading minus and digits; lexical import may accept leading plus/zeros with explicit normalization, strict CV1 rejects noncanonical zero. Internally choose little-endian u32 limbs, canonical zero empty magnitude, check carry in u64, trim limbs. Reference add/subtract via linear limbs, multiply schoolbook with checked intermediate work, quotient/remainder via magnitude division; Euclidean GCD for rationals. Integer division truncates toward zero and remainder follows dividend; a named floor variant must be separate. Division by zero yields InvalidValue. Numeric immutable values never contain borrowed transient buffers.
- Decimal constructor stores coefficient and signed wide exponent; remove trailing factors of ten except zero exponent zero. Addition/subtraction align exponent only after verifying scale-shift budget. Compare via sign and adjusted leading decimal magnitude, then compare bounded significant digit sequences with virtual zero suffix; no full exponent expansion merely to compare. Multiplication adds exponents and multiplies coefficients. Rational/decimal division exact path reduces fraction and admits a finite decimal iff the reduced denominator has only 2 and 5 factors; otherwise NonTerminating. Convert to explicit rational for exact general division.
- Rational normalize positive denominator and GCD; cross-cancel before multiplication/division; compare exact with budgeted cross products or quotient-chain optimization validated by oracle. Exact mixed operations choose the binder-declared type; integer widens to decimal/rational only with a lossless proven conversion. Published exact columns do not convert to IEEE or BigFloat implicitly.
- Rounding uses quotient/remainder over absolute coefficient or fraction at requested quantum; compare twice the remainder to divisor. TowardZero drops fraction; Floor moves toward negative, Ceiling toward positive; HalfEven increments on greater-than-half or exact tie with odd retained magnitude; HalfAway increments on any tie. Reapply sign, zero normalized. Flags: inexact, rounded, underflow/overflow only in bounded contexts. Presentation scale travels separately. Never round twice inside one named operation.
- BigFloat G6 starts explicit binary radix with finite precision and named context; reference implement by exact rational intermediate + one declared rounding where operation is admitted. NaN/Inf are disabled in its first qualified subprofile; unordered intervals, complex and symbolic remain typed domains. Interval arithmetic uses directed outward rounding; error for denominator interval containing zero until split sets specified. Complex result updates paired components under named context; symbolic uses bounded DAG rewrite; AD v1 supports add, multiply, constant and variable first with dual-number chain rule; unsupported nodes return Unsupported rather than silently approximate. Units carry dimension/version and explicit affine versus multiplicative transforms. Scientific provenance records typed op, context and scoped source IDs without exposing private values.
- Numeric text and SDK tagged strings use invariant decimal point independent of locale; never pass exact values through host double, even for hashes. Batches allow large integers in slices/chunks under explicit reservation. Resource policy charges limb length/operand product, decimal scale shift and emitted bytes before operation; exceptions leave inputs and persisted state unchanged.

## Acceptance fixtures
-7 / 3 = -2 remainder -1; Rational 6/-8 normalizes to -3/4; Decimal 1/8 = 0.125 while 1/3 exact yields NonTerminating; +/-2.5 HalfEven at exponent 0 → +/-2; +/-3.5 → +/-4; 0 and -0 canonical identical; 12.30 value encoded 12.3 with declared scale 2; compare huge sparse exponents without expansion; >128-bit integer round-trip and same bytes on qualified hosts. For AD, derivative of x*x at x=3 is 6 with exact rational context. Test all budget and error outcomes.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L8: literal candidate | Review context |
| Requirements | L8: literal candidate | Review context |
| Invariants | L8: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L10: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L12: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L9: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L9: literal candidate | Review context |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: literal candidate | Review context |
| Recovery | L10: literal candidate | Review context |
| Serialization | L6: literal candidate | Review context |
| Compatibility | L1: Numeric algorithms and exact conversion | Review section |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L15: Acceptance fixtures | Review section |
| Acceptance criteria | L15: Acceptance fixtures | Review section |
| Traceability | L12: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-91F36C73B5B439F02510-1742424ADF | 15 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L16–19, Acceptance fixtures; L17: -7 / 3 = -2 remainder -1; Rational 6/-8 normalizes to -3/4; Decimal 1/8 = 0.125 while 1/3 exact yields NonTerminating; +/-2.5 HalfEven at exponent 0 → +/-2; +/-3.5 → +/-4; 0 and -0 canonical identical; 12.30 value encoded 12.3 with declared scale 2; compare huge sparse exponents without expansion; >128-bit integer round-trip and same bytes on qualified hosts. For AD, derivative of x*x at x=3 is 6 with exact rational context. Test all budget and error outcomes.; existing IDs TEST-91F36C73B5B439F02510-1742424ADF | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 194 — Scoped design closure

Three mutually exclusive, separately proposed native mathematical cells: RND-Q1 (private quotient decision), CRAT-LOCAL1 (Numeric-local exact complex rational), IRAT-LOCAL1 (Numeric-local finite rational intervals). No public extension of Types, Query, SDL, SQL, CV1, AP1, persistent storage or default G1-V. Reuse existing private canonical BigInt/BigRational and resource/error-owned types; no foreign FFI, no new file, dependency, provider, code string or wire tag. Owner approval is required for each candidate. Build/runtime NotRun.

**Closed local operation matrix:** RND-Q1 only determines increment and inexact from canonical quotient/remainder, not rounded numeric value or flag envelope. CRAT-LOCAL1 provides private pair construction, embedding/narrowing, equality, add/subtract, multiply/divide, conjugate and exact norm squared. IRAT-LOCAL1 provides private canonical construction, containment/intersection/union/hull, add/subtract/multiply and finite division. Mathematical rules and exact local result types are in the corresponding leaves. No implicit conversion/total order, default flags or encoding. All computations use the previously selected scalar exact kernels and existing grant/error semantics. Domain errors and unavailable/range outcomes remain separate; no approximation/callback/substitution. The three private cells do not require descriptor or codec registration because their outputs are owned Numeric-local values only. Public/wire capability still requires independent parent approvals.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [numeric.md](crates/numeric.md) · [rounding.contract.md](../../crates/samueldb-numeric/src/rounding.contract.md) · [complex.contract.md](../../crates/samueldb-numeric/src/complex.contract.md) · [interval.contract.md](../../crates/samueldb-numeric/src/interval.contract.md) · [86-g1v-exact-numeric-kernels.md](86-g1v-exact-numeric-kernels.md).

**REQ-91F36C73B5B439F02510-R194-01.** The local mathematical matrix MUST remain independent of any public type, codec, rounded quantization or optional operation qualification.

**TEST-91F36C73B5B439F02510-R194-01 (NotRun; verifies REQ-91F36C73B5B439F02510-R194-01).** For each local cell assert exact private outcome for valid named operation and refusal for unrelated requested operation. A private exact pair or interval result cannot be passed as an admitted CV1 tag or database column without a separately selected type/codec profile.

**Design handoff disposition:** D4 candidate within exact named Numeric-local scope; owner approval pending.

**Remaining gate:** Owner approval of these exact default-off native design cells, then separately authorized build/unit graph and runtime verification; no broader type/codec activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
