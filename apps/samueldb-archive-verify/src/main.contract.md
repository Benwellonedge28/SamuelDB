---
document_id: "SDB-DOC-D2DD178B3C06CAEFD911"
title: "Rust contract: apps/samueldb-archive-verify/src/main.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 19
package_revision: 195
status: "draft"
implementation_status: "not-started"
component: "apps/samueldb-archive-verify/src/main.rs"
contract_level: 4
design_path: "apps/samueldb-archive-verify/src/main.contract.md"
implementation_path: "apps/samueldb-archive-verify/src/main.rs"
parent_contract: "docs/implementation/crates/migration.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-D2DD178B3C06CAEFD911-813FFB0E44","REQ-D2DD178B3C06CAEFD911-6D2BA34116","REQ-D2DD178B3C06CAEFD911-R154-01","REQ-D2DD178B3C06CAEFD911-R154-02","REQ-D2DD178B3C06CAEFD911-R165-01","REQ-D2DD178B3C06CAEFD911-R167-01","REQ-D2DD178B3C06CAEFD911-R173-01","REQ-D2DD178B3C06CAEFD911-R174-01","REQ-D2DD178B3C06CAEFD911-R175-01","REQ-D2DD178B3C06CAEFD911-R176-01","REQ-D2DD178B3C06CAEFD911-R177-01","REQ-D2DD178B3C06CAEFD911-R180-01","REQ-D2DD178B3C06CAEFD911-R181-01","REQ-D2DD178B3C06CAEFD911-R182-01","REQ-D2DD178B3C06CAEFD911-R183-01","REQ-D2DD178B3C06CAEFD911-R184-01","REQ-D2DD178B3C06CAEFD911-R185-01","REQ-D2DD178B3C06CAEFD911-R193-01","REQ-D2DD178B3C06CAEFD911-R194-01","REQ-D2DD178B3C06CAEFD911-R195-01"]
test_ids: ["TEST-D2DD178B3C06CAEFD911-A2E94225D0","TEST-D2DD178B3C06CAEFD911-FEAEA5B23F","TEST-D2DD178B3C06CAEFD911-8FD252933C","TEST-D2DD178B3C06CAEFD911-R154-01","TEST-D2DD178B3C06CAEFD911-R154-02","TEST-D2DD178B3C06CAEFD911-R165-01","TEST-D2DD178B3C06CAEFD911-R167-01","TEST-D2DD178B3C06CAEFD911-R173-01","TEST-D2DD178B3C06CAEFD911-R174-01","TEST-D2DD178B3C06CAEFD911-R175-01","TEST-D2DD178B3C06CAEFD911-R176-01","TEST-D2DD178B3C06CAEFD911-R177-01","TEST-D2DD178B3C06CAEFD911-R180-01","TEST-D2DD178B3C06CAEFD911-R181-01","TEST-D2DD178B3C06CAEFD911-R182-01","TEST-D2DD178B3C06CAEFD911-R183-01","TEST-D2DD178B3C06CAEFD911-R184-01","TEST-D2DD178B3C06CAEFD911-R185-01","TEST-D2DD178B3C06CAEFD911-R193-01","TEST-D2DD178B3C06CAEFD911-R194-01","TEST-D2DD178B3C06CAEFD911-R195-01"]
referenced_requirement_ids: ["F64"]
prior_document_sha256: "fb7e26a0506fe1f6a4719ebdaedaa9cad6b9f82978f8f4ff857853934bce3fcc"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f1918590a6583cbd29e3658328402ad15011501664b53f44da3f1542e69c63a7"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-D2DD178B3C06CAEFD911-813FFB0E44","REQ-D2DD178B3C06CAEFD911-6D2BA34116"],"dependency":["TEST-D2DD178B3C06CAEFD911-8FD252933C"],"verification":["TEST-D2DD178B3C06CAEFD911-8FD252933C"]}}
paired_requirement_tests: [{"requirement":"REQ-D2DD178B3C06CAEFD911-R154-01","test":"TEST-D2DD178B3C06CAEFD911-R154-01","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R154-02","test":"TEST-D2DD178B3C06CAEFD911-R154-02","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R165-01","test":"TEST-D2DD178B3C06CAEFD911-R165-01","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R167-01","test":"TEST-D2DD178B3C06CAEFD911-R167-01","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R173-01","test":"TEST-D2DD178B3C06CAEFD911-R173-01","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R174-01","test":"TEST-D2DD178B3C06CAEFD911-R174-01","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R175-01","test":"TEST-D2DD178B3C06CAEFD911-R175-01","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R176-01","test":"TEST-D2DD178B3C06CAEFD911-R176-01","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R177-01","test":"TEST-D2DD178B3C06CAEFD911-R177-01","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R180-01","test":"TEST-D2DD178B3C06CAEFD911-R180-01","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R181-01","test":"TEST-D2DD178B3C06CAEFD911-R181-01","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R182-01","test":"TEST-D2DD178B3C06CAEFD911-R182-01","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R183-01","test":"TEST-D2DD178B3C06CAEFD911-R183-01","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R184-01","test":"TEST-D2DD178B3C06CAEFD911-R184-01","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R185-01","test":"TEST-D2DD178B3C06CAEFD911-R185-01","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R193-01","test":"TEST-D2DD178B3C06CAEFD911-R193-01","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R194-01","test":"TEST-D2DD178B3C06CAEFD911-R194-01","status":"NotRun"},{"requirement":"REQ-D2DD178B3C06CAEFD911-R195-01","test":"TEST-D2DD178B3C06CAEFD911-R195-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"U1-F terminal shape and source algorithm remain proposed; owner scope approval and closed measured envelope needed, exact build qualification and runtime separate NotRun."}
r194_review: {"disposition":"U1-F narrow design candidate — approval pending; no runtime qualification","remaining_gate":"Exact private U1-F design candidate; full owner scope approval pending (Rev179 approved only digest edge). Actual source/build/host/acceptance qualification separately NotRun."}
approved_design_scopes: ["U1-F: D4 scoped; runtime NotRun"]
---

# Rust contract: apps/samueldb-archive-verify/src/main.rs

**Status:** proposed design; source not included. **Target type:** Runtime composition.  
**Source:** `apps/samueldb-archive-verify/src/main.rs` · **Owner:** [migration authority](../../../docs/implementation/crates/migration.md) · **Origin:** [25-independent-archive-reader](../../../docs/implementation/25-independent-archive-reader.md).  
**Feature obligations:** [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Explicit read-only archive path, trusted scope policy and budgets → typed process verdict and redacted report.

This file operates inside the migration boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate invocation and apply the independent reader contract; do not bootstrap the database engine or contact a live endpoint.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject unauthorized protected artifact, absent trusted key or typed codec; no extraction by default.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Run on second machine with no live server; valid proof, untrusted signer and missing object produce distinct exit outcomes.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Operational command admission and evidence (R080)

Require an explicit local trust policy for an authenticated verdict. A valid signature with unavailable revocation evidence cannot meet a mandatory freshness policy; separately report structural verification and do not make network calls.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**RunOfflineVerification(admitted read-only byte source, separately provided trust policy, output mode) → typed verdict plus local delivery state.** Check profile before reading and dispose owned readers on I/O failure. A valid untrusted archive returns structural evidence only where allowed; required signature without trusted source has no authenticated success. A report write failure cannot change the underlying verification facts.

## Paired interface R090 · D04

[Integration rule D04](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d04) · [Counterpart](../../../apps/samueldb-archive-verify/src/reader.contract.md).

**D04 consumer ← Archive Reader (apps/samueldb-archive-verify/src/reader.rs).** Render structure, signature authentication, freshness and logical coverage separately against invocation policy before deciding exit. Correct digest with no trusted clock/freshness evidence cannot satisfy mandatory freshness; release readers and never convert report success into import authority.

## Implementation acceptance R096-OPS-02

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-C02.** Offline fixture trust bundle names the signer and satisfies the declared freshness requirement; valid AP1 evidence is reported at its supported scope. Removing the external freshness evidence must leave structural facts separately representable but cannot certify trusted freshness under mandatory policy. Count zero network lookups and no target modification on both paths; release the archive handle after report or sink error.

## End-to-end schedule R101-O03-2

[Implementation schedule O03](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o03) · [Step 1](../../../apps/samueldb-archive-verify/src/reader.contract.md#end-to-end-schedule-r101-o03-1) · [Step 3](../../../crates/samueldb-governance/src/quality.contract.md#end-to-end-schedule-r101-o03-3). Documentary acceptance only; not executed.

**O03 · Separate authority dimensions.** Apply offline trust policy to verified facts before reporting independent transport, authenticity and logical coverage. With valid bytes but absent required freshness, no trusted-freshness verdict; no external lookups or imports. Release immutable reader handles even if report cannot flush.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Offline verdict sign-off.** Bind report to exact AP1 fixture, authorized offline trust policy and verifier build. With valid archive bytes but missing required freshness evidence, require structural-only or policy-failed verdict as declared and observe zero network calls and zero destination writes using independent read-only fixture instrumentation. Successful report formatting cannot qualify trust or logical equivalence.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Accept explicitly admitted local archive source and independently provided trust policy, then run the existing independent offline AP1 reader and project its separately scoped structure/authentication/coverage evidence. Required freshness or profile failure cannot become trusted success by rendering. No transport, database-open, write or import path is a dependency of this verification mode.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Complete structural evidence with unavailable mandatory trust freshness cannot yield authenticated verification. Render the qualified structural-only/refusal result and close read-only sources. A failed report flush is local delivery failure, not repaired trust evidence. Retry reporting from independently authorized exact archive and policy inputs without using network, import or destination writes.

## Master clause reconciliation R120 M28-011

[Pinned master clause M28-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1232-L1232) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m28-011). Reviewed-partial; design only, runtime NotRun.

Backup Manager may consume independently verified archive status under read-only approved policy, preserving separate readable, authenticated, covered-cut and recovery-qualified facts. An offline structural report cannot grant backup deletion, destination adoption or capability to restore the latest cut. Unknown freshness or missing range remains visible only as permitted incomplete evidence, never a verified restore badge.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Offline AP1 structural inspection and trusted verification are separate optional gates, neither part of G1-V. Require independent byte/logical checks, external trust evidence and mandatory freshness policy behavior offline. Without proof render only explicitly qualified lesser verdict or refusal, never imply online reachability, archive recoverability, import, or writable adoption.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Keep the existing independent offline AP1 reader, read-only byte-source boundary and externally scoped trust policy; no runtime server/core startup, backup/restore writer or WAL-replay import to repair unsupported archive evidence. App receives governed verdict only. Missing trust/format proof prevents authenticated or logical success and never triggers online fallback or import.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet AP1-INVOCATION-SCOPE, NotRun: feed CLI one approved read-only fixture plus independently supplied intended scope and separately a valid structure with no trusted provenance input. Independent expected report distinguishes structural validity from unverified provenance; capture deterministic phase result, opened read handles and zero destination/network activity. Reviewer checks same protected file hash before/after, scoped redaction and no use as backup restore/drill proof.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L95: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | L18: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L27: Operational command admission and evidence (R080) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-D2DD178B3C06CAEFD911-813FFB0E44 | 12 | requirement_group |
| REQ-D2DD178B3C06CAEFD911-6D2BA34116 | 17 | requirement_group |
| TEST-D2DD178B3C06CAEFD911-A2E94225D0 | 22 | evidence_group |
| TEST-D2DD178B3C06CAEFD911-FEAEA5B23F | 55 | evidence_group |
| TEST-D2DD178B3C06CAEFD911-8FD252933C | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/migration.md](../../../docs/implementation/crates/migration.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: **RunOfflineVerification(admitted read-only byte source, separately provided trust policy, output mode) → typed verdict plus local delivery state.** Check profile before reading and dispose owned readers on I/O failure. A valid untrusted archive returns structural evidence only where allowed; required signature without trusted source has no authenticated success. A report write failure cannot change the underlying verification facts. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate invocation and apply the independent reader contract; do not bootstrap the database engine or contact a live endpoint.; existing IDs REQ-D2DD178B3C06CAEFD911-813FFB0E44, REQ-D2DD178B3C06CAEFD911-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: **Dependency/authority guard:** Keep the existing independent offline AP1 reader, read-only byte-source boundary and externally scoped trust policy; no runtime server/core startup, backup/restore writer or WAL-replay import to repair unsupported archive evidence. App receives governed verdict only. Missing trust/format proof prevents authenticated or logical success and never triggers online fallback or import.; existing IDs TEST-D2DD178B3C06CAEFD911-8FD252933C | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R114; L72: **Failure decisions:** Complete structural evidence with unavailable mandatory trust freshness cannot yield authenticated verification. Render the qualified structural-only/refusal result and close read-only sources. A failed report flush is local delivery failure, not repaired trust evidence. Retry reporting from independently authorized exact archive and policy inputs without using network, import or destination writes. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R132; L96: Worksheet AP1-INVOCATION-SCOPE, NotRun: feed CLI one approved read-only fixture plus independently supplied intended scope and separately a valid structure with no trusted provenance input. Independent expected report distinguishes structural validity from unverified provenance; capture deterministic phase result, opened read handles and zero destination/network activity. Reviewer checks same protected file hash before/after, scoped redaction and no use as backup restore/drill proof.; existing IDs TEST-D2DD178B3C06CAEFD911-8FD252933C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-D2DD178B3C06CAEFD911-813FFB0E44, REQ-D2DD178B3C06CAEFD911-6D2BA34116 and existing verification identifiers TEST-D2DD178B3C06CAEFD911-8FD252933C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized immutable archive byte source and separately provisioned trust policy → typed offline verification verdict plus reporting state.

Controlling and related design paths: [reader.contract.md](reader.contract.md) · [verification.contract.md](../../../crates/samueldb-backup/src/verification.contract.md).

### Normative behaviour and paired acceptance

**REQ-D2DD178B3C06CAEFD911-R154-01.** MUST distinguish structural verification from authenticated or logical success

**TEST-D2DD178B3C06CAEFD911-R154-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R154-01).** NotRun: Supply intact structural archive with absent required trusted key; report only authorized structural facts or refusal, no authenticated success.

**REQ-D2DD178B3C06CAEFD911-R154-02.** MUST keep report delivery failure separate from underlying verifier verdict and avoid live repair

**TEST-D2DD178B3C06CAEFD911-R154-02 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R154-02).** NotRun: After successful qualified verdict, inject local report flush failure; preserve verifier observation and report delivery failure, never start engine or remote fetch.

### Applicability and remaining decisions

Offline read-only independent verification; does not extract, import or activate restore.

**Open before D4:** Actual verifier I/O, trust freshness and reporting observations remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Conditional presentation/test contract only. Existing G1-V, D1C-ID1, archive-id1 and protected/remote gates remain unchanged; no new CLI/server/SDK/test selection. Keep this offline independent AP1 verifier distinct from physical B1-ID1/H1-ID1 owner codec, archive qualification, and protected custody evidence. An unsupported expected physical format is explicit unsupported; no dispatch based on magic sniffing or fallback to AP1. Output structural, provenance and logical assessment only for the authorized AP1 scope, with no engine open, restore/promotion or remote fetch.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [77-d1c-b1-archive-byte-format.md](../../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [reader.contract.md](reader.contract.md).

**REQ-D2DD178B3C06CAEFD911-R165-01.** MUST keep AP1 verifier format scope independent of physical archive and current authority.

**TEST-D2DD178B3C06CAEFD911-R165-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R165-01).** Proposed NotRun: present abstract B1-ID1 descriptor to AP1-only verifier; return Unsupported, no AP1 strict equivalence or restore readiness.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Design-only existing AP1 logical verification boundary. Offline verify-only dispatch MUST NOT create output files, provision stores, invoke migration or change admission into ExportLogical on failure. No compatibility/profile extension, runtime activation or format change.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [archive-format.md](../../../docs/implementation/crates/archive-format.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-D2DD178B3C06CAEFD911-R167-01.** Offline verify-only dispatch MUST NOT create output files, provision stores, invoke migration or change admission into ExportLogical on failure.

**TEST-D2DD178B3C06CAEFD911-R167-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R167-01).** Pass read-only AP1 snapshot then express an unsupported import flag; no workspace output appears and no runtime/store open occurs.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 173 — Portable archive structural verification

Scoped independent structural verifier design only. Independent verifier host MUST expose only the scoped structural verification outcome on any subsequently approved host: Structural only after complete qualified checks; Invalid for proved malformed input, Unsupported for recognized unselected format/version, and indeterminate for unavailable evidence or a bounded read that cannot finish. No trust, profile negotiation, imports, provider opens, writes or successful output on an unfinished check. No byte IDs, trust/provider activation, package registration or build claims.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [archive-format.md](../../../docs/implementation/crates/archive-format.md).

**REQ-D2DD178B3C06CAEFD911-R173-01.** Independent verifier host MUST expose only the scoped structural verification outcome on any subsequently approved host: Structural only after complete qualified checks; Invalid for proved malformed input, Unsupported for recognized unselected format/version, and indeterminate for unavailable evidence or a bounded read that cannot finish. No trust, profile negotiation, imports, provider opens, writes or successful output on an unfinished check.

**TEST-D2DD178B3C06CAEFD911-R173-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R173-01).** Independent case set: complete expected structural fixture, malformed length with proved boundary, recognized unsupported required version and read canceled before sufficient evidence. Report the four distinct phase outcomes, no trust assertion, disk writes or runtime/provider calls.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 174 — Unsigned AP1 structural draft U1

Select U1 only as a separate explicit offline draft request approved by caller; no flags or process exit assignments are frozen. Bind to admitted immutable source and independent scope and expected roles before dispatch. Render Structural, Unsupported, Invalid and Indeterminate separately and record sink failure independently. No source writes, trust input, network, mounts or extraction. Startup requires the separate build gate; a blocked build cannot return a simulated verifier verdict.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [reader.contract.md](reader.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-D2DD178B3C06CAEFD911-R174-01.** The application MUST distinguish U1 verification from delivery and must not manufacture a success code or activation when the build, mode, or output sink is unavailable.

**TEST-D2DD178B3C06CAEFD911-R174-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R174-01).** After a valid U1 verification, fail the local output sink. Evidence remains unauthenticated structural; command delivery fails and the input remains unchanged.


## Revision 175 — Immutable source admission for U1-F

U1-F must receive the fixture mode, synthetic specimen and out-of-band expectations and grant independently. No archive path is opened or treated as immutable. In a future approved harness, an unadmitted source produces only an input/admission refusal before parser or member access. Distinguish terminal verification from cancellation and from a report that cannot flush; report only phase/status under approved policy, and no source payload, names or native paths.

Controlling design references: [reader.contract.md](reader.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [reservation.contract.md](../../../crates/samueldb-resource/src/reservation.contract.md).

**REQ-D2DD178B3C06CAEFD911-R175-01.** The explicit U1-F application route MUST NOT extract, open a live path, or infer scope or roles from the specimen.

**TEST-D2DD178B3C06CAEFD911-R175-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R175-01).** Supply the full golden manifest as a path-based request without the sealed fixture source factory. Observe zero path/member opens and no successful verification.


## Revision 176 — Real-source qualification boundary for U1-H

Keep host U1-H unavailable unless exact source capability and target qualification exist. Do not provide a generally available command, path argument or fallback that guesses admission; alternate synthetic U1-F is selected independently and never tried automatically. Scope, roles, and explicit unsigned mode come from an authorized request; keep them separate from provider lease evidence. Terminal report says which evidence phase was actually reached, using redacted status only.

Controlling design references: [reader.contract.md](reader.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [diagnostic.contract.md](../../../crates/samueldb-error/src/diagnostic.contract.md).

**REQ-D2DD178B3C06CAEFD911-R176-01.** The verifier entry point MUST decline unavailable host admission without issuing path opens, starting directory traversal or turning to U1-F automatically.

**TEST-D2DD178B3C06CAEFD911-R176-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R176-01).** Give the app a readable directory request without a qualified host source capability. Observe refusal before any object or external connection is attempted.


## Revision 177 — Offline U1-F build qualification and digest evidence

The selected future test entry must use this package’s actual conditional compile and application composition, with the existing private reader and no new process-facing flags or active executable input routes. Independently control fixture source and expectations, cancel and report sink. No test-only alternate decoder or digest shunt may qualify production-shaped code. Assert no path, network, database or extraction operations and no success before independent source/drain completion.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [reader.contract.md](reader.contract.md) · [fixtures.contract.md](../../../crates/samueldb-testkit/src/fixtures.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-D2DD178B3C06CAEFD911-R177-01.** An actual U1-F acceptance run MUST traverse genuine application composition and reader, with the measured offline effects boundary, rather than a substituted test decoder.

**TEST-D2DD178B3C06CAEFD911-R177-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R177-01).** Give a matching mock answer without calling the admitted reader. Mark the trace insufficient; only a real scoped call from the authorized fixture invocation can count.


## Revision 180 — Proposed native offline fixture build tuple

For the proposed default-off U1-F cell, home for composition remains this existing planned source. The non-test binary is a negative surface check, accepting no shell/OS inputs to the verifier and never displaying fixture success. Same source selected as a private unit-test target offers sealed in-memory composition internally without a user-facing flag, second app or new integration dependencies. Unit-test sink is bounded in memory; no extraction, paths, host access, or fallback.

Controlling design references: [reader.contract.md](reader.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md).

**REQ-D2DD178B3C06CAEFD911-R180-01.** The proposed U1-F ordinary entry MUST have no route that turns synthetic fixture capability into a user-accessible archive check.

**TEST-D2DD178B3C06CAEFD911-R180-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R180-01).** In the future private selected test configuration use the real composition with U1-F. In the ordinary binary negative control supply a plausible archive name and observe refusal without opening it.


## Revision 181 — Offline verifier qualification review checklist

For E, settle verification and local delivery separately. Diagnostic records attach the exact case and build tuple, terminal status, release/drain observations, and redacted fault category; no payload or native paths. If the sink cannot capture this record and reviewer cannot inspect independently, report acceptance blocked without rewriting an independently established proof.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [reader.contract.md](reader.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md).

**REQ-D2DD178B3C06CAEFD911-R181-01.** Application acceptance MUST distinguish an observed verification terminal state from delivery and from the wider qualification decision.

**TEST-D2DD178B3C06CAEFD911-R181-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R181-01).** QA-08: after a proven exact fixture success, fail the report sink while preserving independent case evidence. Verification fact remains structural only; assert delivery failure without broadening qualification.


## Revision 182 — U1-F exact per-file implementation handoff

### U1-F source handoff: application composition

Use abstract interface roles only, not a public Rust ABI or command-line design:

| Caller-side role | Minimum supplied state | Recipient/custody |
|---|---|---|
| Select cell | Explicit private U1-F request and approved run scope; no public parser selector | Composition rejects before source acquisition when ordinary binary, wrong mode, or independently unavailable gate |
| Assemble invocation | Move one sealed synthetic owner, admission-bound grant plus immutable expectations (exact scope and ordered roles) and cancellation authority; no path, clock trust, produced digest or expected result from reader | Private reader owns in-flight source and counters; composition retains one result publication/settlement authority |
| Complete check | Owned, redacted structural outcome or refusal, with source views drained and cleanup disposition separately confirmed | Composition transfers the complete result once; receives no payload, raw member handles or provider state |
| Deliver | Prepared verdict and an admitted bounded synthetic sink supplied by test composition | Sink returns local delivery observed/refused; never produces verification evidence and cannot re-enter the reader |

For U1-F, source ownership and expected roles are separate inputs rather than two views of a manifest. Resource owns held/consumed settlement, Error supplies bounded typed vocabulary, reader owns verified structural observations, and application owns the one visible verdict/delivery projection. Terminal move gives exactly one terminal result and never allocates, compares candidate bytes, invokes user code or attempts I/O inside the cancellation/settlement section. After terminal selection, source backing must be released before sink call; on invariant/refusal with unknown cleanup do not emit a positive outcome. A sink failure does not trigger a fresh read, retry by alternate source, or recreate a success flag. The ordinary process entry (outside private unit-test cfg) refuses and offers no read path even when passed plausible-looking input. No public exits, host path, wire, or CLI flag assigned.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [reader.contract.md](reader.contract.md) · [lib.contract.md](../../../crates/samueldb-resource/src/lib.contract.md) · [lib.contract.md](../../../crates/samueldb-error/src/lib.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-D2DD178B3C06CAEFD911-R182-01.** The application MUST take independently owned source and expectations, settle one bounded verdict, and keep sink behavior outside verifier authority.

**TEST-D2DD178B3C06CAEFD911-R182-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R182-01).** Exercise the exact fixture with withheld bounded result room and separately with a failed sink after selected success. No positive result in the first case; no verifier restart in the second.


## Revision 183 — U1-F deterministic structural decision order

Project Refused admission or binding as ineligible for this request without alleging corruption; Unsupported, Invalid and Indeterminate retain the manifest-specific meaning. An already selected U1-F request cannot be widened by its observed bytes. Compilation/authorization blocked is not a runtime result. Cleanup and delivery are still separate from the semantic verdict.

Controlling design references: [reader.contract.md](reader.contract.md) · [manifest.contract.md](../../../crates/samueldb-archive-format/src/ap1/manifest.contract.md) · [coverage.contract.md](../../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [diagnostic.contract.md](../../../crates/samueldb-error/src/diagnostic.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-D2DD178B3C06CAEFD911-R183-01.** Application projection MUST preserve a request-level refusal as separate from a defect directly observed under the admitted archive grammar.

**TEST-D2DD178B3C06CAEFD911-R183-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R183-01).** P-06: pass authorized mode and unchanged valid specimen but compare independent ordinal 8 (manifest has 7). Report bounded role refusal with zero member opens, not malformed archive.


## Revision 184 — U1-F terminal arbitration and cleanup evidence

Admit independent bounded terminal capacity before starting the private reader. Follow the Doc25 one-winner barrier. A late cancellation between selection and delivery is observable but cannot revoke selection. Sink refusal and missing collector evidence do not authorize retry, recapture or an invented archive failure.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [reader.contract.md](reader.contract.md) · [diagnostic.contract.md](../../../crates/samueldb-error/src/diagnostic.contract.md) · [reservation.contract.md](../../../crates/samueldb-resource/src/reservation.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-D2DD178B3C06CAEFD911-R184-01.** Composition MUST own terminal selection and distinguish it from invocation admission and the later sink attempt.

**TEST-D2DD178B3C06CAEFD911-R184-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R184-01).** T-02, T-05 and T-06: distinguish late cancellation, sink refusal and denied result capacity; no duplicate sink attempts.


## Revision 185 — U1-F ordered handoff and qualification evidence join

Normal binary evidence and private same-source fixture evidence are independently qualified. A bounded refusal observed from one ordinary-entry probe is not proof of the absence of host, database, network or output effects; retain the independent boundary observation required in BUILD. A qualified fixture case never turns the ordinary entry into an admitted command. Evidence collection must not add a shipped argument parser or an external test dependency.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [reader.contract.md](reader.contract.md).

**REQ-D2DD178B3C06CAEFD911-R185-01.** The composition MUST NOT let a successful private test substitute for the separately observed ordinary-entry negative control.

**TEST-D2DD178B3C06CAEFD911-R185-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R185-01).** EJ-05: provide private golden success with no normal-entry observation; leave normal evidence NotRun even with matching planned source bytes.


## Revision 193 — Remaining source-companion contract reconciliation

For the proposed U1-F target, treat admitted result capacity, reader return, original-source drain, terminal selection, and report delivery as five separate evidence boundaries. StructurallyValidUnauthenticated is eligible only on completed original capture and confirmed drain. An ordinary binary invocation with any external archive path has no entry to that private path; no shipped argument or test-only configuration may open one. A successful private fixture report is not a normal-entry or external compatibility assertion. Bounded refusal itself must not transfer a reader handle or result capacity to a later invocation.

**Candidate result ownership record:** one pre-admitted private discriminant cell holds exactly one of Empty, CandidateUnselected, Selected, or Cancelled. CandidateUnselected is not publicly observable and carries no borrowed source. Cancel-first transitions Empty/CandidateUnselected irreversibly to Cancelled; settlement-first moves redacted candidate into Selected only after source-drain proof. Any second terminal transition refuses and does not modify stored discriminant; sink is attempted outside the gate once and separately records delivery. A disposal fault retains unresolved source custody and never occupies a successful Selected cell. No public ABI, numeric exit code, or telemetry serialization assigned.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [reader.contract.md](reader.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-D2DD178B3C06CAEFD911-R193-01.** The normal process entry MUST refuse externally supplied sources before fixture-provider admission; private selection MUST consume only a completed redacted candidate and exactly one capacity ticket. For this candidate private owner, the sole terminal cell MUST admit at most one transition to Selected or Cancelled and a duplicate terminal request MUST have no sink or custody effect.

**TEST-D2DD178B3C06CAEFD911-R193-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R193-01).** Run ordinary entry with a text argument equal to a known synthetic fixture name: observe no reader/provider/output-side effects except authorized bounded refusal. Separately run the same-source private test. Deny terminal capacity after fixture setup but before reader dispatch; assert zero admitted reads and one cleanup for each retained asset. Neither observation substitutes for the other. Schedule candidate Invalid, cancel winner, then duplicate settlement request; both terminal attempts after cancellation are inert. In a separate candidate with confirmed drain, settle then issue two cancels: Selected persists, one sink attempt even on sink failure.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** U1-F terminal shape and source algorithm remain proposed; owner scope approval and closed measured envelope needed, exact build qualification and runtime separate NotRun..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

### Fixed private terminal ownership
Ordinary entry with or without args always gives one fixed redacted unavailable-mode refusal; no external path interpretation, fixture-name registry, source/provider admission, I/O into archive/database/network or public command. Same-source private unit-test configuration alone may create sealed fixture owner and independent expected roles; no shipped flag/ABI, standalone test program or host utility.
One fixed preadmitted R cell as reader contract: Empty → CandidateUnselected (only bounded redacted reason/status, no source borrow) → Selected after confirmed original source, expectation and S disposal and current permission. If controlled cancellation wins before selection, Empty/CandidateUnselected → Cancelled irreversibly. R183 vocabulary unchanged (Refused admission/binding, Invalid, Unsupported, Indeterminate, StructurallyValidUnauthenticated); inert stage/status only, no public numeric Error or result wire assignment. Cancellation suppresses archive-derived verdict even when private candidate Invalid. Unknown cleanup retains pending actual owner obligation and blocks selection. Exact one terminal transition, no callback, allocation, provider call, I/O, effectful destructor or report formatting in guard; settle move only. Source/expectations and S must be drained before result selection; if S/R preadmission refuses, no reader dispatch. Attempt one authorized fixed redacted delivery only for Selected, outside guard; delivery records separately and R discharged only after confirmed disposal. Late cancel and duplicate settlement no state change, source reopen, second sink or double refund. A sink failure after selection does not reclassify archive. No real async runtime; first private cell single serial owner observes fixture scheduler schedule at bounded points and immediately before settlement; no callbacks under transition. Unavailable/expired deadline or cancellation stops new events and preserves custody. Actual host observation and P-SAFE qualification separately required.

Private fixture schedule uses one pre-admitted fixed script record (optional checked event ordinal for cancellation or grant stop, optional sink failure, independent context/deadline-validity indication from existing Resource fixture contract). The boundary ordinal increments checked before each event; one matching event applies the predetermined synthetic refusal/cancel, not a caller callback or unqualified host clock. Use separate invocations for each competing order. No actual wall-clock deadline or simultaneous thread claims; unqualified real clock/live-source request outside cell. Any additional storage attributable to fixed script is included exactly once in S.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [reader.contract.md](reader.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [reservation.contract.md](../../../crates/samueldb-resource/src/reservation.contract.md) · [accounting.contract.md](../../../crates/samueldb-resource/src/accounting.contract.md).

**REQ-D2DD178B3C06CAEFD911-R194-01.** U1-F composition MUST admit fixed S/R before reader dispatch, settle one guarded terminal result only after confirmed original drain, and keep ordinary refusal and later delivery independent of private semantics and source authority.

**TEST-D2DD178B3C06CAEFD911-R194-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R194-01).** U-194-06: denied R with original source held, zero reader dispatch; release exact source once on disposal. U-194-07: select after drain then late cancel and sink failure; Selected persists, at most one sink, R until confirmed disposal. U-194-08: cancel after Invalid candidate before cleanup, no archive-derived Invalid or sink and unresolved charge retained. U-194-09: ordinary no-arg and path-looking argument same bounded refusal, independent zero external effects. All NotRun.

**Design handoff disposition:** U1-F narrow design candidate — approval pending; no runtime qualification.

**Remaining gate:** Exact private U1-F design candidate; full owner scope approval pending (Rev179 approved only digest edge). Actual source/build/host/acceptance qualification separately NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion apps/samueldb-archive-verify/src/main.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): U1-F. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md).

**REQ-D2DD178B3C06CAEFD911-R195-01.** Preserve the approved role boundary for U1-F; do not use its documented handoff to widen the component or assert execution.

**TEST-D2DD178B3C06CAEFD911-R195-01 (NotRun; verifies REQ-D2DD178B3C06CAEFD911-R195-01).** RV195-APPROVAL-main.contract.md: verify this exact role against Rev194 scope membership U1-F; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 236 — Independent local U1-F implementation evidence

Ordinary entry ignores inputs and emits one bounded refusal, never opens a path or selects private reader. Actual binary without arguments and with path-looking input returned identical refusal. Private u1-f implementation is compiled only in selected test units; terminal decisions and sink simulation are private. No production, public archive reader or live path activation.
