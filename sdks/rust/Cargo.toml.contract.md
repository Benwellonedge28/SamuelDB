---
document_id: "SDB-DOC-832DFD8F6754D04F70CC"
title: "Build contract: sdks/rust/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "sdks/rust/Cargo.toml"
contract_level: 4
design_path: "sdks/rust/Cargo.toml.contract.md"
implementation_path: "sdks/rust/Cargo.toml"
parent_contract: "Cargo.toml.contract.md"
parent_basis: "workspace activation"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-832DFD8F6754D04F70CC-074848E0F6","REQ-832DFD8F6754D04F70CC-DEB313FDFD","REQ-832DFD8F6754D04F70CC-5D5D127903","REQ-832DFD8F6754D04F70CC-115803FCBB","REQ-832DFD8F6754D04F70CC-BF4BC8F06B","REQ-832DFD8F6754D04F70CC-8105E7E390","REQ-832DFD8F6754D04F70CC-6B83857F5C","REQ-832DFD8F6754D04F70CC-R154-01","REQ-832DFD8F6754D04F70CC-R154-02","REQ-832DFD8F6754D04F70CC-R166-01","REQ-832DFD8F6754D04F70CC-R197-01","REQ-832DFD8F6754D04F70CC-R236-01","REQ-832DFD8F6754D04F70CC-R237-01"]
test_ids: ["TEST-832DFD8F6754D04F70CC-DFAA566E25","TEST-832DFD8F6754D04F70CC-R154-01","TEST-832DFD8F6754D04F70CC-R154-02","TEST-832DFD8F6754D04F70CC-R166-01","TEST-832DFD8F6754D04F70CC-R197-01","TEST-832DFD8F6754D04F70CC-R236-01","TEST-832DFD8F6754D04F70CC-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "154d2efec07c74921053304996ce86729d658bc4b2b0285217f0c4664a73ea36"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "30ebc1b21f42f36a0a84e5827edabeb4111f2eb1c5987b848e059cc1db958334"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-832DFD8F6754D04F70CC-074848E0F6","REQ-832DFD8F6754D04F70CC-DEB313FDFD"],"requirements":["REQ-832DFD8F6754D04F70CC-5D5D127903","REQ-832DFD8F6754D04F70CC-115803FCBB"],"dependency":["REQ-832DFD8F6754D04F70CC-074848E0F6","REQ-832DFD8F6754D04F70CC-DEB313FDFD"],"failure":["REQ-832DFD8F6754D04F70CC-8105E7E390","REQ-832DFD8F6754D04F70CC-6B83857F5C"],"verification":["TEST-832DFD8F6754D04F70CC-DFAA566E25"]}}
paired_requirement_tests: [{"requirement":"REQ-832DFD8F6754D04F70CC-R154-01","test":"TEST-832DFD8F6754D04F70CC-R154-01","status":"NotRun"},{"requirement":"REQ-832DFD8F6754D04F70CC-R154-02","test":"TEST-832DFD8F6754D04F70CC-R154-02","status":"NotRun"},{"requirement":"REQ-832DFD8F6754D04F70CC-R166-01","test":"TEST-832DFD8F6754D04F70CC-R166-01","status":"NotRun"},{"requirement":"REQ-832DFD8F6754D04F70CC-R197-01","test":"TEST-832DFD8F6754D04F70CC-R197-01","status":"NotRun"},{"requirement":"REQ-832DFD8F6754D04F70CC-R236-01","test":"TEST-832DFD8F6754D04F70CC-R236-01","status":"NotRun"},{"requirement":"REQ-832DFD8F6754D04F70CC-R237-01","test":"TEST-832DFD8F6754D04F70CC-R237-01","status":"NotRun"}]
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of exact native local Rust SDK public wrapper and separately selected same-owner compatibility verification target; no remote/W1/durable/cross-language SDK claim."}
---

# Ownership

This file owns the future manifest at `sdks/rust/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Native Safe Rust SDK packaging over public engine or negotiated client interfaces; no private storage or transaction authority. Design only. [lib.contract.md](src/lib.contract.md)

# Does not own

This file does not own crate implementation, runtime qualification, release credentials, production data or a new database authority. It cannot declare a dependency on private implementation just to make a demonstration or harness pass.

# Invariants

- Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.
- Qualify the narrow profile of this target; never enable the whole workspace or change defaults to make a sample, benchmark or SDK build. Exclude unsupported target cells with a reason.
- Preserve the existing path and separate source, dependency and runtime evidence.

# Integration

```text
reviewed sdks/rust target + profile activation
   ↓
sdks/rust/Cargo.toml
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

**Proposed, NotRun:** TARGET-SDKS-RUST-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Native Safe Rust SDK packaging over public engine or negotiated client interfaces; no private storage or transaction authority. TARGET-SDKS-RUST-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-SDKS-RUST-03: compare independent target evidence after an altered lock or profile; invalidate only the affected tuple. No executable source or manifest is included by this revision.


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
| Security | L3: literal candidate | Review context |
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
| REQ-832DFD8F6754D04F70CC-074848E0F6 | 1 | requirement_group |
| REQ-832DFD8F6754D04F70CC-DEB313FDFD | 5 | requirement_group |
| REQ-832DFD8F6754D04F70CC-5D5D127903 | 9 | requirement_group |
| REQ-832DFD8F6754D04F70CC-115803FCBB | 15 | requirement_group |
| REQ-832DFD8F6754D04F70CC-BF4BC8F06B | 35 | requirement_group |
| REQ-832DFD8F6754D04F70CC-8105E7E390 | 39 | requirement_group |
| REQ-832DFD8F6754D04F70CC-6B83857F5C | 43 | requirement_group |
| TEST-832DFD8F6754D04F70CC-DFAA566E25 | 47 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [Cargo.toml.contract.md](../../Cargo.toml.contract.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–5, Ownership; L4: This file owns the future manifest at `sdks/rust/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Native Safe Rust SDK packaging over public engine or negotiated client interfaces; no private storage or transaction authority. Design only. [lib.contract.md](src/lib.contract.md); existing IDs REQ-832DFD8F6754D04F70CC-074848E0F6, REQ-832DFD8F6754D04F70CC-DEB313FDFD | Review applicability and completeness |
| Required behaviour | L10–15, Invariants; L12: - Declare only the targets corresponding to reviewed owner-local source contracts. Require a recorded direct-edge allowlist for this exact target before activation; the archive does not establish an approved concrete Cargo edge list for every non-crate target.; existing IDs REQ-832DFD8F6754D04F70CC-5D5D127903, REQ-832DFD8F6754D04F70CC-115803FCBB | Review applicability and completeness |
| Ownership/dependency | L2–5, Ownership; L4: This file owns the future manifest at `sdks/rust/Cargo.toml` and its selected target, dependency kind, feature and platform boundary. Role from the existing file plan: Native Safe Rust SDK packaging over public engine or negotiated client interfaces; no private storage or transaction authority. Design only. [lib.contract.md](src/lib.contract.md); existing IDs REQ-832DFD8F6754D04F70CC-074848E0F6, REQ-832DFD8F6754D04F70CC-DEB313FDFD | Review applicability and completeness |
| Failure/recovery | L40–43, Errors; L42: Absent source, unapproved direct dependency, required capability mismatch, unreviewed closure or lock mismatch blocks the target. Refuse substitution with an unrelated example or provider. Record explicitly which target was not run.; existing IDs REQ-832DFD8F6754D04F70CC-8105E7E390, REQ-832DFD8F6754D04F70CC-6B83857F5C | Review applicability and completeness |
| Acceptance evidence | L48–52, Testing; L50: **Proposed, NotRun:** TARGET-SDKS-RUST-01: evaluate the target only after its named source and exact approved direct-edge list exist. Prove the recorded profile exercises the declared role: Native Safe Rust SDK packaging over public engine or negotiated client interfaces; no private storage or transaction authority. TARGET-SDKS-RUST-02: request an unsupported feature or inject an undeclared direct edge; fail admission before build. TARGET-SDKS-RUST-03: compare independent target evidence after a […]; existing IDs TEST-832DFD8F6754D04F70CC-DFAA566E25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-832DFD8F6754D04F70CC-5D5D127903, REQ-832DFD8F6754D04F70CC-115803FCBB and existing verification identifiers TEST-832DFD8F6754D04F70CC-DFAA566E25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed target-specific activation record and package-unit graph → selected public Safe Rust SDK packaging manifest plan, no runtime guarantee.

Controlling and related design paths: [lib.contract.md](src/lib.contract.md).

### Normative behaviour and paired acceptance

**REQ-832DFD8F6754D04F70CC-R154-01.** MUST require recorded direct dependency-kind, target predicate and feature allowlist before activating this public Safe Rust SDK packaging package; no private bypass.

**TEST-832DFD8F6754D04F70CC-R154-01 (NotRun; verifies REQ-832DFD8F6754D04F70CC-R154-01).** NotRun: Propose private transaction or WAL edge to obtain durable receipts absent from the target activation record; assert manifest qualification unreached/denied and no approved package graph.

**REQ-832DFD8F6754D04F70CC-R154-02.** MUST preserve narrow target semantics: embedded G1-V SDK has no network/durable capability by default; refuse unsupported cells instead of expanding defaults.

**TEST-832DFD8F6754D04F70CC-R154-02 (NotRun; verifies REQ-832DFD8F6754D04F70CC-R154-02).** NotRun: Inspect minimal typed embedded target and separately qualified remote feature graph; assert no remote transport in minimal target.

### Applicability and remaining decisions

Design-only future Cargo boundary; concrete direct-edge list is not approved by this archive for this non-crate target. Does not own implementation or release qualification.

**Open before D4:** Exact target/package unit, direct-edge allowlist, feature names, lock and actual build evidence remain open; no arbitrary activation inferred.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 166 — Architecture and owner boundary reconciliation

Documentary clarification only; no new target, dependency, format or qualification. The Rust SDK package remains outside selected G1-V, native mode3 and archive-id1 targets. A future exact SDK graph selects only admitted public owner projections and distinguishes original-key semantics and archive read-only inspection; no hidden native/private or remote-provider imports from dependencies alone.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/backup_restore/Cargo.toml.contract.md).

**REQ-832DFD8F6754D04F70CC-R166-01.** MUST verify SDK target closure separately and refuse broadening required host or owner dependencies.

**TEST-832DFD8F6754D04F70CC-R166-01 (NotRun; verifies REQ-832DFD8F6754D04F70CC-R166-01).** Proposed NotRun: SDK candidate imports an unselected physical writer adapter while authorizing only archive read-only projection; reject qualification before build.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 197 — Candidate design closure

New independent proposed package name samueldb-sdk-rust, library target samueldb_sdk_rust existing sdks/rust/src/lib.rs, local-only selector rsdk-local1 default off; direct normal edges only samueldb-core/g1-v and samueldb-error/g1-v defaults off. Core transitive Resource and Registry, Registry→Resource/Error, Resource→Error, Error→none. No direct concrete provider/transaction/storage/Model/Types or Client/Protocol packages in SDK normal closure. Exact selected normal SDK facet roles: 11 Core+7 Registry+8 Resource+7 Error=33 plus SDK lib=34. Actual host must independently select public concrete G1-V owner adapter. x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.
Separate explicit sdk_compatibility integration target declared once in sdks/rust/Cargo.toml: ../../tests/integration/sdk_compatibility.rs, required rsdk-local1 and distinct sdk-local-verify selection; normal SDK graph unchanged, exact dev-only host owner edges registry, resource, transaction, storage-memory, types, numeric, model, schema, security all g1-v defaults off (Core/Error already normal). Do not put provider/testkit normal SDK edge; no Testkit dependency needed; dev host reaches same complete 135 G1-V normal companion roles, plus SDK lib, test source =137 selected role paths. No external/build/proc macro or extra test target; no all-features. x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [sdk_compatibility.contract.md](../../tests/integration/sdk_compatibility.contract.md) · [289-p061-rust-sdk-lifecycle.md](../../docs/implementation/289-p061-rust-sdk-lifecycle.md).

**REQ-832DFD8F6754D04F70CC-R197-01.** SDK manifest MUST separate 34-role normal Core wrapper from 137-role actual compatibility verification source graph; no concrete provider reachable normally.

**TEST-832DFD8F6754D04F70CC-R197-01 (NotRun; verifies REQ-832DFD8F6754D04F70CC-R197-01).** SK-06 graph inspection reject normal storage-memory/transaction/testkit or remote feature union, exact test path and required selector. Actual build NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of exact native local Rust SDK public wrapper and separately selected same-owner compatibility verification target; no remote/W1/durable/cross-language SDK claim..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — Selected local implementation

Actual default-off rsdk-local1 selects only optional Core/g1-v and Error/g1-v. Auto-discovery/build scripts disabled. SDK compatibility target and dev edges are not admitted: existing host construction additionally requires Platform and StorageApi direct host edges absent from approved R197 graph.

**REQ-832DFD8F6754D04F70CC-R236-01.** Preserve the original approved scoped owner path and fail closed outside its selected contract.

**TEST-832DFD8F6754D04F70CC-R236-01 (NotRun contractual register; verifies REQ-832DFD8F6754D04F70CC-R236-01).** Reproduce the exact selected and negative observations above against actual owners. Local execution evidence is recorded separately; this amendment makes no production/hosted readiness assertion.


## Revision 237 — Approved minimal local fixture host graph and selected implementation

Owner-approved Rev237 minimum correction: SDK normal graph remains two optional Core/Error edges. Explicit sdk-local-verify selects registered sdk_compatibility target (also requires rsdk-local1). Exact prior nine verification host edges plus Platform and StorageApi are optional adjunct edges activated only by sdk-local-verify (Cargo has no optional dev-dependencies). Library source never imports them; default-off and rsdk-local1 normal SDK graph remain untouched. This preserves approved test-only use and prevents unconditional dev feature leakage into unrelated workspace tests. No external/build/new provider or implicit target.

**REQ-832DFD8F6754D04F70CC-R237-01.** Preserve exact owner-approved local fixture scope, first-party host-only dependency correction, and fail-closed runtime boundary.

**TEST-832DFD8F6754D04F70CC-R237-01 (NotRun contract register; verifies REQ-832DFD8F6754D04F70CC-R237-01).** Independently reproduce the exact native selected fixture and graph checks; local evidence is recorded separately. No production or hosted activation follows.
