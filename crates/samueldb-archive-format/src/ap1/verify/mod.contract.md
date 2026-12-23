---
document_id: "SDB-DOC-927F668CBF570F542EF9"
title: "Contract: crates/samueldb-archive-format/src/ap1/verify/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 235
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
requirement_ids: ["REQ-927F668CBF570F542EF9-R153-01","REQ-927F668CBF570F542EF9-R153-02","REQ-927F668CBF570F542EF9-R167-01","REQ-927F668CBF570F542EF9-R173-01","REQ-927F668CBF570F542EF9-R193-01","REQ-927F668CBF570F542EF9-R196-01","REQ-927F668CBF570F542EF9-R196-02","REQ-927F668CBF570F542EF9-R197-01"]
test_ids: ["TEST-927F668CBF570F542EF9-CA0B7888D9","TEST-927F668CBF570F542EF9-9F9797D6C9","TEST-927F668CBF570F542EF9-R153-01","TEST-927F668CBF570F542EF9-R153-02","TEST-927F668CBF570F542EF9-R167-01","TEST-927F668CBF570F542EF9-R173-01","TEST-927F668CBF570F542EF9-R193-01","TEST-927F668CBF570F542EF9-R196-01","TEST-927F668CBF570F542EF9-R196-02","TEST-927F668CBF570F542EF9-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "3a7e360bfc145401118b660808e0447ce32bd1cb6f1e650b643eb483e9c74036"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "977e816e3c5f87a2bce4fa1841518f0539ff19a3b99ebb1751483b5177a62b21"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-927F668CBF570F542EF9-9F9797D6C9"],"verification":["TEST-927F668CBF570F542EF9-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-927F668CBF570F542EF9-R153-01","test":"TEST-927F668CBF570F542EF9-R153-01","status":"NotRun"},{"requirement":"REQ-927F668CBF570F542EF9-R153-02","test":"TEST-927F668CBF570F542EF9-R153-02","status":"NotRun"},{"requirement":"REQ-927F668CBF570F542EF9-R167-01","test":"TEST-927F668CBF570F542EF9-R167-01","status":"NotRun"},{"requirement":"REQ-927F668CBF570F542EF9-R173-01","test":"TEST-927F668CBF570F542EF9-R173-01","status":"NotRun"},{"requirement":"REQ-927F668CBF570F542EF9-R193-01","test":"TEST-927F668CBF570F542EF9-R193-01","status":"NotRun"},{"requirement":"REQ-927F668CBF570F542EF9-R196-01","test":"TEST-927F668CBF570F542EF9-R196-01","status":"NotRun"},{"requirement":"REQ-927F668CBF570F542EF9-R196-02","test":"TEST-927F668CBF570F542EF9-R196-02","status":"NotRun"},{"requirement":"REQ-927F668CBF570F542EF9-R197-01","test":"TEST-927F668CBF570F542EF9-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Public AP1 exact registered literal/member schemas, container, logical root and authority coverage remain unresolved. Private U1-F is not this crate activation."}
r196_review: {"disposition":"New joint verification-only inclusion proposal","remaining_gate":"Actual source graph and runtime evidence NotRun."}
approved_design_scopes: ["AP1-S1: D4 scoped; runtime NotRun"]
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


## Revision 193 — Remaining source-companion contract reconciliation

Compose observations only from the same admitted original source and registry. A coverage result or digest copied from a previous invocation cannot supply authority for the new invocation. Keep independently evaluated authenticity, freshness and logical comparison as unavailable/not-checked unless qualified evidence is carried; never map an unsigned private result into those dimensions. Verification remains read-only and does not hand off an import handle.

Controlling design references: [archive-format.md](../../../../../docs/implementation/crates/archive-format.md) · [25-independent-archive-reader.md](../../../../../docs/implementation/25-independent-archive-reader.md) · [coverage.contract.md](coverage.contract.md) · [error.contract.md](../../error.contract.md).

**REQ-927F668CBF570F542EF9-R193-01.** The final AP1 aggregate MUST retain structural, authenticity, freshness and logical coverage as independently evidenced conclusions on the same invocation.

**TEST-927F668CBF570F542EF9-R193-01 (NotRun; verifies REQ-927F668CBF570F542EF9-R193-01).** Use a structurally complete unsigned fixture and separately offer trusted-looking metadata from an unrelated source. Structural report only; no verified authenticity/freshness and no LogicalEquivalent. Replay old report against changed original source identity and expect refusal, not imported state.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Public AP1 exact registered literal/member schemas, container, logical root and authority coverage remain unresolved. Private U1-F is not this crate activation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

### AP1-S1 finite structural composition
Input private move-only original captured vector slots (name Vec<u8>, regular payload Vec<u8> or inert nonregular type) and independent expectation vector; actual capacities products/sums (include vector metadata and nested byte capacities, unused capacity, no double count), prospectively held via safe fallible Resource reservation, measured/refuse excess; no growth after freeze. Admit separate fixed parser scratch S (bounded cursors/tables, one digest state, role/ordinal counters, Error records) and terminal result R before inspection; all actual backing charged, logical not stack/RSS guarantee. Deterministic order: admit → complete source closure and namespace duplicate/type observations → bounded complete top map and selectors → fully selected shape → capabilities → independent binding and exact original namespace → original members complete frame+digest → drain and single terminal select. Meter every reached cursor/descriptor/slot/byte comparison/update/finalize, repeated scans paid, checked counts; never produce partial success. Prior definitive structural defect only private candidate; cancellation accepted before settlement suppresses archive-derived result. Drain source/expectations/S and exact original tickets before positive guarded selection; no I/O/alloc/drop/callback inside selection. Result StructurallyValidUnauthenticated includes only selected structural status, provenance/freshness/logical coverage = NotChecked, no member list/raw spans/signature/import authority; delivery/outcome separate. Unresolved cleanup retains charges. Complete source/view fixture synthetic authority not a live directory guarantee. Public interoperability requires independent decoder for this version; U1-F distinct.

Controlling design references: [archive-format.md](../../../../../docs/implementation/crates/archive-format.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [25-independent-archive-reader.md](../../../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../../../docs/implementation/27-portability-conformance-and-vectors.md) · [coverage.contract.md](coverage.contract.md) · [error.contract.md](../../error.contract.md) · [reservation.contract.md](../../../../samueldb-resource/src/reservation.contract.md).

**REQ-927F668CBF570F542EF9-R196-01.** AP1-S1 composition MUST select only complete structural original evidence with measured resource closure, independent unavailable trust/logical status and one terminal result.

**TEST-927F668CBF570F542EF9-R196-01 (NotRun; verifies REQ-927F668CBF570F542EF9-R196-01).** AS-05: correct admitted S1 fixture complete all member digests, drain then structural unauthenticated; cancel after private Invalid before select suppresses verdict; missing scratch or last digest work no success. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Joint proposal with underlying Rev196 candidate AP1-S1 with exact stored-byte digest Encoding subcell: one private cfg(test)-only child tests/integration/portability.rs (relative ../../../../../tests/integration/portability.rs) from crates/samueldb-archive-format/src/ap1/verify/mod.rs only in exact isolated ap1-s1 native unit selector. Preserve earlier inline tests and ordinary graph; exact underlying owner source and normal dependency role set jointly approved first. No additional package, dev/build edge, separate Cargo integration target or public export; verify actual source resolution independently, no duplicated path inclusion.

Controlling design references: [archive-format.md](../../../../../docs/implementation/crates/archive-format.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [portability.contract.md](../../../../../tests/integration/portability.contract.md).

**REQ-927F668CBF570F542EF9-R196-02.** crates/samueldb-archive-format/src/ap1/verify/mod.contract.md MUST isolate the exact proposed tests/integration/portability.rs source attachment to selected test graph only.

**TEST-927F668CBF570F542EF9-R196-02 (NotRun; verifies REQ-927F668CBF570F542EF9-R196-02).** NotRun: in ap1-s1, compare crates/samueldb-archive-format/src/ap1/verify/mod.contract.md ordinary and unit source inventories, allow only named private test child and reject duplicate separate tests/integration/portability.rs integration target.

**Design handoff disposition:** New joint verification-only inclusion proposal.

**Remaining gate:** Actual source graph and runtime evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-archive-format/src/ap1/verify/mod.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): AP1-S1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [archive-format.md](../../../../../docs/implementation/crates/archive-format.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-927F668CBF570F542EF9-R197-01.** Preserve exact approved role crates/samueldb-archive-format/src/ap1/verify/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-927F668CBF570F542EF9-R197-01 (NotRun; verifies REQ-927F668CBF570F542EF9-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-archive-format/src/ap1/verify/mod.contract.md membership and scope AP1-S1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Exact selected inert fixture implementation

**REQ-927F668CBF570F542EF9-R235-FIXTURE-01.** Complete fixed charged scope/source/expectation/terminal composition, separate scratch and terminal reservation, drain all original nested tickets before result, cancellation final check, no authority. Prior broader runtime and protected cryptographic activation remain held.

**TEST-927F668CBF570F542EF9-R235-FIXTURE-01 (NotRun in design; verifies REQ-927F668CBF570F542EF9-R235-FIXTURE-01).** Execute selected approved fixture positive and exact mismatch/coverage/scope controls, check charged cleanup and no partial result. Actual selected graph and runtime evidence recorded separately.
