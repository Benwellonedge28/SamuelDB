---
document_id: "SDB-DOC-95E0F979FD58CB70E671"
title: "Build contract: examples/arbitrary_precision/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "examples/arbitrary_precision/Cargo.toml"
contract_level: 4
design_path: "examples/arbitrary_precision/Cargo.toml.contract.md"
implementation_path: "examples/arbitrary_precision/Cargo.toml"
parent_contract: "Cargo.toml.contract.md"
parent_basis: "workspace activation"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-95E0F979FD58CB70E671-074848E0F6","REQ-95E0F979FD58CB70E671-DEB313FDFD","REQ-95E0F979FD58CB70E671-5D5D127903","REQ-95E0F979FD58CB70E671-115803FCBB","REQ-95E0F979FD58CB70E671-BF4BC8F06B","REQ-95E0F979FD58CB70E671-8105E7E390","REQ-95E0F979FD58CB70E671-6B83857F5C","REQ-95E0F979FD58CB70E671-R148-01","REQ-95E0F979FD58CB70E671-R148-02","REQ-95E0F979FD58CB70E671-R195-01"]
test_ids: ["TEST-95E0F979FD58CB70E671-DFAA566E25","TEST-95E0F979FD58CB70E671-R148-01","TEST-95E0F979FD58CB70E671-R148-02","TEST-95E0F979FD58CB70E671-R195-01"]
referenced_requirement_ids: []
prior_document_sha256: "4ac708c682cf54b4b3e55774397f06f0b4a52ecd1e7660afff4964580c3d2b1c"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fea5ab9cbfd58787439f8061820877b431c9f916485d76dd5573c0858f7be4bb"
paired_requirement_tests: [{"requirement":"REQ-95E0F979FD58CB70E671-R148-01","test":"TEST-95E0F979FD58CB70E671-R148-01","status":"NotRun"},{"requirement":"REQ-95E0F979FD58CB70E671-R148-02","test":"TEST-95E0F979FD58CB70E671-R148-02","status":"NotRun"},{"requirement":"REQ-95E0F979FD58CB70E671-R195-01","test":"TEST-95E0F979FD58CB70E671-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"Public rounded/complex/interval types and wire encodings remain outside exact example; private Rev194 numeric cells do not expose public examples"}
---

# Ownership

This file owns the future manifest at `examples/arbitrary_precision/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Portable arbitrary-precision demonstration: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md)

# Does not own

This file does not own crate implementation, runtime qualification, release credentials, production data or a new database authority. It cannot declare a dependency on private implementation just to make a demonstration or harness pass.

# Invariants

- Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.
- Qualify the narrow profile of this target; never enable the whole workspace or change defaults to make a sample, benchmark or SDK build. Exclude unsupported target cells with a reason.
- Preserve the existing path and separate source, dependency and runtime evidence.

# Integration

```text
reviewed examples/arbitrary_precision target + profile activation
   ↓
examples/arbitrary_precision/Cargo.toml
   ↓
locked target build and named acceptance fixture
```

[Workspace activation](../../docs/implementation/327-r048-workspace-activation-and-authority.md) and [build closure](../../docs/ci-cd/BUILD.md) control admission.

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

**Proposed, NotRun:** TARGET-EXAMPLES-ARBITRARY_PRECISION-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Portable arbitrary-precision demonstration: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. TARGET-EXAMPLES-ARBITRARY_PRECISION-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-EXAMPLES-ARBITRARY_PRECISION-03: compare independent target evidence after an altered lock or profile; invalidate only the affected tuple. No executable source or manifest is included by this revision.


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
| Data model | L3: literal candidate | Review context |
| Interfaces | L33: literal candidate | Review context |
| Behaviour | L3: literal candidate | Review context |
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
| REQ-95E0F979FD58CB70E671-074848E0F6 | 1 | requirement_group |
| REQ-95E0F979FD58CB70E671-DEB313FDFD | 5 | requirement_group |
| REQ-95E0F979FD58CB70E671-5D5D127903 | 9 | requirement_group |
| REQ-95E0F979FD58CB70E671-115803FCBB | 15 | requirement_group |
| REQ-95E0F979FD58CB70E671-BF4BC8F06B | 35 | requirement_group |
| REQ-95E0F979FD58CB70E671-8105E7E390 | 39 | requirement_group |
| REQ-95E0F979FD58CB70E671-6B83857F5C | 43 | requirement_group |
| TEST-95E0F979FD58CB70E671-DFAA566E25 | 47 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Build declaration of single reviewed synthetic example target. Direct dependency selection is subject to explicit example target activation; not yet approved. Keep it separate from production runtime and optional profiles.

Controlling and related design paths: [main.contract.md](src/main.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

### Normative behaviour and paired verification

**REQ-95E0F979FD58CB70E671-R148-01.** MUST select the exact example target only when source and its owner-local contract exist, using the approved minimal exact-value public interfaces; direct normal/build/dev edges, toolchain and features need an activation record. No blanket all-features or internal private provider dependency.

**TEST-95E0F979FD58CB70E671-R148-01 (NotRun; verifies REQ-95E0F979FD58CB70E671-R148-01).** Inject an undeclared direct storage-native/server edge and a feature enabling unqualified BigFloat in the example target. Exact minimal build qualification blocks both dependencies even if other targets compile.

**REQ-95E0F979FD58CB70E671-R148-02.** MUST preserve the P-SAFE locked closure and verify the real example path under declared synthetic scope. A successful compilation is not proof of exactness; keep runtime result distinct from manifest validation.

**TEST-95E0F979FD58CB70E671-R148-02 (NotRun; verifies REQ-95E0F979FD58CB70E671-R148-02).** Inspect normal, dev and build host units and lock digest for selected example. Match reference result 9007199254740993 - 9007199254740992 = 1 only after executable example runs; absent source is Blocked, not Pass.

### Applicability and open decisions

No runtime persistence, transport, format or numeric authority. The root Cargo and lock contracts govern reproducible resolution.

**Open before D4:** Non-crate exact direct edge list, edition/versions, target root and SDB Safe Rust closure require activation review.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 195 — Candidate design closure

Proposed exact package samueldb-example-arbitrary-precision, existing binary name arbitrary_precision, path src/main.rs in examples/arbitrary_precision/Cargo.toml, native x86_64-unknown-linux-gnu, edition2021, workspace resolver2, feature g1-v defaults off forwarded precisely to each selected owner. Normal direct edges numeric, resource, error; no dev, build, external or macro edges, no auto-discovery or new source path. All transitive roles inherit the already approved G1-V owner graph, no workspace feature union or testkit runtime reachability. A new example package is a distinct selected build cell, not a dependency of the existing embedded runtime.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [main.contract.md](src/main.contract.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [lib.contract.md](../../crates/samueldb-numeric/src/lib.contract.md) · [parsing.contract.md](../../crates/samueldb-numeric/src/parsing.contract.md) · [conversion.contract.md](../../crates/samueldb-numeric/src/conversion.contract.md).

**REQ-95E0F979FD58CB70E671-R195-01.** Example arbitrary_precision manifest MUST select only binary arbitrary_precision, native G1-V, exact normal edges numeric, resource, error without independent implementation policy or fallback.

**TEST-95E0F979FD58CB70E671-R195-01 (NotRun; verifies REQ-95E0F979FD58CB70E671-R195-01).** NotRun: compare samueldb-example-arbitrary-precision binary arbitrary_precision selected unit inventory, sole src/main.rs, normal edges numeric, resource, error, no extra dependencies; inject core or storage-memory edge and refuse altered qualification independently of other examples.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** Public rounded/complex/interval types and wire encodings remain outside exact example; private Rev194 numeric cells do not expose public examples.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 235 — Local workspace integration

The exact EXAMPLE-ARBITRARY_PRECISION-G1V example package is now an explicit nondefault workspace candidate. Existing binary arbitrary_precision only, requires explicit g1-v, inherits workspace edition/toolchain/lints, exact Numeric/Resource/Error optional direct owners. No automatic discovery or host/provider. Actual selected evidence in separate register. Production release and hosted CI remain separately held.
