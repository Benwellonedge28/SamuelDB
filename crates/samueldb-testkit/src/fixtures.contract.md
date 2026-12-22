---
document_id: "SDB-DOC-BDCD5B16E7EE9DB1F76F"
title: "Rust contract: crates/samueldb-testkit/src/fixtures.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 21
package_revision: 188
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-testkit/src/fixtures.rs"
contract_level: 4
design_path: "crates/samueldb-testkit/src/fixtures.contract.md"
implementation_path: "crates/samueldb-testkit/src/fixtures.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BDCD5B16E7EE9DB1F76F-813FFB0E44","REQ-BDCD5B16E7EE9DB1F76F-6D2BA34116","REQ-BDCD5B16E7EE9DB1F76F-R154-01","REQ-BDCD5B16E7EE9DB1F76F-R154-02","REQ-BDCD5B16E7EE9DB1F76F-R155-01","REQ-BDCD5B16E7EE9DB1F76F-R161-01","REQ-BDCD5B16E7EE9DB1F76F-R162-01","REQ-BDCD5B16E7EE9DB1F76F-R163-01","REQ-BDCD5B16E7EE9DB1F76F-R164-01","REQ-BDCD5B16E7EE9DB1F76F-R167-01","REQ-BDCD5B16E7EE9DB1F76F-R168-01","REQ-BDCD5B16E7EE9DB1F76F-R169-01","REQ-BDCD5B16E7EE9DB1F76F-R170-01","REQ-BDCD5B16E7EE9DB1F76F-R171-01","REQ-BDCD5B16E7EE9DB1F76F-R171-02","REQ-BDCD5B16E7EE9DB1F76F-R172-01","REQ-BDCD5B16E7EE9DB1F76F-R172-02","REQ-BDCD5B16E7EE9DB1F76F-R173-01","REQ-BDCD5B16E7EE9DB1F76F-R175-01","REQ-BDCD5B16E7EE9DB1F76F-R176-01","REQ-BDCD5B16E7EE9DB1F76F-R177-01","REQ-BDCD5B16E7EE9DB1F76F-R181-01","REQ-BDCD5B16E7EE9DB1F76F-R183-01","REQ-BDCD5B16E7EE9DB1F76F-R188-01"]
test_ids: ["TEST-BDCD5B16E7EE9DB1F76F-A2E94225D0","TEST-BDCD5B16E7EE9DB1F76F-D1764D4AC7","TEST-BDCD5B16E7EE9DB1F76F-R154-01","TEST-BDCD5B16E7EE9DB1F76F-R154-02","TEST-BDCD5B16E7EE9DB1F76F-R155-01","TEST-BDCD5B16E7EE9DB1F76F-R161-01","TEST-BDCD5B16E7EE9DB1F76F-R162-01","TEST-BDCD5B16E7EE9DB1F76F-R163-01","TEST-BDCD5B16E7EE9DB1F76F-R164-01","TEST-BDCD5B16E7EE9DB1F76F-R167-01","TEST-BDCD5B16E7EE9DB1F76F-R168-01","TEST-BDCD5B16E7EE9DB1F76F-R169-01","TEST-BDCD5B16E7EE9DB1F76F-R170-01","TEST-BDCD5B16E7EE9DB1F76F-R171-01","TEST-BDCD5B16E7EE9DB1F76F-R171-02","TEST-BDCD5B16E7EE9DB1F76F-R172-01","TEST-BDCD5B16E7EE9DB1F76F-R172-02","TEST-BDCD5B16E7EE9DB1F76F-R173-01","TEST-BDCD5B16E7EE9DB1F76F-R175-01","TEST-BDCD5B16E7EE9DB1F76F-R176-01","TEST-BDCD5B16E7EE9DB1F76F-R177-01","TEST-BDCD5B16E7EE9DB1F76F-R181-01","TEST-BDCD5B16E7EE9DB1F76F-R183-01","TEST-BDCD5B16E7EE9DB1F76F-R188-01"]
referenced_requirement_ids: ["F56","F82","P099"]
prior_document_sha256: "962083d20b3e894757c111cbfff02cb352ec44029492f2f79cd924b8477c6c4d"
source_revision: "Rev145"
coverage_status: "Q0-ORDER1 proposal; baseline unchanged"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f726747612f70e48f2afb51c588f4b8d7360b469d3f44efb9f3599cae542b4d7"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-BDCD5B16E7EE9DB1F76F-813FFB0E44","REQ-BDCD5B16E7EE9DB1F76F-6D2BA34116"],"dependency":["TEST-BDCD5B16E7EE9DB1F76F-D1764D4AC7"],"verification":["TEST-BDCD5B16E7EE9DB1F76F-D1764D4AC7"]}}
paired_requirement_tests: [{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R154-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R154-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R154-02","test":"TEST-BDCD5B16E7EE9DB1F76F-R154-02","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R155-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R155-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R161-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R161-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R162-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R162-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R163-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R163-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R164-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R164-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R167-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R167-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R168-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R168-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R169-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R169-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R170-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R170-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R171-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R171-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R171-02","test":"TEST-BDCD5B16E7EE9DB1F76F-R171-02","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R172-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R172-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R172-02","test":"TEST-BDCD5B16E7EE9DB1F76F-R172-02","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R173-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R173-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R175-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R175-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R176-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R176-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R177-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R177-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R181-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R181-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R183-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R183-01","status":"NotRun"},{"requirement":"REQ-BDCD5B16E7EE9DB1F76F-R188-01","test":"TEST-BDCD5B16E7EE9DB1F76F-R188-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-testkit/src/fixtures.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-testkit/src/fixtures.rs` · **Owner:** [testkit authority](../../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F56](../../../docs/implementation/features/F56.md), [F82](../../../docs/implementation/features/F82.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved synthetic fixture ID or input descriptor → stable bounded typed dataset and oracle digest

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Generate deterministically from seed with canonical types, validate scope and deliver without real credentials

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown fixture or budget failure explicitly

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Same seed and profile yield same fixture digest; incompatible input refuses
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Owned harnesses and deterministic assurance (R081)

Manifest each fixture with profile, semantic version, deterministic seed or exact inputs, and separately computed expectations. Avoid feeding evaluator-produced output back as the golden expectation. Any fixture with environment-sensitive behavior must explicitly bind that dependency or be rejected.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M49-004](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m49-004), [M49-005](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m49-005), [M49-008](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m49-008), [M49-009](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m49-009).

Register each fixture lane distinctly with stable case ID, profile and expected observable result. Require independent negative fixtures for truncated, malformed and incompatible forms. A unit parser success and fuzz smoke completion do not prove embedded-to-wire round-trip correctness unless the compatibility lane's exact typed results and outcomes agree.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M51-009](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m51-009), [M51-007](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m51-007).

Bind every migration fixture to source and target format, extension generation, qualified profile and expected outcome. Include mismatched extension generation and interrupted pre-publication variants; a completed parse under the new reader is not an activated migration or compatibility guarantee.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Freeze fixture ID + immutable input artifact digests separately from expected evidence, profile, and deterministic schedule. For D1C V8/V9 independently hash the exact published 119-byte V8 under its specified request domain and compare with 32-byte V9; substitute V6 row bytes for V8 and refuse that fixture identity before starting an engine run. Emit byte lengths, digest verdict and evidence kind; no raw live-store input.

## Paired interface R090 · E01

[Integration rule E01](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#e01) · [Counterpart](../../../examples/arbitrary_precision/src/main.contract.md).

E01 reference half paired with examples/arbitrary_precision/src/main: version a documentary input bundle containing exact rationals 3/8 and 7/12, expected sum 23/24 by common denominator, and explicit byte/typed-output descriptors only where registered. Mutate expected witness to 24/24 without changing fixture identity in a control; reject unsupported fixture digest before running arithmetic. Emit fixture ID, actual digest, and exact expected numerator/denominator independently.

## Implementation acceptance R095-TESTS-01

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#tests). This card is proposed; implementation and runtime observation remain unverified.

B01 setup: assign a reference fixture exact canonical digest, immutable profile and identical human name to an independently assembled wrong-profile copy. Cut before dispatch when digest/profile verdict completes. Only exact eligible copy may proceed; rejection returns fixture mismatch with zero engine calls. Free temporary fixture bytes and retain only reproducible digest and named control observations.

## End-to-end schedule R101-V08-1

[Implementation schedule V08](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v08) · [Step 2](../../../tests/integration/subscription_restart.contract.md#end-to-end-schedule-r101-v08-2) · [Step 3](../../../tests/integration/transaction_atomicity.contract.md#end-to-end-schedule-r101-v08-3). Documentary acceptance only; not executed.

V08 setup: create qualified synthetic D1C source at acknowledged base B with named single committed whole change batch Q and exact request/terminal evidence. Freeze independently computed operation and batch identities, expected old and new state, protected STREAM2 checkpoint base and fresh lease model; separate D1C and STREAM2 admission evidence. NotRun.

## G1-V first-build evidence R102

[First-build evidence gate](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

For LV2–LV3 freeze independent canonical expected data: genesis (0,0), post-create (frontier 1, catalog epoch 1), post-put (2,1) with Integer 9007199254740993 and Decimal 12.3. Emit fixture IDs, grant/edition, ordered scope/cut expectations and protected-operation call counts before exercising engine; don't derive expected values by calling its encoder, comparator or runtime root. Keep reference vectors and future observed traces as distinct evidence kinds.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Stage the independent CV1/rational and G1-V lifecycle reference bundles before linking exposed engines. Match samueldb-encoding/src/format_version.rs registry and samueldb-core/src/database_descriptor.rs scope/profile schemas, then project expected data into named test fixture identities. Numeric and lifecycle harnesses consume the expected records; the encoder under test may not generate them. Unknown registry/profile or unauthenticated fixture revision blocks wiring.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

G1-V LV2–LV3: identity/digest mismatch of an independently frozen fixture is expected pre-dispatch refusal. If a mismatched corpus actually reaches the lifecycle test as trusted expected state, the harness fails even with a matching display value. Missing original reference tuple or selected target makes Incomplete. Preserve the approved corpus and differing copy separately; rerun deterministic fixture assembly under exact registry, not edits to expected state.

## Master clause reconciliation R120 M45-009

[Pinned master clause M45-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2897-L2897) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m45-009). Reviewed-partial; design only, runtime NotRun.

Maintain independent fixtures translating a finite formal witness to transaction/root/consensus test phases, e.g. two holders, one decision, bounded two pending messages and pre/post publication cuts. Record assumptions, search bound and explicit unmodeled transitions so pruning/timeout is Incomplete. A model counterexample stripped of egress or durability guard must map to an independently reached test hook; finite agreement alone cannot prove deployment behavior.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Required G1-V independent oracle inputs: named N01–N10 exact numerical/codec vectors and LV lifecycle schedules under pinned registry and deterministic grants. Missing expected cut/typed values or replaced digest makes corresponding test evidence unusable; do not infer expected rows from the candidate engine. These frozen reference artifacts alone cannot transition a runtime case out of NotRun.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Fixture loading may bind synthetic target-local identity only; real metadata semantics remain in samueldb-core/src/database_descriptor.rs and exact codec semantics in samueldb-encoding/src/format_version.rs. The approved test runner must supply immutable fixture registry and independent reference digest. Missing fixture authority yields Incomplete before assembly; never issue a live handle or accept engine re-encoding as expected data automatically.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK03 oracle bundle: version frozen LV2/LV3 expected (frontier,epoch)=(0,0),(1,1),(2,1), where last row is Integer 9007199254740993 and Decimal 12.3. Store reference bytes/digest separately from engine-produced result. Include intentionally mismatched corpus-profile example and verify it yields no attempted run. Retain exact fixture registry identity, expected canonical typed row and observation ordering. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-001

**Int limb carry.**

- **Input and exact expected result:** G1-V Integer add fixture: (2^128−1)+1=2^128; independent binary witness is four magnitude limbs all 0xffffffff plus one, resulting five limbs [0,0,0,0,1] before any CV1 wire mapping. Subtract the first operand from result and check exact one through a distinct oracle.
- **Scope, failure and reviewer evidence:** Preflight separately bounded proposed length/work; an ungranted carry slot refuses without wrap or partial value. Retain fixture digest, independent bit witness and observed reserve/allocation/refund trace; no timing result. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R113 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R122 | Review section |
| Observability | L67: G1-V first-build evidence R102 | Review section |
| Testing | L1: Rust contract: crates/samueldb-testkit/src/fixtures.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-BDCD5B16E7EE9DB1F76F-813FFB0E44 | 12 | requirement_group |
| REQ-BDCD5B16E7EE9DB1F76F-6D2BA34116 | 17 | requirement_group |
| TEST-BDCD5B16E7EE9DB1F76F-A2E94225D0 | 22 | evidence_group |
| TEST-BDCD5B16E7EE9DB1F76F-D1764D4AC7 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R085; L48: Freeze fixture ID + immutable input artifact digests separately from expected evidence, profile, and deterministic schedule. For D1C V8/V9 independently hash the exact published 119-byte V8 under its specified request domain and compare with 32-byte V9; substitute V6 row bytes for V8 and refuse that fixture identity before starting an engine run. Emit byte lengths, digest verdict and evidence kind; no raw live-store input. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Generate deterministically from seed with canonical types, validate scope and deliver without real credentials; existing IDs REQ-BDCD5B16E7EE9DB1F76F-813FFB0E44, REQ-BDCD5B16E7EE9DB1F76F-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R127; L102: Fixture loading may bind synthetic target-local identity only; real metadata semantics remain in samueldb-core/src/database_descriptor.rs and exact codec semantics in samueldb-encoding/src/format_version.rs. The approved test runner must supply immutable fixture registry and independent reference digest. Missing fixture authority yields Incomplete before assembly; never issue a live handle or accept engine re-encoding as expected data automatically.; existing IDs TEST-BDCD5B16E7EE9DB1F76F-D1764D4AC7 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R113; L84: G1-V LV2–LV3: identity/digest mismatch of an independently frozen fixture is expected pre-dispatch refusal. If a mismatched corpus actually reaches the lifecycle test as trusted expected state, the harness fails even with a matching display value. Missing original reference tuple or selected target makes Incomplete. Preserve the approved corpus and differing copy separately; rerun deterministic fixture assembly under exact registry, not edits to expected state. | Review applicability and completeness |
| Acceptance evidence | L104–109, Implementation evidence packet R131; L108: VPK03 oracle bundle: version frozen LV2/LV3 expected (frontier,epoch)=(0,0),(1,1),(2,1), where last row is Integer 9007199254740993 and Decimal 12.3. Store reference bytes/digest separately from engine-produced result. Include intentionally mismatched corpus-profile example and verify it yields no attempted run. Retain exact fixture registry identity, expected canonical typed row and observation ordering. NotRun.; existing IDs TEST-BDCD5B16E7EE9DB1F76F-D1764D4AC7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-BDCD5B16E7EE9DB1F76F-813FFB0E44, REQ-BDCD5B16E7EE9DB1F76F-6D2BA34116 and existing verification identifiers TEST-BDCD5B16E7EE9DB1F76F-D1764D4AC7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Approved seed, registry identity and budget → immutable expected fixture and oracle digest. Design boundary, not a verified Rust API.

Controlling and related design paths: [testkit.md](../../../docs/implementation/crates/testkit.md) · [18-conformance-and-implementation-order.md](../../../docs/implementation/18-conformance-and-implementation-order.md) · [453-r122-master-dispositions-and-qualified-release-gates.md](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md) · [F56.md](../../../docs/implementation/features/F56.md) · [F82.md](../../../docs/implementation/features/F82.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../../docs/implementation/414-r083-master-clause-contract-audit.md).

### Normative behaviour and paired acceptance

**REQ-BDCD5B16E7EE9DB1F76F-R154-01.** MUST generate deterministic canonical fixture independent of active implementation output

**TEST-BDCD5B16E7EE9DB1F76F-R154-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R154-01).** N-series exact rational fixture same seed and declared revision gives same expected digest twice; candidate output cannot rewrite it. (NotRun).

**REQ-BDCD5B16E7EE9DB1F76F-R154-02.** MUST refuse altered oracle or unavailable fixture and retain NotRun/Blocked

**TEST-BDCD5B16E7EE9DB1F76F-R154-02 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R154-02).** Change expected fixture digest while keeping label; test won't run against substitute; unknown seed/profile not reported pass. (NotRun).

### Applicability and remaining decisions

Required independent G1-V oracle. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 155 — G1-V semantic reconciliation

### First-build release schedule ledger

Map the existing LV1–LV8 identifiers, not eight generic aggregate results, to the named controlling schedule, exact admitted source/profile tuple, independent expected typed observations and actual capture, reached hook witness where applicable, observable old/new scope and resource/effect counts. Retain an explicit NotRun/blocked/incomplete/failed/pass disposition per case with reason; shared setup is permitted but another case cannot supply missing evidence. LV1 denied durable request and explicit volatile open, LV2/3 old versus new snapshots, LV4 writer/failure, LV5 controlled boundary, LV6 cursors, LV7 retained pins, LV8 destroyed-instance behavior remain distinct obligations. No new run or profile is inferred.

Controlling design references: [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [433-r102-complete-end-to-end-coverage-and-first-build.md](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md) · [462-r131-first-build-evidence-packets.md](../../../docs/implementation/462-r131-first-build-evidence-packets.md).

**REQ-BDCD5B16E7EE9DB1F76F-R155-01.** MUST retain distinct per-case observation completeness for LV1–LV8 rather than promote a fixture group from an aggregate label.

**TEST-BDCD5B16E7EE9DB1F76F-R155-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R155-01).** NotRun: supply complete synthetic evidence packets LV1–LV6 and LV8 but omit LV7 last-pin release witness; require LV7 incomplete and overall release evidence withheld while valid individual packet outcomes remain recorded.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

This applies only to the D1C-ID1 mode3 draft; existing G1-V and mode1/2 behaviour, graph, bytes, IDs and authority remain unchanged. Local injected fixtures are design evidence only.

Controlling design references: [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md).

**REQ-BDCD5B16E7EE9DB1F76F-R161-01.** Fixture oracle MUST author expected allocation history and logical frontier independently of candidate output, and preserve all older fixture meanings.

**TEST-BDCD5B16E7EE9DB1F76F-R161-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R161-01).** NotRun: Define genesis H=1, one reserve-only ID 2 and no terminal record. Expect H=2 at unchanged frontier on verified recovery; never derive expected result from the candidate replay.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Synthetic B1-ID1/H1-ID1 archive candidate only; not a runtime qualification or format freeze. The previous 1.0 mode 2 and other protected paths are unchanged.

Controlling design references: [77-d1c-b1-archive-byte-format.md](../../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [94-d1c-h1-binary-extent.md](../../../docs/implementation/94-d1c-h1-binary-extent.md) · [96-d1c-h1-fixtures-and-qualification.md](../../../docs/implementation/96-d1c-h1-fixtures-and-qualification.md).

**REQ-BDCD5B16E7EE9DB1F76F-R162-01.** MUST author expected extent boundary, include-through cursor, reservation burn and terminal eligibility independently of implementation; distinguish byte-integrity, trusted expected cut, privacy, and provider runtime evidence.

**TEST-BDCD5B16E7EE9DB1F76F-R162-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R162-01).** NotRun: Author committed and reserve-only intervals with same F but different H, compare AllocationThrough against TerminalThrough and verify exact ordinal, no later receipt presence, and NotRun provider status.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Conditional protected strong-ID requirement only, not selected activation: preserve existing P1R1/P011/P012/P018 byte identities and G1-V, D1C-ID1 and archive-id1 graphs. A separately admitted protected-ID1 format/provider/build decision is required; no plain or legacy mode may satisfy it. No new algorithm, dependency, real key operation, or format assignment here. Register a distinct future protected strong-ID fixture packet with expected source/cut, authority/custody and independent complete allocation-ledger witness including reserve-only and aborted entries. Keep expected witness separate from candidate observed data, format/reference-only status and actual provider evidence. No fixture bytes or published legacy vectors changed; fixture generation uses benign synthetic records only.

Controlling design references: [171-p1r1-conformance-and-paths.md](../../../docs/implementation/171-p1r1-conformance-and-paths.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [254-p018-portable-protected-backup.md](../../../docs/implementation/254-p018-portable-protected-backup.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-BDCD5B16E7EE9DB1F76F-R163-01.** MUST record independent expected authenticated allocation coverage and distinct evidence class for each protected candidate fixture.

**TEST-BDCD5B16E7EE9DB1F76F-R163-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R163-01).** Proposed NotRun: fixture expected set includes burned ObjectID reference 2 and live reference 3; observed set contains only 3 with matching row inventory. Mark mismatch/Incomplete, not verified.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

Scope: proposed G1-V typed native reference-only read qualification, no actual engine evidence. Legacy SQL0/SDL0 and non-reference providers remain separate. No new target, file, dependency, or default feature.

Controlling design references: [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [100-sql0-goldens-and-conformance.md](../../../docs/implementation/100-sql0-goldens-and-conformance.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

**REQ-BDCD5B16E7EE9DB1F76F-R164-01.** MUST author expected values, labels, original cut and guard independently from the candidate scan. Record SQL goldens versus permitted native checks separately and distinguish Unknown from type or policy refusal.

**TEST-BDCD5B16E7EE9DB1F76F-R164-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R164-01).** NotRun: Seed nullable price NULL and exact decimals; typed equality to 12.30 excludes NULL rather than failing, while incompatible Boolean comparison is rejected before source work. Expected IDs derive from the independently written seed.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

G1-V-Q0 prospective design only. Do not change selected source paths, features, graph, API authority, formats, or earlier cells. Record exact separately selected Q0 invocation, fixture seed, expected independent ordered rows/typed projections/cut, and expected disposition schedule. Compare actual owner observation IDs for admitted attempt, final coverage, child drain and charged transfer/disposal separately from actual public result. Testkit receives sanitized typed observations only through sanctioned host/test evidence. No Query direct dependency, raw capabilities, fixture-created witnesses, sleep ordering, mock-only acceptance, or runtime testkit reachability.

Controlling design references: [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [isolation.contract.md](../../../tests/integration/isolation.contract.md) · [resource_isolation.contract.md](../../../tests/integration/resource_isolation.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-BDCD5B16E7EE9DB1F76F-R167-01.** MUST mark absent actual qualified observation incomplete or NotRun even when reference result values match.

**TEST-BDCD5B16E7EE9DB1F76F-R167-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R167-01).** Proposed NotRun: independently expected complete result matches candidate rows, but owner drain observation is absent; mark fixture incomplete, not conformance. Insert sanitized actual scope-matched observation in control to permit only exact expected phase assessment.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Prospective SQL0-Q0 / sql0-q0 only, distinct opt-in adapter over the existing qualified Q0 borrowed read. No change to earlier SQL0 vectors or native Q0 scope, no independent source/transaction/provider authority, activation or runtime result. Record independently authored SQL0-Q0 semantic AST, sanitized span/category, typed projected order/results, bound descriptor/cut and phase/effect oracle in addition to observed result. A fixture can describe expected permitted metadata but never supply authoritative Exhausted/Drained, policy grant, selected capability or fabricated result; actual owner observations need sanctioned existing target. Separate expected reference facts from observed run, original Q0 tests from later SQL0-Q0 and legacy SQL0/SDL parity. Missing observer, unsupported selected profile and actual failure remain distinct.

Controlling design references: [100-sql0-goldens-and-conformance.md](../../../docs/implementation/100-sql0-goldens-and-conformance.md) · [97-sql0-dialect-and-entry.md](../../../docs/implementation/97-sql0-dialect-and-entry.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [isolation.contract.md](../../../tests/integration/isolation.contract.md) · [resource_isolation.contract.md](../../../tests/integration/resource_isolation.contract.md) · [main.contract.md](../../../examples/embedded/src/main.contract.md).

**REQ-BDCD5B16E7EE9DB1F76F-R168-01.** MUST require independent AST/binding/result and owner outcome observations before accepting SQL0-Q0 fixture conformance.

**TEST-BDCD5B16E7EE9DB1F76F-R168-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R168-01).** Proposed NotRun: candidate matches projected rows but AST associates OR before AND or missing drain witness; fail AST mismatch in first trial, report incomplete owner evidence in second, no aggregate Pass.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Prospective separately opted-in SDL-Q0 only over the existing qualified volatile Q0 borrowed Read. Preserve older SDL-0, SQL0-Q0, native Q0 and all published vectors, authority, graphs and byte formats; no implementation or runtime evidence. SDL-Q0 fixture metadata distinguishes source bytes and independent half-open span oracle, expected semantic AST, exact case-sensitive named association/ordered comparisons, typed projection/cut, and actual scoped attempt/range/exhaustion/drain/final transfer. Fixture data is inert and preauth expected descriptor is not an actual permitted capability. Repeat slot use, malformed/unsupported/bind refusal and no-effect cases retained separately; no candidate parser alone as oracle and no testkit reachable normally.

Controlling design references: [110-sdl-reference-cases.md](../../../docs/implementation/110-sdl-reference-cases.md) · [sdl_conformance.contract.md](../../../tests/integration/sdl_conformance.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-BDCD5B16E7EE9DB1F76F-R169-01.** MUST report exact matching fixture evidence phase-by-phase and refuse a complete observation when required authority or independent oracle is missing.

**TEST-BDCD5B16E7EE9DB1F76F-R169-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R169-01).** Proposed NotRun: candidate output rows match but string end byte counted as Unicode characters or Key folded into key; fail relevant AST/slot oracle. Independent exact result without Drained stays incomplete, not Pass.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate proposed SQL-J1-local / sqlj1-local reference candidate only. Preserve legacy SQL-J1 and original J/JN case IDs, SQL0-Q0, SDL-Q0 and one-relation Q0 graph and semantics. No runtime/source or fixture execution evidence; no new target or dependency. Record independent expected typed ordered occurrences, decimal equality/nullable provenance, same original parent and role descriptors, and expected per-iteration observed coverage/drain/custody. Compare actual role/iteration provenance, complete left/right effects, current-scope transfer and disposal separately from row equality. Sanitized owner observation only: testkit cannot forge role/witness/receipt, no runtime testkit route or new dependencies.

Controlling design references: [104-sqlj1-goldens-and-qualification.md](../../../docs/implementation/104-sqlj1-goldens-and-qualification.md) · [101-sqlj1-dialect-and-binding.md](../../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [isolation.contract.md](../../../tests/integration/isolation.contract.md) · [resource_isolation.contract.md](../../../tests/integration/resource_isolation.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md).

**REQ-BDCD5B16E7EE9DB1F76F-R170-01.** MUST separate independent join data oracle from actual owner, attempt and per-role drain observations.

**TEST-BDCD5B16E7EE9DB1F76F-R170-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R170-01).** Proposed NotRun: observed self-join rows equal LJ-Self but observed second right drain belongs to previous iteration; record discrepancy/incomplete, not whole result conformance.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Proposed typed G1-V-AGG0 / agg0-global only, one already authorized immutable volatile relation and existing owner read/transfer boundary. No syntax, WHERE, grouping, sort, DISTINCT, index, alternate plan, spill or parallel reduction. Preserve existing Q0, SQL/SDL/join, earlier formats and profile qualification; no new target, runtime enablement or actual qualified fixture. Typed request ordered reducers [SUM(x), COUNT(*), COUNT(x), SUM(x)], where x is nullable BigInteger. CompleteAggregate returns one row with separate synthetic ordinal descriptors per requested occurrence in that exact order, not source FieldID or reusable scalar IDs. SUM slots nullable exact Integer, COUNT slots nonnullable exact nonnegative Integer. Duplicate SUM slots remain distinct and charged independently. Independently computed documentary goldens (not SamuelDB output), where Null means typed Integer Null only:
- AGG-R1: authoritative rows x=[340282366920938463463374607431768211456, Null, -170141183460469231731687303715884105729, 0] give [170141183460469231731687303715884105727, 4, 3, 170141183460469231731687303715884105727]. Signed sum is exact, never native-width or host float. Equal reducer slots preserve both occurrences and charges. Distinct scoped row identities with equal values count as distinct occurrences; no dedup.
- AGG-R2: [ 340282366920938463463374607431768211456, -340282366920938463463374607431768211456 ] gives [0,2,2,0], distinct from Null; track non-Null input separately from accumulator equality to zero.
- AGG-R3: [Null,Null] gives [Null,2,0,Null]; proven empty input gives [Null,0,0,Null]. A confirmed complete empty input still requires exact Exhausted, drain, actual retained metadata charge and live final transfer. Missing source coverage is not empty.
- AGG-R4: missing authoritative required field, malformed carrier or incompatible stored type (even on last row) is typed read/shape failure, not explicit Null and not a partial valid result. SUM on a declared non-Integer refused during bind. COUNT(qualified nullable field) counts only non-Null valid stored values. No malformed field can be counted as valid or coerced; COUNT(*) alone does not confer access to unauthorized/unrequested values.
- AGG-R5: bounded arithmetic oracle only (no synthetic scan completeness or owner authority): independently seed abstract count state at 18446744073709551615; consume one valid non-Null then one valid Null occurrence. Expected COUNT(*)=18446744073709551617, COUNT(x)=18446744073709551616. Record arithmetic test separately from actual repeated row traversal and grants; never use a count seed as valid certified scan state.
- AGG-R6: positive exact accumulation followed by missing Last/Drained, source error, budget refusal or scope fence before final transfer yields no CompleteAggregate or default-zero row; no new Read. Independently observe originally charged ownership release, pending cleanup, and actually delivered result separately. Unsupported reducer/profile and denied field-use before scan are distinct from runtime failure.
Testkit observes sanitized admission, range, exact completeness, child drain, final transfer and recipient disposal only through existing eligible fixture paths. Cannot produce capability, fabricate owner completion, inject a large prefilled count into runtime path or grant a direct Query/testkit link. Separate expected math/shape from actual observations. No approved fixture target inferred by this companion.

Controlling design references: [aggregation.contract.md](../../samueldb-query/src/execution/aggregation.contract.md) · [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [isolation.contract.md](../../../tests/integration/isolation.contract.md) · [resource_isolation.contract.md](../../../tests/integration/resource_isolation.contract.md) · [main.contract.md](../../../examples/embedded/src/main.contract.md).

**REQ-BDCD5B16E7EE9DB1F76F-R171-01.** MUST independently verify exact ordered aggregate descriptors, nullable/zero/empty distinction, duplicate output slots and observable complete owner gate before any result.

**TEST-BDCD5B16E7EE9DB1F76F-R171-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R171-01).** Proposed NotRun: compare AGG-R1–R4 against independent BigInteger and row-shape expectations; repeat valid zero match with withheld drain and require no result, not successful zero or a one-row prefix.

**REQ-BDCD5B16E7EE9DB1F76F-R171-02.** MUST distinguish wide-counter arithmetic fixture from authoritative row traversal and owner transfer qualification.

**TEST-BDCD5B16E7EE9DB1F76F-R171-02 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R171-02).** Proposed NotRun: compare AGG-R5 expected arbitrary-width carry, then submit seeded arithmetic-only success as full snapshot evidence; qualify no scan or release.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Proposed local typed GROUP0 / agg0-grouped only; one authorized original immutable G1-V relation and one exact nullable BigInteger grouping key. No SQL/SDL text, WHERE, HAVING, caller ORDER/sort, alternate comparator, parallelism, index, spill, or more than one grouping key. Key ordering is intrinsic output semantics, not an admitted sort operation. Preserve agg0-global, Q0 and other earlier profiles; no new target/format or actual evidence. Separate benchmark-free documentary GROUP0 fixture G0-EXACT. Each seed pair (g,x) is one row with a different authorized source PK assigned in order; g and x are nullable BigInteger. Input pairs: `[(256, 340282366920938463463374607431768211456), (Null, Null), (-340282366920938463463374607431768211456, -340282366920938463463374607431768211457), (-2, 4), (2, -8), (256, -340282366920938463463374607431768211456), (Null, 0), (-10, Null), (2, 8), (340282366920938463463374607431768211456, 340282366920938463463374607431768211456)]`. Requested reducer list [SUM(x), COUNT(*), COUNT(x), SUM(x)] and group key g. Expected rows in intrinsic exact signed key order, NULL last: `[(-340282366920938463463374607431768211456, -340282366920938463463374607431768211457, 1, 1, -340282366920938463463374607431768211457), (-10, Null, 1, 0, Null), (-2, 4, 1, 1, 4), (2, 0, 2, 2, 0), (256, 0, 2, 2, 0), (340282366920938463463374607431768211456, 340282366920938463463374607431768211456, 1, 1, 340282366920938463463374607431768211456), (Null, 0, 2, 1, 0)]`; row shape is (group key, SUM(x), COUNT(*), COUNT(x), SUM(x)), each reducer occurrence has distinct synthetic output ordinal, including repeated SUM. No renderer conversion to native-width numbers, no byte-lexical or insertion order; mathematical g=0 is not NULL, and NULL group contains precisely the two valid explicit Null keys (not missing rows). Negative keys −10 and −2 must retain numerical order; ±2^128 stress signed width. Group keys 2 and 256 both sum to exact zero from actual non-Null operands; group −10 has typed SUM Null, COUNT(*)=1, COUNT(x)=0. Legitimate repeated keys share one exact group, not an assumed hash equality. If source lacks a required g or x slot, wrong type/invalid carrier is read/shape failure, not NULL grouping, row discard or partial results.

G0-ORDER: independent second fixture sets fresh authorized PK values to reverse the encounter order over this same (g,x) multiset. Each scan follows its own admitted owner order and cannot rearrange the live iterator. Compare exact result payload ordering, signed keys, NULL status and all reducer occurrence ordinals only; retained scope/cut metadata is separately checked and not equated across two fixture roots. No unqualified parallel reduction or new sort operator.

G0-EMPTY: genuinely empty complete authorized input yields zero groups, with the same declared descriptors and one funded complete empty transfer. Separate agg0-global counterpart yields its one row of zero/nonnullable counts and nullable SUMs. Missing coverage, late malformed row, pending drain or denied key access are refused distinct from both empty successes; no second Read or partial group prefix. A resource refusal after having built multiple private groups, including a NULL group, must keep exact unsettled owner obligation and not return any group or collapse duplicate reducers. Independent fixture distinguishes scope/live owner gate and actual result/charge observations from mere arithmetic and approved seed shape. No testkit-created capability or observer outside chosen target scope.

Controlling design references: [222-p054-exact-sql-grouping.md](../../../docs/implementation/222-p054-exact-sql-grouping.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [aggregation.contract.md](../../samueldb-query/src/execution/aggregation.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [isolation.contract.md](../../../tests/integration/isolation.contract.md) · [resource_isolation.contract.md](../../../tests/integration/resource_isolation.contract.md).

**REQ-BDCD5B16E7EE9DB1F76F-R172-01.** MUST independently verify signed arbitrary-width key equality/order, one NULL group, counts, nullable SUM and ordered duplicate reducer occurrences against a separately authored exact expected payload.

**TEST-BDCD5B16E7EE9DB1F76F-R172-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R172-01).** Proposed NotRun: compare G0-EXACT and G0-ORDER to the independent payload; check signed −10<−2, 2<256, NULL last, equal keys grouped once and both SUM slots retained.

**REQ-BDCD5B16E7EE9DB1F76F-R172-02.** MUST preserve zero proven groups versus one global empty row and suppress all output on any late missing/invalid key/coverage/drain or budget failure.

**TEST-BDCD5B16E7EE9DB1F76F-R172-02 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R172-02).** Proposed NotRun: admit G0-EMPTY and global control separately; then late missing g in G0-EXACT, absent Last/Drained and last output grant refusal in separate trials. No successful group, zero aggregate or new Read in rejected variants.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 173 — Portable archive structural verification

Prospective AP1 logical offline/read-only verification only, no graph, wire format, code or public deployment change. Use synthetic owner-decoded descriptions with abstract scope/role/extent observations, not encoded AP1 bytes or wire goldens. No real credential, signing, trust provider, protected state, import/restore, runtime, extraction, repair or network action. AP1 structural validity, optional independently qualified provenance/freshness and typed logical coverage are separate verdict dimensions; physical B1/H1/ID1/F1/WAL are not equivalent inputs. Store AP1 A0–A5 expected scope/cut, exact retired/unsupported absence where applicable, independent wanted member/receipt identities and counts, decoded abstract role, declared versus actually consumed extents, exact typed omission states, and each expected verdict dimension. Label source class owner-decoded synthetic descriptor/observation, never publish fake AP1 archive bytes or pretend completeness from a fixture descriptor. Future wire vectors require exact named registry and separately authored inert byte fixtures, not production outputs used as expected comparator. Testkit remains verification-only and does not open source or receive authority.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [archive-format.md](../../../docs/implementation/crates/archive-format.md) · [archive_format_parity.contract.md](../../../tests/integration/archive_format_parity.contract.md) · [portability.contract.md](../../../tests/integration/portability.contract.md).

**REQ-BDCD5B16E7EE9DB1F76F-R173-01.** MUST keep wire vector evidence, synthetic descriptor test evidence and actual eligible implementation run evidence distinct in fixture reporting.

**TEST-BDCD5B16E7EE9DB1F76F-R173-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R173-01).** Proposed NotRun: independently expected member extent 5 versus candidate decoded consumed 4 with matching claim, set structural incomplete; a separate passing abstract A0 may not qualify actual decoding/producer or provenance.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 175 — Immutable source admission for U1-F

Keep F-BASE through F-DUP as independently authored inert evidence for the future U1-F cell. Maintain their expected status timing and separate report delivery outcome. All remain NotRun. Testkit specifications are not a production dependency and cannot mint file grants, terminal verdicts or authority.

Controlling design references: [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [archive_format_parity.contract.md](../../../tests/integration/archive_format_parity.contract.md) · [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md).

**REQ-BDCD5B16E7EE9DB1F76F-R175-01.** Fixture harnesses MUST use independently arrived expected roles and outcomes rather than reusing a production parser or live data.

**TEST-BDCD5B16E7EE9DB1F76F-R175-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R175-01).** Reverse input enumeration and separately change out-of-band expected role to ordinal 8. First case should preserve the scoped verdict; second refuses despite identical candidate bytes.


## Revision 176 — Real-source qualification boundary for U1-H

H0–H7 are independently authored, non-executed qualification controls for original generation, lossless inventory, complete extent, terminal release, cancellation order and sink failure; document target-sensitive behavior without touching any live machine or automatically instantiating a provider. Keep gate status for actual host activation separate from synthetic evidence.

Controlling design references: [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [archive_format_parity.contract.md](../../../tests/integration/archive_format_parity.contract.md) · [safe_rust_gate.contract.md](safe_rust_gate.contract.md).

**REQ-BDCD5B16E7EE9DB1F76F-R176-01.** Fixtures MUST exercise bounded closure and failure dispositions without implying that the simulated authority is an approved host backend.

**TEST-BDCD5B16E7EE9DB1F76F-R176-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R176-01).** H7 provides two visible display-normalized names but no exact raw mapping from actual captured names. Refuse to certify equivalence; no fallback to production parser or host.


## Revision 177 — Offline U1-F build qualification and digest evidence

Use D-EMPTY to isolate ordinary digest behavior, D-ABC to rule out body-only hashing, and the two five-byte stored frames for parsing/digest separation. Blocked or NotRun artifacts must show no observed check count. State-machine-only tests can independently check a boundary without representing complete provider qualification or showing a positive runtime AP1 result.

Controlling design references: [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [member.contract.md](../../samueldb-archive-format/src/ap1/member.contract.md) · [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [archive_format_parity.contract.md](../../../tests/integration/archive_format_parity.contract.md).

**REQ-BDCD5B16E7EE9DB1F76F-R177-01.** Fixtures MUST preserve independent literal expected digest and stage outcomes without creating or exercising a provider fake that can grant a positive U1 verdict.

**TEST-BDCD5B16E7EE9DB1F76F-R177-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R177-01).** Verify a future harness uses the expected digest literal for comparison only; a supplied synthetic digest state cannot satisfy the verified member terminal marker.


## Revision 181 — Offline verifier qualification review checklist

Replay the QA-01 through QA-10 scenario expectations from independently defined inputs. Scenario entries are documentary prerequisites and expected outcomes only; no fixture harness runs now. The cost and ownership observations in the existing F controls still require real attempt traces. Avoid any production reader dependency, protected/customer fixture or installed toolchain reuse.

Controlling design references: [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [archive_format_parity.contract.md](../../../tests/integration/archive_format_parity.contract.md).

**REQ-BDCD5B16E7EE9DB1F76F-R181-01.** The fixtures owner MUST preserve separately expected traces for skipped downstream stages, interruption and decisive negative test outcomes.

**TEST-BDCD5B16E7EE9DB1F76F-R181-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R181-01).** Compare QA-01 unstarted build and QA-07 initiated but unconfirmed fixture trace. Keep first build NotRun and second observation Interrupted; neither becomes observed Fail or Pass.


## Revision 183 — U1-F deterministic structural decision order

Keep P-01–P-08 as externally prescribed U1-F candidate outcomes and allow selected records to be minted only by future harness authority after admission. Documentary byte hashes do not replace phase observation, expected-role identity, budget schedule, resource custody or terminal proof. Do not run hostile archives or activate tooling for this design check.

Controlling design references: [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [manifest.contract.md](../../samueldb-archive-format/src/ap1/manifest.contract.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [coverage.contract.md](../../samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [archive_format_parity.contract.md](../../../tests/integration/archive_format_parity.contract.md).

**REQ-BDCD5B16E7EE9DB1F76F-R183-01.** Fixture architecture MUST keep observations of framing, unsupported selection, independent role refusal and incomplete admission independently assertable.

**TEST-BDCD5B16E7EE9DB1F76F-R183-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R183-01).** P-02 and P-03 share a changed nested member tag but dispatch at different phases; fixture oracle distinguishes them without reading any object body.


## Revision 188 — Proposed Q0-ORDER1 bounded permutation and evidence

Keep Q0-ORDER1 O-20 through O-26 distinct from Q0 and protected parallel merge fixtures. Supply independent expected pass ordinals and counts from Doc07 for the seven-row case. Capture actual pass coverage and cleanup only under authorized future fixture execution; no expected values masquerading as internal observations. Simulated boundary arithmetic can verify representation preflight without procuring enormous resources; never treat such a control as observed large-array behavior.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [sort.contract.md](../../samueldb-query/src/execution/sort.contract.md) · [reproducibility.contract.md](../../samueldb-query/src/reproducibility.contract.md) · [resource_isolation.contract.md](../../../tests/integration/resource_isolation.contract.md).

**REQ-BDCD5B16E7EE9DB1F76F-R188-01.** Fixture selection MUST retain exact expected order, scope and work schedule independently of candidate outputs.

**TEST-BDCD5B16E7EE9DB1F76F-R188-01 (NotRun; verifies REQ-BDCD5B16E7EE9DB1F76F-R188-01).** O-21 and O-24: compare actual pass vectors in a future qualified run, and label arithmetic simulation separately from allocated-size evidence.
