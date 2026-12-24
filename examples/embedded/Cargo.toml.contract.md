---
document_id: "SDB-DOC-CF305B28221F4C82F4EE"
title: "Build contract: examples/embedded/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 32
package_revision: 238
status: "draft"
implementation_status: "local-scoped-candidate"
component: "examples/embedded/Cargo.toml"
contract_level: 4
design_path: "examples/embedded/Cargo.toml.contract.md"
implementation_path: "examples/embedded/Cargo.toml"
parent_contract: "Cargo.toml.contract.md"
parent_basis: "workspace activation"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-CF305B28221F4C82F4EE-074848E0F6","REQ-CF305B28221F4C82F4EE-DEB313FDFD","REQ-CF305B28221F4C82F4EE-5D5D127903","REQ-CF305B28221F4C82F4EE-115803FCBB","REQ-CF305B28221F4C82F4EE-BF4BC8F06B","REQ-CF305B28221F4C82F4EE-8105E7E390","REQ-CF305B28221F4C82F4EE-6B83857F5C","REQ-CF305B28221F4C82F4EE-R149-01","REQ-CF305B28221F4C82F4EE-R149-02","REQ-CF305B28221F4C82F4EE-R155-01","REQ-CF305B28221F4C82F4EE-R156-01","REQ-CF305B28221F4C82F4EE-R156-02","REQ-CF305B28221F4C82F4EE-R157-01","REQ-CF305B28221F4C82F4EE-R159-01","REQ-CF305B28221F4C82F4EE-R160-01","REQ-CF305B28221F4C82F4EE-R164-01","REQ-CF305B28221F4C82F4EE-R165-01","REQ-CF305B28221F4C82F4EE-R166-01","REQ-CF305B28221F4C82F4EE-R168-01","REQ-CF305B28221F4C82F4EE-R169-01","REQ-CF305B28221F4C82F4EE-R170-01","REQ-CF305B28221F4C82F4EE-R171-01","REQ-CF305B28221F4C82F4EE-R172-01","REQ-CF305B28221F4C82F4EE-R189-01","REQ-CF305B28221F4C82F4EE-R194-01","REQ-CF305B28221F4C82F4EE-R195-01","REQ-CF305B28221F4C82F4EE-R197-01","REQ-CF305B28221F4C82F4EE-R197-02","REQ-CF305B28221F4C82F4EE-R213-01","REQ-CF305B28221F4C82F4EE-R216-01","REQ-CF305B28221F4C82F4EE-R218-01","REQ-CF305B28221F4C82F4EE-R219-01","REQ-CF305B28221F4C82F4EE-R219-AGG-01","REQ-CF305B28221F4C82F4EE-R220-GROUP-01","REQ-CF305B28221F4C82F4EE-R220-ORDER-01","REQ-CF305B28221F4C82F4EE-R221-01","REQ-CF305B28221F4C82F4EE-R221-K1-01","REQ-CF305B28221F4C82F4EE-R236-01","REQ-CF305B28221F4C82F4EE-R237-01","REQ-CF305B28221F4C82F4EE-R238-01"]
test_ids: ["TEST-CF305B28221F4C82F4EE-DFAA566E25","TEST-CF305B28221F4C82F4EE-R149-01","TEST-CF305B28221F4C82F4EE-R149-02","TEST-CF305B28221F4C82F4EE-R155-01","TEST-CF305B28221F4C82F4EE-R156-01","TEST-CF305B28221F4C82F4EE-R156-02","TEST-CF305B28221F4C82F4EE-R157-01","TEST-CF305B28221F4C82F4EE-R159-01","TEST-CF305B28221F4C82F4EE-R160-01","TEST-CF305B28221F4C82F4EE-R164-01","TEST-CF305B28221F4C82F4EE-R165-01","TEST-CF305B28221F4C82F4EE-R166-01","TEST-CF305B28221F4C82F4EE-R168-01","TEST-CF305B28221F4C82F4EE-R169-01","TEST-CF305B28221F4C82F4EE-R170-01","TEST-CF305B28221F4C82F4EE-R171-01","TEST-CF305B28221F4C82F4EE-R172-01","TEST-CF305B28221F4C82F4EE-R189-01","TEST-CF305B28221F4C82F4EE-R194-01","TEST-CF305B28221F4C82F4EE-R195-01","TEST-CF305B28221F4C82F4EE-R197-01","TEST-CF305B28221F4C82F4EE-R197-02","TEST-CF305B28221F4C82F4EE-R213-01","TEST-CF305B28221F4C82F4EE-R216-01","TEST-CF305B28221F4C82F4EE-R218-01","TEST-CF305B28221F4C82F4EE-R219-01","TEST-CF305B28221F4C82F4EE-R219-AGG-01","TEST-CF305B28221F4C82F4EE-R220-GROUP-01","TEST-CF305B28221F4C82F4EE-R220-ORDER-01","TEST-CF305B28221F4C82F4EE-R221-01","TEST-CF305B28221F4C82F4EE-R221-K1-01","TEST-CF305B28221F4C82F4EE-R236-01","TEST-CF305B28221F4C82F4EE-R237-01","TEST-CF305B28221F4C82F4EE-R238-01"]
referenced_requirement_ids: []
prior_document_sha256: "5e32d1d4605b490be824d0152828d95f05bf1e7b3b5d1b149a0907596115161f"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b0e93c3585479a2c2da589deb2fe7b151cba3955e4e4832077c1fa3e42772973"
paired_requirement_tests: [{"requirement":"REQ-CF305B28221F4C82F4EE-R149-01","test":"TEST-CF305B28221F4C82F4EE-R149-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R149-02","test":"TEST-CF305B28221F4C82F4EE-R149-02","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R155-01","test":"TEST-CF305B28221F4C82F4EE-R155-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R156-01","test":"TEST-CF305B28221F4C82F4EE-R156-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R156-02","test":"TEST-CF305B28221F4C82F4EE-R156-02","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R157-01","test":"TEST-CF305B28221F4C82F4EE-R157-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R159-01","test":"TEST-CF305B28221F4C82F4EE-R159-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R160-01","test":"TEST-CF305B28221F4C82F4EE-R160-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R164-01","test":"TEST-CF305B28221F4C82F4EE-R164-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R165-01","test":"TEST-CF305B28221F4C82F4EE-R165-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R166-01","test":"TEST-CF305B28221F4C82F4EE-R166-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R168-01","test":"TEST-CF305B28221F4C82F4EE-R168-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R169-01","test":"TEST-CF305B28221F4C82F4EE-R169-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R170-01","test":"TEST-CF305B28221F4C82F4EE-R170-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R171-01","test":"TEST-CF305B28221F4C82F4EE-R171-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R172-01","test":"TEST-CF305B28221F4C82F4EE-R172-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R189-01","test":"TEST-CF305B28221F4C82F4EE-R189-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R194-01","test":"TEST-CF305B28221F4C82F4EE-R194-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R195-01","test":"TEST-CF305B28221F4C82F4EE-R195-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R197-01","test":"TEST-CF305B28221F4C82F4EE-R197-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R197-02","test":"TEST-CF305B28221F4C82F4EE-R197-02","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R213-01","test":"TEST-CF305B28221F4C82F4EE-R213-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R216-01","test":"TEST-CF305B28221F4C82F4EE-R216-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R218-01","test":"TEST-CF305B28221F4C82F4EE-R218-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R219-01","test":"TEST-CF305B28221F4C82F4EE-R219-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R219-AGG-01","test":"TEST-CF305B28221F4C82F4EE-R219-AGG-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R220-GROUP-01","test":"TEST-CF305B28221F4C82F4EE-R220-GROUP-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R220-ORDER-01","test":"TEST-CF305B28221F4C82F4EE-R220-ORDER-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R221-01","test":"TEST-CF305B28221F4C82F4EE-R221-01","status":"Pass"},{"requirement":"REQ-CF305B28221F4C82F4EE-R221-K1-01","test":"TEST-CF305B28221F4C82F4EE-R221-K1-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R236-01","test":"TEST-CF305B28221F4C82F4EE-R236-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R237-01","test":"TEST-CF305B28221F4C82F4EE-R237-01","status":"NotRun"},{"requirement":"REQ-CF305B28221F4C82F4EE-R238-01","test":"TEST-CF305B28221F4C82F4EE-R238-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged","remaining_gate":"Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun."}
r195_review: {"disposition":"Proposed design declaration only, existing owner scopes retained; exact new verification target authorization required","remaining_gate":"Owner review and approval of target matrix, implementation/actual selected unit evidence NotRun."}
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of the explicit external SQL0-Q0 read compatibility branch using already approved exact SQL0 owner path; P055 GraphQL, P056 SPARQL and P057 Cypher remaining actual frontends/graph providers and neutral lowering not selected or qualified."}
r213_owner_approved_scope: "G1-V embedded host only; Platform and Storage API direct normal edges; runtime evidence separately recorded"
r213_prior_document_sha256: "b3d54ae387bd6e1ff782a3c370fed902c2c455689d2d943ef851ce89b8cc042b"
r221_integrated_host_review: {"join_document":"14b7c99bbb9f7e47182cea1c8e02503431810f4db58a770fffdae414b650e4ab","k1_document":"0f9a55d1414411d1e375cd7932d8fa1c65a6c92c9edd7ec14db80cbf732789f9","scope":"Prior body and both selected owner clauses preserved; reciprocal mixed host selection refused; local fixture evidence distinct from CI/production."}
---

# Ownership

This file owns the future manifest at `examples/embedded/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: No-network cold create and restart sample: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md)

# Does not own

This file does not own crate implementation, runtime qualification, release credentials, production data or a new database authority. It cannot declare a dependency on private implementation just to make a demonstration or harness pass.

# Invariants

- Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.
- Qualify the narrow profile of this target; never enable the whole workspace or change defaults to make a sample, benchmark or SDK build. Exclude unsupported target cells with a reason.
- Preserve the existing path and separate source, dependency and runtime evidence.

# Integration

```text
reviewed examples/embedded target + profile activation
   ↓
examples/embedded/Cargo.toml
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

**Proposed, NotRun:** TARGET-EXAMPLES-EMBEDDED-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: No-network cold create and restart sample: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. TARGET-EXAMPLES-EMBEDDED-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-EXAMPLES-EMBEDDED-03: compare independent target evidence after an altered lock or profile; invalidate only the affected tuple. No executable source or manifest is included by this revision.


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
| REQ-CF305B28221F4C82F4EE-074848E0F6 | 1 | requirement_group |
| REQ-CF305B28221F4C82F4EE-DEB313FDFD | 5 | requirement_group |
| REQ-CF305B28221F4C82F4EE-5D5D127903 | 9 | requirement_group |
| REQ-CF305B28221F4C82F4EE-115803FCBB | 15 | requirement_group |
| REQ-CF305B28221F4C82F4EE-BF4BC8F06B | 35 | requirement_group |
| REQ-CF305B28221F4C82F4EE-8105E7E390 | 39 | requirement_group |
| REQ-CF305B28221F4C82F4EE-6B83857F5C | 43 | requirement_group |
| TEST-CF305B28221F4C82F4EE-DFAA566E25 | 47 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Planned single reviewed embedded demo target. Manifest must bind exact approved direct edges to public Core and selected host composition only after target-specific activation. Current archive contains design only; no approved exact non-crate edge list inferred.

Controlling and related design paths: [main.contract.md](src/main.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

### Normative behaviour and paired verification

**REQ-CF305B28221F4C82F4EE-R149-01.** MUST select the named synthetic target source/contract and freeze exact profile, target triple, lock, toolchain and dependency kinds. Minimum G1-V must not pull SQL/SDL, remote listener, concrete durable provider or unqualified extension via feature unification.

**TEST-CF305B28221F4C82F4EE-R149-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R149-01).** Inject optional storage-native or server normal/build dependency into the minimum embedded example target, even if independently approved in another profile. Graph admission refuses the unapproved edge/feature; separate future durable example cannot qualify baseline or rewrite defaults.

**REQ-CF305B28221F4C82F4EE-R149-02.** MUST separate artifact compilation/closure from lifecycle proof. No source means Blocked/NotRun; only executing the specified fixture with actual scoped identity/root and observed cleanup can qualify the example under that profile.

**TEST-CF305B28221F4C82F4EE-R149-02 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R149-02).** Inspect actual resolved graph for minimal synthetic demo; then after implemented, execute explicit volatile create/read/close/reopen. Missing source or unavailable profile yields transparent Blocked/Unsupported, not source fabrication, mock success or release.

### Applicability and open decisions

No runtime authorization, identity registration, data formats or durability ownership. Root Cargo/lock and P-SAFE govern build closure.

**Open before D4:** Non-crate target activation record including exact edges and feature selectors needs approval; no toolchain/source runtime test yet.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 155 — G1-V semantic reconciliation

### Named embedding target versus test harness

Keep examples/embedded/src/main.rs as a synthetic public-boundary candidate. Its selected dependencies cannot be inherited merely from the testkit owner ceiling. Record an independent target activation and exact direct edges for the example and each test harness, including feature and target selectors. A valid test-only edge is not permission for a packaged production or public example path. The G1-V evidence for fresh volatile open and absence of durable calls applies to the actual admitted boundary, not a persistent-mode sample or opaque test bypass.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [database.contract.md](../../crates/samueldb-testkit/src/database.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

**REQ-CF305B28221F4C82F4EE-R155-01.** MUST validate the example dependency selection separately from harness-specific activation; test-only edges may not leak into the public example by feature unification.

**TEST-CF305B28221F4C82F4EE-R155-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R155-01).** NotRun: compare example candidate graph without testkit against an altered selection pulling testkit through a dev-only shared feature; require separate cell refusal where test-only runtime reachability occurs.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact first host selection

Use explicit package identity `samueldb-example-embedded`, binary target `embedded`, and exact integration test-target names matching file stems. Select only existing `examples/embedded/src/main.rs` native binary (no unrelated example or SDK). Normal direct internal edges: core, registry, resource, error, transaction, storage-memory, types, numeric, model, schema, security. Dev edges: testkit, encoding, only for explicit integration targets in root G1-V cell register. Build edges: none. Every selected direct edge requests `g1-v` with defaults disabled. No new source paths: explicitly declare the existing numeric_roundtrip, database_lifecycle, isolation, transaction_atomicity and resource_isolation integration source paths as test targets from this manifest; if actual Cargo target selection is impossible, block rather than invent a workspace restructuring. Host constructs the memory provider and uses reusable transaction-owned adapter via public Core EnginePort associated roles and current registry approval; no engine logic or hidden access to transaction/storage-private mutation. Its normal build never imports testkit. Independent dev target tests reuse the same public adapter with test-only observational hooks, without new product route.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [main.contract.md](src/main.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [engine.contract.md](../../crates/samueldb-storage-memory/src/engine.contract.md) · [numeric_roundtrip.contract.md](../../tests/integration/numeric_roundtrip.contract.md) · [database_lifecycle.contract.md](../../tests/integration/database_lifecycle.contract.md) · [isolation.contract.md](../../tests/integration/isolation.contract.md) · [transaction_atomicity.contract.md](../../tests/integration/transaction_atomicity.contract.md) · [resource_isolation.contract.md](../../tests/integration/resource_isolation.contract.md).

**REQ-CF305B28221F4C82F4EE-R156-01.** MUST select only exact host normal package edges and separate test-only direct dependencies and test targets.

**TEST-CF305B28221F4C82F4EE-R156-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R156-01).** NotRun: inspect host normal and verification cells; introduce testkit into normal closure or select an unrelated integration target, assert refusal before evidence execution.

**REQ-CF305B28221F4C82F4EE-R156-02.** MUST consume the same transaction-owned public volatile EnginePort implementation with injected memory provider in both host and verification targets.

**TEST-CF305B28221F4C82F4EE-R156-02 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R156-02).** NotRun: compare embedding and lifecycle test admission with two isolated memory instances using the same adapter type; assert same typed scope behavior and no direct private storage mutation path.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

### Exact test-target path reconciliation

The explicit integration test declarations for the existing embedded package use paths relative to examples/embedded: `../../tests/integration/numeric_roundtrip.rs`, `../../tests/integration/database_lifecycle.rs`, `../../tests/integration/isolation.rs`, `../../tests/integration/transaction_atomicity.rs`, `../../tests/integration/resource_isolation.rs`. Their normalized repository paths match existing source companions exactly. Target names remain corresponding file stems; select only the g1-v test branches, no unrelated target auto-discovery. Actual Cargo acceptance of those relative paths, source availability, concrete module linkage and target cells require future verification; no claim that the paths were compiled. For N10 record optional rounding Unsupported plus actual refusal witness, never positive rounding qualification.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [416-r085-first-implementation-handoff.md](../../docs/implementation/416-r085-first-implementation-handoff.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [numeric_roundtrip.contract.md](../../tests/integration/numeric_roundtrip.contract.md) · [database_lifecycle.contract.md](../../tests/integration/database_lifecycle.contract.md) · [isolation.contract.md](../../tests/integration/isolation.contract.md) · [transaction_atomicity.contract.md](../../tests/integration/transaction_atomicity.contract.md) · [resource_isolation.contract.md](../../tests/integration/resource_isolation.contract.md).

**REQ-CF305B28221F4C82F4EE-R157-01.** MUST reconcile resolved test target source paths against all five registered exact source companions and refuse any path mismatch or unsupported-profile branch selected by default.

**TEST-CF305B28221F4C82F4EE-R157-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R157-01).** NotRun: replace one explicit relative isolation test path with an alternative same-stem file and select optional durable branch; assert both exact-path mismatch and profile widening independently block qualification.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Keep current embedded G1-V host target unchanged. D1C host candidate must identify exact existing source/companion target(s), target kinds and qualified normal/dev/build imports in a separate cell, with crash fixtures enabled only after review. Decide whether same package under explicit profile or another existing target is appropriate through the root graph owner; this revision does not select edges or features.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [70-d1c-typed-embedded-profile.md](../../docs/implementation/70-d1c-typed-embedded-profile.md) · [75-d1c-implementation-gates.md](../../docs/implementation/75-d1c-implementation-gates.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

**REQ-CF305B28221F4C82F4EE-R159-01.** MUST prohibit a durable run from qualifying through the current G1-V host graph or undocumented target selection.

**TEST-CF305B28221F4C82F4EE-R159-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R159-01).** Proposed NotRun: attempt a mode-2 host request with only G1-V evidence, then supply a separately scoped candidate lacking an actual crash target; both remain blocked and G1-V verification is unchanged.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

The proposed D1C-ID1 feature is `d1c-id1` (defaults off) for each selected owner and host. Native build host and target are x86_64-unknown-linux-gnu, edition 2021 and resolver 2 as the existing first-cell basis; proposed compiler version 1.89.0 for the safe File::try_lock API boundary, not a qualified toolchain. Actual compiler digest, std/target/linker identities, lock and selected unit evidence remain NotRun. Isolate invocations from `g1-v`: never enable both profile features or all-features, no unreviewed external packages, toolchain/lock/linker/build inputs, proc macros, build scripts, FFI, or default features. The exact internal normal/test graph below is a complete candidate internal selection, not a complete qualified Cargo closure. SHA-256 required by the ID1 canonical request digest has no selected external safe implementation package yet; hold external integrity dependency selection and activation until exact owner package, source identity, Safe Rust dependency closure and independent algorithm vectors are reviewed. Do not implement bespoke cryptography or assume provider qualification. G1-V zero external selection is unchanged. Exact selected normal and test closures are independently checked. A clean fresh mode-3 candidate only; mode 1 remains golden-only and mode 2 retains all bytes and fixture meanings. No implicit conversion or fallback. G1-V exact graph and its prior fixture declarations remain unchanged.

Host package `samueldb-example-embedded`, binary target `embedded`, existing `examples/embedded/src/main.rs`; owner libraries use their existing `src/lib.rs` and package names. Explicit integration target stems: numeric_roundtrip, database_lifecycle, isolation, transaction_atomicity, resource_isolation, crash_recovery, transaction_boundaries. The five previously declared G1-V integration targets are reused by identity (not declared twice); their durable branches must explicitly select the durable profile and corresponding test obligations. crash_recovery and transaction_boundaries are D1C-ID1-only in this selected graph. Disable auto-discovery; explicit invocations select exact named targets, not all-targets. Shared target declarations cannot require both profile features; feature-specific branches and independent exact invocation registers distinguish the cells. If the actual Cargo selection or conditional import graph does not achieve this without broadening prior profile, block.

Normal exact edges: core, registry, resource, error, transaction, storage-native, types, numeric, model, schema, security, storage-api, wal, checkpoint, recovery, composition, platform. Dev only: testkit, encoding. No build edges. Host edge obligations: Core/registry/resource/error provide scope, provider selection, budgets and typed refusal; types/numeric/model/schema/security provide the existing typed synthetic application boundary; storage-native/storage-api/platform provide public factory, physical role contracts and provider qualification; WAL/checkpoint/recovery/transaction provide the separately owned adapter construction and replay/commit assembly; composition provides reusable abstract plan/assembly. Public host owns selecting native factory, binding approved platform/provider scope and existing owner interfaces, injecting WAL/checkpoint/recovery/transaction factory through Core and composition’s abstract ports; it must not implement or call private mutation/recovery authority. Test harness imports stay dev-only. The exact source paths for the seven named integration targets are tests/integration/<stem>.rs and corresponding companions. The G1-V target register remains separate and unchanged.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [416-r085-first-implementation-handoff.md](../../docs/implementation/416-r085-first-implementation-handoff.md) · [75-d1c-implementation-gates.md](../../docs/implementation/75-d1c-implementation-gates.md) · [numeric_roundtrip.contract.md](../../tests/integration/numeric_roundtrip.contract.md) · [database_lifecycle.contract.md](../../tests/integration/database_lifecycle.contract.md) · [isolation.contract.md](../../tests/integration/isolation.contract.md) · [transaction_atomicity.contract.md](../../tests/integration/transaction_atomicity.contract.md) · [resource_isolation.contract.md](../../tests/integration/resource_isolation.contract.md) · [crash_recovery.contract.md](../../tests/integration/crash_recovery.contract.md) · [transaction_boundaries.contract.md](../../tests/integration/transaction_boundaries.contract.md).

**REQ-CF305B28221F4C82F4EE-R160-01.** MUST select exactly one native profile per host invocation, use one target declaration per shared identity and bind each test result to the actual selected cell.

**TEST-CF305B28221F4C82F4EE-R160-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R160-01).** Proposed NotRun: select both profile features or omit crash_recovery from the proposed durable verification target set; refuse the affected cell with no alteration of the five target G1-V register.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

### Corrected ID1 pinned design toolchain
Rust 1.89.0 was only the minimum availability of safe File::try_lock, not compatible with the actual selected dependency's declared rust-version 1.97. For this distinct mode3 cell, select rustc 1.97.1 (8bab26f4f 2026-07-14; official 2026-07-16 patch fixes a 1.97.0 LLVM miscompilation), native x86_64-unknown-linux-gnu build host and target, SamuelDB's own edition 2021 and resolver 2 unchanged; the external crate uses edition 2024. No change to G1-V or earlier profile build basis. Verify exact runtime toolchain and locked units before execution; no compiler is installed or invoked in this review. Primary [release note](https://blog.rust-lang.org/2026/07/16/Rust-1.97.1/) and [release manifest](https://static.rust-lang.org/dist/channel-rust-1.97.1.toml) document the chosen candidate.
No new direct external dependency in host; encoding owns it. Keep host dev-only testkit and encoding, no G1-V change. Actual selected target/feature/lock remains NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-encoding/Cargo.toml.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

Propose optional normal Query edge only for q0-reference host cell, reusing base G1-V host dependencies and target; Query does not appear in existing G1-V, D1C-ID1, archive-id1 or defaults. Reject activation against any nonvolatile selection. No test or binary added.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [main.contract.md](src/main.contract.md).

**REQ-CF305B28221F4C82F4EE-R164-01.** The existing example MUST keep the new Query dependency scoped to explicit G1-V-Q0 opt-in and must not silently choose a volatile store for other requested profiles.

**TEST-CF305B28221F4C82F4EE-R164-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R164-01).** NotRun: select durable mode and q0-reference together; no host read setup and no unrelated existing build cell changes.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 165 — Parallel owner-contract reconciliation

Q0 host contract: use existing `embedded` target, base G1-V pipeline plus the exact allowed Query edge. Resolve requested Q0 before opening the database: no q0-reference combined with d1c-id1 or archive-id1; unsupported requests do not route to existing g1-v automatically. One host checked Read per demonstration with the exact volatile adapter and local grant. Identify source path, invoking feature, exact dependency kinds, prior typed carrier ownership and negative compile cases in acceptance. Build evidence NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md).

**REQ-CF305B28221F4C82F4EE-R165-01.** The example manifest MUST opt into Query only for the Q0 volatile host cell, without default, durable or runtime testkit activation.

**TEST-CF305B28221F4C82F4EE-R165-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R165-01).** NotRun: compare host target unit selection for Q0 versus independently selected mode3; inject all-features union and reject as unqualified.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 166 — Architecture and owner boundary reconciliation

Keep existing embedded target and planned exact normal edge to Query only for explicit q0-reference activation. Existing Core/Transaction host edges forward approved features without additional normal/test/build dependencies. No externally published binary, no all-features union or durable fallback.

Controlling design references: [main.contract.md](src/main.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-core/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-transaction/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md).

**REQ-CF305B28221F4C82F4EE-R166-01.** Embedded cell MUST opt into Query only in the exact trusted volatile host composition.

**TEST-CF305B28221F4C82F4EE-R166-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R166-01).** NotRun: Inspect normal host edge enabled only for q0-reference; run negative mode3/archive plus Q0 union and reject during capability admission.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Use existing embedded target and existing optional normal Query edge. Separate host selector sql0-q0 implies host q0-reference (prior q0-read-extension path) and query/sql0-q0, no extra dependencies. No durable/mode3/archive/SDL simultaneous choice; fail before provider opening. Use existing isolation integration target under SQL0-Q0 for separate conformance and existing resource_isolation for unchanged Q0 accounting checks with SQL parsing admission. Verification uses prior dev-only roles; no installed/runtime product claim or new directory.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md).

**REQ-CF305B28221F4C82F4EE-R168-01.** Host MUST explicitly opt into one eligible local SQL0-Q0 cell, refusing contradictory requested features before provider or parser work.

**TEST-CF305B28221F4C82F4EE-R168-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R168-01).** NotRun: request host sql0-q0 with durable selection or default Q0 only then supply SQL. First refuses before open; second has no configured SQL entry; exact qualified candidate uses original local Read.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Use existing samueldb-example-embedded target. Optional host sdl0-q0 forwards host q0-reference, query/sdl0-q0 and optional normal SDL/sdl0-q0. Pass inferred neutral output returned by SDL (no direct language-api import/edge). Refuse mixed SQL/SDL, durable/archive or nonincident host invocation before opening provider or parser. Use existing sdl_conformance integration source as dedicated SDL-Q0 verification target, with previously selected testkit/encoding dev edges; Q0 isolation/resource targets may verify unchanged gate under SDL. No new files, dependencies beyond stated optional edge or target executable.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [105-sdl-foundation-and-workspace.md](../../docs/implementation/105-sdl-foundation-and-workspace.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [sdl_conformance.contract.md](../../tests/integration/sdl_conformance.contract.md).

**REQ-CF305B28221F4C82F4EE-R169-01.** The host MUST preserve disjoint scoped activation and route exactly one read through the existing owner-checked Q0 transfer, using separate conformance observation.

**TEST-CF305B28221F4C82F4EE-R169-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R169-01).** NotRun: assess host graphs and execute only explicitly SDL-Q0 named conformance branch under host opt-in; refusal controls never enter parser or scan for mixed variant.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Use existing embedded target under separate default-off sqlj1-local, forwards g1-v and q0-reference host bridge, query/sqlj1-local, Transaction/j1-read-extension, and existing Core/q0-read-extension. No SQL0-Q0/SDL-Q0/durable/archive/all-features mixed host. Preserve inferred typed authority and original Read end, not two host commands. Independent join verification opts into the existing model_interoperability integration target, with isolation/resource checks using existing tests and dev roles. Actual test and compilation remain NotRun; no extra dev or external edge.

Controlling design references: [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [104-sqlj1-goldens-and-qualification.md](../../docs/implementation/104-sqlj1-goldens-and-qualification.md) · [model_interoperability.contract.md](../../tests/integration/model_interoperability.contract.md).

**REQ-CF305B28221F4C82F4EE-R170-01.** The host MUST isolate sqlj1-local selection, use the same externally owned Read exactly once for each joined request, and run join-only acceptance through the designated existing test without default activation.

**TEST-CF305B28221F4C82F4EE-R170-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R170-01).** NotRun: mixed SDL and join requested; reject before open. Local join demonstration authorizes both role descriptors at one cut and closes that original host read once after the query.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Host default-off agg0-global forwards existing q0-reference and query/agg0-global only via the existing optional normal Query edge, selecting the prior Q0 bridge. No combination with SQL/SDL/join/durable/archive qualifiers; no unsupported fallback. Existing embedded example and explicit numeric_roundtrip, isolation, resource_isolation and database_lifecycle test paths provide scoped verification only, reusing prior testkit/encoding dev roles. No source/test file or new Cargo target beyond the named existing ones.

Controlling design references: [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [numeric_roundtrip.contract.md](../../tests/integration/numeric_roundtrip.contract.md) · [resource_isolation.contract.md](../../tests/integration/resource_isolation.contract.md).

**REQ-CF305B28221F4C82F4EE-R171-01.** The existing host MUST activate the typed aggregate scope only on its explicit local opt-in and run exactness and authoritatively complete read verification on existing scoped target paths.

**TEST-CF305B28221F4C82F4EE-R171-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R171-01).** NotRun: compare Q0-only with aggregate branch on same replay seed; Q0 has no aggregate call and mixed archive refuses before open or analysis.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

The existing embedded target optionally selects agg0-grouped plus the prior q0-reference local bridge, with same existing normal Query edge. No group/global mixed candidate, SQL/SDL, join or mode3/archive union, and no substitute provider. Use existing numeric_roundtrip, resource_isolation and isolation targets for distinct group fixtures; no added target files/dev edge and no rebuild or runtime evidence claim.

Controlling design references: [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [resource_isolation.contract.md](../../tests/integration/resource_isolation.contract.md).

**REQ-CF305B28221F4C82F4EE-R172-01.** The grouped host MUST run only under the explicit typed local GROUP0 selection and reuse the one original read/transfer owner.

**TEST-CF305B28221F4C82F4EE-R172-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R172-01).** NotRun: request both native reducer variants and a durable host; reject before provider. Positive group fixture uses one original Q0 read and existing test sources with the named selector.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 189 — Proposed Q0-ORDER1 typed scope and host handoff

The candidate uses the existing embedded target and existing optional G1-V-Q0 Query edge, with separately proposed q0-order1 selection forwarding to its Query counterpart. Do not introduce a second executable, test package or new dependency. No durable/archive/SQL/SDL/aggregate selector combination or downgrade. Keep all default and earlier feature scopes unchanged. Actual manifest and effective unit graph unverified.

Controlling design references: [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [main.contract.md](src/main.contract.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-CF305B28221F4C82F4EE-R189-01.** Host design MUST forward only the separately selected local ordered cell and reject unsupported combinations before source effects.

**TEST-CF305B28221F4C82F4EE-R189-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R189-01).** O-29: request ordered feature with durable mode or GROUP0; refuse before opening database rather than silently select volatile Q0.


## Revision 194 — Scoped design closure

Proposed default-off sdl-k1-local on the existing embedded example target forwards host g1-v and existing q0-reference owner bridge, Core k1-read-extension, Transaction k1-read-extension, Query sdl-k1-local and optional SDL sdl-k1-local over the existing approved optional SDL normal edge. No direct language-api import/edge from the host (inferred neutral return only). Use the same source path and inherited G1-V dependency roles. This host is not a new executable, provider or test package; select only this named local cell, no baseline SQL0-Q0/SDL0-Q0/ORDER1/J1/aggregate/durable or all-features combined semantic claim. For this fixture route already-authorized borrowed Read and exact selected namespace through checked point bridge, no private owner handles or fallback. Test entry selection must be explicitly gated by exact feature and target using the existing sdl_conformance integration source; earlier selected branches remain unchanged. Actual Cargo manifest, resolved unit selection, build and evidence NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [138-sdl-k1-exact-key-value-lookup.md](../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [Cargo.toml.contract.md](../../crates/samueldb-core/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-transaction/Cargo.toml.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [sdl_conformance.contract.md](../../tests/integration/sdl_conformance.contract.md).

**REQ-CF305B28221F4C82F4EE-R194-01.** The host composition MUST forward only the separately selected SDL-K1 local cell through existing package paths and not introduce any new direct normal or dev edge.

**TEST-CF305B28221F4C82F4EE-R194-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R194-01).** K1-H1: compare exact source/edge selection in proposed host graphs; baseline embedded and sdl0-q0 remain unchanged; K1 forwarded selectors must agree. Present K1 request under baseline or conflicting selector; refuse before parser/owner read and zero provider acquisition.

**Design handoff disposition:** SDL-K1 local scoped design candidate; existing G1-V paths remain unchanged.

**Remaining gate:** Owner approval of complete separate SDL-K1-local design scope; actual implementation, resolved build graph and runtime remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Candidate design closure

Additional verification-only target declaration proposal (not active) under inherited exact G1-V, D1C-ID1, Q0 and Q0-ORDER1 host graphs. No new host normal/dev/build dependencies, no new Rust path; every row is an existing companion and would be explicitly declared once with a matching required profile and selected test name. Keep current 5/7/shared target registers and independent SDL/K1/SQL/aggregation targets unchanged; qualified earlier cells do not automatically run these new tests. For g1-v branches ensure actual invocation selects exact selector and excludes any inherited broader selector even where higher selectors imply g1-v: compare resolved feature graph against original cell, not mere Cargo required-features subset. Test-only dependencies remain existing testkit/encoding; zero build. No auto-discovery/all-targets, no separate workspace package for these tests. The new target source-role delta in each named cell is only the exact target path shown; all selected owner-library source contracts unchanged per existing root design. Do not compile new owner modules to satisfy a test.

| Required named selector | Exact test stem | Exact source path relative to examples/embedded |
|---|---|---|
| g1-v | schema_versions | ../../tests/compatibility/schema_versions.rs |
| g1-v | authorization | ../../tests/security/authorization.rs |
| g1-v | tenant_isolation | ../../tests/security/tenant_isolation.rs |
| g1-v | malformed_inputs | ../../tests/security/malformed_inputs.rs |
| d1c-id1 | storage_formats | ../../tests/compatibility/storage_formats.rs |
| d1c-id1 | process_crash | ../../tests/fault/process_crash.rs |
| d1c-id1 | storage_failure | ../../tests/fault/storage_failure.rs |
| q0-reference | live_authorization | ../../tests/fault/live_authorization.rs |
| q0-reference | security_isolation | ../../tests/integration/security_isolation.rs |
| q0-order1 | composition_profiles | ../../tests/integration/composition_profiles.rs |

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [schema_versions.contract.md](../../tests/compatibility/schema_versions.contract.md) · [authorization.contract.md](../../tests/security/authorization.contract.md) · [tenant_isolation.contract.md](../../tests/security/tenant_isolation.contract.md) · [malformed_inputs.contract.md](../../tests/security/malformed_inputs.contract.md) · [storage_formats.contract.md](../../tests/compatibility/storage_formats.contract.md) · [process_crash.contract.md](../../tests/fault/process_crash.contract.md) · [storage_failure.contract.md](../../tests/fault/storage_failure.contract.md) · [live_authorization.contract.md](../../tests/fault/live_authorization.contract.md) · [security_isolation.contract.md](../../tests/integration/security_isolation.contract.md) · [composition_profiles.contract.md](../../tests/integration/composition_profiles.contract.md).

**REQ-CF305B28221F4C82F4EE-R195-01.** The host MUST admit only exact new verification test targets under the named existing owner scope, preserve old target graphs, and refuse extra dependency, library source role, cross-profile or target drift.

**TEST-CF305B28221F4C82F4EE-R195-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R195-01).** NotRun: resolve separate g1-v, d1c-id1, q0-reference and q0-order1 selected cells; require new explicit target path/stem exact and same prior owner unit role list, then select wrong mode or add unrelated renderer/transport edge and reject qualification. Prior tests remain independent; actual target/graph evidence still NotRun.

**Design handoff disposition:** Proposed design declaration only, existing owner scopes retained; exact new verification target authorization required.

**Remaining gate:** Owner review and approval of target matrix, implementation/actual selected unit evidence NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 197 — Candidate design closure

Declare sole additional exact selected G1-V test target kv_cas_and_pinned_range at ../../tests/integration/kv_cas_and_pinned_range.rs, only under separate same approved g1-v host ordinary graph and dev testkit/encoding. No new normal/dev/build edges, no unrelated test auto-discovery or feature unions. Prior target declarations stay unchanged.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [kv_cas_and_pinned_range.contract.md](../../tests/integration/kv_cas_and_pinned_range.contract.md).

**REQ-CF305B28221F4C82F4EE-R197-01.** Embedded manifest MUST admit this exact existing test path under only selected local g1-v branch.

**TEST-CF305B28221F4C82F4EE-R197-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R197-01).** NotRun: select kv_cas_and_pinned_range exact target, require resolved ../../tests/integration/kv_cas_and_pinned_range.rs and original host graph; reject duplicate path or activation under other mode.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** P051/P194 CAS conditional write, KV-RANGE1 reverse/portable/restart/remote token and durable result remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

Existing samueldb-example-embedded manifest under its already approved sql0-q0 selector, default off, inherits original G1-V-Q0 graph plus six SQL0 parser roles; exact named verification target external_read_language_profiles at ../../tests/integration/external_read_language_profiles.rs (from examples/embedded), required sql0-q0, invocation scoped exclusively to that existing SQL0-Q0 graph (no all-features, dialect union, new provider or new dev edges). Existing normal host→Query exact optional edge, Transaction/Core read extensions and prior dev-only Testkit/Encoding unchanged; 144 inherited library roles incl existing verification-only Testkit +21 Query roles + actual one test source =166. x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.
This explicit test-target fragment adds only existing external_read_language_profiles.rs SQL0-Q0 branch; no P055/P056/P057 activation or change to other target manifests. Only execute when exact original sql0-q0 selected units match; other features rejected.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [external_read_language_profiles.contract.md](../../tests/integration/external_read_language_profiles.contract.md) · [98-sql0-binding-and-exact-predicates.md](../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md).

**REQ-CF305B28221F4C82F4EE-R197-02.** Verification declaration MUST bind exact existing external-read test path to already-approved SQL0-Q0 host graph, with no additional normal/dev/build dependencies or mixed dialect.

**TEST-CF305B28221F4C82F4EE-R197-02 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R197-02).** EL0-05 compare exact selected test and source roles; other language selector or provider rejects. Actual cargo check/test NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of the explicit external SQL0-Q0 read compatibility branch using already approved exact SQL0 owner path; P055 GraphQL, P056 SPARQL and P057 Cypher remaining actual frontends/graph providers and neutral lowering not selected or qualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 213 — Owner-approved embedded host edge clarification

Owner-approved direct normal host-only addition to the R156 graph (no other edge expansion): `samueldb-platform` and `samueldb-storage-api`, both local optional path dependencies with defaults disabled and enabled only by `g1-v` plus the corresponding owner feature. Actual host must use Platform's qualified `VolatileMemoryProvider` and Storage API's `BoundG1vEncoder` directly as the typed Transaction adapter bootstrap requires; no undocumented re-export or direct storage mutation. The full normal list is core, registry, resource, error, transaction, storage-memory, types, numeric, model, schema, security, platform, storage-api. Keep dev-only Testkit and Encoding and zero build edges; no additional graph, Q0, SDL, SQL, durable, protected or network activation.

Select the sole named binary `embedded` at `src/main.rs` only with required feature `g1-v`. Explicit test names and paths remain exactly numeric_roundtrip, database_lifecycle, isolation, transaction_atomicity, resource_isolation under `../../tests/integration/<name>.rs`, each required `g1-v`. Disable automatic binaries/examples/tests/benches and build script; no default feature or host default-member status. Source and candidate manifest are included in this local implementation scope; record actual run/lock evidence separately from this D0 documentary contract. The explicit LV5 and N10 blockers and independent hosted CI-1 activation are not lifted by graph approval.

**REQ-CF305B28221F4C82F4EE-R213-01.** MUST enforce the exact reviewed host-only direct-edge/feature/target boundary and preserve all earlier independent designs.

**TEST-CF305B28221F4C82F4EE-R213-01 (separate local evidence; documentary NotRun).** Check actual Cargo locked manifest/resolve and target inventory for 13 normal edges, two dev-only edges, one binary plus five explicitly named tests. Explicit selected `cargo run -p samueldb-example-embedded --bin embedded --no-default-features --features g1-v --offline --locked` must execute the real local typed host. Without `g1-v` the named binary is unavailable before execution. Verify no runtime Testkit or additional optional profile; actual observations are recorded in a separate local register.


## Revision 216 — approved static local Q0 owner integration candidate

Host manifest owns only selection of the existing embedded executable and explicitly named verification targets. On the owner-approved static Q0 branch, `q0-reference` enables `g1-v`, forwards existing Core and Transaction `q0-read-extension` selections, and enables the optional Query dependency with `q0-reference`. Baseline and default do not enable that edge. Exactly the planned `security_isolation` and `live_authorization` source paths are admitted as named tests with required feature q0-reference. Preserve the original five G1-V targets and dev-only Testkit/Encoding. No new package, normal edge beyond host→Query, build script, external dependency, parser, durable, network or remote runtime authority.

**REQ-CF305B28221F4C82F4EE-R216-01.** MUST Keep new Q0 host selection separate and preserve exact normal and verification graph.

**TEST-CF305B28221F4C82F4EE-R216-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R216-01).** Check named local graph and tests; runtime status retained separately.

**Independent local execution evidence (Pass, scoped to actual named checks only):** Actual locked offline x86_64-unknown-linux-gnu Rust/Cargo 1.97.1 host graph and tests: normal depth-one cargo tree resolves 13 direct host owners for G1-V; q0-reference resolves exactly those 13 plus Query, no other direct owner. Both planned Q0 test targets compiled and 10 tests passed (5 security, 5 live); G1-V host 11 prior named tests passed. Selected Q0 all-targets Clippy with -D warnings passed. Existing broader mode unions and hosted CI remain NotRun.


## Revision 218 — local SQL0-Q0 implementation candidate

Host selection remains default-off. `sql0-q0 = ["q0-reference", "samueldb-query/sql0-q0"]` selects the existing host binary and existing seven integration/fault targets; the isolation target additionally compiles its SQL0 tests. No new dependency, target, package, provider, runtime mode or R197 external-read target is added.

**REQ-CF305B28221F4C82F4EE-R218-01.** MUST preserve the exact R168 local bridge and original independent header scope.

**TEST-CF305B28221F4C82F4EE-R218-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R218-01).** Use locked offline native x86_64 Cargo, inspect selected graph, and run the existing isolation target and embedded binary. Observe the exactly selected SQL0 fixture and unchanged prior G1-V/Q0 modes. No hosted CI or all-features qualification.

**Independent local evidence (Pass, exact named checks only):** locked offline x86_64-unknown-linux-gnu direct normal depth-one tree has 13 edges for ordinary G1-V and identical 14 edges each for Q0 and SQL0-Q0. Existing isolation target returns 2 passed in each earlier mode and 5 passed in SQL0-Q0, including 3 new SQL tests. SQL0-Q0 all-target host Clippy -D warnings passed and existing embedded executable passed. These are local selected graph/source checks, not independent expanded compiler/link or hosted CI admission. R197 external-read remains NotRun.


## Revision 219 — Owner-approved SDL0 integration

**REQ-CF305B28221F4C82F4EE-R219-01.** The host opts in using sdl0-q0 only, forwards existing Q0 and Query selector and SDL optional edge. The originally declared sdl_conformance target is selected only in this profile; host never imports neutral directly. Mixed SQL0/SDL0 refuse compilation before opening provider or parser.

**TEST-CF305B28221F4C82F4EE-R219-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R219-01).** Check exact declared/observed graph and dedicated real SDL host conformance runs; compile-negative mixed selector.

Existing broad maturity and historical evidence remain unchanged.


## Revision 219 — approved exact typed global aggregate local candidate

Host selector `agg0-global = ["q0-reference", "samueldb-query/agg0-global"]` is default off, maps to the existing optional Query dependency, and preserves the seven existing integration/fault targets and binary. AGG0 uses the approved separate registered aggregate wrapper, not a SQL/SDL or ordinary projection frontend. A mixed SQL0-Q0/AGG0 host cell refuses compilation before any provider can open. No added dependency, package, target or data format.

**REQ-CF305B28221F4C82F4EE-R219-AGG-01.** MUST preserve original independently approved owner boundaries and establish exact local R171 behavior only.

**TEST-CF305B28221F4C82F4EE-R219-AGG-01 (NotRun; verifies REQ-CF305B28221F4C82F4EE-R219-AGG-01).** Actual locked offline aggregate selection, inspect direct edge and target inventory, reject mixed SQL0+AGG0, and run existing embedded and isolation gates. Broader hosted CI and unsupported profile claims remain NotRun.

**Local observed evidence (Pass, exact scoped checks):** native locked offline explicit agg0-global existing isolation target compiled and all 11 tests passed (9 new AGG0 + 2 earlier G1-V). Selected embedded binary executed and selected all-target host Clippy -D warnings passed. Mixed agg0-global,sql0-q0 compilation explicitly refused with the documented host guard. The independent final integrated graph/other profile/hosted CI checks are separate; no new target or dependency.


## Revision 220 — Separate native GROUP candidate

**REQ-CF305B28221F4C82F4EE-R220-GROUP-01.** Explicit agg0-grouped selects the prior Q0 plus same existing aggregation source; no global aggregate, language, or other ordered cell union. Existing isolation target qualifies the grouped case, no added graph edge.

**TEST-CF305B28221F4C82F4EE-R220-GROUP-01 (scoped executed evidence; full inherited acceptance remains NotRun; verifies REQ-CF305B28221F4C82F4EE-R220-GROUP-01).** Selected actual integration target and embedded main passed; final combined graph and mixed refusal independently verified in register.

Prior design and broad maturity remain unchanged.


## Revision 220 — Separate native ORDER candidate

**REQ-CF305B28221F4C82F4EE-R220-ORDER-01.** Explicit q0-order1 selects prior Q0 plus existing sort role. The already registered composition_profiles test path selects this profile only; no package, dev or normal edge change. All mixed mode selections refuse before host open.

**TEST-CF305B28221F4C82F4EE-R220-ORDER-01 (scoped executed evidence; full inherited acceptance remains NotRun; verifies REQ-CF305B28221F4C82F4EE-R220-ORDER-01).** Actual selected composition_profiles and embedded main passed; final combined exact compile graph independently captured.

Prior design and broad maturity remain unchanged.


## Revision 221 — actual local SQL-J1 selected host

**REQ-CF305B28221F4C82F4EE-R221-01.** The existing default-off embedded manifest MUST select sqlj1-local using the reviewed Query and existing Transaction join-read-extension edges only, preserving ordinary G1-V/Q0 and the five independently selected optional profile targets. All mixed optional profile host selections MUST refuse at compile time. The existing isolation target carries actual host qualification; no duplicate test target, new edge, provider, feature selection by raw runtime input or hosted workflow change.

**TEST-CF305B28221F4C82F4EE-R221-01 (Pass; verifies REQ-CF305B28221F4C82F4EE-R221-01; scoped synthetic local runtime only).** The selected embedded target compiled, ran, and passed the local isolation case group and Clippy. Prior source feature checks are separate; protected CI remains NotRun. Historical broader statuses remain unchanged.

## R221-K1 exact selected host

**REQ-CF305B28221F4C82F4EE-R221-K1-01.** The default-off sdl-k1-local selector may activate only existing selected edges, exact K1 Core/Transaction/Query/SDL features. Existing sdl_conformance target has inert shared sdl-conformance-fixture selector, activated by SDL0 or SDL-K1 without enabling either when selected alone. Mixed profile selections reject. No new package, dependency, target or production provider.

**TEST-CF305B28221F4C82F4EE-R221-K1-01 (NotRun for full acceptance).** Selected local execution and existing regressions recorded independently, no broader qualification or hosted CI claimed.


### Joint Rev221 host integration

SQL-J1 and SDL-K1 are independently selected synthetic profiles. The existing embedded manifest and main explicitly reject mixing any two optional profiles, including this pair; neither profile activates the other. The existing isolation and SDL conformance targets exercise their respective actual owner paths without adding a new target. Prior fixture semantics and separate hosted or production qualification gates remain intact.


## Revision 235 — Local workspace integration

Existing explicit embedded G1-V verification targets now include registered malformed_inputs, path ../../tests/security/malformed_inputs.rs, required feature g1-v. No new dependencies or default scope; existing exact owner decoder and inert Registry/Core negotiation fixture. Other tests and feature graphs preserved. Actual selected evidence in separate register. Production release and hosted CI remain separately held.

The same exact G1-V host manifest also selects schema_versions at ../../tests/compatibility/schema_versions.rs. The registered explicit test verifies actual multi-owner volatile relation layout/refusal; no additional dependency or default feature.


## Revision 236 — Selected local implementation

Added three exact previously approved independent G1-V test declarations: kv_cas_and_pinned_range, authorization, tenant_isolation. Existing owner and dev dependency graph unchanged. No default or mixed-feature admission added.

**REQ-CF305B28221F4C82F4EE-R236-01.** Preserve the original approved scoped owner path and fail closed outside its selected contract.

**TEST-CF305B28221F4C82F4EE-R236-01 (NotRun contractual register; verifies REQ-CF305B28221F4C82F4EE-R236-01).** Reproduce the exact selected and negative observations above against actual owners. Local execution evidence is recorded separately; this amendment makes no production/hosted readiness assertion.


## Revision 237 — Selected owner-scoped implementation

Two exact prior scoped G1V-Q0 existing-profile named tests: external_read_language_profiles required sql0-q0 and model_interoperability required sqlj1-local. No new dependency or unrelated profile feature, default remains off. Model interoperability source is separately contributed by Model verification owner, no duplicate registration.

**REQ-CF305B28221F4C82F4EE-R237-01.** Preserve the exact approved scope, ownership and fail-closed selector.

**TEST-CF305B28221F4C82F4EE-R237-01 (NotRun contract register; verifies REQ-CF305B28221F4C82F4EE-R237-01).** Reproduce the actual scoped positive and negative observations listed above; record separately collected local evidence without production or hosted readiness claims.


## Revision 238 — Proposed private D1C verification fixture (pending grouped approval)

Proposed pending grouped owner approval: exact approved R160 D1C host edges plus required first-party Catalog direct host-only correction (already transitive). D1C fixture marker and d1c-fixture-verify optional Testkit/d1c-recovery-fixture and Encoding/d1c-id1 selected only by explicit named private tests. No new D1C binary, existing embedded requires G1V. Replace Cargo unconditional dev edges with opt-in g1-v-verify adjunct for numeric_roundtrip, resource_isolation and malformed_inputs; ordinary g1-v and eight prior optional runtime graphs remain unchanged, those three test declarations explicitly require adjunct and regression invocation documented. Storage formats and failure test targets use the explicit D1C fixture adjunct and no separate public activation. Crash tests separately selected with d1c-crash-recovery-verify / d1c-process-crash-verify, shared private fixture source never runs twice under one selected cell. No new external dependency or whole-profile activation.

**REQ-CF305B28221F4C82F4EE-R238-01.** Preserve the exact scoped independent fixture and withheld public authority; no approval follows from tested draft.

**TEST-CF305B28221F4C82F4EE-R238-01 (NotRun contractual register; verifies REQ-CF305B28221F4C82F4EE-R238-01).** Reproduce the named selected actual owner/private observations and independent negative cases; separately record local draft tests. No production or hosted readiness follows.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.


## Revision 239 — Exact selected process verification forwarding

Existing d1c-process-crash-verify adjunct retains the exact R238 process-only target and private source attachment; forwards the fixture-only Native cut selector on the already declared Native dependency. No new normal, dev, build or member edge, no ordinary embedded executable eligibility. d1c-crash-recovery-verify remains separate and the previously rejected union remains refused.

**REQ-CF305B28221F4C82F4EE-R239-01.** Preserve the stated isolated original process verification boundaries and refuse unqualified runtime or receipt promotion.

**TEST-CF305B28221F4C82F4EE-R239-01 (NotRun in contract; actual local verification recorded separately).** Run each named target in exact independent selector, strict Clippy, normal D1C/off and volatile regression, and reject process/recovery union and unselected target.
