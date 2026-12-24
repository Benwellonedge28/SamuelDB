---
document_id: "SDB-DOC-7737797D71B5B032ADF3"
title: "Rust contract: crates/samueldb-testkit/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 238
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-testkit/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-testkit/src/lib.contract.md"
implementation_path: "crates/samueldb-testkit/src/lib.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-7737797D71B5B032ADF3-813FFB0E44","REQ-7737797D71B5B032ADF3-6D2BA34116","REQ-7737797D71B5B032ADF3-R154-01","REQ-7737797D71B5B032ADF3-R154-02","REQ-7737797D71B5B032ADF3-R238-01"]
test_ids: ["TEST-7737797D71B5B032ADF3-A2E94225D0","TEST-7737797D71B5B032ADF3-1559B87472","TEST-7737797D71B5B032ADF3-988B5DEC8E","TEST-7737797D71B5B032ADF3-R154-01","TEST-7737797D71B5B032ADF3-R154-02","TEST-7737797D71B5B032ADF3-R238-01"]
referenced_requirement_ids: ["F56","F82","P099"]
prior_document_sha256: "10c7ec344fe87400fb17f4d405d6563d263bb34a80b1a6ec12e5ddec7b7a6a55"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8c505b277345316582e4dfd210f9f40d01509b650e299ee0c016b44fc8702b40"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-7737797D71B5B032ADF3-813FFB0E44","REQ-7737797D71B5B032ADF3-6D2BA34116"],"dependency":["TEST-7737797D71B5B032ADF3-988B5DEC8E"],"verification":["TEST-7737797D71B5B032ADF3-988B5DEC8E"]}}
paired_requirement_tests: [{"requirement":"REQ-7737797D71B5B032ADF3-R154-01","test":"TEST-7737797D71B5B032ADF3-R154-01","status":"NotRun"},{"requirement":"REQ-7737797D71B5B032ADF3-R154-02","test":"TEST-7737797D71B5B032ADF3-R154-02","status":"NotRun"},{"requirement":"REQ-7737797D71B5B032ADF3-R238-01","test":"TEST-7737797D71B5B032ADF3-R238-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-testkit/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-testkit/src/lib.rs` · **Owner:** [testkit authority](../../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F56](../../../docs/implementation/features/F56.md), [F82](../../../docs/implementation/features/F82.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for testkit; bind declared sibling modules (contract_lint, database, fault_injection, fixtures, property, recovery, safe_rust_gate, storage, transactions), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Owned harnesses and deterministic assurance (R081)

Expose isolated harness constructors but never a production mode that overrides providers, fences or Safe Rust qualification. Verify default compile features expose no test-only authority injection on production targets and that fixture helpers perform no work on import.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M48-002](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m48-002), [M48-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m48-003), [M52-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m52-001).

Require dependency policy and audit evidence to record exact lock identity and scanner advisory snapshot, and distinguish never run, stale, clean and rejected. Offline or unavailable scanning may permit a design-only review, not a clean release attestation. Fixtures and gate output carry no claims about unobserved vulnerabilities.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Maintain distinct evidence types for ExpectedFixture, SimulatedObservation and QualifiedRuntimeObservation, each bound to immutable profile and fixture digests. Supply one of each under the same fixture ID: only separately admitted runtime evidence can qualify that runtime target; neither documentary oracle nor simulated result can be relabeled by caller or merged on fixture ID alone. Emit outcome provenance and missing evidence keys.

## Paired interface R092 · V06

[Integration rule V06](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v06) · [Counterpart](../../../tests/integration/advanced_feature_contracts.contract.md).

V06 harness half: represent a synthetic control, fixture checksum and actual runtime evidence as distinguishable provenance, all carrying immutable capability tuple. Try to submit successful synthetic verdict as required runtime evidence and refuse even with same exact data. Matching approved evidence can satisfy only its own gate; aggregate incomplete remains incomplete. No runtime qualification claimed by this contract.

## Implementation acceptance R096-TESTS-02

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C02 fixture: receive documentary expected and synthetic observed records labelled same fixture ID but different profile fingerprints. At final aggregation refuse evidence-type or profile substitution; do not add to runtime passed counts. Match exact approved profile as simulation-only positive control. Emit documentary/simulation/runtime counters and independent missing-evidence category, not a generic failure.

## End-to-end schedule R101-V02-1

[Implementation schedule V02](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v02) · [Step 2](../../../crates/samueldb-testkit/src/contract_lint.contract.md#end-to-end-schedule-r101-v02-2) · [Step 3](../../../tests/integration/advanced_feature_contracts.contract.md#end-to-end-schedule-r101-v02-3). Documentary acceptance only; not executed.

V02 setup: assemble evidence register for exact target T, selected feature set F, locked dependency graph L and authority policy G. Include documentary expected outcome, synthetic-observed verdict and separate qualified-runtime placeholder as distinct immutable types. Positive fixture provides verified inventory only; no runtime placeholder may be filled by renamed simulation. NotRun.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R101-V02-1 key documentary vector, inventory observation and simulated verdict by same target feature/lock/policy tuple but distinct provenance kinds. Test that replacing only proof kind cannot fill required runtime signoff even with matching evidence digest labels. Missing source/proof-origin observer is Incomplete, not a valid runtime gate from synthetic consensus or matching source listing.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Before linking integration runners, consume target membership from samueldb-testkit/src/contract_lint.rs and fixture provenance from samueldb-testkit/src/fixtures.rs, then expose only harness assembly under exact target/feature identity. Release signoff reads proof-kind-tagged reports after their independent observations; incomplete inventory or missing proof-kind provenance blocks aggregation rather than exposing a runtime fixture or qualification setter.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R101-V02-1: refusing runtime qualification from a matching synthetic verdict is expected. A reached aggregation which relabels simulation as runtime is Fail; missing proof-kind capture is Incomplete; unexecuted runtime remains NotRun. Preserve immutable tuple and evidence-kind metadata; discard only harness copies and rerun using verified row provenance, not amended proof labels.

## Master clause reconciliation R120 M49-012

[Pinned master clause M49-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2971-L2971) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m49-012). Reviewed-partial; design only, runtime NotRun.

Preserve green format/compile/lint/test statuses separately from named database-correctness witnesses. Synthetic release packet with green CI but unobserved post-switch cancellation/receipt behavior cannot qualify the promised profile; compare exact target/config and independent expected required runtime/authority evidence. No documentary/simulated fixture result can fill a missing observed lane by retagging proof provenance.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

G1-V release evidence aggregation requires exact target, features, lock/toolchain, scope and distinct document/model/runtime proof kinds; evidence owner is the release gate, not fixture runner identity. Missing qualified observation leaves only that lane NotRun or Incomplete and performs no activation. Requalify impacted lanes after relevant tuple/verification changes; a passing simulation cannot be re-keyed as runtime proof.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

The testkit aggregator may consume evidence declared by samueldb-testkit/src/fixtures.rs and samueldb-testkit/src/safe_rust_gate.rs, but neither synthetic verdict nor same-labelled test token acts as profile activation authority. A control attempts to pass an expected fixture outcome in a measured runtime slot; observe blocked qualification with no provider constructor call. Preserve test evidence kinds rather than publishing a runtime override.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP01 evidence-type worksheet: identical admitted target tuple and fixture digest appear once as documentary oracle, once simulated result and once absent independently observed run. Expected aggregate retains each proof class and prevents simulated pass from filling runtime row. Retain minimum missing-witness identifier, exact build/target and independently predicted disposition; no affirmative readiness from total number of green-looking rows. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | L83: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L1: Rust contract: crates/samueldb-testkit/src/lib.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-7737797D71B5B032ADF3-813FFB0E44 | 12 | requirement_group |
| REQ-7737797D71B5B032ADF3-6D2BA34116 | 17 | requirement_group |
| TEST-7737797D71B5B032ADF3-A2E94225D0 | 22 | evidence_group |
| TEST-7737797D71B5B032ADF3-1559B87472 | 61 | evidence_group |
| TEST-7737797D71B5B032ADF3-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: Maintain distinct evidence types for ExpectedFixture, SimulatedObservation and QualifiedRuntimeObservation, each bound to immutable profile and fixture digests. Supply one of each under the same fixture ID: only separately admitted runtime evidence can qualify that runtime target; neither documentary oracle nor simulated result can be relabeled by caller or merged on fixture ID alone. Emit outcome provenance and missing evidence keys. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for testkit; bind declared sibling modules (contract_lint, database, fault_injection, fixtures, property, recovery, safe_rust_gate, storage, transactions), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-7737797D71B5B032ADF3-813FFB0E44, REQ-7737797D71B5B032ADF3-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R126; L96: The testkit aggregator may consume evidence declared by samueldb-testkit/src/fixtures.rs and samueldb-testkit/src/safe_rust_gate.rs, but neither synthetic verdict nor same-labelled test token acts as profile activation authority. A control attempts to pass an expected fixture outcome in a measured runtime slot; observe blocked qualification with no provider constructor call. Preserve test evidence kinds rather than publishing a runtime override.; existing IDs TEST-7737797D71B5B032ADF3-988B5DEC8E | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R114; L78: R101-V02-1: refusing runtime qualification from a matching synthetic verdict is expected. A reached aggregation which relabels simulation as runtime is Fail; missing proof-kind capture is Incomplete; unexecuted runtime remains NotRun. Preserve immutable tuple and evidence-kind metadata; discard only harness copies and rerun using verified row provenance, not amended proof labels. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R133; L102: VP01 evidence-type worksheet: identical admitted target tuple and fixture digest appear once as documentary oracle, once simulated result and once absent independently observed run. Expected aggregate retains each proof class and prevents simulated pass from filling runtime row. Retain minimum missing-witness identifier, exact build/target and independently predicted disposition; no affirmative readiness from total number of green-looking rows. NotRun.; existing IDs TEST-7737797D71B5B032ADF3-988B5DEC8E | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-7737797D71B5B032ADF3-813FFB0E44, REQ-7737797D71B5B032ADF3-6D2BA34116 and existing verification identifiers TEST-7737797D71B5B032ADF3-988B5DEC8E are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Test-only fixture/oracle/fault/build evidence façade → qualified test report input. Design boundary, not a verified Rust API.

Controlling and related design paths: [testkit.md](../../../docs/implementation/crates/testkit.md) · [18-conformance-and-implementation-order.md](../../../docs/implementation/18-conformance-and-implementation-order.md) · [F56.md](../../../docs/implementation/features/F56.md) · [F82.md](../../../docs/implementation/features/F82.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [415-r084-master-authority-and-boundary-audit.md](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [418-r087-portability-operations-implementation-handoff.md](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md).

### Normative behaviour and paired acceptance

**REQ-7737797D71B5B032ADF3-R154-01.** MUST distinguish design, build and runtime proof kinds in aggregate

**TEST-7737797D71B5B032ADF3-R154-01 (NotRun; verifies REQ-7737797D71B5B032ADF3-R154-01).** One design review Pass and unexecuted runtime test NotRun cannot yield runtime Pass. (NotRun).

**REQ-7737797D71B5B032ADF3-R154-02.** MUST bind exact target/features/lock/toolchain and never activate runtime privilege

**TEST-7737797D71B5B032ADF3-R154-02 (NotRun; verifies REQ-7737797D71B5B032ADF3-R154-02).** Report Pass for target T1 memory profile; T2 hosted profile cannot consume that result as activation or mutate production state. (NotRun).

### Applicability and remaining decisions

G1-V evidence aggregation, release owner external. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 157 — G1-V semantic reconciliation

### Rev157 first-profile module admission register

For the explicit first G1-V library cell, the eligible planned source module set (relative to this crate src directory, with .rs suffix) is: `contract_lint.rs`, `database.rs`, `fault_injection.rs`, `fixtures.rs`, `lib.rs`, `property.rs`, `safe_rust_gate.rs`, `storage.rs`, `transactions.rs`. Exclude from this cell: `recovery.rs`. Dev-only fixture and independent arithmetic/typed owner observation, exact source/closure gates and volatile storage/transaction harness; no durable recovery test module in this cell. This is an owner-constrained proposed module admission set, not an observed module import graph or an instruction to implement an entire shared module. Restrict each included shared module to the stated first-profile branch; expose only the qualified re-exports and keep internal helpers private. Explicitly cfg-exclude other files and non-G1-V code paths from this cell. If an included module requires an excluded module, an unreviewed import or an absent helper, stop before changing the graph and reconcile the owning port; do not remove a required fixture or add a default feature to make the build pass. The actual Rust module/import/target graph, cfgs, compilation and behavioral acceptance remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [testkit.md](../../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [contract_lint.contract.md](contract_lint.contract.md) · [database.contract.md](database.contract.md) · [fault_injection.contract.md](fault_injection.contract.md) · [fixtures.contract.md](fixtures.contract.md) · [property.contract.md](property.contract.md) · [safe_rust_gate.contract.md](safe_rust_gate.contract.md) · [storage.contract.md](storage.contract.md) · [transactions.contract.md](transactions.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `contract_lint.rs`, `database.rs`, `fault_injection.rs`, `fixtures.rs`, `lib.rs`, `property.rs`, `recovery.rs`, `safe_rust_gate.rs`, `storage.rs`, `transactions.rs`. Exclude from this cell: none within this src owner tree. Role: Verification-only exact owner/injected adapter fixture observation, deterministic fault, safe Rust and independent acceptance, no normal runtime reachability or direct native provider ownership. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [contract_lint.contract.md](contract_lint.contract.md) · [database.contract.md](database.contract.md) · [fault_injection.contract.md](fault_injection.contract.md) · [fixtures.contract.md](fixtures.contract.md) · [property.contract.md](property.contract.md) · [recovery.contract.md](recovery.contract.md) · [safe_rust_gate.contract.md](safe_rust_gate.contract.md) · [storage.contract.md](storage.contract.md) · [transactions.contract.md](transactions.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 238 — Proposed private D1C verification fixture (pending grouped approval)

Proposed pending grouped owner approval: select only recovery helper under distinct d1c-recovery-fixture; mixed G1V compile-refused; ordinary nine-role G1V verification helper group unchanged. No D1C runtime composition, no public receipt.

**REQ-7737797D71B5B032ADF3-R238-01.** Preserve the exact scoped independent fixture and withheld public authority; no approval follows from tested draft.

**TEST-7737797D71B5B032ADF3-R238-01 (NotRun contractual register; verifies REQ-7737797D71B5B032ADF3-R238-01).** Reproduce the named selected actual owner/private observations and independent negative cases; separately record local draft tests. No production or hosted readiness follows.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.
