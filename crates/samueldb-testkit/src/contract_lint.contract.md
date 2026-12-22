---
document_id: "SDB-DOC-486B70808B134C1152B0"
title: "Rust contract: crates/samueldb-testkit/src/contract_lint.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-testkit/src/contract_lint.rs"
contract_level: 4
design_path: "crates/samueldb-testkit/src/contract_lint.contract.md"
implementation_path: "crates/samueldb-testkit/src/contract_lint.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-486B70808B134C1152B0-813FFB0E44","REQ-486B70808B134C1152B0-6D2BA34116","REQ-486B70808B134C1152B0-R152-01","REQ-486B70808B134C1152B0-R152-02"]
test_ids: ["TEST-486B70808B134C1152B0-A2E94225D0","TEST-486B70808B134C1152B0-D1764D4AC7","TEST-486B70808B134C1152B0-R152-01","TEST-486B70808B134C1152B0-R152-02"]
referenced_requirement_ids: ["F56","F82","P099"]
prior_document_sha256: "f874bae50800c9da000933813446c3173e33ed847437850bac7bc3a8482cb68f"
source_revision: "Rev145"
coverage_status: "R152 source-backed review + scoped substantive refinement; D4 pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1c45dd53c0aa1dcbbb4b89e56f155d25c10deff6ed0b03f6ed9dc3afe6c83060"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-486B70808B134C1152B0-813FFB0E44","REQ-486B70808B134C1152B0-6D2BA34116"],"dependency":["TEST-486B70808B134C1152B0-D1764D4AC7"],"verification":["TEST-486B70808B134C1152B0-D1764D4AC7"]}}
paired_requirement_tests: [{"requirement":"REQ-486B70808B134C1152B0-R152-01","test":"TEST-486B70808B134C1152B0-R152-01","status":"NotRun"},{"requirement":"REQ-486B70808B134C1152B0-R152-02","test":"TEST-486B70808B134C1152B0-R152-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-testkit/src/contract_lint.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-testkit/src/contract_lint.rs` · **Owner:** [testkit authority](../../../docs/implementation/crates/testkit.md) · **Origin:** [52-safe-rust-and-contract-governance](../../../docs/implementation/52-safe-rust-and-contract-governance.md).  
**Feature obligations:** [F56](../../../docs/implementation/features/F56.md), [F82](../../../docs/implementation/features/F82.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Pinned Rust inventory, companion paths and proposed PR diff → paired coverage report

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Map exact .rs suffix to sibling, check missing/orphans/aliases and require atomic changes

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject unmatched or duplicate path and unresolved designated references

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Move a file without companion fails; matched rename/add/test fixtures pass
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Owned harnesses and deterministic assurance (R081)

Compare exact tracked Rust targets including benches, test fixtures and build scripts to their sibling companion paths. Reject case-collision and orphaned companions, honoring only a documented trace-only retirement. Filename exists is inventory parity, not semantic approval or evidence that target compiles.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M47-008](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m47-008), [M49-002](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m49-002), [M49-010](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m49-010), [M49-011](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m49-011).

Derive source/contract pair inventory, public API documentation checks and packaging input files from the declared target inventory. A missing public API contract, broken doc link, failing format check or stale artifact hash independently blocks the release evidence; formatting success cannot stand in for docs or packaging.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M48-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m48-001), [M49-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m49-001).

Record required command name, selected toolchain, resolved feature scope and status independently. A skipped or unavailable command is not a pass. An exact formatting check can pass with broken compilation; gate packaging on separate outcomes rather than artifacts from the first successful step.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Given proposed file map F and exact companion names, use a synthetic inventory with Cargo-owned lib.rs, build.rs, and an examples main.rs. Omit only build.rs companion and require a missing-owner verdict for that active target; a trace-only retired target must not be reported as implemented. Emit actual/expected counts and path-level findings; matching counts alone cannot pass.

## Paired interface R091 · L12

[Integration rule L12](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#l12) · [Counterpart](../../../tests/security/defensive_assurance.contract.md).

L12 inventory half: compare active proposed sources lib.rs and build.rs to exact sibling companions; matching count using wrong path still fails. Exact pair satisfies inventory under pinned manifest, not security review or runtime qualification. Report missing/extra paths and owner target basis separately.

## Implementation acceptance R096-TESTS-01

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C01 fixture: approved target list includes root library, build target, and feature-gated example. Swap only build target path spelling in companion inventory before comparison. Matching count neither clears missing exact path nor makes orphan active; record expected/missing/orphan exact paths. Control exact paths match but still confer no implementation or build qualification.

## End-to-end schedule R101-V02-2

[Implementation schedule V02](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v02) · [Step 1](../../../crates/samueldb-testkit/src/lib.contract.md#end-to-end-schedule-r101-v02-1) · [Step 3](../../../tests/integration/advanced_feature_contracts.contract.md#end-to-end-schedule-r101-v02-3). Documentary acceptance only; not executed.

V02 controlled fault: proposed workspace contains active lib.rs and build.rs; duplicate companion label lib.contract.md in another scope to match count while omitting exact build target companion. Stop manifest readiness before use, report missing/extra exact paths, retain only bounded normalized inventory. Positive exact-path set matches but cannot mint build qualification or runtime proof. NotRun.

## G1-V first-build evidence R102

[First-build evidence gate](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

For the first-build target emit two exact inventories: declared active Rust files and matching Markdown companions, including admitted build/test/example sources where selected. Refuse an omitted file masked by an extra same-named companion under another directory; trace-only retired inventory rows do not count as implemented. Retain membership diff and digest of the selected target list independently of compiler and runtime gates.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Wire before runtime fixture groups: collect exact declared Cargo targets for the chosen profile and compare active Rust/companion paths under docs/ARCHITECTURE.md and samueldb-testkit/src/safe_rust_gate.rs inventory consumers. Use an independently normalized manifest list before testing omitted build source or trace-only row. Unknown target expansion or unproved generated-file basis blocks completeness; never create a public inventory-evidence token that qualifies engine admission.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R101-V02-2: expected rejection of inventory with build.rs missing its exact companion cannot be cleared by same count or a retired trace row. Accepting alias/duplicate as active exact pair is Fail. Unavailable normalized manifest or support-file coverage is Incomplete. Preserve exact inventory inputs and diff; rerun on the same approved target map after instrumentation repair or as a newly identified target when membership changes.

## Master clause reconciliation R120 M47-008

[Pinned master clause M47-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2927-L2927) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m47-008). Reviewed-partial; design only, runtime NotRun.

The documented-public-API gate compares the actual selected exported Rust item paths against approved documentation and target/profile obligations, not count of all Markdown files. Pin source, target and feature configuration and negative-control an added public item without contract mapping while retaining exact companion counts. Distinguish private fixture hooks from supported API: documentation/test exposure alone cannot approve a production export.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Required inventory evidence for first-build G1-V selected active targets, including participating examples/harness sources where built. Match authoritative target expansion to every exact companion and keep retired trace rows unmapped to active implementation. Missing manifest enumeration or pair blocks implementation handoff for that target; a passing path inventory supplies no compiler, runtime, profile or global readiness proof.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Read the explicitly selected manifest/target inventory and evidence rules from samueldb-testkit/src/safe_rust_gate.rs only as lint inputs; publishing a report or toggling test target features cannot qualify a runtime build. Verify exact active companion memberships, including approved generated-source policy and trace-only exclusions. Missing trusted expansion leaves Incomplete; stable path count cannot substitute for the real target inventory owner.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK02 inventory evidence: freeze reviewed Cargo target selection and produce expected exact Rust/companion mappings including build/test targets selected in that tuple. Negative remove one active build.rs companion and add an orphan of similar name to keep count constant; expect exact missing and extra path, not a pass by totals. Retain target/feature digest, present set and diagnostics separately from build or runtime proof. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L65: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R113 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R122 | Review section |
| Observability | L67: G1-V first-build evidence R102 | Review section |
| Testing | L1: Rust contract: crates/samueldb-testkit/src/contract_lint.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-486B70808B134C1152B0-813FFB0E44 | 12 | requirement_group |
| REQ-486B70808B134C1152B0-6D2BA34116 | 17 | requirement_group |
| TEST-486B70808B134C1152B0-A2E94225D0 | 22 | evidence_group |
| TEST-486B70808B134C1152B0-D1764D4AC7 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R085; L48: Given proposed file map F and exact companion names, use a synthetic inventory with Cargo-owned lib.rs, build.rs, and an examples main.rs. Omit only build.rs companion and require a missing-owner verdict for that active target; a trace-only retired target must not be reported as implemented. Emit actual/expected counts and path-level findings; matching counts alone cannot pass. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Map exact .rs suffix to sibling, check missing/orphans/aliases and require atomic changes; existing IDs REQ-486B70808B134C1152B0-813FFB0E44, REQ-486B70808B134C1152B0-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R128; L102: Read the explicitly selected manifest/target inventory and evidence rules from samueldb-testkit/src/safe_rust_gate.rs only as lint inputs; publishing a report or toggling test target features cannot qualify a runtime build. Verify exact active companion memberships, including approved generated-source policy and trace-only exclusions. Missing trusted expansion leaves Incomplete; stable path count cannot substitute for the real target inventory owner.; existing IDs TEST-486B70808B134C1152B0-D1764D4AC7 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R113; L84: R101-V02-2: expected rejection of inventory with build.rs missing its exact companion cannot be cleared by same count or a retired trace row. Accepting alias/duplicate as active exact pair is Fail. Unavailable normalized manifest or support-file coverage is Incomplete. Preserve exact inventory inputs and diff; rerun on the same approved target map after instrumentation repair or as a newly identified target when membership changes. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R131; L108: VPK02 inventory evidence: freeze reviewed Cargo target selection and produce expected exact Rust/companion mappings including build/test targets selected in that tuple. Negative remove one active build.rs companion and add an orphan of similar name to keep count constant; expect exact missing and extra path, not a pass by totals. Retain target/feature digest, present set and diagnostics separately from build or runtime proof. NotRun.; existing IDs TEST-486B70808B134C1152B0-D1764D4AC7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-486B70808B134C1152B0-813FFB0E44, REQ-486B70808B134C1152B0-6D2BA34116 and existing verification identifiers TEST-486B70808B134C1152B0-D1764D4AC7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Pinned tracked source inventory and the proposed path changes produce a paired coverage report for exact source/contract paths. Testkit records inventory parity; it does not approve semantic readiness or assert build success.

Related controlling paths: [testkit.md](../../../docs/implementation/crates/testkit.md) · [414-r083-master-clause-contract-audit.md](../../../docs/implementation/414-r083-master-clause-contract-audit.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md).


**REQ-486B70808B134C1152B0-R152-01.** MUST evaluate source and companion changes together against the same pinned inventory, distinguishing a matched rename from a new source and an abandoned orphan companion.

**TEST-486B70808B134C1152B0-R152-01 (NotRun; verifies REQ-486B70808B134C1152B0-R152-01).** NotRun: rename an existing fixture Rust path and its companion as one proposed diff; then omit the companion rename and assert the second diff reports both missing and orphaned paths.

**REQ-486B70808B134C1152B0-R152-02.** MUST report casing collisions and path aliases independently from exact matches, without crediting a similarly named or case-folded companion as the required documented source path.

**TEST-486B70808B134C1152B0-R152-02 (NotRun; verifies REQ-486B70808B134C1152B0-R152-02).** NotRun: stage contract paths differing only by capitalization for one tracked fixture and assert collision refusal rather than two coverage credits.

**Applicability:** Inventory coverage of tracked Rust targets including tests, benches and build scripts; the MSDS sections remain contextual rather than a fixed-count pass condition.

**Open before D4:** The actual activated source inventory and automated gate execution are absent; these design checks cannot certify runtime or all semantic obligations.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
