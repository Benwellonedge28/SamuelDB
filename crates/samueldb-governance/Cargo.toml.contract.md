---
document_id: "SDB-DOC-7FCFBA72BDD201B74A6B"
title: "Build contract: crates/samueldb-governance/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-governance/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-governance/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-governance/Cargo.toml"
parent_contract: "docs/implementation/crates/governance.md"
parent_basis: "owner crate"
dependencies: ["core","types","security","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-7FCFBA72BDD201B74A6B-074848E0F6","REQ-7FCFBA72BDD201B74A6B-2649C12C29","REQ-7FCFBA72BDD201B74A6B-39988937F7","REQ-7FCFBA72BDD201B74A6B-BBFC16FDE3","REQ-7FCFBA72BDD201B74A6B-8BDBFFB283","REQ-7FCFBA72BDD201B74A6B-5831A23246","REQ-7FCFBA72BDD201B74A6B-FA19F47C71","REQ-7FCFBA72BDD201B74A6B-R153-01","REQ-7FCFBA72BDD201B74A6B-R153-02"]
test_ids: ["TEST-7FCFBA72BDD201B74A6B-9A8163E88B","TEST-7FCFBA72BDD201B74A6B-R153-01","TEST-7FCFBA72BDD201B74A6B-R153-02"]
referenced_requirement_ids: []
prior_document_sha256: "77a94ddad3a4a0ee1e94c1b49864081bde48bafc2c324e8981bb83b2b64b614b"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7f7ef76734061db986380976d0b78238e286b84f021333268ecc649cc53dcefe"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-7FCFBA72BDD201B74A6B-074848E0F6","REQ-7FCFBA72BDD201B74A6B-2649C12C29"],"requirements":["REQ-7FCFBA72BDD201B74A6B-39988937F7","REQ-7FCFBA72BDD201B74A6B-BBFC16FDE3"],"dependency":["REQ-7FCFBA72BDD201B74A6B-074848E0F6","REQ-7FCFBA72BDD201B74A6B-2649C12C29"],"failure":["REQ-7FCFBA72BDD201B74A6B-5831A23246","REQ-7FCFBA72BDD201B74A6B-FA19F47C71"],"verification":["TEST-7FCFBA72BDD201B74A6B-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-7FCFBA72BDD201B74A6B-R153-01","test":"TEST-7FCFBA72BDD201B74A6B-R153-01","status":"NotRun"},{"requirement":"REQ-7FCFBA72BDD201B74A6B-R153-02","test":"TEST-7FCFBA72BDD201B74A6B-R153-02","status":"NotRun"}]
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-governance/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-governance`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/governance.md) governs implementation. The planned crate role is: Evaluate versioned retention, placement and purposes; defer allow/deny enforcement to security and write effects to tx.

Public boundary: Classification,RetentionRule,ResidencyRule,AuditAnchor,Hold.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-transaction` or transfer that owner’s authority into `samueldb-governance`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-types`, `samueldb-security`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed governance activation record + pinned workspace policy
   ↓
crates/samueldb-governance/Cargo.toml
   ↓
locked resolved package units + governance crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-governance`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-governance` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-GOVERNANCE-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-GOVERNANCE-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-GOVERNANCE-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Evaluate versioned retention, placement and purposes; defer allow/deny enforcement to security and write effects to tx. All runtime and Cargo execution remain NotRun.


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
| Security | L3: literal candidate | Review context |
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
| REQ-7FCFBA72BDD201B74A6B-074848E0F6 | 1 | requirement_group |
| REQ-7FCFBA72BDD201B74A6B-2649C12C29 | 7 | requirement_group |
| REQ-7FCFBA72BDD201B74A6B-39988937F7 | 11 | requirement_group |
| REQ-7FCFBA72BDD201B74A6B-BBFC16FDE3 | 17 | requirement_group |
| REQ-7FCFBA72BDD201B74A6B-8BDBFFB283 | 37 | requirement_group |
| REQ-7FCFBA72BDD201B74A6B-5831A23246 | 41 | requirement_group |
| REQ-7FCFBA72BDD201B74A6B-FA19F47C71 | 45 | requirement_group |
| TEST-7FCFBA72BDD201B74A6B-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/governance.md](../../docs/implementation/crates/governance.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `types`, `security`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-governance/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-governance`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/governance.md) governs implementation. The planned crate role is: Evaluate versioned retention, placement and purposes; defer allow/deny enforcement to se […]; existing IDs REQ-7FCFBA72BDD201B74A6B-074848E0F6, REQ-7FCFBA72BDD201B74A6B-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-types`, `samueldb-security`, `samueldb-error`.; existing IDs REQ-7FCFBA72BDD201B74A6B-39988937F7, REQ-7FCFBA72BDD201B74A6B-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-governance/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-governance`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/governance.md) governs implementation. The planned crate role is: Evaluate versioned retention, placement and purposes; defer allow/deny enforcement to se […]; existing IDs REQ-7FCFBA72BDD201B74A6B-074848E0F6, REQ-7FCFBA72BDD201B74A6B-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-governance` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-7FCFBA72BDD201B74A6B-5831A23246, REQ-7FCFBA72BDD201B74A6B-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-GOVERNANCE-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-GOVERNANCE-02: inject a direct normal dependency on `samueldb-transaction`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-GOVERNANCE-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating […]; existing IDs TEST-7FCFBA72BDD201B74A6B-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-7FCFBA72BDD201B74A6B-39988937F7, REQ-7FCFBA72BDD201B74A6B-BBFC16FDE3 and existing verification identifiers TEST-7FCFBA72BDD201B74A6B-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed candidate manifest describes governance units and direct dependency ceiling; no state mutation authority.

Controlling and related design paths: [lib.contract.md](src/lib.contract.md) · [governance.md](../../docs/implementation/crates/governance.md).

### Normative behaviour and paired acceptance

**REQ-7FCFBA72BDD201B74A6B-R153-01.** Direct manifest edges MUST NOT include transaction as workaround for physical retention execution.

**TEST-7FCFBA72BDD201B74A6B-R153-01 (NotRun; verifies REQ-7FCFBA72BDD201B74A6B-R153-01).** NotRun: Add samueldb-transaction direct dev dependency to governance manifest; activation review rejects unapproved edge before builds.

**REQ-7FCFBA72BDD201B74A6B-R153-02.** Governance selected units MUST have exact reviewed edge kind/target/feature and Safe Rust closure.

**TEST-7FCFBA72BDD201B74A6B-R153-02 (NotRun; verifies REQ-7FCFBA72BDD201B74A6B-R153-02).** NotRun: Select approved security edge via unreviewed optional target selector; assert activation gate fails and records missing qualification.

### Applicability and remaining decisions

Governance does not own transaction effects or grant enforcement.

**Open before D4:** No active Cargo manifest or dependency qualification established.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
