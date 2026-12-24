---
document_id: "SDB-DOC-16B2F81B489E861B2F30"
title: "Build contract: examples/distributed/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "examples/distributed/Cargo.toml"
contract_level: 4
design_path: "examples/distributed/Cargo.toml.contract.md"
implementation_path: "examples/distributed/Cargo.toml"
parent_contract: "Cargo.toml.contract.md"
parent_basis: "workspace activation"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-16B2F81B489E861B2F30-074848E0F6","REQ-16B2F81B489E861B2F30-DEB313FDFD","REQ-16B2F81B489E861B2F30-5D5D127903","REQ-16B2F81B489E861B2F30-115803FCBB","REQ-16B2F81B489E861B2F30-BF4BC8F06B","REQ-16B2F81B489E861B2F30-8105E7E390","REQ-16B2F81B489E861B2F30-6B83857F5C","REQ-16B2F81B489E861B2F30-R154-01","REQ-16B2F81B489E861B2F30-R154-02","REQ-16B2F81B489E861B2F30-R197-01"]
test_ids: ["TEST-16B2F81B489E861B2F30-DFAA566E25","TEST-16B2F81B489E861B2F30-R154-01","TEST-16B2F81B489E861B2F30-R154-02","TEST-16B2F81B489E861B2F30-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "94c2153502d6d6850a24916fbb5e66895d735411336675888065c02de97951aa"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0095f9c0ff9fa1a153e92ab6d26e9ad330e51ab00fa7dfd303d70e234945a3d3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-16B2F81B489E861B2F30-074848E0F6","REQ-16B2F81B489E861B2F30-DEB313FDFD"],"requirements":["REQ-16B2F81B489E861B2F30-5D5D127903","REQ-16B2F81B489E861B2F30-115803FCBB"],"dependency":["REQ-16B2F81B489E861B2F30-074848E0F6","REQ-16B2F81B489E861B2F30-DEB313FDFD"],"failure":["REQ-16B2F81B489E861B2F30-8105E7E390","REQ-16B2F81B489E861B2F30-6B83857F5C"],"verification":["TEST-16B2F81B489E861B2F30-DFAA566E25"]}}
paired_requirement_tests: [{"requirement":"REQ-16B2F81B489E861B2F30-R154-01","test":"TEST-16B2F81B489E861B2F30-R154-01","status":"NotRun"},{"requirement":"REQ-16B2F81B489E861B2F30-R154-02","test":"TEST-16B2F81B489E861B2F30-R154-02","status":"NotRun"},{"requirement":"REQ-16B2F81B489E861B2F30-R197-01","test":"TEST-16B2F81B489E861B2F30-R197-01","status":"NotRun"}]
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of new isolated example target and explicit one approved DT1-LEDGER0 direct edge only. True distributed consensus, storage durability and strong-read authorization remain outside."}
---

# Ownership

This file owns the future manifest at `examples/distributed/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Synthetic multi-node consensus and read mode example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md)

# Does not own

This file does not own crate implementation, runtime qualification, release credentials, production data or a new database authority. It cannot declare a dependency on private implementation just to make a demonstration or harness pass.

# Invariants

- Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.
- Qualify the narrow profile of this target; never enable the whole workspace or change defaults to make a sample, benchmark or SDK build. Exclude unsupported target cells with a reason.
- Preserve the existing path and separate source, dependency and runtime evidence.

# Integration

```text
reviewed examples/distributed target + profile activation
   ↓
examples/distributed/Cargo.toml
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

**Proposed, NotRun:** TARGET-EXAMPLES-DISTRIBUTED-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Synthetic multi-node consensus and read mode example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. TARGET-EXAMPLES-DISTRIBUTED-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-EXAMPLES-DISTRIBUTED-03: compare independent target evidence after an altered lock or profile; invalidate only the affected tuple. No executable source or manifest is included by this revision.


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
| REQ-16B2F81B489E861B2F30-074848E0F6 | 1 | requirement_group |
| REQ-16B2F81B489E861B2F30-DEB313FDFD | 5 | requirement_group |
| REQ-16B2F81B489E861B2F30-5D5D127903 | 9 | requirement_group |
| REQ-16B2F81B489E861B2F30-115803FCBB | 15 | requirement_group |
| REQ-16B2F81B489E861B2F30-BF4BC8F06B | 35 | requirement_group |
| REQ-16B2F81B489E861B2F30-8105E7E390 | 39 | requirement_group |
| REQ-16B2F81B489E861B2F30-6B83857F5C | 43 | requirement_group |
| TEST-16B2F81B489E861B2F30-DFAA566E25 | 47 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [Cargo.toml.contract.md](../../Cargo.toml.contract.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–5, Ownership; L4: This file owns the future manifest at `examples/distributed/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Synthetic multi-node consensus and read mode example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md); existing IDs REQ-16B2F81B489E861B2F30-074848E0F6, REQ-16B2F81B489E861B2F30-DEB313FDFD | Review applicability and completeness |
| Required behaviour | L10–15, Invariants; L12: - Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.; existing IDs REQ-16B2F81B489E861B2F30-5D5D127903, REQ-16B2F81B489E861B2F30-115803FCBB | Review applicability and completeness |
| Ownership/dependency | L2–5, Ownership; L4: This file owns the future manifest at `examples/distributed/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Synthetic multi-node consensus and read mode example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. Design only. [main.contract.md](src/main.contract.md); existing IDs REQ-16B2F81B489E861B2F30-074848E0F6, REQ-16B2F81B489E861B2F30-DEB313FDFD | Review applicability and completeness |
| Failure/recovery | L40–43, Errors; L42: Absent source, unapproved direct dependency, required capability mismatch, unreviewed closure or lock mismatch blocks the target. Refuse substitution with an unrelated example or provider. Record explicitly which target was not run.; existing IDs REQ-16B2F81B489E861B2F30-8105E7E390, REQ-16B2F81B489E861B2F30-6B83857F5C | Review applicability and completeness |
| Acceptance evidence | L48–52, Testing; L50: **Proposed, NotRun:** TARGET-EXAMPLES-DISTRIBUTED-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Synthetic multi-node consensus and read mode example: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity. TARGET-EXAMPLES-DISTRIBUTED-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGE […]; existing IDs TEST-16B2F81B489E861B2F30-DFAA566E25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-16B2F81B489E861B2F30-5D5D127903, REQ-16B2F81B489E861B2F30-115803FCBB and existing verification identifiers TEST-16B2F81B489E861B2F30-DFAA566E25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed target-specific activation record and package-unit graph → selected synthetic distributed consensus read example manifest plan, no runtime guarantee.

Controlling and related design paths: [main.contract.md](src/main.contract.md).

### Normative behaviour and paired acceptance

**REQ-16B2F81B489E861B2F30-R154-01.** MUST require recorded direct dependency-kind, target predicate and feature allowlist before activating this synthetic distributed consensus read example package; no private bypass.

**TEST-16B2F81B489E861B2F30-R154-01 (NotRun; verifies REQ-16B2F81B489E861B2F30-R154-01).** NotRun: Propose private consensus state mutator as demonstration bypass absent from the target activation record; assert manifest qualification unreached/denied and no approved package graph.

**REQ-16B2F81B489E861B2F30-R154-02.** MUST preserve narrow target semantics: simulated node count cannot activate topology or network; refuse unsupported cells instead of expanding defaults.

**TEST-16B2F81B489E861B2F30-R154-02 (NotRun; verifies REQ-16B2F81B489E861B2F30-R154-02).** NotRun: Select synthetic-only target with no qualified remote transport; report network target Unsupported without changing defaults.

### Applicability and remaining decisions

Design-only future Cargo boundary; concrete direct-edge list is not approved by this archive for this non-crate target. Does not own implementation or release qualification.

**Open before D4:** Exact target/package unit, direct-edge allowlist, feature names, lock and actual build evidence remain open; no arbitrary activation inferred.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 197 — Candidate design closure

Existing examples/distributed/src/main.rs binary target distributed, proposed package samueldb-example-distributed, independent selector demo-dt1-ledger0 default off, direct normal one edge samueldb-distributed/dt1-ledger0-reference (defaults off; prior approved eight distributed source roles plus Resource/Error g1-v inherited 15). No other normal/dev/build edges or target. Do not select DIST-CUT0 or other selectors simultaneously. Exact selected 24 Rust source roles (main +8+15), x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [main.contract.md](src/main.contract.md) · [192-distributed-durable-decision-fencing.md](../../docs/implementation/192-distributed-durable-decision-fencing.md) · [lib.contract.md](../../crates/samueldb-distributed/src/lib.contract.md) · [consensus.contract.md](../../crates/samueldb-distributed/src/consensus.contract.md) · [coordinator.contract.md](../../crates/samueldb-distributed/src/coordinator.contract.md) · [partition.contract.md](../../crates/samueldb-distributed/src/partition.contract.md) · [routing.contract.md](../../crates/samueldb-distributed/src/routing.contract.md) · [shard.contract.md](../../crates/samueldb-distributed/src/shard.contract.md) · [transaction.contract.md](../../crates/samueldb-distributed/src/transaction.contract.md) · [recovery.contract.md](../../crates/samueldb-distributed/src/recovery.contract.md).

**REQ-16B2F81B489E861B2F30-R197-01.** Example manifest MUST select only approved DT1-LEDGER0 pure owner graph and the existing binary path; no remote features or independent mock model.

**TEST-16B2F81B489E861B2F30-R197-01 (NotRun; verifies REQ-16B2F81B489E861B2F30-R197-01).** DX-01: inspect exact role graph; extra consensus/transport/Storage dependency or default selector union rejects before build. NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of new isolated example target and explicit one approved DT1-LEDGER0 direct edge only. True distributed consensus, storage durability and strong-read authorization remain outside..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Approved fixture dependency correction and selected implementation

Owner approved minimal fixture dependency correction on 2026-12-23. Exact independent demo-dt1-ledger0 selected direct graph now adds the existing optional Resource/g1-v host-only edge to Distributed/dt1-ledger0-reference: actual owner APIs need genuine RequestGrant, which cannot be minted by the earlier one-edge manifest. No new transitive package, ordinary default, provider, network or external dependency. The original native selected source graph of Distributed and Resource stays unchanged.
