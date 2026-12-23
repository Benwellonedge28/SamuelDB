---
document_id: "SDB-DOC-2713A3667824DB071B41"
title: "Contract: crates/samueldb-archive-format/src/ap1/verify/coverage.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 14
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-archive-format/src/ap1/verify/coverage.rs"
contract_level: 4
design_path: "crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md"
implementation_path: "crates/samueldb-archive-format/src/ap1/verify/coverage.rs"
parent_contract: "docs/implementation/crates/archive-format.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2713A3667824DB071B41-R152-01","REQ-2713A3667824DB071B41-R152-02","REQ-2713A3667824DB071B41-R165-01","REQ-2713A3667824DB071B41-R167-01","REQ-2713A3667824DB071B41-R173-01","REQ-2713A3667824DB071B41-R174-01","REQ-2713A3667824DB071B41-R175-01","REQ-2713A3667824DB071B41-R176-01","REQ-2713A3667824DB071B41-R183-01","REQ-2713A3667824DB071B41-R193-01","REQ-2713A3667824DB071B41-R194-01","REQ-2713A3667824DB071B41-R196-01","REQ-2713A3667824DB071B41-R197-01"]
test_ids: ["TEST-2713A3667824DB071B41-1FF35D9FB2","TEST-2713A3667824DB071B41-00C5592024","TEST-2713A3667824DB071B41-R152-01","TEST-2713A3667824DB071B41-R152-02","TEST-2713A3667824DB071B41-R165-01","TEST-2713A3667824DB071B41-R167-01","TEST-2713A3667824DB071B41-R173-01","TEST-2713A3667824DB071B41-R174-01","TEST-2713A3667824DB071B41-R175-01","TEST-2713A3667824DB071B41-R176-01","TEST-2713A3667824DB071B41-R183-01","TEST-2713A3667824DB071B41-R193-01","TEST-2713A3667824DB071B41-R194-01","TEST-2713A3667824DB071B41-R196-01","TEST-2713A3667824DB071B41-R197-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "b25f082ee22196915889a799c9ab200a50c5890759350e5ee9178fd147bbc1b8"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "76e89fa17a1ff47a030e9c5ae1d099014d01eebcb8955cf7890795ebba4ff174"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-2713A3667824DB071B41-00C5592024"],"verification":["TEST-2713A3667824DB071B41-00C5592024"]}}
paired_requirement_tests: [{"requirement":"REQ-2713A3667824DB071B41-R152-01","test":"TEST-2713A3667824DB071B41-R152-01","status":"NotRun"},{"requirement":"REQ-2713A3667824DB071B41-R152-02","test":"TEST-2713A3667824DB071B41-R152-02","status":"NotRun"},{"requirement":"REQ-2713A3667824DB071B41-R165-01","test":"TEST-2713A3667824DB071B41-R165-01","status":"NotRun"},{"requirement":"REQ-2713A3667824DB071B41-R167-01","test":"TEST-2713A3667824DB071B41-R167-01","status":"NotRun"},{"requirement":"REQ-2713A3667824DB071B41-R173-01","test":"TEST-2713A3667824DB071B41-R173-01","status":"NotRun"},{"requirement":"REQ-2713A3667824DB071B41-R174-01","test":"TEST-2713A3667824DB071B41-R174-01","status":"NotRun"},{"requirement":"REQ-2713A3667824DB071B41-R175-01","test":"TEST-2713A3667824DB071B41-R175-01","status":"NotRun"},{"requirement":"REQ-2713A3667824DB071B41-R176-01","test":"TEST-2713A3667824DB071B41-R176-01","status":"NotRun"},{"requirement":"REQ-2713A3667824DB071B41-R183-01","test":"TEST-2713A3667824DB071B41-R183-01","status":"NotRun"},{"requirement":"REQ-2713A3667824DB071B41-R193-01","test":"TEST-2713A3667824DB071B41-R193-01","status":"NotRun"},{"requirement":"REQ-2713A3667824DB071B41-R194-01","test":"TEST-2713A3667824DB071B41-R194-01","status":"NotRun"},{"requirement":"REQ-2713A3667824DB071B41-R196-01","test":"TEST-2713A3667824DB071B41-R196-01","status":"NotRun"},{"requirement":"REQ-2713A3667824DB071B41-R197-01","test":"TEST-2713A3667824DB071B41-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Public AP1 exact registered literal/member schemas, container, logical root and authority coverage remain unresolved. Private U1-F is not this crate activation."}
r194_review: {"disposition":"U1-F narrow design candidate — approval pending; no runtime qualification","remaining_gate":"Public AP1 logical inventory and typed proof remain held; this document reference earns no source credit."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified."}
approved_design_scopes: ["AP1-S1: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-archive-format/src/ap1/verify/coverage.rs

**Revision 016 · proposed Safe Rust source, not implemented.** Owner: archive-format. [Crate design](../../../../../docs/implementation/crates/archive-format.md) and [Safe Rust policy](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Interface and authority
declared cut to CoverageReport.

## Behavior and failure contract
Compare canonical AP1 roots, scoped interval closure and authorized receipt coverage from verified member streams; preserve omissions and original coordinates.

## Required verification
A missing interval prevents strict logical result; snapshot-only result cannot claim history. Do not return success on an unsupported mode or when evidence is missing.

## AP1 verdict composition and lifecycle façades (R082)

Compare claims within each declared scope and ordinal/coordinate domain, rejecting holes or overlaps that invalidate the relevant interval. Contiguous endpoints in different source histories cannot jointly satisfy coverage. A snapshot member verifies only its named cut; never extend a verified history or receipt interval by assuming omitted segments were empty.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M13-010](../../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m13-010), [M12-024](../../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-024).

AP1 verify the full role/member identity coverage for the qualified archive contract before declaring it structurally complete, independently of backup or replay authority. A duplicate or wrong-role member does not fill a missing role even if bytes match. AP1 manifest and validation must not interpret B1/H1 files as AP1 or add WAL history semantics to AP1 merely through archive names.

## Implementation handoff R085

[Build order and qualification evidence](../../../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input parsed AP1 manifest and verified streaming member evidence; output AP1 coverage verdict only. Build a bounded required-member inventory, join on exact identity and role, then check end completion and deny duplicate or missing evidence; discard private tables on any failed acceptance. Valid complete AP1 coverage does not qualify B1/H1 replay. One extra valid member cannot replace one missing role by count.

## Paired interface R089 · S10

[Integration rule S10](../../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s10) · [Counterpart](../../../../../crates/samueldb-archive-format/src/ap1/manifest.contract.md).

S10 consumer of archive-format/src/ap1/manifest: match observed independently checked members to each exact declared requirement and verify complete stream exhaustion. No extra or wrong-role member can satisfy a missing role by count; unexplained absence yields incomplete coverage, with private table resources returned. Fixture duplicate member plus missing targeted role fails even when lengths, total count and local hashes are all plausible; this is AP1 only, not B1/H1.

## Implementation acceptance R094-STORAGE-25

[Evidence protocol and card register](../../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate AP1-COMPLETE-ORACLE: join exact expected AP1 manifest occurrence and verified role/identity, then check terminal extent and preserve independent structural/provenance/logical verdicts. Fixture complete AP1 shape, valid bytes and missing provenance evidence: structure may succeed but no trusted equivalence or restore. Trailing required-member truncation fails coverage; release per-member scratch and leave read-only source untouched.

## End-to-end schedule R098-S07-3

[Implementation schedule S07](../../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#s07) · [Step 1](../../../../../crates/samueldb-archive-format/src/ap1/manifest.contract.md#end-to-end-schedule-r098-s07-1) · [Step 2](../../../../../crates/samueldb-archive-format/src/ap1/member.contract.md#end-to-end-schedule-r098-s07-2). Documentary acceptance only; not executed.

S07 AP1 verdict, phase 3: compare expected exact approved required set to actually verified occurrences. Role B omission fails coverage despite correct count/size; positive control all members with absent independent provenance can pass structure without trusted equivalence or import. Return phase-specific safe verdict, drain verifier loans, and preserve read-only scope; no F1/B1/H1 recovery inference.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: test the AP1 coverage verifier under a bounded read-only grant with independent expected member/role multiset and separate scope authority. Give duplicate accepted member so count matches but required role missing; error must preserve distinct structural/provenance/logical coverage phases and no archive equivalence or physical restore. Control matching structure without independent trust stays unverified for provenance; private scratch drains regardless of verdict.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: consume AP1 exact manifest inventory and verified per-member evidence plus separate scoped provenance, then return independently labelled structural/provenance/coverage facts under checked resource bounds. Do not make migration an import dependency or imply installed equivalence; destination authority consumes verdict later. Missing exact role, closure or independent expected trust cannot be inferred from byte counts, read loops or equal digests of wrong-role members.

## Failure decisions R112

[Design review rules](../../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Failure-decision sheet: Complete AP1 structure/role coverage with independently proven scoped provenance returns those verification facts only to authorized caller. Wrong-role/missing member or absent independent trust marks affected phase failed or unverified, never trusted equivalence despite matching count/digest. Verifier drains read-only scratch and has no write, import, physical restore, or live authority; destination owner separately authorizes any use.

## Master clause reconciliation R120 M13-011

[Pinned master clause M13-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L684-L684) · [Reconciliation register](../../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m13-011). Reviewed-partial; design only, runtime NotRun.

For logical AP1 archival evidence, distinguish declared intentionally omitted populations and undisclosed/missing required populations. Exact checked role/member set supports only the authorized archival scope and cut it captures; absence of archival evidence is not absence of original data. Compare reported omissions and closure to intended scope before any archive completeness claim. This is logical archival only, not B1/H1 or backing-store retirement proof.

## Release qualification relevance R123

[Named release boundaries](../../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: AP1 exact structural set coverage uses matched manifest/member evidence; independently authorized provenance and logical population coverage remain distinct outputs. Missing trust or required role blocks corresponding claim rather than picking an older scope or using count parity. Requalify with complete admitted exact member evidence and independent trust before promoting the verifier verdict; no data import or physical restore authority.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: compose exact sibling AP1 member/manifest proofs and separately qualified caller input through approved resource/types semantics. No direct backup/recovery/migration imports, and logical coverage cannot claim durable installed state, exact physical backup or destination permissions. Missing required role, mismatched proven domain or incomplete provenance retains limited verdict only; no authority upgrade from member count.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet AP1-REQUIRED-SET, NotRun: exact approved expected set contains unique named member requirements; fault shows correct gross count with one duplicate and one missing role, and valid control matches each occurrence. Independently enumerate expected coverage and omitted permissions before tool invocation. Reviewer compares phase verdict and bounded scratch release, with no trusted coverage inferred from digest, structural count, wrong occurrence or untrusted source.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L16: literal candidate | Review context |
| Ownership | L5: Interface and authority | Review section |
| Does not own | L5: Interface and authority | Review section |
| Requirements | L8: Behavior and failure contract | Review section |
| Invariants | L16: literal candidate | Review context |
| Dependencies | L54: Build prerequisites and handoff R108 | Review section |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Interface and authority | Review section |
| Behaviour | L8: Behavior and failure contract | Review section |
| Integration | L24: Implementation handoff R085 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L28: literal candidate | Review context |
| Determinism | L9: literal candidate | Review context |
| Resource safety | L58: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | L8: Behavior and failure contract | Review section |
| Recovery | L60: Failure decisions R112 | Review section |
| Serialization | L1: Contract: crates/samueldb-archive-format/src/ap1/verify/coverage.rs | Review section |
| Compatibility | L72: Release qualification relevance R123 | Review section |
| Observability | L48: Implementation sign-off evidence R103 | Review section |
| Testing | L11: Required verification | Review section |
| Acceptance criteria | L36: Implementation acceptance R094-STORAGE-25 | Review section |
| Traceability | L1: Contract: crates/samueldb-archive-format/src/ap1/verify/coverage.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-2713A3667824DB071B41-1FF35D9FB2 | 48 | evidence_group |
| TEST-2713A3667824DB071B41-00C5592024 | 84 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/archive-format.md](../../../../../docs/implementation/crates/archive-format.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L25–30, Implementation handoff R085; L29: Input parsed AP1 manifest and verified streaming member evidence; output AP1 coverage verdict only. Build a bounded required-member inventory, join on exact identity and role, then check end completion and deny duplicate or missing evidence; discard private tables on any failed acceptance. Valid complete AP1 coverage does not qualify B1/H1 replay. One extra valid member cannot replace one missing role by count. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L79–84, Dependency and authority boundary R127; L83: Dependency and authority boundary: compose exact sibling AP1 member/manifest proofs and separately qualified caller input through approved resource/types semantics. No direct backup/recovery/migration imports, and logical coverage cannot claim durable installed state, exact physical backup or destination permissions. Missing required role, mismatched proven domain or incomplete provenance retains limited verdict only; no authority upgrade from member count.; existing IDs TEST-2713A3667824DB071B41-00C5592024 | Review applicability and completeness |
| Failure/recovery | L61–66, Failure decisions R112; L65: Failure-decision sheet: Complete AP1 structure/role coverage with independently proven scoped provenance returns those verification facts only to authorized caller. Wrong-role/missing member or absent independent trust marks affected phase failed or unverified, never trusted equivalence despite matching count/digest. Verifier drains read-only scratch and has no write, import, physical restore, or live authority; destination owner separately authorizes any use. | Review applicability and completeness |
| Acceptance evidence | L85–91, Implementation evidence packet R132; L89: Worksheet AP1-REQUIRED-SET, NotRun: exact approved expected set contains unique named member requirements; fault shows correct gross count with one duplicate and one missing role, and valid control matches each occurrence. Independently enumerate expected coverage and omitted permissions before tool invocation. Reviewer compares phase verdict and bounded scratch release, with no trusted coverage inferred from digest, structural count, wrong occurrence or untrusted source.; existing IDs TEST-2713A3667824DB071B41-00C5592024 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Join exact declared AP1 required occurrence identities and independently checked member observations, including interval domain and terminal extent, into typed structural/provenance/logical coverage without granting import or restore rights.

Related controlling paths: [manifest.contract.md](../manifest.contract.md) · [member.contract.md](../member.contract.md) · [25-independent-archive-reader.md](../../../../../docs/implementation/25-independent-archive-reader.md) · [archive-format.md](../../../../../docs/implementation/crates/archive-format.md).


**REQ-2713A3667824DB071B41-R152-01.** Coverage MUST refuse substitution of an otherwise verified observation whose declared scope or receipt coordinate domain differs; equality of the member digest and ordinal alone MUST NOT close an interval.

**TEST-2713A3667824DB071B41-R152-01 (NotRun; verifies REQ-2713A3667824DB071B41-R152-01).** NotRun: provide one receipt interval from scope beta with byte-identical member digest and ordinal to the missing scope-alpha interval; alpha coverage remains incomplete and temporary verification resources are returned.

**REQ-2713A3667824DB071B41-R152-02.** Coverage MUST preserve the distinction between verified snapshot extent and independently verified history extent, including when both share the same terminal coordinate.

**TEST-2713A3667824DB071B41-R152-02 (NotRun; verifies REQ-2713A3667824DB071B41-R152-02).** NotRun: pass a verified snapshot cut at coordinate 31 and declared historical coverage through 31 whose initial history member is absent; snapshot verdict remains cut-scoped, history completeness is denied and no physical replay eligibility emitted.

**Applicability:** AP1 structural verification owns no B1/H1/P1 recovery, ingestion grant, storage writer or semantic migration mapping.

**Open before D4:** Binary member schema and implementation oracle results must come from the already scoped AP1 format authorities; this clarification adds no encoding or feature approval.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only existing owner reconciliation. Coverage MUST distinguish validated listed members from externally expected cut membership; if required expectation is absent, report structurally inspectable only, never recommend writable recovery. No profile activation, writer promotion, byte/registry or provider qualification change.

Controlling design references: [79-d1c-restore-and-promotion.md](../../../../../docs/implementation/79-d1c-restore-and-promotion.md) · [409-r067-restore-governance-barrier.md](../../../../../docs/implementation/409-r067-restore-governance-barrier.md).

**REQ-2713A3667824DB071B41-R165-01.** Coverage MUST distinguish validated listed members from externally expected cut membership; if required expectation is absent, report structurally inspectable only, never recommend writable recovery.

**TEST-2713A3667824DB071B41-R165-01 (NotRun; verifies REQ-2713A3667824DB071B41-R165-01).** A self-consistent package lists member A while separately admitted cut requires A and B. Return incomplete coverage with no target publication; adding only a receipt label does not pass.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Design-only existing AP1 logical verification boundary. Coverage MUST bind explicit expected omissions, projection and source cut separately; an internally complete restricted projection is not evidence of an unrestricted source. No compatibility/profile extension, runtime activation or format change.

Controlling design references: [25-independent-archive-reader.md](../../../../../docs/implementation/25-independent-archive-reader.md) · [archive-format.md](../../../../../docs/implementation/crates/archive-format.md) · [27-portability-conformance-and-vectors.md](../../../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-2713A3667824DB071B41-R167-01.** Coverage MUST bind explicit expected omissions, projection and source cut separately; an internally complete restricted projection is not evidence of an unrestricted source.

**TEST-2713A3667824DB071B41-R167-01 (NotRun; verifies REQ-2713A3667824DB071B41-R167-01).** Archive contains every declared projected row and notes omission of region B. Expectations scope A+B must not pass; explicit expectation scope A may qualify only A with omission carried.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 173 — Portable archive structural verification

Read-only portable logical design only. Compare exact selected AP1 identity, never reclassify physical B1/H1/ID1/F1/WAL. No new registry assignments, algorithms, native paths, export/import authority, code, build graph or runtime qualification.

Controlling design references: [25-independent-archive-reader.md](../../../../../docs/implementation/25-independent-archive-reader.md) · [manifest.contract.md](../manifest.contract.md) · [member.contract.md](../member.contract.md) · [mod.contract.md](mod.contract.md) · [mod.contract.md](../mod.contract.md).

**REQ-2713A3667824DB071B41-R173-01.** Coverage MUST verify a bounded ordered bijection between declared required occurrence descriptors and observed independently checked exact occurrence evidence, bound to one immutable source and selected manifest/profile/cut/scope. Check extent start/end with checked arithmetic, preserve exact ordinal/role/identity even if bytes repeat, reject missing/duplicate/reordered/swapped, overlap or unowned trailing bytes; exact terminal exhaustion requires selected enclosing bound, not provider EOF claim alone. Logical verification MUST preserve typed positions/domain, declared omissions and authorized per-scope intervals; do not merge contiguous-looking intervals across distinct scopes or infer missing interval empty.

**TEST-2713A3667824DB071B41-R173-01 (NotRun; verifies REQ-2713A3667824DB071B41-R173-01).** NotRun: Expected two ordered occurrences A at [0,4), B at [4,9) under object section bound 9. Swap them, duplicate A, set actual B end 8, or append a byte at end: all block structural closure. Alternate full structure with B in a different source history keeps structural outcome valid if declared exactly but fails request for combined logical interval.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 174 — Unsigned AP1 structural draft U1

### Closed-world result for U1

Independently supplied expected scope and ordered logical roles are required even for empty candidate archives. The exact source inventory is one `manifest.cv1` plus the unique object names derived from matched descriptors; the abstract directory nodes are not members. Compare raw byte names without normalization or aliases. A signed or protected capability request is Unsupported; a signature member in a pre-admitted unsigned U1 inventory also forces refusal (Unsupported for the explicitly present signed artifact, no probing its contents). Reject duplicate enumerated names, wrong type, missing or extra member only after a complete immutable admitted enumeration proves that fact. Require each exact role once, every stored object once, frame/digest/length checks and known EOF. A complete negative conformance result may retain the first established failing phase. Process policy/profile, inventory/canonical manifest/mode/role closure, then member verification in descriptor order; within a member first conclusively observed framing/extent failure controls, then completed digest comparison. If interruption happens before a definitive verdict, no structural success or claim of unseen corruption; release all resources. Successful output is `StructurallyValidUnauthenticated` with the U1 scope only, reported separately from verdict delivery. It is not runtime read authority, authentication, freshness, logical equivalence, native B1/H1 evidence, or restore. Do not emit source payloads, original paths, or raw scope and digest when rendering default diagnostics.

Controlling design references: [25-independent-archive-reader.md](../../../../../docs/implementation/25-independent-archive-reader.md) · [manifest.contract.md](../manifest.contract.md) · [member.contract.md](../member.contract.md) · [27-portability-conformance-and-vectors.md](../../../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-2713A3667824DB071B41-R174-01.** U1 MUST require complete exact directory and descriptor participation before returning unauthenticated structural evidence; it MUST preserve interruption as indeterminate where closure is not observed.

**TEST-2713A3667824DB071B41-R174-01 (NotRun; verifies REQ-2713A3667824DB071B41-R174-01).** Compare two sources with identical observed prefixes: a fully enumerated source missing the golden object must fail Invalid; an interrupted listing before that decision is Indeterminate.


## Revision 175 — Immutable source admission for U1-F

Sealed U1-F sequence must reach exact enumeration closure after admitting per-entry work. A duplicate exact name is Invalid only when definitively observed, never erased by deduplication. Missing or extra names require complete observation where relevant to the claim; a scan cutoff cannot certify absence. The candidate coverage state contains only checked obligations and is discarded on refusal, not returned as an incomplete positive result.

Controlling design references: [reader.contract.md](../../../../../apps/samueldb-archive-verify/src/reader.contract.md) · [27-portability-conformance-and-vectors.md](../../../../../docs/implementation/27-portability-conformance-and-vectors.md) · [manifest.contract.md](../manifest.contract.md) · [member.contract.md](../member.contract.md).

**REQ-2713A3667824DB071B41-R175-01.** Coverage MUST require the exact complete granted inventory, preserve duplicates until rejection and withhold success whenever evidence is interrupted.

**TEST-2713A3667824DB071B41-R175-01 (NotRun; verifies REQ-2713A3667824DB071B41-R175-01).** For F-DUP use a valid first manifest and final duplicate. With full granted enumeration reject Invalid; cancel before seeing the duplicate and withhold validity without claiming observed duplication.


## Revision 176 — Real-source qualification boundary for U1-H

An enumerator must expose complete admitted original-sequence semantics, exact raw identities and supported regular types to the coverage owner. No dropped duplicates or unknown physical entries from normalization, merging or projection. Manifest and exact expected role comparison can then constrain opens, but never replace inventory evidence. Absent required members may be declared only after complete scope observation under the same generation. Success consumes obligations once, never inferred from number of members.

Controlling design references: [reader.contract.md](../../../../../apps/samueldb-archive-verify/src/reader.contract.md) · [member.contract.md](../member.contract.md) · [manifest.contract.md](../manifest.contract.md) · [27-portability-conformance-and-vectors.md](../../../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-2713A3667824DB071B41-R176-01.** Coverage MUST distinguish proved absence in a complete generation-bound listing from unknown absence in a stopped or mixed-generation listing.

**TEST-2713A3667824DB071B41-R176-01 (NotRun; verifies REQ-2713A3667824DB071B41-R176-01).** H2: compare a fully closed same-generation listing missing the expected object with the same prefix from an interrupted listing. Only the first can establish absence.


## Revision 183 — U1-F deterministic structural decision order

Retain the stricter existing complete-namespace rule. During incomplete inventory observation record duplicate, wrong-type, unusual-name and counts only in private bounded state. Do not prematurely settle namespace defects and never repair, normalize or deduplicate them. After complete admissible inventory, duplicate manifest or unexpected entry can support Invalid; independent expectation mismatch is a request refusal, not missing-member evidence. Exact manifest scope/roles and complete expected inventory precede any object open.

Controlling design references: [reader.contract.md](../../../../../apps/samueldb-archive-verify/src/reader.contract.md) · [manifest.contract.md](../manifest.contract.md) · [member.contract.md](../member.contract.md) · [27-portability-conformance-and-vectors.md](../../../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-2713A3667824DB071B41-R183-01.** Coverage MUST preserve multiplicity while withholding definitive namespace status until originally admitted enumeration completes.

**TEST-2713A3667824DB071B41-R183-01 (NotRun; verifies REQ-2713A3667824DB071B41-R183-01).** Provide duplicate specimen with exact complete inventory and a separate interrupted inventory. First Invalid, second Indeterminate; neither can silently project a two-member success.


## Revision 193 — Remaining source-companion contract reconciliation

Distinguish declared role membership, observed original namespace closure, and semantic logical coverage. A private U1 opaque member may satisfy a structural descriptor obligation once in its own exact role; it does not satisfy the typed logical record count or origin mapping. If enumeration stops before closure, maintain private observations but publish neither complete coverage nor missing/extra membership findings. A duplicate cannot be used twice in the expected-role set.

Controlling design references: [archive-format.md](../../../../../docs/implementation/crates/archive-format.md) · [25-independent-archive-reader.md](../../../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../../../docs/implementation/27-portability-conformance-and-vectors.md) · [member.contract.md](../member.contract.md).

**REQ-2713A3667824DB071B41-R193-01.** Coverage MUST match each expected role at most once under proved original inventory closure and MUST NOT interpret opaque structural members as typed logical coverage.

**TEST-2713A3667824DB071B41-R193-01 (NotRun; verifies REQ-2713A3667824DB071B41-R193-01).** Expected roles A and B: source reports two observations of the same A member, then enumeration is interrupted before closure. No B-present or B-missing result; neither structural complete nor logical-equal. After positively complete enumeration, expose only admitted namespace defect, not semantic equivalence.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Public AP1 exact registered literal/member schemas, container, logical root and authority coverage remain unresolved. Private U1-F is not this crate activation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

### Private structural role/namespace proof
After selected shape and capability admission compare exact independent scope and ordered roles with simultaneous EOF; mismatch well-formed scope/role Refused binding. Closed source unique slots; require one exact manifest slot, exactly one original slot per declared distinct digest name, then N≥1 and checked N−1 equals number of declared descriptors. Complete matching + unique inventory + count establishes bijection with no copied names, missing or extra. Empty exact role set permits exactly one manifest slot, never waives complete framing/closure and digest list validation. Denied enumeration cannot prove namespace defect. Private app reader uses same-source rescans, no public logical coverage/row provenance claim; archive-format not a dependency.

Controlling design references: [archive-format.md](../../../../../docs/implementation/crates/archive-format.md) · [reader.contract.md](../../../../../apps/samueldb-archive-verify/src/reader.contract.md) · [manifest.contract.md](../manifest.contract.md) · [member.contract.md](../member.contract.md) · [25-independent-archive-reader.md](../../../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-2713A3667824DB071B41-R194-01.** Private U1-F structural coverage MUST prove exact original namespace bijection and independent roles before object opens, never imply logical coverage or public authority.

**TEST-2713A3667824DB071B41-R194-01 (NotRun; verifies REQ-2713A3667824DB071B41-R194-01).** U-194-04/12: empty matched singleton manifest has no object opens; extra slot invalid after closure; duplicate observed before incomplete enumeration remains Indeterminate. NotRun.

**Design handoff disposition:** U1-F narrow design candidate — approval pending; no runtime qualification.

**Remaining gate:** Public AP1 logical inventory and typed proof remain held; this document reference earns no source credit..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 196 — Candidate design closure

For AP1-S1 compare independently expected scope/origin/cut/schema and companion role set (strict sorted unique scope/kind/ordinal) to complete selected declarations, simultaneous exact EOF; well-formed mismatch Refused binding. Then prove namespace bijection: complete enumeration one manifest.cv1 and exactly one regular matched name per distinct descriptor; no duplicate names/digests/roles, nonregular or signature entry. Match prefix objects/ + 64 lowercase hex derived nibble by nibble by bounded original slot lookup for each descriptor, no name copies. Require N≥1 and checked N−1 equals descriptor count after every unique lookup; exact namespace coverage. Empty exact role inventory permits singleton manifest; no semantic snapshot/row/receipt/history coverage assertion. Count/byte parity alone insufficient. Verify all required members in descriptor order before StructuralComplete. Grant/cancel stops leave private incomplete facts, no published partial coverage. No caller-updated expected inventory from file.

Controlling design references: [archive-format.md](../../../../../docs/implementation/crates/archive-format.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [25-independent-archive-reader.md](../../../../../docs/implementation/25-independent-archive-reader.md) · [manifest.contract.md](../manifest.contract.md) · [member.contract.md](../member.contract.md).

**REQ-2713A3667824DB071B41-R196-01.** AP1-S1 coverage MUST establish exact independent context/role and closed regular namespace bijection before objects, with positive structural coverage scope only.

**TEST-2713A3667824DB071B41-R196-01 (NotRun; verifies REQ-2713A3667824DB071B41-R196-01).** AS-04: expected companion ordinals [7,9] but source repeats digest for7 under alias or has signature file; no structural complete. Exact two distinct original slots plus manifest gives three unique entries; unknown enumeration/expected role stops. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): AP1-S1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [archive-format.md](../../../../../docs/implementation/crates/archive-format.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-2713A3667824DB071B41-R197-01.** Preserve exact approved role crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-2713A3667824DB071B41-R197-01 (NotRun; verifies REQ-2713A3667824DB071B41-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md membership and scope AP1-S1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Exact selected inert fixture implementation

**REQ-2713A3667824DB071B41-R235-FIXTURE-01.** First compare complete independently expected context/roles, closed regular namespace exact bijection and descriptors, then verify each exact original payload framing/digest, no partial result. Prior broader runtime and protected cryptographic activation remain held.

**TEST-2713A3667824DB071B41-R235-FIXTURE-01 (NotRun in design; verifies REQ-2713A3667824DB071B41-R235-FIXTURE-01).** Execute selected approved fixture positive and exact mismatch/coverage/scope controls, check charged cleanup and no partial result. Actual selected graph and runtime evidence recorded separately.
