---
document_id: "SDB-DOC-61B706302E138E9998D0"
title: "Rust contract: crates/samueldb-ingestion/src/source.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-ingestion/src/source.rs"
contract_level: 4
design_path: "crates/samueldb-ingestion/src/source.contract.md"
implementation_path: "crates/samueldb-ingestion/src/source.rs"
parent_contract: "docs/implementation/crates/ingestion.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-61B706302E138E9998D0-813FFB0E44","REQ-61B706302E138E9998D0-6D2BA34116","REQ-61B706302E138E9998D0-R154-01","REQ-61B706302E138E9998D0-R154-02","REQ-61B706302E138E9998D0-R193-01","REQ-61B706302E138E9998D0-R196-01","REQ-61B706302E138E9998D0-R197-01"]
test_ids: ["TEST-61B706302E138E9998D0-A2E94225D0","TEST-61B706302E138E9998D0-937C5C40E8","TEST-61B706302E138E9998D0-5A1D7819C5","TEST-61B706302E138E9998D0-R154-01","TEST-61B706302E138E9998D0-R154-02","TEST-61B706302E138E9998D0-R193-01","TEST-61B706302E138E9998D0-R196-01","TEST-61B706302E138E9998D0-R197-01"]
referenced_requirement_ids: ["F36","F37","F61"]
prior_document_sha256: "4e9a2f58724aa54b012b7a61529d0b28ccdbfa3fa8842798bd66b5e158bb5e32"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8b2b41badda77e274e302ed3a32a9dc403ce723f17e1ed8e91ef29c75b9dc862"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-61B706302E138E9998D0-813FFB0E44","REQ-61B706302E138E9998D0-6D2BA34116"],"dependency":["TEST-61B706302E138E9998D0-5A1D7819C5"],"verification":["TEST-61B706302E138E9998D0-5A1D7819C5"]}}
paired_requirement_tests: [{"requirement":"REQ-61B706302E138E9998D0-R154-01","test":"TEST-61B706302E138E9998D0-R154-01","status":"NotRun"},{"requirement":"REQ-61B706302E138E9998D0-R154-02","test":"TEST-61B706302E138E9998D0-R154-02","status":"NotRun"},{"requirement":"REQ-61B706302E138E9998D0-R193-01","test":"TEST-61B706302E138E9998D0-R193-01","status":"NotRun"},{"requirement":"REQ-61B706302E138E9998D0-R196-01","test":"TEST-61B706302E138E9998D0-R196-01","status":"NotRun"},{"requirement":"REQ-61B706302E138E9998D0-R197-01","test":"TEST-61B706302E138E9998D0-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact ingestion source adapter, parser and durable job/transaction profile selection (including original receipt handling) remain outside completed baseline scope."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure synthetic ingestion/stage/workflow fixture scope approval pending; live adapters, actual Schema/Transaction/processor, media trust, persistent receipts/CAS and authorized imports held."}
approved_design_scopes: ["INGEST-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-ingestion/src/source.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-ingestion/src/source.rs` · **Owner:** [ingestion authority](../../../docs/implementation/crates/ingestion.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F36](../../../docs/implementation/features/F36.md), [F37](../../../docs/implementation/features/F37.md), [F61](../../../docs/implementation/features/F61.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized source/version descriptor, expected digest and bounded staging grant → pinned immutable source identity with coverage evidence.

This file operates inside the ingestion boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate source scope and integrity before sampling or staging, tie resumed offsets to exact same source version, and separate observed hash from trust attestation.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
SourceChanged or SourceUnavailable stops continuation and never merges chunks from differing source versions.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Change one source chunk between staging and resume; verify refusal before any destination visibility.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Interrupted exact range import (R073)

Pin sealed source digest and a qualified record-boundary inventory. Plan half-open source record ordinal intervals plus exact corresponding byte spans/digests; verify whole records, including multiline boundaries under the chosen decoder. On restart do not guess byte offset, reinterpret source under new format, or use target row count as source progress.

## Source-stable ingest and extraction (R081)

Bind a continuation to immutable source identity, exact range and qualified evidence. URI reuse or unchanged size does not authorize resume with replacement bytes; independently observed hash is not a signer claim. An unverifiable mutable source fails the precise-snapshot request before transporting the next accepted segment.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OpenImmutableSource accepts admitted immutable source reference, manifest digest and covered extent. Verify source identity and bounded exact range before reads, and transfer only the authorized frozen handle. A URL reused for different bytes is not continuation authority. Require same source and checked offset/length/digest on resume, disposing private buffers on mismatch.

## Paired interface R091 · M14

[Integration rule M14](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m14) · [Counterpart](../../../crates/samueldb-ingestion/src/validation.contract.md).

M14 producer for ingestion/src/validation: present only the admitted immutable range bytes tied to exact source identity, format edition, offset and digest. Optionally report independent provider attestations as evidence, never reinterpret claimed wall time or locale. Fixture matching URI with changed object digest returns stale scope and produces no typed rows.

## Implementation acceptance R097-ROOT-23

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D23. Start from verified immutable source scope generation g, intentionally pause after reading first 3 of 5 approved bytes. Swap same pathname referring to byte-distinct source at g+1; resume under original verified handle can read only original remaining bytes or refuse if evidence unavailable, never stitch sources. Test digest and exact extent independently, release staging without active publication on mismatch.

## End-to-end schedule R098-T07-1

[Implementation schedule T07](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t07) · [Step 2](../../../crates/samueldb-ingestion/src/bulk.contract.md#end-to-end-schedule-r098-t07-2) · [Step 3](../../../crates/samueldb-ingestion/src/import.contract.md#end-to-end-schedule-r098-t07-3). Documentary acceptance only; not executed.

T07 · Step 1 of 3, freeze immutable input. Approved exact import source has ranges [0,3) and [3,7); stream first authorized range then replace the original file alias with a byte-distinct version. A provider with valid original pinned handle can continue only against original object; otherwise stop and keep recorded original manifest, never combine original prefix with replacement.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

In R098-T07 acquire two exact approved stream ranges [0,3) and [3,7) under one immutable source revision and use a separate expected-byte fixture to verify concatenation. Substitute an equal-length range from another revision: source admission must not return continuity evidence, and handles opened for that attempt must close without affecting the authorized original.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require the approved connector and immutable source reference with exact revision and bounded verified ranges. Bind each successive read to that same reference, then hand only qualified logical bytes and continuity evidence to intake. Equal lengths, endpoint names or a later revision cannot fill a missing required span; release current fetch resources on refusal without discontinuing unrelated holds.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Verified contiguous ranges from the approved connector and immutable source revision can provide bounded logical intake. Equal byte counts from a later revision or missing continuity proof refuse without handing incomplete input off as complete. Cancellation releases only the current fetch grant and private buffers; reacquire continuity for the exact revision or start a separately approved new intake rather than combining revisions.

## Master clause reconciliation R120 M28-008

[Pinned master clause M28-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1229-L1229) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m28-008). Reviewed-partial; design only, runtime NotRun.

At the source side of import tooling, require the approved connector, one immutable revision and verified bounded range continuity before passing logical bytes to intake. Endpoint aliases, equal length or presently readable later versions are not continuation evidence. Any restart must re-establish exact lineage and scope, not merge fragments from another revision.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

For an optional logical-import connector require approved source access and matching immutable revision with independently verified range continuity before intake. Resuming a source read at a same-size later revision without proof blocks release. Leave the connector route disabled without implying all local sources are unavailable; requalify the exact source, revision, range and grants instead of splicing readable fragments.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use the approved source interface with security/resource checks and existing stream scope to validate immutable identity and range continuity. No direct platform/network/filesystem dependency can silently substitute a connector, location or revision. Intake receives bytes only with exact verified coverage; missing continuity or authorization refuses and releases current fetch reservations.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Fetch two bounded adjacent byte spans from pinned connector revision R; the control supplies the second span at equal length from R+1. Intake must reject combined continuity even if endpoint and length agree. Retain connector/revision and contiguous-span witness, exact call counts and released attempt fetch grants while preserving unrelated source holds.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R116 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L83: Release qualification relevance R125 | Review section |
| Observability | L59: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-ingestion/src/source.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-61B706302E138E9998D0-813FFB0E44 | 12 | requirement_group |
| REQ-61B706302E138E9998D0-6D2BA34116 | 17 | requirement_group |
| TEST-61B706302E138E9998D0-A2E94225D0 | 22 | evidence_group |
| TEST-61B706302E138E9998D0-937C5C40E8 | 59 | evidence_group |
| TEST-61B706302E138E9998D0-5A1D7819C5 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/ingestion.md](../../../docs/implementation/crates/ingestion.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L36–41, Implementation handoff R087; L40: OpenImmutableSource accepts admitted immutable source reference, manifest digest and covered extent. Verify source identity and bounded exact range before reads, and transfer only the authorized frozen handle. A URL reused for different bytes is not continuation authority. Require same source and checked offset/length/digest on resume, disposing private buffers on mismatch. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate source scope and integrity before sampling or staging, tie resumed offsets to exact same source version, and separate observed hash from trust attestation.; existing IDs REQ-61B706302E138E9998D0-813FFB0E44, REQ-61B706302E138E9998D0-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L90–95, Dependency and authority boundary R128; L94: Use the approved source interface with security/resource checks and existing stream scope to validate immutable identity and range continuity. No direct platform/network/filesystem dependency can silently substitute a connector, location or revision. Intake receives bytes only with exact verified coverage; missing continuity or authorization refuses and releases current fetch reservations.; existing IDs TEST-61B706302E138E9998D0-5A1D7819C5 | Review applicability and completeness |
| Failure/recovery | L72–77, Failure decisions R116; L76: Verified contiguous ranges from the approved connector and immutable source revision can provide bounded logical intake. Equal byte counts from a later revision or missing continuity proof refuse without handing incomplete input off as complete. Cancellation releases only the current fetch grant and private buffers; reacquire continuity for the exact revision or start a separately approved new intake rather than combining revisions. | Review applicability and completeness |
| Acceptance evidence | L96–102, Implementation evidence packet R134; L100: Fetch two bounded adjacent byte spans from pinned connector revision R; the control supplies the second span at equal length from R+1. Intake must reject combined continuity even if endpoint and length agree. Retain connector/revision and contiguous-span witness, exact call counts and released attempt fetch grants while preserving unrelated source holds.; existing IDs TEST-61B706302E138E9998D0-5A1D7819C5 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-61B706302E138E9998D0-813FFB0E44, REQ-61B706302E138E9998D0-6D2BA34116 and existing verification identifiers TEST-61B706302E138E9998D0-5A1D7819C5 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Approved source descriptor/version and expected digest under staging bounds -> pinned immutable identity and coverage.

Controlling and related design paths: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [pipeline.contract.md](pipeline.contract.md) · [import.contract.md](import.contract.md).

### Normative behaviour and paired acceptance

**REQ-61B706302E138E9998D0-R154-01.** Source locator MUST pin source-version identity and bind resume offsets to it.

**TEST-61B706302E138E9998D0-R154-01 (NotRun; verifies REQ-61B706302E138E9998D0-R154-01).** NotRun: Replace source using same locator and size between stages; version mismatch refuses continuation regardless of display name.

**REQ-61B706302E138E9998D0-R154-02.** Source MUST distinguish observed content digest from independently authorized trust and pickup scope.

**TEST-61B706302E138E9998D0-R154-02 (NotRun; verifies REQ-61B706302E138E9998D0-R154-02).** NotRun: Provide matching digest for source outside admitted scope; deny access without treating content integrity as authorization.

### Applicability and remaining decisions

Source verification does not grant destination publication or execute payload.

**Open before D4:** Qualified source adapters and bounded acquisition remain unverified.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Source acquisition binds identity before returning a read lease, including the exact authorized extent/version and independently required digest. A matching digest re-read from a different source generation cannot renew the original lease. A read error before full closure leaves source evidence partial; never manufacture absent suffix or empty row from timeout.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [pipeline.contract.md](pipeline.contract.md) · [import.contract.md](import.contract.md).

**REQ-61B706302E138E9998D0-R193-01.** Source admission MUST preserve immutable capture identity through EOF and distinguish loss of original lease from verified empty source.

**TEST-61B706302E138E9998D0-R193-01 (NotRun; verifies REQ-61B706302E138E9998D0-R193-01).** Acquire source S rev2 with required three-record extent, read record 1, then lose lease and reopen a same-byte S rev3 supplied by test provider. Refuse original capture completion and do not splice suffix. Drain each actual lease once.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact ingestion source adapter, parser and durable job/transaction profile selection (including original receipt handling) remain outside completed baseline scope..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Private source owner one nonzero synthetic B16 capture identity/generation, exact immutable Vec<u8> owned backing and independently admitted expected extent u64, type selector rows-tsv-v1 or opaque-media-v1. Preheld prospect capacity before fallible allocation, measure actual capacity including unused backing, charge original fixed metadata, no growth after freeze. Exact actual len matches declared else Invalid admitted capture; unavailable owner/grant Indeterminate or refused, no reopened equal bytes under other identity. Cursor checked monotonically advances within original extent, each observation paid, exact EOF only cursor=len after all required inspection. Empty rows source valid, empty opaque media valid if expected zero bytes; no path, connector, host file or implicit parser. Positive borrowed immutable input bound to original owner; cleanup only after downstream drain.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [13-sync-cdc-and-ingestion.md](../../../docs/implementation/13-sync-cdc-and-ingestion.md) · [pipeline.contract.md](pipeline.contract.md).

**REQ-61B706302E138E9998D0-R196-01.** Synthetic source MUST provide exact original immutable extent and admission scope before parsing/assembly, no cross-generation reopen or assumed EOF.

**TEST-61B706302E138E9998D0-R196-01 (NotRun; verifies REQ-61B706302E138E9998D0-R196-01).** IN-02: expected length4 and bytes complete matches, expected5 mismatch; lose original source while new same bytes different generation available, no substituted cursor. Empty explicitly declared byte source admissible. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure synthetic ingestion/stage/workflow fixture scope approval pending; live adapters, actual Schema/Transaction/processor, media trust, persistent receipts/CAS and authorized imports held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-ingestion/src/source.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): INGEST-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-61B706302E138E9998D0-R197-01.** Preserve exact approved role crates/samueldb-ingestion/src/source.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-61B706302E138E9998D0-R197-01 (NotRun; verifies REQ-61B706302E138E9998D0-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-ingestion/src/source.contract.md membership and scope INGEST-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Scoped synthetic implementation

**REQ-61B706302E138E9998D0-R234-FIXTURE-01.** Require exact nonzero capture/generation and admitted byte extent, meter copied original frozen bytes, charged fixed metadata and retained capacity, checked release, no reopening or input rebinding. Existing broader roles remain held; no repository Cargo/lock activation, actual effect, graph expansion, or release.

**TEST-61B706302E138E9998D0-R234-FIXTURE-01 (NotRun in design; verifies REQ-61B706302E138E9998D0-R234-FIXTURE-01).** Execute the exact previously approved private owner fixture acceptance in isolated selected graph, exercising positive complete scope, mismatch, cancellation/resource and cleanup where applicable. Measured compiler and runtime evidence is archived separately, not inferred from this design.
