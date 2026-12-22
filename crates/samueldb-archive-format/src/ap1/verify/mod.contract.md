---
document_id: "SDB-DOC-927F668CBF570F542EF9"
title: "Contract: crates/samueldb-archive-format/src/ap1/verify/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 173
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-archive-format/src/ap1/verify/mod.rs"
contract_level: 4
design_path: "crates/samueldb-archive-format/src/ap1/verify/mod.contract.md"
implementation_path: "crates/samueldb-archive-format/src/ap1/verify/mod.rs"
parent_contract: "docs/implementation/crates/archive-format.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-927F668CBF570F542EF9-R153-01","REQ-927F668CBF570F542EF9-R153-02","REQ-927F668CBF570F542EF9-R167-01","REQ-927F668CBF570F542EF9-R173-01"]
test_ids: ["TEST-927F668CBF570F542EF9-CA0B7888D9","TEST-927F668CBF570F542EF9-9F9797D6C9","TEST-927F668CBF570F542EF9-R153-01","TEST-927F668CBF570F542EF9-R153-02","TEST-927F668CBF570F542EF9-R167-01","TEST-927F668CBF570F542EF9-R173-01"]
referenced_requirement_ids: []
prior_document_sha256: "3a7e360bfc145401118b660808e0447ce32bd1cb6f1e650b643eb483e9c74036"
source_revision: "Rev145"
coverage_status: "R173 AP1 structural verification and closed-scope evidence; exact wire/build registry held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1f4e6ec18bc20f2cd05cf17546cd2ad7146bbe8c7f5bee7ff0cde64f76ece108"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-927F668CBF570F542EF9-9F9797D6C9"],"verification":["TEST-927F668CBF570F542EF9-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-927F668CBF570F542EF9-R153-01","test":"TEST-927F668CBF570F542EF9-R153-01","status":"NotRun"},{"requirement":"REQ-927F668CBF570F542EF9-R153-02","test":"TEST-927F668CBF570F542EF9-R153-02","status":"NotRun"},{"requirement":"REQ-927F668CBF570F542EF9-R167-01","test":"TEST-927F668CBF570F542EF9-R167-01","status":"NotRun"},{"requirement":"REQ-927F668CBF570F542EF9-R173-01","test":"TEST-927F668CBF570F542EF9-R173-01","status":"NotRun"}]
---

# Contract: crates/samueldb-archive-format/src/ap1/verify/mod.rs

**Revision 016 · proposed Safe Rust source, not implemented.** Owner: archive-format. [Crate design](../../../../../docs/implementation/crates/archive-format.md) and [Safe Rust policy](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Interface and authority
verify without importing.

## Behavior and failure contract
Build independent status fields from resolved structural, signature and logical coverage evidence; never convert unknown revocation freshness or construction success to imported equivalence.

## Required verification
Valid transport bytes with missing qualified signature are structural only; no credential or record leakage in verdict. Do not return success on an unsupported mode or when evidence is missing.

## AP1 verdict composition and lifecycle façades (R082)

Resolve structural, trust, freshness and logical-coverage evidence independently before creating the report. A correct signature over bytes with an invalid required member is still not valid verification. A complete logical result cannot assert imported equivalence, which needs a destination authority proof not available here.

## Implementation handoff R087

[Build order and qualification evidence](../../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AP1 verifier accepts authorized artifact identity, bounded manifest/member source and complete coverage state under AP1. Establish exact structural closure first, then return qualified format verdict independently of adoption, restore, governance or recovered writer authority. Drop scratch on failures without rewriting archives. Fixture complete AP1 cannot be reported as verified D1C history merely because source store identifiers appear familiar.

## Paired interface R090 · B09

[Integration rule B09](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b09) · [Counterpart](../../../../../crates/samueldb-archive-format/src/ap1/member.contract.md).

B09 consumer of archive-format/src/ap1/member: compose manifest requirements and MemberVerification only under expected AP1 scope, then report structure/provenance/logical coverage independently. A failed or unauthorized required member yields partial evidence, never implicit import/adoption. Keep temporary verifier state bounded and drain read-only sources on failure. Fixture wrong-role hash-correct member cannot produce full AP1 coverage even when file count matches.

## Implementation acceptance R095-STORAGE-20

[Evidence protocol and card register](../../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate VERDICT-LAYERS: construct two identical byte sources with different independent provenance evidence; structural result same, provenance verdict appropriately different. Run complete structural coverage with out-of-scope requested logical population and refuse broader logical equivalence. Exhausted budget stays incomplete, never success. Drain read-only verification state without creating a backup artifact or exposing imported records.

## End-to-end schedule R099-S07-2

[Implementation schedule S07](../../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s07) · [Step 1](../../../../../crates/samueldb-archive-format/src/ap1/mod.contract.md#end-to-end-schedule-r099-s07-1) · [Step 3](../../../../../crates/samueldb-archive-format/src/error.contract.md#end-to-end-schedule-r099-s07-3). Documentary acceptance only; not executed.

S07 verdict, phase 2: collect exact member and structural control evidence from supported AP1 while withholding independently required provenance proof; source remains read-only. Structural acceptance does not make provenance pass or logical imported equivalence. On unknown feature from dispatch, never mark member/provenance as completed; clean private coverage state without destination effects.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: qualified AP1 fixture traces member proof collection, structural result, independently supplied provenance and logical coverage separately under fixed read-only grant. Compare independently established expected phases for identical canonical bytes with and without trusted provenance. Reporting trusted equivalence from valid structure alone or importing on same count blocks sign-off. Drain verifier scratch with immutable source unchanged.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: compose bounded AP1 manifest, verified per-member roles and separately qualified provenance into explicit scope-limited phase verdicts for existing callers. No dependency on migration, import or rewind policy; destination reconciliation consumes results later. Incomplete coverage, unknown provenance or a negative role result blocks stronger claims and cannot dispatch B1/H1/F1 verification instead.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: complete structural verification returns structure separately from observed proven provenance and exact logical coverage. Absent external provenance or wrong-role required member blocks corresponding verdict, not grounds to normalize bytes or import. Drain bounded verifier scratch; the caller may reverify an authorized exact artifact with independent evidence, while only migration owns any future writable transfer.

## Master clause reconciliation R120 M39-089

[Pinned master clause M39-089](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2578-L2578) · [Reconciliation register](../../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-089). Reviewed-partial; design only, runtime NotRun.

An AP1 cross-version compatibility control must compare same authorized logical coverage under two independently admitted decoder versions, not merely verify one artifact with its writer's parser. Keep separate results for supported canonical data versus unfamiliar required features and known exact omissions. If one version cannot express required population or typed value, mark incompatible for that scope rather than reducing parity criteria or selecting another decoder automatically.

## Release qualification relevance R124

[Named release boundaries](../../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: AP1 logical verification releases separate structure, provenance and exact coverage findings only under authorized read-only input. Valid shape does not promote unproved provenance or expand the selected population; stopped state remains read-only evidence plus bounded failure. Requalify using exact manifest/member identities and separately trusted scope before any stronger AP1 claim; no migration or physical restore authority.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Dependency boundary: AP1 phase verifier uses encoding/types/resource/error plus bounded authorized facts from caller; no direct migration, backup, storage, WAL or recovery edge. Return structure/provenance/coverage distinctly for authorized consumer, never an import/publication result. Unsupported required semantics or absent independent proof leaves only eligible phase observations without fallback or destination effects.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet AP1-PHASES-SEPARATE, NotRun: verify same canonical authorized logical fixture twice, once with independent trusted provenance and once without; compare exact possible completed verification phases. Structure/byte digest may match while provenance remains unverified, and neither has import or B1 restore authority. Reviewer retains independent scope/provenance inputs and no-mutation trace; differing data population expectation separately blocks logical equivalence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L28: literal candidate | Review context |
| Ownership | L5: Interface and authority | Review section |
| Does not own | L5: Interface and authority | Review section |
| Requirements | L8: Behavior and failure contract | Review section |
| Invariants | L9: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L5: Interface and authority | Review section |
| Behaviour | L8: Behavior and failure contract | Review section |
| Integration | L18: Implementation handoff R087 | Review section |
| Concurrency | L22: literal candidate | Review context |
| Scalability | L22: literal candidate | Review context |
| Determinism | L46: literal candidate | Review context |
| Resource safety | L34: literal candidate | Review context |
| Security | L22: literal candidate | Review context |
| Errors | L8: Behavior and failure contract | Review section |
| Recovery | L54: Failure decisions R114 | Review section |
| Serialization | L1: Contract: crates/samueldb-archive-format/src/ap1/verify/mod.rs | Review section |
| Compatibility | L66: Release qualification relevance R124 | Review section |
| Observability | L42: Implementation sign-off evidence R105 | Review section |
| Testing | L11: Required verification | Review section |
| Acceptance criteria | L30: Implementation acceptance R095-STORAGE-20 | Review section |
| Traceability | L9: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-927F668CBF570F542EF9-CA0B7888D9 | 42 | evidence_group |
| TEST-927F668CBF570F542EF9-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/archive-format.md](../../../../../docs/implementation/crates/archive-format.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R087; L23: AP1 verifier accepts authorized artifact identity, bounded manifest/member source and complete coverage state under AP1. Establish exact structural closure first, then return qualified format verdict independently of adoption, restore, governance or recovered writer authority. Drop scratch on failures without rewriting archives. Fixture complete AP1 cannot be reported as verified D1C history merely because source store identifiers appear familiar. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R126; L77: Dependency boundary: AP1 phase verifier uses encoding/types/resource/error plus bounded authorized facts from caller; no direct migration, backup, storage, WAL or recovery edge. Return structure/provenance/coverage distinctly for authorized consumer, never an import/publication result. Unsupported required semantics or absent independent proof leaves only eligible phase observations without fallback or destination effects.; existing IDs TEST-927F668CBF570F542EF9-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R114; L59: Failure decision: complete structural verification returns structure separately from observed proven provenance and exact logical coverage. Absent external provenance or wrong-role required member blocks corresponding verdict, not grounds to normalize bytes or import. Drain bounded verifier scratch; the caller may reverify an authorized exact artifact with independent evidence, while only migration owns any future writable transfer. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R132; L83: Worksheet AP1-PHASES-SEPARATE, NotRun: verify same canonical authorized logical fixture twice, once with independent trusted provenance and once without; compare exact possible completed verification phases. Structure/byte digest may match while provenance remains unverified, and neither has import or B1 restore authority. Reviewer retains independent scope/provenance inputs and no-mutation trace; differing data population expectation separately blocks logical equivalence.; existing IDs TEST-927F668CBF570F542EF9-9F9797D6C9 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized read-only AP1 identity and complete candidate proof -> independent structural, provenance and logical coverage verdict fields.

Controlling and related design paths: [archive-format.md](../../../../../docs/implementation/crates/archive-format.md) · [coverage.contract.md](coverage.contract.md) · [member.contract.md](../member.contract.md).

### Normative behaviour and paired acceptance

**REQ-927F668CBF570F542EF9-R153-01.** The verifier MUST retain indeterminate trust where revocation evidence is unavailable even when signature bytes verify.

**TEST-927F668CBF570F542EF9-R153-01 (NotRun; verifies REQ-927F668CBF570F542EF9-R153-01).** NotRun: Supply structurally valid signed artifact whose revocation freshness witness is absent; require independent structural success and unresolved trust.

**REQ-927F668CBF570F542EF9-R153-02.** Verification MUST preserve independent coverage failure when provenance is valid but a required scoped occurrence is not observed.

**TEST-927F668CBF570F542EF9-R153-02 (NotRun; verifies REQ-927F668CBF570F542EF9-R153-02).** NotRun: Use independently authenticated AP1 manifest with omitted terminal occurrence; verify no trusted equivalence or publication claim.

### Applicability and remaining decisions

This facade combines evidence, not authentication authority, ingestion authorization or physical restore.

**Open before D4:** Oracle and exact result types remain implementation requirements.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Design-only existing AP1 logical verification boundary. The verifier MUST keep structural, source trust, freshness and logical coverage evidence separate; pass of one does not fill an unavailable dimension. No compatibility/profile extension, runtime activation or format change.

Controlling design references: [25-independent-archive-reader.md](../../../../../docs/implementation/25-independent-archive-reader.md) · [archive-format.md](../../../../../docs/implementation/crates/archive-format.md) · [27-portability-conformance-and-vectors.md](../../../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-927F668CBF570F542EF9-R167-01.** The verifier MUST keep structural, source trust, freshness and logical coverage evidence separate; pass of one does not fill an unavailable dimension.

**TEST-927F668CBF570F542EF9-R167-01 (NotRun; verifies REQ-927F668CBF570F542EF9-R167-01).** Well-formed bundle with exact declared membership and separately authorized trust, but no required current offline status witness: report available structural/logical facts without claiming current source freshness.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 173 — Portable archive structural verification

Read-only portable logical design only. Compare exact selected AP1 identity, never reclassify physical B1/H1/ID1/F1/WAL. No new registry assignments, algorithms, native paths, export/import authority, code, build graph or runtime qualification.

Controlling design references: [25-independent-archive-reader.md](../../../../../docs/implementation/25-independent-archive-reader.md) · [manifest.contract.md](../manifest.contract.md) · [member.contract.md](../member.contract.md) · [coverage.contract.md](coverage.contract.md) · [mod.contract.md](../mod.contract.md) · [error.contract.md](../../error.contract.md).

**REQ-927F668CBF570F542EF9-R173-01.** AP1 verification MUST compose only the manifest selected by the exact external registry/profile/cut/source identity and terminal extent, matching exact complete CoverageReport and independent authorized provenance/freshness context. Keep structural verification, logical scope-specific coverage, external provenance and freshness as separate verdict components with distinct verified/refused/not-checked outcomes. Scope-qualified structural and logical observations do not prove asserted export completeness against original store, import equivalence, policy freshness or writer authority.

**TEST-927F668CBF570F542EF9-R173-01 (NotRun; verifies REQ-927F668CBF570F542EF9-R173-01).** NotRun: Same exact structurally closed authorized snapshot bytes verified twice as parameterized inputs: one has admitted matching independent origin evidence and no freshness, second has otherwise valid origin evidence for different immutable cut. Structural/logical observations agree; only first reports scoped provenance, neither freshness or import authority.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
