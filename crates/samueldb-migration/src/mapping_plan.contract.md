---
document_id: "SDB-DOC-974BA5E00FC828FDB1ED"
title: "Rust contract: crates/samueldb-migration/src/mapping_plan.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-migration/src/mapping_plan.rs"
contract_level: 4
design_path: "crates/samueldb-migration/src/mapping_plan.contract.md"
implementation_path: "crates/samueldb-migration/src/mapping_plan.rs"
parent_contract: "docs/implementation/crates/migration.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-974BA5E00FC828FDB1ED-813FFB0E44","REQ-974BA5E00FC828FDB1ED-6D2BA34116","REQ-974BA5E00FC828FDB1ED-R154-01","REQ-974BA5E00FC828FDB1ED-R154-02","REQ-974BA5E00FC828FDB1ED-R173-01","REQ-974BA5E00FC828FDB1ED-R193-01","REQ-974BA5E00FC828FDB1ED-R195-01","REQ-974BA5E00FC828FDB1ED-R196-01"]
test_ids: ["TEST-974BA5E00FC828FDB1ED-A2E94225D0","TEST-974BA5E00FC828FDB1ED-1490C7B0CB","TEST-974BA5E00FC828FDB1ED-CC7556B990","TEST-974BA5E00FC828FDB1ED-R154-01","TEST-974BA5E00FC828FDB1ED-R154-02","TEST-974BA5E00FC828FDB1ED-R173-01","TEST-974BA5E00FC828FDB1ED-R193-01","TEST-974BA5E00FC828FDB1ED-R195-01","TEST-974BA5E00FC828FDB1ED-R196-01"]
referenced_requirement_ids: ["F61"]
prior_document_sha256: "b63ba0c967682736fd8e2ff21b9ddfb360b2aa8b231da458b973a4a3355d4ca9"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "10ea2dd81b46b4a67eeaab30d85ff90c158c835e9f78ad3bf5d54e60760269c0"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-974BA5E00FC828FDB1ED-813FFB0E44","REQ-974BA5E00FC828FDB1ED-6D2BA34116"],"dependency":["TEST-974BA5E00FC828FDB1ED-CC7556B990"],"verification":["TEST-974BA5E00FC828FDB1ED-CC7556B990"]}}
paired_requirement_tests: [{"requirement":"REQ-974BA5E00FC828FDB1ED-R154-01","test":"TEST-974BA5E00FC828FDB1ED-R154-01","status":"NotRun"},{"requirement":"REQ-974BA5E00FC828FDB1ED-R154-02","test":"TEST-974BA5E00FC828FDB1ED-R154-02","status":"NotRun"},{"requirement":"REQ-974BA5E00FC828FDB1ED-R173-01","test":"TEST-974BA5E00FC828FDB1ED-R173-01","status":"NotRun"},{"requirement":"REQ-974BA5E00FC828FDB1ED-R193-01","test":"TEST-974BA5E00FC828FDB1ED-R193-01","status":"NotRun"},{"requirement":"REQ-974BA5E00FC828FDB1ED-R195-01","test":"TEST-974BA5E00FC828FDB1ED-R195-01","status":"NotRun"},{"requirement":"REQ-974BA5E00FC828FDB1ED-R196-01","test":"TEST-974BA5E00FC828FDB1ED-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure."}
r195_review: {"disposition":"Scoped positive pure mapping/merge design candidate; no writer","remaining_gate":"Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider."}
approved_design_scopes: ["MIG-PLAN-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-migration/src/mapping_plan.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-migration/src/mapping_plan.rs` · **Owner:** [migration authority](../../../docs/implementation/crates/migration.md) · **Origin:** [26-universality-work-packages](../../../docs/implementation/26-universality-work-packages.md).  
**Feature obligations:** [F61](../../../docs/implementation/features/F61.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Source schema, destination capabilities and requested mode → authorized binding plan digest

This file operates inside the migration boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Classify each exact/companion/conversion/unsupported path before approvals and pin source schema

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Inexact or Unsupported; refuse missing scope/companion

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Rational and declared decimal scale cannot be mapped into lossy carrier alone
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## OFF1 schema cutover authority (R066)

Freeze source/target generation, approved mapping and referenced dependency fingerprint. Only unchanged semantic mappings are eligible for automatic historical re-admission. Detect changed implicit defaults, key comparators and policy proof even if the wire shape is unchanged.

## Interrupted exact range import (R073)

Checkpointed resume pins mapping revision and exact target schema/mode in the original range plan. A change requires separately reviewed lineage and disposition, not recompiling old ranges against new defaults. Do not make a checkpointed range equivalent to atomic whole-file publication.

## Scientific artifact portability (R079)

Register disposition per artifact role: ExactLogical, OpaqueOnly or Unsupported. Bind explicit descriptor mapping and preserve original immutable identities separately from target-local IDs. Reject missing mandatory sidecars.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

FreezeMapping accepts source fields by stable ID, exact target descriptor and explicit conversion rules. Check every required role, preserve omission versus typed NULL and record authorized defaults where allowed. Reject two sources binding the same target unless an explicitly qualified transform defines that result. Reordering source presentation cannot change mapping identity; changed source schema or conversion edition requires a new reviewed proposal.

## Paired interface R091 · M12

[Integration rule M12](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#m12) · [Counterpart](../../../crates/samueldb-migration/src/validator.contract.md).

M12 producer for migration/src/validator: freeze ordered or stable-ID field mapping, explicit operation transforms, source/target semantic versions and expected generation as inert candidate. Omitted defaults/null transformations cannot silently change meaning. Fixture duplicate target FieldID from distinct source roles fails mapping; a stable rename can remain exact but does not grant apply authority.

## Implementation acceptance R097-ROOT-17

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D17. Map source fields stable IDs 10 and 20 to two exact approved target roles. Reverse presentation order, retaining canonical typed mapping under qualified stable-ID semantics. Negative reuses source label with new FieldID 30 or maps both sources to one target without admitted transform; refuse preparation. Equal field names and total counts are insufficient for exact semantic mapping.

## End-to-end schedule R100-T07-2

[Implementation schedule T07](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t07) · [Step 1](../../../crates/samueldb-migration/src/compatibility.contract.md#end-to-end-schedule-r100-t07-1) · [Step 3](../../../crates/samueldb-migration/src/validator.contract.md#end-to-end-schedule-r100-t07-3). Documentary acceptance only; not executed.

T07 · Step 2 of 3. Bind per-field exact native carriers or approved reversible companions to the source schema and exact destination capability digest; refuse float-only conversion. Keep both rationals and decimal scale, even when 1.50 and 1.5 compare numerically equal. No map is a publish decision.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

In R100-T07 compare a declared decimal scale change with an independently encoded reversible exact carrier and pinned source schema digest. Freeze mapping proof before approval, then swap destination capability generation. A stale plan has no publish authority, and a carrier that reproduces magnitude but loses scale fails regardless of permissive conversion setting.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Pin the source schema digest and destination capability generation with their respective owners before freezing the exact reversible mapping, including Decimal scale. Give approval and staging owners the immutable plan and proof roles; verify target generation again before use. A stale target profile or carrier preserving only rounded magnitude stops handoff without a permissive conversion substitute.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Failure decision: every required field/type/companion has checked exact semantics and target scope before plan digest acceptance; unmatched companion, implicit rounding or source schema change refuses binding. Cleanup detaches only private plan and owned metadata grants; leave source history intact. Replan through explicit authorized new schema/capability evidence and approve changed digest; no default fill, best-effort projection or reuse of old approval by same field label.

## Master clause reconciliation R120 M33-007

[Pinned master clause M33-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1332-L1332) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m33-007). Reviewed-partial; design only, runtime NotRun.

The mapping plan must prove preservation of authorized values, explicit Decimal scale and required companion semantics using a pinned source schema and exact destination capabilities. Reject implicit float conversion, default-filled missing companions or loss of scale despite equal numerical magnitude. Changed schema/capability invalidates the plan digest and requires independent reapproval.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

A qualified logical migration mapping requires exact source/target schema versions, required companion preservation and independently witnessed Decimal scale and type fidelity. Accepting a lost companion or implicit float round-trip blocks plan approval. Keep the mapping unavailable to staging until exact profile and changed digest are requalified under current authorization, not merely approved by similar display values.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use ingestion mapping evidence and catalog/core identities to pin source schema and destination capability, with security checking scope before planning. No direct model/numeric/storage edge may repair an unsupported carrier or discard companion semantics. If exact typed proof or matching target generation is missing, leave the plan unapproved and do not transfer it for staging.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Pin source schema g3 with Decimal 1.50 plus its required context companion, and target capability generation h4. Independently round-trip exact value, scale and companion, then compare a carrier retaining magnitude but dropping scale and a previously qualified plan after h5. Both controls stop plan adoption even if columns still share names. Retain schema/capability digests, parsed carrier evidence and approved-plan mismatch/refusal trace.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: OFF1 schema cutover authority (R066) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R111 | Review section |
| Data model | L27: OFF1 schema cutover authority (R066) | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L55: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L75: Failure decisions R116 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L87: Release qualification relevance R125 | Review section |
| Observability | L63: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-974BA5E00FC828FDB1ED-813FFB0E44 | 12 | requirement_group |
| REQ-974BA5E00FC828FDB1ED-6D2BA34116 | 17 | requirement_group |
| TEST-974BA5E00FC828FDB1ED-A2E94225D0 | 22 | evidence_group |
| TEST-974BA5E00FC828FDB1ED-1490C7B0CB | 63 | evidence_group |
| TEST-974BA5E00FC828FDB1ED-CC7556B990 | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/migration.md](../../../docs/implementation/crates/migration.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R087; L44: FreezeMapping accepts source fields by stable ID, exact target descriptor and explicit conversion rules. Check every required role, preserve omission versus typed NULL and record authorized defaults where allowed. Reject two sources binding the same target unless an explicitly qualified transform defines that result. Reordering source presentation cannot change mapping identity; changed source schema or conversion edition requires a new reviewed proposal. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Classify each exact/companion/conversion/unsupported path before approvals and pin source schema; existing IDs REQ-974BA5E00FC828FDB1ED-813FFB0E44, REQ-974BA5E00FC828FDB1ED-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R128; L98: Use ingestion mapping evidence and catalog/core identities to pin source schema and destination capability, with security checking scope before planning. No direct model/numeric/storage edge may repair an unsupported carrier or discard companion semantics. If exact typed proof or matching target generation is missing, leave the plan unapproved and do not transfer it for staging.; existing IDs TEST-974BA5E00FC828FDB1ED-CC7556B990 | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R116; L80: Failure decision: every required field/type/companion has checked exact semantics and target scope before plan digest acceptance; unmatched companion, implicit rounding or source schema change refuses binding. Cleanup detaches only private plan and owned metadata grants; leave source history intact. Replan through explicit authorized new schema/capability evidence and approve changed digest; no default fill, best-effort projection or reuse of old approval by same field label. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R135; L104: Pin source schema g3 with Decimal 1.50 plus its required context companion, and target capability generation h4. Independently round-trip exact value, scale and companion, then compare a carrier retaining magnitude but dropping scale and a previously qualified plan after h5. Both controls stop plan adoption even if columns still share names. Retain schema/capability digests, parsed carrier evidence and approved-plan mismatch/refusal trace.; existing IDs TEST-974BA5E00FC828FDB1ED-CC7556B990 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-974BA5E00FC828FDB1ED-813FFB0E44, REQ-974BA5E00FC828FDB1ED-6D2BA34116 and existing verification identifiers TEST-974BA5E00FC828FDB1ED-CC7556B990 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Pinned source schema and target capabilities with authorized requested conversion mode -> explicit exact/companion/conversion/unsupported mapping digest.

Controlling and related design paths: [migration.md](../../../docs/implementation/crates/migration.md) · [compatibility.contract.md](compatibility.contract.md) · [validator.contract.md](validator.contract.md).

### Normative behaviour and paired acceptance

**REQ-974BA5E00FC828FDB1ED-R154-01.** Mapping plan MUST retain original domain identity and required companion data when exact native representation unavailable.

**TEST-974BA5E00FC828FDB1ED-R154-01 (NotRun; verifies REQ-974BA5E00FC828FDB1ED-R154-01).** NotRun: Map rational 2/3 to decimal with missing required companion carrier; mark unavailable and deny exact plan.

**REQ-974BA5E00FC828FDB1ED-R154-02.** Mapping plan MUST prevent approval proof reuse after source schema or mapping digest changes.

**TEST-974BA5E00FC828FDB1ED-R154-02 (NotRun; verifies REQ-974BA5E00FC828FDB1ED-R154-02).** NotRun: Approve mapping M1 then change source scale in revision S2; old proof refuses rather than borrowing prior approval.

### Applicability and remaining decisions

Mapping classification not permission, semantic authority or publication.

**Open before D4:** Concrete type mapping registry and independent conversion oracle remain NotRun.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 173 — Portable archive structural verification

AP1 structural candidate only. Existing typed D1C, B1/H1, protected custody and independent logical mapping profiles remain unchanged and separately qualified. No new format, implementation edge, or crypto operation.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [portable_archive.contract.md](portable_archive.contract.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

**REQ-974BA5E00FC828FDB1ED-R173-01.** MUST keep source typed IDs and descriptor meaning distinct from local aliases and target identity plans. Detachment, relocation, identical display attributes or manifest-declared IDs alone never authorizes semantic mapping or a target namespace allocation.

**TEST-974BA5E00FC828FDB1ED-R173-01 (NotRun; verifies REQ-974BA5E00FC828FDB1ED-R173-01).** NotRun: A closed source has declared object ID and destination table with same display name but no independently authorized mapping. No target object allocates; unresolved mapping preserves exact intended source identity separately.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Each mapping entry identifies an exact immutable source field/type and target field/type plus the registered conversion mode. Distinguish type-preserving map, explicitly approved transform and unsupported map. Missing target coverage cannot be filled by names or cast defaults; equal labels are not identity. The digest is over the approved ordered plan under its existing qualified encoding only; never define digest encoding in this leaf.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [compatibility.contract.md](compatibility.contract.md) · [validator.contract.md](validator.contract.md).

**REQ-974BA5E00FC828FDB1ED-R193-01.** Mapping plan MUST reject any missing required source or destination coverage, identity collision, or unqualified conversion before emitting an executable plan reference.

**TEST-974BA5E00FC828FDB1ED-R193-01 (NotRun; verifies REQ-974BA5E00FC828FDB1ED-R193-01).** Two source field identities share display name X but have Integer and rational semantics. Proposed map covers only one by name: refuse. Then propose narrowing rational 1/3 into Integer without approved loss rule: refuse, no partial executable digest.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Exact qualified source/target mapping registry, selected migration mode and fenced publication/recovery profile still require closure..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Input exact eligible S and T ordered field inventories plus explicit immutable (source ID,target ID) entries. Require |S|=|T|=|mapping|>0, each stable ID occurs once on both sides, all in admitted inventory, no label matching. Produce target-order source-position relation in moved preheld fixed map buffer: for each target j scan entries for exact target then original source identity; write one checked source position. Full map closes before private opaque mapped plan; pairwise checks enforce unique/no missing/extra. Identity is exact retained admitted mapping/context, no digest/serialization invented. Finite local work per comparison, O(F²) visits, no new allocation. Failure dispose private incomplete backing, no partial plan.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [11-backup-migration-ops.md](../../../docs/implementation/11-backup-migration-ops.md) · [compatibility.contract.md](compatibility.contract.md) · [planner.contract.md](planner.contract.md).

**REQ-974BA5E00FC828FDB1ED-R195-01.** Mapping MUST establish total one-to-one exact stable field binding and target-order source-index relation before plan output.

**TEST-974BA5E00FC828FDB1ED-R195-01 (NotRun; verifies REQ-974BA5E00FC828FDB1ED-R195-01).** MP-03: S=[7,3],T=[8,9],7→9,3→8 gives indices [1,0]; duplicate entry, foreign field, missing target or changed schema generation refuse. NotRun.

**Design handoff disposition:** Scoped positive pure mapping/merge design candidate; no writer.

**Remaining gate:** Exact pure synthetic mapping/merge design candidate pending scope approval; no actual import, target mutation, branch publication, rollback, archive or operational provider..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-migration/src/mapping_plan.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MIG-PLAN-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [migration.md](../../../docs/implementation/crates/migration.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-974BA5E00FC828FDB1ED-R196-01.** Preserve exact approved role crates/samueldb-migration/src/mapping_plan.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-974BA5E00FC828FDB1ED-R196-01 (NotRun; verifies REQ-974BA5E00FC828FDB1ED-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-migration/src/mapping_plan.contract.md membership and scope MIG-PLAN-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 — Scoped synthetic implementation

**REQ-974BA5E00FC828FDB1ED-R234-FIXTURE-01.** Total unique stable source/target mapping, independent target-order index derivation, fixed moved preheld buffer; scrub unfinished output on failure. Existing broader roles remain held; no repository Cargo/lock activation, actual effect, graph expansion, or release.

**TEST-974BA5E00FC828FDB1ED-R234-FIXTURE-01 (NotRun in design; verifies REQ-974BA5E00FC828FDB1ED-R234-FIXTURE-01).** Execute the exact previously approved private owner fixture acceptance in isolated selected graph, exercising positive complete scope, mismatch, cancellation/resource and cleanup where applicable. Measured compiler and runtime evidence is archived separately, not inferred from this design.
