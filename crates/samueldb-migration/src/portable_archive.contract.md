---
document_id: "SDB-DOC-922C37F97A227EE85ECA"
title: "Rust contract: crates/samueldb-migration/src/portable_archive.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-migration/src/portable_archive.rs"
contract_level: 4
design_path: "crates/samueldb-migration/src/portable_archive.contract.md"
implementation_path: "crates/samueldb-migration/src/portable_archive.rs"
parent_contract: "docs/implementation/crates/migration.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-922C37F97A227EE85ECA-813FFB0E44","REQ-922C37F97A227EE85ECA-6D2BA34116","REQ-922C37F97A227EE85ECA-R152-01","REQ-922C37F97A227EE85ECA-R152-02","REQ-922C37F97A227EE85ECA-R173-01","REQ-922C37F97A227EE85ECA-R193-01","REQ-922C37F97A227EE85ECA-R196-01","REQ-922C37F97A227EE85ECA-R197-01"]
test_ids: ["TEST-922C37F97A227EE85ECA-A2E94225D0","TEST-922C37F97A227EE85ECA-FEAEA5B23F","TEST-922C37F97A227EE85ECA-66BC268FF8","TEST-922C37F97A227EE85ECA-R152-01","TEST-922C37F97A227EE85ECA-R152-02","TEST-922C37F97A227EE85ECA-R173-01","TEST-922C37F97A227EE85ECA-R193-01","TEST-922C37F97A227EE85ECA-R196-01","TEST-922C37F97A227EE85ECA-R197-01"]
referenced_requirement_ids: ["F61","F64"]
prior_document_sha256: "8dafb4813d7d2aa2adbcc04c77b24ba3efca69abee17b984767aa13a354363dc"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "c981d908c77c67a7b803117356d20fec5a4e6644fc8d10d9bfc77b79e87fe04a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-922C37F97A227EE85ECA-813FFB0E44","REQ-922C37F97A227EE85ECA-6D2BA34116"],"dependency":["TEST-922C37F97A227EE85ECA-66BC268FF8"],"verification":["TEST-922C37F97A227EE85ECA-66BC268FF8"]}}
paired_requirement_tests: [{"requirement":"REQ-922C37F97A227EE85ECA-R152-01","test":"TEST-922C37F97A227EE85ECA-R152-01","status":"NotRun"},{"requirement":"REQ-922C37F97A227EE85ECA-R152-02","test":"TEST-922C37F97A227EE85ECA-R152-02","status":"NotRun"},{"requirement":"REQ-922C37F97A227EE85ECA-R173-01","test":"TEST-922C37F97A227EE85ECA-R173-01","status":"NotRun"},{"requirement":"REQ-922C37F97A227EE85ECA-R193-01","test":"TEST-922C37F97A227EE85ECA-R193-01","status":"NotRun"},{"requirement":"REQ-922C37F97A227EE85ECA-R196-01","test":"TEST-922C37F97A227EE85ECA-R196-01","status":"NotRun"},{"requirement":"REQ-922C37F97A227EE85ECA-R197-01","test":"TEST-922C37F97A227EE85ECA-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure. Public AP1 exact registered literal/member schemas, container, logical root and authority coverage remain unresolved. Private U1-F is not this crate activation."}
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure independent movement-plan scope approval pending. Actual AP1 typed import, destination publication, writer fence/reverse operational history held."}
approved_design_scopes: ["MIG-MOVEPLAN-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-migration/src/portable_archive.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-migration/src/portable_archive.rs` · **Owner:** [migration authority](../../../docs/implementation/crates/migration.md) · **Origin:** [26-universality-work-packages](../../../docs/implementation/26-universality-work-packages.md).  
**Feature obligations:** [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Verified logical snapshot or AP1 inventory with authorized coverage evidence → scoped portable transfer candidate with exact member and semantic references.

This file operates inside the migration boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify artifact identity, exact required member coverage and permitted semantic mapping. Import owns separate target staging/publication; an AP1 candidate is not a physical restore decision.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt/Unsupported/Incomparable on mismatch

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Change one member or remove history reference and reject verified equivalence
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Portable archive and independently witnessed drills (R078)

Cross-host transfer demonstrates canonical inventory, scoped original receipts and profile/custody prerequisites separately despite different paths/host. Conversion needs declared migration lineage; identical bytes cannot confer source authority or writable promotion.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

StagePortableReview accepts explicit authorized archive identity, exact member inventory, authenticated pickup and declared semantic/opaque import mode. Verify all required members and typed mapping before attaching staged namespace; preserve excluded opaque semantics only under an admitted carrier. A valid archive signature plus missing mandatory schema descriptor is unqualified import, never a staged live target. Do not infer promotion or grant to export from integrity.

## Paired interface R091 · M13

[Integration rule M13](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m13) · [Counterpart](../../../crates/samueldb-ingestion/src/lib.contract.md).

M13 producer for ingestion/src/lib: provide scoped verified AP1 logical inventory and exact mapping candidate, or explicitly inert opaque metadata where separately allowed; do not claim data restore or writable adoption. An artifact parsed with a valid structural format cannot conceal missing semantic dependencies or furnish approval for ingestion. Use explicit separate P1/B1/H1 reader contracts for those formats.

## Implementation acceptance R097-ROOT-19

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D19. Supply trusted logical AP1 proof plus exact required inventory; authorized inspection returns typed structural/semantic status according to declared registry. Remove required member even with verified remaining digests, or pass physically valid B1 bytes as substitute. Refuse the claimed logical coverage and perform no restore, writer adoption or native execution. Successful AP1 evidence yields inert mapped input only where independently authorized.

## End-to-end schedule R101-T04-1

[Implementation schedule T04](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t04) · [Step 2](../../../crates/samueldb-migration/src/planner.contract.md#end-to-end-schedule-r101-t04-2) · [Step 3](../../../crates/samueldb-migration/src/migration.contract.md#end-to-end-schedule-r101-t04-3). Documentary acceptance only; not executed.

T04 · Step 1 of 3. Verify the authorized AP1 logical transfer candidate against exact member inventory and mapping references. Omit one required member in the negative control; correct hashes for remaining members cannot admit incomplete coverage. Artifact verification conveys no restore, writable state, or activation proof.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R101-T04 supply an independent expected member inventory and source authority to the logical AP1 reader. Omit one required member while retaining valid hashes for present members; inspect coverage, import-stage starts and source custody separately. Mark Fail if fully hashed remaining bytes pass as complete or if an AP1 success opens physical replay or writable restore.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Receive authorised AP1 inventory or verified logical snapshot from its existing owner. Bind source coverage and required members, verify identity and logical mapping evidence, and return only a bounded portable candidate to import. It is never a physical restore or cutover plan; missing coverage or incomparable schema stops before any live target mutation.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Failure decision: verified authorized AP1 logical inventory supplies scoped portable candidate only; healthy raw members with incomplete logical/provenance coverage fail equivalence and do not authorize writing target. Keep archive source read-only and release private validation scratch. Retry by requalifying exact artifact/projection under current grants; destination publication requires separate staged reconciliation and owner decision, never physical restore inference from AP1.

## Master clause reconciliation R120 M51-002

[Pinned master clause M51-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3006-L3006) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m51-002). Reviewed-partial; design only, runtime NotRun.

Preserve exact declared logical data semantics across AP1 portability by verifying typed inventory, provenance and required-member coverage under the same authorized scope. Readable bytes alone aren't equivalence. Transfer only the scoped portable candidate for independent reconciliation, not physical restore proof or a claim that the destination accepted all effects.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

AP1 qualified portability requires exact authorized logical inventory coverage and provenance, with refusal on missing members or source scope. Do not turn readable archive bytes into D1C/B1/H1 physical recovery or writable acceptance. Keep the request read-only and isolated unless the correct target import authority is separately proved.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use the optional archive-format direct edge only for qualified first-party AP1 byte verification; catalog/security and ingestion/transaction owners retain destination scope, staging and publication. Do not depend on raw WAL/storage or use AP1 bytes as physical restore authority. Missing logical coverage or unavailable qualified archive-format capability refuses without opening a destination writer.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Use a qualified AP1 archive with two declared logical members and complete exact provenance; compare a byte-readable archive missing one required logical companion. Only the complete case may create a scoped read-only reconciliation candidate; neither grants physical restore or opens a writer. Retain independent inventory and canonical value/provenance checks, actual candidate count and proof source was unchanged.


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
| Data model | L10: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-migration/src/portable_archive.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L65: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L41: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R123 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-922C37F97A227EE85ECA-813FFB0E44 | 12 | requirement_group |
| REQ-922C37F97A227EE85ECA-6D2BA34116 | 17 | requirement_group |
| TEST-922C37F97A227EE85ECA-A2E94225D0 | 22 | evidence_group |
| TEST-922C37F97A227EE85ECA-FEAEA5B23F | 55 | evidence_group |
| TEST-922C37F97A227EE85ECA-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/migration.md](../../../docs/implementation/crates/migration.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: StagePortableReview accepts explicit authorized archive identity, exact member inventory, authenticated pickup and declared semantic/opaque import mode. Verify all required members and typed mapping before attaching staged namespace; preserve excluded opaque semantics only under an admitted carrier. A valid archive signature plus missing mandatory schema descriptor is unqualified import, never a staged live target. Do not infer promotion or grant to export from integrity. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Verify artifact identity, exact required member coverage and permitted semantic mapping. Import owns separate target staging/publication; an AP1 candidate is not a physical restore decision.; existing IDs REQ-922C37F97A227EE85ECA-813FFB0E44, REQ-922C37F97A227EE85ECA-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: Use the optional archive-format direct edge only for qualified first-party AP1 byte verification; catalog/security and ingestion/transaction owners retain destination scope, staging and publication. Do not depend on raw WAL/storage or use AP1 bytes as physical restore authority. Missing logical coverage or unavailable qualified archive-format capability refuses without opening a destination writer.; existing IDs TEST-922C37F97A227EE85ECA-66BC268FF8 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Failure decision: verified authorized AP1 logical inventory supplies scoped portable candidate only; healthy raw members with incomplete logical/provenance coverage fail equivalence and do not authorize writing target. Keep archive source read-only and release private validation scratch. Retry by requalifying exact artifact/projection under current grants; destination publication requires separate staged reconciliation and owner decision, never physical restore inference from AP1. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R135; L96: Use a qualified AP1 archive with two declared logical members and complete exact provenance; compare a byte-readable archive missing one required logical companion. Only the complete case may create a scoped read-only reconciliation candidate; neither grants physical restore or opens a writer. Retain independent inventory and canonical value/provenance checks, actual candidate count and proof source was unchanged.; existing IDs TEST-922C37F97A227EE85ECA-66BC268FF8 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-922C37F97A227EE85ECA-813FFB0E44, REQ-922C37F97A227EE85ECA-6D2BA34116 and existing verification identifiers TEST-922C37F97A227EE85ECA-66BC268FF8 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Review a verified logical archive with exact member coverage, authorized intake and declared mapping mode, yielding inert mapped or explicitly opaque candidate material; separate ingestion owns target staging and publication.

Related controlling paths: [migration.md](../../../docs/implementation/crates/migration.md) · [lib.contract.md](../../samueldb-ingestion/src/lib.contract.md) · [coverage.contract.md](../../samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md).


**REQ-922C37F97A227EE85ECA-R152-01.** Portable review MUST preserve mandatory semantic descriptor identity when a trusted archive crosses hosts; path relocation MUST NOT replace the source schema or lineage identity with local naming.

**TEST-922C37F97A227EE85ECA-R152-01 (NotRun; verifies REQ-922C37F97A227EE85ECA-R152-01).** NotRun: move a verified logical archive to differently named host directory, present a local schema descriptor with same display name but different identity; reject semantic equivalence while retaining original verified inventory evidence.

**REQ-922C37F97A227EE85ECA-R152-02.** An explicitly admitted opaque transfer mode MUST NOT label undecoded data as successfully mapped semantics or grant writable import.

**TEST-922C37F97A227EE85ECA-R152-02 (NotRun; verifies REQ-922C37F97A227EE85ECA-R152-02).** NotRun: supply an AP1 member with valid integrity but an unqualified codec under authorized opaque carrier mode; return inert opaque classification only, and verify semantic import and writer grant counts remain zero.

**Applicability:** Portable review is neither physical restoration nor ingestion authority. Exact archive format and scope validation remain authoritative, and external source pickup requires separate authorization.

**Open before D4:** Supported mappings, reader qualification and opaque codec handling require owner-approved profile-specific implementation and actual test evidence.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 173 — Portable archive structural verification

AP1 structural candidate only. Existing typed D1C, B1/H1, protected custody and independent logical mapping profiles remain unchanged and separately qualified. No new format, implementation edge, or crypto operation.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [coverage.contract.md](../../samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [mapping_plan.contract.md](mapping_plan.contract.md).

**REQ-922C37F97A227EE85ECA-R173-01.** MUST pass AP1 structural evidence downstream as inert listed-extent inspection only; no inferred logical descriptor, freshness, external trust, source snapshot authority, or writable import. Missing qualified member schema or logical preimage/owner proof leaves semantics unevaluated, not false or complete.

**TEST-922C37F97A227EE85ECA-R173-01 (NotRun; verifies REQ-922C37F97A227EE85ECA-R173-01).** NotRun: A closed archive lists verified member bytes with an unsupported semantic codec. Retain structural result, no typed rows, import mapping, write handle or provenance qualification.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Distinguish byte capture, admitted structural inventory and typed logical transfer proposal. A structural AP1 report is inert; exact source scope and full owner-validated source type/row/receipt mappings are independent prerequisites for logical comparison or import. Unavailable codec is not an empty member. B1/H1 read-only inspection does not grant the authority to build a writable source or target.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [27-portability-conformance-and-vectors.md](../../../docs/implementation/27-portability-conformance-and-vectors.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [validator.contract.md](validator.contract.md).

**REQ-922C37F97A227EE85ECA-R193-01.** Portable archive transfer MUST preserve unsupported or unexamined semantics as unavailable, not complete or empty, and MUST NOT authorize import from byte-only proof.

**TEST-922C37F97A227EE85ECA-R193-01 (NotRun; verifies REQ-922C37F97A227EE85ECA-R193-01).** Feed a fully verified private U1 synthetic opaque member, then ask for logical row import. Report unavailable logical mapping and zero target writer dispatch. Give a qualified public byte extent without typed registry: same non-import outcome without assuming corruption.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure. Public AP1 exact registered literal/member schemas, container, logical root and authority coverage remain unresolved. Private U1-F is not this crate activation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Positive pure movement inventory plan over independently admitted structural archive evidence from exact approved profile, source/cut/schema/scope and expected role descriptors; caller supplies immutable original ordered role, digest and length inventory plus independently authorized destination scope and exact supported format role. This module never verifies hashes or trusts archive-supplied assertions, and no direct archive-format edge allowed by ceiling. Compare complete expected source inventory and projected structural evidence for exact matching identity/role/length/digest, one-to-one ordered rows, simultaneous EOF; build private destination transfer inventory of the exact original descriptor identities and proposed authorized mapped scope (distinct origin). No decoded data, typed schema or import/restore; typed unavailable explicit. Caller supplies preheld fixed vector capacity, no allocation; finite work metered, incomplete input no complete plan. Structural evidence produces positive inert transfer proposal only, not public typed equivalence, backup/persistent authority or real transfer. If profile unapproved or structural-only role unsupported, refuse before proposal.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [lib.contract.md](../../samueldb-archive-format/src/lib.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-922C37F97A227EE85ECA-R196-01.** Portable movement planner MUST positively match complete externally admitted inert structural inventory to independently authorized transfer proposal, without granting typed import or rehashing/substituting source.

**TEST-922C37F97A227EE85ECA-R196-01 (NotRun; verifies REQ-922C37F97A227EE85ECA-R196-01).** MM-02: expected two companion role digests/lengths same complete source context and admitted destination → exact two-entry private transfer proposal; changed digest/role or source scope incomplete/mismatch. No target effects. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure independent movement-plan scope approval pending. Actual AP1 typed import, destination publication, writer fence/reverse operational history held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-migration/src/portable_archive.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MIG-MOVEPLAN-V1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-922C37F97A227EE85ECA-R197-01.** Preserve exact approved role crates/samueldb-migration/src/portable_archive.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-922C37F97A227EE85ECA-R197-01 (NotRun; verifies REQ-922C37F97A227EE85ECA-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-migration/src/portable_archive.contract.md membership and scope MIG-MOVEPLAN-V1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Scoped synthetic implementation

**REQ-922C37F97A227EE85ECA-R234-FIXTURE-01.** Exact complete externally admitted expected archive descriptor identity/role/digest/length and independently mapped distinct destination scope; no decoding, hash trust, AP1 import or transfer. Existing broader roles remain held; no repository Cargo/lock activation, actual effect, graph expansion, or release.

**TEST-922C37F97A227EE85ECA-R234-FIXTURE-01 (NotRun in design; verifies REQ-922C37F97A227EE85ECA-R234-FIXTURE-01).** Execute the exact previously approved private owner fixture acceptance in isolated selected graph, exercising positive complete scope, mismatch, cancellation/resource and cleanup where applicable. Measured compiler and runtime evidence is archived separately, not inferred from this design.
