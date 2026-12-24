---
document_id: "SDB-DOC-42F8BF40BA9BB76E4669"
title: "Build contract: Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 31
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "Cargo.toml"
contract_level: 4
design_path: "Cargo.toml.contract.md"
implementation_path: "Cargo.toml"
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "workspace authority"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-42F8BF40BA9BB76E4669-074848E0F6","REQ-42F8BF40BA9BB76E4669-DEB313FDFD","REQ-42F8BF40BA9BB76E4669-5D5D127903","REQ-42F8BF40BA9BB76E4669-9C53A1163E","REQ-42F8BF40BA9BB76E4669-783CA94EBD","REQ-42F8BF40BA9BB76E4669-8B85931492","REQ-42F8BF40BA9BB76E4669-78B9656AC9","REQ-42F8BF40BA9BB76E4669-R153-01","REQ-42F8BF40BA9BB76E4669-R153-02","REQ-42F8BF40BA9BB76E4669-R155-01","REQ-42F8BF40BA9BB76E4669-R156-01","REQ-42F8BF40BA9BB76E4669-R156-02","REQ-42F8BF40BA9BB76E4669-R159-01","REQ-42F8BF40BA9BB76E4669-R160-01","REQ-42F8BF40BA9BB76E4669-R161-01","REQ-42F8BF40BA9BB76E4669-R162-01","REQ-42F8BF40BA9BB76E4669-R163-01","REQ-42F8BF40BA9BB76E4669-R164-01","REQ-42F8BF40BA9BB76E4669-R165-01","REQ-42F8BF40BA9BB76E4669-R166-01","REQ-42F8BF40BA9BB76E4669-R167-01","REQ-42F8BF40BA9BB76E4669-R168-01","REQ-42F8BF40BA9BB76E4669-R169-01","REQ-42F8BF40BA9BB76E4669-R170-01","REQ-42F8BF40BA9BB76E4669-R171-01","REQ-42F8BF40BA9BB76E4669-R172-01","REQ-42F8BF40BA9BB76E4669-R180-01","REQ-42F8BF40BA9BB76E4669-R189-01","REQ-42F8BF40BA9BB76E4669-R195-01","REQ-42F8BF40BA9BB76E4669-R196-01","REQ-42F8BF40BA9BB76E4669-R197-01","REQ-42F8BF40BA9BB76E4669-R213-01","REQ-42F8BF40BA9BB76E4669-R216-01","REQ-42F8BF40BA9BB76E4669-R219-01","REQ-42F8BF40BA9BB76E4669-R222-01","REQ-42F8BF40BA9BB76E4669-R224-01"]
test_ids: ["TEST-42F8BF40BA9BB76E4669-61236F2B3C","TEST-42F8BF40BA9BB76E4669-R153-01","TEST-42F8BF40BA9BB76E4669-R153-02","TEST-42F8BF40BA9BB76E4669-R155-01","TEST-42F8BF40BA9BB76E4669-R156-01","TEST-42F8BF40BA9BB76E4669-R156-02","TEST-42F8BF40BA9BB76E4669-R159-01","TEST-42F8BF40BA9BB76E4669-R160-01","TEST-42F8BF40BA9BB76E4669-R161-01","TEST-42F8BF40BA9BB76E4669-R162-01","TEST-42F8BF40BA9BB76E4669-R163-01","TEST-42F8BF40BA9BB76E4669-R164-01","TEST-42F8BF40BA9BB76E4669-R165-01","TEST-42F8BF40BA9BB76E4669-R166-01","TEST-42F8BF40BA9BB76E4669-R167-01","TEST-42F8BF40BA9BB76E4669-R168-01","TEST-42F8BF40BA9BB76E4669-R169-01","TEST-42F8BF40BA9BB76E4669-R170-01","TEST-42F8BF40BA9BB76E4669-R171-01","TEST-42F8BF40BA9BB76E4669-R172-01","TEST-42F8BF40BA9BB76E4669-R180-01","TEST-42F8BF40BA9BB76E4669-R189-01","TEST-42F8BF40BA9BB76E4669-R195-01","TEST-42F8BF40BA9BB76E4669-R196-01","TEST-42F8BF40BA9BB76E4669-R197-01","TEST-42F8BF40BA9BB76E4669-R213-01","TEST-42F8BF40BA9BB76E4669-R216-01","TEST-42F8BF40BA9BB76E4669-R219-01","TEST-42F8BF40BA9BB76E4669-R222-01","TEST-42F8BF40BA9BB76E4669-R224-01"]
referenced_requirement_ids: []
prior_document_sha256: "d231066929f80c464ab9bf2750919e136b0cf8cc5e29ff37bbc24f97f4c36b04"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "45c2a75a6c0e83615450936d66e0a6a63cef8caab9eb7500d5075fd4c1718e36"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-42F8BF40BA9BB76E4669-074848E0F6","REQ-42F8BF40BA9BB76E4669-DEB313FDFD"],"requirements":["REQ-42F8BF40BA9BB76E4669-5D5D127903","REQ-42F8BF40BA9BB76E4669-9C53A1163E"],"dependency":["REQ-42F8BF40BA9BB76E4669-074848E0F6","REQ-42F8BF40BA9BB76E4669-DEB313FDFD"],"failure":["REQ-42F8BF40BA9BB76E4669-8B85931492","REQ-42F8BF40BA9BB76E4669-78B9656AC9"],"verification":["TEST-42F8BF40BA9BB76E4669-61236F2B3C"]}}
paired_requirement_tests: [{"requirement":"REQ-42F8BF40BA9BB76E4669-R153-01","test":"TEST-42F8BF40BA9BB76E4669-R153-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R153-02","test":"TEST-42F8BF40BA9BB76E4669-R153-02","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R155-01","test":"TEST-42F8BF40BA9BB76E4669-R155-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R156-01","test":"TEST-42F8BF40BA9BB76E4669-R156-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R156-02","test":"TEST-42F8BF40BA9BB76E4669-R156-02","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R159-01","test":"TEST-42F8BF40BA9BB76E4669-R159-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R160-01","test":"TEST-42F8BF40BA9BB76E4669-R160-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R161-01","test":"TEST-42F8BF40BA9BB76E4669-R161-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R162-01","test":"TEST-42F8BF40BA9BB76E4669-R162-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R163-01","test":"TEST-42F8BF40BA9BB76E4669-R163-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R164-01","test":"TEST-42F8BF40BA9BB76E4669-R164-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R165-01","test":"TEST-42F8BF40BA9BB76E4669-R165-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R166-01","test":"TEST-42F8BF40BA9BB76E4669-R166-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R167-01","test":"TEST-42F8BF40BA9BB76E4669-R167-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R168-01","test":"TEST-42F8BF40BA9BB76E4669-R168-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R169-01","test":"TEST-42F8BF40BA9BB76E4669-R169-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R170-01","test":"TEST-42F8BF40BA9BB76E4669-R170-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R171-01","test":"TEST-42F8BF40BA9BB76E4669-R171-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R172-01","test":"TEST-42F8BF40BA9BB76E4669-R172-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R180-01","test":"TEST-42F8BF40BA9BB76E4669-R180-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R189-01","test":"TEST-42F8BF40BA9BB76E4669-R189-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R195-01","test":"TEST-42F8BF40BA9BB76E4669-R195-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R196-01","test":"TEST-42F8BF40BA9BB76E4669-R196-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R197-01","test":"TEST-42F8BF40BA9BB76E4669-R197-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R213-01","test":"TEST-42F8BF40BA9BB76E4669-R213-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R216-01","test":"TEST-42F8BF40BA9BB76E4669-R216-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R219-01","test":"TEST-42F8BF40BA9BB76E4669-R219-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R222-01","test":"TEST-42F8BF40BA9BB76E4669-R222-01","status":"NotRun"},{"requirement":"REQ-42F8BF40BA9BB76E4669-R224-01","test":"TEST-42F8BF40BA9BB76E4669-R224-01","status":"NotRun"}]
r195_review: {"disposition":"Proposed design declaration only, existing owner scopes retained; exact new verification target authorization required","remaining_gate":"Owner review and approval of target matrix, implementation/actual selected unit evidence NotRun."}
r196_review: {"disposition":"New private test inclusion and pure example target proposals only; scope approval pending","remaining_gate":"No actual Cargo/build/test permission; verify exact source/graph before authorized implementation."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Proposal approval and actual Cargo graph, toolchain and runtime test evidence NotRun."}
r213_owner_approved_scope: "G1-V embedded host only; Platform and Storage API direct normal edges; runtime evidence separately recorded"
r213_prior_document_sha256: "2a294b0ae4885853603276af428efcc21470223cee01d5ec80495179c14f453d"
---

# Ownership

This file owns the future root Cargo workspace declaration at `Cargo.toml`: reviewed member activation, shared metadata/lints, explicit resolver and supported build profiles. See [workspace activation](docs/implementation/327-r048-workspace-activation-and-authority.md). Design only.

# Does not own

This file does not own dependency versions that have not been reviewed, per-package target implementation, database data formats, runtime capability claims or licensing changes. No product-specific dependency may enter the foundation.

# Invariants

- Include only reviewed members whose real source and owner-local contract exist; do not create unfinished crates merely to satisfy the architecture inventory.
- Pin the resolver, toolchain, edition and lint policy deliberately at activation; no unreviewed values are assumed here.
- Require acyclic activated edges and exact target/kind/feature approvals. Query can optionally depend on language-api only under the separately admitted SDL integration; never directly on the SDL parser.
- Make the first G1-V closure explicit; no server/network/durable/SDL/SQL qualification follows from a minimal workspace build.

# Integration

```text
G0 approved package activation records
   ↓
root Cargo.toml
   ↓
selected locked Cargo build cells and graph checker
```

# Scalability

No semantic limit is imposed on the number of reviewed packages. Add independently qualified batches while retaining one canonical graph; do not compile an unbounded matrix or silently truncate evidence.

# Determinism

Pin source, toolchain, resolver, lock and feature/target inputs. Graph ordering is for reproducibility only: compute leaf-first batches from actual admitted edges; it does not set runtime commit order.

# Resource safety

Validate every build root and dependency closure under [build policy](docs/ci-cd/BUILD.md). Isolate host/build units, foreign targets, dev-only packages and generated code; testkit cannot enter a packaged runtime.

# Errors

A missing member, duplicate package identity, undeclared edge, graph cycle, pending target approval or lock drift blocks affected qualification. Do not rewrite manifests or broaden features during a verification run.

# Serialization

Cargo TOML is a build declaration, not a storage serialization; retain manifest bytes and normalized dependency evidence under distinct digests. Actual package versions, toolchain and resolver require explicit review.

# Testing

**Proposed, NotRun:** WORKSPACE-01: admit the minimal G1-V member set only with matching source/contract/activation; reject a declared member with no source. WORKSPACE-02: inject catalog→transaction while transaction→catalog is active; reject cycle. WORKSPACE-03: test-only crate reaches production via feature union; block minimum profile. WORKSPACE-04: independent optional profile remains disabled after a minimal build.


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
| Dependencies | L7: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | L36: literal candidate | Review context |
| Integration | L16: Integration | Review section |
| Concurrency | L32: literal candidate | Review context |
| Scalability | L26: Scalability | Review section |
| Determinism | L30: Determinism | Review section |
| Resource safety | L34: Resource safety | Review section |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L38: Errors | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L42: Serialization | Review section |
| Compatibility | L48: literal candidate | Review context |
| Observability | L28: literal candidate | Review context |
| Testing | L46: Testing | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L34: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-42F8BF40BA9BB76E4669-074848E0F6 | 1 | requirement_group |
| REQ-42F8BF40BA9BB76E4669-DEB313FDFD | 5 | requirement_group |
| REQ-42F8BF40BA9BB76E4669-5D5D127903 | 9 | requirement_group |
| REQ-42F8BF40BA9BB76E4669-9C53A1163E | 16 | requirement_group |
| REQ-42F8BF40BA9BB76E4669-783CA94EBD | 34 | requirement_group |
| REQ-42F8BF40BA9BB76E4669-8B85931492 | 38 | requirement_group |
| REQ-42F8BF40BA9BB76E4669-78B9656AC9 | 42 | requirement_group |
| TEST-42F8BF40BA9BB76E4669-61236F2B3C | 46 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–5, Ownership; L4: This file owns the future root Cargo workspace declaration at `Cargo.toml`: reviewed member activation, shared metadata/lints, explicit resolver and supported build profiles. See [workspace activation](docs/implementation/327-r048-workspace-activation-and-authority.md). Design only.; existing IDs REQ-42F8BF40BA9BB76E4669-074848E0F6, REQ-42F8BF40BA9BB76E4669-DEB313FDFD | Review applicability and completeness |
| Required behaviour | L10–16, Invariants; L12: - Include only reviewed members whose real source and owner-local contract exist; do not create unfinished crates merely to satisfy the architecture inventory.; existing IDs REQ-42F8BF40BA9BB76E4669-5D5D127903, REQ-42F8BF40BA9BB76E4669-9C53A1163E | Review applicability and completeness |
| Ownership/dependency | L2–5, Ownership; L4: This file owns the future root Cargo workspace declaration at `Cargo.toml`: reviewed member activation, shared metadata/lints, explicit resolver and supported build profiles. See [workspace activation](docs/implementation/327-r048-workspace-activation-and-authority.md). Design only.; existing IDs REQ-42F8BF40BA9BB76E4669-074848E0F6, REQ-42F8BF40BA9BB76E4669-DEB313FDFD | Review applicability and completeness |
| Failure/recovery | L39–42, Errors; L41: A missing member, duplicate package identity, undeclared edge, graph cycle, pending target approval or lock drift blocks affected qualification. Do not rewrite manifests or broaden features during a verification run.; existing IDs REQ-42F8BF40BA9BB76E4669-8B85931492, REQ-42F8BF40BA9BB76E4669-78B9656AC9 | Review applicability and completeness |
| Acceptance evidence | L47–51, Testing; L49: **Proposed, NotRun:** WORKSPACE-01: admit the minimal G1-V member set only with matching source/contract/activation; reject a declared member with no source. WORKSPACE-02: inject catalog→transaction while transaction→catalog is active; reject cycle. WORKSPACE-03: test-only crate reaches production via feature union; block minimum profile. WORKSPACE-04: independent optional profile remains disabled after a minimal build.; existing IDs TEST-42F8BF40BA9BB76E4669-61236F2B3C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-42F8BF40BA9BB76E4669-5D5D127903, REQ-42F8BF40BA9BB76E4669-9C53A1163E and existing verification identifiers TEST-42F8BF40BA9BB76E4669-61236F2B3C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Root reviewed workspace package graph and target activation; each member has exact owner-local companion and approved direct edge kind, target/feature and Safe Rust closure record. No planned directory becomes active solely by inclusion in design inventory.

Controlling and related design paths: [327-r048-workspace-activation-and-authority.md](docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](docs/ci-cd/BUILD.md) · [Cargo.lock.contract.md](Cargo.lock.contract.md).

### Normative behaviour and paired acceptance

**REQ-42F8BF40BA9BB76E4669-R153-01.** MUST keep package activation incremental and acyclic, use one qualified minimal profile, resolve exact direct internal edges with reviewed target/normal/dev/build roles and prevent product-specific or optional dependencies from contaminating base. Query optional language-api only with separately activated R023 edge.

**TEST-42F8BF40BA9BB76E4669-R153-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R153-01).** Use existing candidate core/registry/types/schema/catalog graph, add catalog→transaction while transaction→catalog required in later scope: cycle detected and admission refused. Add query→SDL direct edge, or testkit reachable via normal G1-V feature: reject. Positive minimal approved closure excludes unimplemented and unqualified members.

**REQ-42F8BF40BA9BB76E4669-R153-02.** MUST freeze actual manifest, lock, source, compiler, target and features for each build cell. Verify all crate roots and selected host/build/dev/generated units before P-SAFE claims; compiling default or broad all-features graph cannot certify different target cells.

**TEST-42F8BF40BA9BB76E4669-R153-02 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R153-02).** Given missing source or reviewed exact feature activation: block member rather than create empty target. After source exists, compare resolved minimal vs optional profile feature graph; hidden native linkage/unreviewed host macro blocks only applicable cell. No runtime or D4 from compile alone.

### Applicability and remaining decisions

No implementation, runtime credentials, physical format or source manifests created by this design. Workspace membership remains separate from runtime readiness.

**Open before D4:** Exact member activation records/toolchain/source and locked P-SAFE graph tests NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 155 — G1-V semantic reconciliation

### G1-V first-cell activation record (documentary design clarification)

The activation record identifies one proposed first-cell package/target selection and separates its runtime normal dependency closure from dev/build/macro/test/example host/target closures. For every candidate edge expected to be excluded from G1-V, record the controlling feature/target condition and rejection reason (including durable WAL/listener/SQL/SDL and optional composition when not independently selected). An edge listed in an owner ceiling does not itself belong to the G1-V selected graph. Bind the exact owner-reviewed selected package/target identities, feature selectors, supported dependency classes and source companions before the first build; freeze the actual lock, toolchain, host/target triples and unit graph during evidence collection under BUILD. Record unknown or absent fields as blocked, not defaults. This is a record shape and review obligation, not an approved graph, target or manifest.

Controlling design references: [327-r048-workspace-activation-and-authority.md](docs/implementation/327-r048-workspace-activation-and-authority.md) · [85-g1v-embedded-api-and-snapshots.md](docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [BUILD.md](docs/ci-cd/BUILD.md) · [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md).

**REQ-42F8BF40BA9BB76E4669-R155-01.** MUST keep a candidate ceiling separate from the selected G1-V graph and independently reject a selected unapproved durable edge even where that ceiling includes it.

**TEST-42F8BF40BA9BB76E4669-R155-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R155-01).** NotRun: create an activation record with transaction→wal in its candidate ceiling but excluded for volatile; alter only selected normal edges to include WAL and verify the G1-V gate refuses before build.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

### Approved Rev156 first native volatile build cell

The first planned local target is **x86_64-unknown-linux-gnu** for both build host and target, native Safe Rust, edition 2021 as the governing workspace design specifies. Resolver **2** separates dev/build and target-conditioned feature selections; exact Rust compiler release and digest, actual supported host, standard library, linker provenance and lock must be verified before build. The declared G1-V feature selector is `g1-v` on each selected package; no default features are enabled, every direct selected internal dependency explicitly requests its narrow `g1-v` selection, no all-features cell, no other activated feature by implication. This is the approved design of the graph and target, not an assertion that features or Cargo manifests exist. Actual build, versions and lock are NotRun. Any generated/build/macro/native external dependency would require separately reviewed change; the first selected design adds zero external dependencies, no build scripts or proc macros, and no custom FFI (compiler-provided Rust std/target runtime is not a user-declared package; actual linked host/system inputs require P-SAFE qualification).

Package IDs for owner libraries are their existing `samueldb-<name>` names, with Rust library target `samueldb_<name_with_underscores>`; choose host package `samueldb-example-embedded` with binary target `embedded` (existing source path), not a new crate directory. Test target identifiers are the exact file stems of the five registered integration paths. Select only the named crate library roots `crates/samueldb-*/src/lib.rs` below and one host binary `examples/embedded/src/main.rs`. Every normal edge has the native G1-V target and feature predicate, not unconditional future-profile activation. The following selected direct internal normal graph is exact; aliases in the table denote `samueldb-<name>` packages. Excluded ceiling edges are not activated.
| Selected package (owner path) | Direct normal internal edges for first G1-V cell |
|---|---|
| `crates/samueldb-error` | none |
| `crates/samueldb-resource` | error |
| `crates/samueldb-registry` | error, resource |
| `crates/samueldb-core` | error, resource, registry |
| `crates/samueldb-numeric` | resource, error |
| `crates/samueldb-types` | core, numeric, registry, error |
| `crates/samueldb-platform` | error, resource |
| `crates/samueldb-encoding` | types, numeric, resource, platform, error |
| `crates/samueldb-storage-api` | core, encoding, resource, error |
| `crates/samueldb-storage-memory` | storage-api, core, resource, error |
| `crates/samueldb-schema` | types, core, error |
| `crates/samueldb-catalog` | core, schema, types, error |
| `crates/samueldb-model` | types, schema, catalog, core, error |
| `crates/samueldb-mvcc` | core, types, resource, error |
| `crates/samueldb-security` | core, types, resource, platform, error |
| `crates/samueldb-transaction` | mvcc, catalog, schema, model, security, storage-api, core, resource, error |
| `crates/samueldb-testkit` | core, platform, resource, storage-memory, types, numeric, error |
| `examples/embedded` | core, registry, resource, error, transaction, storage-memory, types, numeric, model, schema, security |

The selected production-style host normal closure does not reach testkit. Testkit is a library selected only in the verification cell. The same host package declares explicit integration test targets at the existing repository paths below, solely for the `g1-v` verification cell, and its only direct dev edges are testkit and encoding; all listed owner crates themselves have zero additional selected dev edges for this initial cell. Zero build edges for every selected package. The virtual root owns workspace selection and activation records, not a runtime library or test root. No auto-discovery of unrelated integration, benchmark, fuzz, example or SDK targets. The host uses the transaction-owner reusable volatile EnginePort adapter through public ports, injecting actual storage-memory provider and registry/resource scope; the host does not own transaction decisions or duplicate value/model carriers. The associated type arrangement of core and transaction stays acyclic: core never imports types/model/transaction/storage; types already depends on core. Tests use the same public adapter via declared owner dependencies, not a duplicate engine or test-only authority.

| Planned integration test target (existing source companion) | Evidence |
|---|---|
| tests/integration/numeric_roundtrip.rs | N01–N09, N10 Unsupported + observed refusal for this exact-only cell, and canonical negative controls |
| tests/integration/database_lifecycle.rs | LV1, LV2, LV8 |
| tests/integration/isolation.rs | LV3, LV4, LV6 and one-writer/pinned snapshot boundaries |
| tests/integration/transaction_atomicity.rs | LV4, LV5, coherent publication |
| tests/integration/resource_isolation.rs | LV7 retained-state grant and release (G1-V-only schedule) |

Required test-only variants remain narrowly cfg/feature gated to selected profile; durable/optional branches are excluded, not counted as passed. No root member without implemented source/companion. The example target declaration must verify these explicit relative source paths and actual Cargo selection before build; a missing or invalid target blocks, not relocation or creation of new architecture paths.

Leaf-first candidate order, derived computationally from the exact declared normal graph: [error] → [resource] → [numeric, platform, registry] → [core] → [types] → [encoding, mvcc, schema, security] → [catalog, storage-api] → [model, storage-memory] → [testkit, transaction] → [embedded]. Unrelated leaves may compile concurrently; the testkit library and dev-target evidence are verification-only, and runtime order does not follow Cargo order. After explicit host-normal closure compare test cell separately (dev-only testkit/encoding), record graph identity and verify all actual unit roles. No selected closure may reach WAL, storage-native, composition, query/index-api, language API, SDL/SQL, protocol/client/server, backup, replication, distributed or unrelated optional profile. Any extra source/manifest/feature/edge/target/linked input fails its cell before qualification. Pin actual toolchain/lock/source/profile once implementation exists under BUILD. Resolve exact candidate graph and actual executed units separately; design acceptance never implies run success.

Controlling design references: [327-r048-workspace-activation-and-authority.md](docs/implementation/327-r048-workspace-activation-and-authority.md) · [85-g1v-embedded-api-and-snapshots.md](docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [BUILD.md](docs/ci-cd/BUILD.md) · [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md) · [M48-required-verification-lanes.md](docs/implementation/master-subdesigns/M48-required-verification-lanes.md) · [Cargo.toml.contract.md](crates/samueldb-error/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-resource/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-registry/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-core/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-numeric/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-types/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-platform/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-encoding/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-storage-api/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-storage-memory/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-schema/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-catalog/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-model/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-mvcc/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-security/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-transaction/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-testkit/Cargo.toml.contract.md).

**REQ-42F8BF40BA9BB76E4669-R156-01.** MUST compare exact selected direct normal graph and dev/build graphs against the first-cell record, not union of owner ceilings, and prove no runtime route to testkit.

**TEST-42F8BF40BA9BB76E4669-R156-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R156-01).** NotRun: resolve synthetic candidate graph, add transaction to WAL (allowed ceiling but excluded active profile) then add a host normal testkit edge; require rejection of each distinct altered cell while declared candidate graph remains only eligible for build review.

**REQ-42F8BF40BA9BB76E4669-R156-02.** MUST reject any difference in selected feature, compiler, lock, host/target or source inputs from the reviewed frozen cell before using a qualification claim.

**TEST-42F8BF40BA9BB76E4669-R156-02 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R156-02).** NotRun: repeat a frozen native G1-V cell with changed target triple or default-feature selection; assert earlier proof cannot satisfy the altered cell.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

### First-cell exact owner module admission and evidence boundary

For each selected crate, use the corresponding Rev157 src/lib design module register to distinguish first-profile eligible planned source paths from the complete owner file inventory. The root exact package graph is unchanged; separate Rev157 owner clarification forwards the encoding-owner narrow typed codec trait through existing storage-api→encoding, without direct transaction→encoding, model→encoding or host normal encoding edge. Module/branch admission is conditional upon real source matching every owner-local companion and qualifying actual cfg/feature/exports and dependency imports. The planned module set is not a verified Rust import graph: no active .rs, manifests or locked toolchain exist in this archive. No module from an excluded WAL, composition, query/index, network or optional crates may enter the active closure. N01–N09 independent positive/reference evidence; N10 optional rounding Unsupported with observed required refusal in exact-only cell.

Controlling design references: [BUILD.md](docs/ci-cd/BUILD.md) · [416-r085-first-implementation-handoff.md](docs/implementation/416-r085-first-implementation-handoff.md) · [85-g1v-embedded-api-and-snapshots.md](docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](docs/implementation/88-g1v-acceptance-and-release-order.md) · [lib.contract.md](crates/samueldb-error/src/lib.contract.md) · [lib.contract.md](crates/samueldb-resource/src/lib.contract.md) · [lib.contract.md](crates/samueldb-registry/src/lib.contract.md) · [lib.contract.md](crates/samueldb-core/src/lib.contract.md) · [lib.contract.md](crates/samueldb-numeric/src/lib.contract.md) · [lib.contract.md](crates/samueldb-types/src/lib.contract.md) · [lib.contract.md](crates/samueldb-platform/src/lib.contract.md) · [lib.contract.md](crates/samueldb-encoding/src/lib.contract.md) · [lib.contract.md](crates/samueldb-storage-api/src/lib.contract.md) · [lib.contract.md](crates/samueldb-storage-memory/src/lib.contract.md) · [lib.contract.md](crates/samueldb-schema/src/lib.contract.md) · [lib.contract.md](crates/samueldb-catalog/src/lib.contract.md) · [lib.contract.md](crates/samueldb-model/src/lib.contract.md) · [lib.contract.md](crates/samueldb-mvcc/src/lib.contract.md) · [lib.contract.md](crates/samueldb-security/src/lib.contract.md) · [lib.contract.md](crates/samueldb-transaction/src/lib.contract.md) · [lib.contract.md](crates/samueldb-testkit/src/lib.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Preserve the G1-V graph byte-for-byte as a distinct design cell. D1 (Store.meta mode 1) is a container/physical candidate; D1C (mode 2) is the typed embedded candidate. A future D1C activation record requires a complete independently reviewed package/member, target and normal/dev/build edge matrix with features/defaults/cfg, tooling/lock and host/target identities. Owner dependency ceilings are not selected edges; no durable package is activated here. D5 runtime/provider evidence is subsequent to design graph review.

Controlling design references: [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md) · [70-d1c-typed-embedded-profile.md](docs/implementation/70-d1c-typed-embedded-profile.md) · [75-d1c-implementation-gates.md](docs/implementation/75-d1c-implementation-gates.md) · [BUILD.md](docs/ci-cd/BUILD.md).

**REQ-42F8BF40BA9BB76E4669-R159-01.** MUST require a separately approved exact D1C build-and-verification graph before admission; no reuse or broadening of the G1-V cell.

**TEST-42F8BF40BA9BB76E4669-R159-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R159-01).** Proposed NotRun: label an unchanged G1-V closure D1C and then add an unreviewed WAL edge; both must refuse qualification, without changing G1-V.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

The proposed D1C-ID1 feature is `d1c-id1` (defaults off) for each selected owner and host. Native build host and target are x86_64-unknown-linux-gnu, edition 2021 and resolver 2 as the existing first-cell basis; proposed compiler version 1.89.0 for the safe File::try_lock API boundary, not a qualified toolchain. Actual compiler digest, std/target/linker identities, lock and selected unit evidence remain NotRun. Isolate invocations from `g1-v`: never enable both profile features or all-features, no unreviewed external packages, toolchain/lock/linker/build inputs, proc macros, build scripts, FFI, or default features. The exact internal normal/test graph below is a complete candidate internal selection, not a complete qualified Cargo closure. SHA-256 required by the ID1 canonical request digest has no selected external safe implementation package yet; hold external integrity dependency selection and activation until exact owner package, source identity, Safe Rust dependency closure and independent algorithm vectors are reviewed. Do not implement bespoke cryptography or assume provider qualification. G1-V zero external selection is unchanged. Exact selected normal and test closures are independently checked. A clean fresh mode-3 candidate only; mode 1 remains golden-only and mode 2 retains all bytes and fixture meanings. No implicit conversion or fallback. G1-V exact graph and its prior fixture declarations remain unchanged.

Exact direct normal internal edges of selected libraries (package names prefixed samueldb-; testkit selected only as verification library):

| Package | Normal internal dependencies |
|---|---|
| error | none |
| resource | error |
| registry | error, resource |
| core | error, resource, registry |
| numeric | resource, error |
| types | core, numeric, registry, error |
| platform | error, resource |
| encoding | types, numeric, resource, platform, error |
| storage-api | core, encoding, resource, error |
| schema | types, core, error |
| catalog | core, schema, types, error |
| model | types, schema, catalog, core, error |
| mvcc | core, types, resource, error |
| security | core, types, resource, platform, error |
| transaction | wal, mvcc, catalog, schema, model, security, storage-api, core, resource, error |
| storage-native | storage-api, encoding, platform, resource, error |
| wal | storage-api, encoding, core, resource, error |
| checkpoint | storage-api, wal, mvcc, catalog, core, resource, error |
| recovery | checkpoint, wal, transaction, storage-api, catalog, core, error |
| composition | core, registry, platform, storage-api, security, resource, error |
| testkit | core, platform, resource, types, numeric, error |

Host normal edges: core, registry, resource, error, transaction, storage-native, types, numeric, model, schema, security, storage-api, wal, checkpoint, recovery, composition, platform. Host dev-only edges: testkit, encoding. All owners have zero selected dev/build edges; host build edges zero. Every edge explicitly requests the named feature with defaults disabled, and only ships for its admitted profile/native target.

Host package `samueldb-example-embedded`, binary target `embedded`, existing `examples/embedded/src/main.rs`; owner libraries use their existing `src/lib.rs` and package names. Explicit integration target stems: numeric_roundtrip, database_lifecycle, isolation, transaction_atomicity, resource_isolation, crash_recovery, transaction_boundaries. The five previously declared G1-V integration targets are reused by identity (not declared twice); their durable branches must explicitly select the durable profile and corresponding test obligations. crash_recovery and transaction_boundaries are D1C-ID1-only in this selected graph. Disable auto-discovery; explicit invocations select exact named targets, not all-targets. Shared target declarations cannot require both profile features; feature-specific branches and independent exact invocation registers distinguish the cells. If the actual Cargo selection or conditional import graph does not achieve this without broadening prior profile, block.

Computed leaf-first levels: [error] → [resource] → [numeric, platform, registry] → [core] → [types] → [encoding, mvcc, schema, security] → [catalog, storage-api] → [composition, model, storage-native, wal] → [checkpoint, transaction] → [recovery] → [embedded] (testkit independent verification-only build after types). Host closure reaches exactly 20 runtime libraries; test closure additionally reaches testkit (21 libraries total).

Role-specific durable edge rationale:
- transaction: WAL direct owner port carries standalone reservation and terminal record evidence, while MVCC/catalog/schema/model own the coherent frontier and typed object semantics. Security/core/resource/error and storage-api carry the existing scoped admission and ownership; index-api stays excluded.
- storage-native: storage-api supplies scoped physical range/handle contracts; encoding validates exact member layout; platform supplies filesystem/provider and fence qualification; resource/error carry budgets and typed physical refusal. Security direct edge stays excluded for this plain synthetic profile; no protected P1 processing.
- wal: storage-api supplies physical append/barrier and scope evidence, encoding supplies exact F1 frame boundaries, core carries opaque identity, resource/error carry checked budgets and typed failures. The platform ceiling is not selected: no direct platform clock or I/O, storage-api is the sole physical port.
- checkpoint: storage-api supplies physical immutable layout and publication evidence; WAL supplies exact physical coverage including allocation records; MVCC/catalog provide the same pinned coherent data/catalog cut; core/resource/error carry scope, retention accounting, typed refusal.
- recovery: checkpoint supplies authoritative base, WAL exact ordered verified prefix, transaction performs authoritative deterministic decision application, storage-api supplies physical evidence, catalog supplies typed reconstruction, core/error carry exact scope and refusal.
- composition: Core receives the effect-free scoped assembly plan; registry owns coherent qualified role selection; platform provides scoped provider qualification metadata; storage-api supplies abstract physical interface; security supplies existing typed policy scope, resource/error provide grant and refusal. Config/index-api not selected; concrete implementation adapters are injected from host.
- testkit: Core supplies public fixture interface, platform qualified synthetic fixture target observations, resource exact fixture budgets, types/numeric typed reference oracles, error expected outcomes. No storage-memory dependency in this verification cell; testkit never reachable by runtime.

No storage-memory, config, index-api, backup, query/language, server, protocol, replication/distributed or optional interfaces. Host constructs public concrete owner adapters and injects them through existing ports; composition never imports concrete recovery/WAL/transaction. This record is proposed design, not actual Cargo execution or D4/D5 freeze.

The exact proposed internal graph is unchanged. One external structural SHA-256 candidate for independent source and license/lock/P-SAFE review is compute-sha256 =0.0.4 with default features off, solely encoding normal dependency for d1c-id1; no other crate direct external edge, no new G1-V edge. Candidate API/source is referenced in encoding/checksum, but the exact registry artifact, complete selected closure/MSRV and lock checksum are not yet reviewed; external edge is held and D1C-ID1 cannot be built as qualified until resolved. No dynamic fallback or bundled bespoke cryptography.

Controlling design references: [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md) · [416-r085-first-implementation-handoff.md](docs/implementation/416-r085-first-implementation-handoff.md) · [70-d1c-typed-embedded-profile.md](docs/implementation/70-d1c-typed-embedded-profile.md) · [75-d1c-implementation-gates.md](docs/implementation/75-d1c-implementation-gates.md) · [BUILD.md](docs/ci-cd/BUILD.md) · [Cargo.toml.contract.md](crates/samueldb-error/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-resource/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-registry/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-core/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-numeric/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-types/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-platform/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-encoding/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-storage-api/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-schema/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-catalog/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-model/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-mvcc/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-security/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-transaction/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-storage-native/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-wal/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-checkpoint/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-recovery/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-composition/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-testkit/Cargo.toml.contract.md).

**REQ-42F8BF40BA9BB76E4669-R160-01.** MUST reconcile actual host and verification closures independently against the exact graph, target and feature record; reject any added or missing unit/edge or profile unification.

**TEST-42F8BF40BA9BB76E4669-R160-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R160-01).** Proposed NotRun: compare the candidate graph with transaction→index-api, testkit→storage-memory, then host normal→testkit; each violates a different cell and is rejected; a separate unchanged G1-V graph remains eligible.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

### Corrected ID1 pinned design toolchain
Rust 1.89.0 was only the minimum availability of safe File::try_lock, not compatible with the actual selected dependency's declared rust-version 1.97. For this distinct mode3 cell, select rustc 1.97.1 (8bab26f4f 2026-07-14; official 2026-07-16 patch fixes a 1.97.0 LLVM miscompilation), native x86_64-unknown-linux-gnu build host and target, SamuelDB's own edition 2021 and resolver 2 unchanged; the external crate uses edition 2024. No change to G1-V or earlier profile build basis. Verify exact runtime toolchain and locked units before execution; no compiler is installed or invoked in this review. Primary [release note](https://blog.rust-lang.org/2026/07/16/Rust-1.97.1/) and [release manifest](https://static.rust-lang.org/dist/channel-rust-1.97.1.toml) document the chosen candidate.

### Exact reviewed structural SHA-256 source candidate
For d1c-id1 only, select the published package compute-sha256 version =0.0.4, default features disabled, no extra activated feature, exactly one external normal edge from encoding, not from host, composition, WAL or storage-native. No external edge for G1-V. Source is pinned by the [registry sparse index](https://index.crates.io/co/mp/compute-sha256) and [exact crate archive](https://static.crates.io/crates/compute-sha256/compute-sha256-0.0.4.crate): SHA-256 b61a6ec7f387e73e3960874e627d5fdd75ad60427c3216a6d044bab717751775; matches registry record, unyanked when checked. Registry metadata lists no dependencies, rust-version 1.97. Full downloaded archive inspected as inert data: seven regular files only, single 344-line Rust library source, no build.rs or generated/macro/native link inputs, Cargo normalized manifest disables autodiscovery/build and has no dependency sections, source root forbids unsafe code; no unsafe blocks, external C functions or native links located. Exact source hash 446995ba54951c1d9f12f22dc7cd675b8fb148fd97af74cd62abe57b43c1a02a; normalized package manifest hash 866dba1b93fbc252f3ebdfa60858855f642f7b9dd207ab4cb744b6f3d0457ad2; VCS provenance label baab4d82c432a5179ff78b427d65111e989d6d70 (package metadata, not independently verified upstream commit). Declared license Unlicense/public-domain notice in manifest and source; separate LICENSE file is not present in this package. Keep notices and exact provenance with any future approved vendored copy; no actual license/compliance certification. This is selected static design input only, not an installed dependency or resolved compiler graph. Actual independent P-SAFE and locked build/target proof remain NotRun.

Verified published release manifest SHA-256 03569b1886ceb5c05276b50c8431ab111de944cd6140fe1fa7d821dd8e0f29cf (matched its published checksum, no binary downloaded). x86_64 target component expected XZ archive hashes for independent future verification:

- rustc: 1.97.1 (8bab26f4f 2026-07-14); 9819d0a32d56bd339585319c80260e332779f5541fd66838ab7e016d6c814819
- cargo: 0.98.0 (c980f4866 2026-06-30); e1be5f5ff7f7f80ca506fb65770b759edbdc6d303781ed71c5de8ec8a8394779
- rust-std: 1.97.1 (8bab26f4f 2026-07-14); 1c1e704ae80126b7de34f72ea2825f7fd01736dec20732faed47374b95282fba
- rust: 1.97.1 (8bab26f4f 2026-07-14); 88f28fa9af20594179f85d6df67078dfd6fa93e2f6da5e1e9b0ac4997988ca4f

Controlling design references: [Cargo.toml.contract.md](crates/samueldb-encoding/Cargo.toml.contract.md) · [Cargo.lock.contract.md](Cargo.lock.contract.md) · [platform.contract.md](crates/samueldb-platform/src/platform.contract.md) · [checksum.contract.md](crates/samueldb-encoding/src/checksum.contract.md).

**REQ-42F8BF40BA9BB76E4669-R161-01.** The ID1 root build design MUST select one exact encoding-only external package identity and compatible corrected toolchain, leaving prior G1-V graph untouched.

**TEST-42F8BF40BA9BB76E4669-R161-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R161-01).** NotRun: resolve candidate ID1 with exact =0.0.4 default-off encoding edge, selected compiler/target and checked source checksums; reject 1.89, unreviewed registry version, feature drift or added direct host dependency before qualification.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Propose a distinct native archive-id1 cell for B1-ID1/H1-ID1, fresh synthetic mode3 source and isolated read-only target; retain the exact earlier G1-V and D1C-ID1 invocations, all existing mode2 B1/H1 bytes and feature flags unchanged. Host and target x86_64-unknown-linux-gnu; proposed rustc1.97.1, edition2021 and resolver2 as R161. No toolchain/lock/source/build qualification. Host selects archive-id1 (defaults off), never g1-v; d1c-id1 is mandatory base of this separate archive cell. For packages marked archive-id1, enable d1c-id1 and archive-id1 explicitly, with defaults disabled; all other selected shared owners receive d1c-id1 only. Each owner’s selected internal edges remain exactly listed; if an archive-enabled owner points to another archive-enabled owner request both flags, else request d1c-id1 only. Host normal/dev requests both flags on archive-enabled package edges and only d1c-id1 otherwise. No feature changes in the separate earlier D1C-ID1 cell, no defaults/all-features or workspace-wide feature union. One exact external normal dependency remains encoding-only compute-sha256 =0.0.4 with defaults disabled and no extra feature, pinned registry archive digest b61a6ec7f387e73e3960874e627d5fdd75ad60427c3216a6d044bab717751775; do not add another external dependency or expose implementation state. Host has no direct SHA dependency, backup obtains narrow encoding-owned digest roles via existing storage-api→encoding dependency. Runtime and independent vectors remain NotRun.

| Package | Exact internal normal edges | Selected features |
|---|---|---|
| error | none | d1c-id1 |
| resource | error | d1c-id1 |
| registry | error, resource | d1c-id1 |
| core | error, resource, registry | d1c-id1 |
| numeric | resource, error | d1c-id1 |
| types | core, numeric, registry, error | d1c-id1 |
| platform | error, resource | d1c-id1 |
| encoding | types, numeric, resource, platform, error | d1c-id1 + archive-id1 |
| storage-api | core, encoding, resource, error | d1c-id1 + archive-id1 |
| schema | types, core, error | d1c-id1 |
| catalog | core, schema, types, error | d1c-id1 |
| model | types, schema, catalog, core, error | d1c-id1 |
| mvcc | core, types, resource, error | d1c-id1 |
| security | core, types, resource, platform, error | d1c-id1 + archive-id1 |
| transaction | wal, mvcc, catalog, schema, model, security, storage-api, core, resource, error | d1c-id1 |
| storage-native | storage-api, encoding, platform, resource, error | d1c-id1 + archive-id1 |
| wal | storage-api, encoding, core, resource, error | d1c-id1 + archive-id1 |
| checkpoint | storage-api, wal, mvcc, catalog, core, resource, error | d1c-id1 + archive-id1 |
| recovery | checkpoint, wal, transaction, storage-api, catalog, core, error | d1c-id1 + archive-id1 |
| composition | core, registry, platform, storage-api, security, resource, error | d1c-id1 |
| testkit | core, platform, resource, types, numeric, error | d1c-id1 + archive-id1 |
| backup | storage-api, checkpoint, wal, recovery, security, core, resource, error | d1c-id1 + archive-id1 |

Host normal edges: core, registry, resource, error, transaction, storage-native, types, numeric, model, schema, security, storage-api, wal, checkpoint, recovery, composition, platform, backup. Host dev: testkit, encoding. Runtime closure exactly 21 owner libraries; verification adds testkit (22). Root virtual workspace only; actual selected Cargo unit evidence required.

Use existing examples/backup_restore/Cargo.toml and src/main.rs, package samueldb-example-backup-restore, binary target backup_restore. Embedded host binary and its seven existing tests are not selected in this archive cell; retain all those target definitions unchanged. One explicit integration target backup_restore at tests/integration/backup_restore.rs within this new host manifest, no duplicate target path or automatic discovery. Normal host uses existing mode3 public concrete factory and owner seams plus backup API (no engine duplication); dev-only testkit and encoding direct edges, zero build edges. Testkit remains verification library, no direct backup dependency or normal reachability. Owner libraries select only existing src/lib.rs roots, zero selected dev/build edges. No AP1 archive-format, migration, protected export, remote, backup promotion or new StoreID import branch.

Backup uses storage-api for exact scoped immutable bytes, eligible fresh isolated destination and publish/barrier evidence plus narrowly forwarded encoding-owned digest roles; checkpoint for pinned current authoritative cut and allocation ledger; WAL for verified sealed extent and exact record selector/locator; recovery for private exact read-only replay/validation; security for already authorized source/destination custody and scope; core for typed database/profile/lifecycle references; resource for charged pins/budget; error for typed refusal. Backup does not import concrete native provider, transaction, encoding, platform, AP1 or migration. Host alone supplies the selected existing concrete provider and owner factory ports; Core/composition never import backup or add an archive command to ordinary serving Ready.

Leaf-first candidate levels: [error] → [resource] → [numeric, platform, registry] → [core] → [types] → [encoding, mvcc, schema, security] → [catalog, storage-api] → [composition, model, storage-native, wal] → [checkpoint, transaction] → [recovery] → [backup] → [backup_restore]; testkit separately after types for verification.

The archive cell inherits the exact 181 selected mode3 companion paths and adds seven backup source modules and WAL archive.rs (189, including dev-only testkit); archive-enabled owners restrict their existing shared modules to the newly documented bounded archive branch. All other source exclusions in the base cell are unchanged; three unselected backup modules excluded here. Storage-api forwards the original encoding-owner structural digest/primitive roles only; no new direct edge.

Controlling design references: [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](examples/backup_restore/Cargo.toml.contract.md) · [backup.md](docs/implementation/crates/backup.md) · [75-d1c-implementation-gates.md](docs/implementation/75-d1c-implementation-gates.md) · [Cargo.toml.contract.md](crates/samueldb-encoding/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-error/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-resource/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-registry/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-core/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-numeric/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-types/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-platform/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-storage-api/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-schema/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-catalog/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-model/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-mvcc/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-security/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-transaction/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-storage-native/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-wal/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-checkpoint/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-recovery/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-composition/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-testkit/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-backup/Cargo.toml.contract.md).

**REQ-42F8BF40BA9BB76E4669-R162-01.** MUST admit the exact separately selected archive graph and feature/target matrix with no extra runtime/test dependencies or mutation of earlier cells.

**TEST-42F8BF40BA9BB76E4669-R162-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R162-01).** Proposed NotRun: compare candidate with injected AP1 dependency, embedded host target and testkit normal edge in separate trials; reject each altered cell while earlier exact graph untouched.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

No new workspace members or features from this revision. The existing selected cell remains byte-identical in its graph. A future protected target must independently resolve the approved exact crypto, entropy, memory custody and freshness authority normal/dev/build/macro/target edges and prove a sealed provider boundary. Crypto source rejection evidence appears in P-SAFE; it is not a dependency instruction. A protected logical implementation can be planned behind existing owner roles but cannot be described as D4 until provider boundary and exact profile/graph are specified. No new crate dependency from transaction to recovery or storage-native; recovery hands back typed evidence through already authorized owner interfaces.

Controlling design references: [52-safe-rust-and-contract-governance.md](docs/implementation/52-safe-rust-and-contract-governance.md) · [09-security-and-crypto-profile.md](docs/implementation/09-security-and-crypto-profile.md) · [170-p1r1-authority-backup-and-restore.md](docs/implementation/170-p1r1-authority-backup-and-restore.md).

**REQ-42F8BF40BA9BB76E4669-R163-01.** The workspace gate MUST reject any protected-profile activation inferred solely from a D1C-ID1 or archive-id1 lock/target result.

**TEST-42F8BF40BA9BB76E4669-R163-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R163-01).** NotRun: reuse successful archive-id1 design pin as proof for a proposed protected build with no locked custody provider; reject only the proposed cell and retain previous scope verdicts.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

Proposed G1-V-Q0 is a distinct native design build cell, using the same target/toolchain/edition/resolver anchors as G1-V, all 144 base library positions plus 15 Query positions; no changes to previously selected feature/default graphs. Direct Query normal edges only catalog/types/numeric/model/transaction/security/resource/error. Proposed optional normal edge from existing embedded example to Query q0-reference; use same existing host authority assembly and no Core→Query edge or new targets. Preserve original G1-V example invocation. Keep new host activation, locked target graph and private port agreement as scoped readiness checks. No runtime or D4 credit yet.

Controlling design references: [Cargo.toml.contract.md](crates/samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md) · [transaction.contract.md](crates/samueldb-transaction/src/transaction.contract.md).

**REQ-42F8BF40BA9BB76E4669-R164-01.** G1-V-Q0 MUST remain a separately opt-in cell with only the permitted additional edges and must not expand existing G1-V, D1C-ID1 or archive-id1 builds.

**TEST-42F8BF40BA9BB76E4669-R164-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R164-01).** NotRun: resolve original G1-V alone and proposed Q0 independently; only Q0 host contains Query; reject surprise index provider or shared-default feature union.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 165 — Parallel owner-contract reconciliation

Q0 design closure candidate keeps native x86_64-unknown-linux-gnu on host/target, edition 2021, resolver2, prior G1-V scoped package roles, default features off, zero external/build/proc-macro/no extra normal testkit. This cell adds Query normal catalog/types/numeric/model/transaction/security/resource/error; example first-party normal Query only. All other allowed project normal edges and verification-only testkit remain Rev156 graph. A narrow optional Core+Transaction extension design is proposed under explicit q0-reference host activation; the base g1-v path never gains the extension by implication. Exact feature names and compiler/lock/input evidence for an actual build remain separate from design; do not run all-features. Root forbids Query→Core, storage and index-api; no Core/Transaction→Query. No new source paths or binary. Run the scoped tests through the same typed host adapters after implementation; no alternative program with fabricated proof. Proposed target selector mapping (never all-features): example q0-reference requests the existing g1-v basis plus query/q0-reference, transaction/q0-read-extension and core/q0-read-extension. transaction/q0-read-extension requires its g1-v and propagates core/q0-read-extension over its existing Core edge; core/q0-read-extension requires its own g1-v. Query/q0-reference consumes the narrow Transaction extension over its existing proposed Transaction edge and requests the other seven g1-v owner roles. Explicitly select this build independent of the older three handoff cells. A standalone unit that cannot satisfy its g1-v and required parent extensions refuses capability negotiation. This is a named design proposal, not actual Cargo metadata or release qualification.

Controlling design references: [database.contract.md](crates/samueldb-core/src/database.contract.md) · [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-query/Cargo.toml.contract.md) · [361-r053-query-implementation-handoff.md](docs/implementation/361-r053-query-implementation-handoff.md).

**REQ-42F8BF40BA9BB76E4669-R165-01.** The workspace MUST verify separate baseline and Q0 graph cells and reject any unexpected normal/test/build edge or feature leakage between them.

**TEST-42F8BF40BA9BB76E4669-R165-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R165-01).** NotRun: baseline g1-v host resolves without Query; candidate opts in exact Query plus bridge; negative test adds Query→Core or runtime testkit and rejects before capability reporting.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 166 — Architecture and owner boundary reconciliation

Distinct default-off cell mapping retained: embedded/q0-reference enables prior volatile g1-v, query/q0-reference, transaction/q0-read-extension, core/q0-read-extension. Existing normal edges only except introduced example→Query. Do not resolve all-features; exact normal Query dependencies and 15 selected source positions from its manifest, all other targets as prior admitted handoff cell.

Controlling design references: [Cargo.toml.contract.md](crates/samueldb-core/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-transaction/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md).

**REQ-42F8BF40BA9BB76E4669-R166-01.** Root cell MUST demonstrate unchanged baseline selection and distinct selected Q0 graph; reject Core→Transaction/Query, Query→Core, runtime testkit, concrete index or external/build dependency.

**TEST-42F8BF40BA9BB76E4669-R166-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R166-01).** NotRun: Resolve baseline without Q0, candidate without frontend, then inject reverse dependency and verify unsupported before reporting capability.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Documentary gate for G1-V-Q0 only: exact previous 144 G1-V selected-library companions and 15 new Query companions (159 including verification-only testkit), same native x86_64-unknown-linux-gnu, edition2021/resolver2, prior ABI and no default features. Exact host additions are q0-reference forwarding g1-v plus Query/q0-reference, Transaction/q0-read-extension and Core/q0-read-extension. Existing Transaction→Core carries its extension; Query→Transaction uses the extension over its already named edge and the other seven owner roles retain g1-v. Core accepts the optional generic bridge only over its existing registry/resource/error roles. No direction from Core/Transaction to Query or Query to Core/storage/index; no network/filesystem functionality. Existing example host and separately selected tests; proposed compilation, lock hashes and Safe Rust conformance are distinct implementation evidence (NotRun). Q0 verification cell opts into the existing embedded host q0-reference and reuses only the named isolation and resource_isolation integration targets for the new Q0 branches, over the same normal owner graph and original dev-only testkit/encoding edges. Verification targets designate the independent branch; never auto-discover targets or claim existing g1-v invocations ran these cases. Existing G1-V remains independently tested with all five prior targets; no additional test source path or normal edge.

Controlling design references: [361-r053-query-implementation-handoff.md](docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](crates/samueldb-query/Cargo.toml.contract.md) · [database.contract.md](crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](crates/samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md) · [isolation.contract.md](tests/integration/isolation.contract.md) · [resource_isolation.contract.md](tests/integration/resource_isolation.contract.md).

**REQ-42F8BF40BA9BB76E4669-R167-01.** The scoped Q0 design MUST retain exact named feature and source closure and compare it independently from runtime execution evidence and previous feature groups.

**TEST-42F8BF40BA9BB76E4669-R167-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R167-01).** NotRun: compare default and g1-v graph with separately enabled Q0; reject activation if source index misses any of fifteen planned paths, introduces reverse edge, or puts testkit on an ordinary host normal edge.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

SQL0-Q0 proposed scoped design closure: prior Q0 plus six explicitly selected Query companions (165 planned library positions including verification-only testkit). Query direct edges and Q0 release authority unchanged. Existing embedded host activated only by explicit profile; select its existing optional normal Query edge and only the SQL0-Q0 feature forwarding with Q0 extension chain. Build host/target x86_64-unknown-linux-gnu, edition2021/resolver2, same source-role basis as Q0; no other selected language packages, external packages, macro or build units. Default/Q0-only old cell unchanged. SDL still requires separate receiving Query optional language-api path, even if its planned standalone parser admits compatible syntax. Compiler and runtime conformance are later evidence.

Controlling design references: [361-r053-query-implementation-handoff.md](docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-query/Cargo.toml.contract.md) · [97-sql0-dialect-and-entry.md](docs/implementation/97-sql0-dialect-and-entry.md).

**REQ-42F8BF40BA9BB76E4669-R168-01.** The design graph MUST remain acyclic and identical in direct packages to Q0 with six additional Query module selections only.

**TEST-42F8BF40BA9BB76E4669-R168-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R168-01).** NotRun: compare SQL0-Q0 candidate graph and exact source membership to Q0; candidate differs at precisely six modules and selected feature flags, not normal/test/build edges. A host selector accidentally unifying SDL or tested broad SQL0 must fail qualification.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Scoped SDL-Q0: native x86_64-unknown-linux-gnu host/target, edition2021/resolver2, baseline G1-V-Q0 159 plus nine SDL and six neutral paths (174 including verification-only testkit). Exact normal graph delta: Query→language-api; SDL→language-api/error/resource; language-api→error; embedded→SDL. Existing host→Query and prior Q0 owner graph unchanged; no Query→SDL, SDL→Query or host→neutral. Query/sdl0-q0 adds q0-reference and language-api/neutral-sdl0-q0; SDL/sdl0-q0 selects language-api/neutral-sdl0-q0 and baseline error/resource features. Embedded/sdl0-q0 forwards both and its q0-reference independently. All default off. Select only existing host and explicit verification targets, no new external/dev/build normal path. Actual compiled source/lock/toolchain/features/link outputs remain D5 NotRun.

Controlling design references: [105-sdl-foundation-and-workspace.md](docs/implementation/105-sdl-foundation-and-workspace.md) · [361-r053-query-implementation-handoff.md](docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/languages/samueldb-language-api/Cargo.toml.contract.md).

**REQ-42F8BF40BA9BB76E4669-R169-01.** Workspace MUST resolve a distinct exact SDL-Q0 profile with the 15 additional companion paths and the named optional dependency changes without making any profile union or default activation.

**TEST-42F8BF40BA9BB76E4669-R169-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R169-01).** NotRun: compare prior Q0, narrow SQL, and SDL graph/source matrices; hidden dependency from Query to SDL or host-to-neutral edge fails expected scope.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

For sqlj1-local use same native x86_64-unknown-linux-gnu host and target, edition 2021/resolver 2 and independently selected explicit owner features. Design graph identical to prior narrow SQL normal graph; no SDL, language-api, index or extra deps. Prior Q0 159 (including testkit verification role), plus six shared SQL module positions and one existing Join leaf = 166 selected plan positions. Existing embedded host normal Query edge only in the scoped cell. Query activates q0-reference privately plus two-role Transaction extension via its existing edge; Transaction forwards approved Core q0-read-extension on its existing edge. Existing tests use previously planned dev edges, no new normal targets, no broad automatic selector. Actual lock/build/safe source/workload data NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-transaction/Cargo.toml.contract.md).

**REQ-42F8BF40BA9BB76E4669-R170-01.** Workspace MUST preserve exact 166 planned library paths and prior direct graph, and isolate sqlj1-local from older public frontends.

**TEST-42F8BF40BA9BB76E4669-R170-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R170-01).** NotRun: verify join-only source inventory delta is exactly one leaf against shared SQL+Q0 design; candidate adding an index or Query edge from Transaction is ineligible.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

G1-V-AGG0 scoped design: same native x86_64-unknown-linux-gnu host and target, edition2021/resolver2, defaults off. Q0 original 159 selected planned library companions plus one aggregation leaf =160 including verification-only testkit. Retain exact Q0 host/Query direct edges and feature limits; existing Host agg0-global forwards its q0-reference and query/agg0-global. Query agg0-global implies q0-reference, unchanged Core/Transaction checked bridge. No new packages/edges, fixture-only source, external/build or target executable, locale, tooling or storage format. Keep other qualified cells isolated; actual build, lock and runtime checks NotRun.

Controlling design references: [361-r053-query-implementation-handoff.md](docs/implementation/361-r053-query-implementation-handoff.md) · [aggregation.contract.md](crates/samueldb-query/src/execution/aggregation.contract.md) · [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-query/Cargo.toml.contract.md).

**REQ-42F8BF40BA9BB76E4669-R171-01.** The planned aggregate build MUST admit only the single named source delta over existing Q0 plan and preserve independent earlier invocations.

**TEST-42F8BF40BA9BB76E4669-R171-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R171-01).** NotRun: compare feature/source graph output for native reference and agg0-global; expected delta one selector and one source path, no other role, reverse edge or SQL/SDL.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

GROUP0 design uses x86_64-unknown-linux-gnu native target/host, edition2021/resolver2 and the same 160 existing selected library companion positions as G1-V-AGG0 including verification-only testkit. Same eight Query direct normal edges, no extra package, role, module, or active runtime path. Distinct explicit embedded/agg0-grouped → query/agg0-grouped and host q0-reference; existing Core and Transaction bridge exactly Q0. Query agg0-grouped implies q0-reference, not global public mode. Keep old graph independent and do not enable all-features. Real Cargo compile/lock and observed authority cases are later evidence.

Controlling design references: [222-p054-exact-sql-grouping.md](docs/implementation/222-p054-exact-sql-grouping.md) · [361-r053-query-implementation-handoff.md](docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-query/Cargo.toml.contract.md).

**REQ-42F8BF40BA9BB76E4669-R172-01.** Workspace MUST register GROUP0 as a distinct design scope over the same exact existing paths, never count shared source positions again or change prior selected cells.

**TEST-42F8BF40BA9BB76E4669-R172-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R172-01).** NotRun: compare isolated global and grouped plans, reject any extra source, normal provider or grouped default before accepting feature compatibility.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 180 — Proposed native offline fixture build tuple

Proposed new isolated fixture shape in the existing app manifest companion only. Reviewed graph has three proposed project package units plus one approved-in-design external digest package, four proposed direct normal edges, isolated tests and no profile union. This design does not register the verifier in the active workspace/member list, change defaults, or reuse G1-V/native approvals. No package or source mutation.

Controlling design references: [Cargo.toml.contract.md](apps/samueldb-archive-verify/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-resource/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-error/Cargo.toml.contract.md) · [Cargo.lock.contract.md](Cargo.lock.contract.md) · [327-r048-workspace-activation-and-authority.md](docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](docs/ci-cd/BUILD.md).

**REQ-42F8BF40BA9BB76E4669-R180-01.** Workspace authority MUST keep the baseline default graph unchanged by the Rev180 fixture build proposal.

**TEST-42F8BF40BA9BB76E4669-R180-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R180-01).** Compare design-expected baseline selection before and after making the separate U1-F review record; an added default member, feature, lock or selected unit is a blocked change.


## Revision 189 — Proposed Q0-ORDER1 typed scope and host handoff

Q0-ORDER1 is a prospective optional host/Query cell over the already proposed Q0 graph, no workspace member, feature default, dependency package or lock change. Planned source scope is not an actual manifest or compile proof. Future activation only through the separately approved exact host and closure review under existing build authority.

Controlling design references: [Cargo.toml.contract.md](crates/samueldb-query/Cargo.toml.contract.md) · [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md) · [327-r048-workspace-activation-and-authority.md](docs/implementation/327-r048-workspace-activation-and-authority.md) · [361-r053-query-implementation-handoff.md](docs/implementation/361-r053-query-implementation-handoff.md).

**REQ-42F8BF40BA9BB76E4669-R189-01.** Root workspace design MUST preserve the existing ordinary graph and treat the optional proposed cell separately from actual activation.

**TEST-42F8BF40BA9BB76E4669-R189-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R189-01).** O-31: compare unchanged baseline graph and proposed ordered graph; any extra target/member or hidden feature fails review.


## Revision 195 — Candidate design closure

Root design-only activation matrix supplement. Approve separately named verification-only or synthetic example target records only; previous G1-V, D1C-ID1, archive, Q0/SQL/SDL/ordered/other approved cells remain byte-equivalent in their existing exact owner source graphs. Root stays virtual: no new source/runtime target. New example package members are existing examples/arbitrary_precision, examples/relational, examples/transactions, one existing src/main.rs each, exact direct edges in local manifests. New fuzz member is existing fuzz, only four explicit safe standard test target paths with exclusive optional normal edge features inside isolated verification-only package; no product runtime dependency reaches it. Previously approved protocol semantic cell retains six Protocol+eight Resource+seven Error owner paths, adds only its two selected compatibility test entries; previous embedded semantic cell retains every existing owner path, adds only explicit chosen test entry under the matching named selector. No Cargo source, workspace member activation, lock or release action. Exact role extension is each listed existing target file only; inherited normal owner role inventories are the exact approved per-cell lib.rs module lists and root records, never owner-wide union. In pure numerical standalone example reuse exactly 13 Numeric+8 Resource+7 Error source roles; no host/engine. In full local examples reuse the existing G1-V embedded normal owner closure without the embedded binary, replacing it with the explicitly named example binary, no testkit. Fuzz inherits only transitive selected owner source-role sets reached by the direct exact edge table; no further package or source-role inference.

Embedded targets:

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

Standalone target matrix (each existing exact target path and role):
- EXAMPLE-ARBITRARY_PRECISION-G1V: Use owner public checked constructors and parsing/arithmetic/conversion, not an invented numeric carrier or an arbitrary precision CLI. Fixed synthetic typed output record contains case label, exact digit/component text and disposition; no database or provider, no external input. Use independently expected literal values and stage complete result before emitting the synthetic report. Cancel/refusal reports no valid partial calculation. Proposed exact package samueldb-example-arbitrary-precision, existing binary name arbitrary_precision, path src/main.rs in examples/arbitrary_precision/Cargo.toml, native x86_64-unknown-linux-gnu, edition2021, workspace resolver2, feature g1-v defaults off forwarded precisely to each selected owner. Normal direct edges numeric, resource, error; no dev, build, external or macro edges, no auto-discovery or new source path. All transitive roles inherit the already approved G1-V owner graph, no workspace feature union or testkit runtime reachability. A new example package is a distinct selected build cell, not a dependency of the existing embedded runtime.
- EXAMPLE-RELATIONAL-G1V: Use public Core factory with selected reusable Transaction-owned EnginePort and storage-memory provider, just as approved embedded host. Open fresh volatile fixture, create one Relation items with exact Integer PK, nonnullable Integer value; perform explicit typed full-row Put and pinned read. This is a sample of first-profile single relation and PK, not insert-only duplicate-key semantics, foreign-key, join, arbitrary SQL or generic update semantics. Proposed exact package samueldb-example-relational, existing binary name relational, path src/main.rs in examples/relational/Cargo.toml, native x86_64-unknown-linux-gnu, edition2021, workspace resolver2, feature g1-v defaults off forwarded precisely to each selected owner. Normal direct edges core, registry, resource, error, transaction, storage-memory, types, numeric, model, schema, security; no dev, build, external or macro edges, no auto-discovery or new source path. All transitive roles inherit the already approved G1-V owner graph, no workspace feature union or testkit runtime reachability. A new example package is a distinct selected build cell, not a dependency of the existing embedded runtime.
- EXAMPLE-TRANSACTIONS-G1V: Open only volatile G1-V, construct through same reusable owner factory, stage two independent relation rows under one admitted writer and demonstrate coherent publish or none using an external immutable read. No nested savepoint or durable unknown-outcome retry in this branch. Proposed exact package samueldb-example-transactions, existing binary name transactions, path src/main.rs in examples/transactions/Cargo.toml, native x86_64-unknown-linux-gnu, edition2021, workspace resolver2, feature g1-v defaults off forwarded precisely to each selected owner. Normal direct edges core, registry, resource, error, transaction, storage-memory, types, numeric, model, schema, security; no dev, build, external or macro edges, no auto-discovery or new source path. All transitive roles inherit the already approved G1-V owner graph, no workspace feature union or testkit runtime reachability. A new example package is a distinct selected build cell, not a dependency of the existing embedded runtime.
- FUZZ-NUMERIC_PARSE:  numeric_parse at fuzz_targets/numeric_parse.rs in samueldb-reference-fuzz; feature fuzz-g1v-numeric only, normal optional edges numeric, resource, error with g1-v; zero dev/build/external and no product reachability.
- FUZZ-ENCODING_DECODE:  encoding_decode at fuzz_targets/encoding_decode.rs in samueldb-reference-fuzz; feature fuzz-g1v-cv1 only, normal optional edges encoding, types, numeric, resource, error with g1-v; zero dev/build/external and no product reachability.
- FUZZ-QUERY_PARSE:  query_parse at fuzz_targets/query_parse.rs in samueldb-reference-fuzz; feature fuzz-sdl0 only, normal optional edges sdl, language-api, resource, error with sdl0-q0 on SDL, neutral-sdl0-q0 on language-api; g1-v on Resource/Error; zero dev/build/external and no product reachability.
- FUZZ-PROTOCOL_DECODE:  protocol_decode at fuzz_targets/protocol_decode.rs in samueldb-reference-fuzz; feature fuzz-w1-inert only, normal optional edges protocol, resource, error with w1-inert-reference on Protocol; existing g1-v Resource/Error; zero dev/build/external and no product reachability.

Controlling design references: [ARCHITECTURE.md](docs/ARCHITECTURE.md) · [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-protocol/Cargo.toml.contract.md) · [Cargo.toml.contract.md](fuzz/Cargo.toml.contract.md) · [Cargo.toml.contract.md](examples/arbitrary_precision/Cargo.toml.contract.md) · [Cargo.toml.contract.md](examples/relational/Cargo.toml.contract.md) · [Cargo.toml.contract.md](examples/transactions/Cargo.toml.contract.md) · [main.contract.md](examples/arbitrary_precision/src/main.contract.md) · [main.contract.md](examples/relational/src/main.contract.md) · [main.contract.md](examples/transactions/src/main.contract.md) · [encoding_decode.contract.md](fuzz/fuzz_targets/encoding_decode.contract.md) · [numeric_parse.contract.md](fuzz/fuzz_targets/numeric_parse.contract.md) · [protocol_decode.contract.md](fuzz/fuzz_targets/protocol_decode.contract.md) · [query_parse.contract.md](fuzz/fuzz_targets/query_parse.contract.md) · [driver_protocol.contract.md](tests/compatibility/driver_protocol.contract.md) · [schema_versions.contract.md](tests/compatibility/schema_versions.contract.md) · [storage_formats.contract.md](tests/compatibility/storage_formats.contract.md) · [w1_scoped_sessions.contract.md](tests/compatibility/w1_scoped_sessions.contract.md) · [live_authorization.contract.md](tests/fault/live_authorization.contract.md) · [process_crash.contract.md](tests/fault/process_crash.contract.md) · [storage_failure.contract.md](tests/fault/storage_failure.contract.md) · [composition_profiles.contract.md](tests/integration/composition_profiles.contract.md) · [security_isolation.contract.md](tests/integration/security_isolation.contract.md) · [authorization.contract.md](tests/security/authorization.contract.md) · [malformed_inputs.contract.md](tests/security/malformed_inputs.contract.md) · [tenant_isolation.contract.md](tests/security/tenant_isolation.contract.md).

**REQ-42F8BF40BA9BB76E4669-R195-01.** Root MUST enforce the exact previously approved per-owner module selections and these new separately proposed unit target/edge records; no extra role, broad profile, cross-selector feature union or runtime test reachability is authorized.

**TEST-42F8BF40BA9BB76E4669-R195-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R195-01).** NotRun: review each independent candidate against exact root and owner module inventory, declared normal/dev/build and feature selectors, verifying that the only new selected source roles are listed existing harness/example entries, then refuse added role, accidental testkit product linkage or feature-union. Actual selected Cargo graph and observations remain NotRun.

**Design handoff disposition:** Proposed design declaration only, existing owner scopes retained; exact new verification target authorization required.

**Remaining gate:** Owner review and approval of target matrix, implementation/actual selected unit evidence NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

Root design-only additional verification scopes: ordinary owner source/edge/feature groups remain unchanged. Private cfg(test) additions use existing unit target and exact selector only, no new package/source location or separate integration target: tests/compatibility/extension_versions.rs under crates/samueldb-extension-api/src/compatibility.rs selector ext0-bool-desc; tests/compatibility/opaque_outcome_adapters.rs under crates/samueldb-client/src/transaction.rs selector client-exchange0-reference; tests/fault/distributed_prepared_recovery.rs under crates/samueldb-distributed/src/lib.rs selector dt1-ledger0-reference; tests/integration/distributed_consistency.rs under crates/samueldb-distributed/src/lib.rs selector dist-cut0-reference; tests/fault/network_partition.rs under crates/samueldb-cluster/src/lib.rs selector joint-count0-reference; tests/fault/offline_reconnect_disposition.rs under crates/samueldb-sync/src/lib.rs selector off1-settle0-reference; tests/integration/offline_scope_and_merge.rs under crates/samueldb-sync/src/lib.rs selector off1-settle0-reference; tests/fault/replica_failure.rs under crates/samueldb-replication/src/lib.rs selector repl-model0-reference; tests/integration/adaptive_shadow_and_rollback.rs under crates/samueldb-adaptive/src/lib.rs selector adaptive-local1; tests/integration/physical_adaptation.rs under crates/samueldb-adaptive/src/lib.rs selector adaptive-local1; tests/integration/repartitioning_maintenance_and_signals.rs under crates/samueldb-adaptive/src/lib.rs selector adaptive-local1; tests/integration/advanced_feature_contracts.rs under crates/samueldb-migration/src/branch_merge.rs selector mig-plan-v1; tests/integration/distributed_faults.rs under crates/samueldb-distributed/src/rebalance.rs selector dist-cut0-reference; tests/integration/document_graph_authority.rs under crates/samueldb-model/src/graph/traversal.rs selector model-graph1-path-pure; tests/integration/exact_intervals_and_units.rs under crates/samueldb-numeric/src/measurement_context.rs selector numeric-unit-meas-local1; tests/integration/exact_units_and_comparison.rs under crates/samueldb-numeric/src/units.rs selector numeric-unit-meas-local1; tests/integration/federation.rs under crates/samueldb-client/src/foreign_source.rs selector client-exchange0-reference; tests/integration/outbox_interchange_and_federation.rs under crates/samueldb-client/src/foreign_source.rs selector client-exchange0-reference; tests/integration/forecast_explain_rebuild.rs under crates/samueldb-adaptive/src/prediction.rs selector adaptive-local1; tests/integration/frontier_and_membership.rs under crates/samueldb-cluster/src/membership.rs selector joint-count0-reference; tests/integration/governance_authority.rs under crates/samueldb-governance/src/lib.rs selector gov0-evidence; tests/integration/idempotency_and_delivery_receipts.rs under crates/samueldb-stream/src/lib.rs selector stream1-step0-reference; tests/integration/multimodal_assets.rs under crates/samueldb-model/src/media/selector.rs selector model-media1-range-pure; tests/integration/numeric_extended_profiles.rs under crates/samueldb-numeric/src/complex.rs selector numeric-crat-local1; tests/integration/operational_interfaces.rs under crates/samueldb-observability/src/lib.rs selector obs0-scalar; tests/integration/policy_extension_profiles.rs under crates/samueldb-extension-api/src/lib.rs selector ext0-bool-desc; tests/integration/portable_functions.rs under crates/samueldb-extension-api/src/portable_function.rs selector ext0-bool-desc; tests/integration/rounded_symbolic_and_ad.rs under crates/samueldb-numeric/src/expression.rs selector numeric-dag-ad-local1; tests/integration/sdl_editor_and_migration_profiles.rs under crates/languages/samueldb-sdl/src/formatter.rs selector sdl-fmt1-q0-syntax; tests/integration/sparse_views_and_ocr_exports.rs under crates/samueldb-model/src/tensor/sparsity.rs selector model-coo1-lookup-pure; tests/integration/storage_reorganization_and_repair.rs under crates/samueldb-storage-lsm/src/compaction.rs selector lsm-v1; tests/integration/subscription_restart.rs under crates/samueldb-stream/src/restart_resume.rs selector stream1-step0-reference; tests/integration/temporal_and_spatial_profiles.rs under crates/samueldb-model/src/spatial/geometry.rs selector model-sp1-box-pure; tests/security/defensive_assurance.rs under crates/samueldb-extension-api/src/manifest.rs selector ext0-bool-desc; tests/integration/archive_format_parity.rs under apps/samueldb-archive-verify/src/reader.rs selector u1-f. New optional synthetic example package members are existing examples/graph and examples/vector with their exact pure Model selector and direct-edge matrix in local manifests, no defaults or owner/provider edges. No code, actual Cargo manifest or runtime activation. Joint pending scope QUERY-MEDIAQ1-fusion-fixture: exact cfg(test)-only tests/integration/media_search.rs child of crates/samueldb-query/src/execution/media_search.rs under query-mediaq1-fusion-fixture, no extra edge, target or ordinary source. Joint pending scope MODEL-MEDIA-LINEAGE1-fixture: exact cfg(test)-only tests/integration/media_extraction.rs child of crates/samueldb-model/src/media/extraction_result.rs under model-media-lineage1-fixture, no extra edge, target or ordinary source. Joint pending scope MODEL-MEDIA-LINEAGE1-fixture: exact cfg(test)-only tests/integration/multimodal_qualification.rs child of crates/samueldb-model/src/media/review.rs under model-media-lineage1-fixture, no extra edge, target or ordinary source. Joint pending scope MODEL-DOC1-set-proposal plus DOC1-TYPED: exact cfg(test)-only tests/integration/typed_document_patch.rs child of crates/samueldb-model/src/document/update.rs under model-doc1-set-proposal, no extra edge, target or ordinary source. Joint MODEL-SCI1-observation-pure / model-sci1-observation-pure verification-only proposal: private child tests/integration/scientific_descriptors.rs of crates/samueldb-model/src/scientific/dataset.rs cfg(test) only, no ordinary exposure or extra edges. Joint AP1-S1 with exact stored-byte digest Encoding subcell / ap1-s1 verification-only proposal: private child tests/integration/portability.rs of crates/samueldb-archive-format/src/ap1/verify/mod.rs cfg(test) only, no ordinary exposure or extra edges.

Controlling design references: [ARCHITECTURE.md](docs/ARCHITECTURE.md) · [Cargo.toml.contract.md](crates/samueldb-extension-api/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-client/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-distributed/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-cluster/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-sync/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-replication/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-adaptive/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-migration/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-model/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-numeric/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-governance/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-stream/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-observability/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-storage-lsm/Cargo.toml.contract.md) · [Cargo.toml.contract.md](apps/samueldb-archive-verify/Cargo.toml.contract.md) · [Cargo.toml.contract.md](examples/graph/Cargo.toml.contract.md) · [Cargo.toml.contract.md](examples/vector/Cargo.toml.contract.md) · [media_search.contract.md](tests/integration/media_search.contract.md) · [media_search.contract.md](crates/samueldb-query/src/execution/media_search.contract.md) · [Cargo.toml.contract.md](crates/samueldb-query/Cargo.toml.contract.md) · [media_extraction.contract.md](tests/integration/media_extraction.contract.md) · [extraction_result.contract.md](crates/samueldb-model/src/media/extraction_result.contract.md) · [multimodal_qualification.contract.md](tests/integration/multimodal_qualification.contract.md) · [review.contract.md](crates/samueldb-model/src/media/review.contract.md) · [typed_document_patch.contract.md](tests/integration/typed_document_patch.contract.md) · [update.contract.md](crates/samueldb-model/src/document/update.contract.md) · [scientific_descriptors.contract.md](tests/integration/scientific_descriptors.contract.md) · [dataset.contract.md](crates/samueldb-model/src/scientific/dataset.contract.md) · [portability.contract.md](tests/integration/portability.contract.md) · [mod.contract.md](crates/samueldb-archive-format/src/ap1/verify/mod.contract.md) · [Cargo.toml.contract.md](crates/samueldb-archive-format/Cargo.toml.contract.md).

**REQ-42F8BF40BA9BB76E4669-R196-01.** The root MUST retain each exact approved existing owner semantic graph and independently register only the stated one private fixture source path or one synthetic example target for each scoped candidate.

**TEST-42F8BF40BA9BB76E4669-R196-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R196-01).** NotRun: compare old normal/selected unit graphs against exact appended attachment and examples matrix; wrong feature, duplicate same-path registration, new runtime edge or combined selectors fail admission. Actual toolchain and runtime evidence remains separate.

**Design handoff disposition:** New private test inclusion and pure example target proposals only; scope approval pending.

**Remaining gate:** No actual Cargo/build/test permission; verify exact source/graph before authorized implementation..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

Rev197 verification proposals only. New example existing examples/document solely src/main.rs under doc1-carrier-example and exact normal edges in local manifest. New explicit tests/integration/kv_cas_and_pinned_range.rs target in examples/embedded under existing g1-v host graph. Private unit source attachments under d1c-id1 Encoding decoder (fuzz/fuzz_targets/schema_parse.rs), d1c-id1 WAL record (fuzz/fuzz_targets/wal_replay.rs), sdl-w1-syntax SDL lowering/write (tests/integration/typed_language_effects.rs), each exactly one test-only child, no separate integration/fuzz target. New isolated SDL-PROC0 syntax private role graph eight SDL+six neutral Language API+15 Resource/Error existing source roles, separate default-off selector and one tests/integration/sdl_bounded_procedure.rs private unit child. Prior owner scopes, exact ordinary graph and fuzz matrix unchanged. No member/role automatic discovery, provider or new executable except explicitly proposed document example. All design only.

Controlling design references: [ARCHITECTURE.md](docs/ARCHITECTURE.md) · [Cargo.toml.contract.md](Cargo.toml.contract.md) · [BUILD.md](docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](crates/languages/samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](examples/document/Cargo.toml.contract.md) · [Cargo.toml.contract.md](examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-wal/Cargo.toml.contract.md) · [Cargo.toml.contract.md](crates/samueldb-encoding/Cargo.toml.contract.md).

**REQ-42F8BF40BA9BB76E4669-R197-01.** Root verification register MUST keep each named existing profile graph unchanged, account only explicit listed new target or private fixture source, and reject hidden or duplicate same-path graph activation.

**TEST-42F8BF40BA9BB76E4669-R197-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R197-01).** NotRun: compare exact document example target, native KV test, three existing owner private fixture source attachments and separate PROC0 selected private graph independently against existing scope records; reject duplicate integration declaration of each private child, mixed procedure selectors or new normal provider edge.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Proposal approval and actual Cargo graph, toolchain and runtime test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 213 — Owner-approved embedded host edge clarification

The owner explicitly approved exactly two additional optional **direct normal** edges for the existing embedded host only: `examples/embedded → samueldb-platform` and `examples/embedded → samueldb-storage-api`. This clarifies and supersedes only the narrower embedded host edge row in R156; the baseline owner-library graph and earlier optional profile design selections remain unchanged. Platform is needed to construct the actual host-qualified volatile memory allocator. Storage API supplies the actual `BoundG1vEncoder` injected into the existing Transaction adapter. These are public owner interfaces; no hidden re-export, direct private mutation or test adapter. Both edges use existing path dependencies, defaults false and the exact selected `g1-v` predicate. No new external package, build/proc-macro dependency, provider, runtime policy, durable/crypto/network/Query activation.

Workspace member identity is `samueldb-example-embedded` at the existing `examples/embedded` path, explicitly selected, publish false, default-off. Preserve the 16 production-library default members; Testkit and the embedded host are not runtime defaults. Effective normal host edges are the original 11 plus exactly these two; existing verification-only Testkit/Encoding edges and the five R158 named test targets remain separate. Native x86_64-unknown-linux-gnu / Rust 1.97.1, edition 2021 and resolver 2 remain the local candidate tuple. No full G1-V acceptance, independently trusted hosted CI-1, D0 relaxation or repository protection change follows from this approval.

**REQ-42F8BF40BA9BB76E4669-R213-01.** MUST enforce the exact reviewed host-only direct-edge/feature/target boundary and preserve all earlier independent designs.

**TEST-42F8BF40BA9BB76E4669-R213-01 (separate local evidence; documentary NotRun).** Inspect root members/default-members and the exact host manifest after lock regeneration. Require 18 workspace members (16 libraries in defaults, Testkit and embedded explicit-only), 13 approved host normal edges and exactly two prior dev edges; reject a Query or other optional/external/build edge, wrong target, host in default-members or testkit in normal graph. Verify exact locked selected resolution. Hosted and release qualification remain NotRun.

## Revision 216 — approved static Q0 binding and exact graph

Add the existing planned Query library as the nineteenth workspace member (not a default member). Preserve all sixteen existing default runtime library members. Explicit embedded/q0-reference selects Query/q0-reference and the Core/Transaction extension; Transaction also forwards the existing Security edge extension for typed attempt binding. Query retains exactly eight normal edges. Registry remains below Core and no Query→Core/provider/reverse edge is introduced. Existing five host integration targets remain; only the planned security_isolation and live_authorization tests are selected by Q0.

**REQ-42F8BF40BA9BB76E4669-R216-01.** The exact approved Q0 cell MUST preserve the earlier baseline and default-off closure; only the named new library and existing host opt-in edge become eligible.

**TEST-42F8BF40BA9BB76E4669-R216-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R216-01).** Compare locked metadata and actual builds for default-off, ordinary G1-V and explicit Q0; prove exact direct edges, features, source roles and host test paths. Reject an unapproved edge or normal Testkit dependency. Local selected evidence is independently recorded, not a hosted qualification.


## Revision 219 — Owner-approved SDL0 integration

**REQ-42F8BF40BA9BB76E4669-R219-01.** Native SDL0 selection adds exactly two already registered language crates as default-off workspace members. Existing sixteen default members are unchanged. SDL0-only adds six normal edges and two crates relative to typed Q0, preserving all prior selected profiles; no unapproved graph union, third-party dependency or build script.

**TEST-42F8BF40BA9BB76E4669-R219-01 (NotRun; verifies REQ-42F8BF40BA9BB76E4669-R219-01).** Compare locked exact graph for off, ordinary G1-V, Q0, SQL0, and SDL0; require separately selected features and reject forbidden mixed language execution.

Existing broad maturity and historical evidence remain unchanged.


## Rev222 — independently selected durable prerequisites

**REQ-42F8BF40BA9BB76E4669-R222-01.** The existing planned WAL, storage-native and recovery packages are explicit default-off members only; there are 24 members and exactly the 16 prior defaults. Each independently selected synthetic owner subprofile admits only its named source set and direct dependency closure. All prior G1-V, Query and language selectors and embedded host edges remain unchanged. No D1C, checkpoint publication, real disk I/O, lock/repair, crypto or provider activation.

**TEST-42F8BF40BA9BB76E4669-R222-01 (NotRun in the design; verifies REQ-42F8BF40BA9BB76E4669-R222-01).** Compare resolved edge identities, defaults and compiler-selected Rust roles for all prior profiles against Rev221 and the new scoped cells against their exact owner manifests; reject new external/build dependencies or any new default member. Actual local evidence is in the separate verification register. No hosted/operational profile is qualified.


## Rev224 — D1C WAL and native recovery prerequisites

**REQ-42F8BF40BA9BB76E4669-R224-01.** Rev224 adds only the existing planned Checkpoint crate as an explicit default-off member (25 total, previous 16 defaults unchanged). Mode3 selected WAL/storage-native/checkpoint/transaction/recovery edges exactly R160, no new external dependency beyond previously approved Encoding SHA-256 edge. D1C selected private fixture library graph remains distinct from ordinary volatile/Query and synthetic lanes; no new public runtime host or production activation.

**TEST-42F8BF40BA9BB76E4669-R224-01 (NotRun in design; verifies REQ-42F8BF40BA9BB76E4669-R224-01).** Compare exact normal/build/dev graph and compiler source sets for D1C; previous profile active edges and defaults unchanged, no compute-sha256 selection in previous G1-V. Actual local verification separate; full production durability remains unqualified.


## Revision 235 — Consolidated local workspace integration

The existing 25 members and 16 default members are retained; add exactly 31 independently selected local packages. Each newly admitted package has its exact approved colocated manifest, explicit selector and test inventory. Default feature sets remain empty, incompatible cell unions still refused. New package members:

- `apps/samueldb-admin`
- `crates/samueldb-adaptive`
- `crates/samueldb-archive-format`
- `crates/samueldb-backup`
- `crates/samueldb-cdc`
- `crates/samueldb-cli`
- `crates/samueldb-client`
- `crates/samueldb-cluster`
- `crates/samueldb-composition`
- `crates/samueldb-config`
- `crates/samueldb-distributed`
- `crates/samueldb-extension-api`
- `crates/samueldb-governance`
- `crates/samueldb-index-api`
- `crates/samueldb-index-btree`
- `crates/samueldb-index-hash`
- `crates/samueldb-index-inverted`
- `crates/samueldb-index-spatial`
- `crates/samueldb-index-vector`
- `crates/samueldb-ingestion`
- `crates/samueldb-migration`
- `crates/samueldb-observability`
- `crates/samueldb-protocol`
- `crates/samueldb-replication`
- `crates/samueldb-server`
- `crates/samueldb-storage-btree`
- `crates/samueldb-storage-columnar`
- `crates/samueldb-storage-lsm`
- `crates/samueldb-stream`
- `crates/samueldb-sync`
- `examples/arbitrary_precision`

This is explicit default-off local implementation candidate admission only; no hosted CI qualification, release, deployment, public provider or encryption activation. Actual execution and graph evidence are separately recorded.


## Revision 236 — Integrated local selected workspace

The local integrated workspace now includes the three new actual verification and owner package members apps/samueldb-archive-verify, fuzz, and sdks/rust. The exact prior 16 default members are unchanged. New selected profiles remain explicit and mutually exclusive where required; no provider activation or blanket all-features union. All final selected build/test evidence is recorded separately for this frozen candidate. The verification-only fuzz package admits only the three implemented source targets; its unqualified standalone CV1 target remains held. No production release or CI policy change.


## Revision 237 — Integrated local workspace and approved fixture graphs

Actual integrated local workspace expands from 59 to 66 members: native Server app and six examples (distributed, document, graph, relational, transactions, vector). Prior 16 defaults remain byte-equivalent. Owner-approved 2026-12-23 minimal fixture dependency corrections attach optional first-party dependencies only to explicit local host/example and verification selectors. No additional default or production provider authority, network or encryption. Model verification adjunct must accompany exactly one named semantic reference selector; SDK verification adjunct leaves normal SDK Core/Error-only.


## Revision 238 — Proposed isolated durable reference and verification candidate

Proposed isolated Rev238 fixture-only workspace candidate pending grouped owner decision. Add only examples/backup_restore member, original 16 defaults unchanged. Existing mode3 archive-id1 owner selection and separate archive-id1-fixture host, D1C test-host explicit fixture selectors, and G1-V verification adjunct are local verification scope only. Former unconditional dev-only Testkit/Encoding G1-V activation is replaced by explicit g1-v-verify host-only optional edges so D1C tests do not unify G1-V. All old named tests must still run under original feature selections with this verification adjunct. No live durable writer, restore publication, actual key, receipt or hosted CI admission.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.
