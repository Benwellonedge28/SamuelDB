---
document_id: "SDB-DOC-545BDFD8601F56A167EC"
title: "Build contract: fuzz/Cargo.toml"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "fuzz/Cargo.toml"
contract_level: 5
design_path: "fuzz/Cargo.toml.contract.md"
implementation_path: "fuzz/Cargo.toml"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: ["core","platform","resource","storage-memory","types","numeric","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-545BDFD8601F56A167EC-074848E0F6","REQ-545BDFD8601F56A167EC-DEB313FDFD","REQ-545BDFD8601F56A167EC-5D5D127903","REQ-545BDFD8601F56A167EC-115803FCBB","REQ-545BDFD8601F56A167EC-BF4BC8F06B","REQ-545BDFD8601F56A167EC-8105E7E390","REQ-545BDFD8601F56A167EC-6B83857F5C","REQ-545BDFD8601F56A167EC-R154-01","REQ-545BDFD8601F56A167EC-R154-02","REQ-545BDFD8601F56A167EC-R166-01","REQ-545BDFD8601F56A167EC-R195-01","REQ-545BDFD8601F56A167EC-R237-01"]
test_ids: ["TEST-545BDFD8601F56A167EC-DFAA566E25","TEST-545BDFD8601F56A167EC-R154-01","TEST-545BDFD8601F56A167EC-R154-02","TEST-545BDFD8601F56A167EC-R166-01","TEST-545BDFD8601F56A167EC-R195-01","TEST-545BDFD8601F56A167EC-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "abc09a7b176de1abd75b002c4e3aaac8b079ed7d619f3f815f6929976355b3bd"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "187444cd40b9ded5af631e1f136b2920d0a246be0190975ba47622ea2384d81c"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-545BDFD8601F56A167EC-074848E0F6","REQ-545BDFD8601F56A167EC-DEB313FDFD"],"requirements":["REQ-545BDFD8601F56A167EC-5D5D127903","REQ-545BDFD8601F56A167EC-115803FCBB"],"dependency":["REQ-545BDFD8601F56A167EC-074848E0F6","REQ-545BDFD8601F56A167EC-DEB313FDFD"],"failure":["REQ-545BDFD8601F56A167EC-8105E7E390","REQ-545BDFD8601F56A167EC-6B83857F5C"],"verification":["TEST-545BDFD8601F56A167EC-DFAA566E25"]}}
paired_requirement_tests: [{"requirement":"REQ-545BDFD8601F56A167EC-R154-01","test":"TEST-545BDFD8601F56A167EC-R154-01","status":"NotRun"},{"requirement":"REQ-545BDFD8601F56A167EC-R154-02","test":"TEST-545BDFD8601F56A167EC-R154-02","status":"NotRun"},{"requirement":"REQ-545BDFD8601F56A167EC-R166-01","test":"TEST-545BDFD8601F56A167EC-R166-01","status":"NotRun"},{"requirement":"REQ-545BDFD8601F56A167EC-R195-01","test":"TEST-545BDFD8601F56A167EC-R195-01","status":"NotRun"},{"requirement":"REQ-545BDFD8601F56A167EC-R237-01","test":"TEST-545BDFD8601F56A167EC-R237-01","status":"NotRun"}]
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"New target and optional-edge matrix require explicit approval; schema_parse and wal_replay remain excluded until pure parser/reader boundary qualified"}
---

# Ownership

This file owns the future manifest at `fuzz/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Isolated fuzz targets using declared inputs, bounded corpus and reproducible seed; no unreviewed host or test linkage to runtime. Design only. [encoding_decode.contract.md](fuzz_targets/encoding_decode.contract.md), [numeric_parse.contract.md](fuzz_targets/numeric_parse.contract.md), [protocol_decode.contract.md](fuzz_targets/protocol_decode.contract.md), [query_parse.contract.md](fuzz_targets/query_parse.contract.md), [schema_parse.contract.md](fuzz_targets/schema_parse.contract.md), [wal_replay.contract.md](fuzz_targets/wal_replay.contract.md)

# Does not own

This file does not own crate implementation, runtime qualification, release credentials, production data or a new database authority. It cannot declare a dependency on private implementation just to make a demonstration or harness pass.

# Invariants

- Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.
- Qualify the narrow profile of this target; never enable the whole workspace or change defaults to make a sample, benchmark or SDK build. Exclude unsupported target cells with a reason.
- Preserve the existing path and separate source, dependency and runtime evidence.

# Integration

```text
reviewed fuzz target + profile activation
   ↓
fuzz/Cargo.toml
   ↓
locked target build and named acceptance fixture
```

[Workspace activation](../docs/implementation/327-r048-workspace-activation-and-authority.md) and [build closure](../docs/ci-cd/BUILD.md) control admission.

# Scalability

No semantic limit is imposed on qualified workloads, clients or test cases. Bound each actual build and case by a recorded budget, preserving a distinct incomplete result when limits prevent coverage.

# Determinism

Freeze exact target/profile, features, compiler, lock and fixture identity. Record independently the activated dependencies and output evidence; a different host or default feature set is a new evidence cell.

# Resource safety

Isolate build artifacts and inputs; use no production dataset or credentials. Include test, macro, host and generated units in Safe Rust evidence. Cancelled or failed work does not publish a release artifact.

# Errors

Absent source, unapproved direct dependency, required capability mismatch, unreviewed closure or lock mismatch blocks the target. Refuse substitution with an unrelated example or provider. Record explicitly which target was not run.

# Serialization

Cargo TOML selects package/target inputs; keep runtime data and protocol representation in their owners. Record manifest/lock hashes and resolved dependency evidence; do not serialize actual secrets or user data into build metadata.

# Testing

**Proposed, NotRun:** TARGET-FUZZ-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Isolated fuzz targets using declared inputs, bounded corpus and reproducible seed; no unreviewed host or test linkage to runtime. TARGET-FUZZ-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-FUZZ-03: compare independent target evidence after an altered lock or profile; invalidate only the affected tuple. No executable source or manifest is included by this revision.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L1: Ownership | Review section |
| Does not own | L5: Does not own | Review section |
| Requirements | L9: Invariants | Review section |
| Invariants | L9: Invariants | Review section |
| Dependencies | L3: literal candidate | Review context |
| Data model | L33: literal candidate | Review context |
| Interfaces | L33: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L15: Integration | Review section |
| Concurrency | L33: literal candidate | Review context |
| Scalability | L27: Scalability | Review section |
| Determinism | L31: Determinism | Review section |
| Resource safety | L35: Resource safety | Review section |
| Security | L37: literal candidate | Review context |
| Errors | L39: Errors | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L43: Serialization | Review section |
| Compatibility | L12: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Testing | L47: Testing | Review section |
| Acceptance criteria | L12: literal candidate | Review context |
| Traceability | L35: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-545BDFD8601F56A167EC-074848E0F6 | 1 | requirement_group |
| REQ-545BDFD8601F56A167EC-DEB313FDFD | 5 | requirement_group |
| REQ-545BDFD8601F56A167EC-5D5D127903 | 9 | requirement_group |
| REQ-545BDFD8601F56A167EC-115803FCBB | 15 | requirement_group |
| REQ-545BDFD8601F56A167EC-BF4BC8F06B | 35 | requirement_group |
| REQ-545BDFD8601F56A167EC-8105E7E390 | 39 | requirement_group |
| REQ-545BDFD8601F56A167EC-6B83857F5C | 43 | requirement_group |
| TEST-545BDFD8601F56A167EC-DFAA566E25 | 47 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `platform`, `resource`, `storage-memory`, `types`, `numeric`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–5, Ownership; L4: This file owns the future manifest at `fuzz/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Isolated fuzz targets using declared inputs, bounded corpus and reproducible seed; no unreviewed host or test linkage to runtime. Design only. [encoding_decode.contract.md](fuzz_targets/encoding_decode.contract.md), [numeric_parse.contract.md](fuzz_targets/numeric_parse.contract.md), [protocol_decode.contract.md](fuzz_targets/protocol_ […]; existing IDs REQ-545BDFD8601F56A167EC-074848E0F6, REQ-545BDFD8601F56A167EC-DEB313FDFD | Review applicability and completeness |
| Required behaviour | L10–15, Invariants; L12: - Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.; existing IDs REQ-545BDFD8601F56A167EC-5D5D127903, REQ-545BDFD8601F56A167EC-115803FCBB | Review applicability and completeness |
| Ownership/dependency | L2–5, Ownership; L4: This file owns the future manifest at `fuzz/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Isolated fuzz targets using declared inputs, bounded corpus and reproducible seed; no unreviewed host or test linkage to runtime. Design only. [encoding_decode.contract.md](fuzz_targets/encoding_decode.contract.md), [numeric_parse.contract.md](fuzz_targets/numeric_parse.contract.md), [protocol_decode.contract.md](fuzz_targets/protocol_ […]; existing IDs REQ-545BDFD8601F56A167EC-074848E0F6, REQ-545BDFD8601F56A167EC-DEB313FDFD | Review applicability and completeness |
| Failure/recovery | L40–43, Errors; L42: Absent source, unapproved direct dependency, required capability mismatch, unreviewed closure or lock mismatch blocks the target. Refuse substitution with an unrelated example or provider. Record explicitly which target was not run.; existing IDs REQ-545BDFD8601F56A167EC-8105E7E390, REQ-545BDFD8601F56A167EC-6B83857F5C | Review applicability and completeness |
| Acceptance evidence | L48–52, Testing; L50: **Proposed, NotRun:** TARGET-FUZZ-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Isolated fuzz targets using declared inputs, bounded corpus and reproducible seed; no unreviewed host or test linkage to runtime. TARGET-FUZZ-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-FUZZ-03: compare independent target evidence after an altered loc […]; existing IDs TEST-545BDFD8601F56A167EC-DFAA566E25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-545BDFD8601F56A167EC-5D5D127903, REQ-545BDFD8601F56A167EC-115803FCBB and existing verification identifiers TEST-545BDFD8601F56A167EC-DFAA566E25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed target-specific activation record and package-unit graph → selected isolated bounded fuzz application targets manifest plan, no runtime guarantee.

Controlling and related design paths: [protocol_decode.contract.md](fuzz_targets/protocol_decode.contract.md).

### Normative behaviour and paired acceptance

**REQ-545BDFD8601F56A167EC-R154-01.** MUST require recorded direct dependency-kind, target predicate and feature allowlist before activating this isolated bounded fuzz application targets package; no private bypass.

**TEST-545BDFD8601F56A167EC-R154-01 (NotRun; verifies REQ-545BDFD8601F56A167EC-R154-01).** NotRun: Propose live session/transport dependency added to codec fuzz target absent from the target activation record; assert manifest qualification unreached/denied and no approved package graph.

**REQ-545BDFD8601F56A167EC-R154-02.** MUST preserve narrow target semantics: codec-only fuzz target remains detached from live driver dispatch; refuse unsupported cells instead of expanding defaults.

**TEST-545BDFD8601F56A167EC-R154-02 (NotRun; verifies REQ-545BDFD8601F56A167EC-R154-02).** NotRun: Select protocol_decode target only; inspect feature/target graph and exclude live listener and authentication capabilities.

### Applicability and remaining decisions

Design-only future Cargo boundary; concrete direct-edge list is not approved by this archive for this non-crate target. Does not own implementation or release qualification.

**Open before D4:** Exact target/package unit, direct-edge allowlist, feature names, lock and actual build evidence remain open; no arbitrary activation inferred.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Documentary clarification only; no new target, dependency, format or qualification. No selected fuzz target in current named runtime/archive cells. A future fuzz verification cell requires exact declared target path/owner, reviewed dev-only dependencies and bounded inert corpus. Results are independent parser robustness evidence, not authority, actual provider durability or format compatibility.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [466-r135-complete-implementation-evidence-index.md](../docs/implementation/466-r135-complete-implementation-evidence-index.md) · [encoding_decode.contract.md](fuzz_targets/encoding_decode.contract.md).

**REQ-545BDFD8601F56A167EC-R166-01.** MUST keep any proposed fuzz target and results verification-only and scoped to its exact role.

**TEST-545BDFD8601F56A167EC-R166-01 (NotRun; verifies REQ-545BDFD8601F56A167EC-R166-01).** Proposed NotRun: attach an abstract parser robustness result to physical provider acceptance and add a fuzz target to native runtime closure; reject both substitutions.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 195 — Candidate design closure

Propose existing fuzz/Cargo.toml as package samueldb-reference-fuzz, a strictly verification-only nonruntime package with no library/binary, no auto-discovery, native x86_64-unknown-linux-gnu edition2021 resolver2. Explicit standard safe test-harness targets at fuzz_targets/{stem}.rs; each has only its matching required feature and no external fuzz engine, proc macro, build script or native shim. This is a bounded deterministic generated-corpus campaign, not coverage-guided fuzzing. EXACT package features are mutually exclusive, defaults empty. Use feature-selected optional NORMAL dependency edges in this verification-only package, not a runtime crate or Cargo optional dev-dependency fiction; dev/build edges zero. Root product graph remains untouched and no normal product path reaches this package. This specifically proposes a previously undeclared verification-only graph for owner approval; it does not imply earlier blanket dev-dependency authorization. Owner closure inherits exact previously approved selected owner features; no extra owner edges. Reject combined features even if Cargo could unify them. Per-target: numeric_parse (fuzz-g1v-numeric): only numeric, resource, error with g1-v; encoding_decode (fuzz-g1v-cv1): only encoding, types, numeric, resource, error with g1-v; query_parse (fuzz-sdl0): only sdl, language-api, resource, error with sdl0-q0 on SDL, neutral-sdl0-q0 on language-api; g1-v on Resource/Error; protocol_decode (fuzz-w1-inert): only protocol, resource, error with w1-inert-reference on Protocol; existing g1-v Resource/Error. No protocol/session or F1/WAL selection in CV1 branch, no execution or provider paths in SDL0 branch. Each target owns a finite seed table and checked loop (each prefix, one inserted trailing byte, designated noncanonical alternate, single-bit flips of each bounded extent, deduplicate via ordered source index; do not keep unbounded corpus). Charge generated buffer, source bytes and actual independent oracle work; if budget stops, record exact incomplete case and no pass. Keep minimized fixture identity and outcome without user data.

Controlling design references: [testkit.md](../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [BUILD.md](../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../docs/implementation/327-r048-workspace-activation-and-authority.md) · [187-w1-independent-qualification.md](../docs/implementation/187-w1-independent-qualification.md) · [87-g1v-resources-errors-and-cv1.md](../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [Cargo.toml.contract.md](../crates/languages/samueldb-sdl/Cargo.toml.contract.md).

**REQ-545BDFD8601F56A167EC-R195-01.** The new verification-only manifest MUST declare four isolated deterministic target selections with exact direct optional edges, forbidding combined selector defaults or any runtime linkage.

**TEST-545BDFD8601F56A167EC-R195-01 (NotRun; verifies REQ-545BDFD8601F56A167EC-R195-01).** NotRun: independently compare each target graph against its matrix, select two feature flags and reject, then add unaudited external fuzz engine or unrelated WAL edge and reject. Positive complete finite seed run requires all named controls and measured resources. No build run.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** New target and optional-edge matrix require explicit approval; schema_parse and wal_replay remain excluded until pure parser/reader boundary qualified.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 236 — Local selected verification source

Three approved verification-only source targets are now explicitly selected; no library, binary, default target, dev/build or external dependency. The optional normal edges exactly follow each implemented cell. Local native test and strict Clippy passed for each. Pairwise selector unions refused by compiler guards. The fourth CV1 scalar cell is not activated: TypeDescriptor::bind requires TypeContext from Core's actual effective owner capability, and its approved direct fuzz graph lacks Core/Registry. Existing embedded malformed-inputs acceptance remains independent evidence, not a substitute for this absent role. No invented fixture authority or graph expansion. Full four-cell manifest acceptance remains incomplete; the three tested cells are recorded in the separate verification register. No coverage-guided fuzzer or runtime activation.


## Revision 237 — Exact CV1 verification graph

**REQ-545BDFD8601F56A167EC-R237-01.** Owner-approved minimal exact standalone CV1 fixture correction: add optional internal Encoding, Types, Core and Registry g1-v normal dependencies exclusively to fuzz-g1v-cv1, reusing numeric/resource/error. Core and Registry are necessary to negotiate real inert TypeContext, not fabricate one. Explicit encoding_decode target only, all four selectors mutually refused in native test harnesses, no external/dev/build or product reachability.

**TEST-545BDFD8601F56A167EC-R237-01 (NotRun in design; verifies REQ-545BDFD8601F56A167EC-R237-01).** Selected native compiler graph, independent fixtures and budgets, negative feature composition, no runtime authority. Actual local evidence indexed separately.
