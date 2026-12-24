---
document_id: "SDB-DOC-BB052957C3A7D7B38F30"
title: "Build contract: crates/samueldb-cluster/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 196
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
requirement_ids: ["REQ-BB052957C3A7D7B38F30-074848E0F6","REQ-BB052957C3A7D7B38F30-2649C12C29","REQ-BB052957C3A7D7B38F30-39988937F7","REQ-BB052957C3A7D7B38F30-BBFC16FDE3","REQ-BB052957C3A7D7B38F30-8BDBFFB283","REQ-BB052957C3A7D7B38F30-5831A23246","REQ-BB052957C3A7D7B38F30-FA19F47C71","REQ-BB052957C3A7D7B38F30-R154-01","REQ-BB052957C3A7D7B38F30-R154-02","REQ-BB052957C3A7D7B38F30-R195-01","REQ-BB052957C3A7D7B38F30-R196-01"]
test_ids: ["TEST-BB052957C3A7D7B38F30-9A8163E88B","TEST-BB052957C3A7D7B38F30-R154-01","TEST-BB052957C3A7D7B38F30-R154-02","TEST-BB052957C3A7D7B38F30-R195-01","TEST-BB052957C3A7D7B38F30-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "539c6e46871e469f3d30b642289dba8b098641eb7cfaf47276bceefb4fbf36c2"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "2cf2151ab4877d28dc5cf0a069e5e80876aa33f836ac390efcd2971325b0ea6b"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-BB052957C3A7D7B38F30-074848E0F6","REQ-BB052957C3A7D7B38F30-2649C12C29"],"requirements":["REQ-BB052957C3A7D7B38F30-39988937F7","REQ-BB052957C3A7D7B38F30-BBFC16FDE3"],"dependency":["REQ-BB052957C3A7D7B38F30-074848E0F6","REQ-BB052957C3A7D7B38F30-2649C12C29"],"failure":["REQ-BB052957C3A7D7B38F30-5831A23246","REQ-BB052957C3A7D7B38F30-FA19F47C71"],"verification":["TEST-BB052957C3A7D7B38F30-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-BB052957C3A7D7B38F30-R154-01","test":"TEST-BB052957C3A7D7B38F30-R154-01","status":"NotRun"},{"requirement":"REQ-BB052957C3A7D7B38F30-R154-02","test":"TEST-BB052957C3A7D7B38F30-R154-02","status":"NotRun"},{"requirement":"REQ-BB052957C3A7D7B38F30-R195-01","test":"TEST-BB052957C3A7D7B38F30-R195-01","status":"NotRun"},{"requirement":"REQ-BB052957C3A7D7B38F30-R196-01","test":"TEST-BB052957C3A7D7B38F30-R196-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"New verification-only unit composition proposal; separate approval pending","remaining_gate":"Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun."}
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


## Revision 195 — Candidate design closure

JOINT-COUNT0 proposed package activation design only: The proposed selector joint-count0-reference is default off; exact selected cluster roles: lib.rs, membership.rs, node.rs, topology.rs. Normal direct edges cluster→Resource and cluster→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 19 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The existing allowed edges remain a ceiling, not implicit activation. Inline tests in existing selected files only; no active Cargo manifest or lock/source change. Do not combine this selector with broader profiles by default.

PLACE-FIX0 proposed package activation design only: The proposed selector place-fix0-reference is default off; exact selected cluster roles: lib.rs, discovery.rs, health.rs, placement.rs, rebalancing.rs. Normal direct edges cluster→Resource and cluster→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 20 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun. The existing allowed edges remain a ceiling, not implicit activation. Inline tests in existing selected files only; no active Cargo manifest or lock/source change. Do not combine this selector with broader profiles by default.

Controlling design references: [cluster.md](../../docs/implementation/crates/cluster.md) · [216-p023-prepared-membership-takeover.md](../../docs/implementation/216-p023-prepared-membership-takeover.md) · [lib.contract.md](src/lib.contract.md) · [membership.contract.md](src/membership.contract.md) · [node.contract.md](src/node.contract.md) · [topology.contract.md](src/topology.contract.md) · [276-p029-geo-placement-enforcement.md](../../docs/implementation/276-p029-geo-placement-enforcement.md) · [discovery.contract.md](src/discovery.contract.md) · [health.contract.md](src/health.contract.md) · [placement.contract.md](src/placement.contract.md) · [rebalancing.contract.md](src/rebalancing.contract.md).

**REQ-BB052957C3A7D7B38F30-R195-01.** JOINT-COUNT0 selector MUST be default-off with exact planned source/edge closure only. Additionally: PLACE-FIX0 selector MUST be default-off with exact planned source/edge closure only.

**TEST-BB052957C3A7D7B38F30-R195-01 (NotRun; verifies REQ-BB052957C3A7D7B38F30-R195-01).** JOINT-COUNT0: test selecting any excluded module/edge or broader public capability in this selected cell; must fail design closure. Actual cargo checks NotRun. Additionally: PLACE-FIX0: test selecting any excluded module/edge or broader public capability in this selected cell; must fail design closure. Actual cargo checks NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

New independent private unit source inclusion records, no new Cargo target or dependency; exact owner graph for each previously approved selected semantic feature as in this manifest is preserved in ordinary builds. Each explicit selected unit profile adds only named existing private child test source and retains original inline test fixtures. joint-count0-reference: tests/fault/network_partition.rs from crates/samueldb-cluster/src/lib.rs; joint-count0-reference: tests/integration/frontier_and_membership.rs from crates/samueldb-cluster/src/membership.rs. Never select unrelated features, duplicate same path as separate integration target, or create public export. Actual source/compiler path/cfg role inventory remains separate.

Controlling design references: [cluster.md](../../docs/implementation/crates/cluster.md) · [lib.contract.md](src/lib.contract.md) · [membership.contract.md](src/membership.contract.md) · [network_partition.contract.md](../../tests/fault/network_partition.contract.md) · [frontier_and_membership.contract.md](../../tests/integration/frontier_and_membership.contract.md).

**REQ-BB052957C3A7D7B38F30-R196-01.** crates/samueldb-cluster/Cargo.toml.contract.md MUST compare exact selected owner unit graph plus the named private child paths, with no normal reachability or new target/edge.

**TEST-BB052957C3A7D7B38F30-R196-01 (NotRun; verifies REQ-BB052957C3A7D7B38F30-R196-01).** NotRun: select crates/samueldb-cluster's original ordinary graph for each named selector in the above attachment register; unit-only source(s) tests/fault/network_partition.rs, tests/integration/frontier_and_membership.rs appear only as child module(s) of crates/samueldb-cluster/src/lib.rs, crates/samueldb-cluster/src/membership.rs. Add tests/fault/network_partition.rs as a separate external integration target in that same selector and reject duplicate inclusion before running the fixture.

**Design handoff disposition:** New verification-only unit composition proposal; separate approval pending.

**Remaining gate:** Actual selector and selected source inventories, path resolution, compiler and runtime evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered default-off package manifest

**REQ-BB052957C3A7D7B38F30-R235-01.** Concrete manifest selects only independently approved synthetic reference profiles (joint-count0-reference, place-fix0-reference), default-off, inherited exact workspace package/lints, no auto-discovered executable, external integration target or build script; only approved Resource/Error optional normal edges with g1-v defaults off. Existing gated source role and private unit attachments preserved. No native provider, live runtime or production authority.

**TEST-BB052957C3A7D7B38F30-R235-01 (NotRun in design; verifies REQ-BB052957C3A7D7B38F30-R235-01).** Check exact selected compiler role graph and dependency closure, neutral inert package and strict profile execution; separate actual local evidence.
