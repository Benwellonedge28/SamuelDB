---
document_id: "SDB-DOC-6B385377128A679A2646"
title: "Build closure and Safe Rust qualification"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 191
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/BUILD"
contract_level: 1
design_path: "docs/ci-cd/BUILD.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6B385377128A679A2646-03BA9D56A4","REQ-6B385377128A679A2646-5982C24B4B","REQ-6B385377128A679A2646-82DE5093AB","REQ-6B385377128A679A2646-694E7A517B","REQ-6B385377128A679A2646-3FB943DEE4","REQ-6B385377128A679A2646-BF90AF0C16","REQ-6B385377128A679A2646-2B071B79CF","REQ-6B385377128A679A2646-1272DA06DB","REQ-6B385377128A679A2646-836040A5E9","REQ-6B385377128A679A2646-BC28600376","REQ-6B385377128A679A2646-FFF3BC72F3","REQ-6B385377128A679A2646-473A7C2278","REQ-6B385377128A679A2646-EDC5BCA5C5","REQ-6B385377128A679A2646-C027DF595B","REQ-6B385377128A679A2646-CA726828E4","REQ-6B385377128A679A2646-341688CAFC","REQ-6B385377128A679A2646-52C7FC7457","REQ-6B385377128A679A2646-07D73843B3","REQ-6B385377128A679A2646-34742ABD25","REQ-6B385377128A679A2646-98E318B5A8","REQ-6B385377128A679A2646-7BF22D0F46","REQ-6B385377128A679A2646-B0F96E41CB","REQ-6B385377128A679A2646-R156-01","REQ-6B385377128A679A2646-R157-01","REQ-6B385377128A679A2646-R180-01","REQ-6B385377128A679A2646-R181-01","REQ-6B385377128A679A2646-R184-01","REQ-6B385377128A679A2646-R185-01","REQ-6B385377128A679A2646-R191-01"]
test_ids: ["TEST-6B385377128A679A2646-R156-01","TEST-6B385377128A679A2646-R157-01","TEST-6B385377128A679A2646-R180-01","TEST-6B385377128A679A2646-R181-01","TEST-6B385377128A679A2646-R184-01","TEST-6B385377128A679A2646-R185-01","TEST-6B385377128A679A2646-R191-01"]
referenced_requirement_ids: ["BLD-001","BLD-002","BLD-003","BLD-004","BLD-005","BLD-006","BLD-007","BLD-008","BLD-009","BLD-010","BLD-011","BLD-012","BLD-013","BLD-014","BLD-015","BLD-016","BLD-017","BLD-018","BLD-019","BLD-020","BLD-021","BLD-022"]
prior_document_sha256: "48ff58e144df4e6f48570b212abb428923fb2e3085dc88c4bd407d1fd9f571da"
source_revision: "Rev145"
coverage_status: "Q0-ORDER1 proposal; baseline unchanged"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "92bc767b2cbf4e18b54c0a14bd844eea150930625ee0cc7cdf62f11a66a4015c"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-6B385377128A679A2646-R156-01","test":"TEST-6B385377128A679A2646-R156-01","status":"NotRun"},{"requirement":"REQ-6B385377128A679A2646-R157-01","test":"TEST-6B385377128A679A2646-R157-01","status":"NotRun"},{"requirement":"REQ-6B385377128A679A2646-R180-01","test":"TEST-6B385377128A679A2646-R180-01","status":"NotRun"},{"requirement":"REQ-6B385377128A679A2646-R181-01","test":"TEST-6B385377128A679A2646-R181-01","status":"NotRun"},{"requirement":"REQ-6B385377128A679A2646-R184-01","test":"TEST-6B385377128A679A2646-R184-01","status":"NotRun"},{"requirement":"REQ-6B385377128A679A2646-R185-01","test":"TEST-6B385377128A679A2646-R185-01","status":"NotRun"},{"requirement":"REQ-6B385377128A679A2646-R191-01","test":"TEST-6B385377128A679A2646-R191-01","status":"NotRun"}]
---

# Build closure and Safe Rust qualification

**Revision 136 · design only · NotRun.** Scope: check.yml, clippy.yml, test.yml and security.yml. These are contract requirements for future workflow implementation, not executable job definitions. See [workflow topology](PIPELINE.md) for events, required check ownership, and enablement order.

## BLD-001

**Profile tuple.**

- **Input:** A request to verify a declared implementation profile
- **Required behavior:** MUST freeze the exact scope tuple containing source revision and dirty-source disposition, lock digest, declared profile ID, workspace packages, requested features and default-feature choice, compiler/toolchain digest, host and target triples, build mode and selected target kinds before resolution
- **Evidence or refusal:** An unpinned tuple or missing implementation produces blocked evidence; a design-only path inventory is not a build result.

## BLD-002

**Required matrix.**

- **Input:** Frozen set of supported profile/feature/target combinations
- **Required behavior:** MUST derive explicit build cells from published support, including minimum features, each independently qualified optional profile and supported integrations; list each intentionally unsupported combination and reason separately
- **Evidence or refusal:** A required cell absent, skipped or covered only by all-features is not success for that cell or the profile.

## BLD-003

**Resolved unit graph.**

- **Input:** Frozen cell and locked manifests
- **Required behavior:** MUST record resolved packages with source/checksum, dependency kind and enabled feature sets per host-build versus target-build role, and reconcile resolution with actual compiled units and requested targets
- **Evidence or refusal:** A package-list or manifest-only view cannot qualify linkage or feature closure; mismatch between observed and resolved basis blocks the cell.

## BLD-004

**Normal dev build split.**

- **Input:** Production, tests, examples, bench, fuzz or tool target admission
- **Required behavior:** MUST inventory and review actual dev, normal and build edges for every selected target kind and track whether host build units or target artifacts consumed them
- **Evidence or refusal:** Passing ordinary library compilation does not qualify test/dev-only or independently selected fuzz workspaces; missing required target evidence remains blocked.

## BLD-005

**Target cfg resolution.**

- **Input:** Each selected target triple and host build context
- **Required behavior:** MUST record relevant target predicates and cfg-resolved module/link inputs, including architecture and OS alternatives, custom build-script cfg and target feature dependence
- **Evidence or refusal:** A selected target marking otherwise unreviewed native or source path is blocked; a proved nonselected path is an explicit exclusion, not coverage for another cell.

## BLD-006

**Feature unification.**

- **Input:** Multiple workspace packages select shared dependencies
- **Required behavior:** MUST compare each intended single-profile resolve and legitimately supported composed resolve, retaining why enabled features entered the graph and whether they alter closure
- **Evidence or refusal:** An optional dependency silently pulled into default G1-V blocks default qualification; do not certify a minimal build using only unified all-features evidence.

## BLD-007

**Fresh lock validation.**

- **Input:** Any changed manifest, source patch, vendored package, platform or toolchain basis
- **Required behavior:** MUST verify the exact frozen lock resolution without permitted mutation during evidence run, and distinguish same package display identity from different source/checksum
- **Evidence or refusal:** Lock rewrite or missing package checksum invalidates prior evidence even if crate name/version remain unchanged; new closure requires review.

## BLD-008

**Source attestation.**

- **Input:** Every normal, dev, host/build or macro unit actually consumed
- **Required behavior:** MUST inspect the resolved source and exact features/target branches relevant to the cell, preserving publisher/source identity and review disposition. A wrapper with safe API still needs closure proof, including its helper crates
- **Evidence or refusal:** Unreviewed provenance, uninspectable resolved source, opaque precompiled component or unverifiable source patch blocks P-SAFE.

## BLD-009

**Crate root lint.**

- **Input:** Each actual SamuelDB crate root, including build.rs, examples, integration and fuzz targets
- **Required behavior:** MUST establish effective crate-root forbid unsafe_code and checked workspace lint inheritance, then compile viewed targets under pinned toolchain. Verify this is true per root, not assumed from a workspace stanza
- **Evidence or refusal:** A missing root or weakened lint blocks the cell; successful grep or a lint applied to one library root is insufficient.

## BLD-010

**Macro host closure.**

- **Input:** Proc-macro or host-side syntax expansion is used
- **Required behavior:** MUST review host-compiled macro/dependency closure and actual expansion used by target build, with declared expansion identity/toolchain and source/output provenance
- **Evidence or refusal:** An unchecked host artifact or forbidden token/attribute produced by expansion blocks even when authored target source is safe.

## BLD-011

**Build script obligations.**

- **Input:** A build script executes or its output directives affect selected cell
- **Required behavior:** MUST review exact build-script code and host closure, declared inputs and actual emitted cfg, link/search directives and generated outputs. Retain decision about which outputs feed target and host units
- **Evidence or refusal:** Unknown build-time side effects or hidden linkage are blockers; an approved Rust build script cannot exempt its generated or linked changes.

## BLD-012

**Generated input inventory.**

- **Input:** include, OUT_DIR, macro generation or checked-in generated source feeds rustc
- **Required behavior:** MUST enumerate actual consumed generated Rust, link and non-Rust inputs with content digests, producer identity and profile context. Subject consumed Rust to the same Safe Rust proof; track checked-in/planned Rust source companions under P-SAFE
- **Evidence or refusal:** A missing generated source audit or undeclared include blocks; compiler-temp generated inputs are not automatically planned repository files and receive no review exemption.

## BLD-013

**Linkage inspection.**

- **Input:** Each relevant host and target artifact
- **Required behavior:** MUST review actual linkage material and directives, archive/object/native routing and resolved build declarations against trusted platform boundary. Check that in-process FFI, native shim/objects, unsafe/dynamic bridge or equivalent prohibited route has not entered through an otherwise safe wrapper
- **Evidence or refusal:** Unknown symbols or inputs remain unqualified until explained by admitted platform/approved boundary. A symbol scan or lack of matching filenames alone cannot prove compliance.

## BLD-014

**Unsafe negative controls.**

- **Input:** Reproducible proof harness for Safe Rust gate
- **Required behavior:** MUST demonstrate refusal for a synthetic prohibited authored construct, macro-expanded/generated unsafe or forbidden attribute, and unaudited transitive/native edge using review evidence separate from ordinary source scans
- **Evidence or refusal:** A negative case accidentally passes or never traverses real gate blocks assurance; count expected failure separately rather than labeling fixture compilation as profile failure.

## BLD-015

**Trusted platform exclusions.**

- **Input:** Pinned compiler/std/OS/hardware used through safe documented interfaces
- **Required behavior:** MUST explicitly delimit trusted platform internals versus project/dependency code and independently scoped out-of-process adapters. Record exact approved exclusion and consumer boundary, not exception by linking convenience
- **Evidence or refusal:** An in-process bridge or arbitrary precompiled wrapper cannot be classified as platform; report profile-specific Safe Rust policy proof, never zero unsafe machine code.

## BLD-016

**Offline input plan.**

- **Input:** Qualification of deterministic builds or an offline supported environment
- **Required behavior:** MUST provision reviewed pinned toolchain/targets and complete checksum-bound locked sources ahead of execution, then resolve/build without acquiring network inputs. Account for source replacement/vendor manifests and all target/macro/build helper dependencies
- **Evidence or refusal:** Missing cached/vendor source or dependency contacting network cancels that build cell; do not fetch unpinned input or permit online fallback to claim offline reproducibility.

## BLD-017

**Toolchain identity.**

- **Input:** Build cell and repeat run
- **Required behavior:** MUST record compiler, Cargo, components, target libraries and applicable configured linker/platform identities under exact selected toolchain, with version/tool checksums and provenance
- **Evidence or refusal:** Toolchain or external build input change invalidates comparison until reviewed—version string equality or same environment label is not sufficient.

## BLD-018

**Reproducible comparison.**

- **Input:** Independently repeated builds of the same frozen input/cell
- **Required behavior:** MUST define expected reproducibility observables and normalize only declared non-semantic execution metadata. Compare resolved graph, compiler-config/link evidence and relevant artifact outputs with reasoned differences documented before claims
- **Evidence or refusal:** Unexplained differing generated input, links or output blocks reproducible claim; checks of documentation ZIP or earlier artifacts cannot stand in for Rust build comparisons.

## BLD-019

**G1v cut check.**

- **Input:** First explicitly requested volatile G1-V build cell
- **Required behavior:** MUST verify minimal injected memory/profile dependency closure for scoped typed operations, no SQL/SDL parser, network listener, durable provider, WAL/retry or protected capability silently routed by default. Build findings only qualify dependency/core prerequisites of that exact cell
- **Evidence or refusal:** Incompatible dependency or silent fallback fails G1-V build gate; actual LV1–LV8 acceptance, exact kernels and lifecycle evidence are a separate runtime burden.

## BLD-020

**Later profile separation.**

- **Input:** D1C/G2, SQL0, SDL variants, protected providers, federation/distribution or optional algorithms
- **Required behavior:** MUST maintain independent enabled package/feature/host-target closure and declared runtime prerequisites per later profile, testing absence from default and expected refusal where unavailable
- **Evidence or refusal:** Passing G1-V cannot advance D1C durability, protected provider, frontend or remote safety claims. An optional cell blocked remains disabled; no weaker provider or purity downgrade qualifies it.

## BLD-021

**Evidence envelope.**

- **Input:** Any future compile/qualification report
- **Required behavior:** MUST distinguish not-built design, resolution/compile result, Safe Rust closure review, reproducibility result and separately measured behavior; bind each claim to exact profile/target/input tuple with exclusion rationale and retained artifacts
- **Evidence or refusal:** No tracked sources or unstarted build yields NotRun/blocked, never passing profile from Markdown coverage, structural ZIP checks or numeric reference-only examples.

## BLD-022

**Review invalidations.**

- **Input:** Any changed source digest, target selection, expansion/link finding or source/dependency eligibility
- **Required behavior:** MUST trace affected cells through host/target roles, invalidate only relevant evidence and explicitly handle shared dependencies/feature composition before carrying forward unchanged cells
- **Evidence or refusal:** Prior compilation result with altered resolved graph or generated inputs is not current. Unknown impact blocks reusing the associated proof until independently reconciled.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L10: literal candidate | Review context |
| Scope | L7: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L27: literal candidate | Review context |
| Requirements | L10: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L98: literal candidate | Review context |
| Invariants | L115: literal candidate | Review context |
| Architecture | L42: literal candidate | Review context |
| File structure | L43: literal candidate | Review context |
| Dependencies | L26: literal candidate | Review context |
| Data model | L26: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L50: literal candidate | Review context |
| State management | L155: literal candidate | Review context |
| Integration | L98: literal candidate | Review context |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L113: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L1: Build closure and Safe Rust qualification | Review section |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L11: literal candidate | Review context |
| Reliability | L115: literal candidate | Review context |
| Recovery | L154: literal candidate | Review context |
| Persistence | L154: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L7: literal candidate | Review context |
| Extensibility | L18: literal candidate | Review context |
| Configuration | L7: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Interoperability | L139: literal candidate | Review context |
| Compliance | L98: literal candidate | Review context |
| Testing | L35: literal candidate | Review context |
| Implementation plan | L10: literal candidate | Review context |
| Acceptance criteria | L27: literal candidate | Review context |
| Traceability | L10: literal candidate | Review context |
| Design decisions | L10: literal candidate | Review context |
| Risks | L106: literal candidate | Review context |
| Open issues | L11: literal candidate | Review context |
| References | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Revision history | L10: literal candidate | Review context |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-6B385377128A679A2646-03BA9D56A4 | 10 | normative_line |
| REQ-6B385377128A679A2646-5982C24B4B | 18 | normative_line |
| REQ-6B385377128A679A2646-82DE5093AB | 26 | normative_line |
| REQ-6B385377128A679A2646-694E7A517B | 34 | normative_line |
| REQ-6B385377128A679A2646-3FB943DEE4 | 42 | normative_line |
| REQ-6B385377128A679A2646-BF90AF0C16 | 50 | normative_line |
| REQ-6B385377128A679A2646-2B071B79CF | 58 | normative_line |
| REQ-6B385377128A679A2646-1272DA06DB | 66 | normative_line |
| REQ-6B385377128A679A2646-836040A5E9 | 74 | normative_line |
| REQ-6B385377128A679A2646-BC28600376 | 82 | normative_line |
| REQ-6B385377128A679A2646-FFF3BC72F3 | 90 | normative_line |
| REQ-6B385377128A679A2646-473A7C2278 | 98 | normative_line |
| REQ-6B385377128A679A2646-EDC5BCA5C5 | 106 | normative_line |
| REQ-6B385377128A679A2646-C027DF595B | 114 | normative_line |
| REQ-6B385377128A679A2646-CA726828E4 | 122 | normative_line |
| REQ-6B385377128A679A2646-341688CAFC | 130 | normative_line |
| REQ-6B385377128A679A2646-52C7FC7457 | 138 | normative_line |
| REQ-6B385377128A679A2646-07D73843B3 | 146 | normative_line |
| REQ-6B385377128A679A2646-34742ABD25 | 154 | normative_line |
| REQ-6B385377128A679A2646-98E318B5A8 | 162 | normative_line |
| REQ-6B385377128A679A2646-7BF22D0F46 | 170 | normative_line |
| REQ-6B385377128A679A2646-B0F96E41CB | 178 | normative_line |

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


## Revision 156 — G1-V semantic reconciliation

### First native G1-V graph-specific control

For the first cell, the root Cargo contract records the exact selected library and host graph. Resolve host/target x86_64-unknown-linux-gnu, edition 2021, resolver 2, explicit g1-v only with defaults off and no selected build scripts/proc macros/external package dependencies. First collect the normal host graph without any test target, then selected test cell with only its explicit dev additions. Compare internal direct edge set and complete reachability, not package names alone, against the registered graph; require test-only package absent from normal host. Actual toolchain release, lock digest, source checksums, compiler/linker/std and selected host-system inputs require separate provenance and P-SAFE review. Never substitute guessed version or lock, no compile pass inferred from approved design. Changed graph or toolchain blocks current qualification and reopens applicable controls.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [52-safe-rust-and-contract-governance.md](../implementation/52-safe-rust-and-contract-governance.md) · [327-r048-workspace-activation-and-authority.md](../implementation/327-r048-workspace-activation-and-authority.md).

**REQ-6B385377128A679A2646-R156-01.** MUST reconstruct each actual selected unit graph and compare its exact role and edge closure to the first native G1-V cell before attaching any passing build observation.

**TEST-6B385377128A679A2646-R156-01 (NotRun; verifies REQ-6B385377128A679A2646-R156-01).** NotRun: produce an otherwise matching test cell whose root normal graph also reaches testkit and an unexpected host build unit; verify both mismatches retained and current cell qualification withheld.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

### First G1-V selected-source check

Before compiling the native exact-only first cell, reconcile each resolved selected crate against its owner-local first-profile source module register. Observe actual target roots, cfg-resolved source/import paths, effective feature guards, generated inputs and linkage under BLD-003/005/009/012. An unexpected module, including optional internals in a selected crate, is not admitted merely because its package is in the exact graph. Refuse unknown active imports/paths; require independent owner review if the implementation needs a different module set. Verify actual test target source paths separate from runtime roots; source inventory or path normalization is documentary evidence only.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [88-g1v-acceptance-and-release-order.md](../implementation/88-g1v-acceptance-and-release-order.md) · [lib.contract.md](../../crates/samueldb-error/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-resource/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-registry/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-core/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-numeric/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-types/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-platform/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-encoding/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-storage-api/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-storage-memory/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-schema/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-catalog/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-model/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-mvcc/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-security/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-transaction/src/lib.contract.md) · [lib.contract.md](../../crates/samueldb-testkit/src/lib.contract.md).

**REQ-6B385377128A679A2646-R157-01.** MUST compare actual cfg-selected source and imports to the first-profile module register separately from package reachability.

**TEST-6B385377128A679A2646-R157-01 (NotRun; verifies REQ-6B385377128A679A2646-R157-01).** NotRun: preserve an otherwise exact encoding package graph but enable its generic map or unsupported F1 checksum module through an unreviewed cfg branch; verify selected-module mismatch blocks first-cell qualification.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 180 — Proposed native offline fixture build tuple

For U1-F only, record two distinct evidence runs after authorization: isolated normal binary graph inspection and explicit private unit-test execution against independently declared sealed fixtures. Verify hashes of official executable components before installation in a separately authorized environment and capture linker, libc/sysroot and toolchain trusted-base identities. No build, hosted CI, settings, targets or workflows are activated in this design. No evidence from public release targets, default profile or source bypass.

Controlling design references: [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.lock.contract.md](../../Cargo.lock.contract.md) · [safe_rust_gate.contract.md](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md) · [327-r048-workspace-activation-and-authority.md](../implementation/327-r048-workspace-activation-and-authority.md).

**REQ-6B385377128A679A2646-R180-01.** CI evidence MUST classify the two exact scoped configurations separately and leave absent component, linker, graph, or test-run evidence unqualified.

**TEST-6B385377128A679A2646-R180-01 (NotRun; verifies REQ-6B385377128A679A2646-R180-01).** A successful normal build limited to the future design graph and no private harness run cannot be reported as an acceptance pass.


## Revision 181 — Offline verifier qualification review checklist

Use gates C and D before any accepted fixture trace. The linker/sysroot and actual effective compile policy must be explicit; normal and test configurations have independently complete unit graphs. Stop broad fallback, record interruption as uncertainty rather than Fail without conclusive observation, and keep downstream NotRun when did not execute. Rev181 neither adds a workflow nor enables execution.

Controlling design references: [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [327-r048-workspace-activation-and-authority.md](../implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.lock.contract.md](../../Cargo.lock.contract.md) · [safe_rust_gate.contract.md](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md) · [main.contract.md](../../apps/samueldb-archive-verify/src/main.contract.md) · [27-portability-conformance-and-vectors.md](../implementation/27-portability-conformance-and-vectors.md).

**REQ-6B385377128A679A2646-R181-01.** Future CI MUST separate normal and private-test graph evidence and withhold fixture interpretation when either required graph is interrupted or mismatched.

**TEST-6B385377128A679A2646-R181-01 (NotRun; verifies REQ-6B385377128A679A2646-R181-01).** QA-05: normal units match but a confirmed optional unit appears only in the private-test graph. Preserve normal result and refuse the fixture gate.


## Revision 184 — U1-F terminal arbitration and cleanup evidence

Use the Doc27 T schedules only for future authorized offline U1-F acceptance. Require independently observed ordered trace, custody release and delivery observations on the exact candidate build as in Rev181. An interrupted collector remains Interrupted evidence even if all observed bytes matched. No new workflow, collector dependency or execution authorization.

Controlling design references: [25-independent-archive-reader.md](../implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../implementation/27-portability-conformance-and-vectors.md) · [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [main.contract.md](../../apps/samueldb-archive-verify/src/main.contract.md).

**REQ-6B385377128A679A2646-R184-01.** Future qualification MUST demonstrate terminal, source cleanup and delivery assertions separately against the exact tuple.

**TEST-6B385377128A679A2646-R184-01 (NotRun; verifies REQ-6B385377128A679A2646-R184-01).** T-07: stop evidence capture after the final read; no candidate build qualification from the expected bytes.


## Revision 185 — U1-F ordered handoff and qualification evidence join

### Evidence join for the prospective offline U1-F handoff

A future reviewer should join records by exact approved scope, build tuple, artifact identity, configuration class (ordinary or private test), case ID and original invocation. Use immutable review inputs; each case binds the exact fixture/inventory and independent expectations, resource grants and controlled schedule, not just a manifest checksum. Record expected facts separately from observed facts. The collector is separate from candidate verification and cannot be used as an alternate implementation or source of the expected verdict.

For the ordinary negative check, name each effect boundary under observation: host/archive reads, persistence mutations, network access, extraction, and visible success. For private execution, distinguish explicitly admitted test setup and trusted runtime startup from candidate-attributed effects; observe the bounded synthetic sink as its own effect. Do not claim zero effects from an unobserved interval or count infrastructure initialization as candidate archive source access. If the instrumentation cannot attribute or completely observe the relevant boundary, leave the assertion unqualified; don't expand the runtime, attach live data, or add a dependency simply to obtain evidence.

Record build-scope and assertion completeness independently. Missing monitoring or authorization is Blocked for the affected assertion; observed incomplete collection is Interrupted evidence. An independently observed forbidden effect under the exact admitted scope fails that assertion even if another collector is incomplete or the semantic answer matches. A completed run with a negative archive result can pass its test when that result was expected. Changing authorized scope, selected artifact, fixture, expectations, grant or schedule invalidates reuse only where the changed input is required; historical evidence remains labeled with its original scope. No new telemetry record serialization is assigned.

Controlling design references: [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [27-portability-conformance-and-vectors.md](../implementation/27-portability-conformance-and-vectors.md) · [main.contract.md](../../apps/samueldb-archive-verify/src/main.contract.md) · [reader.contract.md](../../apps/samueldb-archive-verify/src/reader.contract.md).

**REQ-6B385377128A679A2646-R185-01.** Qualification MUST use a same-record join of authorized design, actual selected units, case roots and observed completion; each excluded capability must be accounted for independently.

**TEST-6B385377128A679A2646-R185-01 (NotRun; verifies REQ-6B385377128A679A2646-R185-01).** EJ-02 and EJ-03 distinguish a missing monitor or terminal observation from a confirmed forbidden effect in an admitted exact run.


## Revision 191 — Q0-ORDER1 consolidated design review and evidence crosswalk

Future Q0-ORDER1 build review compares default baseline, exact separately selected ordered host and unchanged earlier profiles independently. Before code or build, owner must approve the proposed scope and exact action; before runtime conformance, compare effective units, original normal edges, absence of unrelated operators and actual allocation policy. Use exact O-case identities and independent observation of source proof, ordered output and custody. Documentary path mapping or safe design prose does not prove actual selected compilation or execution. No CI workflow or dependency activation introduced.

Controlling design references: [361-r053-query-implementation-handoff.md](../implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [composition_profiles.contract.md](../../tests/integration/composition_profiles.contract.md).

**REQ-6B385377128A679A2646-R191-01.** Qualification MUST keep design review, approved action, selected compile closure and actual fixture observations separate for the new cell.

**TEST-6B385377128A679A2646-R191-01 (NotRun; verifies REQ-6B385377128A679A2646-R191-01).** O-52: provide all expected O-case answers plus a correct proposed module list but no actual build/host observation; runtime qualification remains NotRun, not Pass.
