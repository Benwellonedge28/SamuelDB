---
document_id: "SDB-DOC-1674410B0BEB7D494FD8"
title: "Build contract: crates/samueldb-stream/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-stream/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-stream/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-stream/Cargo.toml"
parent_contract: "docs/implementation/crates/stream.md"
parent_basis: "owner crate"
dependencies: ["protocol","core","resource","security","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-1674410B0BEB7D494FD8-074848E0F6","REQ-1674410B0BEB7D494FD8-2649C12C29","REQ-1674410B0BEB7D494FD8-39988937F7","REQ-1674410B0BEB7D494FD8-BBFC16FDE3","REQ-1674410B0BEB7D494FD8-8BDBFFB283","REQ-1674410B0BEB7D494FD8-5831A23246","REQ-1674410B0BEB7D494FD8-FA19F47C71","REQ-1674410B0BEB7D494FD8-R154-01","REQ-1674410B0BEB7D494FD8-R154-02","REQ-1674410B0BEB7D494FD8-R195-01","REQ-1674410B0BEB7D494FD8-R196-01"]
test_ids: ["TEST-1674410B0BEB7D494FD8-9A8163E88B","TEST-1674410B0BEB7D494FD8-R154-01","TEST-1674410B0BEB7D494FD8-R154-02","TEST-1674410B0BEB7D494FD8-R195-01","TEST-1674410B0BEB7D494FD8-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "0bf5fe4af05318b855d4804477df44dcde6aaee72726128dfe5c9474982234a5"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5700e847a050c692594c9d1a07615144e8e3c92354f28a30c28342373d74eb71"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-1674410B0BEB7D494FD8-074848E0F6","REQ-1674410B0BEB7D494FD8-2649C12C29"],"requirements":["REQ-1674410B0BEB7D494FD8-39988937F7","REQ-1674410B0BEB7D494FD8-BBFC16FDE3"],"dependency":["REQ-1674410B0BEB7D494FD8-074848E0F6","REQ-1674410B0BEB7D494FD8-2649C12C29"],"failure":["REQ-1674410B0BEB7D494FD8-5831A23246","REQ-1674410B0BEB7D494FD8-FA19F47C71"],"verification":["TEST-1674410B0BEB7D494FD8-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-1674410B0BEB7D494FD8-R154-01","test":"TEST-1674410B0BEB7D494FD8-R154-01","status":"NotRun"},{"requirement":"REQ-1674410B0BEB7D494FD8-R154-02","test":"TEST-1674410B0BEB7D494FD8-R154-02","status":"NotRun"},{"requirement":"REQ-1674410B0BEB7D494FD8-R195-01","test":"TEST-1674410B0BEB7D494FD8-R195-01","status":"NotRun"},{"requirement":"REQ-1674410B0BEB7D494FD8-R196-01","test":"TEST-1674410B0BEB7D494FD8-R196-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"New verification-only unit composition proposal; separate approval pending","remaining_gate":"Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-stream/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-stream`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/stream.md) governs implementation. The planned crate role is: Provide bounded flow control and transport result/cleanup; not a CDC or mutation authority.

Public boundary: StreamId,CreditGrant,StreamBatch,TerminalStatus.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-cdc` or transfer that owner’s authority into `samueldb-stream`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-protocol`, `samueldb-core`, `samueldb-resource`, `samueldb-security`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed stream activation record + pinned workspace policy
   ↓
crates/samueldb-stream/Cargo.toml
   ↓
locked resolved package units + stream crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-stream`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-stream` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-STREAM-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-STREAM-02: inject a direct normal dependency on `samueldb-cdc`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-STREAM-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Provide bounded flow control and transport result/cleanup; not a CDC or mutation authority. All runtime and Cargo execution remain NotRun.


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
| REQ-1674410B0BEB7D494FD8-074848E0F6 | 1 | requirement_group |
| REQ-1674410B0BEB7D494FD8-2649C12C29 | 7 | requirement_group |
| REQ-1674410B0BEB7D494FD8-39988937F7 | 11 | requirement_group |
| REQ-1674410B0BEB7D494FD8-BBFC16FDE3 | 17 | requirement_group |
| REQ-1674410B0BEB7D494FD8-8BDBFFB283 | 37 | requirement_group |
| REQ-1674410B0BEB7D494FD8-5831A23246 | 41 | requirement_group |
| REQ-1674410B0BEB7D494FD8-FA19F47C71 | 45 | requirement_group |
| TEST-1674410B0BEB7D494FD8-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/stream.md](../../docs/implementation/crates/stream.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `protocol`, `core`, `resource`, `security`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-stream/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-stream`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/stream.md) governs implementation. The planned crate role is: Provide bounded flow control and transport result/cleanup; not a CDC or mutation authority.; existing IDs REQ-1674410B0BEB7D494FD8-074848E0F6, REQ-1674410B0BEB7D494FD8-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-protocol`, `samueldb-core`, `samueldb-resource`, `samueldb-security`, `samueldb-error`.; existing IDs REQ-1674410B0BEB7D494FD8-39988937F7, REQ-1674410B0BEB7D494FD8-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-stream/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-stream`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/stream.md) governs implementation. The planned crate role is: Provide bounded flow control and transport result/cleanup; not a CDC or mutation authority.; existing IDs REQ-1674410B0BEB7D494FD8-074848E0F6, REQ-1674410B0BEB7D494FD8-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-stream` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-1674410B0BEB7D494FD8-5831A23246, REQ-1674410B0BEB7D494FD8-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-STREAM-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-STREAM-02: inject a direct normal dependency on `samueldb-cdc`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-STREAM-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently un […]; existing IDs TEST-1674410B0BEB7D494FD8-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1674410B0BEB7D494FD8-39988937F7, REQ-1674410B0BEB7D494FD8-BBFC16FDE3 and existing verification identifiers TEST-1674410B0BEB7D494FD8-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed package activation record and feature/target tuple -> planned exact dependency graph, not active manifest.

Controlling and related design paths: [stream.md](../../docs/implementation/crates/stream.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

### Normative behaviour and paired acceptance

**REQ-1674410B0BEB7D494FD8-R154-01.** Package declaration MUST block undeclared direct dependency on samueldb-cdc, including build or dev units.

**TEST-1674410B0BEB7D494FD8-R154-01 (NotRun; verifies REQ-1674410B0BEB7D494FD8-R154-01).** NotRun: Introduce CDC crate under restart test feature to directly parse checkpoint; graph refuses inverse edge.

**REQ-1674410B0BEB7D494FD8-R154-02.** Stream build MUST use injected qualified owner ports for restart/progress rather than hidden direct CDC authority.

**TEST-1674410B0BEB7D494FD8-R154-02 (NotRun; verifies REQ-1674410B0BEB7D494FD8-R154-02).** NotRun: A candidate compiles only by reaching private CDC cursor state; reject activation and leave restart unsupported for that target.

### Applicability and remaining decisions

Build and graph evidence only; no runtime profile qualification or source activation.

**Open before D4:** Actual lock, toolchain, external version and target/feature qualification remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

STREAM1-STEP0 proposed package activation design only: The proposed selector stream1-step0-reference is default off; exact selected stream roles: lib.rs, stream.rs, publisher.rs, delivery.rs, subscriber.rs, checkpoint.rs, restart_resume.rs. Normal direct edges stream→Resource and stream→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 22 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The existing allowed edges remain a ceiling, not implicit activation. Inline tests in existing selected files only; no active Cargo manifest or lock/source change. Do not combine this selector with broader profiles by default.

Controlling design references: [stream.md](../../docs/implementation/crates/stream.md) · [126-sdl-stream1-credit-resume-and-gaps.md](../../docs/implementation/126-sdl-stream1-credit-resume-and-gaps.md) · [lib.contract.md](src/lib.contract.md) · [stream.contract.md](src/stream.contract.md) · [publisher.contract.md](src/publisher.contract.md) · [delivery.contract.md](src/delivery.contract.md) · [subscriber.contract.md](src/subscriber.contract.md) · [checkpoint.contract.md](src/checkpoint.contract.md) · [restart_resume.contract.md](src/restart_resume.contract.md).

**REQ-1674410B0BEB7D494FD8-R195-01.** STREAM1-STEP0 selector MUST be default-off with exact planned source/edge closure only.

**TEST-1674410B0BEB7D494FD8-R195-01 (NotRun; verifies REQ-1674410B0BEB7D494FD8-R195-01).** STREAM1-STEP0: test selecting any excluded module/edge or broader public capability in this selected cell; must fail design closure. Actual cargo checks NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

New independent private unit source inclusion records, no new Cargo target or dependency; exact owner graph for each previously approved selected semantic feature as in this manifest is preserved in ordinary builds. Each explicit selected unit profile adds only named existing private child test source and retains original inline test fixtures. stream1-step0-reference: tests/integration/idempotency_and_delivery_receipts.rs from crates/samueldb-stream/src/lib.rs; stream1-step0-reference: tests/integration/subscription_restart.rs from crates/samueldb-stream/src/restart_resume.rs. Never select unrelated features, duplicate same path as separate integration target, or create public export. Actual source/compiler path/cfg role inventory remains separate.

Controlling design references: [stream.md](../../docs/implementation/crates/stream.md) · [lib.contract.md](src/lib.contract.md) · [restart_resume.contract.md](src/restart_resume.contract.md) · [idempotency_and_delivery_receipts.contract.md](../../tests/integration/idempotency_and_delivery_receipts.contract.md) · [subscription_restart.contract.md](../../tests/integration/subscription_restart.contract.md).

**REQ-1674410B0BEB7D494FD8-R196-01.** crates/samueldb-stream/Cargo.toml.contract.md MUST compare exact selected owner unit graph plus the named private child paths, with no normal reachability or new target/edge.

**TEST-1674410B0BEB7D494FD8-R196-01 (NotRun; verifies REQ-1674410B0BEB7D494FD8-R196-01).** NotRun: select crates/samueldb-stream's original ordinary graph for each named selector in the above attachment register; unit-only source(s) tests/integration/idempotency_and_delivery_receipts.rs, tests/integration/subscription_restart.rs appear only as child module(s) of crates/samueldb-stream/src/lib.rs, crates/samueldb-stream/src/restart_resume.rs. Add tests/integration/idempotency_and_delivery_receipts.rs as a separate external integration target in that same selector and reject duplicate inclusion before running the fixture.

**Design handoff disposition:** New verification-only unit composition proposal; separate approval pending.

**Remaining gate:** Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference

**REQ-1674410B0BEB7D494FD8-R235-01.** Concrete default-off exact approved process-local synthetic profile manifest, Resource/Error only, no automatic integration target or external dependency; exact private registered child attachments. No actual transport, storage mutation, durable receipt or deployment authority.

**TEST-1674410B0BEB7D494FD8-R235-01 (NotRun in design; verifies REQ-1674410B0BEB7D494FD8-R235-01).** Exact selected graph and independent local positive and negative fixture controls; actual local runtime evidence separately recorded.
