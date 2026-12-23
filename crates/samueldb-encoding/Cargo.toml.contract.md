---
document_id: "SDB-DOC-33F7408BE857160533C3"
title: "Build contract: crates/samueldb-encoding/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 238
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-encoding/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-encoding/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-encoding/Cargo.toml"
parent_contract: "docs/implementation/crates/encoding.md"
parent_basis: "owner crate"
dependencies: ["types","numeric","resource","platform","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-33F7408BE857160533C3-074848E0F6","REQ-33F7408BE857160533C3-2649C12C29","REQ-33F7408BE857160533C3-39988937F7","REQ-33F7408BE857160533C3-BBFC16FDE3","REQ-33F7408BE857160533C3-8BDBFFB283","REQ-33F7408BE857160533C3-5831A23246","REQ-33F7408BE857160533C3-FA19F47C71","REQ-33F7408BE857160533C3-R148-01","REQ-33F7408BE857160533C3-R148-02","REQ-33F7408BE857160533C3-R160-01","REQ-33F7408BE857160533C3-R161-01","REQ-33F7408BE857160533C3-R162-01","REQ-33F7408BE857160533C3-R196-01","REQ-33F7408BE857160533C3-R196-02","REQ-33F7408BE857160533C3-R196-03","REQ-33F7408BE857160533C3-R197-01","REQ-33F7408BE857160533C3-R197-02","REQ-33F7408BE857160533C3-R222-01","REQ-33F7408BE857160533C3-R223-ENC-01","REQ-33F7408BE857160533C3-R235-01","REQ-33F7408BE857160533C3-R238-01"]
test_ids: ["TEST-33F7408BE857160533C3-9A8163E88B","TEST-33F7408BE857160533C3-R148-01","TEST-33F7408BE857160533C3-R148-02","TEST-33F7408BE857160533C3-R160-01","TEST-33F7408BE857160533C3-R161-01","TEST-33F7408BE857160533C3-R162-01","TEST-33F7408BE857160533C3-R196-01","TEST-33F7408BE857160533C3-R196-02","TEST-33F7408BE857160533C3-R196-03","TEST-33F7408BE857160533C3-R197-01","TEST-33F7408BE857160533C3-R197-02","TEST-33F7408BE857160533C3-R222-01","TEST-33F7408BE857160533C3-R223-ENC-01","TEST-33F7408BE857160533C3-R235-01","TEST-33F7408BE857160533C3-R238-01"]
referenced_requirement_ids: []
prior_document_sha256: "a0ccbad0e5359a00e95e39050f126912d6c54a7032488f28aa480f5773a002a7"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "49a7d1343f2a5f4ed0010dd0123e6c4927839e558a5d582e4319f505b31c668f"
paired_requirement_tests: [{"requirement":"REQ-33F7408BE857160533C3-R148-01","test":"TEST-33F7408BE857160533C3-R148-01","status":"NotRun"},{"requirement":"REQ-33F7408BE857160533C3-R148-02","test":"TEST-33F7408BE857160533C3-R148-02","status":"NotRun"},{"requirement":"REQ-33F7408BE857160533C3-R160-01","test":"TEST-33F7408BE857160533C3-R160-01","status":"NotRun"},{"requirement":"REQ-33F7408BE857160533C3-R161-01","test":"TEST-33F7408BE857160533C3-R161-01","status":"NotRun"},{"requirement":"REQ-33F7408BE857160533C3-R162-01","test":"TEST-33F7408BE857160533C3-R162-01","status":"NotRun"},{"requirement":"REQ-33F7408BE857160533C3-R196-01","test":"TEST-33F7408BE857160533C3-R196-01","status":"NotRun"},{"requirement":"REQ-33F7408BE857160533C3-R196-02","test":"TEST-33F7408BE857160533C3-R196-02","status":"NotRun"},{"requirement":"REQ-33F7408BE857160533C3-R196-03","test":"TEST-33F7408BE857160533C3-R196-03","status":"NotRun"},{"requirement":"REQ-33F7408BE857160533C3-R197-01","test":"TEST-33F7408BE857160533C3-R197-01","status":"NotRun"},{"requirement":"REQ-33F7408BE857160533C3-R197-02","test":"TEST-33F7408BE857160533C3-R197-02","status":"NotRun"},{"requirement":"REQ-33F7408BE857160533C3-R222-01","test":"TEST-33F7408BE857160533C3-R222-01","status":"NotRun"},{"requirement":"REQ-33F7408BE857160533C3-R223-ENC-01","test":"TEST-33F7408BE857160533C3-R223-ENC-01","status":"NotRun"},{"requirement":"REQ-33F7408BE857160533C3-R235-01","test":"TEST-33F7408BE857160533C3-R235-01","status":"NotRun"},{"requirement":"REQ-33F7408BE857160533C3-R238-01","test":"TEST-33F7408BE857160533C3-R238-01","status":"NotRun"}]
r196_review: {"disposition":"D4 candidate scoped private exact field mapping; owner approval pending","remaining_gate":"Owner approval precise local mapping design; actual graph/runtime NotRun."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Generic raw schema grammar parser, schema DDL and SCHEMA-DRAFT1 migration authority remain distinct; typed descriptor validation beyond selected codec belongs to owner."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-encoding/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-encoding`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/encoding.md) governs implementation. The planned crate role is: Own CV1 tagged bytes and F1 framing; reject invalid/unknown required forms; storage defines object payload semantics.

Public boundary: CvFrame,PhysicalFrame,FormatVersion,Encoder,Decoder.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-storage-native` or transfer that owner’s authority into `samueldb-encoding`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-types`, `samueldb-numeric`, `samueldb-resource`, `samueldb-platform`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed encoding activation record + pinned workspace policy
   ↓
crates/samueldb-encoding/Cargo.toml
   ↓
locked resolved package units + encoding crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-encoding`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-encoding` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-ENCODING-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-ENCODING-02: inject a direct normal dependency on `samueldb-storage-native`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-ENCODING-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Own CV1 tagged bytes and F1 framing; reject invalid/unknown required forms; storage defines object payload semantics. All runtime and Cargo execution remain NotRun.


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
| Behaviour | L3: literal candidate | Review context |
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
| REQ-33F7408BE857160533C3-074848E0F6 | 1 | requirement_group |
| REQ-33F7408BE857160533C3-2649C12C29 | 7 | requirement_group |
| REQ-33F7408BE857160533C3-39988937F7 | 11 | requirement_group |
| REQ-33F7408BE857160533C3-BBFC16FDE3 | 17 | requirement_group |
| REQ-33F7408BE857160533C3-8BDBFFB283 | 37 | requirement_group |
| REQ-33F7408BE857160533C3-5831A23246 | 41 | requirement_group |
| REQ-33F7408BE857160533C3-FA19F47C71 | 45 | requirement_group |
| TEST-33F7408BE857160533C3-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Future Cargo manifest target for encoding: candidate direct internal dependency ceiling types/numeric/resource/platform/error only; activation is reviewed actual source/feature/target graph and lock evidence, not codec activation itself.

Controlling and related design paths: [encoding.md](../../docs/implementation/crates/encoding.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [lib.contract.md](src/lib.contract.md).

### Normative behaviour and paired verification

**REQ-33F7408BE857160533C3-R148-01.** MUST preserve named allowlist ceiling and exact reviewed normal/dev/build edge, feature and target predicate. No direct storage, security, catalog, schema, transaction or protocol import nor native linkage to obtain framing/auth proofs. Do not add empty member.

**TEST-33F7408BE857160533C3-R148-01 (NotRun; verifies REQ-33F7408BE857160533C3-R148-01).** After actual sources exist, inspect isolated minimum target resolved normal/dev/host/build graph with approved lock and provenance. Inject optional direct schema edge or build-only storage-native edge; deny activation even if runtime feature off under a different profile. Exact graph tuple unchanged independently remains unaffected.

**REQ-33F7408BE857160533C3-R148-02.** MUST require qualified Safe Rust closure, exact manifest/lock/toolchain/source digest and selected feature tuple; optional codecs remain unsupported before independent profile acceptance. Missing actual target/lock or unknown provenance blocked, not synthetic Pass.

**TEST-33F7408BE857160533C3-R148-02 (NotRun; verifies REQ-33F7408BE857160533C3-R148-02).** Verification with missing source/manifest blocked. Later independently reviewed target with changed dependency lock checksum or unreviewed generated host unit must yield blocked/failed until re-review; no claim of qualified wider CV1/F1/P1R1 by compile alone.

### Applicability and open decisions

Cargo TOML selects build target and dependencies, not wire format or type registration, authorization, physical write, or release approval.

**Open before D4:** Concrete edition, MSRV, feature names, external packages and exact activated edge classes not yet set; actual source/build evidence absent.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

### Rev156 exact selected G1-V library cell

Select only existing `src/lib.rs` target for native x86_64-unknown-linux-gnu with `g1-v` and defaults disabled, edition 2021. Direct selected normal internal dependencies: types, numeric, resource, platform, error. Selected direct dev and build dependencies: none. All selected internal edges request the same `g1-v` dependency profile. The graph selection is design-approved only; do not add a new edge or target to satisfy a failing implementation. Source/manifest/lock and actual unit observations remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [encoding.md](../../docs/implementation/crates/encoding.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

encoding is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: types, numeric, resource, platform, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. Existing owner-specific G1-V direct edge roles remain unchanged; mode3 does not add a new direct edge here.

The exact proposed internal graph is unchanged. One external structural SHA-256 candidate for independent source and license/lock/P-SAFE review is compute-sha256 =0.0.4 with default features off, solely encoding normal dependency for d1c-id1; no other crate direct external edge, no new G1-V edge. Candidate API/source is referenced in encoding/checksum, but the exact registry artifact, complete selected closure/MSRV and lock checksum are not yet reviewed; external edge is held and D1C-ID1 cannot be built as qualified until resolved. No dynamic fallback or bundled bespoke cryptography.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-33F7408BE857160533C3-R160-01.** MUST admit only the exact selected encoding edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-33F7408BE857160533C3-R160-01 (NotRun; verifies REQ-33F7408BE857160533C3-R160-01).** Proposed NotRun: add encoding→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

### Exact reviewed structural SHA-256 source candidate
For d1c-id1 only, select the published package compute-sha256 version =0.0.4, default features disabled, no extra activated feature, exactly one external normal edge from encoding, not from host, composition, WAL or storage-native. No external edge for G1-V. Source is pinned by the [registry sparse index](https://index.crates.io/co/mp/compute-sha256) and [exact crate archive](https://static.crates.io/crates/compute-sha256/compute-sha256-0.0.4.crate): SHA-256 b61a6ec7f387e73e3960874e627d5fdd75ad60427c3216a6d044bab717751775; matches registry record, unyanked when checked. Registry metadata lists no dependencies, rust-version 1.97. Full downloaded archive inspected as inert data: seven regular files only, single 344-line Rust library source, no build.rs or generated/macro/native link inputs, Cargo normalized manifest disables autodiscovery/build and has no dependency sections, source root forbids unsafe code; no unsafe blocks, external C functions or native links located. Exact source hash 446995ba54951c1d9f12f22dc7cd675b8fb148fd97af74cd62abe57b43c1a02a; normalized package manifest hash 866dba1b93fbc252f3ebdfa60858855f642f7b9dd207ab4cb744b6f3d0457ad2; VCS provenance label baab4d82c432a5179ff78b427d65111e989d6d70 (package metadata, not independently verified upstream commit). Declared license Unlicense/public-domain notice in manifest and source; separate LICENSE file is not present in this package. Keep notices and exact provenance with any future approved vendored copy; no actual license/compliance certification. This is selected static design input only, not an installed dependency or resolved compiler graph. Actual independent P-SAFE and locked build/target proof remain NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.lock.contract.md](../../Cargo.lock.contract.md) · [checksum.contract.md](src/checksum.contract.md).

**REQ-33F7408BE857160533C3-R161-01.** The encoding manifest design MUST select exact compute-sha256 =0.0.4 default-features false only under d1c-id1, preserving G1-V zero external and requiring complete locked actual closure review.

**TEST-33F7408BE857160533C3-R161-01 (NotRun; verifies REQ-33F7408BE857160533C3-R161-01).** NotRun: compare separate profile graph declarations and resolved sources; ID1 has exactly the pinned package normal edge, G1-V none. Enable defaults, direct unrelated edge or altered hash; refuse selected cell.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Select d1c-id1 + archive-id1 only for the separate archive candidate, defaults disabled, preserving exact mode3 normal direct edges types, numeric, resource, platform, error. Zero selected dev/build, per-edge features follow root matrix. Enable existing checksum/canonical roles for bounded archive-domain digest and exact data, via existing storage-api forwarding. No new module or direct SHA consumer; same external immutable version/checksum. Existing ordinary D1C-ID1 graph and module register stay unchanged; actual targets/import proof NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/backup_restore/Cargo.toml.contract.md) · [backup.md](../../docs/implementation/crates/backup.md).

**REQ-33F7408BE857160533C3-R162-01.** MUST constrain encoding archive imports/edges to its selected narrow feature and preserve ordinary mode3 selection.

**TEST-33F7408BE857160533C3-R162-01 (NotRun; verifies REQ-33F7408BE857160533C3-R162-01).** Proposed NotRun: Pass a B1-ID1 allocation digest role where member digest required; refuse role substitution. Add an unselected archive-format or migration dependency and reject altered graph.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

Encoding cv1-hello-map0-reference (default off) has exactly seven selected source roles lib, canonical, decoder, encoder, composite_encoding, numeric_encoding, validation over inherited resource/g1-v and error/g1-v defaults off. All other Encoding paths, checksum, interchange, broad g1-v row/scalar feature, Types, Numeric, Platform and all external/dev/build dependencies are excluded; metadata unsigned Integer conversion remains Encoding CV1 byte validation plus Protocol-bound type range, not general numeric semantics.

Controlling design references: [encoding.md](../../docs/implementation/crates/encoding.md) · [22-canonical-value-profile-draft.md](../../docs/design/22-canonical-value-profile-draft.md) · [Cargo.toml.contract.md](Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [decoder.contract.md](src/decoder.contract.md) · [encoder.contract.md](src/encoder.contract.md) · [composite_encoding.contract.md](src/composite_encoding.contract.md) · [validation.contract.md](src/validation.contract.md) · [canonical.contract.md](src/canonical.contract.md) · [numeric_encoding.contract.md](src/numeric_encoding.contract.md) · [187-w1-independent-qualification.md](../../docs/implementation/187-w1-independent-qualification.md) · [20-format-and-wire-registries.md](../../docs/implementation/20-format-and-wire-registries.md).

**REQ-33F7408BE857160533C3-R196-01.** The separate Encoding helper manifest design MUST admit exactly seven selected source roles and two inherited direct normal edges, with defaults off.

**TEST-33F7408BE857160533C3-R196-01 (NotRun; verifies REQ-33F7408BE857160533C3-R196-01).** HC0-05 reject any additional package (including checksum/crypto, Types/Numeric) in separate selected helper profile; all actual builds NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader scope or activation.

**Remaining gate:** Owner approval of proposed Hello field encoding choices and separate selected helper graph; other message registry/actual W1 negotiation, credentials, transport and all runtime/build remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

### Proposed distinct ap1-s1-digest subcell (not D1C or U1-F activation)
Exactly existing lib.rs and checksum.rs, direct normal Resource, Error and compute-sha256 =0.0.4 default-off/no extra features, Resource→Error; external artifact/hash/source unchanged from Rev178, exact archive b61a6ec7f387e73e3960874e627d5fdd75ad60427c3216a6d044bab717751775, normalized manifest 866dba1b93fbc252f3ebdfa60858855f642f7b9dd207ab4cb744b6f3d0457ad2, lib 446995ba54951c1d9f12f22dc7cd675b8fb148fd97af74cd62abe57b43c1a02a. Existing source version approval is artifact reference only; selector/edge proposed separately, no actual activation. No other Encoding decoder/codec/W1/interchange role, no combined feature union. Exact caller Archive-format ap1-s1 only (ceiling existing), private independent U1-F continues its own direct dependency and no Encoding edge, D1C unchanged.

Controlling design references: [encoding.md](../../docs/implementation/crates/encoding.md) · [lib.contract.md](src/lib.contract.md) · [checksum.contract.md](src/checksum.contract.md) · [Cargo.toml.contract.md](../samueldb-archive-format/Cargo.toml.contract.md).

**REQ-33F7408BE857160533C3-R196-02.** AP1-S1 digest MUST use separate exact scoped reviewed role/edge and raw stored byte domain, never widen D1C, W1 or independent U1-F graph.

**TEST-33F7408BE857160533C3-R196-02 (NotRun; verifies REQ-33F7408BE857160533C3-R196-02).** AS-DG1: exact AP1-S1 digest selector plus accidental W1/D1C decoder role is rejected in actual reviewed graph. No compiled evidence inferred. NotRun.

**Design handoff disposition:** Separate AP1-S1 digest subcell proposal; no combined selector.

**Remaining gate:** Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Independent CV1-MAP-LOCAL1 manifest scope. CV1-MAP-LOCAL1 default-off proposed cv1-map-local1 selector, Encoding g1-v baseline ten canonical,compatibility,composite_encoding,decoder,encoder,format_version,lib,numeric_encoding,type_encoding,validation plus interchange only; checksum/W1 selectors excluded. Exact normal Encoding→Types,Numeric,Resource,Platform,Error; Platform→Error,Resource; inherited existing G1-V Types9,Numeric13,Core11,Registry7,Resource8,Error7,Platform6; Encoding11+61 inherited=72 exact roles. Existing native x86_64-unknown-linux-gnu edition2021 lib, all dependencies g1-v defaults off, no new edge/dev/build/proc-macro/external target. Positive private exact logical field mapping, original and target each admitted existing CV1 scalar carrier same edition, no generic format or external destination/import/companion. Independently admitted source/target complete field inventories with exact stable FieldID, scalar descriptor/edition, nullable/optional, comparator, required metadata including presentation scale and original ordinal. Plan validates complete duplicate-free bijection of fields with exact semantic type/metadata support, scope and descriptor identities, explicit target projection order maps same stable IDs and retains original ordinals. No inferred mapping by display or value equality. Input separately enumerated each source FieldID exactly once with private Absent or Present(canonical complete CV1 scalar frame)—Absent allowed only optional, stays explicit absence metadata (not serialized Null); Null frame only nullable. Decode complete canonical scalar frame via existing strict decoder, verify exact type and metadata, re-encode using owner encoder and compare original exact bytes under same declared canonical type; type/identity and required metadata separately verified, not just byte or numeric agreement. Stage full target-ordered typed transfer list with field IDs, original ordinal, exact byte frame and presence; if any mapping, metadata, extent or exact scalar type unavailable refuse entire stage. Optional unknown companion/lossy formats not admitted; no target row/DDL or public envelope format. Original RequestGrant, measured charged scratch/output, complete enumeration and current scope/stop recheck before whole private output; never connector/writer, original input unchanged. Actual graph/source/runtime NotRun.

Controlling design references: [encoding.md](../../docs/implementation/crates/encoding.md) · [interchange.contract.md](src/interchange.contract.md) · [22-lossless-interchange.md](../../docs/implementation/22-lossless-interchange.md).

**REQ-33F7408BE857160533C3-R196-03.** Encoding manifest MUST preserve exact private mapping scope independent of W1/AP1 and no live destination authority.

**TEST-33F7408BE857160533C3-R196-03 (NotRun; verifies REQ-33F7408BE857160533C3-R196-03).** CMG01 Encoding11+61 inherited source roles, no checksum, external host or combined W1 selectors. Rust NotRun.

**Design handoff disposition:** D4 candidate scoped private exact field mapping; owner approval pending.

**Remaining gate:** Owner approval precise local mapping design; actual graph/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

Proposed separately isolated p1r1-frame-digest0 Encoding subcell only existing lib.rs and checksum.rs. Direct normal Resource, Error and compute-sha256 =0.0.4 default off/no extras; Resource→Error, Error→none. Exact prior source artifact sha256 b61a6ec7f387e73e3960874e627d5fdd75ad60427c3216a6d044bab717751775, normalized Cargo manifest 866dba1b93fbc252f3ebdfa60858855f642f7b9dd207ab4cb744b6f3d0457ad2, lib source 446995ba54951c1d9f12f22dc7cd675b8fb148fd97af74cd62abe57b43c1a02a. Proposed raw exact header100 SHA and existing structural CRC32C roles only; separate scope review, no combined D1C/W1/AP1 or independent U1-F graph. No new dependency version, install, actual source/compile, codec or authentication. Caller storage-native p1r1-frame0 only; no real crypto provider.

Controlling design references: [encoding.md](../../docs/implementation/crates/encoding.md) · [lib.contract.md](src/lib.contract.md) · [checksum.contract.md](src/checksum.contract.md) · [Cargo.toml.contract.md](../samueldb-storage-native/Cargo.toml.contract.md) · [168-p1r1-protected-object-format.md](../../docs/implementation/168-p1r1-protected-object-format.md).

**REQ-33F7408BE857160533C3-R197-01.** Encoding must separately scope exact P1R1 header digest/CRC and graph, not inherit another approved artifact edge.

**TEST-33F7408BE857160533C3-R197-01 (NotRun; verifies REQ-33F7408BE857160533C3-R197-01).** PF-197-EG: add CV1/legacy decoder or concurrent AP1-S1/D1C digest capability; reject selected tuple even when header hash matches. NotRun.

**Design handoff disposition:** Scoped positive P1R1-FRAME0 structural design candidate; approval pending, actual provider/runtime NotRun.

**Remaining gate:** P1R1-FRAME0 positive private structural framing and AAD/nonce scope candidate pending exact owner approval. Actual Security-owned ChaCha20-Poly1305 provider full P-SAFE closure, authenticated payload/seal/write qualification, live key/randomness/freshness and full P1R1 activation remain held and NotRun; no positive authenticated result claimed..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

New private verification source proposal: exact fuzz/fuzz_targets/schema_parse.rs relative ../../../fuzz/fuzz_targets/schema_parse.rs to crates/samueldb-encoding/src/decoder.rs as one private cfg(test)-only child under existing native d1c-id1 selected owner unit target. No standalone Cargo integration/fuzz target, dependency, production module, public export, changed previous ordinary graph or relocation. Preserve existing owner inline tests; exact independent future compiler path, owner role/feature closure, and P-SAFE unit graph must be confirmed; duplicate target or ordinary inclusion refuses. Keep previously approved fuzz package matrix unchanged: this is an Encoding-owner private unit child, not another Cargo fuzz feature. Ordinary mode3 Encoding retains exact eleven roles canonical, checksum, compatibility, composite_encoding, decoder, encoder, format_version, lib, numeric_encoding, type_encoding, validation; direct normal Types, Numeric, Resource, Platform, Error plus its previously pinned compute-sha256 =0.0.4 default-off, zero dev/build. Additional private child only under the same explicit selected unit profile. No interchange or provider role.

Controlling design references: [encoding.md](../../docs/implementation/crates/encoding.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [schema_parse.contract.md](../../fuzz/fuzz_targets/schema_parse.contract.md) · [decoder.contract.md](src/decoder.contract.md).

**REQ-33F7408BE857160533C3-R197-02.** crates/samueldb-encoding/Cargo.toml.contract.md MUST preserve exact previous d1c-id1 ordinary role/edge closure and add only this private test source in matching unit compilation.

**TEST-33F7408BE857160533C3-R197-02 (NotRun; verifies REQ-33F7408BE857160533C3-R197-02).** NotRun: compare selected d1c-id1 ordinary graph versus unit graph with source fuzz/fuzz_targets/schema_parse.rs, existing manifest crates/samueldb-encoding/Cargo.toml.contract.md; inject separate matching test target or unrelated dependency and reject.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Generic raw schema grammar parser, schema DDL and SCHEMA-DRAFT1 migration authority remain distinct; typed descriptor validation beyond selected codec belongs to owner..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 222 — Scoped private CV1 map candidate

**REQ-33F7408BE857160533C3-R222-01.** Select cv1-map-local1 as default-off; it forwards only existing g1-v. Same five normal path dependencies and no dev/build/external edge. Exact module addition interchange.rs. No F1, protected format, new target or provider activation.

**TEST-33F7408BE857160533C3-R222-01 (verifies REQ-33F7408BE857160533C3-R222-01).** Compile selected and g1-v independently; compare resolved dependency/module closure. Local source and verification candidate only; wider interoperability, hosted CI, provider and runtime release remain NotRun.


## Revision 223 — D1C-ID1 structural encoding prerequisite

**REQ-33F7408BE857160533C3-R223-ENC-01.** Owner-approved compute-sha256 =0.0.4 dependency is selected only by the local synthetic d1c-id1 feature, default features explicitly false and no extra features. Exact internal normal edges Types, Numeric, Resource, Platform and Error forward corresponding d1c-id1; existing G1-V graph and map scope unchanged. Downloaded crate archive matches b61a6ec7f387e73e3960874e627d5fdd75ad60427c3216a6d044bab717751775; exact archive source 446995ba54951c1d9f12f22dc7cd675b8fb148fd97af74cd62abe57b43c1a02a, manifest 866dba1b93fbc252f3ebdfa60858855f642f7b9dd207ab4cb744b6f3d0457ad2. Cargo registry cache archive digest equals independent download and generated exact package lock entry. Normalized manifest sets rust-version 1.97, Unlicense public-domain notice, no dependencies/build/proc/native inputs, seven regular archive entries, only Rust source root #![no_std] and #![forbid(unsafe_code)]. No cryptographic provider, AP1/P1R1, encryption or persisted live mode activation.

**TEST-33F7408BE857160533C3-R223-ENC-01 (verifies REQ-33F7408BE857160533C3-R223-ENC-01).** Verify locked selected graph and compile selected exact Rust sources with pinned 1.97.1, external direct normal edge only under mode3; prior independent G1-V and CV1 MAP graphs and tests remain intact. Independent source digest admission and known-answer checks separate from whole-engine qualification. Actual local selected implementation evidence is recorded separately; D0 metadata preserves runtime NotRun.


## R235 actual selected local owner integration

Register exact independent default-off cv1-hello-map0-reference with Resource/g1-v and Error/g1-v only, no Types/Numeric/Platform/general CV1 or external dependency. Register exact ap1-s1-stored-digest with Resource/Error G1-V and already pinned compute-sha256 only (checksum owner evidence separate); reject both with broad G1-V/D1C/map profiles or each other. Existing G1-V/D1C/cv1-map-local1 selectors and direct dependency definitions preserved. HELLO exact seven selected source roles; AP1 exact checksum+lib only; local selected unit graph separately verified.

REQ-33F7408BE857160533C3-R235-01 / TEST-33F7408BE857160533C3-R235-01 — runtime observation remains separate from this contract.


## Revision 236 — Isolated P1R1 structural fixture implementation

Actual isolated p1r1-frame-digest0 selects only Resource/Error g1-v and pinned compute-sha256 =0.0.4 defaults off; no new provider package. Mixed G1-V, D1C, HELLO and AP1 selection refuses. No encryption/authentication or expanded approved scope.


## Revision 238 — Exact archive-id1 structural owner

**REQ-33F7408BE857160533C3-R238-01.** Select default-off archive-id1 atop exact d1c-id1, retaining all existing direct edges and pinned compute-sha256. No new source role/third-party dependency.

**TEST-33F7408BE857160533C3-R238-01 (NotRun in design; verifies REQ-33F7408BE857160533C3-R238-01).** Native selected owner tests and independently computed literal sealed digest/chain fixtures; missing middle reservation member, wrong original header, existing base object reuse, truncation and corrupt later seal, wrong record kind or structural end locator, resource refusal/cancellation and measured grant settlement. Verify actual selected graph and ordinary d1c-id1 regression. Local evidence indexed separately; actual source enrollment/pins, B1/H1 complete semantic replay and publication remain independent.


### Owner decision — 23 December 2026

The owner explicitly approved the isolated durable verification scope after review of the proposed first-party fixture/host graph correction. Any preceding pending-approval statement regarding this exact local reference/verification selection is superseded. This approval covers the implemented narrow fixture-only behavior and measured selected evidence, not the wider unqualified contract: no public writable recovery or restore, production provider or authority, live backup publication, public durable receipt, encryption, plaintext fallback, deployment, or hosted CI admission. Earlier ordinary profiles, identities, excluded cases and unqualified runtime obligations remain in force.
