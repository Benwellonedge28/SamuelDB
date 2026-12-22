---
document_id: "SDB-DOC-448A1DFFE82CABDCFBED"
title: "Rust contract: crates/samueldb-testkit/src/property.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 173
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-testkit/src/property.rs"
contract_level: 4
design_path: "crates/samueldb-testkit/src/property.contract.md"
implementation_path: "crates/samueldb-testkit/src/property.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-448A1DFFE82CABDCFBED-813FFB0E44","REQ-448A1DFFE82CABDCFBED-6D2BA34116","REQ-448A1DFFE82CABDCFBED-R154-01","REQ-448A1DFFE82CABDCFBED-R154-02","REQ-448A1DFFE82CABDCFBED-R163-01","REQ-448A1DFFE82CABDCFBED-R164-01","REQ-448A1DFFE82CABDCFBED-R171-01","REQ-448A1DFFE82CABDCFBED-R172-01","REQ-448A1DFFE82CABDCFBED-R173-01"]
test_ids: ["TEST-448A1DFFE82CABDCFBED-A2E94225D0","TEST-448A1DFFE82CABDCFBED-FCECD3959D","TEST-448A1DFFE82CABDCFBED-R154-01","TEST-448A1DFFE82CABDCFBED-R154-02","TEST-448A1DFFE82CABDCFBED-R163-01","TEST-448A1DFFE82CABDCFBED-R164-01","TEST-448A1DFFE82CABDCFBED-R171-01","TEST-448A1DFFE82CABDCFBED-R172-01","TEST-448A1DFFE82CABDCFBED-R173-01"]
referenced_requirement_ids: ["F56","F82","P003","P006"]
prior_document_sha256: "b3d7dd579697779e5cd77261902d39203b61bff55196dbc2d5d209c936929f1b"
source_revision: "Rev145"
coverage_status: "R173 AP1 structural verification and closed-scope evidence; exact wire/build registry held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "15d7e4fd7754876468d11ef10d630b5a747c0365bdad407d150ea9df46eb97a3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-448A1DFFE82CABDCFBED-813FFB0E44","REQ-448A1DFFE82CABDCFBED-6D2BA34116"],"dependency":["TEST-448A1DFFE82CABDCFBED-FCECD3959D"],"verification":["TEST-448A1DFFE82CABDCFBED-FCECD3959D"]}}
paired_requirement_tests: [{"requirement":"REQ-448A1DFFE82CABDCFBED-R154-01","test":"TEST-448A1DFFE82CABDCFBED-R154-01","status":"NotRun"},{"requirement":"REQ-448A1DFFE82CABDCFBED-R154-02","test":"TEST-448A1DFFE82CABDCFBED-R154-02","status":"NotRun"},{"requirement":"REQ-448A1DFFE82CABDCFBED-R163-01","test":"TEST-448A1DFFE82CABDCFBED-R163-01","status":"NotRun"},{"requirement":"REQ-448A1DFFE82CABDCFBED-R164-01","test":"TEST-448A1DFFE82CABDCFBED-R164-01","status":"NotRun"},{"requirement":"REQ-448A1DFFE82CABDCFBED-R171-01","test":"TEST-448A1DFFE82CABDCFBED-R171-01","status":"NotRun"},{"requirement":"REQ-448A1DFFE82CABDCFBED-R172-01","test":"TEST-448A1DFFE82CABDCFBED-R172-01","status":"NotRun"},{"requirement":"REQ-448A1DFFE82CABDCFBED-R173-01","test":"TEST-448A1DFFE82CABDCFBED-R173-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-testkit/src/property.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-testkit/src/property.rs` · **Owner:** [testkit authority](../../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F56](../../../docs/implementation/features/F56.md), [F82](../../../docs/implementation/features/F82.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Named fixture, oracle, simulated faults/seed and profile → scoped result evidence

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Apply bounded reproducible negative/positive case, preserve pass/fail/skip and cleanup

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidFixture or UnsupportedProfile, never turn skip into pass

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Re-running the same seed and injected cut yields identical authorized results
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Owned harnesses and deterministic assurance (R081)

Record deterministic seed, admitted descriptor and actual minimal counterexample. Shrinking must preserve relevant constraints and the assertion class, such as publication after ownership loss rather than mere invalid input. A generator with only rejected samples has not demonstrated semantic parity.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Under G1-V, permute insertion order for keys [-256,-1,0,2,256] and enumerate sorted oracle pages of size two. At two distinct cuts vary a single value and assert cursor results never mix cuts. Use a safe abstract ordinal model and pinned fixture seed, not the scanner under test as comparator. Emit schedule, expected/observed pages and first unequal typed observation.

## Paired interface R091 · L06

[Integration rule L06](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#l06) · [Counterpart](../../../tests/integration/temporal_and_spatial_profiles.contract.md).

L06 geometry control paired with temporal_and_spatial_profiles: enumerate integer points over square [0,4]² under registered planar profile; independent comparison yields 16 boundary and 9 strict interior points. Incompatible CRS input excluded before predicate oracle; record expected individual classifications and explicit scope of evidence.

## Paired interface R093 · V03

[Integration rule V03](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#v03) · [Counterpart](../../../tests/integration/rounded_symbolic_and_ad.contract.md).

V03 reference half: rational cross products separately check P003 lattice candidates adjoining 9/8 and even-lattice tie, and P006 derivative of x² from two exact repeated-factor contributions x+x at x=1/3. Use documentary expected values 1 and (1/9,2/3) but never certify runtime from arithmetic oracle. Negative graph contains rounded node outside approved P006 operator set; expected no valid complete gradient. Emit admitted context, numerical oracle and refusal fingerprint distinctly.

## Implementation acceptance R094-TESTS-02

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A02 condition: generator enumerates integer sets of 0–4 keys in [−2,2] with exact reference sort. Interrupt after all expected keys are known but before an injected staging grant refusal is classified. Expected no supported exact result until privately computed complete output is permitted; discard stage and release grant. Emit independently ordered reference list, observed list or typed ResourceExhausted, and exact seed; no qualification from generator-only comparison.

## End-to-end schedule R100-V07-3

[Implementation schedule V07](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v07) · [Step 1](../../../examples/arbitrary_precision/src/main.contract.md#end-to-end-schedule-r100-v07-1) · [Step 2](../../../tests/integration/rounded_symbolic_and_ad.contract.md#end-to-end-schedule-r100-v07-2). Documentary acceptance only; not executed.

V07 independent observable: derive tangent by independent exact terms 1·(1/3)+(1/3)·1=2/3 and primal (1/3)²=1/9. Under qualified complete input expect paired output, while unsupported/nonadmitted or work-refused input emits no partial result. Log exact context, evidence-bound failure and grant accounting; documentary-oracle agreement alone is not runtime closure. Scenario NotRun.

## G1-V first-build evidence R102

[First-build evidence gate](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

Generate finite ordered Integer key sequences with fixed seed, including −256, −1, 0, 2 and 256, and derive exact half-open range/page expectations using an independent small-int ordinal model. Distinguish same-snapshot continuation parity, cross-transaction denial and changed-overlay denial; no externally captured token becomes a new pin. Record counterexample seed, range and typed expected observation plus complete cancellation/drain status when used.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require deterministic fixtures from samueldb-testkit/src/fixtures.rs and explicit test-local operation ports before binding arithmetic/key or scheduling properties. Construct independent bounded enumerators first, then run transparently versioned seeds against one admitted owner and report counterexamples with scope/grant inputs. Numerical or lifecycle reviewers consume the exact proof kind; absent reproducible seed/controller or observed event blocks coverage instead of patching private runtime state.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R100-V07-3: exact independent x² oracle requires (1/9,2/3); refusal under partial tangent grant expects no pair. A reached mismatched pair or partial published primal is Fail; missing operand-context/grant observation makes Incomplete. Keep seed and reduced rational reference, release owned private limbs, and rerun isolated under same exact P006 profile, not a rounded replacement.

## Master clause reconciliation R118 M40-016

[Pinned master clause M40-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2818-L2818) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m40-016). Reviewed-partial; design only, runtime NotRun.

Add a genuinely independent exact-value oracle for bounded limbs: enumerate all pairs of integers in [−16,16], compare implemented addition/multiplication with independently checked primitive arithmetic, then test larger canonical golden vectors without narrowing. Preserve failing seed, input type and grant; same implementation called through a different frontend is not differential evidence. Numeric testkit owns reproduction; any external trusted implementation requires separate provenance/profile review.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Required independent oracle evidence for first-build exact numbers and admitted G1-V range order under bounded cases; the design permits an independently reviewed equivalent reference method, not one self-generated by the candidate. Missing reproducible seed, exact comparator or expected terminal category leaves corresponding claim incomplete. It does not require optional graph/spatial property generators or assert all-domain completeness.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

The pure bounded oracle may generate expected rational or typed key results independently, but implementations under test remain samueldb-numeric/src/arithmetic.rs or the separately admitted samueldb-storage-memory/src/snapshot.rs path. Inject only explicit synthetic inputs; do not set engine scope or covertly add output values. Missing generator/grant or active target evidence blocks precise property claim and drops private fixture state.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK08 exact paging packet: independently sort generated bounded unique Integer key vectors under fixed synthetic grant, including [-256,-1,0,2,256]; for closed-open [-1,256) with size two expect [-1,0] then [2], no 256. Compare same-cut resume and independently denied cross-transaction token separately. Retain seed, declared range, comparator and typed result sequence; no leaked token bytes. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-002

**Int product high term.**

- **Input and exact expected result:** G1-V exact product (2^96−1)(2^96+1)=2^192−1; reference via difference of squares, with six 32-bit internal magnitude limbs all 0xffffffff in normalized positive product. Separate negative operand flips sign and preserves magnitude.
- **Scope, failure and reviewer evidence:** BigInteger workspace failure classified ResourceExhausted, never Overflow-of-value or normalized zero. Compare total work and peak reserved scratch separately under a named grant; retain deterministic seed and independent exponent witness, no benchmark allocation/time observation claimed. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: G1-V first-build evidence R102 | Review section |
| Testing | L1: Rust contract: crates/samueldb-testkit/src/property.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-448A1DFFE82CABDCFBED-813FFB0E44 | 12 | requirement_group |
| REQ-448A1DFFE82CABDCFBED-6D2BA34116 | 17 | requirement_group |
| TEST-448A1DFFE82CABDCFBED-A2E94225D0 | 22 | evidence_group |
| TEST-448A1DFFE82CABDCFBED-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R085; L36: Under G1-V, permute insertion order for keys [-256,-1,0,2,256] and enumerate sorted oracle pages of size two. At two distinct cuts vary a single value and assert cursor results never mix cuts. Use a safe abstract ordinal model and pinned fixture seed, not the scanner under test as comparator. Emit schedule, expected/observed pages and first unequal typed observation. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Apply bounded reproducible negative/positive case, preserve pass/fail/skip and cleanup; existing IDs REQ-448A1DFFE82CABDCFBED-813FFB0E44, REQ-448A1DFFE82CABDCFBED-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R127; L96: The pure bounded oracle may generate expected rational or typed key results independently, but implementations under test remain samueldb-numeric/src/arithmetic.rs or the separately admitted samueldb-storage-memory/src/snapshot.rs path. Inject only explicit synthetic inputs; do not set engine scope or covertly add output values. Missing generator/grant or active target evidence blocks precise property claim and drops private fixture state.; existing IDs TEST-448A1DFFE82CABDCFBED-FCECD3959D | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R114; L78: R100-V07-3: exact independent x² oracle requires (1/9,2/3); refusal under partial tangent grant expects no pair. A reached mismatched pair or partial published primal is Fail; missing operand-context/grant observation makes Incomplete. Keep seed and reduced rational reference, release owned private limbs, and rerun isolated under same exact P006 profile, not a rounded replacement. | Review applicability and completeness |
| Acceptance evidence | L98–103, Implementation evidence packet R131; L102: VPK08 exact paging packet: independently sort generated bounded unique Integer key vectors under fixed synthetic grant, including [-256,-1,0,2,256]; for closed-open [-1,256) with size two expect [-1,0] then [2], no 256. Compare same-cut resume and independently denied cross-transaction token separately. Retain seed, declared range, comparator and typed result sequence; no leaked token bytes. NotRun.; existing IDs TEST-448A1DFFE82CABDCFBED-FCECD3959D | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-448A1DFFE82CABDCFBED-813FFB0E44, REQ-448A1DFFE82CABDCFBED-6D2BA34116 and existing verification identifiers TEST-448A1DFFE82CABDCFBED-FCECD3959D are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bounded generated cases and independent mathematical oracle → reproducible property result. Design boundary, not a verified Rust API.

Controlling and related design paths: [testkit.md](../../../docs/implementation/crates/testkit.md) · [18-conformance-and-implementation-order.md](../../../docs/implementation/18-conformance-and-implementation-order.md) · [F56.md](../../../docs/implementation/features/F56.md) · [F82.md](../../../docs/implementation/features/F82.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [416-r085-first-implementation-handoff.md](../../../docs/implementation/416-r085-first-implementation-handoff.md) · [422-r091-paired-failure-and-release-review.md](../../../docs/implementation/422-r091-paired-failure-and-release-review.md).

### Normative behaviour and paired acceptance

**REQ-448A1DFFE82CABDCFBED-R154-01.** MUST compare candidate against independent exact oracle including signed bounds

**TEST-448A1DFFE82CABDCFBED-R154-01 (NotRun; verifies REQ-448A1DFFE82CABDCFBED-R154-01).** Seed generates -2^128, -1, 0, 2^128; candidate key order differs from independent numeric ascending oracle: fail. (NotRun).

**REQ-448A1DFFE82CABDCFBED-R154-02.** MUST preserve seed, case and failing shrink evidence without rewriting expected output

**TEST-448A1DFFE82CABDCFBED-R154-02 (NotRun; verifies REQ-448A1DFFE82CABDCFBED-R154-02).** Arithmetic property at 1/3+2/3 yields non-unit candidate; report failing seed/case, repeat reproduces failure; candidate recomputation cannot define oracle. (NotRun).

### Applicability and remaining decisions

Required G1-V arithmetic/order evidence. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. Future eligible protected-ID1 property oracle independently enumerates authorized expected allocation identities in order and distinguishes logical frontier from allocation coverage and terminal states. Structural equality of rows or digest width is insufficient. Use abstract synthetic observations, not a second format parser or cryptographic implementation; absent qualified observable authority means NotRun/Blocked.

Controlling design references: [171-p1r1-conformance-and-paths.md](../../../docs/implementation/171-p1r1-conformance-and-paths.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [fixtures.contract.md](fixtures.contract.md).

**REQ-448A1DFFE82CABDCFBED-R163-01.** MUST compare exact expected allocated prefix and terminal set separately from logical equality.

**TEST-448A1DFFE82CABDCFBED-R163-01 (NotRun; verifies REQ-448A1DFFE82CABDCFBED-R163-01).** Proposed NotRun: two abstract histories have equal F and rows but H=2 and H=3 with different reserve-only evidence; oracle refuses equivalence and preserves both scope labels.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

Scope: proposed G1-V typed native reference-only read qualification, no actual engine evidence. Legacy SQL0/SDL0 and non-reference providers remain separate. No new target, file, dependency, or default feature.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [100-sql0-goldens-and-conformance.md](../../../docs/implementation/100-sql0-goldens-and-conformance.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-448A1DFFE82CABDCFBED-R164-01.** MUST preserve guarded reference semantics while shrinking counterexamples, including nullable data and budget or revocation boundaries; do not replace precise inputs with host floats or deduce the expected set from engine results.

**TEST-448A1DFFE82CABDCFBED-R164-01 (NotRun; verifies REQ-448A1DFFE82CABDCFBED-R164-01).** NotRun: Mutate synthetic exact nullable Decimal rows, compare against independent exact oracle, and shrink the failure without removing original scope, comparator and cut.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Proposed typed G1-V-AGG0 / agg0-global only, one already authorized immutable volatile relation and existing owner read/transfer boundary. No syntax, WHERE, grouping, sort, DISTINCT, index, alternate plan, spill or parallel reduction. Preserve existing Q0, SQL/SDL/join, earlier formats and profile qualification; no new target, runtime enablement or actual qualified fixture. Compare only same complete authorized input multiset and exact ordered reducer list with independent arbitrary-width reference. Permuting insertion order while preserving same authoritative snapshot rows may leave totals equal but does not authorize changing owner scan order. Shrink counterexamples while retaining typed Null versus invalid/missing, zero vs no values, duplicate reducer occurrences, or wide carry. Wide seeded arithmetic checks are not actual provider traversal and cannot mint completion.

Controlling design references: [fixtures.contract.md](fixtures.contract.md) · [aggregation.contract.md](../../samueldb-query/src/execution/aggregation.contract.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md).

**REQ-448A1DFFE82CABDCFBED-R171-01.** MUST retain exact typed domain, occurrence multiplicity and relevant owner-proof absence while minimizing fixture counterexamples.

**TEST-448A1DFFE82CABDCFBED-R171-01 (NotRun; verifies REQ-448A1DFFE82CABDCFBED-R171-01).** Proposed NotRun: minimal reduce [2^128, Null, −2^128] versus [Null] with duplicate SUM; first SUM is Integer 0 with 3/2 counts, second typed Null with 1/0; removing drain evidence cannot become a passing equivalent property.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Proposed local typed GROUP0 / agg0-grouped only; one authorized original immutable G1-V relation and one exact nullable BigInteger grouping key. No SQL/SDL text, WHERE, HAVING, caller ORDER/sort, alternate comparator, parallelism, index, spill, or more than one grouping key. Key ordering is intrinsic output semantics, not an admitted sort operation. Preserve agg0-global, Q0 and other earlier profiles; no new target/format or actual evidence. Use exact comparator oracle: signed BigInteger keys, one explicitly typed NULL bucket last, no equal-key collision conflation, separate observed source identities. To change encounter order, use separate synthetic roots/authorized PK assignment, not bypass traversal at one cut. Preserve grouped ordered payload while allowing cut and root evidence to differ; log null-only sum vs exact zero and promised reducer multiplicity. Property fixture does not certify runtime proof.

Controlling design references: [fixtures.contract.md](fixtures.contract.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [aggregation.contract.md](../../samueldb-query/src/execution/aggregation.contract.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md).

**REQ-448A1DFFE82CABDCFBED-R172-01.** MUST preserve scope and complete exact key/reducer conditions while comparing independently observed permutations and shrinking failure cases.

**TEST-448A1DFFE82CABDCFBED-R172-01 (NotRun; verifies REQ-448A1DFFE82CABDCFBED-R172-01).** Proposed NotRun: reverse scan encounter across two separately authorized seeds, retain −10/−2 and ±2^128 plus NULL and repeated SUM. Outputs match only in exact grouped payload; an oracle that orders NULL first or sorts formatted decimal strings fails.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 173 — Portable archive structural verification

Prospective AP1 logical offline/read-only verification only, no graph, wire format, code or public deployment change. Use synthetic owner-decoded descriptions with abstract scope/role/extent observations, not encoded AP1 bytes or wire goldens. No real credential, signing, trust provider, protected state, import/restore, runtime, extraction, repair or network action. AP1 structural validity, optional independently qualified provenance/freshness and typed logical coverage are separate verdict dimensions; physical B1/H1/ID1/F1/WAL are not equivalent inputs. For decoded-only AP1 property cases shrink declared/observed member descriptors without dropping the independent expected scope/cut, mandatory marker or missing required record that defines the failure. Keep duplicate same scoped role+ordinal separate from matching shown labels across different scopes; if property says scope refused, do not shrink away scope difference. Compare expected stable outcomes at fixed grant and retain bounded resource disposal witness. Decoder or transport parity only from explicitly qualified independent full wire vectors.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [archive_format_parity.contract.md](../../../tests/integration/archive_format_parity.contract.md) · [fixtures.contract.md](fixtures.contract.md).

**REQ-448A1DFFE82CABDCFBED-R173-01.** MUST preserve exact failure category and external inventory when minimizing a synthetic AP1 observation counterexample.

**TEST-448A1DFFE82CABDCFBED-R173-01 (NotRun; verifies REQ-448A1DFFE82CABDCFBED-R173-01).** Proposed NotRun: shrink A3 required receipt omission to one retained visible row plus one absent required receipt. Both observational inventory and expected inventory remain independent; no complete coverage from equality of reduced display/matched bytes.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
