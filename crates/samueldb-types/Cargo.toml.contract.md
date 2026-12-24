---
document_id: "SDB-DOC-EEA71B82EA0926BF387E"
title: "Build contract: crates/samueldb-types/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 10
package_revision: 247
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-types/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-types/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-types/Cargo.toml"
parent_contract: "docs/implementation/crates/types.md"
parent_basis: "owner crate"
dependencies: ["core","numeric","registry","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-EEA71B82EA0926BF387E-074848E0F6","REQ-EEA71B82EA0926BF387E-2649C12C29","REQ-EEA71B82EA0926BF387E-39988937F7","REQ-EEA71B82EA0926BF387E-BBFC16FDE3","REQ-EEA71B82EA0926BF387E-8BDBFFB283","REQ-EEA71B82EA0926BF387E-5831A23246","REQ-EEA71B82EA0926BF387E-FA19F47C71","REQ-EEA71B82EA0926BF387E-R148-01","REQ-EEA71B82EA0926BF387E-R148-02","REQ-EEA71B82EA0926BF387E-R160-01","REQ-EEA71B82EA0926BF387E-R195-01","REQ-EEA71B82EA0926BF387E-R196-01","REQ-EEA71B82EA0926BF387E-R223-01","REQ-EEA71B82EA0926BF387E-R235-01","REQ-EEA71B82EA0926BF387E-R236-01","REQ-EEA71B82EA0926BF387E-R247-01"]
test_ids: ["TEST-EEA71B82EA0926BF387E-9A8163E88B","TEST-EEA71B82EA0926BF387E-R148-01","TEST-EEA71B82EA0926BF387E-R148-02","TEST-EEA71B82EA0926BF387E-R160-01","TEST-EEA71B82EA0926BF387E-R195-01","TEST-EEA71B82EA0926BF387E-R196-01","TEST-EEA71B82EA0926BF387E-R223-01","TEST-EEA71B82EA0926BF387E-R235-01","TEST-EEA71B82EA0926BF387E-R236-01","TEST-EEA71B82EA0926BF387E-R247-01"]
referenced_requirement_ids: []
prior_document_sha256: "59e359c1eb64b57f166e5c551f80f111904559c97d6952fbd2cc4c3007ab2020"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0f89e9bb78de97bee414d45aeec4bec3ad1cd9d4cd1a1f40a4f9d900da5e1a3f"
paired_requirement_tests: [{"requirement":"REQ-EEA71B82EA0926BF387E-R148-01","test":"TEST-EEA71B82EA0926BF387E-R148-01","status":"NotRun"},{"requirement":"REQ-EEA71B82EA0926BF387E-R148-02","test":"TEST-EEA71B82EA0926BF387E-R148-02","status":"NotRun"},{"requirement":"REQ-EEA71B82EA0926BF387E-R160-01","test":"TEST-EEA71B82EA0926BF387E-R160-01","status":"NotRun"},{"requirement":"REQ-EEA71B82EA0926BF387E-R195-01","test":"TEST-EEA71B82EA0926BF387E-R195-01","status":"NotRun"},{"requirement":"REQ-EEA71B82EA0926BF387E-R196-01","test":"TEST-EEA71B82EA0926BF387E-R196-01","status":"NotRun"},{"requirement":"REQ-EEA71B82EA0926BF387E-R223-01","test":"TEST-EEA71B82EA0926BF387E-R223-01","status":"NotRun"},{"requirement":"REQ-EEA71B82EA0926BF387E-R235-01","test":"TEST-EEA71B82EA0926BF387E-R235-01","status":"NotRun"},{"requirement":"REQ-EEA71B82EA0926BF387E-R236-01","test":"TEST-EEA71B82EA0926BF387E-R236-01","status":"NotRun"},{"requirement":"REQ-EEA71B82EA0926BF387E-R247-01","test":"TEST-EEA71B82EA0926BF387E-R247-01","status":"NotRun"}]
r195_review: {"disposition":"D4 candidate scoped as specified; owner approval pending","remaining_gate":"Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact DOC1-TYPED design selection. Model must separately qualify path authorization and profile; no public generic nested encoding, persistence or update authority; actual graph/runtime NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-types/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-types`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/types.md) governs implementation. The planned crate role is: Map typed values and equality/options; distinguish null/missing/tombstone. Register limited extensions.

Public boundary: TypeId,Value,TypeDescriptor,ComparatorId,FieldId.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-encoding` or transfer that owner’s authority into `samueldb-types`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-numeric`, `samueldb-registry`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed types activation record + pinned workspace policy
   ↓
crates/samueldb-types/Cargo.toml
   ↓
locked resolved package units + types crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-types`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-types` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-TYPES-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-TYPES-02: inject a direct normal dependency on `samueldb-encoding`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-TYPES-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Map typed values and equality/options; distinguish null/missing/tombstone. Register limited extensions. All runtime and Cargo execution remain NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L1: Ownership | Review section |
| Does not own | L7: Does not own | Review section |
| Requirements | L11: Invariants | Review section |
| Invariants | L11: Invariants | Review section |
| Dependencies | L3: literal candidate | Review context |
| Data model | L3: literal candidate | Review context |
| Interfaces | L27: literal candidate | Review context |
| Behaviour | L51: literal candidate | Review context |
| Integration | L17: Integration | Review section |
| Concurrency | L35: literal candidate | Review context |
| Scalability | L29: Scalability | Review section |
| Determinism | L33: Determinism | Review section |
| Resource safety | L37: Resource safety | Review section |
| Security | L39: literal candidate | Review context |
| Errors | L41: Errors | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L45: Serialization | Review section |
| Compatibility | L9: literal candidate | Review context |
| Observability | L31: literal candidate | Review context |
| Testing | L49: Testing | Review section |
| Acceptance criteria | L39: literal candidate | Review context |
| Traceability | L37: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-EEA71B82EA0926BF387E-074848E0F6 | 1 | requirement_group |
| REQ-EEA71B82EA0926BF387E-2649C12C29 | 7 | requirement_group |
| REQ-EEA71B82EA0926BF387E-39988937F7 | 11 | requirement_group |
| REQ-EEA71B82EA0926BF387E-BBFC16FDE3 | 17 | requirement_group |
| REQ-EEA71B82EA0926BF387E-8BDBFFB283 | 37 | requirement_group |
| REQ-EEA71B82EA0926BF387E-5831A23246 | 41 | requirement_group |
| REQ-EEA71B82EA0926BF387E-FA19F47C71 | 45 | requirement_group |
| TEST-EEA71B82EA0926BF387E-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Planned manifest owns reviewed package activation and source root selection, not independent type semantics. Existing direct candidate internal dependencies: core, numeric, registry, error.

Controlling and related design paths: [types.md](../../docs/implementation/crates/types.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.lock.contract.md](../../Cargo.lock.contract.md).

### Normative behaviour and paired verification

**REQ-EEA71B82EA0926BF387E-R148-01.** MUST constrain activated direct internal edges to existing candidate ceiling core/numeric/registry/error, recording actual target/feature/edge-kind and locking resolved sources. Do not introduce reverse edge into encoding or schema even to share a format/type registry.

**TEST-EEA71B82EA0926BF387E-R148-01 (NotRun; verifies REQ-EEA71B82EA0926BF387E-R148-01).** After manifest/source exists inspect isolated G1-V normal/dev/build closure; inject encoding optional dependency or schema build dependency, expect admission block, exact locked controls without prohibited edges remain eligible.

**REQ-EEA71B82EA0926BF387E-R148-02.** MUST admit only reviewed selected profile roots, Safe Rust closure including dev/build/generated units; missing source/lock drift blocks verification and unqualified feature remains disabled. No blanket all-features build proves default support.

**TEST-EEA71B82EA0926BF387E-R148-02 (NotRun; verifies REQ-EEA71B82EA0926BF387E-R148-02).** Attempt minimal target with missing src/lib.rs, then changed lock checksum/unknown generated source; classify blocked and retain earlier exact target evidence separately. Optional extension or temporal activation cannot be inferred from successful minimal target.

### Applicability and open decisions

Build configuration only; no wire or data serialization, transaction or runtime qualification. Root Cargo/lock own shared build controls.

**Open before D4:** Concrete resolved graph, package versions, editions, features, toolchain and target closure remain NotRun.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: core, numeric, registry, error. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [types.md](../../docs/implementation/crates/types.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

types is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: core, numeric, registry, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. Existing owner-specific G1-V direct edge roles remain unchanged; mode3 does not add a new direct edge here.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-EEA71B82EA0926BF387E-R160-01.** MUST admit only the exact selected types edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-EEA71B82EA0926BF387E-R160-01 (NotRun; verifies REQ-EEA71B82EA0926BF387E-R160-01).** Proposed NotRun: add types→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 195 — Candidate design closure

COLLECTION-LOCAL1 selected additions array, composite, map only. Use existing native x86_64-unknown-linux-gnu and edition2021, default-off g1-v Types baseline 9 roles (lib, optional, record, scalar, type_descriptor, type_id, type_version, validation, value) plus only declared optional leaves. Types→Core, Numeric, Registry, Error; Core→Error, Resource, Registry; Registry→Error, Resource; Numeric→Resource, Error; Resource→Error; Error→none. All dependencies existing g1-v defaults off, including Numeric's exact 13 roles, Core 11, Registry 7 (discovery excluded), Resource 8 (priority excluded), Error 7. No direct Types→Resource edge: original resource-owned capabilities via Core narrow re-export. No dev/build/proc-macro/external edges, new source, actual manifest change or target. Private same-leaf unit fixtures, no public Value enum extension. Candidate selectors mutually exclusive and off by default. Actual graph/runtime NotRun. Private constructors and borrowed access; no new public Value variant, reexport, native ABI or declaration in actual manifest.

Manifest contract owner: match exact default-off selector, source-target and direct/transitive closure; no actual manifest, source, install or lock change. Actual compile feature closure remains NotRun.

Controlling design references: [types.md](../../docs/implementation/crates/types.md) · [array.contract.md](src/array.contract.md) · [composite.contract.md](src/composite.contract.md) · [map.contract.md](src/map.contract.md).

**REQ-EEA71B82EA0926BF387E-R195-01.** Collection candidate MUST bind exact selected graph and keep unknown optional siblings excluded.

**TEST-EEA71B82EA0926BF387E-R195-01 (NotRun; verifies REQ-EEA71B82EA0926BF387E-R195-01).** Review types-collection-local1 exact selected 12 Types roles and inherited 46 dependency roles (58 total), Types→Core/Numeric/Registry/Error only. Reject direct Types→Resource edge, extension/reference/temporal roles, or activated default selector. Actual graph observation NotRun.

**Design handoff disposition:** D4 candidate scoped as specified; owner approval pending.

**Remaining gate:** Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

Manifest contract adds proposed doc1-typed separately from previous approved collection-local1 and default G1-V; all original 46 dependencies remain unchanged, no direct resource edge.

DOC1-TYPED proposed default-off Types selector doc1-typed, implies existing g1-v in Types and selects exactly baseline 9 (lib,optional,record,scalar,type_descriptor,type_id,type_version,validation,value) plus array,map,composite. All other optional Types siblings excluded; no collection-local1 co-selection. Existing direct normal Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none; dependency selectors g1-v defaults off, existing native x86_64-unknown-linux-gnu edition2021. 12 Types + 46 inherited dependency roles =58 exact source roles. Scope exposes only descriptor-qualified DocDescriptor, DocValue and immutable borrowed DocDescView/DocView (semantic names), distinct from baseline closed Value; Model can select exact doc1-typed dependency and own path operations, cannot activate generic public Value, CV1, persistence, schema DDL or provider. No actual source/build/manifest, no runtime test.

Exact grant uses original RequestGrant/RetainedTicket/ChargedBuffer via Core narrow reexport, not direct Types→Resource. Construct under admitted owner scope/profile and descriptor edition. Check current authority/stop/grant before charged inspection; no semantic verdict on uninspected payload. Backing is native checked fallible measured Vec capacity, each independently retained key/leaf/child record charged; preserve charge through complete output transfer. Owned copy requires fresh admission, not allocating Clone. Atomic local construction and transfer; no public partial DocValue, no recursive destructor or unbounded native stack. Dispose private failed arena/child backing before refund; retain unresolved cleanup custody. Scope has arbitrary logical depth/count within actual granted work/host limits, no hardcoded semantic maxima. Serialization N/A local borrowed typed document: public nested codec, storage and external descriptor registry held.

Carrier: DocDescriptor separate immutable arena of descriptor nodes (each has nullable bool, kind Scalar with existing exact scalar descriptor | Object, declared ordered list of distinct checked Text member keys, each child descriptor index and optional flag | Seq with one homogeneous child descriptor index). Object names exact raw UTF8 bytes, canonical member order ascending byte comparison, no name normalization. Descriptor node IDs internal native indices, all child indices < parent index in admitted complete postorder input, root last and every node reachable, no cycles/dangling references; sharing same descriptor subtree allowed because immutable; validate every node and required scalar role using existing owner. Scope/version identity exact, no global ID/format assignment.

DocValue immutable arena separate from descriptor, root last, flat node array with child indices < parent index and exact descriptor node attachment. Value nodes Null (only if descriptor nullable), Scalar(existing immutable exact G1-V Value variant except Null), Object (ordered unique exact Text member key + child index from declared member, no undeclared field), Sequence (ordered child indices of same declared homogeneous child descriptor). Missing is absence of a declared optional member, not node; required member absent invalid. No sharing of actual value nodes within tree; each nonroot index has exactly one incoming parent occurrence, every node reachable, no dangling/cycle. This is tree value semantics with flat arena; descriptor may reuse child descriptors, value children own independent charged copies. Validate complete spans in postorder, recording parent occurrence counts under checked allocated scratch; descriptor-linked type match, scalar validation, optional/required/null checks, declared membership and child type complete before transfer. Objects sort keys by raw UTF8 with charged stable insertion, reject duplicates; sequence retains exact ordinal, not shape conversion. Use flat charged Vec<Node>, Object and Sequence children in their own charged backing; scalar bytes/numeric buffers retain own existing ticket. Drop traverses flat ownership, no recursive value destructor. No source structure mutation.

Accessors: DocDescView.kind/nullable, member_decl(&CheckedText)→Option<MemberDecl {optional,bool child:DocDescView}> only for Object, and seq_child→DocDescView only for Seq; invalid kind typed refusal, undeclared name None but Model treats unknown descriptor per profile, not observed Missing. DocView.state→Null|Scalar(&Value)|Object|Seq; descriptor() exact DocDescView, member(&CheckedText)→Result<Missing|Present(DocView)> only declared exact member on present Object, Missing only when declared optional absent; seq_len returns exact nonnegative count from measured arena using checked u64 on target and exposes no internal index; seq_index(&BigInt canonical nonnegative) compares exact against length before native conversion, returns Missing when >=length else borrowed Present(DocView). Null data never returned as Missing here, wrong container refuses, required absence constructor invalid. Accessors are checked borrowed non-authorizing views, tied to original carrier lifetime. Model ensures prefix/object authorization before any allowlisted accessor, owns Null/Missing descent semantics, typed Member/Index steps and public result release. Scope proof, not key/name string, grants access. Complete clone_owned(&DocValue,admitted grant) creates new independent payload and arena by charged postorder scan preserving witness/attachment/shape, no uncharged copies. Complete constructor also accepts newly assembled private tree input with explicit matching existing descriptor, so a separately authorized Model replacement stage can use it; this does not itself design patch/update effects or permit a write.

Independent default-off Types selectors types-ref-carrier1→reference only, types-ext-opaque1→extension only, types-time-resolve1→temporal_context only; not combined with DOC1-TYPED or prior flat collection. Independent default-off Types local cell selects g1-v baseline nine roles lib,optional,record,scalar,type_descriptor,type_id,type_version,validation,value plus exact named one leaf. No DOC1-TYPED or collection-local1 selector co-selection, no public Value variant. Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none; inherited 46 roles, Types10=56 exact source roles. Native existing x86_64-unknown-linux-gnu edition2021 lib, no dev/build/proc-macro/external/target additions. Independently admitted immutable local synthetic fixture source/registration via Core/Registry; no live registry or public format. Existing original Resource grant via Core reexport, checked measured fallible backing and charged owned copy; scope/profile/stop/current grant before inspection, final complete local transfer recheck. Keep source unchanged, cleanup before refund, unresolved custody retained. No unsafe or mathematical cap; runtime and actual graph NotRun.

Controlling design references: [types.md](../../docs/implementation/crates/types.md) · [value.contract.md](src/value.contract.md) · [array.contract.md](src/array.contract.md) · [map.contract.md](src/map.contract.md) · [composite.contract.md](src/composite.contract.md) · [type_descriptor.contract.md](src/type_descriptor.contract.md) · [137-sdl-d1-path-state-and-bounds.md](../../docs/implementation/137-sdl-d1-path-state-and-bounds.md) · [reference.contract.md](src/reference.contract.md) · [extension.contract.md](src/extension.contract.md) · [temporal_context.contract.md](src/temporal_context.contract.md).

**REQ-EEA71B82EA0926BF387E-R196-01.** DOC1-TYPED graph MUST select only array/map/composite added to baseline nine with exact original four direct edges.

**TEST-EEA71B82EA0926BF387E-R196-01 (NotRun; verifies REQ-EEA71B82EA0926BF387E-R196-01).** DTG01 review 58 source paths, reject reference/extension/temporal optional roles, direct Types→Resource, joint collection-local1 selector or new codec dependence. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact DOC1-TYPED design selection. Model must separately qualify path authorization and profile; no public generic nested encoding, persistence or update authority; actual graph/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-EEA71B82EA0926BF387E-R223-01.** Select explicit default-off d1c-id1 using the existing R160 direct normal edge set, forwarding only d1c-id1 to each direct dependency. No new package edge, dev/build dependency, external/native linkage, or provider activation. G1-V selection unchanged.

**TEST-EEA71B82EA0926BF387E-R223-01 (verifies REQ-EEA71B82EA0926BF387E-R223-01).** Locked offline graph, default-off and both independently selected crate test and strict Clippy checks. Actual whole durable storage/provider conformance remains held. Actual integrated evidence is recorded separately.


## R235 actual selected local owner integration

Register only explicit default-off private types-collection-local1, types-ref-carrier1, types-ext-opaque1 and types-time-resolve1, each implying existing g1-v graph. Reject mixed optional cells and d1c-id1. COLLECTION adds only array/composite/map; each other cell adds exactly its approved single leaf. No new direct Types→Resource edge, dev dependency, package, target, public Value variant or default profile. Selected private behavior was executed in an isolated fixture harness using scratch-only Core resource reexports; actual delivered owner compile graph excludes those scratch fixture changes. Formal private unit fixture attachment through an approved Core factory remains held.

REQ-EEA71B82EA0926BF387E-R235-01 / TEST-EEA71B82EA0926BF387E-R235-01 — runtime observation remains separate from this contract.


## R236 actual selected owner integration

Register explicit default-off doc1-typed selector implying existing G1-V dependency profile and exact three shared array/map/composite source roles plus nine baseline Types roles; reject other local optional cells and D1C. Register separate default-off model-exact-arithmetic narrow typed Numeric owner integration selector for already approved pure Model exact arithmetic cells; existing nine baseline Types roles only, no new direct dependency, target, provider or broader numeric/typed Value activation. Reject co-selection with doc1-typed and other independent Types cells/D1C. Nothing changes default G1-V exports/graph. Actual external host verification used existing workspace numeric_roundtrip target with dependency feature selected explicitly, no new Core fixture factory and no delivered host source or manifest change.

REQ-EEA71B82EA0926BF387E-R236-01 / TEST-EEA71B82EA0926BF387E-R236-01 — runtime observation remains separate from this contract.


## Revision 247 — Default-off history comparison Types cell

**REQ-EEA71B82EA0926BF387E-R247-01.** Select `history-comparison-fixture` only as an exact D1C fixture extension forwarding existing Types-to-Core `d1c-historical-release-fixture`. No new dependency or default profile, G1-V mix remains refused; no ordinary historical type or result authority.

**TEST-EEA71B82EA0926BF387E-R247-01 (NotRun in design; verifies REQ-EEA71B82EA0926BF387E-R247-01).** Verify selected workspace Query/Types graph with no changed dependency names, ordinary D1C Types regressions and selected Clippy; actual owner-linked history equality recorded separately.
