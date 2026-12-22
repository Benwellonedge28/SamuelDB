---
document_id: "SDB-DOC-BB052957C3A7D7B38F30"
title: "Build contract: crates/samueldb-cluster/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cluster/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-cluster/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-cluster/Cargo.toml"
parent_contract: "docs/implementation/crates/cluster.md"
parent_basis: "owner crate"
dependencies: ["core","platform","protocol","security","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-BB052957C3A7D7B38F30-074848E0F6","REQ-BB052957C3A7D7B38F30-2649C12C29","REQ-BB052957C3A7D7B38F30-39988937F7","REQ-BB052957C3A7D7B38F30-BBFC16FDE3","REQ-BB052957C3A7D7B38F30-8BDBFFB283","REQ-BB052957C3A7D7B38F30-5831A23246","REQ-BB052957C3A7D7B38F30-FA19F47C71","REQ-BB052957C3A7D7B38F30-R154-01","REQ-BB052957C3A7D7B38F30-R154-02"]
test_ids: ["TEST-BB052957C3A7D7B38F30-9A8163E88B","TEST-BB052957C3A7D7B38F30-R154-01","TEST-BB052957C3A7D7B38F30-R154-02"]
referenced_requirement_ids: []
prior_document_sha256: "539c6e46871e469f3d30b642289dba8b098641eb7cfaf47276bceefb4fbf36c2"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2709b1cbb7dd28796161a628a5ecaf69465a4da368199ff04a7413e26d7611f3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-BB052957C3A7D7B38F30-074848E0F6","REQ-BB052957C3A7D7B38F30-2649C12C29"],"requirements":["REQ-BB052957C3A7D7B38F30-39988937F7","REQ-BB052957C3A7D7B38F30-BBFC16FDE3"],"dependency":["REQ-BB052957C3A7D7B38F30-074848E0F6","REQ-BB052957C3A7D7B38F30-2649C12C29"],"failure":["REQ-BB052957C3A7D7B38F30-5831A23246","REQ-BB052957C3A7D7B38F30-FA19F47C71"],"verification":["TEST-BB052957C3A7D7B38F30-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-BB052957C3A7D7B38F30-R154-01","test":"TEST-BB052957C3A7D7B38F30-R154-01","status":"NotRun"},{"requirement":"REQ-BB052957C3A7D7B38F30-R154-02","test":"TEST-BB052957C3A7D7B38F30-R154-02","status":"NotRun"}]
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-cluster/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-cluster`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/cluster.md) governs implementation. The planned crate role is: Own trusted membership descriptors and topology, not durable follower state; stage authorized membership changes.

Public boundary: GroupId,NodeDescriptor,MembershipConfig,PeerIdentity.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-replication` or transfer that owner’s authority into `samueldb-cluster`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-platform`, `samueldb-protocol`, `samueldb-security`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed cluster activation record + pinned workspace policy
   ↓
crates/samueldb-cluster/Cargo.toml
   ↓
locked resolved package units + cluster crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-cluster`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-cluster` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-CLUSTER-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-CLUSTER-02: inject a direct normal dependency on `samueldb-replication`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-CLUSTER-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Own trusted membership descriptors and topology, not durable follower state; stage authorized membership changes. All runtime and Cargo execution remain NotRun.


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
| REQ-BB052957C3A7D7B38F30-074848E0F6 | 1 | requirement_group |
| REQ-BB052957C3A7D7B38F30-2649C12C29 | 7 | requirement_group |
| REQ-BB052957C3A7D7B38F30-39988937F7 | 11 | requirement_group |
| REQ-BB052957C3A7D7B38F30-BBFC16FDE3 | 17 | requirement_group |
| REQ-BB052957C3A7D7B38F30-8BDBFFB283 | 37 | requirement_group |
| REQ-BB052957C3A7D7B38F30-5831A23246 | 41 | requirement_group |
| REQ-BB052957C3A7D7B38F30-FA19F47C71 | 45 | requirement_group |
| TEST-BB052957C3A7D7B38F30-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cluster.md](../../docs/implementation/crates/cluster.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `platform`, `protocol`, `security`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-cluster/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-cluster`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/cluster.md) governs implementation. The planned crate role is: Own trusted membership descriptors and topology, not durable follower state; stage authorized mem […]; existing IDs REQ-BB052957C3A7D7B38F30-074848E0F6, REQ-BB052957C3A7D7B38F30-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-core`, `samueldb-platform`, `samueldb-protocol`, `samueldb-security`, `samueldb-resource`, `samueldb-error`.; existing IDs REQ-BB052957C3A7D7B38F30-39988937F7, REQ-BB052957C3A7D7B38F30-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-cluster/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-cluster`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/cluster.md) governs implementation. The planned crate role is: Own trusted membership descriptors and topology, not durable follower state; stage authorized mem […]; existing IDs REQ-BB052957C3A7D7B38F30-074848E0F6, REQ-BB052957C3A7D7B38F30-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-cluster` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-BB052957C3A7D7B38F30-5831A23246, REQ-BB052957C3A7D7B38F30-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-CLUSTER-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-CLUSTER-02: inject a direct normal dependency on `samueldb-replication`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-CLUSTER-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an indep […]; existing IDs TEST-BB052957C3A7D7B38F30-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-BB052957C3A7D7B38F30-39988937F7, REQ-BB052957C3A7D7B38F30-BBFC16FDE3 and existing verification identifiers TEST-BB052957C3A7D7B38F30-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Planned cluster package/target/feature dependency declaration; not active manifest.

Controlling and related design paths: [12-replication-and-placement.md](../../docs/implementation/12-replication-and-placement.md) · [cluster.md](../../docs/implementation/crates/cluster.md) · [lib.contract.md](src/lib.contract.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

### Normative behaviour and paired acceptance

**REQ-BB052957C3A7D7B38F30-R154-01.** cluster manifest MUST reject prohibited direct samueldb-replication edge even when hidden in optional feature for trusted membership.

**TEST-BB052957C3A7D7B38F30-R154-01 (NotRun; verifies REQ-BB052957C3A7D7B38F30-R154-01).** NotRun — Inject direct optional samueldb-replication under cluster feature for trusted membership; affected target cannot qualify.

**REQ-BB052957C3A7D7B38F30-R154-02.** cluster manifest MUST review target selector, dependency kind and invoking feature for samueldb-security; allowlist is ceiling only.

**TEST-BB052957C3A7D7B38F30-R154-02 (NotRun; verifies REQ-BB052957C3A7D7B38F30-R154-02).** NotRun — Enable an unreviewed target-specific samueldb-security dev/build edge in cluster fixture for trusted membership; fail affected cell, do not invalidate independently unchanged approved cell.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
