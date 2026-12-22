---
document_id: "SDB-DOC-3DE578EA89C5BA52CDFB"
title: "Build qualification and Safe Rust job handoffs"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/BUILD-HANDOFFS"
contract_level: 1
design_path: "docs/ci-cd/BUILD-HANDOFFS.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["BLD-001","BLD-002","BLD-003","BLD-004","BLD-005","BLD-006","BLD-007","BLD-008","BLD-009","BLD-010","BLD-011","BLD-012","BLD-013","BLD-014","BLD-015","BLD-016","BLD-017","BLD-018","BLD-019","BLD-020","BLD-021","BLD-022"]
prior_document_sha256: "4c11693f0b83bf615f07f50c655100062907c12bbbb11801c8976071960173b2"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e83eb19bbc37162231520b1bf0d4a0ab0a87088f7b466321fb2be29bd7354fec"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Build qualification and Safe Rust job handoffs

**Revision 138 · design only · NotRun.** Logical responsibilities, not installed job identifiers. See the [job graph and separation rules](JOB-GRAPH.md) before assigning jobs or reusable workflows.

## HANDOFF-BLD-001

[Control BLD-001](BUILD.md#bld-001) · [Acceptance case](BUILD-CASES.md#case-bld-001). **NotRun.**

- **Logical owner:** `build-resolve`.
- **Authoritative input:** Approved profile registry/frozen change identity from ci-required, locked workspace manifests and recorded host/target availability
- **Decision and output:** Validate and freeze cell identity, record requested scope independently of resolution, pass immutable cell to build-qualify and later compile-check; do not claim executable result
- **Stop and custody:** Missing stable inputs or required mode blocks the cell before compiler/fixture allocation; release resolver-owned preparation only.

## HANDOFF-BLD-002

[Control BLD-002](BUILD.md#bld-002) · [Acceptance case](BUILD-CASES.md#case-bld-002). **NotRun.**

- **Logical owner:** `ci-required`.
- **Authoritative input:** Declared supported profile sets and exclusions from owning specification, enumerated cell keys from build-resolve
- **Decision and output:** Compare required versus staged/completed exact cells, record independently supported minimum and composed scopes, publish coverage ledger without promoting any future profile
- **Stop and custody:** A missing cell, unjustified skip or all-features stand-in blocks current required check; do not silently narrow matrix or retarget compile resources.

## HANDOFF-BLD-003

[Control BLD-003](BUILD.md#bld-003) · [Acceptance case](BUILD-CASES.md#case-bld-003). **NotRun.**

- **Logical owner:** `build-resolve`.
- **Authoritative input:** Frozen cell and verified locked source manifests, actual host/target compile-unit evidence returned by compile-check
- **Decision and output:** Emit planned scope-tagged resolve graph; after receipt compare package/feature/source/kind and actual host/target unit coverage, then return reconciliation to build-qualify and ci-required
- **Stop and custody:** Before actual evidence, graph remains prospective; unexpected unit invalidates corresponding result and prevents reuse, with annotated drift rather than automatic scope expansion.

## HANDOFF-BLD-004

[Control BLD-004](BUILD.md#bld-004) · [Acceptance case](BUILD-CASES.md#case-bld-004). **NotRun.**

- **Logical owner:** `build-resolve`.
- **Authoritative input:** Approved selected target kinds and locked manifests with normal, dev, build and macro roles
- **Decision and output:** Enumerate each selected package/target-kind host and target closure with its edge kinds. Hand typed inventory to build-qualify and exact selected jobs to compile-check only after required qualification
- **Stop and custody:** Unreviewed dev/helper scope stops matching cell; do not relabel library evidence as tests/fuzz or hold falsely clean aggregate.

## HANDOFF-BLD-005

[Control BLD-005](BUILD.md#bld-005) · [Acceptance case](BUILD-CASES.md#case-bld-005). **NotRun.**

- **Logical owner:** `build-resolve`.
- **Authoritative input:** Pinned toolchain/host/target context, effective Cargo target declarations and approved build-script descriptor inputs, then actual cfg evidence from compile-check
- **Decision and output:** Record planned conditional branch/edge coverage and reconcile actual inputs/cfg after controlled evidence; send discrepancies to build-qualify. Distinguish host and target roles without generic fallback
- **Stop and custody:** Unknown custom cfg or actual unsupported source invalidates proof; keep remaining cell records scoped, no silent branch change to pass.

## HANDOFF-BLD-006

[Control BLD-006](BUILD.md#bld-006) · [Acceptance case](BUILD-CASES.md#case-bld-006). **NotRun.**

- **Logical owner:** `build-resolve`.
- **Authoritative input:** Separate required default/minimal and admitted composed profile requests from ci-required, frozen dependency manifests
- **Decision and output:** Resolve each separately, attach feature-cause path and detect composition-induced activation. Deliver exact graph identities to build-qualify; preserve explicitly optional scopes without borrowing all-features evidence
- **Stop and custody:** Unexpected feature entering negative/minimal cell blocks that cell and dependent proofs; no mutable feature list or automatic exclusion to rescue pass.

## HANDOFF-BLD-007

[Control BLD-007](BUILD.md#bld-007) · [Acceptance case](BUILD-CASES.md#case-bld-007). **NotRun.**

- **Logical owner:** `build-resolve`.
- **Authoritative input:** Pinned Cargo.lock, approved source identities and immutable resolution context supplied for cell
- **Decision and output:** Check locked resolution and record pre/post digest plus resolved provenance including checksums/patch identities. Produce verified frozen lock basis for review and compilation
- **Stop and custody:** Lock mutation, wrong source/provenance or missing input stops preflight; do not update lock in qualification job or silently fetch alternate unpinned package.

## HANDOFF-BLD-008

[Control BLD-008](BUILD.md#bld-008) · [Acceptance case](BUILD-CASES.md#case-bld-008). **NotRun.**

- **Logical owner:** `build-qualify`.
- **Authoritative input:** Exact resolved source/role/features from build-resolve and approved source examination artifacts
- **Decision and output:** Independently review project dependency closure and provenance stage by stage; issue cell-scoped source/closure qualification or explicit withheld evidence to compile-check and aggregate
- **Stop and custody:** Opaque or changed branch without review stops compiler admission for affected scope. Successful compiler output cannot authorize missing source review; retain blockers, no best-effort bypass.

## HANDOFF-BLD-009

[Control BLD-009](BUILD.md#bld-009) · [Acceptance case](BUILD-CASES.md#case-bld-009). **NotRun.**

- **Logical owner:** `compile-check`.
- **Authoritative input:** Build-qualify-qualified source closure, pinned toolchain and authoritative root inventory from build-resolve
- **Decision and output:** Check effective workspace/root forbid unsafe_code for each inventoried actual target, run selected compiles inside admitted scope, and emit compiler/lint evidence with target and failure attribution. Return changes discovered to build-qualify
- **Stop and custody:** Missing root protection or effective downgrade blocks cell; don't omit roots, suppress lint or promote compilation as provenance proof. Compiler owner cleans only its temporary artifacts.

## HANDOFF-BLD-010

[Control BLD-010](BUILD.md#bld-010) · [Acceptance case](BUILD-CASES.md#case-bld-010). **NotRun.**

- **Logical owner:** `build-qualify`.
- **Authoritative input:** Resolved host proc-macro closure from build-resolve and actual consumed expansion evidence from bounded compile-check stage
- **Decision and output:** Qualify host macro code before allowed execution, then examine actual expansion and provenance before target-consumption authorization; retain host and expansion decisions separately
- **Stop and custody:** Unknown host unit or unreviewed/forbidden expansion stops downstream use and trusted status; compiler artifacts remain untrusted until scoped clearance, no safe-source-only pass.

## HANDOFF-BLD-011

[Control BLD-011](BUILD.md#bld-011) · [Acceptance case](BUILD-CASES.md#case-bld-011). **NotRun.**

- **Logical owner:** `build-qualify`.
- **Authoritative input:** Resolved build-script host closure and approved declared inputs, followed by actual emitted cfg/link/search/output evidence returned by compile-check
- **Decision and output:** Review script and host prerequisites first; admit bounded execution for evidence, reconcile outputs with expected profile, then qualify consumed outputs through their separate gate before target use
- **Stop and custody:** Unexpected side effects, missing output provenance or forbidden route blocks downstream consumption. Do not retroactively authorize build script output because an artifact exists.

## HANDOFF-BLD-012

[Control BLD-012](BUILD.md#bld-012) · [Acceptance case](BUILD-CASES.md#case-bld-012). **NotRun.**

- **Logical owner:** `build-qualify`.
- **Authoritative input:** Declared generator/consumed-input inventory from build-resolve plus exact generated bytes/digests and consumer identity from compile-check
- **Decision and output:** Require independently qualified producer, compare actual emitted/consumed inputs, review each generated Rust/link/non-Rust path in scope, and return explicit generation-to-consumer authorization. Keep repository companion mapping and transient code review distinct
- **Stop and custody:** Undeclared include, forbidden output or unresolved generator lineage blocks target evidence; isolate/dispose output through owning compile-check, not by hiding it from inventory.

## HANDOFF-BLD-013

[Control BLD-013](BUILD.md#bld-013) · [Acceptance case](BUILD-CASES.md#case-bld-013). **NotRun.**

- **Logical owner:** `build-qualify`.
- **Authoritative input:** Actual host and target linker inputs, directives, artifacts and tool identities from compile-check plus approved trusted boundary labels
- **Decision and output:** Compare object/archive linkage provenance and platform exclusions against allowed project closure; emit scoped allowed/blocked decision distinct from compiler success
- **Stop and custody:** Unknown or disallowed native/FFI input invalidates that artifact and dependent cells; do not infer acceptance from symbol list, safe wrapper or rename; retain artifact custody via producing job.

## HANDOFF-BLD-014

[Control BLD-014](BUILD.md#bld-014) · [Acceptance case](BUILD-CASES.md#case-bld-014). **NotRun.**

- **Logical owner:** `ci-required`.
- **Authoritative input:** Registered negative gate cases, scoped control results from build-qualify and compile-check and exact precondition/expected-rejection map
- **Decision and output:** Check each expected refusal actually exercises the intended stage and records appropriate diagnostics, not premature unrelated stop. Label deliberate rejections separately from production-scope cell verdicts
- **Stop and custody:** Any false pass, wrong gate or unrun negative blocks assurance claim; no dangerous fixture receives ordinary target/release authority.

## HANDOFF-BLD-015

[Control BLD-015](BUILD.md#bld-015) · [Acceptance case](BUILD-CASES.md#case-bld-015). **NotRun.**

- **Logical owner:** `build-qualify`.
- **Authoritative input:** Approved pinned platform contract, exact build-resolve identities and actual dependency/linkage evidence from compile-check
- **Decision and output:** Apply platform exclusions narrowly to named tools and safe standard interfaces; explicitly distinguish project/linked closure and independently admitted external service boundaries. Emit bounded proof statement
- **Stop and custody:** Unknown artifact or in-process bridge cannot inherit platform trust. Refuse affected proof, no statement of zero unsafe machine code or implicit external service approval.

## HANDOFF-BLD-016

[Control BLD-016](BUILD.md#bld-016) · [Acceptance case](BUILD-CASES.md#case-bld-016). **NotRun.**

- **Logical owner:** `build-reproduce`.
- **Authoritative input:** Frozen cell/lock/target plan from build-resolve and approved checksum-bound offline sources/toolchain from build-qualify
- **Decision and output:** Verify all required inputs prepared offline, coordinate evidence builds through admitted compile-check cell, and compare recorded no-network input closure and consumption across repeats
- **Stop and custody:** Missing approved source/helper, connection attempt or online fallback blocks offline reproducibility. Do not repair by live downloads; compiled artifacts stay owned by producing cell.

## HANDOFF-BLD-017

[Control BLD-017](BUILD.md#bld-017) · [Acceptance case](BUILD-CASES.md#case-bld-017). **NotRun.**

- **Logical owner:** `build-resolve`.
- **Authoritative input:** Supplied pinned compiler/Cargo/target component records and configured tool identities, reconciled with compile-check observed tools
- **Decision and output:** Freeze exact host/target and applicable linker/platform identities in cell; retain checked output provenance and compare actual identity before evidence use
- **Stop and custody:** Tool drift or unmatched digest invalidates prior cell basis and prevents job qualification, not automatically selecting alternate host/toolchain with same display version.

## HANDOFF-BLD-018

[Control BLD-018](BUILD.md#bld-018) · [Acceptance case](BUILD-CASES.md#case-bld-018). **NotRun.**

- **Logical owner:** `build-reproduce`.
- **Authoritative input:** Two independently admitted compile-check results for the same frozen inputs, with build-qualify source/link/generated dispositions
- **Decision and output:** Compare raw scoped build evidence and permitted independently declared normalization of non-semantic metadata; retain reproducibility verdict and differences distinct from compile/Safe Rust status
- **Stop and custody:** Unexplained input/output mismatch, polluted comparison or changing exclusions after observation blocks reproducibility. Retain artifacts under producer custody, do not force extra approval by editing evidence.

## HANDOFF-BLD-019

[Control BLD-019](BUILD.md#bld-019) · [Acceptance case](BUILD-CASES.md#case-bld-019). **NotRun.**

- **Logical owner:** `build-qualify`.
- **Authoritative input:** Explicit G1-V isolated volatile minimal graph from build-resolve, actual compiled/generated/link closure from compile-check and governing first-profile specification
- **Decision and output:** Verify no separately gated durable/network/SQL/SDL/protected provider enters default first-cut closure; report build admissibility independently from behavioral fixtures to ci-required
- **Stop and custody:** Unintended optional edge blocks exact cell, not a downgraded release; LV1-LV8/runtime qualification remains separate and cannot be inferred from safe compile.

## HANDOFF-BLD-020

[Control BLD-020](BUILD.md#bld-020) · [Acceptance case](BUILD-CASES.md#case-bld-020). **NotRun.**

- **Logical owner:** `ci-required`.
- **Authoritative input:** Separate qualified-profile matrix from build-resolve, scoped closure/build/reproducibility evidence from respective owners and explicit runtime prerequisite register
- **Decision and output:** Require exact independent evidence per later profile and keep disabled dispositions, not automatic upgrade from G1-V. Publish required-check coverage labels separately from capability approval
- **Stop and custody:** Missing later evidence blocks only corresponding claimed scope and dependent cells; do not substitute weaker backend/feature set or promote default profile proof.

## HANDOFF-BLD-021

[Control BLD-021](BUILD.md#bld-021) · [Acceptance case](BUILD-CASES.md#case-bld-021). **NotRun.**

- **Logical owner:** `ci-required`.
- **Authoritative input:** Role-tagged evidence packets from build-resolve, build-qualify, compile-check and build-reproduce with explicit current cell identity
- **Decision and output:** Check every claim against proper evidence producer and type, distinguish design-only resolution, compile, independent closure, reproducibility and runtime statuses, and retain blocker list
- **Stop and custody:** Missing artifact, status mismatch or scope drift yields blocked/not run rather than passed; no compile or runtime claim from Markdown, ZIP or independent arithmetic fixture.

## HANDOFF-BLD-022

[Control BLD-022](BUILD.md#bld-022) · [Acceptance case](BUILD-CASES.md#case-bld-022). **NotRun.**

- **Logical owner:** `build-resolve`.
- **Authoritative input:** Previous/current graphs, target/feature units and actual input diffs from compile-check plus review disposition changes from build-qualify
- **Decision and output:** Compute affected cells and dependency reasons, invalidate targeted proof and send required requalification scope to ci-required. Carry evidence only when unchanged effective basis independently established
- **Stop and custody:** Unknown cross-cell influence blocks keeping associated proof; no broad promotion or implicit permanent approval. Release only owned comparison scratch.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: literal candidate | Review context |
| Scope | L10: literal candidate | Review context |
| Ownership | L9: literal candidate | Review context |
| Does not own | L75: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L164: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Architecture | L56: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L55: literal candidate | Review context |
| Data model | L11: literal candidate | Review context |
| Interfaces | L1: Build qualification and Safe Rust job handoffs | Review section |
| Behaviour | L11: literal candidate | Review context |
| Algorithms | L20: literal candidate | Review context |
| State management | L20: literal candidate | Review context |
| Integration | L1: Build qualification and Safe Rust job handoffs | Review section |
| Concurrency | L64: literal candidate | Review context |
| Scalability | L91: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L12: literal candidate | Review context |
| Security | L1: Build qualification and Safe Rust job handoffs | Review section |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L48: literal candidate | Review context |
| Reliability | L83: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | L173: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L10: literal candidate | Review context |
| Extensibility | L56: literal candidate | Review context |
| Configuration | L10: literal candidate | Review context |
| Observability | L28: literal candidate | Review context |
| Interoperability | L137: literal candidate | Review context |
| Compliance | L137: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Implementation plan | L1: Build qualification and Safe Rust job handoffs | Review section |
| Acceptance criteria | L7: literal candidate | Review context |
| Traceability | L28: literal candidate | Review context |
| Design decisions | L11: literal candidate | Review context |
| Risks | L83: literal candidate | Review context |
| Open issues | L7: literal candidate | Review context |
| References | L7: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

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
