---
document_id: "SDB-DOC-D6BFB3809996E98BF7E4"
title: "Build contract: crates/samueldb-archive-format/Cargo.toml"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-archive-format/Cargo.toml"
contract_level: 4
design_path: "crates/samueldb-archive-format/Cargo.toml.contract.md"
implementation_path: "crates/samueldb-archive-format/Cargo.toml"
parent_contract: "docs/implementation/crates/archive-format.md"
parent_basis: "owner crate"
dependencies: ["encoding","types","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-D6BFB3809996E98BF7E4-074848E0F6","REQ-D6BFB3809996E98BF7E4-2649C12C29","REQ-D6BFB3809996E98BF7E4-39988937F7","REQ-D6BFB3809996E98BF7E4-BBFC16FDE3","REQ-D6BFB3809996E98BF7E4-8BDBFFB283","REQ-D6BFB3809996E98BF7E4-5831A23246","REQ-D6BFB3809996E98BF7E4-FA19F47C71","REQ-D6BFB3809996E98BF7E4-R153-01","REQ-D6BFB3809996E98BF7E4-R153-02","REQ-D6BFB3809996E98BF7E4-R173-01","REQ-D6BFB3809996E98BF7E4-R196-01","REQ-D6BFB3809996E98BF7E4-R196-02"]
test_ids: ["TEST-D6BFB3809996E98BF7E4-9A8163E88B","TEST-D6BFB3809996E98BF7E4-R153-01","TEST-D6BFB3809996E98BF7E4-R153-02","TEST-D6BFB3809996E98BF7E4-R173-01","TEST-D6BFB3809996E98BF7E4-R196-01","TEST-D6BFB3809996E98BF7E4-R196-02"]
referenced_requirement_ids: []
prior_document_sha256: "fb025a321b46067ea3c2272ead2d24dd87df8c9ac4c1a530f54ea0a65c0b6dbc"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0d35dd0301a1079eab1b657f52d1d034a2a8650916b55920df588a4c2a3b1566"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"interface":["REQ-D6BFB3809996E98BF7E4-074848E0F6","REQ-D6BFB3809996E98BF7E4-2649C12C29"],"requirements":["REQ-D6BFB3809996E98BF7E4-39988937F7","REQ-D6BFB3809996E98BF7E4-BBFC16FDE3"],"dependency":["REQ-D6BFB3809996E98BF7E4-074848E0F6","REQ-D6BFB3809996E98BF7E4-2649C12C29"],"failure":["REQ-D6BFB3809996E98BF7E4-5831A23246","REQ-D6BFB3809996E98BF7E4-FA19F47C71"],"verification":["TEST-D6BFB3809996E98BF7E4-9A8163E88B"]}}
paired_requirement_tests: [{"requirement":"REQ-D6BFB3809996E98BF7E4-R153-01","test":"TEST-D6BFB3809996E98BF7E4-R153-01","status":"NotRun"},{"requirement":"REQ-D6BFB3809996E98BF7E4-R153-02","test":"TEST-D6BFB3809996E98BF7E4-R153-02","status":"NotRun"},{"requirement":"REQ-D6BFB3809996E98BF7E4-R173-01","test":"TEST-D6BFB3809996E98BF7E4-R173-01","status":"NotRun"},{"requirement":"REQ-D6BFB3809996E98BF7E4-R196-01","test":"TEST-D6BFB3809996E98BF7E4-R196-01","status":"NotRun"},{"requirement":"REQ-D6BFB3809996E98BF7E4-R196-02","test":"TEST-D6BFB3809996E98BF7E4-R196-02","status":"NotRun"}]
r196_review: {"disposition":"New joint verification scope, no activation","remaining_gate":"Actual source/build and fixture evidence NotRun."}
---

# Ownership

This file owns the planned package declaration at `crates/samueldb-archive-format/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-archive-format`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/archive-format.md) governs implementation. The planned crate role is: Verify AP1 member boundaries, structure and scoped logical coverage without promotion or trust decisions.

Public boundary: ManifestView, MemberSpec, MemberVerification, CoverageReport, ArchiveVerdict.

# Does not own

This file does not own runtime admission, provider selection, version/format semantics or approval of external packages. It does not authorize an edge to `samueldb-backup` or transfer that owner’s authority into `samueldb-archive-format`. The independent reference verifier must not use this first-party reader as its sole oracle.

# Invariants

- Candidate direct internal package allowlist from the owner contract: `samueldb-encoding`, `samueldb-types`, `samueldb-resource`, `samueldb-error`. The independent reference verifier must not use this first-party reader as its sole oracle.
- Every activated edge must also have a reviewed kind (normal/dev/build), target predicate and invoking feature. The allowlist is a ceiling, not a command to import all packages. All undeclared direct edges fail activation. Do not flatten dependencies to make an inconvenient import work.
- Activate the exact library root only when its planned sources exist and pass [library-root contract](src/lib.contract.md); do not add empty members or an unqualified feature to the default. External versions, MSRV and feature names remain unresolved until the corresponding activation record.

# Integration

```text
reviewed archive-format activation record + pinned workspace policy
   ↓
crates/samueldb-archive-format/Cargo.toml
   ↓
locked resolved package units + archive-format crate root
```

[Activation policy](../../docs/implementation/327-r048-workspace-activation-and-authority.md) governs runtime/build/dev edge validation. A successful resolve is input to compilation, not runtime qualification.

# Scalability

No semantic limit is imposed on the count of supported feature/target combinations by this file. Review only actual supported tuples; do not require unbounded powerset compilation. Stream/partition graph evidence under a declared budget; budget exhaustion leaves qualification incomplete, never implicitly permitted.

# Determinism

Identical declared source, lock, toolchain, host/target, selected targets and features must yield equivalent resolved unit graph; record source/checksum and why each edge is enabled. Do not use ambient registry order or feature union across unrelated profiles as evidence for `samueldb-archive-format`.

# Resource safety

All selected normal, dev, host/build and generated units are subject to [Safe Rust closure checks](../../docs/ci-cd/BUILD.md). Refuse unreviewed native linkage, unchecked code generation and unqualified dependency downloads. Keep target output and caches isolated by the verified build basis; cancelled builds do not produce acceptance evidence.

# Errors

Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-archive-format` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.

# Serialization

The future manifest uses Cargo TOML with explicit package identity and dependency selectors under reviewed workspace policy; no runtime credential, data, protocol ID or proof is embedded. Record the manifest bytes, lock digest and normalized resolved graph separately; TOML does not define database serialization.

# Testing

**Proposed, NotRun:** MANIFEST-ARCHIVE-FORMAT-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-ARCHIVE-FORMAT-02: inject a direct normal dependency on `samueldb-backup`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-ARCHIVE-FORMAT-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without invalidating an independently unchanged cell. After sources exist, compile the selected target and verify the owner-specific acceptance of Verify AP1 member boundaries, structure and scoped logical coverage without promotion or trust decisions. All runtime and Cargo execution remain NotRun.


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
| REQ-D6BFB3809996E98BF7E4-074848E0F6 | 1 | requirement_group |
| REQ-D6BFB3809996E98BF7E4-2649C12C29 | 7 | requirement_group |
| REQ-D6BFB3809996E98BF7E4-39988937F7 | 11 | requirement_group |
| REQ-D6BFB3809996E98BF7E4-BBFC16FDE3 | 17 | requirement_group |
| REQ-D6BFB3809996E98BF7E4-8BDBFFB283 | 37 | requirement_group |
| REQ-D6BFB3809996E98BF7E4-5831A23246 | 41 | requirement_group |
| REQ-D6BFB3809996E98BF7E4-FA19F47C71 | 45 | requirement_group |
| TEST-D6BFB3809996E98BF7E4-9A8163E88B | 49 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/archive-format.md](../../docs/implementation/crates/archive-format.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `encoding`, `types`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-archive-format/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-archive-format`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/archive-format.md) governs implementation. The planned crate role is: Verify AP1 member boundaries, structure and scoped logical coverage without  […]; existing IDs REQ-D6BFB3809996E98BF7E4-074848E0F6, REQ-D6BFB3809996E98BF7E4-2649C12C29 | Review applicability and completeness |
| Required behaviour | L12–17, Invariants; L14: - Candidate direct internal package allowlist from the owner contract: `samueldb-encoding`, `samueldb-types`, `samueldb-resource`, `samueldb-error`. The independent reference verifier must not use this first-party reader as its sole oracle.; existing IDs REQ-D6BFB3809996E98BF7E4-39988937F7, REQ-D6BFB3809996E98BF7E4-BBFC16FDE3 | Review applicability and completeness |
| Ownership/dependency | L2–7, Ownership; L4: This file owns the planned package declaration at `crates/samueldb-archive-format/Cargo.toml`: package identity, target root, explicit feature/target selectors and the direct dependency declaration for `samueldb-archive-format`. It is a design-only companion, not an active Cargo manifest. The existing [crate authority](../../docs/implementation/crates/archive-format.md) governs implementation. The planned crate role is: Verify AP1 member boundaries, structure and scoped logical coverage without  […]; existing IDs REQ-D6BFB3809996E98BF7E4-074848E0F6, REQ-D6BFB3809996E98BF7E4-2649C12C29 | Review applicability and completeness |
| Failure/recovery | L42–45, Errors; L44: Missing source/approved feature/target, undeclared edge, lock drift, cycle, unproved dependency closure or P-SAFE failure blocks the build cell. An absent optional `samueldb-archive-format` capability remains unsupported; never fake a successful result by enabling another implementation. Record NotRun, Blocked, Failed or Pass distinctly.; existing IDs REQ-D6BFB3809996E98BF7E4-5831A23246, REQ-D6BFB3809996E98BF7E4-FA19F47C71 | Review applicability and completeness |
| Acceptance evidence | L50–54, Testing; L52: **Proposed, NotRun:** MANIFEST-ARCHIVE-FORMAT-01: resolve the approved minimal target and assert its selected direct edges are a subset of the named allowlist and every edge has an activation record. MANIFEST-ARCHIVE-FORMAT-02: inject a direct normal dependency on `samueldb-backup`; reject before qualified compilation, even if hidden behind an optional feature. MANIFEST-ARCHIVE-FORMAT-03: enable an unreviewed build/dev edge or change a lock checksum; reject the affected target cell without inval […]; existing IDs TEST-D6BFB3809996E98BF7E4-9A8163E88B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D6BFB3809996E98BF7E4-39988937F7, REQ-D6BFB3809996E98BF7E4-BBFC16FDE3 and existing verification identifiers TEST-D6BFB3809996E98BF7E4-9A8163E88B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Reviewed package activation record and feature/target tuple -> planned exact lock graph for this crate, not an active manifest.

Controlling and related design paths: [archive-format.md](../../docs/implementation/crates/archive-format.md) · [lib.contract.md](src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../docs/ci-cd/BUILD.md).

### Normative behaviour and paired acceptance

**REQ-D6BFB3809996E98BF7E4-R153-01.** The package MUST refuse an unapproved direct edge to samueldb-backup even if reached via optional feature or development unit.

**TEST-D6BFB3809996E98BF7E4-R153-01 (NotRun; verifies REQ-D6BFB3809996E98BF7E4-R153-01).** NotRun: Add backup only to a test target under an optional archive feature; evaluator blocks graph rather than using first-party restore as an oracle.

**REQ-D6BFB3809996E98BF7E4-R153-02.** An archive-format build MUST retain the independent reader comparison outside the first-party package and MUST NOT substitute production parser self-agreement for external parity evidence.

**TEST-D6BFB3809996E98BF7E4-R153-02 (NotRun; verifies REQ-D6BFB3809996E98BF7E4-R153-02).** NotRun: Compile synthetic archive-format unit with an alleged independent decoder that resolves the same implementation package; compatibility evidence must remain unqualified.

### Applicability and remaining decisions

Build/dependency evidence only; neither compilation nor a manifest design confers runtime admission.

**Open before D4:** Actual locked graph, external versions, MSRV and enabled target predicates remain to be independently qualified.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 173 — Portable archive structural verification

Scoped independent structural verifier design only. Library manifest qualification MUST keep independent verifier host activation distinct from the existing archive-format library design. No hidden runtime/Backup/provider/codec path is authorized by library ceiling or host source companions; concrete host target, selector, registry and locked dependency closure need explicit review before build qualification. No byte IDs, trust/provider activation, package registration or build claims.

Controlling design references: [25-independent-archive-reader.md](../../docs/implementation/25-independent-archive-reader.md) · [archive-format.md](../../docs/implementation/crates/archive-format.md).

**REQ-D6BFB3809996E98BF7E4-R173-01.** Library manifest qualification MUST keep independent verifier host activation distinct from the existing archive-format library design. No hidden runtime/Backup/provider/codec path is authorized by library ceiling or host source companions; concrete host target, selector, registry and locked dependency closure need explicit review before build qualification.

**TEST-D6BFB3809996E98BF7E4-R173-01 (NotRun; verifies REQ-D6BFB3809996E98BF7E4-R173-01).** Present two host source companions, no host manifest, and a potentially valid exact archive-format library graph. Structural design can be reviewed, but report host build blocked by target absence, never running or qualifying the library as a substitute verifier.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 196 — Candidate design closure

### Proposed isolated ap1-s1
Select only existing lib.rs, error.rs, ap1/mod.rs, ap1/manifest.rs, ap1/member.rs, ap1/verify/mod.rs, ap1/verify/coverage.rs rooted at lib.rs; explicit default-off ap1-s1; direct normal edges Encoding (only proposed stored-byte digest subcell), Resource and Error, within existing allowlist, no other package/dev/build/native/proc-macro or target. Resource→Error if selected; Error→none. Existing qualified baseline scopes untouched. No unreviewed opaque authority transfer; independent owner context and safe fallible measured allocation/checks controlling. Native proposed x86_64-unknown-linux-gnu/Rust1.97.1/edition2021/resolver2 baseline, overflow checks, no actual source/build or manifest. The Encoding subcell exact root lib.rs, checksum.rs; its normal edges Resource, Error and exact compute-sha256 =0.0.4 defaults off/no extra features; artifact SHA/versions unchanged from Rev178–179, but prior D1C and U1-F authorizations do not transfer. No Types, production CV1 decoder, external app or U1-F dependency. Archive decoder independently implements the exact limited structural registry using checked spans, does not reuse U1-F source. The independent cross-reader fixture contract for this candidate remains required before any public interoperability/deployment; U1-F is not a same-version AP1-S1 implementation. No actual compiler selection.

Controlling design references: [archive-format.md](../../docs/implementation/crates/archive-format.md) · [lib.contract.md](src/lib.contract.md) · [error.contract.md](src/error.contract.md) · [mod.contract.md](src/ap1/mod.contract.md) · [manifest.contract.md](src/ap1/manifest.contract.md) · [member.contract.md](src/ap1/member.contract.md) · [mod.contract.md](src/ap1/verify/mod.contract.md) · [coverage.contract.md](src/ap1/verify/coverage.contract.md).

**REQ-D6BFB3809996E98BF7E4-R196-01.** ap1-s1 MUST select exact named roles and explicitly reviewed normal graph only; broader operational profiles remain separately held.

**TEST-D6BFB3809996E98BF7E4-R196-01 (NotRun; verifies REQ-D6BFB3809996E98BF7E4-R196-01).** ap1-s1 graph control: add an unselected owner/runtime edge to actual target; reject selected tuple even if synthetic result matches. Actual graph and tests NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Joint AP1-S1 with exact stored-byte digest Encoding subcell / ap1-s1 verification-only proposal: private child tests/integration/portability.rs of crates/samueldb-archive-format/src/ap1/verify/mod.rs cfg(test) only, no ordinary exposure or extra edges.

Controlling design references: [archive-format.md](../../docs/implementation/crates/archive-format.md) · [portability.contract.md](../../tests/integration/portability.contract.md) · [mod.contract.md](src/ap1/verify/mod.contract.md).

**REQ-D6BFB3809996E98BF7E4-R196-02.** crates/samueldb-archive-format/Cargo.toml.contract.md MUST isolate jointly approved ap1-s1 owner graph and only this extra private test child.

**TEST-D6BFB3809996E98BF7E4-R196-02 (NotRun; verifies REQ-D6BFB3809996E98BF7E4-R196-02).** NotRun: compare ordinary ap1-s1 source scope to named unit child tests/integration/portability.rs; duplicate separate test target or new dependency invalid.

**Design handoff disposition:** New joint verification scope, no activation.

**Remaining gate:** Actual source/build and fixture evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Exact default-off manifest

**REQ-D6BFB3809996E98BF7E4-R235-MANIFEST-01.** AP1-S1 local default-off manifest selects only exact seven registered source roles and approved private test child, Encoding ap1-s1-stored-digest, Resource/Error g1-v defaults off. No other owner, public wire or executable target. Independent same-version reader remains held.

**TEST-D6BFB3809996E98BF7E4-R235-MANIFEST-01 (NotRun in design; verifies REQ-D6BFB3809996E98BF7E4-R235-MANIFEST-01).** Independently inspect the actual selected source/normal unit graph, locked build and private child, no default capability or extra runtime edge. Actual measured evidence separate.
