---
document_id: "SDB-DOC-AA7D958442ACEE20DFD6"
title: "Build contract: crates/samueldb-adaptive/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-adaptive/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-adaptive/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-adaptive/Cargo.toml"
parent_contract: "docs/implementation/crates/adaptive.md"
parent_basis: "owner crate"
dependencies: ["query","storage-api","governance","observability","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-AA7D958442ACEE20DFD6-074848E0F6","REQ-AA7D958442ACEE20DFD6-2649C12C29","REQ-AA7D958442ACEE20DFD6-39988937F7","REQ-AA7D958442ACEE20DFD6-BBFC16FDE3","REQ-AA7D958442ACEE20DFD6-8BDBFFB283","REQ-AA7D958442ACEE20DFD6-5831A23246","REQ-AA7D958442ACEE20DFD6-FA19F47C71","REQ-AA7D958442ACEE20DFD6-R154-01","REQ-AA7D958442ACEE20DFD6-R154-02"]
test_ids: ["TEST-AA7D958442ACEE20DFD6-9A8163E88B","TEST-AA7D958442ACEE20DFD6-R154-01","TEST-AA7D958442ACEE20DFD6-R154-02"]
referenced_requirement_ids: []
prior_document_sha256: "8fdfcc459911938a2c326f7fd6190b2e522a04e014c793055b731cfee07e3cd2"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "33ff1171eb93b7a305668bc2089f1c7e94d8cbd8f2716711f5bbab539cc1afda"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-AA7D958442ACEE20DFD6-074848E0F6","REQ-AA7D958442ACEE20DFD6-2649C12C29"],"requirements":["REQ-AA7D958442ACEE20DFD6-39988937F7","REQ-AA7D958442ACEE20DFD6-BBFC16FDE3"],"dependency":["REQ-AA7D958442ACEE20DFD6-074848E0F6","REQ-AA7D958442ACEE20DFD6-2649C12C29"],"failure":["REQ-AA7D958442ACEE20DFD6-5831A23246","REQ-AA7D958442ACEE20DFD6-FA19F47C71"],"verification":["TEST-AA7D958442ACEE20DFD6-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-AA7D958442ACEE20DFD6-R154-01","test":"TEST-AA7D958442ACEE20DFD6-R154-01","status":"NotRun"},{"requirement":"REQ-AA7D958442ACEE20DFD6-R154-02","test":"TEST-AA7D958442ACEE20DFD6-R154-02","status":"NotRun"}]
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-adaptive/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-adaptive`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/adaptive.md) governs implementation. The planned crate role is: Recommend safe bounded reversible actions; actual authority delegated to catalog/transaction/scoped operator.

Public boundary: WorkloadWindow,Recommendation,CanaryPlan,RollbackMarker.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-transaction` or transfer that owner’s authority into `samueldb-adaptive`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-query`, `samueldb-storage-api`, `samueldb-governance`, `samueldb-observability`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed adaptive activation record + pinned workspace policy
   ↓
crates/samueldb-adaptive/Cargo.toml
   ↓
locked resolved package units + adaptive crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-adaptive`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-adaptive` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-ADAPTIVE-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-ADAPTIVE-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-ADAPTIVE-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Recommend safe bounded reversible actions; actual authority delegated to catalog/transaction/scoped operator. All runtime and Cargo execution remain NotRun.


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
| REQ-AA7D958442ACEE20DFD6-074848E0F6 | 1 | requirement_group |
| REQ-AA7D958442ACEE20DFD6-2649C12C29 | 7 | requirement_group |
| REQ-AA7D958442ACEE20DFD6-39988937F7 | 11 | requirement_group |
| REQ-AA7D958442ACEE20DFD6-BBFC16FDE3 | 17 | requirement_group |
| REQ-AA7D958442ACEE20DFD6-8BDBFFB283 | 37 | requirement_group |
| REQ-AA7D958442ACEE20DFD6-5831A23246 | 41 | requirement_group |
| REQ-AA7D958442ACEE20DFD6-FA19F47C71 | 45 | requirement_group |
| TEST-AA7D958442ACEE20DFD6-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/adaptive.md](../../docs/implementation/crates/adaptive.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `query`, `storage-api`, `governance`, `observability`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-adaptive/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-adaptive`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/adaptive.md) governs implementation. The planned crate role is: Recommend safe bounded reversible actions; actual authority delegated to catalog/transaction/s […]; existing IDs REQ-AA7D958442ACEE20DFD6-074848E0F6, REQ-AA7D958442ACEE20DFD6-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-query`, `samueldb-storage-api`, `samueldb-governance`, `samueldb-observability`, `samueldb-resource`, `samueldb-error`.; existing IDs REQ-AA7D958442ACEE20DFD6-39988937F7, REQ-AA7D958442ACEE20DFD6-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-adaptive/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-adaptive`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/adaptive.md) governs implementation. The planned crate role is: Recommend safe bounded reversible actions; actual authority delegated to catalog/transaction/s […]; existing IDs REQ-AA7D958442ACEE20DFD6-074848E0F6, REQ-AA7D958442ACEE20DFD6-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-adaptive` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-AA7D958442ACEE20DFD6-5831A23246, REQ-AA7D958442ACEE20DFD6-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-ADAPTIVE-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-ADAPTIVE-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-ADAPTIVE-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an in […]; existing IDs TEST-AA7D958442ACEE20DFD6-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-AA7D958442ACEE20DFD6-39988937F7, REQ-AA7D958442ACEE20DFD6-BBFC16FDE3 and existing verification identifiers TEST-AA7D958442ACEE20DFD6-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed feature/target tuple and declared dependency graph → eligible resolved units. Design boundary, not a verified Rust API.

Controlling and related design paths: [adaptive.md](../../docs/implementation/crates/adaptive.md) · [15-adaptive-governance-and-integrity.md](../../docs/implementation/15-adaptive-governance-and-integrity.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

### Normative behaviour and paired acceptance

**REQ-AA7D958442ACEE20DFD6-R154-01.** MUST enforce query/storage-api/governance/observability/resource/error direct internal ceiling per activated target and kind

**TEST-AA7D958442ACEE20DFD6-R154-01 (NotRun; verifies REQ-AA7D958442ACEE20DFD6-R154-01).** Dev target imports concrete native store despite default graph clean; reject selected activation. (NotRun).

**REQ-AA7D958442ACEE20DFD6-R154-02.** MUST keep optional adaptive runtime and external provider activation independent from manifest selection

**TEST-AA7D958442ACEE20DFD6-R154-02 (NotRun; verifies REQ-AA7D958442ACEE20DFD6-R154-02).** Build with no advisory qualification; successful lock resolution alone must not start collectors or actuator, and unqualified unsafe build dependency blocks safety gate. (NotRun).

### Applicability and remaining decisions

Manifest declaration only, not runtime admission. Existing profile and authority gates remain controlling.

**Open before D4:** Execute the specific paired fixtures under the named profile and retain independently verified owner/source evidence. Existing runtime acceptance and qualification remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
