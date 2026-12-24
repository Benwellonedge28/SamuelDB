---
document_id: "SDB-DOC-518C3ABE7706A62CABEC"
title: "Build contract: crates/samueldb-storage-native/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 12
package_revision: 252
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-native/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-storage-native/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-storage-native/Cargo.toml"
parent_contract: "docs/implementation/crates/storage-native.md"
parent_basis: "owner crate"
dependencies: ["storage-api","encoding","platform","security","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-518C3ABE7706A62CABEC-074848E0F6","REQ-518C3ABE7706A62CABEC-2649C12C29","REQ-518C3ABE7706A62CABEC-39988937F7","REQ-518C3ABE7706A62CABEC-BBFC16FDE3","REQ-518C3ABE7706A62CABEC-8BDBFFB283","REQ-518C3ABE7706A62CABEC-5831A23246","REQ-518C3ABE7706A62CABEC-FA19F47C71","REQ-518C3ABE7706A62CABEC-R151-01","REQ-518C3ABE7706A62CABEC-R151-02","REQ-518C3ABE7706A62CABEC-R160-01","REQ-518C3ABE7706A62CABEC-R162-01","REQ-518C3ABE7706A62CABEC-R195-01","REQ-518C3ABE7706A62CABEC-R196-01","REQ-518C3ABE7706A62CABEC-R197-01","REQ-518C3ABE7706A62CABEC-R197-02","REQ-518C3ABE7706A62CABEC-R222-01","REQ-518C3ABE7706A62CABEC-R224-01","REQ-518C3ABE7706A62CABEC-R245-01","REQ-518C3ABE7706A62CABEC-R246-01"]
test_ids: ["TEST-518C3ABE7706A62CABEC-9A8163E88B","TEST-518C3ABE7706A62CABEC-R151-01","TEST-518C3ABE7706A62CABEC-R151-02","TEST-518C3ABE7706A62CABEC-R160-01","TEST-518C3ABE7706A62CABEC-R162-01","TEST-518C3ABE7706A62CABEC-R195-01","TEST-518C3ABE7706A62CABEC-R196-01","TEST-518C3ABE7706A62CABEC-R197-01","TEST-518C3ABE7706A62CABEC-R197-02","TEST-518C3ABE7706A62CABEC-R222-01","TEST-518C3ABE7706A62CABEC-R224-01","TEST-518C3ABE7706A62CABEC-R245-01","TEST-518C3ABE7706A62CABEC-R246-01"]
referenced_requirement_ids: []
prior_document_sha256: "eba816dc905b0ae2f5abec84b3de2b5c543faba86535919cf14e8ecbcf13cb31"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "266195ba512376bb4f7147b6d0025d1c68c4056e60e3e3f823f25e8fe57ff337"
paired_requirement_tests: [{"requirement":"REQ-518C3ABE7706A62CABEC-R151-01","test":"TEST-518C3ABE7706A62CABEC-R151-01","status":"NotRun"},{"requirement":"REQ-518C3ABE7706A62CABEC-R151-02","test":"TEST-518C3ABE7706A62CABEC-R151-02","status":"NotRun"},{"requirement":"REQ-518C3ABE7706A62CABEC-R160-01","test":"TEST-518C3ABE7706A62CABEC-R160-01","status":"NotRun"},{"requirement":"REQ-518C3ABE7706A62CABEC-R162-01","test":"TEST-518C3ABE7706A62CABEC-R162-01","status":"NotRun"},{"requirement":"REQ-518C3ABE7706A62CABEC-R195-01","test":"TEST-518C3ABE7706A62CABEC-R195-01","status":"NotRun"},{"requirement":"REQ-518C3ABE7706A62CABEC-R196-01","test":"TEST-518C3ABE7706A62CABEC-R196-01","status":"NotRun"},{"requirement":"REQ-518C3ABE7706A62CABEC-R197-01","test":"TEST-518C3ABE7706A62CABEC-R197-01","status":"NotRun"},{"requirement":"REQ-518C3ABE7706A62CABEC-R197-02","test":"TEST-518C3ABE7706A62CABEC-R197-02","status":"NotRun"},{"requirement":"REQ-518C3ABE7706A62CABEC-R222-01","test":"TEST-518C3ABE7706A62CABEC-R222-01","status":"NotRun"},{"requirement":"REQ-518C3ABE7706A62CABEC-R224-01","test":"TEST-518C3ABE7706A62CABEC-R224-01","status":"NotRun"},{"requirement":"REQ-518C3ABE7706A62CABEC-R245-01","test":"TEST-518C3ABE7706A62CABEC-R245-01","status":"NotRun"},{"requirement":"REQ-518C3ABE7706A62CABEC-R246-01","test":"TEST-518C3ABE7706A62CABEC-R246-01","status":"NotRun"}]
r195_review: {"disposition":"Scoped pure graph proposal","remaining_gate":"Pure synthetic extent/identity inventory candidate pending owner review; no host removal, real native page/format, file allocator, durable ID issuance or storage activation."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure opaque native page view fixture pending scope approval; actual native page registry/checksum/host/provider/protected frame format remained held, prior native extent/D1C unchanged."}
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"JOINT owner approval of P1R1-FRAME0 isolated structural owner scope and this exact private test attachment. Actual protected AEAD/tag authentication, key custody, freshness/root, manifest barrier, protected writer/repair and real provider selection remain held. Rust NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-storage-native/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-storage-native`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/storage-native.md) governs implementation. The planned crate role is: Implement physical generations, durable directory protocol, append-only object formats and provider-specific locking.

Public boundary: NativeStore,ManifestDescriptor,Segment,ChunkRef.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-transaction` or transfer that owner’s authority into `samueldb-storage-native`. Provider availability is not proof of a logical commit or of a stronger durability profile.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-storage-api`, `samueldb-encoding`, `samueldb-platform`, `samueldb-security`, `samueldb-resource`, `samueldb-error`. Provider availability is not proof of a logical commit or of a stronger durability profile.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed storage-native activation record + pinned workspace policy
   ↓
crates/samueldb-storage-native/Cargo.toml
   ↓
locked resolved package units + storage-native crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-storage-native`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-storage-native` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-STORAGE-NATIVE-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-STORAGE-NATIVE-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-STORAGE-NATIVE-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Implement physical generations, durable directory protocol, append-only object formats and provider-specific locking. All runtime and Cargo execution remain NotRun.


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
| Data model | L15: literal candidate | Review context |
| Interfaces | L27: literal candidate | Review context |
| Behaviour | L51: literal candidate | Review context |
| Integration | L17: Integration | Review section |
| Concurrency | L35: literal candidate | Review context |
| Scalability | L29: Scalability | Review section |
| Determinism | L33: Determinism | Review section |
| Resource safety | L37: Resource safety | Review section |
| Security | L13: literal candidate | Review context |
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
| REQ-518C3ABE7706A62CABEC-074848E0F6 | 1 | requirement_group |
| REQ-518C3ABE7706A62CABEC-2649C12C29 | 7 | requirement_group |
| REQ-518C3ABE7706A62CABEC-39988937F7 | 11 | requirement_group |
| REQ-518C3ABE7706A62CABEC-BBFC16FDE3 | 17 | requirement_group |
| REQ-518C3ABE7706A62CABEC-8BDBFFB283 | 37 | requirement_group |
| REQ-518C3ABE7706A62CABEC-5831A23246 | 41 | requirement_group |
| REQ-518C3ABE7706A62CABEC-FA19F47C71 | 45 | requirement_group |
| TEST-518C3ABE7706A62CABEC-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Native provider target declaration, dependency admission and reviewed profile build tuples; manifests are not runtime durability proofs.

Controlling and related design paths: [storage-native.md](../../docs/implementation/crates/storage-native.md) · [89-d1c-safe-provider-and-fencing.md](../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

### Normative behaviour and paired verification

**REQ-518C3ABE7706A62CABEC-R151-01.** MUST constrain activated direct internal edges to the owner-approved storage-api, encoding, platform, security, resource and error ceiling, independently checking selected target, normal/dev/build kinds and features. No recovery, transaction, WAL or checkpoint direct edge for logical authority.

**TEST-518C3ABE7706A62CABEC-R151-01 (NotRun; verifies REQ-518C3ABE7706A62CABEC-R151-01).** Reject a selected dev/build target importing recovery or WAL internals even if default native build graph closes; verify exact allowed selected graph and lock evidence when source exists (NotRun).

**REQ-518C3ABE7706A62CABEC-R151-02.** MUST enforce P-SAFE target closure, including host/generated build units; reject unqualified native linking or FFI and do not activate D1C/P1R1 through a feature flag alone.

**TEST-518C3ABE7706A62CABEC-R151-02 (NotRun; verifies REQ-518C3ABE7706A62CABEC-R151-02).** Supply a hypothetical selected build dependency requiring unsafe OS linkage; block native qualification without rewriting the requested profile to memory; independently missing source is Blocked (NotRun).

### Applicability and open decisions

No runtime store, namespace, barrier or format ownership at manifest declaration. P1R1 remains separately qualified.

**Open before D4:** Actual source, lockfile, target triples, reviewed feature/dependency admission and qualified safe provider operations remain NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

storage-native is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: storage-api, encoding, platform, resource, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. storage-api supplies scoped physical range/handle contracts; encoding validates exact member layout; platform supplies filesystem/provider and fence qualification; resource/error carry budgets and typed physical refusal. Security direct edge stays excluded for this plain synthetic profile; no protected P1 processing.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-518C3ABE7706A62CABEC-R160-01.** MUST admit only the exact selected storage-native edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-518C3ABE7706A62CABEC-R160-01 (NotRun; verifies REQ-518C3ABE7706A62CABEC-R160-01).** Proposed NotRun: add storage-native→security under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Select d1c-id1 + archive-id1 only for the separate archive candidate, defaults disabled, preserving exact mode3 normal direct edges storage-api, encoding, platform, resource, error. Zero selected dev/build, per-edge features follow root matrix. Reuse existing mode3 native file/io/manifest/segment/recovery and structural validation for scoped archive staging and same-parent publication; no protected/free-space/page module, no new owner dependency. Existing ordinary D1C-ID1 graph and module register stay unchanged; actual targets/import proof NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/backup_restore/Cargo.toml.contract.md) · [backup.md](../../docs/implementation/crates/backup.md).

**REQ-518C3ABE7706A62CABEC-R162-01.** MUST constrain storage-native archive imports/edges to its selected narrow feature and preserve ordinary mode3 selection.

**TEST-518C3ABE7706A62CABEC-R162-01 (NotRun; verifies REQ-518C3ABE7706A62CABEC-R162-01).** Proposed NotRun: Provide destination publication observation lacking parent barrier; do not return confirmed publication. Add an unselected archive-format or migration dependency and reject altered graph.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 195 — Candidate design closure

Proposed isolated default-off native-extent-v1 only lib.rs, page_id.rs and free_space.rs; Resource/Error direct normal, Resource→Error, Error→none; no actual Storage API/Encoding/Platform or Security/provider/deletion edge, WAL, new source or manifest changes. Preserve D1C-ID1/archive-id1 and all other profiles. Existing proposed native baseline x86_64-unknown-linux-gnu Rust1.97.1/edition2021/resolver2, overflow checks on; Safe Rust code and exact compiled graph separately NotRun. This is private synthetic interval/locator model only; does not authorize actual page read/write or actual occupancy removal. No actual file format/wire ID assignment.

Controlling design references: [storage-native.md](../../docs/implementation/crates/storage-native.md) · [lib.contract.md](src/lib.contract.md) · [page_id.contract.md](src/page_id.contract.md) · [free_space.contract.md](src/free_space.contract.md).

**REQ-518C3ABE7706A62CABEC-R195-01.** Native-extent-v1 MUST select only three named roles and Resource/Error normal edges without broad native/provider activation.

**TEST-518C3ABE7706A62CABEC-R195-01 (NotRun; verifies REQ-518C3ABE7706A62CABEC-R195-01).** NE-01: qualifying plan includes unexpected native file/Platform edge; reject pure target notwithstanding correct interval result. Existing D1C graph unchanged. NotRun.

**Design handoff disposition:** Scoped pure graph proposal.

**Remaining gate:** Pure synthetic extent/identity inventory candidate pending owner review; no host removal, real native page/format, file allocator, durable ID issuance or storage activation..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

### Proposed isolated native-page-v1
Select only existing lib.rs, page.rs rooted at lib.rs; explicit default-off native-page-v1; direct normal edges Resource and Error, within existing allowlist, no other package/dev/build/native/proc-macro or target. Resource→Error if selected; Error→none. Existing qualified baseline scopes untouched. No unreviewed opaque authority transfer; independent owner context and safe fallible measured allocation/checks controlling. Native proposed x86_64-unknown-linux-gnu/Rust1.97.1/edition2021/resolver2 baseline, overflow checks, no actual source/build or manifest. This is a separate private fixture frame proposal, not F1/native persisted wire registry. Preserve native-extent-v1/D1C/archive-id1 selectors.

Controlling design references: [storage-native.md](../../docs/implementation/crates/storage-native.md) · [lib.contract.md](src/lib.contract.md) · [page.contract.md](src/page.contract.md).

**REQ-518C3ABE7706A62CABEC-R196-01.** native-page-v1 MUST select exact named roles and explicitly reviewed normal graph only; broader operational profiles remain separately held.

**TEST-518C3ABE7706A62CABEC-R196-01 (NotRun; verifies REQ-518C3ABE7706A62CABEC-R196-01).** native-page-v1 graph control: add an unselected owner/runtime edge to actual target; reject selected tuple even if synthetic result matches. Actual graph and tests NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure opaque native page view fixture pending scope approval; actual native page registry/checksum/host/provider/protected frame format remained held, prior native extent/D1C unchanged..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

### Proposed independent p1r1-frame0 structural fixture graph
Select only existing library root src/lib.rs, src/checksum.rs, src/protected_frame.rs under explicit default-off p1r1-frame0, direct normal edges to Encoding exclusively p1r1-frame-digest0, Resource and Error; within prior storage-native ceiling. Encoding subcell only lib.rs/checksum.rs with direct Resource/Error and exact compute-sha256 =0.0.4 defaults disabled/no extras, Resource→Error and Error→none. No Security actual provider edge (no authenticated payload), Storage API, Platform, IO/files, actual key, AES/ChaCha provider package, native/external build, dev/proc-macro or new source/target. Exact approved artifact pin reused as proposed isolated raw header SHA domain only; D1C/U1-F/AP1-S1 approvals/graphs not transferred; no combined feature union. Native proposed x86_64-unknown-linux-gnu/Rust1.97.1 first-party edition2021/resolver2 baseline and overflow checks on, actual exact source/lock/target/feature/host closure/P-SAFE/fixture tests independent NotRun. No Cargo changes, dependency install, protected production activation or P1R1 live provider. Actual Security→provider complete safe closure remains held; positive framing metadata only.

Controlling design references: [storage-native.md](../../docs/implementation/crates/storage-native.md) · [lib.contract.md](src/lib.contract.md) · [checksum.contract.md](src/checksum.contract.md) · [protected_frame.contract.md](src/protected_frame.contract.md) · [Cargo.toml.contract.md](../samueldb-encoding/Cargo.toml.contract.md) · [168-p1r1-protected-object-format.md](../../docs/implementation/168-p1r1-protected-object-format.md).

**REQ-518C3ABE7706A62CABEC-R197-01.** The proposed p1r1-frame0 graph MUST select exactly isolated native and Encoding roles and normal edges with no live provider or broader profile, preserving all earlier approved selectors.

**TEST-518C3ABE7706A62CABEC-R197-01 (NotRun; verifies REQ-518C3ABE7706A62CABEC-R197-01).** PF-197-GRAPH: actual future graph containing Security/IO/AEAD or unexpected W1/D1C/AP1-S1 selector fails exact structural scope despite identical output. No actual graph/build/test evidence. NotRun.

**Design handoff disposition:** Scoped positive P1R1-FRAME0 structural design candidate; approval pending, actual provider/runtime NotRun.

**Remaining gate:** P1R1-FRAME0 positive private structural framing and AAD/nonce scope candidate pending exact owner approval. Actual Security-owned ChaCha20-Poly1305 provider full P-SAFE closure, authenticated payload/seal/write qualification, live key/randomness/freshness and full P1R1 activation remain held and NotRun; no positive authenticated result claimed..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

One private cfg(test)-only child of crates/samueldb-storage-native/src/protected_frame.rs under exact default-off p1r1-frame0 selected native library/unit invocation, relative path ../../../tests/fault/protected_storage.rs resolves to original tests/fault/protected_storage.rs. Preserve inline fixtures. No separate Cargo target, dependency or source relocation; no ordinary module or public reexport; verify future compiler unit graph and exact private path. Only same selected semantic role allowed, not feature-union; actual compile and Rust test NotRun. Manifest-level graph admission: 20 scoped selected original roles, exact Native→Encoding/Resource/Error and Encoding CRC/hash-only subcell normal graph; no AEAD, key or provider edge, no extra test target. Preserve all normal builds and reject any implicit feature union.

Controlling design references: [storage-native.md](../../docs/implementation/crates/storage-native.md) · [protected_storage.contract.md](../../tests/fault/protected_storage.contract.md) · [protected_frame.contract.md](src/protected_frame.contract.md).

**REQ-518C3ABE7706A62CABEC-R197-02.** P1R1-FRAME0 manifest MUST preserve its exact selected normal role/edge set, adding only its named private test path with matching cfg.

**TEST-518C3ABE7706A62CABEC-R197-02 (NotRun; verifies REQ-518C3ABE7706A62CABEC-R197-02).** PF-GRAPH01: verify actual selected unit path and cfg against 20 scoped selected original roles, exact Native→Encoding/Resource/Error and Encoding CRC/hash-only subcell normal graph; no AEAD, key or provider edge, no extra test target. Normal library omits this child; graph observation NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** JOINT owner approval of P1R1-FRAME0 isolated structural owner scope and this exact private test attachment. Actual protected AEAD/tag authentication, key custody, freshness/root, manifest barrier, protected writer/repair and real provider selection remain held. Rust NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 222 — Scoped synthetic native implementation

**REQ-518C3ABE7706A62CABEC-R222-01.** The exact independently selected default-off NATIVE-EXTENT-V1 and NATIVE-PAGE-V1 build cells use only existing Resource/Error g1-v foundational interfaces, no provider, build/dev dependency or host target. Combined selector refuses.

**TEST-518C3ABE7706A62CABEC-R222-01 (verifies REQ-518C3ABE7706A62CABEC-R222-01).** Run selected locked native tests and strict Clippy; default-off builds inert, combined selector fails. Local verification evidence is recorded separately; actual host, durable and production qualification remain NotRun.


## Revision 224 — Exact plain native physical fixture implementation

**REQ-518C3ABE7706A62CABEC-R224-01.** D1C-ID1 selects exact StorageApi, Encoding, Platform, Resource and Error direct normal edges with explicit d1c-id1 only; both previously approved isolated native-page and native-extent feature scopes remain separate and union refuses. No new target/dependency package, no protected/native runtime qualification follows.

**TEST-518C3ABE7706A62CABEC-R224-01 (verifies REQ-518C3ABE7706A62CABEC-R224-01).** Actual locked offline selected graph and strict native tests; prior pure cells regression, default-off and mixed refusal. Observed scoped local evidence is separately recorded. Production/host qualification, generic reopen/rotation and hosted CI remain NotRun.


## Revision 236 — Isolated P1R1 structural fixture implementation

Actual p1r1-frame0 default-off isolated selector adds only Encoding/p1r1-frame-digest0 and Resource/Error g1-v. No I/O, storage API, Platform, Security/provider, AEAD or extra build/dev dependency. Mutually exclusive with D1C and native pure selectors; real selected graph and seven union refusal controls exercised locally.


## Revision 239 — Selected real process interruption hooks

The default-off d1c-process-crash-verify adjunct selects only already admitted d1c-id1 Native owner and forwards the exact separately selected Platform adjunct across the existing dependency. No new manifest dependency, source unit or production profile. Normal D1C-ID1 alone cannot name the fixture-only selector constructor/type.

**REQ-518C3ABE7706A62CABEC-R239-01.** Preserve the stated isolated original process verification boundaries and refuse unqualified runtime or receipt promotion.

**TEST-518C3ABE7706A62CABEC-R239-01 (NotRun in contract; actual local verification recorded separately).** Compile and lint default-off, ordinary d1c-id1 and explicit process fixture independently, compare same-package graph and reject an unselected ordinary API attempt.


## Revision 245 — Local diagnostic marker selector

**REQ-518C3ABE7706A62CABEC-R245-01.** The default-off historical-diagnostic-drain-fixture selector MUST imply existing d1c-id1 and forward only samueldb-resource/historical-diagnostic-drain-fixture. No new direct dependency, package, feature union, OS close guarantee or production admission. Ordinary D1C retains concrete read-disposal checks, marker method is separate local diagnostic accounting only.

**TEST-518C3ABE7706A62CABEC-R245-01 (NotRun in design; verifies REQ-518C3ABE7706A62CABEC-R245-01).** Build selected historical-diagnostic-drain-fixture and prior D1C independently; run actual Native checked drain and same-lineage Resource marker controls, foreign lineage unresolved; strict Clippy. Separate scoped actual evidence archived.


## Revision 246 — Retained local diagnostic selector

**REQ-518C3ABE7706A62CABEC-R246-01.** Under existing default-off historical-diagnostic-drain-fixture, forward StorageAPI historical-diagnostic-drain-fixture in addition to existing Resource feature. The direct dependency set is unchanged. The permit reexport uses existing StorageAPI→Core edge; no direct Native→Core dependency or production admission.

**TEST-518C3ABE7706A62CABEC-R246-01 (NotRun in design; verifies REQ-518C3ABE7706A62CABEC-R246-01).** Selected Native fixture and ordinary D1C profiles compile independently with strict Clippy; no permit or retained-drain fixture selector silently enabled in ordinary build. Scoped local actual evidence recorded separately.


## Revision 252 — Selected local authority mediation

The independent default-off relocation-authority-fixture implies d1c-id1 and forwards only the existing Platform and StorageAPI relocation-authority-fixture selectors. No new dependency, default feature, executable, production writer qualification or restore activation. Ordinary D1C does not admit these distinct selected provider types. Actual locked/offline scoped graph and strict Clippy evidence separate.

## Rev260 selected exact private dispatch profile

Default remains empty. New private-staging-dispatch-fixture explicitly selects existing d1c-process-crash-verify plus the separately selected private-staging-dispatch-fixture in existing StorageAPI and Platform dependencies only. No new dependency, default feature or ordinary provider expansion. Prior process-only, historical and relocation observation profiles do not enable selected writable adoption/append. Doc79 CONT-02–07; exact dependency closures and negative disabled-feature visibility verified separately.

## Rev261 selected private post-row recovery and retirement profile

Default remains empty. `private-staging-row-recovery-fixture` selects existing private dispatch and forwards only the separately selected row-recovery capability along the existing StorageAPI and Platform dependencies. No new dependency, ordinary writer, retry or publication interface. Prior dispatch-only mode cannot retain a new post-stage witness. Exact independent feature graph and strict Clippy evidence separate.

## Rev262 selected exact nonserving successor read profile

Defaults unchanged. `private-staging-plan-disposition-fixture` selects the existing row-recovery fixture and forwards only matching Platform and StorageAPI selected features. No new dependency. Earlier ordinary, process, relocation, history, private dispatch and row profiles cannot expose this new retained independent read path. No writable conversion or publication.

## Rev263 separately selected nonserving next owner

Defaults unchanged; `private-staging-next-owner-fixture` selects the prior plan-disposition scope and forwards only matching Platform and StorageAPI selectors along the existing approved edges. Ordinary, process/read-only, relocation, history, private dispatch, row recovery and plan review scopes do not gain this capability. No new dependency, write or publication interface.

## Rev264 separately selected physical second same-WAL continuation

Defaults unchanged. Explicit `private-staging-next-dispatch-fixture` implies prior next-owner fixture and forwards only matching Platform and StorageAPI selectors along existing edges. Existing ordinary, process, relocation, historical, first private dispatch, row recovery, plan disposition and next-owner nonserving selectors do not gain this provider-only append API. No new dependency or production activation.
