---
document_id: "SDB-DOC-B95632EB5F3729D9FE13"
title: "Build contract: crates/samueldb-cdc/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cdc/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-cdc/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-cdc/Cargo.toml"
parent_contract: "docs/implementation/crates/cdc.md"
parent_basis: "owner crate"
dependencies: ["transaction","wal","security","stream","core","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-B95632EB5F3729D9FE13-074848E0F6","REQ-B95632EB5F3729D9FE13-2649C12C29","REQ-B95632EB5F3729D9FE13-39988937F7","REQ-B95632EB5F3729D9FE13-BBFC16FDE3","REQ-B95632EB5F3729D9FE13-8BDBFFB283","REQ-B95632EB5F3729D9FE13-5831A23246","REQ-B95632EB5F3729D9FE13-FA19F47C71","REQ-B95632EB5F3729D9FE13-R154-01","REQ-B95632EB5F3729D9FE13-R154-02","REQ-B95632EB5F3729D9FE13-R195-01"]
test_ids: ["TEST-B95632EB5F3729D9FE13-9A8163E88B","TEST-B95632EB5F3729D9FE13-R154-01","TEST-B95632EB5F3729D9FE13-R154-02","TEST-B95632EB5F3729D9FE13-R195-01"]
referenced_requirement_ids: []
prior_document_sha256: "2e800fdb7a84110c4631cc05279ba505fd34e21ded5b264b8b90e75907a8f5a0"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1f3b533984a5e46f455c50cc44f0ee045fa75ddc5f0305c39921701ea596e244"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-B95632EB5F3729D9FE13-074848E0F6","REQ-B95632EB5F3729D9FE13-2649C12C29"],"requirements":["REQ-B95632EB5F3729D9FE13-39988937F7","REQ-B95632EB5F3729D9FE13-BBFC16FDE3"],"dependency":["REQ-B95632EB5F3729D9FE13-074848E0F6","REQ-B95632EB5F3729D9FE13-2649C12C29"],"failure":["REQ-B95632EB5F3729D9FE13-5831A23246","REQ-B95632EB5F3729D9FE13-FA19F47C71"],"verification":["TEST-B95632EB5F3729D9FE13-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-B95632EB5F3729D9FE13-R154-01","test":"TEST-B95632EB5F3729D9FE13-R154-01","status":"NotRun"},{"requirement":"REQ-B95632EB5F3729D9FE13-R154-02","test":"TEST-B95632EB5F3729D9FE13-R154-02","status":"NotRun"},{"requirement":"REQ-B95632EB5F3729D9FE13-R195-01","test":"TEST-B95632EB5F3729D9FE13-R195-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-cdc/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-cdc`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/cdc.md) governs implementation. The planned crate role is: Consume published decisions with scoped filtering; checkpoint stable cursor and enforce retention cutoff.

Public boundary: Subscription,ScopedCursor,ChangeEnvelope,SnapshotFrontier.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-distributed` or transfer that owner’s authority into `samueldb-cdc`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-transaction`, `samueldb-wal`, `samueldb-security`, `samueldb-stream`, `samueldb-core`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed cdc activation record + pinned workspace policy
   ↓
crates/samueldb-cdc/Cargo.toml
   ↓
locked resolved package units + cdc crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-cdc`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-cdc` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-CDC-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-CDC-02: inject a direct normal dependency on `samueldb-distributed`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-CDC-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Consume published decisions with scoped filtering; checkpoint stable cursor and enforce retention cutoff. All runtime and Cargo execution remain NotRun.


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
| REQ-B95632EB5F3729D9FE13-074848E0F6 | 1 | requirement_group |
| REQ-B95632EB5F3729D9FE13-2649C12C29 | 7 | requirement_group |
| REQ-B95632EB5F3729D9FE13-39988937F7 | 11 | requirement_group |
| REQ-B95632EB5F3729D9FE13-BBFC16FDE3 | 17 | requirement_group |
| REQ-B95632EB5F3729D9FE13-8BDBFFB283 | 37 | requirement_group |
| REQ-B95632EB5F3729D9FE13-5831A23246 | 41 | requirement_group |
| REQ-B95632EB5F3729D9FE13-FA19F47C71 | 45 | requirement_group |
| TEST-B95632EB5F3729D9FE13-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cdc.md](../../docs/implementation/crates/cdc.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `transaction`, `wal`, `security`, `stream`, `core`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-cdc/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-cdc`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/cdc.md) governs implementation. The planned crate role is: Consume published decisions with scoped filtering; checkpoint stable cursor and enforce retention cutoff.; existing IDs REQ-B95632EB5F3729D9FE13-074848E0F6, REQ-B95632EB5F3729D9FE13-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-transaction`, `samueldb-wal`, `samueldb-security`, `samueldb-stream`, `samueldb-core`, `samueldb-resource`, `samueldb-error`.; existing IDs REQ-B95632EB5F3729D9FE13-39988937F7, REQ-B95632EB5F3729D9FE13-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-cdc/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-cdc`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/cdc.md) governs implementation. The planned crate role is: Consume published decisions with scoped filtering; checkpoint stable cursor and enforce retention cutoff.; existing IDs REQ-B95632EB5F3729D9FE13-074848E0F6, REQ-B95632EB5F3729D9FE13-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-cdc` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-B95632EB5F3729D9FE13-5831A23246, REQ-B95632EB5F3729D9FE13-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-CDC-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-CDC-02: inject a direct normal dependency on `samueldb-distributed`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-CDC-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unc […]; existing IDs TEST-B95632EB5F3729D9FE13-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-B95632EB5F3729D9FE13-39988937F7, REQ-B95632EB5F3729D9FE13-BBFC16FDE3 and existing verification identifiers TEST-B95632EB5F3729D9FE13-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed package activation record and feature/target tuple -> planned exact dependency graph, not active manifest.

Controlling and related design paths: [cdc.md](../../docs/implementation/crates/cdc.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

### Normative behaviour and paired acceptance

**REQ-B95632EB5F3729D9FE13-R154-01.** Package declaration MUST block undeclared direct dependency on samueldb-distributed, including build or dev units.

**TEST-B95632EB5F3729D9FE13-R154-01 (NotRun; verifies REQ-B95632EB5F3729D9FE13-R154-01).** NotRun: Introduce distributed crate as cursor implementation convenience only in dev graph; refuse direct edge.

**REQ-B95632EB5F3729D9FE13-R154-02.** CDC build MUST keep stream dependency as transport only and not expose transport ACK as commit authority.

**TEST-B95632EB5F3729D9FE13-R154-02 (NotRun; verifies REQ-B95632EB5F3729D9FE13-R154-02).** NotRun: Proposed test-only surface reexports transport delivery success as committed record; activation review fails boundary even if compile succeeds.

### Applicability and remaining decisions

Build and graph evidence only; no runtime profile qualification or source activation.

**Open before D4:** Actual lock, toolchain, external version and target/feature qualification remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

C1-STRUCT0 proposed package activation design only: The proposed selector c1-struct0-reference is default off; exact selected cdc roles: lib.rs, checkpoint_format.rs. Normal direct edges cdc→Resource and cdc→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 17 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The existing allowed edges remain a ceiling, not implicit activation. Inline tests in existing selected files only; no active Cargo manifest or lock/source change. Do not combine this selector with broader profiles by default.

CDC-FRONTIER0 proposed package activation design only: The proposed selector cdc-frontier0-reference is default off; exact selected cdc roles: lib.rs, change_record.rs, change_feed.rs, cursor.rs, retention.rs, durable_checkpoint.rs. Normal direct edges cdc→Resource and cdc→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 21 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The existing allowed edges remain a ceiling, not implicit activation. Inline tests in existing selected files only; no active Cargo manifest or lock/source change. Do not combine this selector with broader profiles by default.

Controlling design references: [cdc.md](../../docs/implementation/crates/cdc.md) · [129-c1-checkpoint-format-and-publication.md](../../docs/implementation/129-c1-checkpoint-format-and-publication.md) · [lib.contract.md](src/lib.contract.md) · [checkpoint_format.contract.md](src/checkpoint_format.contract.md) · [125-sdl-stream1-change-semantics.md](../../docs/implementation/125-sdl-stream1-change-semantics.md) · [change_record.contract.md](src/change_record.contract.md) · [change_feed.contract.md](src/change_feed.contract.md) · [cursor.contract.md](src/cursor.contract.md) · [retention.contract.md](src/retention.contract.md) · [durable_checkpoint.contract.md](src/durable_checkpoint.contract.md).

**REQ-B95632EB5F3729D9FE13-R195-01.** C1-STRUCT0 selector MUST be default-off with exact planned source/edge closure only. Additionally: CDC-FRONTIER0 selector MUST be default-off with exact planned source/edge closure only.

**TEST-B95632EB5F3729D9FE13-R195-01 (NotRun; verifies REQ-B95632EB5F3729D9FE13-R195-01).** C1-STRUCT0: test selecting any excluded module/edge or broader public capability in this selected cell; must fail design closure. Actual cargo checks NotRun. Additionally: CDC-FRONTIER0: test selecting any excluded module/edge or broader public capability in this selected cell; must fail design closure. Actual cargo checks NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 235 — Exact default-off package declaration

**REQ-B95632EB5F3729D9FE13-R235-MANIFEST-01.** Local default-off package manifest binds only the previously selected exact fixture profiles cdc-frontier0-reference, c1-struct0-reference and declared normal dependency edges error, resource; g1-v selectors only and dependency defaults disabled. Root workspace membership and lock are separately reconciled, not release or live capability authority. No build/dev/native/external edge or extra Cargo target. Preserve private selected test children only.

**TEST-B95632EB5F3729D9FE13-R235-MANIFEST-01 (NotRun in design; verifies REQ-B95632EB5F3729D9FE13-R235-MANIFEST-01).** Verify actual member metadata, separate selected graphs, resource and error feature closure, default-off build, strict Clippy and scoped tests; rejection of forbidden union where applicable. Actual measured evidence archived separately.
