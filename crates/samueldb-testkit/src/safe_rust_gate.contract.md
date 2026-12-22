---
document_id: "SDB-DOC-5B84EE348C53D20AD4EE"
title: "Rust contract: crates/samueldb-testkit/src/safe_rust_gate.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 181
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-testkit/src/safe_rust_gate.rs"
contract_level: 4
design_path: "crates/samueldb-testkit/src/safe_rust_gate.contract.md"
implementation_path: "crates/samueldb-testkit/src/safe_rust_gate.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5B84EE348C53D20AD4EE-813FFB0E44","REQ-5B84EE348C53D20AD4EE-6D2BA34116","REQ-5B84EE348C53D20AD4EE-5879F4F46D","REQ-5B84EE348C53D20AD4EE-R154-01","REQ-5B84EE348C53D20AD4EE-R154-02","REQ-5B84EE348C53D20AD4EE-R176-01","REQ-5B84EE348C53D20AD4EE-R177-01","REQ-5B84EE348C53D20AD4EE-R178-01","REQ-5B84EE348C53D20AD4EE-R179-01","REQ-5B84EE348C53D20AD4EE-R180-01","REQ-5B84EE348C53D20AD4EE-R181-01"]
test_ids: ["TEST-5B84EE348C53D20AD4EE-A2E94225D0","TEST-5B84EE348C53D20AD4EE-E5D679EA71","TEST-5B84EE348C53D20AD4EE-R154-01","TEST-5B84EE348C53D20AD4EE-R154-02","TEST-5B84EE348C53D20AD4EE-R176-01","TEST-5B84EE348C53D20AD4EE-R177-01","TEST-5B84EE348C53D20AD4EE-R178-01","TEST-5B84EE348C53D20AD4EE-R179-01","TEST-5B84EE348C53D20AD4EE-R180-01","TEST-5B84EE348C53D20AD4EE-R181-01"]
referenced_requirement_ids: ["F56","F82","P099"]
prior_document_sha256: "b23536ea7b310bcf531840978c1afca7efa891f8783333a87179d8a580f178ec"
source_revision: "Rev145"
coverage_status: "U1-F qualification review record only; no activation"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ab997c20c2059dbc460d59e25bd1f84b8fd975405bd06607a5c4101d6ce22183"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-5B84EE348C53D20AD4EE-813FFB0E44","REQ-5B84EE348C53D20AD4EE-6D2BA34116"],"dependency":["TEST-5B84EE348C53D20AD4EE-E5D679EA71"],"verification":["TEST-5B84EE348C53D20AD4EE-E5D679EA71"]}}
paired_requirement_tests: [{"requirement":"REQ-5B84EE348C53D20AD4EE-R154-01","test":"TEST-5B84EE348C53D20AD4EE-R154-01","status":"NotRun"},{"requirement":"REQ-5B84EE348C53D20AD4EE-R154-02","test":"TEST-5B84EE348C53D20AD4EE-R154-02","status":"NotRun"},{"requirement":"REQ-5B84EE348C53D20AD4EE-R176-01","test":"TEST-5B84EE348C53D20AD4EE-R176-01","status":"NotRun"},{"requirement":"REQ-5B84EE348C53D20AD4EE-R177-01","test":"TEST-5B84EE348C53D20AD4EE-R177-01","status":"NotRun"},{"requirement":"REQ-5B84EE348C53D20AD4EE-R178-01","test":"TEST-5B84EE348C53D20AD4EE-R178-01","status":"NotRun"},{"requirement":"REQ-5B84EE348C53D20AD4EE-R179-01","test":"TEST-5B84EE348C53D20AD4EE-R179-01","status":"NotRun"},{"requirement":"REQ-5B84EE348C53D20AD4EE-R180-01","test":"TEST-5B84EE348C53D20AD4EE-R180-01","status":"NotRun"},{"requirement":"REQ-5B84EE348C53D20AD4EE-R181-01","test":"TEST-5B84EE348C53D20AD4EE-R181-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-testkit/src/safe_rust_gate.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-testkit/src/safe_rust_gate.rs` · **Owner:** [testkit authority](../../../docs/implementation/crates/testkit.md) · **Origin:** [52-safe-rust-and-contract-governance](../../../docs/implementation/52-safe-rust-and-contract-governance.md).  
**Feature obligations:** [F56](../../../docs/implementation/features/F56.md), [F82](../../../docs/implementation/features/F82.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Resolved graph, target matrix, syntax/expansion and linked-material evidence → gate result by profile

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify forbid coverage and reviewed source/provenance; reject unsafe/FFI or unknown packages

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Block unsupported profile or release; no exception in project code

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Fixture for hidden generated unsafe or transitive dependency fails separately from compile success
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Owned harnesses and deterministic assurance (R081)

Inspect each declared target and full resolved dependency/build closure under its exact configuration, retaining evidence tied to lock and target fingerprints. A safe package with one unsupported transitive native build role fails that profile; running only the default build is insufficient for another feature selection.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M47-004](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m47-004), [M47-005](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m47-005), [M47-006](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m47-006), [M47-007](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m47-007), [M49-006](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m49-006), [M49-007](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m49-007).

Scope build attestations to the workspace target, lock, feature combination and dependency closure. Check inherited lint policy on every crate and reject a fixture that compiles but brings an unsafe or unapproved transitive helper into one optional target. A clean default Clippy run and source-only scan do not attest other targets.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M47-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m47-001), [M47-002](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m47-002), [M47-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m47-003), [M49-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m49-003).

Produce separate toolchain-proof fields for confirmed selected version, crate edition, and exercised target/feature closure. The proposed 1.97 floor is not a verified toolchain fact; missing verification blocks a qualification claim. A dependency feature that builds in the default target but fails on an enabled target cannot inherit workspace pass status.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Check resolved dependency/build target matrix using one synthetic approved target and one containing an unqualified native dependency only in its selected feature configuration. The latter must refuse without treating source lints on library root as enough. Report compiler and resolved input digests, closure status, reason, and explicit nonqualification for missing dependency evidence.

## Paired interface R090 · E05

[Integration rule E05](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#e05) · [Counterpart](../../../tests/integration/composition_profiles.contract.md).

E05 build evidence half paired with tests/integration/composition_profiles: resolve exact feature declarations for two synthetic bundles whose public labels both say embedded. One closure is qualified, other has unverified build dependency. Missing evidence, target mismatch or prohibited dependency cannot use the qualified bundle's report by label. Emit per-target source/lock/features digest, proof class and explicit absence of implementation readiness claims.

## Paired interface R093 · V06

[Integration rule V06](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#v06) · [Counterpart](../../../tests/integration/composition_profiles.contract.md).

V06 closure half paired with integration/composition_profiles: independently verify locked target, effective features and entire build/runtime dependency closure per requested profile. Synthetic qualified minimal embedded and unqualified optional feature build share most packages, but mismatched target or omitted build-script review invalidates only that admission tuple. Record exact digest and reason, not compiler-only pass as Safe Rust qualification.

## Implementation acceptance R094-TESTS-03

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A03 condition: approved minimal target and optional feature target differ by one unreviewed build dependency. Interrupt gate scan when optional closure reaches undisclosed node. Neither approval nor target activation follows; release transient evaluator state, retain unresolved evidence key. Emit per-target closure digest, missing dependency class and Unsupported/unqualified label distinctly from synthetic positive's exact matched build record.

## End-to-end schedule R099-V08-1

[Implementation schedule V08](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v08) · [Step 2](../../../tests/integration/composition_profiles.contract.md#end-to-end-schedule-r099-v08-2) · [Step 3](../../../tests/security/defensive_assurance.contract.md#end-to-end-schedule-r099-v08-3). Documentary acceptance only; not executed.

V08 setup: lock exact target/profile closure for synthetic approved minimal embedded, and similar optional extension profile whose dependency evidence is explicitly missing. Record actual resolved build/feature inputs and category of new dependency; source lints are separate from closure verification.

## G1-V first-build evidence R102

[First-build evidence gate](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#first-build-evidence-gate). Documentary acceptance only; not executed.

The G1-V readiness record MUST bind source digest, resolved lock and selected feature/target closure, actual compiler identity, and independently reviewed source/build-script/dependency evidence under P-SAFE. Run a missing dependency-review control and require Unqualified with zero activation; synthetic qualifier output, proposed compiler version, source-level forbid directive and ZIP checksum each remain insufficient. Record unrun gates as NotRun.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Wire after samueldb-testkit/src/contract_lint.rs can enumerate exact active target companions and samueldb-core/src/capability.rs exposes the requested minimal profile as inert metadata. Resolve approved compiler, lock, features/target, generated and build dependency closure before executing any selected test. Release evidence consumes this provenance, not library exports; absent target, dependency or provenance reviewer evidence blocks qualification before runtime setup.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

For R099-V08-1, unavailable resolved build/target graph or missing reviewer evidence means Incomplete; an observed forbidden dependency under the admitted tuple is Fail. Unsupported feature tuple is labelled outside scope, never assumed safe. Retain exact lock/source/tool digests and unresolved dependency evidence; run again only on exact evidence repair or new explicitly identified build, never relabel the prior result.

## Master clause reconciliation R119 M47-004

[Pinned master clause M47-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2923-L2923) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m47-004). Reviewed-partial; design only, runtime NotRun.

Verify Safe Rust on exact resolved target closure, not merely at library root: synthetic positive locked minimal G1-V and negative optional configuration with unqualified build/dependency node. Keep reviewer/build-script/generated-source provenance and target/feature digest separate. Missing closure proof leaves unqualified status; a passed source directive or similarly named package cannot authorize Native/FFI/unsafe substitution.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Required before first-build G1-V qualification. Bind actual Rust toolchain, locked resolved target/features, generated/build and runtime dependency closure, and independently reviewed P-SAFE evidence. If any closure or owner evidence is incomplete, block that candidate rather than quiet feature substitution or unsafe/native fallback. This proof gates only the exact embedded build, not D1C, external providers or any deployment profile.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Build evidence inspection may read exact locked target/feature closure and active path declarations through samueldb-testkit/src/contract_lint.rs. It cannot assign runtime privileges, select a wider provider by convenience, or count absent generated/build dependency as verified. Only reviewed exact tuple may proceed to qualification; unavailable compiler/dependency provenance leaves block before runtime invocation.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK01 build evidence: preserve exact toolchain identity, target and selected feature closure, lockfile and source digests, build/generated-source inventory, and per-item P-SAFE decisions. Fixture compares minimal embedded closure with otherwise similarly labelled case whose selected build script lacks evidence. Only matching approved tuple can reach first activation; synthetic pass and absent reviewer record remain separately labelled. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-021

**Time memory evidence join.**

- **Input and exact expected result:** Numerical performance worksheet preflight: bind sample case to exact source/toolchain/target/feature/profile plus fixture digests for compact Decimal(1,E) and deliberate explicit expansion where E=10^45. Expect bounded qualified comparison separate from explicit expansion refusal; never compare lanes by value text. G1-V and optional implementations get separate evidence tuples.
- **Scope, failure and reviewer evidence:** Record proposed monotonic measurement scope, warm/cold setup, attempts/success/exhaustion counts and maximum live charged units/allocator observation independently. Missing clocks or resource observer is Incomplete, not a benchmark zero. No performance number or test run claimed. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L103: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L79: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L123: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L85: Failure decisions R112 | Review section |
| Serialization | L83: literal candidate | Review context |
| Compatibility | L97: Release qualification relevance R122 | Review section |
| Observability | L73: G1-V first-build evidence R102 | Review section |
| Testing | L1: Rust contract: crates/samueldb-testkit/src/safe_rust_gate.rs | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-5B84EE348C53D20AD4EE-813FFB0E44 | 12 | requirement_group |
| REQ-5B84EE348C53D20AD4EE-6D2BA34116 | 17 | requirement_group |
| REQ-5B84EE348C53D20AD4EE-5879F4F46D | 77 | normative_line |
| TEST-5B84EE348C53D20AD4EE-A2E94225D0 | 22 | evidence_group |
| TEST-5B84EE348C53D20AD4EE-E5D679EA71 | 109 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R085; L48: Check resolved dependency/build target matrix using one synthetic approved target and one containing an unqualified native dependency only in its selected feature configuration. The latter must refuse without treating source lints on library root as enough. Report compiler and resolved input digests, closure status, reason, and explicit nonqualification for missing dependency evidence. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Verify forbid coverage and reviewed source/provenance; reject unsafe/FFI or unknown packages; existing IDs REQ-5B84EE348C53D20AD4EE-813FFB0E44, REQ-5B84EE348C53D20AD4EE-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L104–109, Dependency and authority boundary R127; L108: Build evidence inspection may read exact locked target/feature closure and active path declarations through samueldb-testkit/src/contract_lint.rs. It cannot assign runtime privileges, select a wider provider by convenience, or count absent generated/build dependency as verified. Only reviewed exact tuple may proceed to qualification; unavailable compiler/dependency provenance leaves block before runtime invocation.; existing IDs TEST-5B84EE348C53D20AD4EE-E5D679EA71 | Review applicability and completeness |
| Failure/recovery | L86–91, Failure decisions R112; L90: For R099-V08-1, unavailable resolved build/target graph or missing reviewer evidence means Incomplete; an observed forbidden dependency under the admitted tuple is Fail. Unsupported feature tuple is labelled outside scope, never assumed safe. Retain exact lock/source/tool digests and unresolved dependency evidence; run again only on exact evidence repair or new explicitly identified build, never relabel the prior result. | Review applicability and completeness |
| Acceptance evidence | L110–115, Implementation evidence packet R131; L114: VPK01 build evidence: preserve exact toolchain identity, target and selected feature closure, lockfile and source digests, build/generated-source inventory, and per-item P-SAFE decisions. Fixture compares minimal embedded closure with otherwise similarly labelled case whose selected build script lacks evidence. Only matching approved tuple can reach first activation; synthetic pass and absent reviewer record remain separately labelled. NotRun.; existing IDs TEST-5B84EE348C53D20AD4EE-E5D679EA71 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-5B84EE348C53D20AD4EE-813FFB0E44, REQ-5B84EE348C53D20AD4EE-6D2BA34116 and existing verification identifiers TEST-5B84EE348C53D20AD4EE-E5D679EA71 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Actual selected target/feature closure and generated/link evidence → gate verdict. Design boundary, not a verified Rust API.

Controlling and related design paths: [testkit.md](../../../docs/implementation/crates/testkit.md) · [18-conformance-and-implementation-order.md](../../../docs/implementation/18-conformance-and-implementation-order.md) · [453-r122-master-dispositions-and-qualified-release-gates.md](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [F56.md](../../../docs/implementation/features/F56.md) · [F82.md](../../../docs/implementation/features/F82.md) · [414-r083-master-clause-contract-audit.md](../../../docs/implementation/414-r083-master-clause-contract-audit.md).

### Normative behaviour and paired acceptance

**REQ-5B84EE348C53D20AD4EE-R154-01.** MUST inspect generated/build/dev/transitive sources, not merely explicit crate syntax

**TEST-5B84EE348C53D20AD4EE-R154-01 (NotRun; verifies REQ-5B84EE348C53D20AD4EE-R154-01).** Compilation succeeds but generated unit contains unsafe block, or dependency has unqualified FFI: block P-SAFE. (NotRun).

**REQ-5B84EE348C53D20AD4EE-R154-02.** MUST treat absent closure material or unknown toolchain as blocked, not absence of violation

**TEST-5B84EE348C53D20AD4EE-R154-02 (NotRun; verifies REQ-5B84EE348C53D20AD4EE-R154-02).** Lock graph known but generated host unit missing; report incomplete/blocked; no release pass until exact reviewed closure present. (NotRun).

### Applicability and remaining decisions

Required first-build G1-V gate. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 176 — Real-source qualification boundary for U1-H

Any U1-H qualification is scoped to exact chosen provider and activated host/target units, normal/build/dev source closure, features, lock and toolchain. Host facilities must be evidenced, not presumed because a high-level interface is nominally safe. Reject unexplained native or unsafe dependency paths, unapproved default feature unions and unsupported platform assumptions. Independent source and parser evidence is required in addition to syntax or dependency inspection.

Controlling design references: [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [reader.contract.md](../../../apps/samueldb-archive-verify/src/reader.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-5B84EE348C53D20AD4EE-R176-01.** P-SAFE evidence for the fixture cell MUST NOT be reused as real-host provider or build qualification without inspecting the actually selected source closure.

**TEST-5B84EE348C53D20AD4EE-R176-01 (NotRun; verifies REQ-5B84EE348C53D20AD4EE-R176-01).** A synthetic build admissible in isolation adds one unreviewed host-enabled dependency unit. Reject real-host qualification without altering the approved fixture boundary.


## Revision 177 — Offline U1-F build qualification and digest evidence

Inspect actual selected Rust source, build-host units, toolchain and test configuration for the exact future U1-F qualification tuple. Unselected workspace paths cannot justify marking a selected branch safe; no reliance on a feature name or vendor claim alone. A functional checksum test does not prove P-SAFE. No live-source capability, parser dependency or cross-target conclusion implied.

Controlling design references: [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.lock.contract.md](../../../Cargo.lock.contract.md) · [checksum.contract.md](../../samueldb-encoding/src/checksum.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-5B84EE348C53D20AD4EE-R177-01.** Safe Rust qualification MUST bind exact selected closure for private test and product targets and must remain separate from functional digest known answers.

**TEST-5B84EE348C53D20AD4EE-R177-01 (NotRun; verifies REQ-5B84EE348C53D20AD4EE-R177-01).** A future fixture passes all known answers, but its actual selected build-host unit contains an unapproved native or unsafe edge. Keep qualification Blocked or Failed per observed evidence; do not report P-SAFE.


## Revision 178 — Published SHA-256 provider source screening

Static P-SAFE screen rejected exact published hmac-sha256 1.1.15 and 1.1.17 due to source included in the library independently of optional trait features. compute-sha256 0.0.4 includes a compiled-source unsafe-code prohibition and no dependency/build script in normalized manifest, but this is candidate evidence, not qualified compiler inspection for the new selected host↔target, lint or toolchain closure.

Controlling design references: [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.lock.contract.md](../../../Cargo.lock.contract.md) · [checksum.contract.md](../../samueldb-encoding/src/checksum.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-5B84EE348C53D20AD4EE-R178-01.** The verifier build gate MUST keep exact artifact-level review separate from approved selected-source compile evidence and refuse a source unit with unsafe Rust even if just a safe public method is used.

**TEST-5B84EE348C53D20AD4EE-R178-01 (NotRun; verifies REQ-5B84EE348C53D20AD4EE-R178-01).** Submit exact unapproved hmac-sha256 1.1.17 as default-off in a fixture plan claiming only its digest API. Refuse the selected unit under source policy without running it.


## Revision 179 — Approved design-only U1-F SHA-256 dependency

The design now selects one provider version, which can narrow the future review but cannot pass it. Record that static artifact identity and an unsafe-code prohibition were observed in the published source. Require separately observed selected host/target behavior and dependency closure, including any test/toolchain units, selected/default features, generated code and linkage expectations. No execution qualification can be inferred from the independent known-answer documentation.

Controlling design references: [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.lock.contract.md](../../../Cargo.lock.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-5B84EE348C53D20AD4EE-R179-01.** The Safe Rust gate MUST keep current static source evidence distinct from future installed and selected-graph verification of the approved design input.

**TEST-5B84EE348C53D20AD4EE-R179-01 (NotRun; verifies REQ-5B84EE348C53D20AD4EE-R179-01).** Given matching normalized manifest and source hashes but absent exact compiled source/feature inspection, keep the provider gate unverified; do not inherit a pass from a different profile.


## Revision 180 — Proposed native offline fixture build tuple

The exact official archive digest table pins candidate input metadata only. Actual component binary bytes, linker and target trusted base are not inspected. Independently inspect target/build/test source closure and retained effective policy for the private harness, including standard test units distinguished as trusted base (not a third-party project edge). The actual configured compiler flags must match the proposal, including baseline target CPU and no unreviewed override.

Controlling design references: [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md) · [Cargo.lock.contract.md](../../../Cargo.lock.contract.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-5B84EE348C53D20AD4EE-R180-01.** P-SAFE qualification MUST distinguish verified metadata from verified executable component identity and from actual effective source/compilation policy.

**TEST-5B84EE348C53D20AD4EE-R180-01 (NotRun; verifies REQ-5B84EE348C53D20AD4EE-R180-01).** Present official metadata and expected compiler digest but no actual binary and no lint or unit traces. Record document evidence only; no compile, P-SAFE or target support claim.


## Revision 181 — Offline verifier qualification review checklist

For C/D, check which future compiler invocation units actually selected the exact trusted base and effective forbid-unsafe policy. A versioned release manifest is documentary metadata, not installed linker, observed compiler trace, trusted test runtime or artifact qualification. A selected forbidden dependency is a decisive source/graph mismatch, not a verdict about fixture bytes.

Controlling design references: [Cargo.toml.contract.md](../../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md) · [Cargo.lock.contract.md](../../../Cargo.lock.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-5B84EE348C53D20AD4EE-R181-01.** P-SAFE review MUST separately record documentary, actual selected toolchain and actual source/feature evidence for the exact scoped unit.

**TEST-5B84EE348C53D20AD4EE-R181-01 (NotRun; verifies REQ-5B84EE348C53D20AD4EE-R181-01).** QA-03: approved exact published metadata, but actual sysroot/linker identity unknown. Mark build qualification blocked, no feature claimed safe from a summary.
