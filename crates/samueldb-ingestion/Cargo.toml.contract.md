---
document_id: "SDB-DOC-8470F9AC1021BE1E778D"
title: "Build contract: crates/samueldb-ingestion/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-ingestion/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-ingestion/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-ingestion/Cargo.toml"
parent_contract: "docs/implementation/crates/ingestion.md"
parent_basis: "owner crate"
dependencies: ["schema","catalog","model","transaction","security","stream","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-8470F9AC1021BE1E778D-074848E0F6","REQ-8470F9AC1021BE1E778D-2649C12C29","REQ-8470F9AC1021BE1E778D-39988937F7","REQ-8470F9AC1021BE1E778D-BBFC16FDE3","REQ-8470F9AC1021BE1E778D-8BDBFFB283","REQ-8470F9AC1021BE1E778D-5831A23246","REQ-8470F9AC1021BE1E778D-FA19F47C71","REQ-8470F9AC1021BE1E778D-R154-01","REQ-8470F9AC1021BE1E778D-R154-02","REQ-8470F9AC1021BE1E778D-R196-01"]
test_ids: ["TEST-8470F9AC1021BE1E778D-9A8163E88B","TEST-8470F9AC1021BE1E778D-R154-01","TEST-8470F9AC1021BE1E778D-R154-02","TEST-8470F9AC1021BE1E778D-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "a4eefaabb1e55075f38ebd49473f2b8f7095b135a57579c98f4169368bfe2100"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1c0e1298fc74ad35ee2d9dc4c85927b93aa05c51e1718f03e32b24aec66538fc"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-8470F9AC1021BE1E778D-074848E0F6","REQ-8470F9AC1021BE1E778D-2649C12C29"],"requirements":["REQ-8470F9AC1021BE1E778D-39988937F7","REQ-8470F9AC1021BE1E778D-BBFC16FDE3"],"dependency":["REQ-8470F9AC1021BE1E778D-074848E0F6","REQ-8470F9AC1021BE1E778D-2649C12C29"],"failure":["REQ-8470F9AC1021BE1E778D-5831A23246","REQ-8470F9AC1021BE1E778D-FA19F47C71"],"verification":["TEST-8470F9AC1021BE1E778D-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-8470F9AC1021BE1E778D-R154-01","test":"TEST-8470F9AC1021BE1E778D-R154-01","status":"NotRun"},{"requirement":"REQ-8470F9AC1021BE1E778D-R154-02","test":"TEST-8470F9AC1021BE1E778D-R154-02","status":"NotRun"},{"requirement":"REQ-8470F9AC1021BE1E778D-R196-01","test":"TEST-8470F9AC1021BE1E778D-R196-01","status":"NotRun"}]
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure synthetic ingestion/stage/workflow fixture scope approval pending; live adapters, actual Schema/Transaction/processor, media trust, persistent receipts/CAS and authorized imports held."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-ingestion/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-ingestion`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/ingestion.md) governs implementation. The planned crate role is: Stage verified sources and exact mapping; write only approved schema and qualified replay-safe batch or atomic staging publish.

Public boundary: SourceManifest,StageBatch,RejectedRecord,LineageLink.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-storage-native` or transfer that owner’s authority into `samueldb-ingestion`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-schema`, `samueldb-catalog`, `samueldb-model`, `samueldb-transaction`, `samueldb-security`, `samueldb-stream`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed ingestion activation record + pinned workspace policy
   ↓
crates/samueldb-ingestion/Cargo.toml
   ↓
locked resolved package units + ingestion crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-ingestion`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-ingestion` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-INGESTION-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-INGESTION-02: inject a direct normal dependency on `samueldb-storage-native`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-INGESTION-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Stage verified sources and exact mapping; write only approved schema and qualified replay-safe batch or atomic staging publish. All runtime and Cargo execution remain NotRun.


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
| Concurrency | L3: literal candidate | Review context |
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
| REQ-8470F9AC1021BE1E778D-074848E0F6 | 1 | requirement_group |
| REQ-8470F9AC1021BE1E778D-2649C12C29 | 7 | requirement_group |
| REQ-8470F9AC1021BE1E778D-39988937F7 | 11 | requirement_group |
| REQ-8470F9AC1021BE1E778D-BBFC16FDE3 | 17 | requirement_group |
| REQ-8470F9AC1021BE1E778D-8BDBFFB283 | 37 | requirement_group |
| REQ-8470F9AC1021BE1E778D-5831A23246 | 41 | requirement_group |
| REQ-8470F9AC1021BE1E778D-FA19F47C71 | 45 | requirement_group |
| TEST-8470F9AC1021BE1E778D-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/ingestion.md](../../docs/implementation/crates/ingestion.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `schema`, `catalog`, `model`, `transaction`, `security`, `stream`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-ingestion/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-ingestion`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/ingestion.md) governs implementation. The planned crate role is: Stage verified sources and exact mapping; write only approved schema and qualified replay-s […]; existing IDs REQ-8470F9AC1021BE1E778D-074848E0F6, REQ-8470F9AC1021BE1E778D-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-schema`, `samueldb-catalog`, `samueldb-model`, `samueldb-transaction`, `samueldb-security`, `samueldb-stream`, `samueldb-resource`, `samueldb-error`.; existing IDs REQ-8470F9AC1021BE1E778D-39988937F7, REQ-8470F9AC1021BE1E778D-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-ingestion/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-ingestion`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/ingestion.md) governs implementation. The planned crate role is: Stage verified sources and exact mapping; write only approved schema and qualified replay-s […]; existing IDs REQ-8470F9AC1021BE1E778D-074848E0F6, REQ-8470F9AC1021BE1E778D-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-ingestion` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-8470F9AC1021BE1E778D-5831A23246, REQ-8470F9AC1021BE1E778D-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-INGESTION-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-INGESTION-02: inject a direct normal dependency on `samueldb-storage-native`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-INGESTION-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating […]; existing IDs TEST-8470F9AC1021BE1E778D-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-8470F9AC1021BE1E778D-39988937F7, REQ-8470F9AC1021BE1E778D-BBFC16FDE3 and existing verification identifiers TEST-8470F9AC1021BE1E778D-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed package activation record and feature/target tuple -> planned exact dependency graph, not active manifest.

Controlling and related design paths: [ingestion.md](../../docs/implementation/crates/ingestion.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

### Normative behaviour and paired acceptance

**REQ-8470F9AC1021BE1E778D-R154-01.** Package declaration MUST block undeclared direct dependency on samueldb-storage-native, including build or dev units.

**TEST-8470F9AC1021BE1E778D-R154-01 (NotRun; verifies REQ-8470F9AC1021BE1E778D-R154-01).** NotRun: Attempt optional bulk import directly into native storage via build feature; deny graph and require transaction interface.

**REQ-8470F9AC1021BE1E778D-R154-02.** Ingestion build MUST gate media processors by qualified safe profile rather than enable an arbitrary parser in default.

**TEST-8470F9AC1021BE1E778D-R154-02 (NotRun; verifies REQ-8470F9AC1021BE1E778D-R154-02).** NotRun: Propose default native decoder linkage for media ingestion; refuse feature activation, with no parser capability inferred.

### Applicability and remaining decisions

Build and graph evidence only; no runtime profile qualification or source activation.

**Open before D4:** Actual lock, toolchain, external version and target/feature qualification remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 196 — Candidate design closure

### Proposed isolated ingest-v1
Select only existing lib.rs, source.rs, validation.rs, pipeline.rs, bulk.rs, import.rs, media_stage.rs, media_extract_job.rs rooted at lib.rs; explicit default-off ingest-v1; direct normal edges Resource and Error, within existing allowlist, no other package/dev/build/native/proc-macro or target. Resource→Error if selected; Error→none. Existing qualified baseline scopes untouched. No unreviewed opaque authority transfer; independent owner context and safe fallible measured allocation/checks controlling. Native proposed x86_64-unknown-linux-gnu/Rust1.97.1/edition2021/resolver2 baseline, overflow checks, no actual source/build or manifest. Pure synthetic row/field and media fixture context; no Schema/Catalog/Transaction/Security/Stream edge or actual processor.

Controlling design references: [ingestion.md](../../docs/implementation/crates/ingestion.md) · [lib.contract.md](src/lib.contract.md) · [source.contract.md](src/source.contract.md) · [validation.contract.md](src/validation.contract.md) · [pipeline.contract.md](src/pipeline.contract.md) · [bulk.contract.md](src/bulk.contract.md) · [import.contract.md](src/import.contract.md) · [media_stage.contract.md](src/media_stage.contract.md) · [media_extract_job.contract.md](src/media_extract_job.contract.md).

**REQ-8470F9AC1021BE1E778D-R196-01.** ingest-v1 MUST select exact named roles and explicitly reviewed normal graph only; broader operational profiles remain separately held.

**TEST-8470F9AC1021BE1E778D-R196-01 (NotRun; verifies REQ-8470F9AC1021BE1E778D-R196-01).** ingest-v1 graph control: add an unselected owner/runtime edge to actual target; reject selected tuple even if synthetic result matches. Actual graph and tests NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure synthetic ingestion/stage/workflow fixture scope approval pending; live adapters, actual Schema/Transaction/processor, media trust, persistent receipts/CAS and authorized imports held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Exact default-off package declaration

**REQ-8470F9AC1021BE1E778D-R235-MANIFEST-01.** Local default-off package manifest binds only the previously selected exact fixture profiles ingest-v1 and declared normal dependency edges error, resource; g1-v selectors only and dependency defaults disabled. Root workspace membership and lock are separately reconciled, not release or live capability authority. No build/dev/native/external edge or extra Cargo target. Preserve private selected test children only.

**TEST-8470F9AC1021BE1E778D-R235-MANIFEST-01 (NotRun in design; verifies REQ-8470F9AC1021BE1E778D-R235-MANIFEST-01).** Verify actual member metadata, separate selected graphs, resource and error feature closure, default-off build, strict Clippy and scoped tests; rejection of forbidden union where applicable. Actual measured evidence archived separately.
