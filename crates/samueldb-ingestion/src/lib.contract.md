---
document_id: "SDB-DOC-47E7E9129A56A49ADACA"
title: "Rust contract: crates/samueldb-ingestion/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 154
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-ingestion/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-ingestion/src/lib.contract.md"
implementation_path: "crates/samueldb-ingestion/src/lib.rs"
parent_contract: "docs/implementation/crates/ingestion.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-47E7E9129A56A49ADACA-813FFB0E44","REQ-47E7E9129A56A49ADACA-6D2BA34116","REQ-47E7E9129A56A49ADACA-R154-01","REQ-47E7E9129A56A49ADACA-R154-02"]
test_ids: ["TEST-47E7E9129A56A49ADACA-A2E94225D0","TEST-47E7E9129A56A49ADACA-55116AEEF9","TEST-47E7E9129A56A49ADACA-83E15902D6","TEST-47E7E9129A56A49ADACA-R154-01","TEST-47E7E9129A56A49ADACA-R154-02"]
referenced_requirement_ids: ["F36","F37","F61"]
prior_document_sha256: "b2deec44f24b94654acdb3e0cbae83eb9624bcd39b2ef0210216af15397d18b4"
source_revision: "Rev145"
coverage_status: "R154 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "464df18e3552a6c96af001dea23cbf10cd9548b19439cefad666aa2edee4a4f3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-47E7E9129A56A49ADACA-813FFB0E44","REQ-47E7E9129A56A49ADACA-6D2BA34116"],"dependency":["TEST-47E7E9129A56A49ADACA-83E15902D6"],"verification":["TEST-47E7E9129A56A49ADACA-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-47E7E9129A56A49ADACA-R154-01","test":"TEST-47E7E9129A56A49ADACA-R154-01","status":"NotRun"},{"requirement":"REQ-47E7E9129A56A49ADACA-R154-02","test":"TEST-47E7E9129A56A49ADACA-R154-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-ingestion/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-ingestion/src/lib.rs` · **Owner:** [ingestion authority](../../../docs/implementation/crates/ingestion.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F36](../../../docs/implementation/features/F36.md), [F37](../../../docs/implementation/features/F37.md), [F61](../../../docs/implementation/features/F61.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the ingestion boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for ingestion; bind declared sibling modules (bulk, import, pipeline, source, validation), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Source-stable ingest and extraction (R081)

Expose planning and scoped submission without ambient source access or processing on import. A capability for metadata inspection cannot be used to initiate extraction, remote fetch or publication. Unsupported parser binding returns typed refusal rather than automatic loading of application plugins.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

IngestionSurface exposes inert plan descriptions, authorized source handles and separately scoped publication. Parsing or inspecting a manifest does not resolve arbitrary remote references or create a staging directory. Test unsupported decoder or artifact scheme leaves no provider activity; approved typed import can only publish through shared transaction authority.

## Paired interface R091 · M13

[Integration rule M13](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m13) · [Counterpart](../../../crates/samueldb-migration/src/portable_archive.contract.md).

M13 consumer of migration/src/portable_archive: require named logical import mode, approved target and current import authority after verifying candidate plan and exact artifact identity. Parsing or inspecting archive cannot trigger source provider or publishes. When required mapping is unsupported, refuse before opening stage and report valid structural verification separately if policy permits.

## Implementation acceptance R097-ROOT-21

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D21. Inspect inert manifest containing a URI-like text label as data under scoped grant. Expect typed approved fields, zero fetches and no private or public stage written. Explicit import of locally authorized source then invokes approved provider exactly once under separate grant. Manifest designation matching an API name is not permission to run it.

## End-to-end schedule R102-T05-1

[Implementation schedule T05](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t05) · [Step 2](../../../crates/samueldb-ingestion/src/pipeline.contract.md#end-to-end-schedule-r102-t05-2) · [Step 3](../../../crates/samueldb-migration/src/lib.contract.md#end-to-end-schedule-r102-t05-3). Documentary acceptance only; not executed.

T05 · Step 1 of 3. Expose bounded typed intake only for the elected import profile and a pinned source/mapping generation. Control presents same identity, schema and exact representation. Negative asks ingest to install a raw snapshot as a live writable store; refuse at the façade without interpreting artifact presence as authority.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R102-T05 bind named import profile and exact approved source mapping before public intake. Offer a logically valid snapshot through the wrong physical-install request as a negative control. Read actual typed stage starts and live writer openings from their owners; valid artifact bytes are not write permission. Refusal must neither create a writable target nor reinterpret the import mode.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Accept only the named import profile and source-to-target mapping approved by the import/schema owners before opening private typed intake. Forward the admitted logical stage and its evidence to reconciliation, not to physical installation or the live writer. Wrong intake mode or missing mapping stops before stage creation; syntactically valid snapshot bytes are neither an install nor write grant.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Matching named import profile and approved mapping admit private typed intake for reconciliation. A logical snapshot presented as a physical install or an unapproved mapping refuses before opening a stage/live writer. If cancelled after private intake, settle attempt-owned resources and preserve any already transferred disposition; retry only the correct approved mode and consult the owning reconciliation/transaction evidence before duplicating an uncertain submission.

## Master clause reconciliation R120 M53-014

[Pinned master clause M53-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3051-L3051) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m53-014). Reviewed-partial; design only, runtime NotRun.

Treat data migration intake as admission to a named logical import profile, not physical installation or target writer authority. Require exact approved source-to-target mapping and scope before constructing a private stage, then transfer only its scoped typed evidence to reconciliation. Wrong mode or absent mapping stops before any target open or mutation.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Logical import admission is distinct from first G1-V lifecycle and from physical installation. The ingestion owner must demonstrate an exact named import mode, approved source mapping and target scope, plus absence of live-writer effects during private intake. Accepting a logical artifact as install authorization blocks release. Disable that route until its independent reconciliation and transaction evidence is qualified.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Expose the approved source, stage, rejection and lineage roles using existing allowed ingestion dependencies, preserving separation between logical intake and transaction-owned publication. Do not link migration, platform filesystem or storage providers into the façade to create a writer. When a selected mode, source mapping or target scope is unavailable, decline that route before opening the stage.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Use one complete approved logical stage artifact and attempt first with named logical import mode then with incompatible physical-install mode. Baseline reaches private intake only; wrong mode opens no live writer, creates no target files and produces no receipt. Retain explicit mode/qualification record and owner-stage/target-open counters instead of equating artifact validity with installation.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L53: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L27: Source-stable ingest and extraction (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-47E7E9129A56A49ADACA-813FFB0E44 | 12 | requirement_group |
| REQ-47E7E9129A56A49ADACA-6D2BA34116 | 17 | requirement_group |
| TEST-47E7E9129A56A49ADACA-A2E94225D0 | 22 | evidence_group |
| TEST-47E7E9129A56A49ADACA-55116AEEF9 | 55 | evidence_group |
| TEST-47E7E9129A56A49ADACA-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/ingestion.md](../../../docs/implementation/crates/ingestion.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: IngestionSurface exposes inert plan descriptions, authorized source handles and separately scoped publication. Parsing or inspecting a manifest does not resolve arbitrary remote references or create a staging directory. Test unsupported decoder or artifact scheme leaves no provider activity; approved typed import can only publish through shared transaction authority. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for ingestion; bind declared sibling modules (bulk, import, pipeline, source, validation), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-47E7E9129A56A49ADACA-813FFB0E44, REQ-47E7E9129A56A49ADACA-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: Expose the approved source, stage, rejection and lineage roles using existing allowed ingestion dependencies, preserving separation between logical intake and transaction-owned publication. Do not link migration, platform filesystem or storage providers into the façade to create a writer. When a selected mode, source mapping or target scope is unavailable, decline that route before opening the stage.; existing IDs TEST-47E7E9129A56A49ADACA-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Matching named import profile and approved mapping admit private typed intake for reconciliation. A logical snapshot presented as a physical install or an unapproved mapping refuses before opening a stage/live writer. If cancelled after private intake, settle attempt-owned resources and preserve any already transferred disposition; retry only the correct approved mode and consult the owning reconciliation/transaction evidence before duplicating an uncertain submission. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Use one complete approved logical stage artifact and attempt first with named logical import mode then with incompatible physical-install mode. Baseline reaches private intake only; wrong mode opens no live writer, creates no target files and produces no receipt. Retain explicit mode/qualification record and owner-stage/target-open counters instead of equating artifact validity with installation.; existing IDs TEST-47E7E9129A56A49ADACA-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-47E7E9129A56A49ADACA-813FFB0E44, REQ-47E7E9129A56A49ADACA-6D2BA34116 and existing verification identifiers TEST-47E7E9129A56A49ADACA-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Inert ingestion facade exposes typed planning and scoped submission after authorized source acquisition.

Controlling and related design paths: [ingestion.md](../../../docs/implementation/crates/ingestion.md) · [source.contract.md](source.contract.md) · [import.contract.md](import.contract.md) · [media_extract_job.contract.md](media_extract_job.contract.md).

### Normative behaviour and paired acceptance

**REQ-47E7E9129A56A49ADACA-R154-01.** Public facade MUST not activate source extraction or download during manifest inspection.

**TEST-47E7E9129A56A49ADACA-R154-01 (NotRun; verifies REQ-47E7E9129A56A49ADACA-R154-01).** NotRun: Inspect a manifest referencing synthetic remote endpoint under inspect-only grant; observe no network operation or stage creation.

**REQ-47E7E9129A56A49ADACA-R154-02.** Public facade MUST keep direct storage mutation and unqualified processor loading out of import interface.

**TEST-47E7E9129A56A49ADACA-R154-02 (NotRun; verifies REQ-47E7E9129A56A49ADACA-R154-02).** NotRun: Attempt to select unregistered media decoder using public request; refuse before provider initialization.

### Applicability and remaining decisions

Importing module does not enable runtime; publication remains owning transaction interface.

**Open before D4:** Rust surface and processor qualification evidence pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
