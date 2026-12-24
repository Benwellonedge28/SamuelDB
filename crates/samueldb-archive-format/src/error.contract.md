---
document_id: "SDB-DOC-E7807FED853711B74186"
title: "Contract: crates/samueldb-archive-format/src/error.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-archive-format/src/error.rs"
contract_level: 4
design_path: "crates/samueldb-archive-format/src/error.contract.md"
implementation_path: "crates/samueldb-archive-format/src/error.rs"
parent_contract: "docs/implementation/crates/archive-format.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E7807FED853711B74186-R153-01","REQ-E7807FED853711B74186-R153-02","REQ-E7807FED853711B74186-R167-01","REQ-E7807FED853711B74186-R173-01","REQ-E7807FED853711B74186-R193-01","REQ-E7807FED853711B74186-R196-01","REQ-E7807FED853711B74186-R197-01"]
test_ids: ["TEST-E7807FED853711B74186-CA0B7888D9","TEST-E7807FED853711B74186-9F9797D6C9","TEST-E7807FED853711B74186-R153-01","TEST-E7807FED853711B74186-R153-02","TEST-E7807FED853711B74186-R167-01","TEST-E7807FED853711B74186-R173-01","TEST-E7807FED853711B74186-R193-01","TEST-E7807FED853711B74186-R196-01","TEST-E7807FED853711B74186-R197-01"]
referenced_requirement_ids: []
prior_document_sha256: "4bb99a0a55d5c3322cbf11d3f49a2323c2df0f7114f7f3600a7d49f19a598e20"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f1387ca2fd4c11ab9f36073519d0655a58d0b5d082af7ea4cdd28aeee9aa0df5"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-E7807FED853711B74186-9F9797D6C9"],"verification":["TEST-E7807FED853711B74186-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-E7807FED853711B74186-R153-01","test":"TEST-E7807FED853711B74186-R153-01","status":"NotRun"},{"requirement":"REQ-E7807FED853711B74186-R153-02","test":"TEST-E7807FED853711B74186-R153-02","status":"NotRun"},{"requirement":"REQ-E7807FED853711B74186-R167-01","test":"TEST-E7807FED853711B74186-R167-01","status":"NotRun"},{"requirement":"REQ-E7807FED853711B74186-R173-01","test":"TEST-E7807FED853711B74186-R173-01","status":"NotRun"},{"requirement":"REQ-E7807FED853711B74186-R193-01","test":"TEST-E7807FED853711B74186-R193-01","status":"NotRun"},{"requirement":"REQ-E7807FED853711B74186-R196-01","test":"TEST-E7807FED853711B74186-R196-01","status":"NotRun"},{"requirement":"REQ-E7807FED853711B74186-R197-01","test":"TEST-E7807FED853711B74186-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Public AP1 exact registered literal/member schemas, container, logical root and authority coverage remain unresolved. Private U1-F is not this crate activation."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified."}
approved_design_scopes: ["AP1-S1: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-archive-format/src/error.rs

**Revision 016 · proposed Safe Rust source, not implemented.** Owner: archive-format. [Crate design](../../../docs/implementation/crates/archive-format.md) and [Safe Rust policy](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Interface and authority
scoped sanitized verifier failure.

## Behavior and failure contract
Return stable Invalid, Unsupported, Unavailable, or resource/coverage failures with safe structural location and no row or key material.

## Required verification
Bad member, unsupported profile and budget denial remain distinguishable; redaction checked with synthetic sensitive markers. Do not return success on an unsupported mode or when evidence is missing.

## Portable archive and independently witnessed drills (R078)

Distinguish structural invalidity, unsupported mandatory profile, unavailable authority, changed source and exhausted budget after authorized scope admission where applicable. Uninspected records cannot be labelled corrupt because budget ran out. Denial reveals neither member count nor name.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Archive error mapping receives first decisive verification phase, approved safe member locator and typed cause; output a bounded safe diagnostic. Separate unsupported format, malformed physical evidence, unverified provenance and incomplete logical coverage, preserving which phases actually ran. Release private record buffers before returning. Fixture bytes with valid framing but missing external freshness proof cannot be reported as syntactically corrupt or provenance-passed; error output contains no payload or credentials.

## Paired interface R091 · H08

[Integration rule H08](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h08) · [Counterpart](../../../crates/samueldb-archive-format/src/ap1/mod.contract.md).

H08 consumer of archive-format/src/ap1/mod: construct bounded AP1 verdict/diagnostic projection from phase and reason without serializing payloads or defaulting omitted phase to success. No fallback to F1/B1 decoder through AP1 error handling. Fixture unverified provenance after valid structure stays independently unverified; diagnostic cannot disclose record payloads or issue logical import approval.

## Implementation acceptance R096-STORAGE-02

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate AP1-ERROR-REDACTION: inject unsupported format and separately a supported archive with a malformed required descriptor carrying a marker in private payload. Diagnostic preserves decisive phase and classification but neither renders payload nor marks later unopened phases passed. Force zero diagnostic budget; verdict remains identical and no partially redacted content escapes, while borrowed parser buffers drain.

## End-to-end schedule R099-S07-3

[Implementation schedule S07](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s07) · [Step 1](../../../crates/samueldb-archive-format/src/ap1/mod.contract.md#end-to-end-schedule-r099-s07-1) · [Step 2](../../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md#end-to-end-schedule-r099-s07-2). Documentary acceptance only; not executed.

S07 reporting, phase 3: observe unknown required feature versus structure success with absent provenance; use stable safe causes and phase verdicts, no raw archive bytes or scoped secret. Kill diagnostic credit during refusal and compare same underlying verdict; no diagnostic output can repair scope, select physical archive fallback or force an import. Unwind only reporting resources.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: instrument AP1 error projection with a controlled malformed member carrying sentinel secret bytes and separately a failed external provenance proof on valid structure. Independent oracle requires phase-appropriate refusal and redaction, invariant to diagnostic bandwidth. Any payload exposure, missing provenance reclassified as malformed structure or diagnostic backpressure changing underlying verdict is no-go; release only reporting allocations.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: receive decisive AP1 phase and bounded safe context from owning verifier, classify failure separately from later phases not run, then report a safe diagnostic to AP1 caller using shared error vocabulary. This is a terminal presentation seam, not source admission, fallback or resurrection of failed verification. Missing provenance must not be reclassified as malformed bytes, and negative path emits no secrets.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Failure decision: known structural corruption and structurally valid data with unverified provenance remain distinct phase outcomes. A denied, missing or exhausted diagnostic sink only changes permitted reporting bytes; design owner preserves existing verdict and read-only operation, with reporting allocation cleaned separately. Returning from diagnostic failure cannot authorize archive retry, repair/import or expose redacted member payload.

## Master clause reconciliation R120 M39-090

[Pinned master clause M39-090](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2579-L2579) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m39-090). Reviewed-partial; design only, runtime NotRun.

Corruption reporting must retain first decisive verification phase and scoped affected descriptor reference even after error reduction, so a wrong-member extent cannot be hidden as simple missing data or unknown provenance. Diagnosis may omit sensitive contents and unsupported details; it cannot downgrade corruption to harmless absence or trigger repair/import. Truncated diagnostic output and independent verdict must remain distinct.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: AP1 diagnostic output may reflect already determined verifier failure or unverified evidence while preserving phase and bounded redaction. Diagnostic budget or unsupported profile blocks the affected output, not verdict consistency; no decoder fallback or source mutation. Retry reporting only under permitted scope and fresh credits; owner must requalify verification independently of diagnostics.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: archive-format uses its allowed error/resource types to project AP1 verification phase safely; keep verifier's precise checked facts intact instead of delegating outcome to backup, migration, security or platform diagnostics. Failure to render or deliver details does not create provenance, trigger imports, change unsupported format refusal or authorize writable target access. Return only bounded redacted scope and release reporting allocations.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet AP1-REDACTED-REFUSAL, NotRun: independently schedule unsupported format, malformed member and valid structure lacking required trust as three different outcomes. Embed secret sentinel in synthetic malformed payload and deny diagnostic credit in repetition. Expected phase/refusal remains stable and sentinel never emitted; capture redacted output length, reason role and zero writer operations. Suppressed diagnostics can't imply ordinary successful coverage or provenance.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L16: literal candidate | Review context |
| Ownership | L5: Interface and authority | Review section |
| Does not own | L5: Interface and authority | Review section |
| Requirements | L8: Behavior and failure contract | Review section |
| Invariants | L46: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R110 | Review section |
| Data model | L22: literal candidate | Review context |
| Interfaces | L5: Interface and authority | Review section |
| Behaviour | L8: Behavior and failure contract | Review section |
| Integration | L18: Implementation handoff R088 | Review section |
| Concurrency | L82: literal candidate | Review context |
| Scalability | L12: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | L16: literal candidate | Review context |
| Errors | L1: Contract: crates/samueldb-archive-format/src/error.rs | Review section |
| Recovery | L54: Failure decisions R114 | Review section |
| Serialization | L1: Contract: crates/samueldb-archive-format/src/error.rs | Review section |
| Compatibility | L66: Release qualification relevance R124 | Review section |
| Observability | L42: Implementation sign-off evidence R105 | Review section |
| Testing | L11: Required verification | Review section |
| Acceptance criteria | L30: Implementation acceptance R096-STORAGE-02 | Review section |
| Traceability | L12: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-E7807FED853711B74186-CA0B7888D9 | 42 | evidence_group |
| TEST-E7807FED853711B74186-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/archive-format.md](../../../docs/implementation/crates/archive-format.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R088; L23: Archive error mapping receives first decisive verification phase, approved safe member locator and typed cause; output a bounded safe diagnostic. Separate unsupported format, malformed physical evidence, unverified provenance and incomplete logical coverage, preserving which phases actually ran. Release private record buffers before returning. Fixture bytes with valid framing but missing external freshness proof cannot be reported as syntactically corrupt or provenance-passed; error output conta […] | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L73–78, Dependency and authority boundary R129; L77: Dependency boundary: archive-format uses its allowed error/resource types to project AP1 verification phase safely; keep verifier's precise checked facts intact instead of delegating outcome to backup, migration, security or platform diagnostics. Failure to render or deliver details does not create provenance, trigger imports, change unsupported format refusal or authorize writable target access. Return only bounded redacted scope and release reporting allocations.; existing IDs TEST-E7807FED853711B74186-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R114; L59: Failure decision: known structural corruption and structurally valid data with unverified provenance remain distinct phase outcomes. A denied, missing or exhausted diagnostic sink only changes permitted reporting bytes; design owner preserves existing verdict and read-only operation, with reporting allocation cleaned separately. Returning from diagnostic failure cannot authorize archive retry, repair/import or expose redacted member payload. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R132; L83: Worksheet AP1-REDACTED-REFUSAL, NotRun: independently schedule unsupported format, malformed member and valid structure lacking required trust as three different outcomes. Embed secret sentinel in synthetic malformed payload and deny diagnostic credit in repetition. Expected phase/refusal remains stable and sentinel never emitted; capture redacted output length, reason role and zero writer operations. Suppressed diagnostics can't imply ordinary successful coverage or provenance.; existing IDs TEST-E7807FED853711B74186-9F9797D6C9 | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Decisive AP1 verification phase, approved safe locator and typed cause -> bounded sanitized verifier diagnostic.

Controlling and related design paths: [archive-format.md](../../../docs/implementation/crates/archive-format.md) · [manifest.contract.md](ap1/manifest.contract.md) · [mod.contract.md](ap1/verify/mod.contract.md).

### Normative behaviour and paired acceptance

**REQ-E7807FED853711B74186-R153-01.** Error mapping MUST distinguish resource refusal from malformed structure and MUST NOT convert incomplete processing into corruption proof.

**TEST-E7807FED853711B74186-R153-01 (NotRun; verifies REQ-E7807FED853711B74186-R153-01).** NotRun: Limit input work before the final member; return resource-related non-verdict rather than corruption attributed to that unseen member.

**REQ-E7807FED853711B74186-R153-02.** Error mapping MUST redact raw member contents and credential material while retaining an authorized safe phase/location.

**TEST-E7807FED853711B74186-R153-02 (NotRun; verifies REQ-E7807FED853711B74186-R153-02).** NotRun: Insert synthetic sensitive marker in malformed descriptor; report safe structural failure and assert marker absent from diagnostic.

### Applicability and remaining decisions

No trust or restore decisions arise from error classification.

**Open before D4:** Concrete error variants and disclosure policy tests remain to be implemented.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Design-only existing AP1 logical verification boundary. AP1 errors MUST distinguish unsupported required profile, invalid member and unavailable independent evidence; a refusal must not expose unrelated member names or bytes. No compatibility/profile extension, runtime activation or format change.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [archive-format.md](../../../docs/implementation/crates/archive-format.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md).

**REQ-E7807FED853711B74186-R167-01.** AP1 errors MUST distinguish unsupported required profile, invalid member and unavailable independent evidence; a refusal must not expose unrelated member names or bytes.

**TEST-E7807FED853711B74186-R167-01 (NotRun; verifies REQ-E7807FED853711B74186-R167-01).** Supply unsupported version, recognized version with extra trailing byte, and recognized complete collection missing current trust evidence as three cases; observe three typed categories, no unrelated metadata.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 173 — Portable archive structural verification

Read-only portable logical design only. Compare exact selected AP1 identity, never reclassify physical B1/H1/ID1/F1/WAL. No new registry assignments, algorithms, native paths, export/import authority, code, build graph or runtime qualification.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [manifest.contract.md](ap1/manifest.contract.md) · [member.contract.md](ap1/member.contract.md) · [mod.contract.md](ap1/verify/mod.contract.md) · [coverage.contract.md](ap1/verify/coverage.contract.md) · [mod.contract.md](ap1/mod.contract.md).

**REQ-E7807FED853711B74186-R173-01.** Archive error projection MUST distinguish unsupported/unselected wire registry before inspection, wrong expected format, structural invalidity/extent failure, budget-incomplete observation, denied scope, logically incomplete coverage and missing independent provenance/freshness. Uninspected phases remain NotRun/NotChecked, not corrupt or passed; report no input path, unauthorized name, counts, credentials, payload or raw member bytes.

**TEST-E7807FED853711B74186-R173-01 (NotRun; verifies REQ-E7807FED853711B74186-R173-01).** NotRun: Compare unselected registry to truncated independently admitted member and to clean structure with incomplete history or unavailable external trust. Each preserves decisive phase, never completes later checks by default; redact a private locator even with unlimited diagnostic budget.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Error projection is subordinate to the selected verifier authority. Preserve reached phase and settled disposition without raw manifest keys, offsets that disclose unauthorized layout or object content. A caller-visible report sink error is independently represented and cannot cause a structural invalidity. An unadmitted scope must not leak whether a named role exists; use only the authorized failure classification.

Controlling design references: [archive-format.md](../../../docs/implementation/crates/archive-format.md) · [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [mod.contract.md](ap1/verify/mod.contract.md) · [diagnostic.contract.md](../../samueldb-error/src/diagnostic.contract.md).

**REQ-E7807FED853711B74186-R193-01.** Archive error projection MUST NOT reveal member existence through unauthorized lookup errors, nor overwrite a settled verification fact after report failure.

**TEST-E7807FED853711B74186-R193-01 (NotRun; verifies REQ-E7807FED853711B74186-R193-01).** Supply unadmitted scope for both present and absent synthetic role names and compare allowed diagnostic fields, then settle an independently admitted structural result and fail its report sink. No role-specific disclosure or reclassification to Invalid.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Public AP1 exact registered literal/member schemas, container, logical root and authority coverage remain unresolved. Private U1-F is not this crate activation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Private structural status partitions: admission/independent context mismatch Refused; established selected framing/namespace/digest mismatch Invalid; recognized but unselected edition/capability Unsupported; missing budget/closure/context observations Indeterminate. Cancellation winner suppresses archive-derived status entirely; delivery failure independently recorded, no reclassification. Redacted fixed stage/status enums and independently authorized correlation handle only; no raw keys/names/ordinals/payload, digest, path, scope identities or trust inferred from input. No public numeric status or Error wire assignment. Reached scope refusal does not reveal member existence. Existing Error authority owns typed failure categories; this leaf projects exact allowed reason after selected composition.

Controlling design references: [archive-format.md](../../../docs/implementation/crates/archive-format.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [mod.contract.md](ap1/verify/mod.contract.md) · [diagnostic.contract.md](../../samueldb-error/src/diagnostic.contract.md).

**REQ-E7807FED853711B74186-R196-01.** Archive error projection MUST positively distinguish selected conclusively observed defects from unselected/indeterminate or redacted scope refusal and separate delivery.

**TEST-E7807FED853711B74186-R196-01 (NotRun; verifies REQ-E7807FED853711B74186-R196-01).** AS-06: same unsigned malformed fixture unauthorized vs authorized comparison; unauthorized generic Refused without member existence, authorized reached malformed Invalid; failing report sink preserves settled Invalid. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Scope proposal approval needed for AP1-S1 companion-only unsigned structural registry and separately proposed Encoding stored-byte digest adapter. No public wire deployment/typed root/signature/trust/restore/live provider qualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-archive-format/src/error.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): AP1-S1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [archive-format.md](../../../docs/implementation/crates/archive-format.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-E7807FED853711B74186-R197-01.** Preserve exact approved role crates/samueldb-archive-format/src/error.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-E7807FED853711B74186-R197-01 (NotRun; verifies REQ-E7807FED853711B74186-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-archive-format/src/error.contract.md membership and scope AP1-S1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 235 — Exact selected inert fixture implementation

**REQ-E7807FED853711B74186-R235-FIXTURE-01.** Separate redacted Refused/Invalid/Unsupported/Indeterminate and StructurallyValidUnauthenticated, provenance/freshness/logical coverage NotChecked; cancellation suppresses archive-derived status. Prior broader runtime and protected cryptographic activation remain held.

**TEST-E7807FED853711B74186-R235-FIXTURE-01 (NotRun in design; verifies REQ-E7807FED853711B74186-R235-FIXTURE-01).** Execute selected approved fixture positive and exact mismatch/coverage/scope controls, check charged cleanup and no partial result. Actual selected graph and runtime evidence recorded separately.
