---
document_id: "SDB-DOC-CE03E74C2BBDFAD2BA00"
title: "Build contract: crates/samueldb-query/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 25
package_revision: 250
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-query/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-query/Cargo.toml"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: ["catalog","types","numeric","model","transaction","index-api","security","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review; optional language-api edge only in R023 profile"
requirement_ids: ["REQ-CE03E74C2BBDFAD2BA00-074848E0F6","REQ-CE03E74C2BBDFAD2BA00-2649C12C29","REQ-CE03E74C2BBDFAD2BA00-39988937F7","REQ-CE03E74C2BBDFAD2BA00-BBFC16FDE3","REQ-CE03E74C2BBDFAD2BA00-8BDBFFB283","REQ-CE03E74C2BBDFAD2BA00-5831A23246","REQ-CE03E74C2BBDFAD2BA00-FA19F47C71","REQ-CE03E74C2BBDFAD2BA00-R152-01","REQ-CE03E74C2BBDFAD2BA00-R152-02","REQ-CE03E74C2BBDFAD2BA00-R164-01","REQ-CE03E74C2BBDFAD2BA00-R166-01","REQ-CE03E74C2BBDFAD2BA00-R168-01","REQ-CE03E74C2BBDFAD2BA00-R169-01","REQ-CE03E74C2BBDFAD2BA00-R170-01","REQ-CE03E74C2BBDFAD2BA00-R171-01","REQ-CE03E74C2BBDFAD2BA00-R172-01","REQ-CE03E74C2BBDFAD2BA00-R189-01","REQ-CE03E74C2BBDFAD2BA00-R192-01","REQ-CE03E74C2BBDFAD2BA00-R194-01","REQ-CE03E74C2BBDFAD2BA00-R196-01","REQ-CE03E74C2BBDFAD2BA00-R196-02","REQ-CE03E74C2BBDFAD2BA00-R197-01","REQ-CE03E74C2BBDFAD2BA00-R216-01","REQ-CE03E74C2BBDFAD2BA00-R218-01","REQ-CE03E74C2BBDFAD2BA00-R219-01","REQ-CE03E74C2BBDFAD2BA00-R219-AGG-01","REQ-CE03E74C2BBDFAD2BA00-R220-01","REQ-CE03E74C2BBDFAD2BA00-R220-02","REQ-CE03E74C2BBDFAD2BA00-R221-JOIN-01","REQ-CE03E74C2BBDFAD2BA00-R221-01","REQ-CE03E74C2BBDFAD2BA00-R240-01","REQ-CE03E74C2BBDFAD2BA00-R241-01","REQ-CE03E74C2BBDFAD2BA00-R247-01","REQ-CE03E74C2BBDFAD2BA00-R249-01","REQ-CE03E74C2BBDFAD2BA00-R250-01"]
test_ids: ["TEST-CE03E74C2BBDFAD2BA00-9A8163E88B","TEST-CE03E74C2BBDFAD2BA00-R152-01","TEST-CE03E74C2BBDFAD2BA00-R152-02","TEST-CE03E74C2BBDFAD2BA00-R164-01","TEST-CE03E74C2BBDFAD2BA00-R166-01","TEST-CE03E74C2BBDFAD2BA00-R168-01","TEST-CE03E74C2BBDFAD2BA00-R169-01","TEST-CE03E74C2BBDFAD2BA00-R170-01","TEST-CE03E74C2BBDFAD2BA00-R171-01","TEST-CE03E74C2BBDFAD2BA00-R172-01","TEST-CE03E74C2BBDFAD2BA00-R189-01","TEST-CE03E74C2BBDFAD2BA00-R192-01","TEST-CE03E74C2BBDFAD2BA00-R194-01","TEST-CE03E74C2BBDFAD2BA00-R196-01","TEST-CE03E74C2BBDFAD2BA00-R196-02","TEST-CE03E74C2BBDFAD2BA00-R197-01","TEST-CE03E74C2BBDFAD2BA00-R216-01","TEST-CE03E74C2BBDFAD2BA00-R218-01","TEST-CE03E74C2BBDFAD2BA00-R219-01","TEST-CE03E74C2BBDFAD2BA00-R219-AGG-01","TEST-CE03E74C2BBDFAD2BA00-R220-01","TEST-CE03E74C2BBDFAD2BA00-R220-02","TEST-CE03E74C2BBDFAD2BA00-R221-JOIN-01","TEST-CE03E74C2BBDFAD2BA00-R221-01","TEST-CE03E74C2BBDFAD2BA00-R240-01","TEST-CE03E74C2BBDFAD2BA00-R241-01","TEST-CE03E74C2BBDFAD2BA00-R247-01","TEST-CE03E74C2BBDFAD2BA00-R249-01","TEST-CE03E74C2BBDFAD2BA00-R250-01"]
referenced_requirement_ids: []
prior_document_sha256: "c6603d04dcacc7e6382425bd41575ada13258f37747d24162a06393eac24ede3"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e3c4585181a7dc201efa575602d6526cb58fb7d9bf8f1476af60912a2400a4fc"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-CE03E74C2BBDFAD2BA00-074848E0F6","REQ-CE03E74C2BBDFAD2BA00-2649C12C29"],"requirements":["REQ-CE03E74C2BBDFAD2BA00-39988937F7","REQ-CE03E74C2BBDFAD2BA00-BBFC16FDE3"],"dependency":["REQ-CE03E74C2BBDFAD2BA00-074848E0F6","REQ-CE03E74C2BBDFAD2BA00-2649C12C29"],"failure":["REQ-CE03E74C2BBDFAD2BA00-5831A23246","REQ-CE03E74C2BBDFAD2BA00-FA19F47C71"],"verification":["TEST-CE03E74C2BBDFAD2BA00-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R152-01","test":"TEST-CE03E74C2BBDFAD2BA00-R152-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R152-02","test":"TEST-CE03E74C2BBDFAD2BA00-R152-02","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R164-01","test":"TEST-CE03E74C2BBDFAD2BA00-R164-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R166-01","test":"TEST-CE03E74C2BBDFAD2BA00-R166-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R168-01","test":"TEST-CE03E74C2BBDFAD2BA00-R168-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R169-01","test":"TEST-CE03E74C2BBDFAD2BA00-R169-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R170-01","test":"TEST-CE03E74C2BBDFAD2BA00-R170-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R171-01","test":"TEST-CE03E74C2BBDFAD2BA00-R171-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R172-01","test":"TEST-CE03E74C2BBDFAD2BA00-R172-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R189-01","test":"TEST-CE03E74C2BBDFAD2BA00-R189-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R192-01","test":"TEST-CE03E74C2BBDFAD2BA00-R192-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R194-01","test":"TEST-CE03E74C2BBDFAD2BA00-R194-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R196-01","test":"TEST-CE03E74C2BBDFAD2BA00-R196-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R196-02","test":"TEST-CE03E74C2BBDFAD2BA00-R196-02","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R197-01","test":"TEST-CE03E74C2BBDFAD2BA00-R197-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R216-01","test":"TEST-CE03E74C2BBDFAD2BA00-R216-01","status":"Pass"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R219-01","test":"TEST-CE03E74C2BBDFAD2BA00-R219-01","status":"Pass"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R219-AGG-01","test":"TEST-CE03E74C2BBDFAD2BA00-R219-AGG-01","status":"Pass"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R220-01","test":"TEST-CE03E74C2BBDFAD2BA00-R220-01","status":"Pass"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R220-02","test":"TEST-CE03E74C2BBDFAD2BA00-R220-02","status":"Pass"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R221-JOIN-01","test":"TEST-CE03E74C2BBDFAD2BA00-R221-JOIN-01","status":"Pass"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R221-01","test":"TEST-CE03E74C2BBDFAD2BA00-R221-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R240-01","test":"TEST-CE03E74C2BBDFAD2BA00-R240-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R241-01","test":"TEST-CE03E74C2BBDFAD2BA00-R241-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R247-01","test":"TEST-CE03E74C2BBDFAD2BA00-R247-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R249-01","test":"TEST-CE03E74C2BBDFAD2BA00-R249-01","status":"NotRun"},{"requirement":"REQ-CE03E74C2BBDFAD2BA00-R250-01","test":"TEST-CE03E74C2BBDFAD2BA00-R250-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r196_review: {"disposition":"Joint private fixture inclusion proposal","remaining_gate":"Actual selected source and unit evidence NotRun."}
r197_review: {"disposition":"Positive exact narrowly scoped private design candidate, not live authority or build evidence","remaining_gate":"Owner approval of exact QUERY-DIST1-fragment-merge-fixture private positive typed fixture role; Actual participant cut authority, transport/fanout, verified real fragment coverage and synchronized policy/result publication remain separately held; DIST-CUT0 fixture cannot certify them. Actual source/build/runtime NotRun. Owner approval of exact QUERY-FED1-observation-fixture private positive typed fixture role; Actual trusted connector, egress/identity/policy, remote capability/predicate coverage proof, transport/page digest authentication and global/live result release remain held; never claim connector bytes alone prove coverage. Actual source/build/runtime NotRun. Owner approval of exact QUERY-T1-base-fixture private positive typed fixture role; Actual sealed typed HistorySource, independently verified B1/H1 source/cut/catalog/lease and real current-policy release remain held; physical archive verification must not be mistaken for typed historical execution. Actual source/build/runtime NotRun. Owner approval of exact QUERY-SPILL0-volatile-run-fixture private positive typed fixture role; Real protected/persistent spill medium, encrypted physical framing, path authority, actual cleanup/recovery qualification remain held; volatile fixture scratch is independent opt-in and is never substituted under a denied persistent request. Actual source/build/runtime NotRun."}
r216_evidence: {"scope":"explicit local q0-reference selected source","status":"Pass","broader_maturity":"unchanged"}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-query/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-query`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/query.md) governs implementation. The planned crate role is: Parser/binder/planner/executor consume checked snapshot and scope. Emit result batches with cancellation and typed errors.

Public boundary: Ast,BoundQuery,TypedIr,PhysicalPlan,RowStream.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-sdl` or transfer that owner’s authority into `samueldb-query`. The later [SDL foundation](../../docs/implementation/105-sdl-foundation-and-workspace.md) permits a separately activated optional `samueldb-language-api` edge only; the SDL parser itself remains forbidden.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-catalog`, `samueldb-types`, `samueldb-numeric`, `samueldb-model`, `samueldb-transaction`, `samueldb-index-api`, `samueldb-security`, `samueldb-resource`, `samueldb-error`. The later [SDL foundation](../../docs/implementation/105-sdl-foundation-and-workspace.md) permits a separately activated optional `samueldb-language-api` edge only; the SDL parser itself remains forbidden.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed query activation record + pinned workspace policy
   ↓
crates/samueldb-query/Cargo.toml
   ↓
locked resolved package units + query crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-query`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-query` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-QUERY-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-QUERY-02: inject a direct normal dependency on `samueldb-sdl`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-QUERY-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Parser/binder/planner/executor consume checked snapshot and scope. Emit result batches with cancellation and typed errors. All runtime and Cargo execution remain NotRun.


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
| Concurrency | L3: literal candidate | Review context |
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
| REQ-CE03E74C2BBDFAD2BA00-074848E0F6 | 1 | requirement_group |
| REQ-CE03E74C2BBDFAD2BA00-2649C12C29 | 7 | requirement_group |
| REQ-CE03E74C2BBDFAD2BA00-39988937F7 | 11 | requirement_group |
| REQ-CE03E74C2BBDFAD2BA00-BBFC16FDE3 | 17 | requirement_group |
| REQ-CE03E74C2BBDFAD2BA00-8BDBFFB283 | 37 | requirement_group |
| REQ-CE03E74C2BBDFAD2BA00-5831A23246 | 41 | requirement_group |
| REQ-CE03E74C2BBDFAD2BA00-FA19F47C71 | 45 | requirement_group |
| TEST-CE03E74C2BBDFAD2BA00-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `catalog`, `types`, `numeric`, `model`, `transaction`, `index-api`, `security`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-query/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-query`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/query.md) governs implementation. The planned crate role is: Parser/binder/planner/executor consume checked snapshot and scope. Emit result batches with cancellatio […]; existing IDs REQ-CE03E74C2BBDFAD2BA00-074848E0F6, REQ-CE03E74C2BBDFAD2BA00-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-catalog`, `samueldb-types`, `samueldb-numeric`, `samueldb-model`, `samueldb-transaction`, `samueldb-index-api`, `samueldb-security`, `samueldb-resource`, `samueldb-error`. The later [SDL foundation](../../docs/implementation/105-sdl-foundation-and-workspace.md) permits a separately activated optional `samueldb-language-api` edge only; the SDL parser itself remains forbidden.; existing IDs REQ-CE03E74C2BBDFAD2BA00-39988937F7, REQ-CE03E74C2BBDFAD2BA00-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-query/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-query`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/query.md) governs implementation. The planned crate role is: Parser/binder/planner/executor consume checked snapshot and scope. Emit result batches with cancellatio […]; existing IDs REQ-CE03E74C2BBDFAD2BA00-074848E0F6, REQ-CE03E74C2BBDFAD2BA00-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-query` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-CE03E74C2BBDFAD2BA00-5831A23246, REQ-CE03E74C2BBDFAD2BA00-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-QUERY-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-QUERY-02: inject a direct normal dependency on `samueldb-sdl`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-QUERY-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently uncha […]; existing IDs TEST-CE03E74C2BBDFAD2BA00-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-CE03E74C2BBDFAD2BA00-39988937F7, REQ-CE03E74C2BBDFAD2BA00-BBFC16FDE3 and existing verification identifiers TEST-CE03E74C2BBDFAD2BA00-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Planned manifest translates the base direct-package ceiling and separately authorized R023 language-api optional edge into reviewed feature/target/kind-specific package units; neither the YAML base ceiling nor successful compilation authorizes optional execution.

Related controlling paths: [query.md](../../docs/implementation/crates/query.md) · [105-sdl-foundation-and-workspace.md](../../docs/implementation/105-sdl-foundation-and-workspace.md) · [language-api.md](../../docs/implementation/crates/language-api.md) · [sdl.md](../../docs/implementation/crates/sdl.md).


**REQ-CE03E74C2BBDFAD2BA00-R152-01.** MUST keep the optional language-api edge separately qualified and disabled outside its reviewed activation; query MUST NOT depend directly on the SDL parser or other frontends.

**TEST-CE03E74C2BBDFAD2BA00-R152-01 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R152-01).** NotRun: inspect the planned default feature graph and a separately activated language-api graph; assert absence/presence of only the permitted neutral edge respectively, and reject a candidate feature introducing direct SDL.

**REQ-CE03E74C2BBDFAD2BA00-R152-02.** MUST verify each actual package unit against its invoking feature, target predicate and dependency kind instead of treating the allowlist as a requirement to activate every package.

**TEST-CE03E74C2BBDFAD2BA00-R152-02 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R152-02).** NotRun: propose a test-only query dependency on a prohibited frontend while the normal graph remains valid; qualification rejects the unreviewed dev edge rather than approving it because the production graph compiled.

**Applicability:** Design-only Cargo companion; direct base ceiling: catalog, types, numeric, model, transaction, index-api, security, resource and error. The R023 language-api edge is optional and cannot be inferred solely from YAML dependency metadata. Runtime profile negotiation remains outside manifest ownership.

**Open before D4:** Exact feature names, dependency kind, target predicate, locked package units, external versions and MSRV require the activation record and actual Cargo evidence; no manifest implementation or compilation is claimed.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Propose q0-reference, default off, one Query library target only, no external or build dependencies. Exact proposed direct normal edges: catalog, types, numeric, model, transaction, security, resource, error. Purpose respectively: pinned relation/epoch, scalar descriptors, exact numeric comparator, typed row, admitted read/scan/release, current scoped authorization, budget/retention, typed errors. Available base roles are in the G1-V 144-module design; no added normal edges for other base crate targets. Keep query→index-api excluded from this feature, as well as concrete B-tree/hash, languages, Core, storage and platform. No runtime edge into tests. Only selected Query source paths:

- `crates/samueldb-query/src/cancellation.rs`
- `crates/samueldb-query/src/execution/executor.rs`
- `crates/samueldb-query/src/execution/filter.rs`
- `crates/samueldb-query/src/execution/mod.rs`
- `crates/samueldb-query/src/execution/operator.rs`
- `crates/samueldb-query/src/execution/pipeline.rs`
- `crates/samueldb-query/src/execution/policy_barrier.rs`
- `crates/samueldb-query/src/expression.rs`
- `crates/samueldb-query/src/lib.rs`
- `crates/samueldb-query/src/logical_plan.rs`
- `crates/samueldb-query/src/parameter.rs`
- `crates/samueldb-query/src/physical_plan.rs`
- `crates/samueldb-query/src/profile.rs`
- `crates/samueldb-query/src/statement.rs`
- `crates/samueldb-query/src/validation.rs`

Other Query source positions remain outside this feature. Actual build/lock/import/proof execution NotRun.

Controlling design references: [07-query-runtime-and-indexes.md](../../docs/implementation/07-query-runtime-and-indexes.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-CE03E74C2BBDFAD2BA00-R164-01.** The Query manifest design MUST keep q0-reference default off and limit its closure to the specified 15 source positions and exact listed normal edges.

**TEST-CE03E74C2BBDFAD2BA00-R164-01 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R164-01).** NotRun: pass approved eight direct edges; inject reverse dependency via Core, or include an index-api or SQL module in q0-reference, and reject that exact cell.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 166 — Architecture and owner boundary reconciliation

Retain exact 15 selected module positions and eight normal dependencies of Rev164. Only transaction q0-read-extension over existing proposed transaction edge; remaining seven owners use their admitted G1-V role. No alternate build substitute for checked actual host composition.

Controlling design references: [lib.contract.md](src/lib.contract.md) · [transaction.contract.md](../samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../samueldb-transaction/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-CE03E74C2BBDFAD2BA00-R166-01.** Query selector MUST exclude index-api, Core, concrete store and frontend independently from host invocation; keep default off and no unqualified optional closure.

**TEST-CE03E74C2BBDFAD2BA00-R166-01 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R166-01).** NotRun: Same 15 files with hidden direct language or storage dependency fails selection. Omit policy_barrier from candidate list and refuse independently of graph correctness.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed sql0-q0 selector is default off and implies q0-reference. Add exactly these six existing source paths to the existing 15 Q0 Query paths: `crates/samueldb-query/src/language/mod.rs`, `crates/samueldb-query/src/language/sql/mod.rs`, `crates/samueldb-query/src/language/sql/ast.rs`, `crates/samueldb-query/src/language/sql/lexer.rs`, `crates/samueldb-query/src/language/sql/parser.rs`, `crates/samueldb-query/src/language/sql/validation.rs`. No new direct normal/dev/build/macro/external edge; existing Transaction edge selects q0-read-extension under Q0 and still provides the only backend. This cell adds no SQL-J1, SDL, language-api, direct Core or storage provider, physical index or compatibility capability. Host must not select all profiles together.

Controlling design references: [97-sql0-dialect-and-entry.md](../../docs/implementation/97-sql0-dialect-and-entry.md) · [mod.contract.md](src/language/mod.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md).

**REQ-CE03E74C2BBDFAD2BA00-R168-01.** Query manifest MUST select exactly 21 Query module positions for SQL0-Q0 without changing Q0-only or baseline profile module and dependency closures.

**TEST-CE03E74C2BBDFAD2BA00-R168-01 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R168-01).** NotRun: resolve qualified SQL0-Q0 hypothetical locked host with exactly six SQL additions; injecting language-api, extra SQL module alias or adapting disabled Q0 must fail the cell.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Default-off Query sdl0-q0 selects q0-reference plus optional language-api/neutral-sdl0-q0 on one additional normal edge. Retain exact 15 Query module paths; ingress lives in existing lib/statement/validation/parameter/logical_plan/profile under the new selection. No Query→SDL, SQL or language/mod.rs in this branch, no extra Core/storage/build edge, no default behavior change.

Controlling design references: [105-sdl-foundation-and-workspace.md](../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../languages/samueldb-language-api/Cargo.toml.contract.md).

**REQ-CE03E74C2BBDFAD2BA00-R169-01.** Query sdl0-q0 MUST select semantic ingress through the sole optional neutral edge without selecting a parser package or expanding source paths beyond existing Q0.

**TEST-CE03E74C2BBDFAD2BA00-R169-01 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R169-01).** NotRun: normalize native, SQL and SDL unit graphs separately; reject accidental SQL frontend or direct SDL parser dependency under Query.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 170 — SQL-J1 local exact reference join handoff

Default-off Query sqlj1-local selects the otherwise typed q0-reference base, the same existing six parser source positions used by SQL0-Q0, and existing execution/join.rs (22 Query source positions total). Share private parser/AST code behind one internal gate reached by either branch. Do not make sqlj1-local imply public sql0-q0 or sdl0-q0, change recognized input externally by enabling them, or include additional providers or planner modules. Query retains exact eight Q0 normal edges; explicitly forward Transaction local join-read extension on its existing edge. All other predicates, target and dependency kinds identical to the scoped Q0/SQL0 basis. No new package/dependency, source positions beyond the existing join companion, or privilege.

Controlling design references: [101-sqlj1-dialect-and-binding.md](../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [102-sqlj1-join-execution-and-order.md](../../docs/implementation/102-sqlj1-join-execution-and-order.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-CE03E74C2BBDFAD2BA00-R170-01.** The join-specific Query selector MUST select exactly 22 Query module positions and only the existing eight scoped normal edges without implicit SQL0, SDL, optimizer or alternate provider activation.

**TEST-CE03E74C2BBDFAD2BA00-R170-01 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R170-01).** NotRun: enumerate declared modules and graph for sqlj1-local separately; adding parser duplicate, default-off SQL0 entry, or optimizer dependency refuses qualification.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 171 — G1-V-AGG0 exact global aggregate handoff

Default-off agg0-global implies q0-reference and adds ONLY existing execution/aggregation.rs. Its branch permits sequential typed global reducers only; no source path selected for SQL, SDL, index, grouping, spill, optimizer, remote or extra storage. Preserve the same eight Q0 normal edges, existing crate roots and no external/build additions. Native source/runtime profile tests NotRun.

Controlling design references: [aggregation.contract.md](src/execution/aggregation.contract.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-CE03E74C2BBDFAD2BA00-R171-01.** Query agg0-global MUST select exactly sixteen existing Query module paths and the prior scoped direct graph without selecting another frontend or evaluator.

**TEST-CE03E74C2BBDFAD2BA00-R171-01 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R171-01).** NotRun: compare Q0 and aggregate opt-in planned unit records, requiring exactly the aggregation source position as additional; reject hidden parallel evaluator or optimizer.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 172 — GROUP0 exact grouped aggregation handoff

Default-off agg0-grouped requires q0-reference and selects same exact sixteen existing Query paths as global AGG0. Branch in existing aggregation.rs; dedicated local group ordered state stays within that leaf rather than activating a generic sort or planner. Do not enable public agg0-global, SQL, SDL, joins, alternate providers or spill implicitly. Identical eight normal owner edges; no extra test/build/macro, targets or external packages. Roots, source layout and previous feature defaults unchanged.

Controlling design references: [222-p054-exact-sql-grouping.md](../../docs/implementation/222-p054-exact-sql-grouping.md) · [aggregation.contract.md](src/execution/aggregation.contract.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-CE03E74C2BBDFAD2BA00-R172-01.** The grouped Query build design MUST use the exact prior sixteen Query source positions but distinct optional activation, no inferred group support via agg0-global.

**TEST-CE03E74C2BBDFAD2BA00-R172-01 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R172-01).** NotRun: compare both independently selected native host unit inventories; same source positions, only selected optional entry differs, and a sort/run or language selector is rejected.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 189 — Proposed Q0-ORDER1 typed scope and host handoff

Proposed q0-order1 is default off and implies the exact prior q0-reference selection, adding only execution/sort.rs. Preserve the exact eight direct normal edges and inherited transaction extension; no new package, target, build, macro, dev or external edge in this cell. The following existing sixteen source companions are the closed proposed Query manifest selection:

- [cancellation.contract.md](src/cancellation.contract.md)
- [execution/executor.contract.md](src/execution/executor.contract.md)
- [execution/filter.contract.md](src/execution/filter.contract.md)
- [execution/mod.contract.md](src/execution/mod.contract.md)
- [execution/operator.contract.md](src/execution/operator.contract.md)
- [execution/pipeline.contract.md](src/execution/pipeline.contract.md)
- [execution/policy_barrier.contract.md](src/execution/policy_barrier.contract.md)
- [expression.contract.md](src/expression.contract.md)
- [lib.contract.md](src/lib.contract.md)
- [logical_plan.contract.md](src/logical_plan.contract.md)
- [parameter.contract.md](src/parameter.contract.md)
- [physical_plan.contract.md](src/physical_plan.contract.md)
- [profile.contract.md](src/profile.contract.md)
- [statement.contract.md](src/statement.contract.md)
- [validation.contract.md](src/validation.contract.md)
- [execution/sort.contract.md](src/execution/sort.contract.md)

Controlling design references: [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [lib.contract.md](src/lib.contract.md) · [mod.contract.md](src/execution/mod.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-CE03E74C2BBDFAD2BA00-R189-01.** Proposed Query closure MUST select only the sixteen named source positions and eight inherited edges.

**TEST-CE03E74C2BBDFAD2BA00-R189-01 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R189-01).** O-28: include execution/sort.rs as sole addition; injecting aggregation.rs or index-api in this cell fails closure qualification.


## Revision 192 — Owner-approved scoped Q0-ORDER1 design

Owner approved the exact Rev192 proposed design scope on 22 December 2026. The planned sixteen Query roles and eight inherited edges are the selected design boundary. Remain default-off and retain existing workspace layout and prior selectors. Actual source, manifest, lock, selected units and tests remain uncreated by this design. No scope broadening through the approval.

Controlling design references: [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-CE03E74C2BBDFAD2BA00-R192-01.** The approved design manifest boundary MUST remain separate from actual dependency and build execution.

**TEST-CE03E74C2BBDFAD2BA00-R192-01 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R192-01).** O-54: design approval alone cannot select a compiled module graph or authorize adding a dependency.


## Revision 194 — Scoped design closure

Default-off sdl-k1-local cell (neutral-sdl-k1-local for language-api) selects exactly src/cancellation.rs, src/execution/executor.rs, src/execution/filter.rs, src/execution/mod.rs, src/execution/operator.rs, src/execution/pipeline.rs, src/execution/policy_barrier.rs, src/expression.rs, src/lib.rs, src/logical_plan.rs, src/parameter.rs, src/physical_plan.rs, src/profile.rs, src/statement.rs, src/validation.rs. Normal roles: catalog/types/numeric/model/transaction/security/resource/error + optional neutral language-api. Retain exact q0-reference shared graph; K1 only binds native point request and uses trusted adapter. No separate executor/scan/release. No new target, actual manifest, build/test or dependency allowance. See Doc138 exact graph.

Controlling design references: [query.md](../../docs/implementation/crates/query.md) · [138-sdl-k1-exact-key-value-lookup.md](../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [cancellation.contract.md](src/cancellation.contract.md) · [executor.contract.md](src/execution/executor.contract.md) · [filter.contract.md](src/execution/filter.contract.md) · [mod.contract.md](src/execution/mod.contract.md) · [operator.contract.md](src/execution/operator.contract.md) · [pipeline.contract.md](src/execution/pipeline.contract.md) · [policy_barrier.contract.md](src/execution/policy_barrier.contract.md) · [expression.contract.md](src/expression.contract.md) · [lib.contract.md](src/lib.contract.md) · [logical_plan.contract.md](src/logical_plan.contract.md) · [parameter.contract.md](src/parameter.contract.md) · [physical_plan.contract.md](src/physical_plan.contract.md) · [profile.contract.md](src/profile.contract.md) · [statement.contract.md](src/statement.contract.md) · [validation.contract.md](src/validation.contract.md).

**REQ-CE03E74C2BBDFAD2BA00-R194-01.** Manifest design MUST preserve exact selected K1 roles and direct normal edges without selecting unrelated capability.

**TEST-CE03E74C2BBDFAD2BA00-R194-01 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R194-01).** K1-QGRAPH: verify exactly fifteen Query modules and nine direct normal edges; omit neutral language-api or inject Core or direct SDL normal edge and require graph refusal, even if a synthetic lookup returns expected data.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-G1-edge-fixture: Select separate default-off query-g1-edge-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/graph_match.rs, language/graph/mod.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Optional existing neutral language-api edge selects exactly SDL-G1-syntax inert surface library role subset; no direct SDL parser. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

QUERY-REACH1-fixture: Select separate default-off query-reach1-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/recursive.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

QUERY-V1-nearest-fixture: Select separate default-off query-v1-nearest-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/exact_nearest.rs, language/vector/mod.rs, retrieval.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Optional existing neutral language-api edge selects exactly SDL-V1-syntax inert surface library role subset; no direct SDL parser. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

QUERY-SP1-filter-fixture: Select separate default-off query-sp1-filter-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/spatial_filter.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

QUERY-SP1-join-fixture: Select separate default-off query-sp1-join-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/spatial_join.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

QUERY-TS1-buckets-fixture: Select separate default-off query-ts1-buckets-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/time_buckets.rs, language/timeseries/mod.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Optional existing neutral language-api edge selects exactly SDL-TS1-syntax inert surface library role subset; no direct SDL parser. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

QUERY-TENSOR1-fixture: Select separate default-off query-tensor1-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/tensor_slice.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

QUERY-MEDIA1-byte-fixture: Select separate default-off query-media1-byte-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/media_read.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

QUERY-MEDIAQ1-fusion-fixture: Select separate default-off query-mediaq1-fusion-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/media_search.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

QUERY-STREAM1-transition-fixture: Select separate default-off query-stream1-transition-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/subscription_filter.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

QUERY-DOC1-path-fixture: Select separate default-off query-doc1-path-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/document_path.rs, language/document/mod.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Optional existing neutral language-api edge selects exactly SDL-D1-syntax inert surface library role subset; no direct SDL parser. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

QUERY-VIEW1-delta-fixture: Select separate default-off query-view1-delta-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/incremental_view.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

QUERY-OPT1-fixture: Select separate default-off query-opt1-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles optimizer/statistics.rs, optimizer/cost.rs, optimizer/rules.rs, optimizer/plan_selection.rs, optimizer/mod.rs, explain.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

QUERY-REPRO1-semantic-fixture: Select separate default-off query-repro1-semantic-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles reproducibility.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

For DOC1 only select existing Types edge with separate doc1-typed feature (Types 12 selected source roles including array/map/composite, plus exact 46 inherited roles in coordinated DOC1-TYPED scope). Consume original immutable flat arena views; no baseline Value expansion or CV1, duplicate tree representation or new dependency. Model path uses same approved carrier and resource-owner custody; query fixture selects matching Model and Types branch.

Controlling design references: [query.md](../../docs/implementation/crates/query.md) · [122-sdl-g1-reference-execution-and-interop.md](../../docs/implementation/122-sdl-g1-reference-execution-and-interop.md) · [graph_match.contract.md](src/execution/graph_match.contract.md) · [mod.contract.md](src/language/graph/mod.contract.md) · [121-sdl-g1-identity-and-policy.md](../../docs/implementation/121-sdl-g1-identity-and-policy.md) · [218-p034-exact-multi-hop-paths.md](../../docs/implementation/218-p034-exact-multi-hop-paths.md) · [recursive.contract.md](src/execution/recursive.contract.md) · [133-sdl-v1-reference-scoring-and-ranking.md](../../docs/implementation/133-sdl-v1-reference-scoring-and-ranking.md) · [exact_nearest.contract.md](src/execution/exact_nearest.contract.md) · [mod.contract.md](src/language/vector/mod.contract.md) · [retrieval.contract.md](src/retrieval.contract.md) · [132-sdl-v1-exact-vector-profile.md](../../docs/implementation/132-sdl-v1-exact-vector-profile.md) · [146-sdl-sp1-predicates-order-and-absence.md](../../docs/implementation/146-sdl-sp1-predicates-order-and-absence.md) · [spatial_filter.contract.md](src/execution/spatial_filter.contract.md) · [43-geospatial-topology-and-spatial-joins.md](../../docs/implementation/43-geospatial-topology-and-spatial-joins.md) · [spatial_join.contract.md](src/execution/spatial_join.contract.md) · [142-sdl-ts1-buckets-and-exact-aggregates.md](../../docs/implementation/142-sdl-ts1-buckets-and-exact-aggregates.md) · [time_buckets.contract.md](src/execution/time_buckets.contract.md) · [mod.contract.md](src/language/timeseries/mod.contract.md) · [150-sdl-tensor1-coordinate-coverage-and-reduction.md](../../docs/implementation/150-sdl-tensor1-coordinate-coverage-and-reduction.md) · [tensor_slice.contract.md](src/execution/tensor_slice.contract.md) · [156-sdl-media1-authorized-asset-reads.md](../../docs/implementation/156-sdl-media1-authorized-asset-reads.md) · [media_read.contract.md](src/execution/media_read.contract.md) · [165-mediaq1-exact-ranking-and-resources.md](../../docs/implementation/165-mediaq1-exact-ranking-and-resources.md) · [media_search.contract.md](src/execution/media_search.contract.md) · [125-sdl-stream1-change-semantics.md](../../docs/implementation/125-sdl-stream1-change-semantics.md) · [subscription_filter.contract.md](src/execution/subscription_filter.contract.md) · [136-sdl-d1-document-and-hierarchy-profile.md](../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [document_path.contract.md](src/execution/document_path.contract.md) · [mod.contract.md](src/language/document/mod.contract.md) · [document.contract.md](../samueldb-model/src/document/document.contract.md) · [mod.contract.md](../samueldb-model/src/document/mod.contract.md) · [path.contract.md](../samueldb-model/src/document/path.contract.md) · [types.md](../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../samueldb-types/Cargo.toml.contract.md) · [lib.contract.md](../samueldb-types/src/lib.contract.md) · [value.contract.md](../samueldb-types/src/value.contract.md) · [type_descriptor.contract.md](../samueldb-types/src/type_descriptor.contract.md) · [map.contract.md](../samueldb-types/src/map.contract.md) · [array.contract.md](../samueldb-types/src/array.contract.md) · [composite.contract.md](../samueldb-types/src/composite.contract.md) · [137-sdl-d1-path-state-and-bounds.md](../../docs/implementation/137-sdl-d1-path-state-and-bounds.md) · [32-incremental-exact-views.md](../../docs/implementation/32-incremental-exact-views.md) · [incremental_view.contract.md](src/execution/incremental_view.contract.md) · [view.contract.md](../samueldb-model/src/relational/view.contract.md) · [262-p079-explainable-optimizer.md](../../docs/implementation/262-p079-explainable-optimizer.md) · [statistics.contract.md](src/optimizer/statistics.contract.md) · [cost.contract.md](src/optimizer/cost.contract.md) · [rules.contract.md](src/optimizer/rules.contract.md) · [plan_selection.contract.md](src/optimizer/plan_selection.contract.md) · [mod.contract.md](src/optimizer/mod.contract.md) · [explain.contract.md](src/explain.contract.md) · [F66.md](../../docs/implementation/features/F66.md) · [reproducibility.contract.md](src/reproducibility.contract.md).

**REQ-CE03E74C2BBDFAD2BA00-R196-01.** Manifest selection MUST retain exact named QUERY-G1-edge-fixture source and normal edge graph without wider capability. Manifest selection MUST retain exact named QUERY-REACH1-fixture source and normal edge graph without wider capability. Manifest selection MUST retain exact named QUERY-V1-nearest-fixture source and normal edge graph without wider capability. Manifest selection MUST retain exact named QUERY-SP1-filter-fixture source and normal edge graph without wider capability. Manifest selection MUST retain exact named QUERY-SP1-join-fixture source and normal edge graph without wider capability. Manifest selection MUST retain exact named QUERY-TS1-buckets-fixture source and normal edge graph without wider capability. Manifest selection MUST retain exact named QUERY-TENSOR1-fixture source and normal edge graph without wider capability. Manifest selection MUST retain exact named QUERY-MEDIA1-byte-fixture source and normal edge graph without wider capability. Manifest selection MUST retain exact named QUERY-MEDIAQ1-fusion-fixture source and normal edge graph without wider capability. Manifest selection MUST retain exact named QUERY-STREAM1-transition-fixture source and normal edge graph without wider capability. Manifest selection MUST retain exact named QUERY-DOC1-path-fixture source and normal edge graph without wider capability. Manifest selection MUST retain exact named QUERY-VIEW1-delta-fixture source and normal edge graph without wider capability. Manifest selection MUST retain exact named QUERY-OPT1-fixture source and normal edge graph without wider capability. Manifest selection MUST retain exact named QUERY-REPRO1-semantic-fixture source and normal edge graph without wider capability.

**TEST-CE03E74C2BBDFAD2BA00-R196-01 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R196-01).** Resolve only the proposed QUERY-G1-edge-fixture library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun. Resolve only the proposed QUERY-REACH1-fixture library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun. Resolve only the proposed QUERY-V1-nearest-fixture library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun. Resolve only the proposed QUERY-SP1-filter-fixture library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun. Resolve only the proposed QUERY-SP1-join-fixture library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun. Resolve only the proposed QUERY-TS1-buckets-fixture library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun. Resolve only the proposed QUERY-TENSOR1-fixture library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun. Resolve only the proposed QUERY-MEDIA1-byte-fixture library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun. Resolve only the proposed QUERY-MEDIAQ1-fusion-fixture library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun. Resolve only the proposed QUERY-STREAM1-transition-fixture library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun. Resolve only the proposed QUERY-DOC1-path-fixture library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun. Resolve only the proposed QUERY-VIEW1-delta-fixture library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun. Resolve only the proposed QUERY-OPT1-fixture library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun. Resolve only the proposed QUERY-REPRO1-semantic-fixture library cell; injected storage/provider or unlisted source role fails selection independently from the fixture value. NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-G1-edge-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified. Explicit approval of exact QUERY-REACH1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified. Explicit approval of exact QUERY-V1-nearest-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified. Explicit approval of exact QUERY-SP1-filter-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified. Explicit approval of exact QUERY-SP1-join-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified. Explicit approval of exact QUERY-TS1-buckets-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified. Explicit approval of exact QUERY-TENSOR1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified. Explicit approval of exact QUERY-MEDIA1-byte-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified. Explicit approval of exact QUERY-MEDIAQ1-fusion-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified. Explicit approval of exact QUERY-STREAM1-transition-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified. Explicit approval of exact QUERY-DOC1-path-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified. Explicit approval of exact QUERY-VIEW1-delta-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified. Explicit approval of exact QUERY-OPT1-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified. Explicit approval of exact QUERY-REPRO1-semantic-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Joint pending scope QUERY-MEDIAQ1-fusion-fixture: exact cfg(test)-only tests/integration/media_search.rs child of crates/samueldb-query/src/execution/media_search.rs under query-mediaq1-fusion-fixture, no extra edge, target or ordinary source.

Controlling design references: [query.md](../../docs/implementation/crates/query.md) · [media_search.contract.md](../../tests/integration/media_search.contract.md) · [media_search.contract.md](src/execution/media_search.contract.md).

**REQ-CE03E74C2BBDFAD2BA00-R196-02.** crates/samueldb-query/Cargo.toml.contract.md MUST require exact jointly selected owner and private fixture source closure.

**TEST-CE03E74C2BBDFAD2BA00-R196-02 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R196-02).** NotRun: compare query-mediaq1-fusion-fixture normal/selected test graph and reject duplicate tests/integration/media_search.rs target.

**Design handoff disposition:** Joint private fixture inclusion proposal.

**Remaining gate:** Actual selected source and unit evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

QUERY-DIST1-fragment-merge-fixture: Default-off query-dist1-fragment-merge-fixture selector uses exact existing 146 normal-library paths from owner-approved QUERY-REPRO1-semantic-fixture excluding only reproducibility.rs and selects only additional Query execution/distributed.rs. Query direct normal edges unchanged catalog/types/numeric/model/transaction/security/resource/error; same inherited G1-V normal source closure, no optional neutral/parser, distributed/client/backup implementation edge, storage-memory/provider, executable host, testkit or new external/build/dev dependency. Shared exact Q0 reference source roles available internally but live Query/Transaction/EnginePort route not invoked. Existing Model/Types/Resource owner types unchanged. Exact selected source roles in scope inventory; no actual selected build claim.

QUERY-FED1-observation-fixture: Default-off query-fed1-observation-fixture selector uses exact existing 146 normal-library paths from owner-approved QUERY-REPRO1-semantic-fixture excluding only reproducibility.rs and selects only additional Query federation.rs. Query direct normal edges unchanged catalog/types/numeric/model/transaction/security/resource/error; same inherited G1-V normal source closure, no optional neutral/parser, distributed/client/backup implementation edge, storage-memory/provider, executable host, testkit or new external/build/dev dependency. Shared exact Q0 reference source roles available internally but live Query/Transaction/EnginePort route not invoked. Existing Model/Types/Resource owner types unchanged. Exact selected source roles in scope inventory; no actual selected build claim.

QUERY-T1-base-fixture: Default-off query-t1-base-fixture selector uses exact existing 146 normal-library paths from owner-approved QUERY-REPRO1-semantic-fixture excluding only reproducibility.rs and selects only additional Query execution/historical.rs. Query direct normal edges unchanged catalog/types/numeric/model/transaction/security/resource/error; same inherited G1-V normal source closure, no optional neutral/parser, distributed/client/backup implementation edge, storage-memory/provider, executable host, testkit or new external/build/dev dependency. Shared exact Q0 reference source roles available internally but live Query/Transaction/EnginePort route not invoked. Existing Model/Types/Resource owner types unchanged. Exact selected source roles in scope inventory; no actual selected build claim.

QUERY-SPILL0-volatile-run-fixture: Default-off query-spill0-volatile-run-fixture selector uses exact existing 146 normal-library paths from owner-approved QUERY-REPRO1-semantic-fixture excluding only reproducibility.rs and selects only additional Query execution/spill.rs. Query direct normal edges unchanged catalog/types/numeric/model/transaction/security/resource/error; same inherited G1-V normal source closure, no optional neutral/parser, distributed/client/backup implementation edge, storage-memory/provider, executable host, testkit or new external/build/dev dependency. Shared exact Q0 reference source roles available internally but live Query/Transaction/EnginePort route not invoked. Existing Model/Types/Resource owner types unchanged. Exact selected source roles in scope inventory; no actual selected build claim.

Controlling design references: [query.md](../../docs/implementation/crates/query.md) · [42-elastic-sharding-and-distributed-query.md](../../docs/implementation/42-elastic-sharding-and-distributed-query.md) · [distributed.contract.md](src/execution/distributed.contract.md) · [lib.contract.md](src/lib.contract.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [query.contract.md](../samueldb-distributed/src/query.contract.md) · [358-r053-model-depth-contract.md](../../docs/implementation/358-r053-model-depth-contract.md) · [382-r057-cross-shard-transaction-contract.md](../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [247-p087-federated-predicate-pushdown.md](../../docs/implementation/247-p087-federated-predicate-pushdown.md) · [federation.contract.md](src/federation.contract.md) · [foreign_source.contract.md](../samueldb-client/src/foreign_source.contract.md) · [310-client-stream-and-telemetry-reconciliation.md](../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [117-sdl-t1-authorized-snapshot-binding.md](../../docs/implementation/117-sdl-t1-authorized-snapshot-binding.md) · [historical.contract.md](src/execution/historical.contract.md) · [116-sdl-t1-historical-query-profile.md](../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [95-d1c-h1-exact-target-restore.md](../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [point_in_time.contract.md](../samueldb-backup/src/point_in_time.contract.md) · [07-query-runtime-and-indexes.md](../../docs/implementation/07-query-runtime-and-indexes.md) · [spill.contract.md](src/execution/spill.contract.md) · [reservation.contract.md](../samueldb-resource/src/reservation.contract.md) · [accounting.contract.md](../samueldb-resource/src/accounting.contract.md) · [sort.contract.md](src/execution/sort.contract.md).

**REQ-CE03E74C2BBDFAD2BA00-R197-01.** Manifest design MUST preserve exact QUERY-DIST1-fragment-merge-fixture selected Query role/normal library graph and prohibit live source dependencies. Manifest design MUST preserve exact QUERY-FED1-observation-fixture selected Query role/normal library graph and prohibit live source dependencies. Manifest design MUST preserve exact QUERY-T1-base-fixture selected Query role/normal library graph and prohibit live source dependencies. Manifest design MUST preserve exact QUERY-SPILL0-volatile-run-fixture selected Query role/normal library graph and prohibit live source dependencies.

**TEST-CE03E74C2BBDFAD2BA00-R197-01 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R197-01).** Graph QUERY-DIST1-fragment-merge-fixture: inject unrelated provider/source owner, ordinary host/testkit edge or omit required role; refuse qualification regardless of fixture output. NotRun. Graph QUERY-FED1-observation-fixture: inject unrelated provider/source owner, ordinary host/testkit edge or omit required role; refuse qualification regardless of fixture output. NotRun. Graph QUERY-T1-base-fixture: inject unrelated provider/source owner, ordinary host/testkit edge or omit required role; refuse qualification regardless of fixture output. NotRun. Graph QUERY-SPILL0-volatile-run-fixture: inject unrelated provider/source owner, ordinary host/testkit edge or omit required role; refuse qualification regardless of fixture output. NotRun.

**Design handoff disposition:** Positive exact narrowly scoped private design candidate, not live authority or build evidence.

**Remaining gate:** Owner approval of exact QUERY-DIST1-fragment-merge-fixture private positive typed fixture role; Actual participant cut authority, transport/fanout, verified real fragment coverage and synchronized policy/result publication remain separately held; DIST-CUT0 fixture cannot certify them. Actual source/build/runtime NotRun. Owner approval of exact QUERY-FED1-observation-fixture private positive typed fixture role; Actual trusted connector, egress/identity/policy, remote capability/predicate coverage proof, transport/page digest authentication and global/live result release remain held; never claim connector bytes alone prove coverage. Actual source/build/runtime NotRun. Owner approval of exact QUERY-T1-base-fixture private positive typed fixture role; Actual sealed typed HistorySource, independently verified B1/H1 source/cut/catalog/lease and real current-policy release remain held; physical archive verification must not be mistaken for typed historical execution. Actual source/build/runtime NotRun. Owner approval of exact QUERY-SPILL0-volatile-run-fixture private positive typed fixture role; Real protected/persistent spill medium, encrypted physical framing, path authority, actual cleanup/recovery qualification remain held; volatile fixture scratch is independent opt-in and is never substituted under a denied persistent request. Actual source/build/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R216 — Owner-approved immutable local Q0 static binding

**REQ-CE03E74C2BBDFAD2BA00-R216-01.** The default-off native library selects exactly q0-reference and eight normal internal dependency edges: Catalog, Types, Numeric, Model, Transaction (q0-read-extension), Security, Resource and Error. No external/build/dev dependency or direct Core/Platform/Storage/SQL/SDL edge.

**TEST-CE03E74C2BBDFAD2BA00-R216-01 (Pass; verifies REQ-CE03E74C2BBDFAD2BA00-R216-01).** Actual locked offline Cargo test -p samueldb-query --no-default-features --features q0-reference compiled the exact reviewed dependency graph and executed eleven Query unit cases. No hosted CI, release or optional graph qualification.

The exact static evaluator design was owner approved; document-level historical statuses and unsupported optional profiles remain unchanged. No release, hosted CI or global runtime qualification follows merely from selected local build.


## Revision 218 — Explicit SQL0 selection

**REQ-CE03E74C2BBDFAD2BA00-R218-01.** The existing SQL0-Q0 selector defaults off and implies q0-reference. No additional dependency, package, target or lock entry; existing Q0-only activation remains independent.

**TEST-CE03E74C2BBDFAD2BA00-R218-01 (scoped evidence; verifies REQ-CE03E74C2BBDFAD2BA00-R218-01).** Local locked offline metadata verified the same 19 workspace members, 16 defaults, 86 normal and two dev edges; four mutated graph controls refused. Exact compiler source inventory and tests are recorded separately.


## Revision 219 — owner-approved untrusted neutral SDL0 ingress

**REQ-CE03E74C2BBDFAD2BA00-R219-01.** The default-off sdl0-q0 selector MUST add exactly one optional neutral-sdl0-q0 Language API normal edge to the existing q0-reference graph. Query SDL-only retains exactly the existing fifteen Q0 source roles; no SQL language namespace, direct SDL dependency, extra provider or default activation. Mixed language ingress refuses.

**TEST-CE03E74C2BBDFAD2BA00-R219-01 (Pass; verifies REQ-CE03E74C2BBDFAD2BA00-R219-01, selected local scope only).** Local selected SDL and independent SQL-only Query tests and all-target Clippy passed. Exact graph activation and final host evidence are assessed separately in the workspace and host contracts.

No broader design maturity, hosted CI, durable/remote execution or source publication follows from this scoped evidence.


## Revision 219 — typed AGG0 approved owner interface

**REQ-CE03E74C2BBDFAD2BA00-R219-AGG-01.** The explicit default-off agg0-global selector forwards q0-reference only. It adds exactly execution/aggregation.rs to the selected Query module paths, no normal/development/build dependency or additional selector, and cannot activate SQL0, SDL0, grouping or parallel evaluation. Existing q0-reference and sql0-q0 selectors remain unchanged.

**TEST-CE03E74C2BBDFAD2BA00-R219-AGG-01 (Pass; verifies REQ-CE03E74C2BBDFAD2BA00-R219-AGG-01; local scope).** Capture selected cargo metadata, compare normal/build/development edges and source path sets across off/Q0/SQL0/AGG0, and execute the real aggregate host.

Pass: independent selected cargo metadata shows exactly eight normal Query edges (Catalog, Error, Model, Numeric, Resource, Security, Transaction, Types), no dev/build edges and feature set [agg0-global, q0-reference]. Actual rustc unit dep-info: ordinary Q0 15 paths, AGG0 16, only execution/aggregation.rs added. Ordinary SQL0 retains the 8 edges; no-feature Query check passed. Aggregate host/full CI remains independently qualified.

This is the narrow approved typed local global aggregate cell. Broader GROUP0, parallel, spill, SQL/SDL aggregate, durable and hosted evidence remain separate.


## Revision 220 — exact GROUP0 narrow typed owner handoff

**REQ-CE03E74C2BBDFAD2BA00-R220-01.** The explicit default-off agg0-grouped feature forwards q0-reference only. It selects the existing execution/aggregation.rs role with no agg0-global, SQL0, SDL0, optimizer, parallel or spill path/edge. The existing ordinary, global, SQL0 and SDL0 feature sets remain independently available.

**TEST-CE03E74C2BBDFAD2BA00-R220-01 (Pass; verifies REQ-CE03E74C2BBDFAD2BA00-R220-01; scoped).** Actual rustc Query dep-info: ordinary Q0 15 paths; GROUP0 16, exactly aggregation.rs; AGG0 remains 16. Independent selected cargo metadata shows exactly eight unchanged normal Query edges, no dev/build, only agg0-grouped and q0-reference. SDL0 still has its separate ninth language-api edge. No-feature Query check passed. Host graph and broader runtime evidence remain separate.

Broader grouped SQL/SDL, window, sorting, spill, remote/durable, parallel and hosted CI/release remain separately gated.


## Revision 220 — selected Q0-ORDER1 fixed measured permutation implementation

**REQ-CE03E74C2BBDFAD2BA00-R220-02.** The default-off q0-order1 selector MUST select q0-reference plus exactly the existing execution/sort.rs source role and no new dependency edge. Ordinary typed, SQL0, SDL0 and AGG0 selectors remain independent; mixed optional selectors refuse ordered ingress. No optimizer, spill, external comparator or public order-by text.

**TEST-CE03E74C2BBDFAD2BA00-R220-02 (Pass; verifies REQ-CE03E74C2BBDFAD2BA00-R220-02, selected Query scope only).** Selected q0-order1 Query compile and all-target Clippy passed. Exact full native graph and host are separately verified.

No wider ordering capability, durable/remote provider, hosted CI or repository publication follows from this evidence. Prior broad historical maturity/runtime status unchanged.


## Revision 221 — exact local SQL-J1 owner integration

**REQ-CE03E74C2BBDFAD2BA00-R221-JOIN-01.** The separate default-off sqlj1-local forwards q0-reference plus existing Transaction join-read-extension on that same edge. Compile the same six SQL syntax/binding positions behind the shared profile gate and the one existing execution/join.rs role. Do not imply sql0-q0 or sdl0-q0, or aggregate/order/optimizer provider paths, default activation, package or new graph edge.

**TEST-CE03E74C2BBDFAD2BA00-R221-JOIN-01 (Pass; verifies REQ-CE03E74C2BBDFAD2BA00-R221-JOIN-01; local scope).** Selected cargo metadata exact two Query feature names q0-reference/sqlj1-local, eight existing Q0 normal edges and no build/development edge; actual rustc dep-info 15 base→22 selected Query source files, precisely the six SQL roles and join.rs. Local Q0, SQL0, SDL0, AGG0, GROUP0 and ORDER1 regression tests passed separately; no-feature Query check passed. Native host/CI evidence remains separate.

Broader SQL-J1 ORDER/LIMIT, cross model, remote/durable, optimizer, partial outputs and hosted publication/CI remain separately gated.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-CE03E74C2BBDFAD2BA00-R221-01.** Separate default-off sdl-k1-local selects existing q0-reference common roles, prior local optional language-api edge with neutral-sdl-k1-local, and existing Transaction normal edge's k1-read-extension. Exact fifteen Query roles; no Query-to-SDL, Core, provider or new package/dependency. SQL/SDL0/aggregate/order remain independently selected.

**TEST-CE03E74C2BBDFAD2BA00-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


## Rev236 — selected default-off Query fixture profiles

**REQ-CE03E74C2BBDFAD2BA00-R236-01.** Select OPT1, REPRO1, DIST1, FED1, T1 BASE, SPILL0, REACH1, TENSOR1, MEDIA1 byte and STREAM1 transition as separate default-off named fixture cells. Keep exact earlier shared Q0 positions and original direct dependencies only; exact existing selected Model graph for REACH1/TENSOR1/MEDIA1. No neutral language, new dependency or live provider edge. Combined fixture/other executable feature admission refuses.

**TEST-CE03E74C2BBDFAD2BA00-R236-01 (NotRun in design; verifies REQ-CE03E74C2BBDFAD2BA00-R236-01).** Compare effective individual graph and native exact fixture tests, strict lint and union refusal; actual execution evidence separate.


## Revision 237 — Remaining selected fixture profiles

Eight default-off scopes select exactly the previously registered Query leaves and existing Model/neutral syntax owner edges. No new direct dependency declaration, normal host/testkit, or provider. The media_search test child remains cfg(test)-only. Existing Q0 route refuses fixture selection.

**REQ-CE03E74C2BBDFAD2BA00-R237-01.** Select one exact fixture scope, refuse scope union and preserve original dependency graph.

**TEST-CE03E74C2BBDFAD2BA00-R237-01 (NotRun in contract).** Independently compile selected and default graphs, run strict lint and selected fixture acceptance; actual logs recorded separately.


## Revision 240 — Narrow historical point design boundary

**REQ-CE03E74C2BBDFAD2BA00-R240-01.** Design-only proposed independent default-off history-commit-point1 selects mode3 only. Direct normal Query edges proposed Core and StorageApi (new review required), Security/Types/Resource/Error existing D1C selected cells; no Numeric direct; no q0-reference, Model/Transaction/Catalog/language-api for immutable-ID point, no Backup/Recovery/WAL/Encoding/Native. Exact target/source and feature/graph review pending, no dev/build/external edge, current manifest untouched.

**TEST-CE03E74C2BBDFAD2BA00-R240-01 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R240-01).** After approval exact graph unit/source proof, refusal against q0-reference/T1 BASE and old profile unions; existing G1V/BASE and D1C build regressions.

Controlling proposal: [Temporal master](../samueldb-temporal/SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.


## Revision 241 — Private historical typed point projection candidate

**REQ-CE03E74C2BBDFAD2BA00-R241-01.** Approved isolated default-off history-point-projection-fixture attaches exact existing historical.rs test-only role to existing Query crate. Normal edges StorageApi/history-point-fixture, Types/Resource/Error d1c-id1, all existing packages, no dev/build/external. Only new Query direct StorageApi edge, no Core direct edge as unused. Do not select with G1-V/q0-reference/BASE. No ordinary query/public release or provider authority. Actual local evidence independent.

**TEST-CE03E74C2BBDFAD2BA00-R241-01 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R241-01).** Exact selected native isolated graph, independent typed value oracles, refusal and measured original lineage/candidate settlement. Local actual evidence separately registered; ordinary G1V BASE and default-off regressions. No historical execution/publication/production qualification.

### Rev241 owner decision and restored local candidate

On 23 December 2026 the owner approved isolated historical query candidate and internal edges. Only the necessary optional Query-to-StorageAPI internal edge is introduced; no direct Core dependency or external package. The lock has exactly a single existing StorageAPI name added to Query. No production authorization, public result release, writable recovery, deployment, hosted CI or encryption activated. Earlier proposed-edge statements remain historical and are superseded only for the test-private local projection scope. Restored from the exact Rev240 baseline after interrupted working-disk reset, independently reverified before handoff.


## Revision 247 — Default-off exact historical point comparison fixture

**REQ-CE03E74C2BBDFAD2BA00-R247-01.** `history-point-comparison-fixture` extends `history-point-projection-fixture` and Types `history-comparison-fixture` on existing dependency edge only. No direct Query Core, Backup, Recovery, WAL, Native, language or external dependency and no default/profile union. Private test kernel only; separately composed scratch owner host does not register an ordinary Query target.

**TEST-CE03E74C2BBDFAD2BA00-R247-01 (NotRun in design; verifies REQ-CE03E74C2BBDFAD2BA00-R247-01).** Selected Query prior point tests and strict all-target Clippy, ordinary D1C Types regression; actual linked dual point comparison separately verified. No production runtime or source eligibility.


## Revision 249 — Selected local comparison output fixture

**REQ-CE03E74C2BBDFAD2BA00-R249-01.** `history-point-comparison-output-fixture` extends existing point comparison fixture and forwards existing optional Query-to-Security dependency `historical-point-policy-fixture`. No new direct dependency, lock or default feature; D1C and G1-V mixed selection remains prohibited. Only private selected verification source, no runtime publication.

**TEST-CE03E74C2BBDFAD2BA00-R249-01 (NotRun in design; verifies REQ-CE03E74C2BBDFAD2BA00-R249-01).** Selected workspace private Query unit tests, compile-negative public output import, strict all-target Clippy; actual linked dual retained Native owner host independently checked. Default/ordinary profile unchanged.


## R250 Existing-edge independent selected single live-point output

**REQ-CE03E74C2BBDFAD2BA00-R250-01.** The default-off `history-point-live-output-fixture` selects the existing `history-point-projection-fixture` and forwards only the existing optional Security owner `historical-point-policy-fixture`. No ordinary Query API, new dependency, root lock change, public historical result or production provider activation. Existing comparison output and ordinary Q0 selectors remain separate; the existing historical point versus Q0 refusal applies transitively.

**TEST-CE03E74C2BBDFAD2BA00-R250-01 (NotRun; verifies REQ-CE03E74C2BBDFAD2BA00-R250-01).** Select alone, test exact private native single point and compile-fail public import; default and ordinary Query profiles remain unchanged. Actual selected source and host evidence tracked separately.
