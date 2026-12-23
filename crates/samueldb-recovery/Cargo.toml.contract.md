---
document_id: "SDB-DOC-73CEB23CE7B13A150857"
title: "Build contract: crates/samueldb-recovery/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 240
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-recovery/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-recovery/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-recovery/Cargo.toml"
parent_contract: "docs/implementation/crates/recovery.md"
parent_basis: "owner crate"
dependencies: ["checkpoint","wal","transaction","storage-api","catalog","core","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-73CEB23CE7B13A150857-074848E0F6","REQ-73CEB23CE7B13A150857-2649C12C29","REQ-73CEB23CE7B13A150857-39988937F7","REQ-73CEB23CE7B13A150857-BBFC16FDE3","REQ-73CEB23CE7B13A150857-8BDBFFB283","REQ-73CEB23CE7B13A150857-5831A23246","REQ-73CEB23CE7B13A150857-FA19F47C71","REQ-73CEB23CE7B13A150857-R151-01","REQ-73CEB23CE7B13A150857-R151-02","REQ-73CEB23CE7B13A150857-R160-01","REQ-73CEB23CE7B13A150857-R162-01","REQ-73CEB23CE7B13A150857-R196-01","REQ-73CEB23CE7B13A150857-R197-01","REQ-73CEB23CE7B13A150857-R222-01","REQ-73CEB23CE7B13A150857-R224-01","REQ-73CEB23CE7B13A150857-R240-01"]
test_ids: ["TEST-73CEB23CE7B13A150857-9A8163E88B","TEST-73CEB23CE7B13A150857-R151-01","TEST-73CEB23CE7B13A150857-R151-02","TEST-73CEB23CE7B13A150857-R160-01","TEST-73CEB23CE7B13A150857-R162-01","TEST-73CEB23CE7B13A150857-R196-01","TEST-73CEB23CE7B13A150857-R197-01","TEST-73CEB23CE7B13A150857-R222-01","TEST-73CEB23CE7B13A150857-R224-01","TEST-73CEB23CE7B13A150857-R240-01"]
referenced_requirement_ids: []
prior_document_sha256: "83dc9d1eff618732d2e15435870ae3e3907606d6dfc5f4975dac01dc9e29f818"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1e509960dc6073bbfd8a2c172087516f0260539ae5e6629a09438c0af3559b8d"
paired_requirement_tests: [{"requirement":"REQ-73CEB23CE7B13A150857-R151-01","test":"TEST-73CEB23CE7B13A150857-R151-01","status":"NotRun"},{"requirement":"REQ-73CEB23CE7B13A150857-R151-02","test":"TEST-73CEB23CE7B13A150857-R151-02","status":"NotRun"},{"requirement":"REQ-73CEB23CE7B13A150857-R160-01","test":"TEST-73CEB23CE7B13A150857-R160-01","status":"NotRun"},{"requirement":"REQ-73CEB23CE7B13A150857-R162-01","test":"TEST-73CEB23CE7B13A150857-R162-01","status":"NotRun"},{"requirement":"REQ-73CEB23CE7B13A150857-R196-01","test":"TEST-73CEB23CE7B13A150857-R196-01","status":"NotRun"},{"requirement":"REQ-73CEB23CE7B13A150857-R197-01","test":"TEST-73CEB23CE7B13A150857-R197-01","status":"NotRun"},{"requirement":"REQ-73CEB23CE7B13A150857-R222-01","test":"TEST-73CEB23CE7B13A150857-R222-01","status":"NotRun"},{"requirement":"REQ-73CEB23CE7B13A150857-R224-01","test":"TEST-73CEB23CE7B13A150857-R224-01","status":"NotRun"},{"requirement":"REQ-73CEB23CE7B13A150857-R240-01","test":"TEST-73CEB23CE7B13A150857-R240-01","status":"NotRun"}]
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure evidence reconciliation/scrub fixture scope approval pending; real key, authentication, external freshness, provider/root activation, repair and actual recovered authority remain held."}
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"Owner approval exact provider-independent P011 structural parser/match and private test scope. Real P1R1 cipher, detached authenticated root/current freshness provider, key custody, live open and restore remain held; actual source/runtime NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-recovery/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-recovery`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/recovery.md) governs implementation. The planned crate role is: Validate manifest and required history then apply deterministic recorded decisions via transaction port. Never invent mutation from logical query.

Public boundary: RecoveryPlan,VerifiedPrefix,ReplayOutcome,QuarantineReason.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-query` or transfer that owner’s authority into `samueldb-recovery`.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-checkpoint`, `samueldb-wal`, `samueldb-transaction`, `samueldb-storage-api`, `samueldb-catalog`, `samueldb-core`, `samueldb-error`.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed recovery activation record + pinned workspace policy
   ↓
crates/samueldb-recovery/Cargo.toml
   ↓
locked resolved package units + recovery crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-recovery`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-recovery` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-RECOVERY-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-RECOVERY-02: inject a direct normal dependency on `samueldb-query`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-RECOVERY-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Validate manifest and required history then apply deterministic recorded decisions via transaction port. Never invent mutation from logical query. All runtime and Cargo execution remain NotRun.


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
| Interfaces | L3: literal candidate | Review context |
| Behaviour | L3: literal candidate | Review context |
| Integration | L17: Integration | Review section |
| Concurrency | L35: literal candidate | Review context |
| Scalability | L29: Scalability | Review section |
| Determinism | L33: Determinism | Review section |
| Resource safety | L37: Resource safety | Review section |
| Security | L39: literal candidate | Review context |
| Errors | L41: Errors | Review section |
| Recovery | L3: literal candidate | Review context |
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
| REQ-73CEB23CE7B13A150857-074848E0F6 | 1 | requirement_group |
| REQ-73CEB23CE7B13A150857-2649C12C29 | 7 | requirement_group |
| REQ-73CEB23CE7B13A150857-39988937F7 | 11 | requirement_group |
| REQ-73CEB23CE7B13A150857-BBFC16FDE3 | 17 | requirement_group |
| REQ-73CEB23CE7B13A150857-8BDBFFB283 | 37 | requirement_group |
| REQ-73CEB23CE7B13A150857-5831A23246 | 41 | requirement_group |
| REQ-73CEB23CE7B13A150857-FA19F47C71 | 45 | requirement_group |
| TEST-73CEB23CE7B13A150857-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Design-only package activation declaration. Recovery direct internal ceiling checkpoint/wal/transaction/storage-api/catalog/core/error. Exact target/feature/edge-kind, pin and qualification records remain required; no query, native storage backend, or provider implementation dependency.

Controlling and related design paths: [recovery.md](../../docs/implementation/crates/recovery.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

### Normative behaviour and paired verification

**REQ-73CEB23CE7B13A150857-R151-01.** MUST validate the exact selected direct normal, build and dev edges against the owner ceiling before qualification. A transitive backend availability does not authorize a direct native-storage or query dependency. Optional profile activation is explicit, not enabled by resolving a larger workspace.

**TEST-73CEB23CE7B13A150857-R151-01 (NotRun; verifies REQ-73CEB23CE7B13A150857-R151-01).** Build-cell negative fixture inserts a direct query edge only under a nondefault dev feature of recovery. Minimal cell remains separately scoped; selected affected cell is refused as undeclared before qualification. Repeat with an unreviewed storage-native normal edge; no bypass by renaming package alias.

**REQ-73CEB23CE7B13A150857-R151-02.** MUST require actual crate source, reviewed feature and target predicates, pinned lock and toolchain, and P-SAFE evidence; a structurally valid declaration is not proof of runtime support. Record missing source as blocked and runtime as NotRun.

**TEST-73CEB23CE7B13A150857-R151-02 (NotRun; verifies REQ-73CEB23CE7B13A150857-R151-02).** Supply a planned recovery manifest with only the approved edge set but missing lib.rs, then a separate fixture with changed resolved source checksum. Both affected cells remain unqualified; existing independently approved unchanged cell not promoted or invalidated by metadata alone.

### Applicability and open decisions

Manifest-only; does not own rollback, publication, provider selection, wire formats, security or persistence.

**Open before D4:** External versions, MSRV, selected source/feature activation and actual locked build closure remain undecided until implementation review.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

recovery is a selected runtime library in the proposed native D1C-ID1 cell. Exact direct normal edges: checkpoint, wal, transaction, storage-api, catalog, core, error. Zero selected dev and build edges; every selected edge is explicitly d1c-id1, defaults off and exact native target. Any other ceiling edge remains unselected. Existing G1-V owner selection, if present, does not change. The owner lib module register gates actual imports; no toolchain or Cargo evidence exists. checkpoint supplies authoritative base, WAL exact ordered verified prefix, transaction performs authoritative deterministic decision application, storage-api supplies physical evidence, catalog supplies typed reconstruction, core/error carry exact scope and refusal.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md).

**REQ-73CEB23CE7B13A150857-R160-01.** MUST admit only the exact selected recovery edge set and corresponding role in the D1C-ID1 graph; reject any unreviewed direct edge or feature/target expansion.

**TEST-73CEB23CE7B13A150857-R160-01 (NotRun; verifies REQ-73CEB23CE7B13A150857-R160-01).** Proposed NotRun: add recovery→storage-memory under d1c-id1 and compare the selected graph to the recorded set; reject the unexpected edge even if an owner ceiling or another profile admits it.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Select d1c-id1 + archive-id1 only for the separate archive candidate, defaults disabled, preserving exact mode3 normal direct edges checkpoint, wal, transaction, storage-api, catalog, core, error. Zero selected dev/build, per-edge features follow root matrix. Use existing validated private replay/analysis/state paths for read-only exact selected extent and authority evidence; no promotion, scrub or protected-authority module; no backup direct dependency. Existing ordinary D1C-ID1 graph and module register stay unchanged; actual targets/import proof NotRun.

Controlling design references: [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](src/lib.contract.md) · [Cargo.toml.contract.md](../../examples/backup_restore/Cargo.toml.contract.md) · [backup.md](../../docs/implementation/crates/backup.md).

**REQ-73CEB23CE7B13A150857-R162-01.** MUST constrain recovery archive imports/edges to its selected narrow feature and preserve ordinary mode3 selection.

**TEST-73CEB23CE7B13A150857-R162-01 (NotRun; verifies REQ-73CEB23CE7B13A150857-R162-01).** Proposed NotRun: Provide structurally valid extent plus incompatible expected target; no target publication or writer readiness. Add an unselected archive-format or migration dependency and reject altered graph.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

### Proposed isolated rec-evidence-v1
Select only existing lib.rs, protected_authority.rs, scrub.rs rooted at lib.rs; explicit default-off rec-evidence-v1; direct normal edges Error, within existing allowlist, no other package/dev/build/native/proc-macro or target. Resource→Error if selected; Error→none. Existing qualified baseline scopes untouched. No unreviewed opaque authority transfer; independent owner context and safe fallible measured allocation/checks controlling. Native proposed x86_64-unknown-linux-gnu/Rust1.97.1/edition2021/resolver2 baseline, overflow checks, no actual source/build or manifest. Caller owns retained measured immutable inputs and moved preheld fixed output; no Resource or provider edge in existing ceiling. Bounded finite work local constraint only, no new grant authority.

Controlling design references: [recovery.md](../../docs/implementation/crates/recovery.md) · [lib.contract.md](src/lib.contract.md) · [protected_authority.contract.md](src/protected_authority.contract.md) · [scrub.contract.md](src/scrub.contract.md).

**REQ-73CEB23CE7B13A150857-R196-01.** rec-evidence-v1 MUST select exact named roles and explicitly reviewed normal graph only; broader operational profiles remain separately held.

**TEST-73CEB23CE7B13A150857-R196-01 (NotRun; verifies REQ-73CEB23CE7B13A150857-R196-01).** rec-evidence-v1 graph control: add an unselected owner/runtime edge to actual target; reject selected tuple even if synthetic result matches. Actual graph and tests NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure evidence reconciliation/scrub fixture scope approval pending; real key, authentication, external freshness, provider/root activation, repair and actual recovered authority remain held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Candidate design closure

manifest scope REC-BOOT-STRUCT1. REC-BOOT-STRUCT1: proposed default-off rec-boot-struct1 recovery selector, exactly existing lib.rs and protected_authority.rs plus inherited Error seven roles (lib,error,error_category,error_code,error_context,diagnostic,result), one normal Recovery→Error only; Error→none. No dev/build/native/external/proc-macro/host provider, Resource edge, actual manifest or other recovery selector. Native x86_64-unknown-linux-gnu Rust1.97.1/edition2021/resolver2 proposed same reference basis; existing REC-EVIDENCE-V1 unchanged.

Private structural P011 v1.0 parser accepts independently admitted complete immutable envelope span and caller-preheld checked inspection-work allowance, no authority supplied by bytes. Caller scope/profile/completeness/current stop already admitted; local inspect only authorized span, charge actual read/check before each referenced byte; unobserved/resource stop returns actual scoped refusal, never malformed verdict for uninspected content. Require ≥16 bytes completed span before header inspection, exact ASCII SDBBOOT1, decode major/minor little-endian and metadata u32; prove 16+extent equals actual span using checked conversion/add. If registered envelope extent valid but unsupported version, Unsupported without interpreting fields. For exact 1.0 require metadata length125 and file length141. Walk six fields strictly ordered IDs1..6, each header 8 bytes id LE16, flags LE16 exactly1, value length LE32; checked remaining extent before each bounded read, fixed widths [4,16,8,1,32,16]. ID1 exact P1R1; ID2 nonzero StoreID; ID3 generation u64 LE; ID4 one byte equal generation mod2 (0/1); ID5 exact opaque 32-byte claimed digest, not recomputed as proof; ID6 nonzero 16-byte proof-context ID. End precisely141, no trailing. Return structural borrowed BootMetadataView including original exact slice and six typed field views (generation/slot inline); no allocation/normalized reserialization or actual digest/crypto. Verified complete malformed domain returns InvalidValue; unsupported version Unsupported; exhausted inspection/cancel actual reached disposition. Generation value not current authority; zero not automatically invalid because original registry does not specify nonzero generation; parity required. No root/slot lookup, API accepts no path or key, no future minor registry or fallback. Independent scope check BootMatches(view, expected StoreID,generation,slot,digest,proof context) compares field claims with separately admitted expected exact fixture values, returns typed structural match/mismatch only, never evidence of signature/freshness/open or semantic authority. Current expected record deliberately comes from fixture author, not parsed data. No new Error codes/format assignment. Immutable original backing caller-owned, borrow lifetime only; no protected plaintext or provider effects.

Controlling design references: [recovery.md](../../docs/implementation/crates/recovery.md) · [204-p011-protected-bootstrap-byte-registry.md](../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [protected_authority.contract.md](src/protected_authority.contract.md) · [Cargo.toml.contract.md](Cargo.toml.contract.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

**REQ-73CEB23CE7B13A150857-R197-01.** manifest MUST preserve exact positive structural P011 parser/match without authenticated root or live capability.

**TEST-73CEB23CE7B13A150857-R197-01 (NotRun; verifies REQ-73CEB23CE7B13A150857-R197-01).** PB-G01 proposed exact nine-role graph and Error edge only, no provider or other recovery selectors. Rust NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** Owner approval exact provider-independent P011 structural parser/match and private test scope. Real P1R1 cipher, detached authenticated root/current freshness provider, key custody, live open and restore remain held; actual source/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev222 — REC-EVIDENCE-V1 scoped reference implementation

**REQ-73CEB23CE7B13A150857-R222-01.** REC-EVIDENCE-V1 selected graph uses only an optional local Error direct normal dependency, enabling Error/g1-v existing classification. Default is empty, no new provider, external, dev, build or native graph. The fixture cells do not select operational recovery.

**TEST-73CEB23CE7B13A150857-R222-01 (verifies REQ-73CEB23CE7B13A150857-R222-01).** Inspect selected cargo tree and independently compile default-off. Selected strict Clippy and locked offline graph check are recorded in the separate register. Final integrated evidence remains in the separate register; this does not activate broader profiles.


## Rev224 — D1C-ID1 checked recovery candidate

**REQ-73CEB23CE7B13A150857-R224-01.** Select exact default-off d1c-id1 with normal dependencies checkpoint/wal/transaction/storage-api/catalog/core/error forwarding d1c-id1, no added dev/build edges. rec-evidence-v1 remains distinct and unchanged.

**TEST-73CEB23CE7B13A150857-R224-01 (verifies REQ-73CEB23CE7B13A150857-R224-01).** Locked offline selected compile/tests, actual compiler source graph and strict Clippy; no recovered service activated. Actual integrated evidence is recorded in the separate register.


## Revision 237 — Actual isolated P011 structural fixture evidence

Actual default-off rec-boot-struct1 selector includes only Error/g1-v as normal direct edge, no Resource, native, provider, storage, crypto or build/dev edge. Existing rec-evidence-v1 and d1c-id1 selected scopes remain separate; both mixed selectors reject. Exact selected local graph and tests/Clippy recorded separately. No actual authenticated metadata, authority or live provider qualification.


## Revision 240 — separate synthetic typed archive genesis fixture candidate

REQ-73CEB23CE7B13A150857-R240-01: Select archive-typed-fixture default-off; only existing D1C-ID1, WAL archive-id1 and Checkpoint archive-typed-fixture selections; no new package/direct edge, no Backup reverse dependency.

TEST-73CEB23CE7B13A150857-R240-01 (NotRun documentary obligation): Actual independently linked three-sealed-member typed Create, reserve/Abort, two multi-row commits and later pending reservation, verify seven exact independently expected cuts, scoped original outcomes, retained row values/deletion and no future exposure. Require exact member/target/provenance mismatch, stale old-version despite canonical original request, changed later payload with recomputed framing, foreign grant, cancellation and full checked release. Existing d1c-id1 regression and compile-failure proof isolation; no source/provider enrollment or destination materialization/production qualification. Actual local fixture evidence separate; proposed fixture selector does not activate broader H1 or Query graph.
