---
document_id: "SDB-DOC-71AC8B8E4FE7D0F2B2DB"
title: "Build qualification and Safe Rust evidence invalidation"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/BUILD-REQUALIFY"
contract_level: 1
design_path: "docs/ci-cd/BUILD-REQUALIFY.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["BLD-001","BLD-002","BLD-003","BLD-004","BLD-005","BLD-006","BLD-007","BLD-008","BLD-009","BLD-010","BLD-011","BLD-012","BLD-013","BLD-014","BLD-015","BLD-016","BLD-017","BLD-018","BLD-019","BLD-020","BLD-021","BLD-022"]
prior_document_sha256: "ed17923c3e3313576131dce791a8c004b30f84cc02dcc14b61892096a9e90fce"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f3404cf59be14e991e1b5af9e36c58e2764b224c5651d1e6f5205e67a3480b09"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Build qualification and Safe Rust evidence invalidation

**Revision 139 · design only · NotRun.** These reopening requirements augment the existing controls, cases and logical job boundaries. See the [evidence invalidation policy](INVALIDATION.md) before applying a narrower requalification.

## REQUALIFY-BLD-001

[Control BLD-001](BUILD.md#bld-001) · [Acceptance case](BUILD-CASES.md#case-bld-001) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-001). **NotRun.**

- **Change or observation loss:** Source revision or dirty-source identity changes after freezing profile tuple, with lock and toolchain text unchanged
- **Stale proof and retained evidence:** Previous tuple and all proof claims attached to it fail current identity. Old full report can remain a comparison reference, never current qualification based on unchanged lock
- **Minimum reopening evidence:** Freeze new source/profile/toolchain/feature/target/target-kind tuple and collect actual resolution, qualification and build evidence for its scope; block any use of old per-cell result as a pass at new revision.

## REQUALIFY-BLD-002

[Control BLD-002](BUILD.md#bld-002) · [Acceptance case](BUILD-CASES.md#case-bld-002) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-002). **NotRun.**

- **Change or observation loss:** Approved support register adds an optional integration cell or reclassifies a formerly unsupported composition
- **Stale proof and retained evidence:** Prior required-cell coverage and consolidated status do not include the newly required cell. Prior results are historical for their recorded set and cannot stand in for expanded matrix
- **Minimum reopening evidence:** Enumerate new exact required cells, collect independent resolution/closure and executed outcomes for each, and rerun aggregate. Missing new cell blocks claimed broader matrix even if all-features once built.

## REQUALIFY-BLD-003

[Control BLD-003](BUILD.md#bld-003) · [Acceptance case](BUILD-CASES.md#case-bld-003) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-003). **NotRun.**

- **Change or observation loss:** Actual host compile unit appears without corresponding resolved evidence, or its source role/checksum differs
- **Stale proof and retained evidence:** Resolved-to-actual reconciliation and closure authorization tied to the expected graph are stale. Manifest tree remains diagnostic only
- **Minimum reopening evidence:** Re-resolve authoritative cell, capture actual host and target compiled units with role/kind/features/source, then reconcile the added unit's review and compiled evidence. Block original qualification and every claim using unexplained executed unit.

## REQUALIFY-BLD-004

[Control BLD-004](BUILD.md#bld-004) · [Acceptance case](BUILD-CASES.md#case-bld-004) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-004). **NotRun.**

- **Change or observation loss:** New dev dependency or build helper enters an example/fuzz/test target while library’s run appears unchanged
- **Stale proof and retained evidence:** Affected dev/build and required-target coverage becomes stale; library-only evidence is historical comparison, not a test or example pass
- **Minimum reopening evidence:** Enumerate changed target kinds and both host/target closures, inspect helper source/edge and obtain actual selected checks under frozen current tuple. Block aggregate until newly required cells qualify.

## REQUALIFY-BLD-005

[Control BLD-005](BUILD.md#bld-005) · [Acceptance case](BUILD-CASES.md#case-bld-005) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-005). **NotRun.**

- **Change or observation loss:** Change target triple, toolchain cfg, build-script cfg output or custom target specification
- **Stale proof and retained evidence:** Prior selected branch and linked-input coverage no longer prove exact build context. Results for old triple or unselected cfg path remain reference only
- **Minimum reopening evidence:** Resolve new host/target predicates, observe emitted cfgs and actual selected files/links, then review and compile exact branch coverage under scoped gate. Do not silently retain old target/profile labels.

## REQUALIFY-BLD-006

[Control BLD-006](BUILD.md#bld-006) · [Acceptance case](BUILD-CASES.md#case-bld-006) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-006). **NotRun.**

- **Change or observation loss:** Feature unification changes through a newly selected workspace member or enabled default feature
- **Stale proof and retained evidence:** Previous independently verified default/optional separation is stale where effective closure changes. Broad all-features build is not evidence of minimal selection
- **Minimum reopening evidence:** Resolve and observe default and optional supported composed cells anew, attach feature cause paths and check optional components absent from default. Block accidental optional enablement or carrying old minimal pass into unified graph.

## REQUALIFY-BLD-007

[Control BLD-007](BUILD.md#bld-007) · [Acceptance case](BUILD-CASES.md#case-bld-007) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-007). **NotRun.**

- **Change or observation loss:** Locked package displays same name/version but checksum/source replacement or resolved lock digest changes
- **Stale proof and retained evidence:** Prior exact lock/provenance key cannot identify current inputs; prior review can be consulted for comparison only
- **Minimum reopening evidence:** Verify current frozen lock and allowed source provenance/checksums, account for changed closure, then qualify and build actual selected units without lock mutation. Block current claim until no silent patch/fetch substitution remains.

## REQUALIFY-BLD-008

[Control BLD-008](BUILD.md#bld-008) · [Acceptance case](BUILD-CASES.md#case-bld-008) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-008). **NotRun.**

- **Change or observation loss:** One consumed dependency becomes opaque, its actual source is lost, or enabled feature branch now needs new review
- **Stale proof and retained evidence:** Source/closure review for dependent host/target cells withheld even when compiler produced output before loss. That output and prior review are reference evidence only
- **Minimum reopening evidence:** Recover current exact scoped inspectable source and review all applicable reached branches/dependencies, then collect current authorized compile evidence. Unverifiable consumed source always blocks affected closure.

## REQUALIFY-BLD-009

[Control BLD-009](BUILD.md#bld-009) · [Acceptance case](BUILD-CASES.md#case-bld-009) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-009). **NotRun.**

- **Change or observation loss:** Add new target root or change workspace lint inheritance so selected target no longer receives required forbid
- **Stale proof and retained evidence:** Effective root-lint coverage and compiled target proof stale for changed root/context. Passing library control remains historical, not proof of new root
- **Minimum reopening evidence:** Enumerate current roots, verify effective per-root P-SAFE floor and actual pinned compiler behavior for each affected target. Block missing/weak declaration and any evidence using temporary lint downgrade.

## REQUALIFY-BLD-010

[Control BLD-010](BUILD.md#bld-010) · [Acceptance case](BUILD-CASES.md#case-bld-010) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-010). **NotRun.**

- **Change or observation loss:** Host proc macro inputs/code or pinned compiler changes consumed expansion, or expansion artifact is missing
- **Stale proof and retained evidence:** Host source and consumed expansion qualification need recheck; old safe authored target source is not evidence of changed generated semantics
- **Minimum reopening evidence:** Qualify current host closure before bounded execution and independently review actual consumed expansion before target evidence. Unavailable or forbidden expansion blocks use, regardless of successful compile artifact.

## REQUALIFY-BLD-011

[Control BLD-011](BUILD.md#bld-011) · [Acceptance case](BUILD-CASES.md#case-bld-011) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-011). **NotRun.**

- **Change or observation loss:** Change build-script body, host dependency, declared input or emitted cfg/link/output
- **Stale proof and retained evidence:** Previous host authorization and expected-output/consumption reconciliation stale for affected cell. Earlier tool output can help explain changes but not approve them
- **Minimum reopening evidence:** Review current script/host closure then run only admitted evidence stage, capture actual directives/outputs and separately qualify their target consumption. Unknown link/side effect blocks downstream proof.

## REQUALIFY-BLD-012

[Control BLD-012](BUILD.md#bld-012) · [Acceptance case](BUILD-CASES.md#case-bld-012) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-012). **NotRun.**

- **Change or observation loss:** Introduce include-generated Rust, regenerate consumed source bytes or lose producer identity
- **Stale proof and retained evidence:** Generated-input manifest and related P-SAFE/companion obligations no longer proven. Old embedded source/hash is comparison only for changed generated path
- **Minimum reopening evidence:** Inventory actual current consumed output and source/host producer, verify applicable companion rule and review exact generated Rust/link material before target use. Missing generated evidence blocks, not excused by transient storage.

## REQUALIFY-BLD-013

[Control BLD-013](BUILD.md#bld-013) · [Acceptance case](BUILD-CASES.md#case-bld-013) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-013). **NotRun.**

- **Change or observation loss:** Link trace adds native object, search path, archive, implicit system library or unqualified FFI wrapper output
- **Stale proof and retained evidence:** Current linker provenance/qualified trust boundary no longer verified; earlier native-free report does not prove new artifact or route
- **Minimum reopening evidence:** Observe actual current host/target linkage/directives and classify each added/changed input under narrow approved platform boundary. Block unexplained or disallowed in-process object even if lint passes or symbols look unchanged.

## REQUALIFY-BLD-014

[Control BLD-014](BUILD.md#bld-014) · [Acceptance case](BUILD-CASES.md#case-bld-014) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-014). **NotRun.**

- **Change or observation loss:** Negative-control input or gate ordering changes such that the expected refusal stage might not execute
- **Stale proof and retained evidence:** Old expected-fail transcript no longer proves the intended check under current route. An earlier unrelated stop is only diagnostic link
- **Minimum reopening evidence:** Re-run bounded current positive and synthetic refusals and record that each actually reaches intended gate and fails for exact reason. Block assurance if wrong stage, unexpected pass or not-run; no live execution of forbidden fixtures beyond qualification design.

## REQUALIFY-BLD-015

[Control BLD-015](BUILD.md#bld-015) · [Acceptance case](BUILD-CASES.md#case-bld-015) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-015). **NotRun.**

- **Change or observation loss:** Pinned compiler/std/OS trust baseline or claimed scope of external service changes, or wrapper is moved in-process
- **Stale proof and retained evidence:** Prior exclusion decision does not cover new boundary; past safe public API usage is not authority to exempt current linked project code
- **Minimum reopening evidence:** Re-establish exact current approved platform/external boundary and compare actual linkage/transport. Require in-process project closure review or explicitly qualified out-of-process scope. Unknown/forbidden helper cannot inherit platform exclusion.

## REQUALIFY-BLD-016

[Control BLD-016](BUILD.md#bld-016) · [Acceptance case](BUILD-CASES.md#case-bld-016) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-016). **NotRun.**

- **Change or observation loss:** Remove vendor input, change checksum-authorized prepared package set or observe attempted network access during offline cell
- **Stale proof and retained evidence:** Offline reproducibility proof is invalid; earlier populated environment and a succeeding online command are historical comparison only
- **Minimum reopening evidence:** Reprovision precise independently reviewed target/toolchain and locked source closure, observe current resolution/build without network inputs, and record no fallback. Missing helper or attempted live acquisition blocks offline claim.

## REQUALIFY-BLD-017

[Control BLD-017](BUILD.md#bld-017) · [Acceptance case](BUILD-CASES.md#case-bld-017) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-017). **NotRun.**

- **Change or observation loss:** Compiler/Cargo/linker/component/target-library digest changes under same display version, or exact tool identity is lost
- **Stale proof and retained evidence:** Old toolchain basis, dependent expansion/link proofs and reproducibility comparisons stale for affected cells. Version strings remain diagnostic, not identity equivalence
- **Minimum reopening evidence:** Capture exact approved tool/component/provider digests and actual invocation evidence under current cell, then requalify gates impacted by new toolchain. Cannot reuse proof merely because command or version text matches.

## REQUALIFY-BLD-018

[Control BLD-018](BUILD.md#bld-018) · [Acceptance case](BUILD-CASES.md#case-bld-018) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-018). **NotRun.**

- **Change or observation loss:** Repeated build artifacts diverge beyond fixed permitted nonsemantic metadata normalization, or normalization policy changes
- **Stale proof and retained evidence:** Previous reproducibility result not applicable to changed basis, and one successful compile may be kept only as scoped compilation observation
- **Minimum reopening evidence:** Independently execute admitted repeated current cells, compare actual resolution/generated/link outputs and artifact semantics under predeclared normalization, explain differences. Unknown variance or after-the-fact exclusion blocks reproducible claim.

## REQUALIFY-BLD-019

[Control BLD-019](BUILD.md#bld-019) · [Acceptance case](BUILD-CASES.md#case-bld-019) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-019). **NotRun.**

- **Change or observation loss:** Default G1-V resolve now pulls optional frontend, protected provider, WAL or network edge; or previously observed exact build evidence is lost
- **Stale proof and retained evidence:** Minimal typed-volatile build cut and absent-feature evidence are stale. Later profile or broad workspace proof cannot qualify first cut
- **Minimum reopening evidence:** Re-resolve explicit minimal G1-V with all separately gated components demonstrably absent, inspect current closure and run scoped current negative admission/required compile checks. Runtime LV1–LV8 remains separately required; do not enable affected scope by choosing weaker semantics.

## REQUALIFY-BLD-020

[Control BLD-020](BUILD.md#bld-020) · [Acceptance case](BUILD-CASES.md#case-bld-020) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-020). **NotRun.**

- **Change or observation loss:** Change a later profile provider or frontend, add target/feature combination or remove its independent evidence
- **Stale proof and retained evidence:** Only exact impacted later-profile claims stale; unchanged G1-V serves profile-separated reference, not proof of D1C/SQL0/SDL/protected operation
- **Minimum reopening evidence:** Requalify each applicable explicit profile, exact selected provider/host-target closure and actual contract-specific behavior. Keep optional scope disabled until independently proven; no inheritance from typed volatile build or default downgrade.

## REQUALIFY-BLD-021

[Control BLD-021](BUILD.md#bld-021) · [Acceptance case](BUILD-CASES.md#case-bld-021) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-021). **NotRun.**

- **Change or observation loss:** Report artifact missing, producer identity mismatched or prior design proof relabeled as compiler/runtime result
- **Stale proof and retained evidence:** Exact claim cannot be used as current proof. A worksheet/ZIP check may remain documentary reference and compile result remains compile-only
- **Minimum reopening evidence:** Acquire responsible job's current scoped record and source/input identity, check evidence types independently and state NotRun/blocked until satisfied. A partial packet cannot fill missing closure, compile, reproducible or runtime status.

## REQUALIFY-BLD-022

[Control BLD-022](BUILD.md#bld-022) · [Acceptance case](BUILD-CASES.md#case-bld-022) · [Job handoff](BUILD-HANDOFFS.md#handoff-bld-022). **NotRun.**

- **Change or observation loss:** Changed macro/dependency/source, lost input inventory or unknown edge impact across shared profiles
- **Stale proof and retained evidence:** Affected-cell evidence is withheld; old evidence and apparently unaffected cell are historical/comparison unless exact relevant input equivalence and current-scope evidence established
- **Minimum reopening evidence:** Recompute affected graph/host-target compositions and observed generated/link inputs; rerun required current proof for changed or uncertain cells and bind unchanged assessment to current observations. No cross-SHA copying of pass rows or unproved independence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: literal candidate | Review context |
| Scope | L9: literal candidate | Review context |
| Ownership | L122: literal candidate | Review context |
| Does not own | L10: literal candidate | Review context |
| Requirements | L18: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L10: literal candidate | Review context |
| Architecture | L17: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L33: literal candidate | Review context |
| Data model | L115: literal candidate | Review context |
| Interfaces | L41: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L123: literal candidate | Review context |
| State management | L91: literal candidate | Review context |
| Integration | L7: literal candidate | Review context |
| Concurrency | L9: literal candidate | Review context |
| Scalability | L83: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L113: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L1: Build qualification and Safe Rust evidence invalidation | Review section |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L17: literal candidate | Review context |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | L67: literal candidate | Review context |
| Persistence | L99: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Extensibility | L17: literal candidate | Review context |
| Configuration | L9: literal candidate | Review context |
| Observability | L1: Build qualification and Safe Rust evidence invalidation | Review section |
| Interoperability | L121: literal candidate | Review context |
| Compliance | L145: literal candidate | Review context |
| Testing | L1: Build qualification and Safe Rust evidence invalidation | Review section |
| Implementation plan | L7: literal candidate | Review context |
| Acceptance criteria | L1: Build qualification and Safe Rust evidence invalidation | Review section |
| Traceability | L9: literal candidate | Review context |
| Design decisions | L27: literal candidate | Review context |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | L7: literal candidate | Review context |
| References | L7: literal candidate | Review context |
| Revision history | L9: literal candidate | Review context |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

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
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
