---
document_id: "SDB-DOC-08C7E2C275D0C9F7828D"
title: "Rust contract: crates/samueldb-platform/src/filesystem.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 18
package_revision: 252
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-platform/src/filesystem.rs"
contract_level: 4
design_path: "crates/samueldb-platform/src/filesystem.contract.md"
implementation_path: "crates/samueldb-platform/src/filesystem.rs"
parent_contract: "docs/implementation/crates/platform.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-08C7E2C275D0C9F7828D-9E73E878F3","REQ-08C7E2C275D0C9F7828D-53D0C7ED15","REQ-08C7E2C275D0C9F7828D-R152-01","REQ-08C7E2C275D0C9F7828D-R152-02","REQ-08C7E2C275D0C9F7828D-R159-01","REQ-08C7E2C275D0C9F7828D-R160-01","REQ-08C7E2C275D0C9F7828D-R161-01","REQ-08C7E2C275D0C9F7828D-R223-01","REQ-08C7E2C275D0C9F7828D-R224-01","REQ-08C7E2C275D0C9F7828D-R225-01","REQ-08C7E2C275D0C9F7828D-R226-01","REQ-08C7E2C275D0C9F7828D-R228-01","REQ-08C7E2C275D0C9F7828D-R245-DRAIN-01","REQ-08C7E2C275D0C9F7828D-R246-RETENTION-01","REQ-08C7E2C275D0C9F7828D-R247-STAGING-01","REQ-08C7E2C275D0C9F7828D-R248-READBACK-01","REQ-08C7E2C275D0C9F7828D-R249-MARKER-01","REQ-08C7E2C275D0C9F7828D-R250-READONLY-SHAPE-01","REQ-08C7E2C275D0C9F7828D-R251-DETACHED-ARCHIVE-01","REQ-08C7E2C275D0C9F7828D-R252-AUTHORITY-JOURNAL-01"]
test_ids: ["TEST-08C7E2C275D0C9F7828D-2B1D6194EB","TEST-08C7E2C275D0C9F7828D-9FC8F8A341","TEST-08C7E2C275D0C9F7828D-462CB555EF","TEST-08C7E2C275D0C9F7828D-R152-01","TEST-08C7E2C275D0C9F7828D-R152-02","TEST-08C7E2C275D0C9F7828D-R159-01","TEST-08C7E2C275D0C9F7828D-R160-01","TEST-08C7E2C275D0C9F7828D-R161-01","TEST-08C7E2C275D0C9F7828D-R223-01","TEST-08C7E2C275D0C9F7828D-R224-01","TEST-08C7E2C275D0C9F7828D-R225-01","TEST-08C7E2C275D0C9F7828D-R226-01","TEST-08C7E2C275D0C9F7828D-R228-01","TEST-08C7E2C275D0C9F7828D-R245-DRAIN-01","TEST-08C7E2C275D0C9F7828D-R246-RETENTION-01","TEST-08C7E2C275D0C9F7828D-R247-STAGING-01","TEST-08C7E2C275D0C9F7828D-R248-READBACK-01","TEST-08C7E2C275D0C9F7828D-R249-MARKER-01","TEST-08C7E2C275D0C9F7828D-R250-READONLY-SHAPE-01","TEST-08C7E2C275D0C9F7828D-R251-DETACHED-ARCHIVE-01","TEST-08C7E2C275D0C9F7828D-R252-AUTHORITY-JOURNAL-01"]
referenced_requirement_ids: ["F03","F20","F50","F79"]
prior_document_sha256: "6538c5a6d0ad4f82e8e7412c03521e151981872b21766f4a2dd18d3a3a1b8e70"
source_revision: "Rev145"
coverage_status: "R161 D1C-ID1 scoped module reconciliation; D4 design disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1f44890a97c907dd43ef915e680e060715f983ce934883e5fdaef64fb7cabed0"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-08C7E2C275D0C9F7828D-9E73E878F3","REQ-08C7E2C275D0C9F7828D-53D0C7ED15"],"dependency":["TEST-08C7E2C275D0C9F7828D-462CB555EF"],"verification":["TEST-08C7E2C275D0C9F7828D-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-08C7E2C275D0C9F7828D-R152-01","test":"TEST-08C7E2C275D0C9F7828D-R152-01","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R152-02","test":"TEST-08C7E2C275D0C9F7828D-R152-02","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R159-01","test":"TEST-08C7E2C275D0C9F7828D-R159-01","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R160-01","test":"TEST-08C7E2C275D0C9F7828D-R160-01","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R161-01","test":"TEST-08C7E2C275D0C9F7828D-R161-01","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R223-01","test":"TEST-08C7E2C275D0C9F7828D-R223-01","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R224-01","test":"TEST-08C7E2C275D0C9F7828D-R224-01","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R225-01","test":"TEST-08C7E2C275D0C9F7828D-R225-01","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R226-01","test":"TEST-08C7E2C275D0C9F7828D-R226-01","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R228-01","test":"TEST-08C7E2C275D0C9F7828D-R228-01","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R245-DRAIN-01","test":"TEST-08C7E2C275D0C9F7828D-R245-DRAIN-01","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R246-RETENTION-01","test":"TEST-08C7E2C275D0C9F7828D-R246-RETENTION-01","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R247-STAGING-01","test":"TEST-08C7E2C275D0C9F7828D-R247-STAGING-01","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R248-READBACK-01","test":"TEST-08C7E2C275D0C9F7828D-R248-READBACK-01","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R249-MARKER-01","test":"TEST-08C7E2C275D0C9F7828D-R249-MARKER-01","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R250-READONLY-SHAPE-01","test":"TEST-08C7E2C275D0C9F7828D-R250-READONLY-SHAPE-01","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R251-DETACHED-ARCHIVE-01","test":"TEST-08C7E2C275D0C9F7828D-R251-DETACHED-ARCHIVE-01","status":"NotRun"},{"requirement":"REQ-08C7E2C275D0C9F7828D-R252-AUTHORITY-JOURNAL-01","test":"TEST-08C7E2C275D0C9F7828D-R252-AUTHORITY-JOURNAL-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-platform/src/filesystem.rs

**Revision 019 D1C seam:** A qualified D1C provider proves file-content and containing-directory barriers separately. Pin root/lease identity under the approved private namespace; refuse missing guarantees. [Provider behavior](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-platform/src/filesystem.rs` · **Owner:** [platform authority](../../../docs/implementation/crates/platform.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F03](../../../docs/implementation/features/F03.md), [F20](../../../docs/implementation/features/F20.md), [F50](../../../docs/implementation/features/F50.md), [F79](../../../docs/implementation/features/F79.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved root handle, relative admitted object name, requested access mode and qualified media → bounded safe file handle or checked replacement result

This file operates inside the platform boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Use Rust safe APIs only, retain capability-relative namespace and qualify whole-path containment, lock, sync and replace guarantees on the profile; refuse writable deployment where race-free requirements cannot be established. Never infer directory sync from file sync.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
PathDenied; UnsupportedHostPrimitive; SyncFailed; WriteOutcomeUnknown.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Provide approved root plus escaping symlink path; no outside bytes reached. Simulated directory sync failure after pointer replacement is not success.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Qualified ephemeral scratch custody (R064)

Use an internally generated opaque provider object under exact approved scratch root, not user cursor/path or archive filenames. Record cleanup intent and expected root/object/provider incarnation before writing. Reaper operates only on registered obsolete-attempt leases with no valid pin and current permission, using exact current handle identity and evidence old I/O cannot touch it. Accept an unlink or equivalent operation only with the provider's qualified disposal evidence; no physical erasure claim from name disappearance. If same pathname now names another object or disposal outcome uncertain, quarantine and keep original residual charge; never delete by broad prefix or age. No previous-boot scratch qualifies for query replay.

## Verified WAL and checkpoint replay boundaries (R079)

Provider qualification independently proves cross-process writer exclusion, data flush and parent namespace persistence. Surviving warm test writes or unavailable parent sync cannot certify durable mode.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AdmitExtent accepts a scoped verified opened root, expected immutable object, offset, length and total. Check offset≤total and length≤total−offset before any host narrowing, then verify grant and optional wide positioning support. At total 2^32+17, offset 2^32, extent 17 is structurally valid and may be refused by narrow host capability; extent 18 is structurally invalid even on a wide host. Wrong root handle fails before revealing member size.

## Paired interface R091 · M03

[Integration rule M03](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m03) · [Counterpart](../../../crates/samueldb-platform/src/platform.contract.md).

M03 producer for platform/src/platform: give typed root/member observations, checked bounds and proved barrier mechanics for one open identity, keeping safe path checks separate from format validity. Fixture offset 2^32 and length 17 within 2^32+17 on a narrow target is structurally valid but might require a separately qualified wide positioning path. Overrun by one fails universally without host narrowing.

## Implementation acceptance R094-ROOT-24

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-24. Against format-width total 2^32+17, offset 2^32 and count 17, perform checked containment before narrowing; classify structurally valid range separately from provider unsupported wide positions. Change count to 18 and require invalid bounds without open/read attempt. Repeat using a readable path associated with a wrong root identity; path readability does not allow access or reveal expected member size.

## End-to-end schedule R102-S01-1

[Implementation schedule S01](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#s01) · [Step 2](../../../crates/samueldb-storage-native/src/segment.contract.md#end-to-end-schedule-r102-s01-2) · [Step 3](../../../tests/integration/physical_adaptation.contract.md#end-to-end-schedule-r102-s01-3). Documentary acceptance only; not executed.

S01 filesystem phase 1: under the named synthetic native qualification acquire scoped root, authorized stage target and provider proofs; copy exact staged objects under matched handles, then separately request file and parent metadata guarantees as required. Control qualifies both; inject loss of the parent's barrier reply after conditional replacement may have landed. Return scoped uncertainty rather than new authority, close drained temporary handles but keep original attempt and required evidence for owner resolution.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

Design sign-off NotRun: run named retained native-provider qualification fixture with separate file and parent-directory barrier observations and instrumented actual capability-relative handle identity. Independent event script replaces an authorized relative name before opening or loses parent barrier after possible replace. Path substitution, file-sync-as-directory-proof or treating uncertain publication as definite refusal is no-go. Drain failed handles without rewriting occupied names or releasing unresolved operation evidence.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Require the platform owner to deliver an admitted native filesystem instance and its matching observations for file and parent-directory barriers; obtain the exact capability-relative handle before mutating any name. Return typed publication evidence or an unresolved disposition to storage. Replaced path identity or absent directory-barrier proof stops normal success; uncertain publication is not a definite non-effect.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A checked capability-relative target and observed required file and directory barriers may yield qualified publication evidence. Replaced handle identity before mutation stops without changing names; lost parent-directory proof after possible replace leaves publication unresolved. Drain only owned failed handles, preserve operation evidence, and reconcile actual persisted identity before any replay, never retrying solely because an ACK or barrier observation was lost.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Qualify exact store identity and both file and directory durability evidence as applicable before supporting the D1C operation. A successful rename or readable staging artifact cannot substitute for the configured barrier or matching parent identity. Keep stale candidates private/closed and preserve authoritative evidence instead of reconstructing a writable store from a pathname.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Native persistent files are a D1C gate, not part of volatile G1-V. The filesystem owner must demonstrate exact store/parent handle identity, file and parent-directory barrier observations and unresolved-publication handling. A readable staging file, successful rename or file-sync substituted for directory proof blocks D1C release. Do not open an unqualified writer; reconcile uncertain original publication before exact-host requalification.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Platform provides only bounded host mechanics through approved error/resource seams. It must not import native storage, WAL, recovery or core to assign logical lifecycle/status from low-level IO. Effective local filesystem/barrier observations are evidence for the qualified owner; missing directory or device proof must be returned intact rather than marking commit or existing store readiness.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

R134-H03: Under a synthetic authorized store root open a fixture member with the exact qualified mode, then substitute a handle bound to another root with the same relative object name. Independent root identities require refusal before its content can be used. Save admitted root identity and open/replace decisions; provider capability does not itself justify promotion.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L10: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L47: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-08C7E2C275D0C9F7828D-9E73E878F3 | 14 | requirement_group |
| REQ-08C7E2C275D0C9F7828D-53D0C7ED15 | 19 | requirement_group |
| TEST-08C7E2C275D0C9F7828D-2B1D6194EB | 24 | evidence_group |
| TEST-08C7E2C275D0C9F7828D-9FC8F8A341 | 61 | evidence_group |
| TEST-08C7E2C275D0C9F7828D-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/platform.md](../../../docs/implementation/crates/platform.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: AdmitExtent accepts a scoped verified opened root, expected immutable object, offset, length and total. Check offset≤total and length≤total−offset before any host narrowing, then verify grant and optional wide positioning support. At total 2^32+17, offset 2^32, extent 17 is structurally valid and may be refused by narrow host capability; extent 18 is structurally invalid even on a wide host. Wrong root handle fails before revealing member size. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Use Rust safe APIs only, retain capability-relative namespace and qualify whole-path containment, lock, sync and replace guarantees on the profile; refuse writable deployment where race-free requirements cannot be established. Never infer directory sync from file sync.; existing IDs REQ-08C7E2C275D0C9F7828D-9E73E878F3, REQ-08C7E2C275D0C9F7828D-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R128; L96: Platform provides only bounded host mechanics through approved error/resource seams. It must not import native storage, WAL, recovery or core to assign logical lifecycle/status from low-level IO. Effective local filesystem/barrier observations are evidence for the qualified owner; missing directory or device proof must be returned intact rather than marking commit or existing store readiness.; existing IDs TEST-08C7E2C275D0C9F7828D-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: A checked capability-relative target and observed required file and directory barriers may yield qualified publication evidence. Replaced handle identity before mutation stops without changing names; lost parent-directory proof after possible replace leaves publication unresolved. Drain only owned failed handles, preserve operation evidence, and reconcile actual persisted identity before any replay, never retrying solely because an ACK or barrier observation was lost. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: R134-H03: Under a synthetic authorized store root open a fixture member with the exact qualified mode, then substitute a handle bound to another root with the same relative object name. Independent root identities require refusal before its content can be used. Save admitted root identity and open/replace decisions; provider capability does not itself justify promotion.; existing IDs TEST-08C7E2C275D0C9F7828D-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-08C7E2C275D0C9F7828D-9E73E878F3, REQ-08C7E2C275D0C9F7828D-53D0C7ED15 and existing verification identifiers TEST-08C7E2C275D0C9F7828D-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Qualified safe provider accepts an approved root/lease identity and relative admitted name for bounded file access or replacement, returning exact barrier outcomes independently of logical transaction acknowledgment.

Related controlling paths: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [platform.md](../../../docs/implementation/crates/platform.md) · [provider.contract.md](provider.contract.md).


**REQ-08C7E2C275D0C9F7828D-R152-01.** The provider MUST validate the root and provider incarnation throughout a checked relative operation; a changed binding MUST NOT be treated as equivalent solely because a replacement root has the same path text.

**TEST-08C7E2C275D0C9F7828D-R152-01 (NotRun; verifies REQ-08C7E2C275D0C9F7828D-R152-01).** NotRun: qualify approved root R at incarnation 4 and stage an operation, replace registration with a distinct root at incarnation 5 using the same display name; refuse stale operation without reaching the replacement root.

**REQ-08C7E2C275D0C9F7828D-R152-02.** The provider MUST report file-content and containing-directory durability evidence independently, and an uncertain post-replacement result MUST NOT authorize a blind retry with new identity.

**TEST-08C7E2C275D0C9F7828D-R152-02 (NotRun; verifies REQ-08C7E2C275D0C9F7828D-R152-02).** NotRun: inject a lost directory barrier outcome after the provider completed content sync and replacement; require non-success or unknown result under original identity, with no fabricated directory proof and no second replacement attempt.

**Applicability:** This file owns safe platform primitive qualification; storage publication, transaction commit and writer fencing authority remain their respective owners.

**Open before D4:** Host-specific proof of race-free containment and barrier behavior requires actual qualification; this review introduces no unsafe/native workaround or new enabled host.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Applies only to the selected local synthetic G2-D1/D1C provider profile. No implementation, capability qualification, physical guarantee, new format field, or change to G1-V follows.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md).

**REQ-08C7E2C275D0C9F7828D-R159-01.** Namespace evidence MUST identify the expected post-change parent and target and reference the exact completed operation under the same admitted root and fence.

**TEST-08C7E2C275D0C9F7828D-R159-01 (NotRun; verifies REQ-08C7E2C275D0C9F7828D-R159-01).** NotRun: Synthetic rename of slot candidate under parent P; supply directory evidence for sibling Q after a successful file barrier. Require unresolved publication and preserve the original operation.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

D1C-ID1 mode3 only; modes 1/2, G1-V, existing IDs, earlier bytes and existing profile behavior are preserved. No qualification, runtime activation or new crate edge is asserted.

Primary API evidence: [Rust std File documentation](https://doc.rust-lang.org/std/fs/struct.File.html#method.try_lock) identifies try_lock as stable since Rust 1.89.0. It can be advisory/platform-specific; it does not secure a hostile root or qualify directory sync, actual media, or outstanding-I/O exclusion. Native sample uses initially proposed rustc 1.89.0 only after a real source/toolchain/target and provider dossier is reviewed.

Controlling design references: [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [92-d1c-provider-qualification-dossier.md](../../../docs/implementation/92-d1c-provider-qualification-dossier.md).

**REQ-08C7E2C275D0C9F7828D-R160-01.** D1C-ID1 MUST bind operations to an injected private synthetic root on x86_64-unknown-linux-gnu. Use safe std File/OpenOptions for existing private directories and exclusive-created names, File::try_lock on the existing stable lock anchor, checked owned reads/writes, sync_all for content and directory handles, and std::fs::rename only from a fresh same-parent candidate to its expected slot. Where safe confinement or directory barrier cannot be qualified, refuse; exclude hostile or independently mutable namespaces, unsafe, FFI and emulation.

**TEST-08C7E2C275D0C9F7828D-R160-01 (NotRun; verifies REQ-08C7E2C275D0C9F7828D-R160-01).** NotRun: With synthetic provider stubs, allow content sync but return unsupported for the directory handle sync after a possible slot rename. No reachability proof; original operation remains unresolved.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

The earlier Rust 1.89.0 safe File::try_lock stability minimum remains correct; it is not the selected toolchain. ### Corrected ID1 pinned design toolchain
Rust 1.89.0 was only the minimum availability of safe File::try_lock, not compatible with the actual selected dependency's declared rust-version 1.97. For this distinct mode3 cell, select rustc 1.97.1 (8bab26f4f 2026-07-14; official 2026-07-16 patch fixes a 1.97.0 LLVM miscompilation), native x86_64-unknown-linux-gnu build host and target, SamuelDB's own edition 2021 and resolver 2 unchanged; the external crate uses edition 2024. No change to G1-V or earlier profile build basis. Verify exact runtime toolchain and locked units before execution; no compiler is installed or invoked in this review. Primary [release note](https://blog.rust-lang.org/2026/07/16/Rust-1.97.1/) and [release manifest](https://static.rust-lang.org/dist/channel-rust-1.97.1.toml) document the chosen candidate.

Controlling design references: [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [platform.contract.md](platform.contract.md).

**REQ-08C7E2C275D0C9F7828D-R161-01.** The filesystem provider MUST distinguish safe API availability from actual corrected target/toolchain and qualified root/fence evidence.

**TEST-08C7E2C275D0C9F7828D-R161-01 (NotRun; verifies REQ-08C7E2C275D0C9F7828D-R161-01).** NotRun: safe lock API compiles but provider tuple lacks directory metadata barrier; refuse durable scope even on corrected compiler; older incompatible compiler fails selected dependency requirement before target qualification.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 223 — Native closed fixture mechanics prerequisite

**REQ-08C7E2C275D0C9F7828D-R223-01.** Private fixture provisioning exclusively creates a new root under an injected trusted closed parent with explicit cooperative writers and stable mount assertions; existing roots never adopted, and hostile/mutable namespace excluded, not secured by these checks. Fresh root/anchor/parent identities are captured; stable anchor actually exclusively locks with safe File::try_lock before other mutation. All synchronous operations bind original root/provider/qualification/fence/sequence, checked charged path bytes and exact read range. Existing regular files reject symlink/hardlink aliases; staged slot replacement uses exclusive fresh same-parent candidate, known write counts, content sync_all, exact post-rename file and parent identity, and directory sync_all before move-only receipt. Receipt retains original opened file to prevent inode reuse; only existing live fence may recheck. Potential effect without proof fences the original fixture, no retry/abort fabricated. Typed short EOF contains observed length, not partial success. No production device/power-loss guarantee or actual D1C qualification.

**TEST-08C7E2C275D0C9F7828D-R223-01 (verifies REQ-08C7E2C275D0C9F7828D-R223-01).** Actual fixture tests include real contention via two opens, same-parent rename, original content and directory barriers, exact read/short EOF, immutable duplicate refusal, stale queued operation before effect, stale receipt after replacement/reacquire, symlink/path refusal and injected missing directory barrier after possible rename leaves unresolved and blocks future fixture use. The actual scoped observations are recorded in the separate verification register; production durability, hosted CI and D1C activation remain NotRun.


## Revision 224 — Exact plain native physical fixture implementation

**REQ-08C7E2C275D0C9F7828D-R224-01.** Actual safe std active WAL file held open from exclusive initial creation and separate file/parent sync receipt. Checked exact original current extent, synchronous write_at loop with positively confirmed byte progress; interrupted retry only same original offset under work admission, ambiguous/no progress fences, no guessed offset. Opaque completed append token consumes separate exact file sync and original same-file/current fence check. Descriptor Store.meta exact named role; witness compares live owner root/fence and original physical file, retained inode handle, no hostile root qualification.

**TEST-08C7E2C275D0C9F7828D-R224-01 (verifies REQ-08C7E2C275D0C9F7828D-R224-01).** Actual fresh private WAL header write, wrong offset no submission, exact complete append and sync; inject controlled three-byte confirmed prefix of eight before uncertain result, verify actual original file and reject future admission or old barrier. Observed scoped local evidence is separately recorded. Production/host qualification, generic reopen/rotation and hosted CI remain NotRun.


## Revision 225 — Original prefix and physical reopen/staging prerequisite

**REQ-08C7E2C275D0C9F7828D-R225-01.** Exact active WAL prefix comparison validates actual same original file length and full bytes by bounded scratch chunks under current fence and checked input/work; no file operation sequence advancement or positive barrier inferred. Existing fixture inspection under retained original FixtureRoot reacquired lock checks actual exact path/parent/file metadata, reads owned measured bytes and re-establishes actual file and parent sync before opaque member observation; missing only exact checked name, no discovery or fallback. Member retains file handle/name/charged bytes, current root/fence/parent and exact file identity, stale or replaced handles refuse recheck. No arbitrary path adoption, hostile namespace assurance, reopen writable capability or power-loss/device qualification.

**TEST-08C7E2C275D0C9F7828D-R225-01 (verifies REQ-08C7E2C275D0C9F7828D-R225-01).** Actual selected prefix tests reject wrong byte and short prefix, preserve prior append barrier, inspect existing file bytes under original and reacquired fences, stale original observation refuses, verified missing exact name; prior barriers and unknown-prefix controls retained. Actual scoped local evidence is recorded separately; production/host qualification, positive non-genesis slot publication and writable reopen remain NotRun.


## Rev226 — exact physical retirement and reinspection

**REQ-08C7E2C275D0C9F7828D-R226-01.** Retirement consumes the sole ActiveWal handle (even on failure) and independently compares actual complete bytes and original namespace under the same fence before retaining only a read-only ExistingMember with file and parent barriers. The retired proof has no append/recreation conversion. Rechecking a retained member MUST compare actual exact bytes, not merely original inode/extent, and recheck current name/parent afterward. Originally absent parity slots MUST still be absent. No power-loss or semantic closure claim.

**TEST-08C7E2C275D0C9F7828D-R226-01 (NotRun in design; verifies REQ-08C7E2C275D0C9F7828D-R226-01).** Real append and separate barrier then consume original handle; check exact retirement bytes; same-name recreation refused, same-length corruption and later-fence replay denied, formerly absent slot occupied denied; checked resource settlement and private proof compile-negative. Actual execution evidence is held separately.


## Rev228 — actual genesis anchor and first physical reserve

**REQ-08C7E2C275D0C9F7828D-R228-01.** Under the same current retained closed fixture root, a receipt may retain a second handle to exactly the original observed file; cloning the file descriptor does not reissue a barrier, identity, generation or role. Read receipt bytes independently under a charged grant and check current original name, identity and length before/after. Initial fixed-length WAL header comparison permits greater extent without inferring completeness, verifies stable physical identity and extent under same fence. No arbitrary-root or external concurrent writer qualification.

**TEST-08C7E2C275D0C9F7828D-R228-01 (NotRun in design; verifies REQ-08C7E2C275D0C9F7828D-R228-01).** Actual Native genesis fixture detects changed same-length metadata, manifest, CURRENT and unexpected B slot; readback resource custody and prior exact-prefix/retirement tests. Actual execution evidence is separate.


## Revision 239 — Real write-loop process interruption

Under the specifically admitted d1c-process-crash-verify selector, the original active-file append path admits a strictly positive partial prefix cutoff strictly below the original full payload length. It runs the existing actual write_at loop on the exact original offset/object/fence, then preserves original submission uncertainty by poisoning the root. No post-write truncation, simulated byte image, complete append, file sync, positive barrier or new writer is introduced. Zero/full/out-of-range cut requests refuse before write. Ordinary append_wal path remains unchanged.

**REQ-08C7E2C275D0C9F7828D-R239-01.** Preserve the stated isolated original process verification boundaries and refuse unqualified runtime or receipt promotion.

**TEST-08C7E2C275D0C9F7828D-R239-01 (NotRun in contract; actual local verification recorded separately).** Observe exact prefix and incomplete frame in actual disposable child fixture; negative invalid cutoff refuses, ordinary original write/barrier and cleanup regressions remain independently verified.


## Revision 240 — Selected non-adopting captured read-only fixture

Only the existing default-off d1c-process-crash-verify adjunct exposes DisposableReadParent. It exclusively creates a fresh 0700 disposable parent; an arbitrary existing path cannot be bound or adopted. The fixed private store child, root/manifests/data/wal directory and lock descriptor identities (dev/inode, owned uid, exact private permissions and hardlink refusal) are captured while an actual exclusive writer makes the independent shared-lock probe Busy. Each explicitly named original target captures its read-only descriptor identity or exact absence with independent writer-Busy checks before and after; no bytes or sync at capture. After the process ends, the same captured descriptors permit a genuine shared anchor lock only. Changed parent/root/member/anchor, hardlinks/aliases, newly present absent slot and unqualified path races refuse. Reading is restricted to the captured named targets, and retains exact charged name and payload plus original file descriptor. All current names, held identities, byte contents and lengths are independently rechecked under shared lock; no file sync, write, truncate, repair, Fence, RootWitness or ExistingMember conversion follows. Errors explicitly dispose independently known charge envelopes; unresolved accounting remains a failure. This remains the earlier admitted cooperative/stable-mount disposable fixture assumption, not adversarial OS confinement or ordinary provider authority.

**REQ-08C7E2C275D0C9F7828D-R240-01.** Preserve the stated exact non-adopting selected read-only fixture boundary, refuse unqualified identity/content changes and confer no production provider or writable authority.

**TEST-08C7E2C275D0C9F7828D-R240-01 (NotRun in contract; actual local evidence recorded separately).** Capture during live writer then require Busy before actual SIGKILL; acquire shared read and exclude competing exclusive lock; exact original held member identity and bytes, reject replaced anchor/root/byte-identical first-read member, changed bytes/hardlink/absent-slot appearance, prove independent charge settlement. Late capture without original live writer refuses.


## Revision 245 — exact local read fence disposition and original append obligation

**REQ-08C7E2C275D0C9F7828D-R245-DRAIN-01.** A retained ExistingMember MUST bind the original fence, original parent/file identity, complete retained bytes and original Resource ledger for both name and bytes. Reject a foreign grant before work; current recheck compares actual same named file/extent/bytes, then rechecks live original fence. Existing member inspection independently rechecks actual retained bytes and exact namespace after observed synchronization. Checked failure disposal of temporary read/path/name/content charge remains explicit wherever backing is known; no unchecked success after accounting failure. Exact short read observes stable original file/extent, returns known ShortEof only after checked disposal and live fence recheck, not an invented full byte extent. File descriptors and backing are locally consumed; no new provider or durable authority. Safe std File drop gives no OS-close status.

A completed synchronous WAL write without its exact same-fence file barrier retains one original pending append obligation. No new write/replace/inspect/range sequence may begin before actual checked barrier success. Require exact original pending append token and actual same file/current extent before and after file sync. A failed barrier poisons the original root, and abandonment of a completed unbarriered append on fence drop poisons it; do not retry, reset, promote or acquire another fence as if settled. Unsubmitted prepared replacement remains a separate existing state; an ordinary abandoned unsubmitted candidate is not a possibly submitted append. A terminal explicit local release must refuse either pending state.

Fence::release_read_checked consumes the original local fence with exact expected RootWitness, same current original anchor/namespace and all four original internal parent identities, no pending replace or WAL append, then expressly checks the stable Safe Rust std::fs::File::unlock result. Failure poisons exact original root; successful local unlock and consumed File do not attest OS close, historical authorization, retained-member collection cleanup, physical persistence/power-loss, or a real provider drain. Native owning member collection must independently revalidate and explicitly release all its retained members before this terminal local fence call. The closed/cooperative/stable private fixture assumptions remain governing; do not claim hostile-parent/mount/writer confinement.

**TEST-08C7E2C275D0C9F7828D-R245-DRAIN-01 (NotRun in design; verifies REQ-08C7E2C275D0C9F7828D-R245-DRAIN-01).** Reproduce retained member incorrectly accepting foreign Resource ledger and completed unbarriered append allowing another operation on preceding code. Exact positive same-ledger member, true checked original local unlock against independent contender and later reacquisition; wrong successor witness, changed parent, pending append and queued replacement release refuse. Actual bounded work-window read/inspect cases settle known backing without leaked charge. Existing native, checkpoint and process-crash fixture regression must remain exact. Evidence separate; no qualification of public provider drain.


## Revision 246 — distinct actual local read namespace retention

**REQ-08C7E2C275D0C9F7828D-R246-RETENTION-01.** The exact local synchronous member drain and cooperative namespace retention are distinct. After the Native owner independently settles all original retained members, Fence::retain_read_checked consumes the original Fence without unlocking. ReadRetention is move-only, has no read/write or Fence conversion, holds the actual original exclusive cooperative lock, and exposes only exact RootWitness recheck and checked terminal release. Each recheck checks the same original root, anchor and four internal parent identities and refuses pending append or replacement. A foreign witness refuses without consuming the original. A failed actual original check irreversibly marks retention failed; later restoration does not qualify it. Abandonment or failed consuming release poisons the original root. Only explicit terminal checked release unlocks and consumes the local handle; host owns determining its terminal gate. This neither asserts OS close status nor claims independent member drain, authentication, provider-wide power-loss or adversarial namespace protection. No new arbitrary scope, cap, allocation or dependency.

**TEST-08C7E2C275D0C9F7828D-R246-RETENTION-01 (NotRun in contract; actual evidence separately).** Actual retained original lock excludes independent contender before and after recheck, unlock only after explicit terminal release. Foreign and successor witness, pending/queued, changed parent and anchor, restored namespace and abandonment controls; check independent charge settlement and ordinary process-crash regressions. No live provider authority.


## Revision 247 — bounded actual fresh isolated copy staging

**REQ-08C7E2C275D0C9F7828D-R247-STAGING-01.** The existing actual original Fence is borrowed throughout one exact LocalRestoreStage and the original opaque Resource attempt lineage is checked before any work. Destination is an exclusively created fresh directory under a same-device checked existing parent, not the source or any descendant, existing target, symlink ancestor or adopted database path. Capture original source containing parent at staging admission (no claim about prior bootstrap), recheck both source and destination parent identities, original source anchor and internal directories and all current target names. Retain actual own target directory exclusive lock and handles. Closed private parent, stable mount, all writers cooperative remain necessary; no descriptor-relative hostile namespace exclusion is claimed. Admission charges exact expected member count before creation; provider-generated flat decimal ordinal names never originate from archive metadata, no CURRENT or Store.meta target publication. Each sequential unique member uses create_new, exact original borrowed expected bytes, file sync then directory and parent sync, original inode/length/link-count and independent full-byte readback, then complete identity recheck. No arbitrary semantic count bound beyond actual Resource/fallible native capacity. Exact complete roster requires count and every expected name and bytes; extra, absent, changed or aliased members refuse. Readback is charged, independently rechecked and settled. Foreign lineage/repeated ordinal preflight is nonmutating. Possible mkdir or member submit failures remain unresolved with original incomplete directory and bytes untouched; no removal, retry, repair, adoption or overwrite. Failed actual staging checks latch refusal; explicit local release independently settles owned member handles/accounting and directory unlock despite failed verification, never implies physical rollback or successful restoration. Local staging eligibility does not create FixtureRoot, writable open, recovered source authority, promotion, policy or production power-loss guarantee.

**TEST-08C7E2C275D0C9F7828D-R247-STAGING-01 (NotRun in contract; local evidence recorded separately).** Actual isolated target writes and independent exact readback with independent contender lock; source/descendant/existing/alias target, foreign original grant, repeated ordinal, extra/missing member, same-length byte corruption and same-byte replacement, hardlink, destination and source containing parent replacement, bounded actual failed submission preserves incomplete bytes and refuses retry. No live result or promotion.


## Revision 248 — exact retained destination readback and original disposition

**REQ-08C7E2C275D0C9F7828D-R248-READBACK-01.** After exact complete original stage verification, capture_readback independently reads each actual destination member into charged backing, preadmitting the exact member vector and disposing all nested backing explicitly on known failure. The move-only LocalRestoreReadback retains an exclusive borrow of the original stage and both cooperative actual source/destination locks. Only immutable borrowed ordinal bytes are exposed; no raw buffer conversion, writable open or public result. Multiple independent captures may occur only after previous checked disposal. Actual source and destination identity, all parent/name identities, roster completeness and full-byte recheck can run while borrowed immutable readback bytes remain live; original checks failing are sticky, including if a pathname or bytes later appear restored. A semantic owner must finish replay and dispose its dependent borrows before finish_checked consumes readback, performs exact final actual recheck and explicitly settles all nested charges. Semantic refusal/cancel must use discard_checked, which disposes known local charges and latches stage failed. Unchecked readback drop cannot qualify later stage verification. Foreign read/recheck refuses without mutation; try_finish_checked and try_release_checked return the exact still-held original owner intact on foreign grant, no lock/charge disposition; matching original grant can then settle. The existing consuming foreign-refusal entry points forfeit the original token, return Denied, explicitly retain unresolved original accounting (all readback nested charges or stage vector) and latch stage failed where retained; no checked unlock or semantic settlement claim, no rollback/deletion/rehydration. Known ordinary matching disposition still independently settles owner-owned backing and actual unlock even when physical verification refuses; incomplete stage remains inert. No semantic or physical provider authority, no new arbitrary limit, no production release/promotion.

**TEST-08C7E2C275D0C9F7828D-R248-READBACK-01 (NotRun in contract; local evidence separately).** Actual two independent complete destination captures, source/destination lock contenders held until correct terminal, mutation/replaced root during replay and sticky restored bytes refusal, discard and abandonment, foreign recoverable intact tokens and terminal forfeiture ledger fence, bounded partial readback cleanup; compile-negative stage release and readback disposal while borrowed facts live. Local scoped tests do not attest semantic replay or production authority.


## Revision 249 — exact inert local no-overwrite candidate marker

**REQ-08C7E2C275D0C9F7828D-R249-MARKER-01.** Under actual original complete LocalRestoreReadback, the existing closed/cooperative/stable fixture owner may conditionally publish one inert diagnostic marker. Require exact original attempt lineage, exact same member slice identities/extent and complete roster, not detached equal byte copies; fixed provider-owned names candidate-pending and candidate-ready, neither CURRENT nor an archive-derived path. Platform does not own semantic marker content or authorization. Recheck actual original source anchor/root/parents, destination identities and all expected member bytes before creating a fresh pending file, write complete bytes and sync file and directory/parent, independently compare pending actual bytes. Recheck entire exact original roster before safe no-overwrite std::fs::hard_link creates candidate-ready with the exact synced inode; independently check both names and nlink=2 and count, directory sync and original roster/source recheck, then remove only exact original pending name. Sync final marker file metadata and directory/parent, independently read actual final bytes into retained charged backing and compare original bytes/nlink1/name/extent, complete roster and exact source/destination after observation. LocalRestoreMarkerObservation holds borrowed actual reread bytes and cannot survive original readback. Stage final checks include only original members and this exact marker; pending name must be absent. Foreign or detached roster or repeated publication refuses without overwriting. Once possible submission begins, partial write, link, barrier, cleanup or postcheck failure returns unresolved, latches failure; no automatic retry, rollback, overwrite or re-adoption. Existing target including byte-identical marker refuses successor. Marker remains inert even after complete bytes or apparent synced state without original retained successful observation. Released marker backing settles with original stage; foreign consuming forfeiture retains unresolved marker and member/readback accounting, no semantic authority. No OS-close/power-loss claim or hostile namespace guarantee. Actual private process-interruption controller executes serially on its specific ignored target to avoid concurrent fork/exec descriptor inheritance between unrelated lock tests; child entry ignored ordinary enumeration, neither ignored as test pass.

**TEST-08C7E2C275D0C9F7828D-R249-MARKER-01 (NotRun in contract; local evidence separately).** Actual exact borrowed roster and marker reread; foreign/copied roster, preexisting marker, changed/replaced/aliased ready file, duplicate publication refusal, bounded known/possible submission failures preserve original pending/ready bytes and no retry. Real isolated process exit after partial pending write, pending sync, two-name hard link, own pending removal, prior to final observation; inspect exact names, inode link counts, bytes and source preservation without successor adoption. Compile-negative marker observation cannot survive readback. No production authority.


## Revision 250 — actual isolated selected-only read-only scratch layout

**REQ-08C7E2C275D0C9F7828D-R250-READONLY-SHAPE-01.** For Doc79 isolated read-only scratch only, Fence::materialize_readonly_layout accepts one exact original borrowed same-attempt source fence and a Native owner supplied selected roster. Platform validates exact one Store.meta and one selected parity CURRENT, distinct provider-safe non-root names via Name; denies fabricated opposite CURRENT or arbitrary root entries. Semantic payload and role authority remain Native/Backup. Destination exclusive fresh directory under checked same-device disjoint parent, denies source/descendant/existing/symlink aliases; retain original source containing parent at admission, target containing parent, root and fixed manifests/data/wal directory identities and exact exclusive cooperative target lock anchor. Source lock stays held while target owner borrowed. Before possible creation reserve actual roster vector; checked create_new only, full member file sync, directory sync, root and containing parent sync; actual independently opened read-only handles and actual fresh charged byte readbacks, exact original bytes/inode/extent/link count/mode. No original writer handle conversion. Full readback verifies exact per-directory roster and all original source/target identities, independently compares every file and no extra absent parity. Fresh repeat read_member independently reads actual retained file; distinct caller-owned charged local copies remain diagnostic and host must retain target/source while semantic replay runs. No arbitrary member cap; checked exact count and Work/Memory admission. Sticky original check failure, foreign lineage preflight nonmutating, recoverable try_release_checked returns owner intact on foreign; consuming foreign retains unresolved original nested charges, no checked unlock claim. Known matching failed/discard disposition settles owner-owned backing and actual target unlock but never implies rollback. Incomplete possibly created target is left inert and cannot be retried/adopted, even as a matching byte copy; ordinary FixtureRoot provisioning and writable open do not accept existing directory. Copies include selected CURRENT only in this private scratch shape; never publication, ordinary recovery opening, new StoreID, fake predecessor, writer admission, permanent old writer exclusion, relocation or production power-loss guarantee. Closed cooperative stable private fixture assumptions govern; not hostile path confinement. Additionally LocalRestoreMarkerObservation borrows exact original marker input and consumes one-shot into_actual_bytes only on identical original slice identity, not an equal detached marker. Diagnostic bytes still have no authority.

**TEST-08C7E2C275D0C9F7828D-R250-READONLY-SHAPE-01 (NotRun in contract; scoped local evidence separately).** Actual same original source/target lock contention and independent twice readback; selected parity only, fresh source/descendant/existing/alias and duplicate/root roster refusal, changed/replaced target, extra opposite slot, hardlink, containing parent/anchor replacement, foreign return and matched release, bounded real incomplete stage preservation and no adopter. Compile-negative writer conversion and source release while target borrowed. Exact originating marker input pointer vs equal detached copy refusal. No ordinary public writable/restore authority.

The private selected process controller and child are separately ignored during ordinary enumeration, and the controller is explicitly run with the exact test filter and one test thread. Observe actual child exit without Drop at synced empty shape/lock, partial Store.meta, complete synced Store.meta before its directory observation, complete copied shape before last independent readback, and final full directory synchronization before retained owner observation. Original source remains unchanged; both ordinary provision and separate selected-layout creation refuse existing target even if all bytes complete. This is process interruption only, not power-loss durability.

Rev250 integrated fixture allowance correction: the positive two-fresh-readback layout test budgets its cumulative path backing separately. Checked temporary child reservation settlement does not refill original attempt MemoryBytes/RetainedBytes/WorkUnits. Longer runner paths can exhaust a shared small positive test envelope even with WorkUnits remaining. Increase only that test-local allowance; all operational admissions, actual resource failure windows and negative shortage controls remain unchanged.


## Revision 251 — actual detached private archive source custody

**REQ-08C7E2C275D0C9F7828D-R251-DETACHED-ARCHIVE-01.** Doc79 detached immutable archive inspection needs no live database Fence. DetachedArchiveFixture accepts only actual newly created private root under checked existing non-symlink-ancestor parent and exact original Resource attempt; independently expected immutable raw archive bytes remain borrowed. Fixed lock and archive-b1 file names only, no Store.meta/CURRENT or FixtureRoot adoption. Exclusive create, complete write, file permission mode0400, file/root/containing-parent sync, independently reopen read-only and compare actual extent and full bytes into charged backing. Retain actual root/parent/anchor/archive identities/modes/link count and actual exclusive cooperative anchor lock; check original complete two-name inventory, same current named identities, full actual bytes and containing namespace before and after observations. Original physical failure latches refusal even if bytes restored; foreign attempt nonmutating. Existing/partial archive directory never adopted, repaired, truncated or overwritten. Target selected readonly materialization reuses existing private exact namespace/source abstraction as concrete retained detached Archive variant; no public trait, no writer Fence conversion. Every target roster member must be exact nonempty borrowed subview of the retained actual archive backing (checked pointer offset/extent, exact slice identity), not independently equal bytes. Native and Backup separately prove exact canonical member roles, declared archive digest and semantics. Keep original source borrowed and recheck complete actual source and target throughout two independent target readbacks/replay; target remains disjoint same-device selected-only existing private layout, no opposite CURRENT or ordinary writable open. Original source cannot release while target borrowed. Recoverable try_release_checked returns original owner intact on foreign; consuming foreign retains unresolved original backing, no checked completion. Matching original disposition verifies then independently settles known local backing/lock even on failure; no rollback or production authority. No arbitrary semantic size/count cap; actual input/work and memory admission checked. Closed cooperative stable private source/destination fixture only; mode0400 and held lock do not attest external immutable-provider qualification, hostile namespace exclusion, OS close/power loss or permanent old writer exclusion.

**TEST-08C7E2C275D0C9F7828D-R251-DETACHED-ARCHIVE-01 (NotRun in contract; scoped actual evidence separately).** Real detached archive no live database, actual mode and independent raw backing, source/target lock contenders and twice independent target reads; source/descendant/existing and equal detached slices refuse; actual same-length corrupt/restore, same-content replacement, root alias, hardlink, foreign source/target return and checked matching disposition; bounded failed source creation preserves bytes without adopter. Compile-negative ordinary writer conversion and source release with target active. Prior marker and selected-layout actual process controllers regressions retained.

The private selected actual detached-source process controller is separately ignored in ordinary enumeration with its private child; run controller exactly with one test thread. Cut after fresh root/actual anchor file, actual partial archive write, complete read-only synced archive before containing-directory observation, and fully synced source namespace before original owner readback. A real process exit without destructor leaves observable exact prefix or complete bytes; neither another detached fixture provision nor ordinary database provision adopts any existing namespace. No power-loss, external archive immutability or provider qualification follows.


## Revision 252 — selected local independent authority journal mechanics

**REQ-08C7E2C275D0C9F7828D-R252-AUTHORITY-JOURNAL-01.** Actual selected local third-root authority journal mechanics only. Capture two original pre-provisioned physical endpoint identities/root/parent/anchor and exact same fixture scope; require distinct roots, no ancestor nesting, exclusive new authority root outside both source/target roots, exact original retained containing parent/root/anchor, no arbitrary existing-path adoption. Root identity local domain SDB-FIXTURE-ROOT + dev/ino big-endian projection, not a production StoreID or provider identity. Original process-shared exclusive lock binds LocalAuthorityGuard to actual current record; guard remains held through independently qualified host-mediated effects, same owning ledger for Native descendant attempts. Recheck exact current physical record/namespace and both endpoint identities, exact Effect Fence root/provider/qualification, actual anchor and all internal parent identities before effects; no permission inferred from record or root labels. Opaque Registry bytes not parsed here. Private internal journal envelope SDBAJL01 uses 48-byte fixed header with generation/predecessor extent/payload extent and original predecessor dev/ino, full exact predecessor and current payload bytes. Initial previous extent zero/id zero. Nonwrapping next generation exactly previous+1, no gap, no mutable current slot or overwrite. Actual complete pending write/file and directory sync, independent exact pending bytes, atomic no-overwrite hard-link immutable final generation name, verify two-name same inode/extent/link count, remove only exact own pending, actual file+directory/parent sync and independent complete verified chain scan. Every predecessor identity and full bytes independently match prior generation, reject noncontiguous roster, malformed/torn/foreign/extra/pending files, rollback below retained last known and same-byte retained current or predecessor replacement. No arbitrary semantic count cap; checked Resource allocations/work only, no callbacks. Exact full expected current bytes and generation under guard required for append/resolve; uncertain append latches original guard, no implicit retry. Original retained owner reacquire exact known original complete next under process lock can resolve lost reply; unresolved partial/two-name pending remains refused. Retain known local original identity; does not attest independent rollback resistance against coordinated media rewrite, external production durability, hostile path, permanent old writer exclusion or semantic transition approval. Local explicit backing/unlock settlement no authority; consuming foreign grant retains unresolved backing. No ordinary writer path changes. Private process child only rebinds exact trusted-parent captured original root, endpoint, anchor and initial record identities/expected bytes in isolated test, never public path adoption.

**TEST-08C7E2C275D0C9F7828D-R252-AUTHORITY-JOURNAL-01 (NotRun in contract; local actual evidence separately).** Explicit selected default-off ordinary profile boundaries, distinct actual endpoint/third-root identities, full predecessor/generation comparison, actual competing lock, stale/wrong equal generation, torn/pending/foreign and same-byte original/predecessor replacement, removed latest/root/endpoint refusal. Trusted-parent exact retained original journal process controller performs independent actual contender and child interruptions with partial pending, complete synced pending, dual names, synced no-pending before observation, and lost reply after current exact record verified; parent resolves exact complete original next and refuses stale/wrong predecessor, incomplete earlier states. Controller and private child ignored ordinary enumeration, controller explicitly serial. No production authority or power-loss claim.

## Revision 253 — independently retained original-operation journal witness

**REQ-08C7E2C275D0C9F7828D-R253-HISTORICAL-JOURNAL-01.** Under an exact current LocalAuthorityGuard and same Resource ledger, retain_witness independently clones the actual read-only original record descriptor, checks its original inode/device, immutable mode/link count and extent, allocates checked charged backing for the complete independently read envelope (not merely semantic payload), then verifies that envelope and the original guard record against a fresh complete contiguous chain scan while the process-shared journal lock remains held. The move-only LocalAuthorityWitness borrows the original live journal, not a newly rebound path or a detached digest. Retain exact original header, predecessor identity and full predecessor bytes, payload and original file identity. The journal owner cannot be released while any witness borrows it. No guard, fence, receipt, transition capability, semantic result or write operation can be derived from a witness.

Historical resolution accepts the original witness and exact original generation and payload, not a new operation identity or current-only guess. Check same original journal and Resource ledger before work, then acquire the actual original process lock, recheck the complete current chain from exact initial generation through latest generation without gaps, pending or replacement, including the witnessed generation. At the witnessed member, both the retained original open descriptor and independently observed current member must match exact original identity, extent, link count, mode and every captured envelope byte. Recheck namespace, settle temporary backing, check lock unlock and record the latest observed local generation/identity without issuing a current guard. A wrong generation/payload or foreign grant refuses; a cooperative contender refusal before lock does not invalidate historical evidence. Failure during locked actual observation latches the witness; later apparent restoration does not qualify it. Checked release consumes only original retained local backing and descriptor; a consuming foreign release retains unresolved original accounting. No new dependency, default selector, arbitrary numerical bound or existing-journal path adopter. Retained witness supplies local evidence only; no production rollback-resistant trust or independent authority, permanent writer exclusion, OS-close/power loss, typed Registry semantic resolution or production release. Cooperative private stable-mount constraints remain.

**TEST-08C7E2C275D0C9F7828D-R253-HISTORICAL-JOURNAL-01 (NotRun in contract; local execution evidence separately).** Exact current witness, simultaneous local contender before guard release, wrong original generation/payload and foreign ledger refusal, successful original historical observation after complete later record, ordinary historical generation acquisition refusal. Coordinated same-byte intermediate record replacement plus rewritten successor predecessor identity makes ordinary complete chain scan appear locally consistent; independently retained original descriptor and envelope must refuse. Actual selected independent child contender refuses, then independently completes later successor and exits without returning reply; original trusted parent witness resolves earlier original generation under actual current lock, never grants stale writer authority. Unit and process tests explicitly settle original Resource ledger to zero; compile-negative witness to current guard conversion. Private process controller must run explicitly serial; no production authority.

## Revision 254 — actual dual-endpoint local exclusion under journal guard

**REQ-08C7E2C275D0C9F7828D-R254-QUIESCENCE-01.** Capture all four exact provisioned endpoint directory identities (root/manifests/data/wal), not only root and lock anchor. Actual local journal namespace verification must recheck both original retained roots and containing parent, each named original subdirectory and anchor, and reject changed internal directory even if endpoint root identity is unchanged. Trusted test-child rebind includes exact saved parent/root/anchor and internal-directory identity roster supplied by surviving original process, never path adoption.

LocalAuthorityGuard::acquire_quiescence requires exact live current record under third-root lock and matching Resource ledger. Attempt nonblocking exclusive lock of original source anchor then exact original target anchor; source or target contention refuses, target failure independently unlocks acquired source, source unlock failure fences original guard. Recheck both exact held descriptors/anchor identity/link count and complete original endpoint namespaces plus original journal current chain after acquisition. LocalAuthorityQuiescence retains mutable borrow of original journal guard and both actual original endpoint locks. It has no FixtureRoot/Fence conversion, does not expose writer handles or create semantic transition permission. It excludes ordinary current guard append/release during its lifetime. Opaque compare_append under quiescence rechecks exact identities/namespace/full current journal before append and after independently verified new record; returns unresolved if post-submit exclusion check fails, never claims rollback. Registry remains responsible for allowed phase transitions and original operation identity, and Native/host must independently attest earlier outstanding effect and writer drain; lock availability alone cannot attest historic drain. Abandoned or failed scope latches original journal guard; explicit checked release independently checks and unlocks both endpoint descriptors, and failure cannot authorize continuation. No arbitrary existing path, new dependency, unsafe code, new feature or default activation. This is real cooperative local momentary exclusion only, not permanent old-writer exclusion, production rollback-resistant monotonic external authority, provider qualification, semantic authorization, power-loss assurance or TargetAssigned activation.

**TEST-08C7E2C275D0C9F7828D-R254-QUIESCENCE-01 (NotRun in contract; execution evidence separately).** Actual independent endpoint locks refuse quiescence; partial acquisition on target contention releases original source lock. Quiescent scope excludes both real endpoint contenders and permits only exact successive opaque CAS. Changed target inner directory while root remains unchanged refuses next append; restoration cannot qualify failed scope. Abandonment fences guard. Compile-negative current writer conversion. Real independent parent-held scope denies independent child source and target locks; later exact gen4 record with retained original witness, independent exact child holds both endpoint and third-root locks through verified gen5 target-prepared record then exits without reply; original surviving parent resolves exact earlier retained records and reacquires exact current gen5 quiescence. No writer activation, no production qualification.

## Revision 255 — exact physical source and target closed-cut custody

**REQ-08C7E2C275D0C9F7828D-R255-CLOSED-CUT-01.** Under exact LocalAuthorityQuiescence, capture_closed_cut borrows two separately supplied original expected rosters and all three original actual cooperative locks. Native/Backup/Registry owners must separately qualify exact semantic role, checkpoint/WAL extent, complete closed transaction/temporal cut, typed authority record and phase; Platform does not infer them. Use existing validated RestoreLayoutMember names (Store.meta, either or both CURRENT slots, named non-root member); no arbitrary root names, no caller path adoption. Allow zero physical members when exact actual layout is empty beyond the fixed anchor and three subdirectories; this does not assert semantic validity. Reject duplicate names, checked count overflow or Resource admission failure, missing/extra member, unexpected opposite slot unless explicitly part of supplied roster, symlink/alias/hardlink, altered file extent, mode or bytes. Track exact counted inventory per each original directory, validate each unique expected name and independently recheck all original endpoint identities. Reserve checked charged descriptor vector for each full roster; retain independently opened original read-only descriptor, device/inode and exact private mode0400/0600. No new uncharged variable-length allocation or complete byte copies: compare every expected byte in bounded stack chunks, charged exact input/work for both held and independently reopened descriptor, exact original mode/link count/extent before observation and reopen after observation. Immutable expected slice borrows remain live throughout exact cut scope.

Opaque compare_append through LocalAuthorityClosedCut rechecks both full physical rosters and original namespaces under all three actual locks before possible CAS submission and after independently verified complete current successor. Post-submit failed check returns unresolved and fences original guard, never retries or infers rollback. New content does not follow from semantic journal record. Unchecked cut abandonment or failed actual scope check fences original guard; matching consuming checked disposal independently settles both owned descriptor vectors even on validation failure, without releasing original quiescence. Foreign recheck refuses without mutation; consuming foreign release retains unresolved vector accounting and fences original scope, no successful disposition claim. No fixed semantic count bound or new dependency, no default activation. Exact original member physical comparison and cooperative momentary exclusion are not proof of historical host drain, durable recovery/power-loss, unrestricted hostile-path protection, external rollback-resistant monotonic authority, permanent old-writer exclusion or target writer activation.

**TEST-08C7E2C275D0C9F7828D-R255-CLOSED-CUT-01 (NotRun in contract; separate executed evidence).** Actual source meta/both CURRENT and WAL files; separate target staged data; exact input and original physical members; wrong/omitted roster, foreign grant, data mutation and restoration, same-byte inode replacement, extra CURRENT, abandonment; no successor mutation for refused cut, original matching explicit settlement and Resource zero. Real independent higher-generation child obtains original quiescence and exact nonempty two-root cut, publishes opaque verified successor, exits without reply; surviving trusted parent retains original member descriptors/identities and exact original historical witnesses, verifies earlier records and independently captures exact same original cut after reacquisition; independent real contender refusal remains. Compile-negative conversion to quiescence/writer; no target authority.

## Revision 256 — independently retained pre-release source cut and prior WAL object

**REQ-08C7E2C275D0C9F7828D-R256-ORIGINAL-SOURCE-01.** Under exact original Fence with no pending replacement or append obligation, capture_original_cut obtains exact original RootWitness and rechecks original live namespace before and after capturing complete actual owner-supplied physical roster via AuthorityEndpointCut. Retain original endpoint parent/root/all internal directory and anchor identities, read-only original member descriptors with exact expected bytes borrowed for their full lifetime, and original Resource envelope. Move-only LocalAuthoritySourceWitness does not borrow original Fence, so it can survive consuming checked original fence unlock; it retains neither writer authority nor endpoint lock. Its mere existence is not a drain or recovery proof. No arbitrary path adoption, new feature, dependency, writer conversion or production semantics.

LocalAuthorityGuard::recheck_source_cut checks same original Resource ledger, exact original source endpoint (not target or unrelated root, exact parent/root/anchor/internal identities and provider qualification), and original root witness binding, then current exact third-root journal record. Acquire a transient actual original source anchor exclusive cooperative lock (read-only observation, no Fence construction); old writer/contender Busy refuses without semantic success. Under exact current journal and source locks independently compare full original physical roster, exact original descriptors/identity/extent/mode/link count, every expected byte, complete current original namespace; recheck current journal and explicitly unlock source. No fresh fixture root or old fence generation equality is implied. Variant under LocalAuthorityQuiescence uses already-held exact source anchor without reacquiring it and rechecks both endpoint locks. Actual locked check failure latches original witness and guard; foreign/unrelated binding refuses before mutation. Matching checked disposition releases original vector/member descriptors only; consuming foreign retains unresolved logical accounting. This proves cooperative current exact byte/identity comparison after prior owner chose to drain, not historical host effect settlement, durable recovery/power loss, independent external monotonic authority, permanent old-writer exclusion, adversarial rollback resistance or target writer admission.

Selected d1c-process-crash-verify FixtureReadInspection::matches_prior_wal independently compares original retained captured target object against an inert prior active WAL witness: original captured root device/inode, provider and qualification, WAL member role and exact retained original file device/inode; require current exact named target recheck under actual captured shared read lock and matching original Resource ledger. Do not compare a newly observed read-only lock to historical writer fence generation. No content or logical commit assertion follows from identity alone; Native separately verifies actual complete read bytes/extent and semantics. No arbitrary root adoption, new writer or production qualification.

**TEST-08C7E2C275D0C9F7828D-R256-ORIGINAL-SOURCE-01 (NotRun in contract; executed evidence separately).** Actual source pre-release retained physical cut, live old fence contention, wrong endpoint, foreign Resource grant, original checked unlock followed by independent current source recheck under journal guard and dual-endpoint quiescence, later-generation reacquisition, same-byte prior-member replacement refusal. Actual source capture retained across independent child greater-generation verified publication/lost reply then original historical/current guard reacquisition and full original physical cut recheck. Selected actual shared read inspection compares exact prior active WAL, refuses same-byte different WAL and absent non-WAL target, refuses same-byte replaced original member; verifies actual read bytes separately. Compile-negative writer conversion; no production capability.
