---
document_id: "SDB-DOC-BF85979A54104D1C2B8A"
title: "Build contract: crates/samueldb-server/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-server/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-server/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-server/Cargo.toml"
parent_contract: "docs/implementation/crates/server.md"
parent_basis: "owner crate"
dependencies: ["core","config","protocol","query","transaction","recovery","security","platform","observability","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-BF85979A54104D1C2B8A-074848E0F6","REQ-BF85979A54104D1C2B8A-2649C12C29","REQ-BF85979A54104D1C2B8A-39988937F7","REQ-BF85979A54104D1C2B8A-BBFC16FDE3","REQ-BF85979A54104D1C2B8A-8BDBFFB283","REQ-BF85979A54104D1C2B8A-5831A23246","REQ-BF85979A54104D1C2B8A-FA19F47C71","REQ-BF85979A54104D1C2B8A-R154-01","REQ-BF85979A54104D1C2B8A-R154-02"]
test_ids: ["TEST-BF85979A54104D1C2B8A-9A8163E88B","TEST-BF85979A54104D1C2B8A-R154-01","TEST-BF85979A54104D1C2B8A-R154-02"]
referenced_requirement_ids: []
prior_document_sha256: "c86bb75a10e717f46384957b3304652378a9aef18ac65e823cb007c8b3edd92c"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "be72a8dff1c82531492c95857a7fa8b86531989a87166a99d86268fe6201a8db"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-BF85979A54104D1C2B8A-074848E0F6","REQ-BF85979A54104D1C2B8A-2649C12C29"],"requirements":["REQ-BF85979A54104D1C2B8A-39988937F7","REQ-BF85979A54104D1C2B8A-BBFC16FDE3"],"dependency":["REQ-BF85979A54104D1C2B8A-074848E0F6","REQ-BF85979A54104D1C2B8A-2649C12C29"],"failure":["REQ-BF85979A54104D1C2B8A-5831A23246","REQ-BF85979A54104D1C2B8A-FA19F47C71"],"verification":["TEST-BF85979A54104D1C2B8A-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-BF85979A54104D1C2B8A-R154-01","test":"TEST-BF85979A54104D1C2B8A-R154-01","status":"NotRun"},{"requirement":"REQ-BF85979A54104D1C2B8A-R154-02","test":"TEST-BF85979A54104D1C2B8A-R154-02","status":"NotRun"}]
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-server/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-server`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/server.md) governs implementation. The planned crate role is: Own composition, listener, lifecycle and authentication adapter. Consume authorized typed outcomes.

Public boundary: ServiceState,Session,RequestRouter,Health,DrainCommand.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-storage-native` or transfer that owner’s authority into `samueldb-server`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-config`, `samueldb-protocol`, `samueldb-query`, `samueldb-transaction`, `samueldb-recovery`, `samueldb-security`, `samueldb-platform`, `samueldb-observability`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed server activation record + pinned workspace policy
   ↓
crates/samueldb-server/Cargo.toml
   ↓
locked resolved package units + server crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-server`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-server` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-SERVER-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-SERVER-02: inject a direct normal dependency on `samueldb-storage-native`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-SERVER-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Own composition, listener, lifecycle and authentication adapter. Consume authorized typed outcomes. All runtime and Cargo execution remain NotRun.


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
| Behaviour | L3: literal candidate | Review context |
| Integration | L17: Integration | Review section |
| Concurrency | L35: literal candidate | Review context |
| Scalability | L29: Scalability | Review section |
| Determinism | L33: Determinism | Review section |
| Resource safety | L37: Resource safety | Review section |
| Security | L3: literal candidate | Review context |
| Errors | L41: Errors | Review section |
| Recovery | L13: literal candidate | Review context |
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
| REQ-BF85979A54104D1C2B8A-074848E0F6 | 1 | requirement_group |
| REQ-BF85979A54104D1C2B8A-2649C12C29 | 7 | requirement_group |
| REQ-BF85979A54104D1C2B8A-39988937F7 | 11 | requirement_group |
| REQ-BF85979A54104D1C2B8A-BBFC16FDE3 | 17 | requirement_group |
| REQ-BF85979A54104D1C2B8A-8BDBFFB283 | 37 | requirement_group |
| REQ-BF85979A54104D1C2B8A-5831A23246 | 41 | requirement_group |
| REQ-BF85979A54104D1C2B8A-FA19F47C71 | 45 | requirement_group |
| TEST-BF85979A54104D1C2B8A-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/server.md](../../docs/implementation/crates/server.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `config`, `protocol`, `query`, `transaction`, `recovery`, `security`, `platform`, `observability`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-server/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-server`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/server.md) governs implementation. The planned crate role is: Own composition, listener, lifecycle and authentication adapter. Consume authorized typed outcomes.; existing IDs REQ-BF85979A54104D1C2B8A-074848E0F6, REQ-BF85979A54104D1C2B8A-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-config`, `samueldb-protocol`, `samueldb-query`, `samueldb-transaction`, `samueldb-recovery`, `samueldb-security`, `samueldb-platform`, `samueldb-observability`, `samueldb-error`.; existing IDs REQ-BF85979A54104D1C2B8A-39988937F7, REQ-BF85979A54104D1C2B8A-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-server/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-server`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/server.md) governs implementation. The planned crate role is: Own composition, listener, lifecycle and authentication adapter. Consume authorized typed outcomes.; existing IDs REQ-BF85979A54104D1C2B8A-074848E0F6, REQ-BF85979A54104D1C2B8A-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-server` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-BF85979A54104D1C2B8A-5831A23246, REQ-BF85979A54104D1C2B8A-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-SERVER-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-SERVER-02: inject a direct normal dependency on `samueldb-storage-native`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-SERVER-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an indep […]; existing IDs TEST-BF85979A54104D1C2B8A-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-BF85979A54104D1C2B8A-39988937F7, REQ-BF85979A54104D1C2B8A-BBFC16FDE3 and existing verification identifiers TEST-BF85979A54104D1C2B8A-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Server manifest owns planned declared targets and dependency bindings, not deployment or readiness.

Controlling and related design paths: [server.md](../../docs/implementation/crates/server.md).

### Normative behaviour and paired acceptance

**REQ-BF85979A54104D1C2B8A-R154-01.** MUST verify reviewed direct edge kinds and selected features against server owner ceiling, including conditional composition gate separately

**TEST-BF85979A54104D1C2B8A-R154-01 (NotRun; verifies REQ-BF85979A54104D1C2B8A-R154-01).** NotRun: enable composition edge without qualified shared wiring gate and assert selected target not admitted

**REQ-BF85979A54104D1C2B8A-R154-02.** MUST refuse native storage bypass even in test or optional target and avoid broad graph flattening

**TEST-BF85979A54104D1C2B8A-R154-02 (NotRun; verifies REQ-BF85979A54104D1C2B8A-R154-02).** NotRun: add server direct storage-native test dependency and assert exact target graph rejection

### Applicability and remaining decisions

Only the existing server owner scope and actually qualified profile; no extra capability, provider or operational admission is implied.

**Open before D4:** Implementation, activated feature graph and conformance evidence remain unverified; do not infer D4 from these documentary acceptance criteria.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
