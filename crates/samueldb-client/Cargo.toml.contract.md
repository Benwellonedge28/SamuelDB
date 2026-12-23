---
document_id: "SDB-DOC-50FF1FB958BC17902817"
title: "Build contract: crates/samueldb-client/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-client/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-client/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-client/Cargo.toml"
parent_contract: "docs/implementation/crates/client.md"
parent_basis: "owner crate"
dependencies: ["protocol","core","types","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-50FF1FB958BC17902817-074848E0F6","REQ-50FF1FB958BC17902817-2649C12C29","REQ-50FF1FB958BC17902817-39988937F7","REQ-50FF1FB958BC17902817-BBFC16FDE3","REQ-50FF1FB958BC17902817-8BDBFFB283","REQ-50FF1FB958BC17902817-5831A23246","REQ-50FF1FB958BC17902817-FA19F47C71","REQ-50FF1FB958BC17902817-R154-01","REQ-50FF1FB958BC17902817-R154-02","REQ-50FF1FB958BC17902817-R195-01","REQ-50FF1FB958BC17902817-R196-01","REQ-50FF1FB958BC17902817-R235-01"]
test_ids: ["TEST-50FF1FB958BC17902817-9A8163E88B","TEST-50FF1FB958BC17902817-R154-01","TEST-50FF1FB958BC17902817-R154-02","TEST-50FF1FB958BC17902817-R195-01","TEST-50FF1FB958BC17902817-R196-01","TEST-50FF1FB958BC17902817-R235-01"]
referenced_requirement_ids: []
prior_document_sha256: "2b463d04f51aad16e6c462162d0a7c62632d3f2ecf4c57ec9ee9b7bc68b446b8"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4ebed32bd68d63ef8a28e20dece5afdd610be3f2fdf83f1727c807f35dc8d63e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-50FF1FB958BC17902817-074848E0F6","REQ-50FF1FB958BC17902817-2649C12C29"],"requirements":["REQ-50FF1FB958BC17902817-39988937F7","REQ-50FF1FB958BC17902817-BBFC16FDE3"],"dependency":["REQ-50FF1FB958BC17902817-074848E0F6","REQ-50FF1FB958BC17902817-2649C12C29"],"failure":["REQ-50FF1FB958BC17902817-5831A23246","REQ-50FF1FB958BC17902817-FA19F47C71"],"verification":["TEST-50FF1FB958BC17902817-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-50FF1FB958BC17902817-R154-01","test":"TEST-50FF1FB958BC17902817-R154-01","status":"NotRun"},{"requirement":"REQ-50FF1FB958BC17902817-R154-02","test":"TEST-50FF1FB958BC17902817-R154-02","status":"NotRun"},{"requirement":"REQ-50FF1FB958BC17902817-R195-01","test":"TEST-50FF1FB958BC17902817-R195-01","status":"NotRun"},{"requirement":"REQ-50FF1FB958BC17902817-R196-01","test":"TEST-50FF1FB958BC17902817-R196-01","status":"NotRun"},{"requirement":"REQ-50FF1FB958BC17902817-R235-01","test":"TEST-50FF1FB958BC17902817-R235-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"New verification-only unit composition proposal; separate approval pending","remaining_gate":"Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-client/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-client`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/client.md) governs implementation. The planned crate role is: Negotiate feature/profile and implement bounded retry only by server evidence; preserve exact types.

Public boundary: ClientSession,RetryPolicy,ScopedCursor,StreamReader.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-storage-native` or transfer that owner’s authority into `samueldb-client`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-protocol`, `samueldb-core`, `samueldb-types`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed client activation record + pinned workspace policy
   ↓
crates/samueldb-client/Cargo.toml
   ↓
locked resolved package units + client crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-client`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-client` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-CLIENT-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-CLIENT-02: inject a direct normal dependency on `samueldb-storage-native`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-CLIENT-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Negotiate feature/profile and implement bounded retry only by server evidence; preserve exact types. All runtime and Cargo execution remain NotRun.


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
| Security | L39: literal candidate | Review context |
| Errors | L41: Errors | Review section |
| Recovery | L3: literal candidate | Review context |
| Serialization | L45: Serialization | Review section |
| Compatibility | L3: literal candidate | Review context |
| Observability | L3: literal candidate | Review context |
| Testing | L49: Testing | Review section |
| Acceptance criteria | L39: literal candidate | Review context |
| Traceability | L37: Resource safety | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-50FF1FB958BC17902817-074848E0F6 | 1 | requirement_group |
| REQ-50FF1FB958BC17902817-2649C12C29 | 7 | requirement_group |
| REQ-50FF1FB958BC17902817-39988937F7 | 11 | requirement_group |
| REQ-50FF1FB958BC17902817-BBFC16FDE3 | 17 | requirement_group |
| REQ-50FF1FB958BC17902817-8BDBFFB283 | 37 | requirement_group |
| REQ-50FF1FB958BC17902817-5831A23246 | 41 | requirement_group |
| REQ-50FF1FB958BC17902817-FA19F47C71 | 45 | requirement_group |
| TEST-50FF1FB958BC17902817-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/client.md](../../docs/implementation/crates/client.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `protocol`, `core`, `types`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-client/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-client`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/client.md) governs implementation. The planned crate role is: Negotiate feature/profile and implement bounded retry only by server evidence; preserve exact types.; existing IDs REQ-50FF1FB958BC17902817-074848E0F6, REQ-50FF1FB958BC17902817-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-protocol`, `samueldb-core`, `samueldb-types`, `samueldb-resource`, `samueldb-error`.; existing IDs REQ-50FF1FB958BC17902817-39988937F7, REQ-50FF1FB958BC17902817-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-client/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-client`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/client.md) governs implementation. The planned crate role is: Negotiate feature/profile and implement bounded retry only by server evidence; preserve exact types.; existing IDs REQ-50FF1FB958BC17902817-074848E0F6, REQ-50FF1FB958BC17902817-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-client` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-50FF1FB958BC17902817-5831A23246, REQ-50FF1FB958BC17902817-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-CLIENT-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-CLIENT-02: inject a direct normal dependency on `samueldb-storage-native`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-CLIENT-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an indep […]; existing IDs TEST-50FF1FB958BC17902817-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-50FF1FB958BC17902817-39988937F7, REQ-50FF1FB958BC17902817-BBFC16FDE3 and existing verification identifiers TEST-50FF1FB958BC17902817-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Client crate planned dependencies and qualified target manifest.

Controlling and related design paths: [client.md](../../docs/implementation/crates/client.md).

### Normative behaviour and paired acceptance

**REQ-50FF1FB958BC17902817-R154-01.** MUST permit only reviewed protocol/core/types/resource/error direct edges, without a hidden storage or runtime-provider dependency

**TEST-50FF1FB958BC17902817-R154-01 (NotRun; verifies REQ-50FF1FB958BC17902817-R154-01).** NotRun: insert storage-native feature-controlled edge and assert selected client target graph refusal

**REQ-50FF1FB958BC17902817-R154-02.** MUST keep unqualified optional profile from enabling itself through default activation even when base client builds

**TEST-50FF1FB958BC17902817-R154-02 (NotRun; verifies REQ-50FF1FB958BC17902817-R154-02).** NotRun: mark foreign-source optional profile unsupported and attempt default activation; verify no activated foreign-source target

### Applicability and remaining decisions

Only the existing client owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

CLIENT-EXCHANGE0 proposed package activation design only: The proposed selector client-exchange0-reference is default off; exact selected client roles: lib.rs, client.rs, connection.rs, error.rs, pool.rs, transaction.rs, foreign_source.rs. Normal direct edges client→Resource and client→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 22 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The existing allowed edges remain a ceiling, not implicit activation. Inline tests in existing selected files only; no active Cargo manifest or lock/source change. Do not combine this selector with broader profiles by default.

Controlling design references: [client.md](../../docs/implementation/crates/client.md) · [353-r052-durable-client-compatibility.md](../../docs/implementation/353-r052-durable-client-compatibility.md) · [lib.contract.md](src/lib.contract.md) · [client.contract.md](src/client.contract.md) · [connection.contract.md](src/connection.contract.md) · [error.contract.md](src/error.contract.md) · [pool.contract.md](src/pool.contract.md) · [transaction.contract.md](src/transaction.contract.md) · [foreign_source.contract.md](src/foreign_source.contract.md).

**REQ-50FF1FB958BC17902817-R195-01.** CLIENT-EXCHANGE0 selector MUST be default-off with exact planned source/edge closure only.

**TEST-50FF1FB958BC17902817-R195-01 (NotRun; verifies REQ-50FF1FB958BC17902817-R195-01).** CLIENT-EXCHANGE0: test selecting any excluded module/edge or broader public capability in this selected cell; must fail design closure. Actual cargo checks NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

New independent private unit source inclusion records, no new Cargo target or dependency; exact owner graph for each previously approved selected semantic feature as in this manifest is preserved in ordinary builds. Each explicit selected unit profile adds only named existing private child test source and retains original inline test fixtures. client-exchange0-reference: tests/compatibility/opaque_outcome_adapters.rs from crates/samueldb-client/src/transaction.rs; client-exchange0-reference: tests/integration/federation.rs from crates/samueldb-client/src/foreign_source.rs; client-exchange0-reference: tests/integration/outbox_interchange_and_federation.rs from crates/samueldb-client/src/foreign_source.rs. Never select unrelated features, duplicate same path as separate integration target, or create public export. Actual source/compiler path/cfg role inventory remains separate.

Controlling design references: [client.md](../../docs/implementation/crates/client.md) · [transaction.contract.md](src/transaction.contract.md) · [foreign_source.contract.md](src/foreign_source.contract.md) · [opaque_outcome_adapters.contract.md](../../tests/compatibility/opaque_outcome_adapters.contract.md) · [federation.contract.md](../../tests/integration/federation.contract.md) · [outbox_interchange_and_federation.contract.md](../../tests/integration/outbox_interchange_and_federation.contract.md).

**REQ-50FF1FB958BC17902817-R196-01.** crates/samueldb-client/Cargo.toml.contract.md MUST compare exact selected owner unit graph plus the named private child paths, with no normal reachability or new target/edge.

**TEST-50FF1FB958BC17902817-R196-01 (NotRun; verifies REQ-50FF1FB958BC17902817-R196-01).** NotRun: select crates/samueldb-client's original ordinary graph for each named selector in the above attachment register; unit-only source(s) tests/compatibility/opaque_outcome_adapters.rs, tests/integration/federation.rs, tests/integration/outbox_interchange_and_federation.rs appear only as child module(s) of crates/samueldb-client/src/transaction.rs, crates/samueldb-client/src/foreign_source.rs, crates/samueldb-client/src/foreign_source.rs. Add tests/compatibility/opaque_outcome_adapters.rs as a separate external integration target in that same selector and reject duplicate inclusion before running the fixture.

**Design handoff disposition:** New verification-only unit composition proposal; separate approval pending.

**Remaining gate:** Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-50FF1FB958BC17902817-R235-01: Materialize the exact approved existing local fixture package candidate as non-default workspace member under its selected default-off feature and explicit single library root. Root admission separately reconciles all internal lock identities; no automatic targets, external/dev/build/proc-macro additions or runtime profile activation. Preserve the exact earlier named role and dependency ceilings.

TEST-50FF1FB958BC17902817-R235-01: Independently inspect selected package Cargo tree, source dep-info, default-off and exact feature test/Clippy. For multi-cell Protocol reject mixed selectors; index family evidence retains prior external host fixtures where direct Platform/Registry edges excluded. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.
