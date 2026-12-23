---
document_id: "SDB-DOC-C41DDB78AE3DA21D789E"
title: "Rust contract: crates/samueldb-migration/src/validator.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-migration/src/validator.rs"
contract_level: 4
design_path: "crates/samueldb-migration/src/validator.contract.md"
implementation_path: "crates/samueldb-migration/src/validator.rs"
parent_contract: "docs/implementation/crates/migration.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C41DDB78AE3DA21D789E-813FFB0E44","REQ-C41DDB78AE3DA21D789E-6D2BA34116","REQ-C41DDB78AE3DA21D789E-R154-01","REQ-C41DDB78AE3DA21D789E-R154-02","REQ-C41DDB78AE3DA21D789E-R173-01","REQ-C41DDB78AE3DA21D789E-R193-01","REQ-C41DDB78AE3DA21D789E-R195-01","REQ-C41DDB78AE3DA21D789E-R196-01"]
test_ids: ["TEST-C41DDB78AE3DA21D789E-A2E94225D0","TEST-C41DDB78AE3DA21D789E-E3641F06A0","TEST-C41DDB78AE3DA21D789E-66BC268FF8","TEST-C41DDB78AE3DA21D789E-R154-01","TEST-C41DDB78AE3DA21D789E-R154-02","TEST-C41DDB78AE3DA21D789E-R173-01","TEST-C41DDB78AE3DA21D789E-R193-01","TEST-C41DDB78AE3DA21D789E-R195-01","TEST-C41DDB78AE3DA21D789E-R196-01"]
referenced_requirement_ids: ["F27","F58","F61","F64"]
prior_document_sha256: "ab99b3b7773b63adec765d18849d9ab6e6b2963fe9ca5a8a8c8870f38e36fe47"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d213f89be732dde0a0e97c66def8c40c6d032eb5bfd073af0d43782e6c50827e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C41DDB78AE3DA21D789E-813FFB0E44","REQ-C41DDB78AE3DA21D789E-6D2BA34116"],"dependency":["TEST-C41DDB78AE3DA21D789E-66BC268FF8"],"verification":["TEST-C41DDB78AE3DA21D789E-66BC268FF8"]}}
paired_requirement_tests: [{"requirement":"REQ-C41DDB78AE3DA21D789E-R154-01","test":"TEST-C41DDB78AE3DA21D789E-R154-01","status":"NotRun"},{"requirement":"REQ-C41DDB78AE3DA21D789E-R154-02","test":"TEST-C41DDB78AE3DA21D789E-R154-02","status":"NotRun"},{"requirement":"REQ-C41DDB78AE3DA21D789E-R173-01","test":"TEST-C41DDB78AE3DA21D789E-R173-01","status":"NotRun"},{"requirement":"REQ-C41DDB78AE3DA21D789E-R193-01","test":"TEST-C41DDB78AE3DA21D789E-R193-01","status":"NotRun"},{"requirement":"REQ-C41DDB78AE3DA21D789E-R195-01","test":"TEST-C41DDB78AE3DA21D789E-R195-01","status":"NotRun"},{"requirement":"REQ-C41DDB78AE3DA21D789E-R196-01","test":"TEST-C41DDB78AE3DA21D789E-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure."}
r195_review: {"disposition":"Scoped positive pure mapping/merge design candidate; no writer","remaining_gate":"Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider."}
approved_design_scopes: ["MIG-PLAN-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-migration/src/validator.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-migration/src/validator.rs` · **Owner:** [migration authority](../../../docs/implementation/crates/migration.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F27](../../../docs/implementation/features/F27.md), [F58](../../../docs/implementation/features/F58.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Pinned comparable source/target cuts, exact mapping and staged receipt history → reconciliation report with blocker evidence.

This file operates inside the migration boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Compare visible identities, exact typed values and posting/decision dispositions at qualified equivalent frontiers before permitting fence or publish.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
ReconciliationMismatch or IncomparableFrontier does not equate matching counts to verified parity.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Give source and target same row count but different monetary values or posting IDs; validator marks mismatch and denies cutover.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scientific artifact portability (R079)

Preflight is read-only: verify complete source manifest, target capability matrix and staged size/digest plan. A valid preflight does not authorize purging input or publishing discovered target content.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ProveCandidate accepts pinned source, validated mapping digest, exact coverage and required dependent constraints. Report validation outcome plus required cut evidence; check complete target fields and original receipts only where the selected migration promises their preservation. Fixture matching sampled row counts but omitted partition fails completion. Validation cannot publish or satisfy future evidence after the source epoch changes.

## Paired interface R091 · M12

[Integration rule M12](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m12) · [Counterpart](../../../crates/samueldb-migration/src/mapping_plan.contract.md).

M12 consumer of migration/src/mapping_plan: require exact candidate digest, proved source extent and target descriptor/constraint dependencies. Revalidate complete role coverage with independent expected staged observations; success cannot publish or rebind on later generation. Candidate with constant row counts but wrong stable-ID transformation or absent required section refuses.

## Implementation acceptance R097-ROOT-20

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D20. Candidate contains same apparent source/target row count but mapping replaces exact Decimal type descriptor with rounded carrier. Independent per-field type and precision oracle rejects target proof even if small sampled values compare equal. Proper candidate preserves all required descriptor roles and complete source extent. Proof under revoked scope or changed generation cannot authorize later apply.

## End-to-end schedule R100-T07-3

[Implementation schedule T07](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t07) · [Step 1](../../../crates/samueldb-migration/src/compatibility.contract.md#end-to-end-schedule-r100-t07-1) · [Step 2](../../../crates/samueldb-migration/src/mapping_plan.contract.md#end-to-end-schedule-r100-t07-2). Documentary acceptance only; not executed.

T07 · Step 3 of 3. Compare target content at the proven comparable cut. The negative target holds the same count and values except lost declared decimal scale; block cutover, retain diagnostic/staging isolation and preserve old authority. Exact preserved provenance and values in the control produce reconciliation evidence, not independent activation.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

R100-T07 holds row count constant while removing decimal scale. Use an independent comparator of canonical descriptors and value representations at exact comparable cuts; unchanged count or numerically equal magnitudes are insufficient. Block cutover and preserve original authority with mismatched representation, receipt evidence or incomparable observation.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Use pinned comparable source/target cut and exact mapping supplied by the migration owners. Independently check visible identities, typed values and eligible outcome history before giving reconciliation evidence to cutover approval. Matching counts, printed values or an unsupported conversion cannot stand in for exact comparison; unknown authority remains a blocker.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Failure decision: comparable authoritative cuts with verified typed mapping and exact receipt/disposition parity may return scoped positive reconciliation, not cutover. Incomparable frontier, missing original outcome or equal-count mismatch blocks even when selected rows match. Release comparison scratch and maintain required input pins for diagnosis. Retry from independently requalified cuts and existing owner scope, never normalize away divergent evidence or infer provisional acceptance.

## Master clause reconciliation R120 M26-006

[Pinned master clause M26-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1186-L1186) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m26-006). Reviewed-partial; design only, runtime NotRun.

For upgrade validation, independently compare pinned and explicitly comparable source/target cuts, exact typed mappings and verified receipt/disposition coverage before producing reconciliation evidence. Equal row counts alone are insufficient. Missing or contradictory receipt evidence blocks comparison success and preserves required source protection; no validator verdict grants cutover.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

A migration validation profile needs independently comparable authoritative source/target cuts, complete typed mapping and receipt/disposition parity. Equal counts with missing receipts or incompatible cuts must block positive reconciliation and cutover. Keep publication disabled and requalify the exact comparison scope/history, without treating a validator report as target-write authority.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Compare permitted ingestion mapping and scoped catalog/core/backup cut evidence with independently obtained transaction receipts. This validator cannot read raw storage or WAL directly to fill gaps, reinterpret a checksum as reconciliation, or publish the target. Incomparable cuts, missing receipts or lossy mapping preserve a refusal and required input pins, not a best-effort equivalence result.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Compare two independently pinned typed cuts with equal live row counts, first with equal canonical content and exact accepted/disposition receipts and then with a different original abort/commit disposition. Positive yields a reconciliation report only; mismatch cannot be normalized away or publish the target. Retain both typed comparison and receipt diffs, plus independent zero-cutover and comparison scratch release counters.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | L59: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C41DDB78AE3DA21D789E-813FFB0E44 | 12 | requirement_group |
| REQ-C41DDB78AE3DA21D789E-6D2BA34116 | 17 | requirement_group |
| TEST-C41DDB78AE3DA21D789E-A2E94225D0 | 22 | evidence_group |
| TEST-C41DDB78AE3DA21D789E-E3641F06A0 | 55 | evidence_group |
| TEST-C41DDB78AE3DA21D789E-66BC268FF8 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/migration.md](../../../docs/implementation/crates/migration.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: ProveCandidate accepts pinned source, validated mapping digest, exact coverage and required dependent constraints. Report validation outcome plus required cut evidence; check complete target fields and original receipts only where the selected migration promises their preservation. Fixture matching sampled row counts but omitted partition fails completion. Validation cannot publish or satisfy future evidence after the source epoch changes. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Compare visible identities, exact typed values and posting/decision dispositions at qualified equivalent frontiers before permitting fence or publish.; existing IDs REQ-C41DDB78AE3DA21D789E-813FFB0E44, REQ-C41DDB78AE3DA21D789E-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Compare permitted ingestion mapping and scoped catalog/core/backup cut evidence with independently obtained transaction receipts. This validator cannot read raw storage or WAL directly to fill gaps, reinterpret a checksum as reconciliation, or publish the target. Incomparable cuts, missing receipts or lossy mapping preserve a refusal and required input pins, not a best-effort equivalence result.; existing IDs TEST-C41DDB78AE3DA21D789E-66BC268FF8 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: Failure decision: comparable authoritative cuts with verified typed mapping and exact receipt/disposition parity may return scoped positive reconciliation, not cutover. Incomparable frontier, missing original outcome or equal-count mismatch blocks even when selected rows match. Release comparison scratch and maintain required input pins for diagnosis. Retry from independently requalified cuts and existing owner scope, never normalize away divergent evidence or infer provisional acceptance. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R135; L96: Compare two independently pinned typed cuts with equal live row counts, first with equal canonical content and exact accepted/disposition receipts and then with a different original abort/commit disposition. Positive yields a reconciliation report only; mismatch cannot be normalized away or publish the target. Retain both typed comparison and receipt diffs, plus independent zero-cutover and comparison scratch release counters.; existing IDs TEST-C41DDB78AE3DA21D789E-66BC268FF8 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C41DDB78AE3DA21D789E-813FFB0E44, REQ-C41DDB78AE3DA21D789E-6D2BA34116 and existing verification identifiers TEST-C41DDB78AE3DA21D789E-66BC268FF8 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Comparable scoped source/target cuts, exact map and recorded receipt history -> reconciliation verdict/blocker.

Controlling and related design paths: [migration.md](../../../docs/implementation/crates/migration.md) · [mapping_plan.contract.md](mapping_plan.contract.md) · [executor.contract.md](executor.contract.md).

### Normative behaviour and paired acceptance

**REQ-C41DDB78AE3DA21D789E-R154-01.** Validator MUST compare stable identities and exact typed values independently of cardinality and aggregate equality.

**TEST-C41DDB78AE3DA21D789E-R154-01 (NotRun; verifies REQ-C41DDB78AE3DA21D789E-R154-01).** NotRun: Two target rows swap identities keeping equal total and count; flag identity mismatch despite aggregate parity.

**REQ-C41DDB78AE3DA21D789E-R154-02.** Validator MUST require comparable frontiers and corresponding visibility/decision receipts rather than infer equal state from same timestamp.

**TEST-C41DDB78AE3DA21D789E-R154-02 (NotRun; verifies REQ-C41DDB78AE3DA21D789E-R154-02).** NotRun: Source and target cuts share display time but distinct approved replay extent; return incomparable, executor cannot fence.

### Applicability and remaining decisions

Validator reports evidence, does not publish or mint owner receipts.

**Open before D4:** Independent reconciliation oracle and cut equivalence test remain pending.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 173 — Portable archive structural verification

AP1 structural candidate only. Existing typed D1C, B1/H1, protected custody and independent logical mapping profiles remain unchanged and separately qualified. No new format, implementation edge, or crypto operation.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [coverage.contract.md](../../samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**REQ-C41DDB78AE3DA21D789E-R173-01.** MUST require independently qualified comparable scope, complete authoritative type and identity mapping and receipt/omission semantics before claiming logical equivalence. AP1 byte success cannot substitute for D1C full row schema or exact key/value validation.

**TEST-C41DDB78AE3DA21D789E-R173-01 (NotRun; verifies REQ-C41DDB78AE3DA21D789E-R173-01).** NotRun: Two closed archives report same row count and display totals, but a row key maps to another original object and decoder contract is absent. Logical verification remains blocked while structural report is preserved.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

For each exact admitted mapping, validate stable identity correspondence, type-preserving value semantics and explicit exclusion/receipt coverage at comparable immutable cuts. Aggregate equality only when every expected mapping and row/receipt scope is qualified. Separate verified mismatch from unavailable comparator or missing evidence; count/digest parity cannot infer equal typed values or complete authority coverage.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [mapping_plan.contract.md](mapping_plan.contract.md) · [portable_archive.contract.md](portable_archive.contract.md).

**REQ-C41DDB78AE3DA21D789E-R193-01.** Validator MUST NOT certify equivalence from matching counts,digests or display names without qualified mapping and complete comparable coverage.

**TEST-C41DDB78AE3DA21D789E-R193-01 (NotRun; verifies REQ-C41DDB78AE3DA21D789E-R193-01).** Two cuts report one row each and identical display label; source field identity differs or source exact Rational 1/3 maps to a rounded decimal. Without approved comparator exact identity equality is unavailable; with a qualified comparator the changed value is a mismatch. Neither is Equivalent.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Consume independently admitted comparable original source/target contexts, schema/mapping and exact immutable row sets. Validate row-ID sequences/field inventory complete with simultaneous exact end. Reconstruct target-field association using original mapping entries and stable IDs, not executor output indices. Compare mapped values exactly; None only equals None, Some(0) distinct; every expected identity and slot validated before VerifiedExactFixture. Fully observed difference mismatch, unavailable field/type/context or grant stop unavailable, never count/hash parity. No mutation/receipt inference or wire schema. Finite work per inspected mapping/value and no allocation.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [mapping_plan.contract.md](mapping_plan.contract.md) · [executor.contract.md](executor.contract.md).

**REQ-C41DDB78AE3DA21D789E-R195-01.** Validator MUST independently prove complete mapped exact value/identity equality rather than trusting staged result or count.

**TEST-C41DDB78AE3DA21D789E-R195-01 (NotRun; verifies REQ-C41DDB78AE3DA21D789E-R195-01).** MP-06: MP-05 exact target positive; None→0, wrong row ID or rounded 9007199254740993→9007199254740992 mismatch. Interrupt final field no Equivalent or inferred mismatch. NotRun.

**Design handoff disposition:** Scoped positive pure mapping/merge design candidate; no writer.

**Remaining gate:** Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-migration/src/validator.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MIG-PLAN-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C41DDB78AE3DA21D789E-R196-01.** Preserve exact approved role crates/samueldb-migration/src/validator.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C41DDB78AE3DA21D789E-R196-01 (NotRun; verifies REQ-C41DDB78AE3DA21D789E-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-migration/src/validator.contract.md membership and scope MIG-PLAN-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Scoped synthetic implementation

**REQ-C41DDB78AE3DA21D789E-R234-FIXTURE-01.** Independently reconstruct original mapping and complete typed value/identity equivalence, no trust in executor indices, no mismatch on incomplete work. Existing broader roles remain held; no repository Cargo/lock activation, actual effect, graph expansion, or release.

**TEST-C41DDB78AE3DA21D789E-R234-FIXTURE-01 (NotRun in design; verifies REQ-C41DDB78AE3DA21D789E-R234-FIXTURE-01).** Execute the exact previously approved private owner fixture acceptance in isolated selected graph, exercising positive complete scope, mismatch, cancellation/resource and cleanup where applicable. Measured compiler and runtime evidence is archived separately, not inferred from this design.
