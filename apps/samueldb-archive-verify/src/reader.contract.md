---
document_id: "SDB-DOC-C1039710DA8800E35F86"
title: "Rust contract: apps/samueldb-archive-verify/src/reader.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 18
package_revision: 185
status: "draft"
implementation_status: "not-started"
component: "apps/samueldb-archive-verify/src/reader.rs"
contract_level: 4
design_path: "apps/samueldb-archive-verify/src/reader.contract.md"
implementation_path: "apps/samueldb-archive-verify/src/reader.rs"
parent_contract: "docs/implementation/crates/migration.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C1039710DA8800E35F86-813FFB0E44","REQ-C1039710DA8800E35F86-6D2BA34116","REQ-C1039710DA8800E35F86-R154-01","REQ-C1039710DA8800E35F86-R154-02","REQ-C1039710DA8800E35F86-R165-01","REQ-C1039710DA8800E35F86-R167-01","REQ-C1039710DA8800E35F86-R173-01","REQ-C1039710DA8800E35F86-R174-01","REQ-C1039710DA8800E35F86-R175-01","REQ-C1039710DA8800E35F86-R176-01","REQ-C1039710DA8800E35F86-R177-01","REQ-C1039710DA8800E35F86-R178-01","REQ-C1039710DA8800E35F86-R179-01","REQ-C1039710DA8800E35F86-R180-01","REQ-C1039710DA8800E35F86-R181-01","REQ-C1039710DA8800E35F86-R182-01","REQ-C1039710DA8800E35F86-R183-01","REQ-C1039710DA8800E35F86-R184-01","REQ-C1039710DA8800E35F86-R185-01"]
test_ids: ["TEST-C1039710DA8800E35F86-A2E94225D0","TEST-C1039710DA8800E35F86-4F0E64211D","TEST-C1039710DA8800E35F86-8FD252933C","TEST-C1039710DA8800E35F86-R154-01","TEST-C1039710DA8800E35F86-R154-02","TEST-C1039710DA8800E35F86-R165-01","TEST-C1039710DA8800E35F86-R167-01","TEST-C1039710DA8800E35F86-R173-01","TEST-C1039710DA8800E35F86-R174-01","TEST-C1039710DA8800E35F86-R175-01","TEST-C1039710DA8800E35F86-R176-01","TEST-C1039710DA8800E35F86-R177-01","TEST-C1039710DA8800E35F86-R178-01","TEST-C1039710DA8800E35F86-R179-01","TEST-C1039710DA8800E35F86-R180-01","TEST-C1039710DA8800E35F86-R181-01","TEST-C1039710DA8800E35F86-R182-01","TEST-C1039710DA8800E35F86-R183-01","TEST-C1039710DA8800E35F86-R184-01","TEST-C1039710DA8800E35F86-R185-01"]
referenced_requirement_ids: ["F64"]
prior_document_sha256: "efcf4acdc8a1f95a3a678814256a00cf1f7b20128e490eee0431201b34766e05"
source_revision: "Rev145"
coverage_status: "U1-F implementation handoff design; no activation"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e36244d8f8e9ca6ed6f8d36d473ac4e40ce6e18da598bdd42cf182c30e171200"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C1039710DA8800E35F86-813FFB0E44","REQ-C1039710DA8800E35F86-6D2BA34116"],"dependency":["TEST-C1039710DA8800E35F86-8FD252933C"],"verification":["TEST-C1039710DA8800E35F86-8FD252933C"]}}
paired_requirement_tests: [{"requirement":"REQ-C1039710DA8800E35F86-R154-01","test":"TEST-C1039710DA8800E35F86-R154-01","status":"NotRun"},{"requirement":"REQ-C1039710DA8800E35F86-R154-02","test":"TEST-C1039710DA8800E35F86-R154-02","status":"NotRun"},{"requirement":"REQ-C1039710DA8800E35F86-R165-01","test":"TEST-C1039710DA8800E35F86-R165-01","status":"NotRun"},{"requirement":"REQ-C1039710DA8800E35F86-R167-01","test":"TEST-C1039710DA8800E35F86-R167-01","status":"NotRun"},{"requirement":"REQ-C1039710DA8800E35F86-R173-01","test":"TEST-C1039710DA8800E35F86-R173-01","status":"NotRun"},{"requirement":"REQ-C1039710DA8800E35F86-R174-01","test":"TEST-C1039710DA8800E35F86-R174-01","status":"NotRun"},{"requirement":"REQ-C1039710DA8800E35F86-R175-01","test":"TEST-C1039710DA8800E35F86-R175-01","status":"NotRun"},{"requirement":"REQ-C1039710DA8800E35F86-R176-01","test":"TEST-C1039710DA8800E35F86-R176-01","status":"NotRun"},{"requirement":"REQ-C1039710DA8800E35F86-R177-01","test":"TEST-C1039710DA8800E35F86-R177-01","status":"NotRun"},{"requirement":"REQ-C1039710DA8800E35F86-R178-01","test":"TEST-C1039710DA8800E35F86-R178-01","status":"NotRun"},{"requirement":"REQ-C1039710DA8800E35F86-R179-01","test":"TEST-C1039710DA8800E35F86-R179-01","status":"NotRun"},{"requirement":"REQ-C1039710DA8800E35F86-R180-01","test":"TEST-C1039710DA8800E35F86-R180-01","status":"NotRun"},{"requirement":"REQ-C1039710DA8800E35F86-R181-01","test":"TEST-C1039710DA8800E35F86-R181-01","status":"NotRun"},{"requirement":"REQ-C1039710DA8800E35F86-R182-01","test":"TEST-C1039710DA8800E35F86-R182-01","status":"NotRun"},{"requirement":"REQ-C1039710DA8800E35F86-R183-01","test":"TEST-C1039710DA8800E35F86-R183-01","status":"NotRun"},{"requirement":"REQ-C1039710DA8800E35F86-R184-01","test":"TEST-C1039710DA8800E35F86-R184-01","status":"NotRun"},{"requirement":"REQ-C1039710DA8800E35F86-R185-01","test":"TEST-C1039710DA8800E35F86-R185-01","status":"NotRun"}]
---

# Rust contract: apps/samueldb-archive-verify/src/reader.rs

**Status:** proposed design; source not included. **Target type:** Runtime composition.  
**Source:** `apps/samueldb-archive-verify/src/reader.rs` · **Owner:** [migration authority](../../../docs/implementation/crates/migration.md) · **Origin:** [26-universality-work-packages](../../../docs/implementation/26-universality-work-packages.md).  
**Feature obligations:** [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
AP1 manifest, immutable member stream and trust key from separate scope → structure/signature/logical verdict.

This file operates inside the migration boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bound reads and declared lengths; check authenticated root, exact canonical metadata and provenance coverage without execution.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Invalid/Unsupported/Incomparable when member, schema or scope cannot verify.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Verify exact 1/3 and high integer; substitute a key/object or remove a declared receipt and refuse strict equivalence.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Operational command admission and evidence (R080)

Verify each AP1 member's exact stored length, stored digest and end independently of decoded framing. A valid manifest signature cannot excuse trailing bytes, truncation or incomplete decoded coverage. No strict logical verdict until all required members pass.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**CheckMemberStream(manifest entry, bounded immutable stream, expected scope) → verified member evidence or refusal.** Verify encoded length and declared digest before contributing to independently accumulated logical coverage. An exactly sized valid member contributes once; same bytes presented twice under one ordinal or trailing byte invalidates that coverage. Drop decoder buffers before propagating refusal.

## Paired interface R090 · D04

[Integration rule D04](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#d04) · [Counterpart](../../../apps/samueldb-archive-verify/src/main.contract.md).

**D04 producer → Archive Verify Application (apps/samueldb-archive-verify/src/main.rs).** Provide verified member, coverage and trust evidence for exact archive identity and inspected cut only. Check exact member end and digest, then aggregate. Missing member yields no complete logical coverage; close bounded streams and retain no writable target handle.

## Implementation acceptance R095-OPS-02

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B02.** An admitted AP1 test manifest declares exactly two members with ordered distinct ordinals and verifies both exact byte lengths/digests before reporting covered scope. Re-present the first member as both ordinals: completeness fails even if both streams individually decode. Close all readers and reveal no undeclared member paths or logical records from the partial run.

## End-to-end schedule R101-O03-1

[Implementation schedule O03](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o03) · [Step 2](../../../apps/samueldb-archive-verify/src/main.contract.md#end-to-end-schedule-r101-o03-2) · [Step 3](../../../crates/samueldb-governance/src/quality.contract.md#end-to-end-schedule-r101-o03-3). Documentary acceptance only; not executed.

**O03 · Verify exact archive facts.** Under finite allowance, verify each declared bounded AP1 member explains exact stored length, digest and complete declared scope. Scoped valid body gives one member witness per ordinal; duplicate or missing member invalidates completeness, and staged reads close before refusal.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Offline archive signoff.** Record exact bounded member identities/ordinals, independently recomputed digests and offline verifier verdict for a controlled AP1 corpus. Replace one ordinal by duplicate stream bytes or omit required member: no strict logical coverage despite structurally readable remaining bytes. Collect reader closure evidence and confirm zero remote I/O; verification remains distinct from import.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Keep offline independent reader on existing AP1 canonical contract and independently supplied read-only bytes and trust facts, with no engine/startup/WAL dependency. Build separate structural, authenticated and logical coverage evidence before passing verdict to the app. Unsupported profile or incomplete member range blocks strict equivalence; decoder cannot import or publish restored data.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Truncated member before verified EOF contributes no member/coverage witness; close member stream and staging. Exact complete bytes with logically missing required history can prove bounded structural facts but not strict equivalence. Retry against explicitly authorized corrected immutable archive and scope, without importing data, skipping a gap or confusing a repaired copy with original identity.

## Master clause reconciliation R118 M26-011

[Pinned master clause M26-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1191-L1191) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m26-011). Reviewed-partial; design only, runtime NotRun.

Backup compatibility shall qualify only the exact independently checked archive format and coverage class. AP1 structural/typed evidence cannot establish physical B1 replay or qualified writable adoption. A compatible reader can report structural or historical limits without accepting a later unsupported codec, fabricating missing history or turning earlier-cut equivalence into latest recoverability.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Independent AP1 read verification is optional and read-only, separate from G1-V and physical B1 recovery. Require independent exact member/ordinal/digest and logical coverage checks with omitted/trailing member control. Absent proof keep strict logical/authenticated verdict unavailable; even later AP1 qualification cannot certify writable recovery or hidden coverage.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Independent verifier follows AP1 canonical contract with bounded immutable member reads and separately supplied trust. Do not share the production parser as sole oracle or depend on engine/custody/transaction implementation for “verification by open.” Unsupported member/critical format, missing coverage or mismatched trust fails exact verdict; decoder cannot stage recovery or publish data.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet AP1-INDEPENDENT-DECODER, NotRun: run the separate reference reader on fixed canonical AP1 bytes and a same-count malformed variant replacing one required role with duplicate bytes from another. Independently list expected exact roles, encoded lengths and phase verdicts. Reviewer retains manifest/member digests, canonical expected values and decoder independence notes; exact public output must not report complete coverage on the negative fixture.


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
| Dependencies | L61: Build prerequisites and handoff R108 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | L47: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L27: Operational command admission and evidence (R080) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C1039710DA8800E35F86-813FFB0E44 | 12 | requirement_group |
| REQ-C1039710DA8800E35F86-6D2BA34116 | 17 | requirement_group |
| TEST-C1039710DA8800E35F86-A2E94225D0 | 22 | evidence_group |
| TEST-C1039710DA8800E35F86-4F0E64211D | 55 | evidence_group |
| TEST-C1039710DA8800E35F86-8FD252933C | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/migration.md](../../../docs/implementation/crates/migration.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: **CheckMemberStream(manifest entry, bounded immutable stream, expected scope) → verified member evidence or refusal.** Verify encoded length and declared digest before contributing to independently accumulated logical coverage. An exactly sized valid member contributes once; same bytes presented twice under one ordinal or trailing byte invalidates that coverage. Drop decoder buffers before propagating refusal. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Bound reads and declared lengths; check authenticated root, exact canonical metadata and provenance coverage without execution.; existing IDs REQ-C1039710DA8800E35F86-813FFB0E44, REQ-C1039710DA8800E35F86-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: **Dependency/authority guard:** Independent verifier follows AP1 canonical contract with bounded immutable member reads and separately supplied trust. Do not share the production parser as sole oracle or depend on engine/custody/transaction implementation for “verification by open.” Unsupported member/critical format, missing coverage or mismatched trust fails exact verdict; decoder cannot stage recovery or publish data.; existing IDs TEST-C1039710DA8800E35F86-8FD252933C | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R113; L72: **Failure decisions:** Truncated member before verified EOF contributes no member/coverage witness; close member stream and staging. Exact complete bytes with logically missing required history can prove bounded structural facts but not strict equivalence. Retry against explicitly authorized corrected immutable archive and scope, without importing data, skipping a gap or confusing a repaired copy with original identity. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R132; L96: Worksheet AP1-INDEPENDENT-DECODER, NotRun: run the separate reference reader on fixed canonical AP1 bytes and a same-count malformed variant replacing one required role with duplicate bytes from another. Independently list expected exact roles, encoded lengths and phase verdicts. Reviewer retains manifest/member digests, canonical expected values and decoder independence notes; exact public output must not report complete coverage on the negative fixture.; existing IDs TEST-C1039710DA8800E35F86-8FD252933C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C1039710DA8800E35F86-813FFB0E44, REQ-C1039710DA8800E35F86-6D2BA34116 and existing verification identifiers TEST-C1039710DA8800E35F86-8FD252933C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

AP1 manifest and immutable scoped member stream → independently verified member and coverage evidence.

Controlling and related design paths: [main.contract.md](main.contract.md) · [verification.contract.md](../../../crates/samueldb-backup/src/verification.contract.md).

### Normative behaviour and paired acceptance

**REQ-C1039710DA8800E35F86-R154-01.** MUST require exact ordinal, declared length and digest before incorporating member evidence

**TEST-C1039710DA8800E35F86-R154-01 (NotRun; verifies REQ-C1039710DA8800E35F86-R154-01).** NotRun: Present byte-identical member twice under same ordinal then append one trailing byte in separate run; neither may produce valid duplicate coverage.

**REQ-C1039710DA8800E35F86-R154-02.** MUST distinguish structural validity from complete logical history and authenticated trust

**TEST-C1039710DA8800E35F86-R154-02 (NotRun; verifies REQ-C1039710DA8800E35F86-R154-02).** NotRun: Supply valid member bytes but omit required logical history; structural assessment may hold, strict equivalence must refuse without import or repair.

### Applicability and remaining decisions

Independent read-only AP1 parser/verification rather than production-open oracle.

**Open before D4:** Bounded archive decoder, trust context and independent logical coverage verification remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Conditional presentation/test contract only. Existing G1-V, D1C-ID1, archive-id1 and protected/remote gates remain unchanged; no new CLI/server/SDK/test selection. Independent AP1 reader continues to consume exact AP1 member and coverage evidence only. It is not a reference implementation for B/H mode3 allocation coverage until that independent format target is separately designed/selected. A complete AP1 logical result does not prove the original physical ledger or authenticated freshness.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [77-d1c-b1-archive-byte-format.md](../../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md).

**REQ-C1039710DA8800E35F86-R165-01.** MUST refuse physical B/H evidence as AP1 coverage and avoid sharing its production parser as an independent oracle.

**TEST-C1039710DA8800E35F86-R165-01 (NotRun; verifies REQ-C1039710DA8800E35F86-R165-01).** Proposed NotRun: abstract AP1 member set and B1-ID1 member set show equal rows; only the authorized AP1 record is eligible for AP1 assessment, neither qualifies the other.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Design-only existing AP1 logical verification boundary. The independent oracle MUST reconstruct expected boundaries and typed coverage separately from production parser results and close all mutable candidate state on late refusal. No compatibility/profile extension, runtime activation or format change.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [archive-format.md](../../../docs/implementation/crates/archive-format.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-C1039710DA8800E35F86-R167-01.** The independent oracle MUST reconstruct expected boundaries and typed coverage separately from production parser results and close all mutable candidate state on late refusal.

**TEST-C1039710DA8800E35F86-R167-01 (NotRun; verifies REQ-C1039710DA8800E35F86-R167-01).** Both decoders agree on two valid members; last declared chunk contains one extra byte. Reference independently rejects exact-length proof and reports no strict coverage.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 173 — Portable archive structural verification

Scoped independent structural verifier design only. Reader MUST consume only explicitly selected independent format/edition plus bounded immutable inputs and authoritative expectations for the numbered check. It MUST NOT infer a codec or success from recognizable bytes, a production decoder result or lacking bytes; where a declared immutable stream verifiably ends early reject Invalid, whereas interrupted observation without proved boundary is indeterminate. No byte IDs, trust/provider activation, package registration or build claims.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [archive-format.md](../../../docs/implementation/crates/archive-format.md).

**REQ-C1039710DA8800E35F86-R173-01.** Reader MUST consume only explicitly selected independent format/edition plus bounded immutable inputs and authoritative expectations for the numbered check. It MUST NOT infer a codec or success from recognizable bytes, a production decoder result or lacking bytes; where a declared immutable stream verifiably ends early reject Invalid, whereas interrupted observation without proved boundary is indeterminate.

**TEST-C1039710DA8800E35F86-R173-01 (NotRun; verifies REQ-C1039710DA8800E35F86-R173-01).** Read same valid-looking prefix from (A) an immutable stream proved shorter than its declared complete length, (B) a canceled observer that cannot verify final boundary, and (C) recognizable but unsupported version. Return Invalid, indeterminate and Unsupported respectively; no production-parser fallback or member qualification.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 174 — Unsigned AP1 structural draft U1

The independent U1 reader implements its own admitted framed parser and bounded, single-source verification; first-party decoder cannot be a dependency, test oracle, or alternate runtime path. Apply exact descriptor and file closure; no raw members, native handles or partial verdict. Use only separately reviewed digest capability when eventually activated. Pins and owned buffers are released before reporting terminal outcome.

Controlling design references: [manifest.contract.md](../../../crates/samueldb-archive-format/src/ap1/manifest.contract.md) · [member.contract.md](../../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [coverage.contract.md](../../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-C1039710DA8800E35F86-R174-01.** The independent reader MUST NOT trade immutable identity or checked EOF for a digest match, or use the production parser to establish its expected result.

**TEST-C1039710DA8800E35F86-R174-01 (NotRun; verifies REQ-C1039710DA8800E35F86-R174-01).** During a U1 attempt invalidate the immutable-source grant after accepted manifest and before object completion; abort and release reader and budget. No second source read or success.


## Revision 175 — Immutable source admission for U1-F

### U1-F: owned synthetic source

U1-F selects a fixture-only source class for the unchanged R174 U1 grammar. The reference author supplies one complete finite sequence of exact observed names, fixture member kinds and byte payloads. Independently admitted expectations specify explicit U1 mode, scope and exact ordered roles. Expected roles MUST NOT come from the candidate manifest. No untrusted selector or file path can produce U1-F. Private admission checks take one move-only owner of the measured inventory/name/payload allocations and their existing retained tickets into the attempt before parsing any byte. Preserve duplicates in the capture, not a last-wins keyed map. Freeze membership and bytes together, with no mutable alias, external borrower, filesystem mapping, replaceable indirection or caller-implemented reader trait. Retain nonregular entries as inert metadata, never as openable payload handles. Synthetic input describes a logical directory; it is not evidence that any live directory matched at a single instant.

Private member views bind to one sealed source generation and row slot. Use source-local lifetimes or a private non-reusable attempt identity; a filename, reference count, address or digest is not a source token. The reader borrows only checked slices starting at offset zero, and advances a checked monotonic cursor without reopening; pass the same selected bytes to framing and digest. The only known EOF is complete actual span closure. Neither member references nor payloads escape. A second owner with identical bytes is not interchangeable during the same attempt. An immutable complete short span is evidence of a short object; budget stop before observing the next phase is not.

The attempt progresses Unadmitted → Sealed → Checking → terminal verdict, with a fail-closed settlement path from every phase. Before each bounded phase/work unit, check the exact authorized grant and controlling cancellation/deadline. Prepare each redacted terminal value before settlement; never return a partial positive verdict, member list or unqualified default. If async cancellation is offered, same owner serializes cancellation and final settlement: cancel-first prevents success, settlement-first retains already established facts. That section performs a prevalidated move only, with no allocation, I/O, callbacks or effectful drops. Drain all private borrows and release reservations when their backing is released, then permit rendering of the redacted report; report charge and delivery status are separate from source custody. A sink failure cannot retroactively change settled evidence.

Controlling design references: [main.contract.md](main.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [manifest.contract.md](../../../crates/samueldb-archive-format/src/ap1/manifest.contract.md) · [member.contract.md](../../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [coverage.contract.md](../../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [budget.contract.md](../../../crates/samueldb-resource/src/budget.contract.md) · [reservation.contract.md](../../../crates/samueldb-resource/src/reservation.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-C1039710DA8800E35F86-R175-01.** The U1-F reader MUST bind every member view, original backing reservation and terminal verdict to the same privately sealed attempt without fallback.

**TEST-C1039710DA8800E35F86-R175-01 (NotRun; verifies REQ-C1039710DA8800E35F86-R175-01).** Apply F-ALIAS with two complete synthetic sources. Reject a foreign borrowed view before framing or hashing; independently completed attempts retain their own verdicts.


## Revision 176 — Real-source qualification boundary for U1-H

### U1-H: qualification contract, not an enabled host adapter

U1-H denotes a proposed real-source admission class for the unchanged Rev174 U1 grammar. The Rev175 owned fixture remains U1-F. No filesystem type, snapshot API, dependency, new build target, public profile or compatibility commitment is chosen here. The verifier never creates a host snapshot, elevates permissions, acquires an arbitrary path, writes to the input, or passes an unvalidated locator to a shell or plugin. A separately qualified local source authority would provide one already-admitted, offline, read-only view. A caller-supplied flag, an ordinary directory file handle, per-file copies at different cuts, or repeated metadata/digest checks cannot stand for this authority.

**Admit → enumerate → open by binding → drain → seal → settle.** Admission binds a single immutable namespace and its exact regular-file data generation to one attempt-scoped lease and a bounded independent request (U1 selection, expected scope/roles, grant, validity/fencing rules). The qualified provider must retain that view through verification and release; provider records themselves do not supply expected roles or authorize payload disclosure. Before touching the source require the approved provider/cell evidence tuple and enabled local authorization. No path-based application fallback. Semantics below specify an evidence interface, not names for a Rust API or new serialization.

| Phase | Required evidence or action | Not equivalent |
|---|---|---|
| Acquire | A non-copyable opaque lease, binding one generation with stable namespace and data together, plus identity and closure guarantees independently reviewed for the exact platform/build | Matching inode, digest, metadata or repeated directory reads |
| Enumerate | One complete, bounded, duplicate-preserving observation of exact raw relative names and member types, with explicit successful end; any physical-to-logical projection must preserve conflicts, unexpected entries and representability failures | Filtering only declared names, combining iterations, case folding or synthetic end after interruption |
| Open | Check a source-local enumerated slot for type, generation, role and grant; use only that binding within the same lease, never a path reopen or another iterator's slot; manifest first, authorized object reads afterwards | External pathname, digest address or fresh handle selected by basename |
| Read | Bounded monotonic spans of the original whole member beginning at byte zero; for each allowed window verify origin binding and exact byte count; ordinary zero-byte observation is not closure without the provider's explicit retained extent/EOF proof | Count alone, digest alone, early stream cutoff or implicit padding |
| Drain and seal | Drain every opened member and enumeration; obtain one consumptive complete source-seal tied to the same generation and finalized authority, with proof all source views are released and no stale continuation can proceed | Mere successful read, incomplete cleanup, retry with a new cut or unresolved release |
| Settle | Only a complete U1 reader result plus original accepted source-seal and current attempt permission may settle a redacted positive verdict. Serialize settlement with owner-observed cancellation. Release errors do not create archive-integrity findings. Rendering is separate from the verdict | Partial success, returning handles or enabling restore |

A source-seal pertains to historical structural observations from that exact retained generation only. Receiving a seal does not refresh authority, attest signer or prove later availability. Before the seal, any provider-observed fence invalidates outstanding reads and prevents success. After seal, local cancellation that wins the final settlement still suppresses publication; after terminal settlement a sink error changes delivery status only. If the provider cannot atomically distinguish its fence from closure or cannot prove final release, it does not qualify. A fully observed definite structural failure (for example, a completed listing missing a required member) remains Invalid when terminally settled; unresolved cleanup is a separate pending source obligation, never discarded or converted to success. Work refusal, incomplete listing/EOF, fence or unknown closure is Indeterminate where not otherwise proved. In no case may recovery reopen, repair, delete or take another snapshot on the caller's behalf.

**Boundedness.** Use checked raw name sizes, retained handles, paging/iterator memory and bytes, checked u64 member lengths, and metered comparison/hash/reading work. The logical name language remains the existing exact byte spelling. Any OS-to-logical representation policy must identify its actual supported targets and fail closed when names or types cannot be represented losslessly. Do not silently ignore unprojectable names, resolve aliases, infer regular-file identity from a display string, follow links or open special files. Do not hide the provider behind unreviewed FFI or permit it to add network/host writes. Host-provider closure and SHA-256 capability are independent build gates.

Controlling design references: [main.contract.md](main.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [member.contract.md](../../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [coverage.contract.md](../../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [reservation.contract.md](../../../crates/samueldb-resource/src/reservation.contract.md) · [safe_rust_gate.contract.md](../../../crates/samueldb-testkit/src/safe_rust_gate.contract.md).

**REQ-C1039710DA8800E35F86-R176-01.** A future U1-H reader MUST require one admitted namespace-and-data generation for all observations and the original completed source-seal before accepting structural success.

**TEST-C1039710DA8800E35F86-R176-01 (NotRun; verifies REQ-C1039710DA8800E35F86-R176-01).** H1: combine exact metadata and bytes from two separately pinned generations. Withhold complete observation despite equal digests, and release original custody without fallback.


## Revision 177 — Offline U1-F build qualification and digest evidence

The U1-F compilation candidate retains existing sealed owner and exact slice consumption. Compare directly observed outcomes against independently authored literal corpus results; test injection controls fixture bytes, work grant, cancellation or sink only, not success predicate. No file path-based admission or live-mode conditional default in the fixture build. Use no owned data copied out to the fixture oracle from the actual reader.

Controlling design references: [main.contract.md](main.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [member.contract.md](../../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [checksum.contract.md](../../../crates/samueldb-encoding/src/checksum.contract.md).

**REQ-C1039710DA8800E35F86-R177-01.** The U1-F reader MUST exercise actual framing and digest checks on the admitted immutable original view when acceptance evidence is gathered.

**TEST-C1039710DA8800E35F86-R177-01 (NotRun; verifies REQ-C1039710DA8800E35F86-R177-01).** Feed D-OTHER framed bytes with the independent D-MEMBER expectation. A digest supplied by the input or a testing fake must not satisfy the real reader.


## Revision 178 — Published SHA-256 provider source screening

If compute-sha256 0.0.4 is later adopted by the standalone fixture cell, the encapsulated source-local context is move-only even though the provider can render a digest without consuming its own state. Keep the provider call outside cancellation/publication gate locks and tightly scoped to the same owned original slices; empty windows are not EOF. No unapproved provider, prefix, reencoding, or API returning a reusable state escapes the reader.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [member.contract.md](../../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [budget.contract.md](../../../crates/samueldb-resource/src/budget.contract.md).

**REQ-C1039710DA8800E35F86-R178-01.** The fixture reader MUST expose no snapshot digest before exact source closure, nor let provider repeatability bypass one settled verdict.

**TEST-C1039710DA8800E35F86-R178-01 (NotRun; verifies REQ-C1039710DA8800E35F86-R178-01).** Withhold last byte or deny the last work reservation immediately before the final provider call. Even if a raw provider could finish a prefix context, the adapter exposes no corresponding digest or success.


## Revision 179 — Approved design-only U1-F SHA-256 dependency

The selected U1-F design uses compute-sha256 0.0.4 (exact, default off, no extra features) only inside the existing private member-reading boundary. Eligibility remains conditional on future verified compiled closure. Shared access is restricted to verified original byte windows and private one-time finish; callers, report sinks and fixture oracles cannot receive or set mutable provider state. The verifier is not permitted to instantiate the approved design via an unreviewed library graph.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [member.contract.md](../../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-C1039710DA8800E35F86-R179-01.** The U1-F reader MUST NOT turn design-selected digest identity into a runtime capability or a callable raw provider export.

**TEST-C1039710DA8800E35F86-R179-01 (NotRun; verifies REQ-C1039710DA8800E35F86-R179-01).** Supply a documented but unbuilt digest package record and a correct fixture digest. No verifier execution or positive structural result may be credited.


## Revision 180 — Proposed native offline fixture build tuple

The exact proposed U1-F tuple uses this private source and prior verified Resource and Error boundaries only. The future harness must call the same admitted reader using sealed fixture source, fixed independent expected roles and pinned provider; not a mock decoder, unmetered fallback or no-op unit. This is not evidence that actual Rust sources already exist, compile or preserve all bounds.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [main.contract.md](main.contract.md) · [lib.contract.md](../../../crates/samueldb-resource/src/lib.contract.md) · [lib.contract.md](../../../crates/samueldb-error/src/lib.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-C1039710DA8800E35F86-R180-01.** U1-F acceptance MUST bind executed candidate reader source, exact selected build tuple and independently authored fixture, rather than comparing fixture input alone.

**TEST-C1039710DA8800E35F86-R180-01 (NotRun; verifies REQ-C1039710DA8800E35F86-R180-01).** Use identical approved fixture bytes under a separately selected compiler feature state; the earlier source/phase result cannot be reused without evidence for that tuple.


## Revision 181 — Offline verifier qualification review checklist

For E, same-view digest and exact extent must originate from the actual selected private reader binary, its admitted fixture source, reached phase/refusal state and Resource-owned observations, not a copied prior trace or expected test oracle. Interrupted collector after final reads but before observed terminal and drain cannot settle or invent a negative verdict.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [main.contract.md](main.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md).

**REQ-C1039710DA8800E35F86-R181-01.** Reader evidence MUST NOT turn a prefix of an interrupted observation into success or failure of a completed verification assertion.

**TEST-C1039710DA8800E35F86-R181-01 (NotRun; verifies REQ-C1039710DA8800E35F86-R181-01).** QA-07: collection stops after last object read but before terminal settlement and drain. Record interrupted observation, no inferred malformed bytes or completed release.


## Revision 182 — U1-F exact per-file implementation handoff

### U1-F reader handoff: observation ordering and byte ownership

1. Validate explicit mode, original sealed source capability, independent role specification and source/working grant. Stage observation state privately. This is not host path admission or an enum flag the test harness can mint directly.
2. Observe the exact original closed enumeration under its grant. Preserve multiplicity and raw names until validated; do not silently deduplicate or normalize. A definite duplicate can be rejected when observed; missing expected membership requires closed same-source enumeration evidence. An interruption does not prove absence.
3. Obtain the manifest by the unique slot from that same owner. Parse immutable slices with checked offset/next-span arithmetic: reserve reached work before inspecting each next header/key/body; checked consumed span must stay inside its enclosing frame. The private reader may allocate bounded descriptor backing only after admission. No general nested-value parsing, recursive copy of archive data, parser fallback or dependency on production CV1. Use the exact R174 keys and expected shape. Complete canonical manifest validation and independent scope and ordered-role agreement are separate checks. No object read before both.
4. Iterate checked descriptor order, each exact source-local original byte span once. Resolve the expected raw member name against the sealed inventory, not a new read or second owner. Bind an increment-only private cursor, framing and selected digest context to that member. Each checked next slice enters frame observer and digest only as part of that member observation. If framing diagnoses Invalid, stop without using an incomplete digest. At exact proven whole member closure and independently admitted declared length, finalize once and compare raw 32 bytes. Emit no prefix, decoded payload, member listing or report.
5. On all-success, prepare a bounded redacted candidate verdict and relinquish all member/cursor borrows. Verify the source-owned state is drained as required by the synthetic owner's contract; effectful disposal happens outside the final section. Cancellation before the agreed terminal selection suppresses positive settlement, and cancellation after a valid selection cannot repair or change evidence. Report and delivery remain composition responsibilities. No private result, object handles, or reservation authority leave the reader except intended owner-local custody obligations.

Use exact constant grammar shape as the permitted parsing scope, not an arbitrary limit on the number of admitted descriptors. Confirm each length is representable in context and actually available; independently check the configured work and retained state before expanding any metadata work. Unavailable/cancelled inspection or resource refusal is not a guessed CV1 failure. A known closed finite shape or length can support Invalid only after the bytes and controlling grant for that observation were actually available. Reconciliation after failed delivery may inspect a retained redacted settlement only; the member observation is not rerun.

Controlling design references: [main.contract.md](main.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [manifest.contract.md](../../../crates/samueldb-archive-format/src/ap1/manifest.contract.md) · [member.contract.md](../../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [coverage.contract.md](../../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [reservation.contract.md](../../../crates/samueldb-resource/src/reservation.contract.md) · [budget.contract.md](../../../crates/samueldb-resource/src/budget.contract.md) · [lib.contract.md](../../../crates/samueldb-error/src/lib.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-C1039710DA8800E35F86-R182-01.** The private reader MUST order mode, closed source, manifest and expected scope/roles before object access, and require original member extent and exact framing/digest before structural success.

**TEST-C1039710DA8800E35F86-R182-01 (NotRun; verifies REQ-C1039710DA8800E35F86-R182-01).** Use fully framed manifest whose only discrepancy is expected role ordinal. Check zero object reads, no synthesized refusal prefix, and complete source cleanup after authorized refusal.


## Revision 183 — U1-F deterministic structural decision order

Execute the manifest owner phase order exactly. Outer shallow value skip views are bounded offsets, not generic CV1 success or evidence the inner payload was inspected. One monotonic checked cursor per enclosing stage; before repeating a view to validate required selected payload, admit that reached work separately. Keep phase outcomes private until settlement. Rev183 early-stop duplicate note is narrowed: for this U1-F cell, full enumeration must precede settling a namespace defect. Preserve duplicate observations; interruption still refuses without a definitive namespace verdict.

Controlling design references: [manifest.contract.md](../../../crates/samueldb-archive-format/src/ap1/manifest.contract.md) · [coverage.contract.md](../../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [member.contract.md](../../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [budget.contract.md](../../../crates/samueldb-resource/src/budget.contract.md) · [main.contract.md](main.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-C1039710DA8800E35F86-R183-01.** The independent reader MUST require complete inventory for namespace disposition and MUST NOT substitute shallow framing for selected nested decoding.

**TEST-C1039710DA8800E35F86-R183-01 (NotRun; verifies REQ-C1039710DA8800E35F86-R183-01).** P-08: interrupt after discovering a duplicate, before complete inventory end. No settled Invalid namespace verdict, object read or positive result; repeat with complete enumeration to establish Invalid.


## Revision 184 — U1-F terminal arbitration and cleanup evidence

Hand off only a redacted candidate without live input borrows or digest state; confirm actual cleanup before final selection. A conclusive byte defect is a candidate, not an exception to terminal cancellation. If cancellation wins, it is not a caller-visible Invalid. Do not enter the sink or retry member observation during cleanup.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [main.contract.md](main.contract.md) · [manifest.contract.md](../../../crates/samueldb-archive-format/src/ap1/manifest.contract.md) · [reservation.contract.md](../../../crates/samueldb-resource/src/reservation.contract.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-C1039710DA8800E35F86-R184-01.** The reader MUST keep candidate facts distinct from the settled result and provide exact source cleanup disposition before handoff.

**TEST-C1039710DA8800E35F86-R184-01 (NotRun; verifies REQ-C1039710DA8800E35F86-R184-01).** T-03: observe the selected wrong tag then accept cancellation before selection; no published Invalid, zero object opens, and confirmed cleanup.


## Revision 185 — U1-F ordered handoff and qualification evidence join

For qualification only, associate each bounded observation with the admitted original fixture and independently supplied role, grant, and schedule identifiers. A golden-byte digest cannot serve as that identity: two runs over the same bytes may exercise different branches and therefore require distinct observations. No product-visible instrumentation, partition of source authority, or mutable fixture-identity input derived from an archive field.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [main.contract.md](main.contract.md).

**REQ-C1039710DA8800E35F86-R185-01.** The reader handoff MUST retain case identity through observation so grant or binding variants sharing bytes cannot be credited one from the other.

**TEST-C1039710DA8800E35F86-R185-01 (NotRun; verifies REQ-C1039710DA8800E35F86-R185-01).** EJ-04: compare P-03 and P-07 with identical malformed bytes; only independently observed prior grant denial qualifies the latter.
