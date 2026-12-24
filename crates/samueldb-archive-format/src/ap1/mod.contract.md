---
document_id: "SDB-DOC-BD2485236854D43F09B2"
title: "Contract: crates/samueldb-archive-format/src/ap1/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 10
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-archive-format/src/ap1/mod.rs"
contract_level: 4
design_path: "crates/samueldb-archive-format/src/ap1/mod.contract.md"
implementation_path: "crates/samueldb-archive-format/src/ap1/mod.rs"
parent_contract: "docs/implementation/crates/archive-format.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BD2485236854D43F09B2-R153-01","REQ-BD2485236854D43F09B2-R153-02","REQ-BD2485236854D43F09B2-R167-01","REQ-BD2485236854D43F09B2-R173-01","REQ-BD2485236854D43F09B2-R173-02","REQ-BD2485236854D43F09B2-R174-01","REQ-BD2485236854D43F09B2-R193-01","REQ-BD2485236854D43F09B2-R196-01","REQ-BD2485236854D43F09B2-R197-01"]
test_ids: ["TEST-BD2485236854D43F09B2-CA0B7888D9","TEST-BD2485236854D43F09B2-9F9797D6C9","TEST-BD2485236854D43F09B2-R153-01","TEST-BD2485236854D43F09B2-R153-02","TEST-BD2485236854D43F09B2-R167-01","TEST-BD2485236854D43F09B2-R173-01","TEST-BD2485236854D43F09B2-R173-02","TEST-BD2485236854D43F09B2-R174-01","TEST-BD2485236854D43F09B2-R193-01","TEST-BD2485236854D43F09B2-R196-01","TEST-BD2485236854D43F09B2-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "c2bf28dd3d6cfd207a2da3aea216cf3583e4a3e1e5f9b21b6b58c319c351b58d"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e002f0380ed8278988392cb1ddc9541376b638e66651df0cb49448cbb6da27d5"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-BD2485236854D43F09B2-9F9797D6C9"],"verification":["TEST-BD2485236854D43F09B2-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-BD2485236854D43F09B2-R153-01","test":"TEST-BD2485236854D43F09B2-R153-01","status":"NotRun"},{"requirement":"REQ-BD2485236854D43F09B2-R153-02","test":"TEST-BD2485236854D43F09B2-R153-02","status":"NotRun"},{"requirement":"REQ-BD2485236854D43F09B2-R167-01","test":"TEST-BD2485236854D43F09B2-R167-01","status":"NotRun"},{"requirement":"REQ-BD2485236854D43F09B2-R173-01","test":"TEST-BD2485236854D43F09B2-R173-01","status":"NotRun"},{"requirement":"REQ-BD2485236854D43F09B2-R173-02","test":"TEST-BD2485236854D43F09B2-R173-02","status":"NotRun"},{"requirement":"REQ-BD2485236854D43F09B2-R174-01","test":"TEST-BD2485236854D43F09B2-R174-01","status":"NotRun"},{"requirement":"REQ-BD2485236854D43F09B2-R193-01","test":"TEST-BD2485236854D43F09B2-R193-01","status":"NotRun"},{"requirement":"REQ-BD2485236854D43F09B2-R196-01","test":"TEST-BD2485236854D43F09B2-R196-01","status":"NotRun"},{"requirement":"REQ-BD2485236854D43F09B2-R197-01","test":"TEST-BD2485236854D43F09B2-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Public AP1 exact registered literal/member schemas, container, logical root and authority coverage remain unresolved. Private U1-F is not this crate activation."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified."}
approved_design_scopes: ["AP1-S1: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-archive-format/src/ap1/mod.rs

**Revision 016 · proposed Safe Rust source, not implemented.** Owner: archive-format. [Crate design](../../../../docs/implementation/crates/archive-format.md) and [Safe Rust policy](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Interface and authority
AP1 operation and result partition.

## Behavior and failure contract
Route only the exact negotiated AP1 profile; keep structure, provenance and logical coverage verdicts independent, with no implicit trust.

## Required verification
Reject B1 and unknown critical AP1 forms before materializing entries; unsigned remains unauthenticated. Do not return success on an unsupported mode or when evidence is missing.

## AP1 verdict composition and lifecycle façades (R082)

Route by explicit AP1 version and selected verify mode before decoding member payloads; do not infer the mode from a discovered signature file. An unknown mandatory extension refuses rather than handing a partially interpreted descriptor to the logical verifier, and no branch routes to B1 recovery.

## Implementation handoff R088

[Build order and qualification evidence](../../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AP1 dispatch receives an expressly selected logical AP1 version, expected profile/scope and bounded read-only source; output only phase-labelled AP1 evidence. Validate required version/features before member work, then delegate manifest and ordered member coverage to their existing modules. Close private source handles on refusal. Fixture a well-formed F1 store or B1 pack presented to the AP1 entry must refuse before member interpretation.

## Paired interface R091 · H08

[Integration rule H08](../../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h08) · [Counterpart](../../../../crates/samueldb-archive-format/src/error.contract.md).

H08 producer to archive-format/src/error: provide AP1 structural, provenance and logical-coverage phase facts with safe opaque member reference and decisive cause. Keep unsupported required profile prior to record interpretation, and distinguish unverified later phase from a disproven phase. Drain private sources on refusal. Fixture valid structural bytes with no independent trust proof must not be recast as malformed or proven authoritative.

## Implementation acceptance R096-STORAGE-01

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate AP1-PROFILE-DISPATCH: offer a valid AP1 header with an unsupported required feature, then repeat with a supported header and bounded canonical member inventory. Unsupported case refuses before opening member inputs and returns the same profile classification with a slower provider; supported run proceeds to separate verification phases. Cancel before member dispatch and confirm no dependent stream opened or left charged. Do not retry as a physical archive.

## End-to-end schedule R099-S07-1

[Implementation schedule S07](../../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s07) · [Step 2](../../../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md#end-to-end-schedule-r099-s07-2) · [Step 3](../../../../crates/samueldb-archive-format/src/error.contract.md#end-to-end-schedule-r099-s07-3). Documentary acceptance only; not executed.

S07 dispatch, phase 1: provide bounded AP1 with supported features and separately same magic plus unknown required feature. Refuse unknown before member records; control starts named read-only AP1 validation without invoking physical F1/B1 decoding. Release small prefix buffers on refusal, emit only format/profile phase and preserve source.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: run the bounded read-only AP1 dispatcher against an independently assembled well-framed source with an unknown required feature and an otherwise valid source in authorized scope. Trace profile classification before member open count; unsupported control requires zero opened member streams and stable phase status. Any fallback to F1/B1, speculative actuator/storage access, or unsupported status labeled structural success blocks approval; release private prefix buffers.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: consume an explicitly chosen AP1 logical profile and trusted-scope input from caller with encoding/type/resource contracts, qualify required features before dispatching manifest/member verification, then return evidence through AP1 façade. Unknown role/profile stops without reading member records; do not open physical archives, contact a live store or let metadata nominate its own trust provider.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: bounded recognized logical AP1 with qualifying required features may dispatch its own manifest/member verifier. Unknown feature or physical F1/B1 input refuses before record dispatch; closing acquired prefix reader has no destination effects. A fresh verification needs separately selected profile and authorized scoped read source, never automatic physical-format fallback or acquiring trust from archive payload.

## Master clause reconciliation R120 M39-078

[Pinned master clause M39-078](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2565-L2565) · [Reconciliation register](../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-078). Reviewed-partial; design only, runtime NotRun.

Select the AP1 version and required feature interpretation from explicitly qualified profile and manifest prefix before any typed payload dispatch. A supported outer version with one unknown required nested feature refuses rather than parsing known fields and discarding the rest. Do not retry through another registered decoder under the same approval; changing format/version needs separately qualified explicit intent and cannot preserve an old artifact verdict.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: AP1 dispatch first admits only bounded read-only source with expressly selected supported logical AP1 version and required feature set. Unknown required role/version stops before interpreting member payloads; AP1 verifier owns refusal and drains prefix resources. Requalify exact scope under a supported explicit verifier profile; no physical F1/B1/H1 dispatch or implicit import follows.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: AP1 dispatch uses allowed encoding, types, resource/error and scoped approved source facts, never by calling backup, WAL, migration or concrete platform file tools. Unknown required feature stops before member interpretation and cannot activate F1/B1/H1 as fallback. AP1 decoder selection does not prove artifact trust or grant writes.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet AP1-REQUIRED-FEATURE, NotRun: independently create accepted logical AP1 profile and another valid prefix with unknown required feature. Expected refusal before record source is opened in negative branch; trace exact profile selection and zero nested reads. Reviewer retains bounded read-only operation count and canonical fixture digest. An F1/B1/H1 source must not be parsed as AP1 regardless of plausible typed bytes.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L22: literal candidate | Review context |
| Ownership | L5: Interface and authority | Review section |
| Does not own | L5: Interface and authority | Review section |
| Requirements | L8: Behavior and failure contract | Review section |
| Invariants | L28: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R110 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L5: Interface and authority | Review section |
| Behaviour | L8: Behavior and failure contract | Review section |
| Integration | L18: Implementation handoff R088 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L6: literal candidate | Review context |
| Determinism | L34: literal candidate | Review context |
| Resource safety | L34: literal candidate | Review context |
| Security | L22: literal candidate | Review context |
| Errors | L8: Behavior and failure contract | Review section |
| Recovery | L54: Failure decisions R114 | Review section |
| Serialization | L1: Contract: crates/samueldb-archive-format/src/ap1/mod.rs | Review section |
| Compatibility | L66: Release qualification relevance R123 | Review section |
| Observability | L42: Implementation sign-off evidence R105 | Review section |
| Testing | L11: Required verification | Review section |
| Acceptance criteria | L30: Implementation acceptance R096-STORAGE-01 | Review section |
| Traceability | L12: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-BD2485236854D43F09B2-CA0B7888D9 | 42 | evidence_group |
| TEST-BD2485236854D43F09B2-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/archive-format.md](../../../../docs/implementation/crates/archive-format.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R088; L23: AP1 dispatch receives an expressly selected logical AP1 version, expected profile/scope and bounded read-only source; output only phase-labelled AP1 evidence. Validate required version/features before member work, then delegate manifest and ordered member coverage to their existing modules. Close private source handles on refusal. Fixture a well-formed F1 store or B1 pack presented to the AP1 entry must refuse before member interpretation. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R128; L77: Dependency check: AP1 dispatch uses allowed encoding, types, resource/error and scoped approved source facts, never by calling backup, WAL, migration or concrete platform file tools. Unknown required feature stops before member interpretation and cannot activate F1/B1/H1 as fallback. AP1 decoder selection does not prove artifact trust or grant writes.; existing IDs TEST-BD2485236854D43F09B2-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R114; L59: Failure decision: bounded recognized logical AP1 with qualifying required features may dispatch its own manifest/member verifier. Unknown feature or physical F1/B1 input refuses before record dispatch; closing acquired prefix reader has no destination effects. A fresh verification needs separately selected profile and authorized scoped read source, never automatic physical-format fallback or acquiring trust from archive payload. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R132; L83: Worksheet AP1-REQUIRED-FEATURE, NotRun: independently create accepted logical AP1 profile and another valid prefix with unknown required feature. Expected refusal before record source is opened in negative branch; trace exact profile selection and zero nested reads. Reviewer retains bounded read-only operation count and canonical fixture digest. An F1/B1/H1 source must not be parsed as AP1 regardless of plausible typed bytes.; existing IDs TEST-BD2485236854D43F09B2-9F9797D6C9 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Requested registered AP1 mode and bounded source -> dispatch of AP1-only phase-labelled result.

Controlling and related design paths: [archive-format.md](../../../../docs/implementation/crates/archive-format.md) · [manifest.contract.md](manifest.contract.md) · [mod.contract.md](verify/mod.contract.md).

### Normative behaviour and paired acceptance

**REQ-BD2485236854D43F09B2-R153-01.** AP1 dispatch MUST reject another archive family before materializing AP1 manifest or member entries.

**TEST-BD2485236854D43F09B2-R153-01 (NotRun; verifies REQ-BD2485236854D43F09B2-R153-01).** NotRun: Supply valid B1 framing to requested AP1 read mode; instrument AP1 member constructor and require zero calls.

**REQ-BD2485236854D43F09B2-R153-02.** AP1 dispatch MUST retain untrusted status for unsigned artifacts even when structure and logical member coverage pass.

**TEST-BD2485236854D43F09B2-R153-02 (NotRun; verifies REQ-BD2485236854D43F09B2-R153-02).** NotRun: Use a complete unsigned AP1 artifact with every matching role; structure may pass but verified provenance must not.

### Applicability and remaining decisions

Dispatch selects AP1 only; no cross-family fallback, restore or imported equivalence.

**Open before D4:** Registered feature tags and external proof behavior await implementation reference qualification.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Design-only existing AP1 logical verification boundary. Dispatch MUST refuse unsupported mandatory version before opening declared member streams regardless of recognizable manifest or locally trusted source. No compatibility/profile extension, runtime activation or format change.

Controlling design references: [25-independent-archive-reader.md](../../../../docs/implementation/25-independent-archive-reader.md) · [archive-format.md](../../../../docs/implementation/crates/archive-format.md) · [27-portability-conformance-and-vectors.md](../../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-BD2485236854D43F09B2-R167-01.** Dispatch MUST refuse unsupported mandatory version before opening declared member streams regardless of recognizable manifest or locally trusted source.

**TEST-BD2485236854D43F09B2-R167-01 (NotRun; verifies REQ-BD2485236854D43F09B2-R167-01).** Supply a recognizable, otherwise well-formed AP1 manifest naming an unsupported required codec. Record Unsupported, zero member opens and no fallback decoder.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 173 — Portable archive structural verification

Read-only portable logical design only. Compare exact selected AP1 identity, never reclassify physical B1/H1/ID1/F1/WAL. No new registry assignments, algorithms, native paths, export/import authority, code, build graph or runtime qualification.

AP1 logical names identify a candidate directory/transport inventory, not a standalone binary magic assignment. Independent format request plus existing manifest profile/capability semantics choose validation; container packaging does not confer trust. AP1 remains offline/read-only structure role, not extraction, native replay, signature trust, logical equivalence, import, or writer activation. Unknown/missing supported archive registry must stop before interpreting members, not trial F1/B1/H1 family variants.

Controlling design references: [25-independent-archive-reader.md](../../../../docs/implementation/25-independent-archive-reader.md) · [manifest.contract.md](manifest.contract.md) · [member.contract.md](member.contract.md) · [mod.contract.md](verify/mod.contract.md) · [coverage.contract.md](verify/coverage.contract.md) · [lib.contract.md](../lib.contract.md) · [archive-format.md](../../../../docs/implementation/crates/archive-format.md) · [374-r055-recovery-and-movement-handoff.md](../../../../docs/implementation/374-r055-recovery-and-movement-handoff.md).

**REQ-BD2485236854D43F09B2-R173-01.** AP1 dispatcher MUST pin externally selected format role/profile/edition, critical feature definitions, exact canonical manifest/format discriminator and declared source extent under the qualified immutable byte source before opening member readers. Compare observed header/manifest identity only as defined by the selected registry, never invent a fixed header, choose from magic, signature presence or member names, or dispatch F1/B1/H1 on mismatch. Without selected byte registry wire route is unsupported; a separately bounded parameterized design fixture may feed explicit admitted occurrence contracts but certifies neither AP1 wire nor archive trust.

**TEST-BD2485236854D43F09B2-R173-01 (NotRun; verifies REQ-BD2485236854D43F09B2-R173-01).** NotRun: Present a caller-declared AP1 role with matching apparent prefix but no qualified byte registry, then one with selected exact identity but an unknown mandatory feature; both open zero member streams, no fallback. Explicit synthetic checked descriptor/extent fixture tests coverage only while wire stays held.

**REQ-BD2485236854D43F09B2-R173-02.** AP1 dispatcher MUST fail closed when no qualified exact inventory/container mapping and supported profile is provided, and expose no member decoding or mutation on wrong-family or unadmitted format.

**TEST-BD2485236854D43F09B2-R173-02 (NotRun; verifies REQ-BD2485236854D43F09B2-R173-02).** NotRun: Supply valid B1-ID1 headers and valid general CV1 map lacking AP1 registry/admitted profile in two independent attempts. Neither invokes member reads or native recovery. An enumerated AP1-looking inventory with an extra path also cannot qualify structure.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 174 — Unsigned AP1 structural draft U1

U1 is a private proposal and not an active archive-format module route. The first-party format contracts define shared text and typed boundaries; no public API or runtime dispatch for this candidate is specified or promoted. Independent verifier must not link this production parser.

Controlling design references: [25-independent-archive-reader.md](../../../../docs/implementation/25-independent-archive-reader.md) · [manifest.contract.md](manifest.contract.md) · [coverage.contract.md](verify/coverage.contract.md) · [Cargo.toml.contract.md](../../../../apps/samueldb-archive-verify/Cargo.toml.contract.md).

**REQ-BD2485236854D43F09B2-R174-01.** No existing AP1 or native entry point MUST be widened implicitly by the unsigned U1 design proposal.

**TEST-BD2485236854D43F09B2-R174-01 (NotRun; verifies REQ-BD2485236854D43F09B2-R174-01).** Give U1 bytes to the unrelated native archive reader in an existing scoped cell; it must not display a U1 verdict or switch formats.


## Revision 193 — Remaining source-companion contract reconciliation

The format selector consumes an externally admitted intent; it cannot inspect filenames or magic and then select a different format. Express the dispatcher result as a private permit for one registered profile plus one sealed source, or a refusal with no member-open ability. The permit ends with that observation; B1/H1 inspection and private U1 remain distinct authority paths even when their stored bytes can be read.

Controlling design references: [archive-format.md](../../../../docs/implementation/crates/archive-format.md) · [25-independent-archive-reader.md](../../../../docs/implementation/25-independent-archive-reader.md) · [manifest.contract.md](manifest.contract.md) · [lib.contract.md](../lib.contract.md).

**REQ-BD2485236854D43F09B2-R193-01.** AP1 dispatch MUST NOT promote a caller-selected unsupported format to an available private draft or native archive family.

**TEST-BD2485236854D43F09B2-R193-01 (NotRun; verifies REQ-BD2485236854D43F09B2-R193-01).** Present a request for public AP1 with an otherwise valid R174 private U1 manifest: deny the unsupported AP1 request before opening any member. Present an independently admitted U1-F request through its own app and verify ordinary public dispatch is not involved.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Public AP1 exact registered literal/member schemas, container, logical root and authority coverage remain unresolved. Private U1-F is not this crate activation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

AP1-S1 dispatcher accepts one independently admitted immutable capture of finite complete raw-name regular/nonregular metadata and original byte buffers plus expected scope/origin/cut/schema/ordered companion ordinal roles, policy permits only unprotected authorized inspection. No path, trust from file, source creation, host restore, writer, ZIP/container activation or alternate reader. Check exact explicitly requested profile before selected parsing. Complete inventory observation and closure before diagnosing duplicate/nonregular; pairwise raw names, no normalization or cross-source replacement, reject all nonexact accepted names once binding phase reached. Distinguish selected unsupported edition from malformed selected bytes and denied scope. Default-off mode; positive operation uses production archive-format own structural parser, not app U1-F/source import. Same fixture bytes from foreign requested mode cannot be used to enter S1. Existing U1-F remains independent separate private version, no production parity without separate same-version implementation.

Controlling design references: [archive-format.md](../../../../docs/implementation/crates/archive-format.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [25-independent-archive-reader.md](../../../../docs/implementation/25-independent-archive-reader.md) · [manifest.contract.md](manifest.contract.md) · [mod.contract.md](verify/mod.contract.md).

**REQ-BD2485236854D43F09B2-R196-01.** AP1-S1 dispatch MUST bind one independently admitted expected profile/source/context, without selecting from manifest strings, path, signatures or private U1 fixture.

**TEST-BD2485236854D43F09B2-R196-01 (NotRun; verifies REQ-BD2485236854D43F09B2-R196-01).** AS-03: declared S1 with explicit independently approved source positive eligibility; same manifest under absent mode or U1-F mode refuses before opening objects; interrupted inventory no definite duplicate/missing claim. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-archive-format/src/ap1/mod.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): AP1-S1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [archive-format.md](../../../../docs/implementation/crates/archive-format.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-BD2485236854D43F09B2-R197-01.** Preserve exact approved role crates/samueldb-archive-format/src/ap1/mod.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-BD2485236854D43F09B2-R197-01 (NotRun; verifies REQ-BD2485236854D43F09B2-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-archive-format/src/ap1/mod.contract.md membership and scope AP1-S1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Exact selected inert fixture implementation

**REQ-BD2485236854D43F09B2-R235-FIXTURE-01.** Admit immutable owned complete captured raw names and payloads with charged outer/nested vectors, independent expected context, no host/discovery, exact cleanup. Prior broader runtime and protected cryptographic activation remain held.

**TEST-BD2485236854D43F09B2-R235-FIXTURE-01 (NotRun in design; verifies REQ-BD2485236854D43F09B2-R235-FIXTURE-01).** Execute selected approved fixture positive and exact mismatch/coverage/scope controls, check charged cleanup and no partial result. Actual selected graph and runtime evidence recorded separately.
