---
document_id: "SDB-DOC-EC51D4ED5CD4753993AA"
title: "Build contract: crates/samueldb-index-btree/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-index-btree/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-index-btree/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-index-btree/Cargo.toml"
parent_contract: "docs/implementation/crates/index-btree.md"
parent_basis: "owner crate"
dependencies: ["index-api","types","encoding","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-EC51D4ED5CD4753993AA-074848E0F6","REQ-EC51D4ED5CD4753993AA-2649C12C29","REQ-EC51D4ED5CD4753993AA-39988937F7","REQ-EC51D4ED5CD4753993AA-BBFC16FDE3","REQ-EC51D4ED5CD4753993AA-8BDBFFB283","REQ-EC51D4ED5CD4753993AA-5831A23246","REQ-EC51D4ED5CD4753993AA-FA19F47C71","REQ-EC51D4ED5CD4753993AA-R153-01","REQ-EC51D4ED5CD4753993AA-R153-02","REQ-EC51D4ED5CD4753993AA-R196-01","REQ-EC51D4ED5CD4753993AA-R197-01","REQ-EC51D4ED5CD4753993AA-R235-01"]
test_ids: ["TEST-EC51D4ED5CD4753993AA-9A8163E88B","TEST-EC51D4ED5CD4753993AA-R153-01","TEST-EC51D4ED5CD4753993AA-R153-02","TEST-EC51D4ED5CD4753993AA-R196-01","TEST-EC51D4ED5CD4753993AA-R197-01","TEST-EC51D4ED5CD4753993AA-R235-01"]
referenced_requirement_ids: []
prior_document_sha256: "9abbcf36a9187a8ff93b578acce08c81f0c6135ad52636fdc00bd1fc124993b2"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9a447635d28028cc44dd75e4afaf11ab7fcd6b0b60861bf11f3bd8d10ce0370b"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-EC51D4ED5CD4753993AA-074848E0F6","REQ-EC51D4ED5CD4753993AA-2649C12C29"],"requirements":["REQ-EC51D4ED5CD4753993AA-39988937F7","REQ-EC51D4ED5CD4753993AA-BBFC16FDE3"],"dependency":["REQ-EC51D4ED5CD4753993AA-074848E0F6","REQ-EC51D4ED5CD4753993AA-2649C12C29"],"failure":["REQ-EC51D4ED5CD4753993AA-5831A23246","REQ-EC51D4ED5CD4753993AA-FA19F47C71"],"verification":["TEST-EC51D4ED5CD4753993AA-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-EC51D4ED5CD4753993AA-R153-01","test":"TEST-EC51D4ED5CD4753993AA-R153-01","status":"NotRun"},{"requirement":"REQ-EC51D4ED5CD4753993AA-R153-02","test":"TEST-EC51D4ED5CD4753993AA-R153-02","status":"NotRun"},{"requirement":"REQ-EC51D4ED5CD4753993AA-R196-01","test":"TEST-EC51D4ED5CD4753993AA-R196-01","status":"NotRun"},{"requirement":"REQ-EC51D4ED5CD4753993AA-R197-01","test":"TEST-EC51D4ED5CD4753993AA-R197-01","status":"NotRun"},{"requirement":"REQ-EC51D4ED5CD4753993AA-R235-01","test":"TEST-EC51D4ED5CD4753993AA-R235-01","status":"NotRun"}]
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"Owner approval exact private test attachment to approved IX-BTREE-F1. Real commit-aligned P071 capture, physical page update/CAS, root authority, generation pins and quarantine remain independently held. Rust NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-index-btree/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-index-btree`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/index-btree.md) governs implementation. The planned crate role is: Use typed ordering and stable tie IDs; stage equality and range candidates, strict range bounds.

Public boundary: RangeIndex,OrderedEntry,RangeBounds,Cursor.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-query` or transfer that owner’s authority into `samueldb-index-btree`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-index-api`, `samueldb-types`, `samueldb-encoding`, `samueldb-resource`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed index-btree activation record + pinned workspace policy
   ↓
crates/samueldb-index-btree/Cargo.toml
   ↓
locked resolved package units + index-btree crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-index-btree`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-index-btree` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-INDEX-BTREE-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-INDEX-BTREE-02: inject a direct normal dependency on `samueldb-query`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-INDEX-BTREE-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Use typed ordering and stable tie IDs; stage equality and range candidates, strict range bounds. All runtime and Cargo execution remain NotRun.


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
| REQ-EC51D4ED5CD4753993AA-074848E0F6 | 1 | requirement_group |
| REQ-EC51D4ED5CD4753993AA-2649C12C29 | 7 | requirement_group |
| REQ-EC51D4ED5CD4753993AA-39988937F7 | 11 | requirement_group |
| REQ-EC51D4ED5CD4753993AA-BBFC16FDE3 | 17 | requirement_group |
| REQ-EC51D4ED5CD4753993AA-8BDBFFB283 | 37 | requirement_group |
| REQ-EC51D4ED5CD4753993AA-5831A23246 | 41 | requirement_group |
| REQ-EC51D4ED5CD4753993AA-FA19F47C71 | 45 | requirement_group |
| TEST-EC51D4ED5CD4753993AA-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/index-btree.md](../../docs/implementation/crates/index-btree.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `index-api`, `types`, `encoding`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-index-btree/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-index-btree`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/index-btree.md) governs implementation. The planned crate role is: Use typed ordering and stable tie IDs; stage equality and range candidates, strict ra […]; existing IDs REQ-EC51D4ED5CD4753993AA-074848E0F6, REQ-EC51D4ED5CD4753993AA-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-index-api`, `samueldb-types`, `samueldb-encoding`, `samueldb-resource`, `samueldb-error`.; existing IDs REQ-EC51D4ED5CD4753993AA-39988937F7, REQ-EC51D4ED5CD4753993AA-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-index-btree/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-index-btree`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/index-btree.md) governs implementation. The planned crate role is: Use typed ordering and stable tie IDs; stage equality and range candidates, strict ra […]; existing IDs REQ-EC51D4ED5CD4753993AA-074848E0F6, REQ-EC51D4ED5CD4753993AA-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-index-btree` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-EC51D4ED5CD4753993AA-5831A23246, REQ-EC51D4ED5CD4753993AA-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-INDEX-BTREE-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-INDEX-BTREE-02: inject a direct normal dependency on `samueldb-query`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-INDEX-BTREE-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an […]; existing IDs TEST-EC51D4ED5CD4753993AA-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-EC51D4ED5CD4753993AA-39988937F7, REQ-EC51D4ED5CD4753993AA-BBFC16FDE3 and existing verification identifiers TEST-EC51D4ED5CD4753993AA-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Planned index-btree package, feature and target selectors to reviewed dependency activation evidence; not active Cargo manifest.

Controlling and related design paths: [07-query-runtime-and-indexes.md](../../docs/implementation/07-query-runtime-and-indexes.md) · [index-btree.md](../../docs/implementation/crates/index-btree.md) · [lib.contract.md](src/lib.contract.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

### Normative behaviour and paired acceptance

**REQ-EC51D4ED5CD4753993AA-R153-01.** The index-btree manifest MUST reject the prohibited direct samueldb-query authority edge regardless of optional selector.

**TEST-EC51D4ED5CD4753993AA-R153-01 (NotRun; verifies REQ-EC51D4ED5CD4753993AA-R153-01).** NotRun — Inject optional direct samueldb-query dependency in the index-btree target used for ordered range comparator candidate fixture; qualified cell rejects even when normally disabled.

**REQ-EC51D4ED5CD4753993AA-R153-02.** The index-btree manifest MUST review kind, feature and target predicate for samueldb-encoding before activating it; candidate allowlist membership is insufficient.

**TEST-EC51D4ED5CD4753993AA-R153-02 (NotRun; verifies REQ-EC51D4ED5CD4753993AA-R153-02).** NotRun — In index-btree enable samueldb-encoding only as an unreviewed target-specific build edge while selecting ordered range comparator candidate fixture; affected cell refuses, unchanged separately qualified cells retain their evidence.

### Applicability and remaining decisions

Qualified existing candidate profile only; candidate evidence is not authoritative query result or commit proof.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 196 — Candidate design closure

IX-BTREE-F1 proposed selector with exact family lib target and named owner edges. IX-*-F1 synthetic immutable candidate profiles: actual typed candidate index construction/retrieval on complete admitted in-memory original fixture source; no live provider, persistence, transaction maintenance, catalog activation, public query release or policy implementation. Each family independently selected. Scope=(source identity,tenant,relation,catalog/descriptor epoch,policy scope,original cut,generation), each identity exact owner-supplied fixture witness. Row identity nonzero private 16-byte identity separate from logical key. Expected complete row ID inventory separately supplied before family stage, exact comparison of independently supplied identities against complete observed records; reject duplicates/missing/additions after charged original enumeration, never infer empty from incomplete. Private IndexStage retains exact descriptor/generation and origin source borrow tied to lifetime; no new live lease. Current fixture policy/scope checked at admission and final candidate transfer; no live authority claim. Candidate result = complete private ordered list of row IDs, optionally positions/scores as named family plus exact origin/descriptor/cut witness. Candidate completeness only relative to declared fixture predicate; not public result, public row truth or actual database coverage. No fallback, automatic provider installation or cursor migration.

Use existing RequestGrant, immutable borrowed inputs and measured retained tickets/charged backing. Exact same-domain Types comparators when admitted; Rational math only through a selected permitted Numeric edge. Checked extent/work, fallible measured capacity, no unchecked code or infallible allocating Clone. Validate scope/selector/cut/generation/descriptor and current stop before payload. Invalid semantic evidence only after charged complete observation; unsupported operation distinct from incomplete/corrupt proof; uninspected data gives only actual scoped refusal. Stage all private row IDs/keys/scores/positions separately charged; final whole result after origin proof and current grant; no partial prefix. Dispose each backing before refund, retain unresolved custody on uncertain cleanup. Stable exact comparisons, no fixed logical limit or host float. No live provider/cutover qualification.

Graph: existing x86_64-unknown-linux-gnu edition2021 lib targets, default-off independent family selector ix-btree-f1/ix-hash-f1/ix-inverted-f1/ix-spatial-f1/ix-vector-f1 selects index-api local-fixture selector and existing g1-v default-off dependencies. Index API exact seven roles index,index_descriptor,index_error,index_key,index_provider,index_scan,lib; API→Types,Core,Resource,Error. Family one existing lib.rs; family→API,Types,Resource,Error; additional Encoding for B-tree/Hash and Numeric for Spatial/Vector only. Inherited closure Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. If Encoding selected Encoding→Types,Numeric,Resource,Platform,Error; Platform→Error,Resource. Existing G1-V roles Types9, Numeric13, Core11, Registry7, Resource8, Error7; B-tree/Hash add Encoding10,Platform6. API+family+55 dependencies=63, B-tree/Hash add16=79. No other role, source, dependency, proc-macro/dev/build/external edge or target. Private fixtures inside existing lib; no actual manifest or source, no build or runtime evidence.

Controlling design references: [index-btree.md](../../docs/implementation/crates/index-btree.md) · [lib.contract.md](src/lib.contract.md) · [index-api.md](../../docs/implementation/crates/index-api.md) · [Cargo.toml.contract.md](../samueldb-index-api/Cargo.toml.contract.md).

**REQ-EC51D4ED5CD4753993AA-R196-01.** IX-BTREE-F1 manifest MUST choose only its own lib role and specified normal closure; no concrete other provider edge.

**TEST-EC51D4ED5CD4753993AA-R196-01 (NotRun; verifies REQ-EC51D4ED5CD4753993AA-R196-01).** IX-BTREE-F1 graph check: one family lib, API7, inherited55, Encoding10 and Platform6; unapproved concrete family or live-storage edge rejected; actual graph NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

One private cfg(test)-only child of crates/samueldb-index-btree/src/lib.rs under exact default-off ix-btree-f1 selected native library/unit invocation, relative path ../../../tests/fault/online_index_cutover.rs resolves to original tests/fault/online_index_cutover.rs. Preserve inline fixtures. No separate Cargo target, dependency or source relocation; no ordinary module or public reexport; verify future compiler unit graph and exact private path. Only same selected semantic role allowed, not feature-union; actual compile and Rust test NotRun. Manifest-level graph admission: 79 inherited selected source roles and exact expected family/Encoding closure, no extra normal edge or separate integration target. Preserve all normal builds and reject any implicit feature union.

Controlling design references: [index-btree.md](../../docs/implementation/crates/index-btree.md) · [online_index_cutover.contract.md](../../tests/fault/online_index_cutover.contract.md) · [lib.contract.md](src/lib.contract.md).

**REQ-EC51D4ED5CD4753993AA-R197-01.** IX-BTREE-F1 manifest MUST preserve its exact selected normal role/edge set, adding only its named private test path with matching cfg.

**TEST-EC51D4ED5CD4753993AA-R197-01 (NotRun; verifies REQ-EC51D4ED5CD4753993AA-R197-01).** OI-GRAPH01: verify actual selected unit path and cfg against 79 inherited selected source roles and exact expected family/Encoding closure, no extra normal edge or separate integration target. Normal library omits this child; graph observation NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** Owner approval exact private test attachment to approved IX-BTREE-F1. Real commit-aligned P071 capture, physical page update/CAS, root authority, generation pins and quarantine remain independently held. Rust NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 local fixture source and selected workspace candidate

REQ-EC51D4ED5CD4753993AA-R235-01: Materialize the exact approved existing local fixture package candidate as non-default workspace member under its selected default-off feature and explicit single library root. Root admission separately reconciles all internal lock identities; no automatic targets, external/dev/build/proc-macro additions or runtime profile activation. Preserve the exact earlier named role and dependency ceilings.

TEST-EC51D4ED5CD4753993AA-R235-01: Independently inspect selected package Cargo tree, source dep-info, default-off and exact feature test/Clippy. For multi-cell Protocol reject mixed selectors; index family evidence retains prior external host fixtures where direct Platform/Registry edges excluded. Separate exact actual local build/graph/test register; no hosted CI, live network, public authority or deployment evidence.


## Revision 237 — Owner-approved actual Btree fixture verification

User-approved minimal fixture dependency correction: separate default-off verify-online-index-fixture-cuts forwards exact ix-btree-f1 and adds direct existing Core/Registry/Platform g1-v only for genuine negotiated TypeContext, qualified volatile memory provider and BoundG1vEncoder construction inside the named private unit. No global dev dependency or extra source/target, prior ix-btree-f1 ordinary graph unchanged. Selected normal feature graph has three added optional edges, only test child uses them; no added production exports or activation.
