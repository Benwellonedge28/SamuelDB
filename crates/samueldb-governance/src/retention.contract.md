---
document_id: "SDB-DOC-3D179599FEF9A82EF1E2"
title: "Rust contract: crates/samueldb-governance/src/retention.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 251
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-governance/src/retention.rs"
contract_level: 4
design_path: "crates/samueldb-governance/src/retention.contract.md"
implementation_path: "crates/samueldb-governance/src/retention.rs"
parent_contract: "docs/implementation/crates/governance.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3D179599FEF9A82EF1E2-F7DBDA700C","REQ-3D179599FEF9A82EF1E2-DBDCF8E3CB","REQ-3D179599FEF9A82EF1E2-R152-01","REQ-3D179599FEF9A82EF1E2-R152-02","REQ-3D179599FEF9A82EF1E2-R163-01","REQ-3D179599FEF9A82EF1E2-R193-01","REQ-3D179599FEF9A82EF1E2-R195-01","REQ-3D179599FEF9A82EF1E2-R196-01","REQ-3D179599FEF9A82EF1E2-R234-01","REQ-3D179599FEF9A82EF1E2-R251-01"]
test_ids: ["TEST-3D179599FEF9A82EF1E2-14F7D18269","TEST-3D179599FEF9A82EF1E2-A8B18F0624","TEST-3D179599FEF9A82EF1E2-D207DD3773","TEST-3D179599FEF9A82EF1E2-R152-01","TEST-3D179599FEF9A82EF1E2-R152-02","TEST-3D179599FEF9A82EF1E2-R163-01","TEST-3D179599FEF9A82EF1E2-R193-01","TEST-3D179599FEF9A82EF1E2-R195-01","TEST-3D179599FEF9A82EF1E2-R196-01","TEST-3D179599FEF9A82EF1E2-R234-01","TEST-3D179599FEF9A82EF1E2-R251-01"]
referenced_requirement_ids: ["F28","F51","F70","F71","P014","P015","P046","P099"]
prior_document_sha256: "59a4a9c30a9cdd6a42beb1200ddb6841ea4000193584de1955e28c7970180ec5"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4c462e0b573b47238dc5a3669292de5e3982f7f0995d623ed0f7a620b29b9b25"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-3D179599FEF9A82EF1E2-F7DBDA700C","REQ-3D179599FEF9A82EF1E2-DBDCF8E3CB"],"dependency":["TEST-3D179599FEF9A82EF1E2-D207DD3773"],"verification":["TEST-3D179599FEF9A82EF1E2-D207DD3773"]}}
paired_requirement_tests: [{"requirement":"REQ-3D179599FEF9A82EF1E2-R152-01","test":"TEST-3D179599FEF9A82EF1E2-R152-01","status":"NotRun"},{"requirement":"REQ-3D179599FEF9A82EF1E2-R152-02","test":"TEST-3D179599FEF9A82EF1E2-R152-02","status":"NotRun"},{"requirement":"REQ-3D179599FEF9A82EF1E2-R163-01","test":"TEST-3D179599FEF9A82EF1E2-R163-01","status":"NotRun"},{"requirement":"REQ-3D179599FEF9A82EF1E2-R193-01","test":"TEST-3D179599FEF9A82EF1E2-R193-01","status":"NotRun"},{"requirement":"REQ-3D179599FEF9A82EF1E2-R195-01","test":"TEST-3D179599FEF9A82EF1E2-R195-01","status":"NotRun"},{"requirement":"REQ-3D179599FEF9A82EF1E2-R196-01","test":"TEST-3D179599FEF9A82EF1E2-R196-01","status":"NotRun"},{"requirement":"REQ-3D179599FEF9A82EF1E2-R234-01","test":"TEST-3D179599FEF9A82EF1E2-R234-01","status":"NotRun"},{"requirement":"REQ-3D179599FEF9A82EF1E2-R251-01","test":"TEST-3D179599FEF9A82EF1E2-R251-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact copy-graph traversal and hold/fence evidence protocol, external legal policy not assumed."}
r195_review: {"disposition":"GOV0-EVIDENCE scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["GOV0-EVIDENCE: D4 scoped; runtime NotRun"]
r251_prior_document_sha256: "eea5d844079989d9005db0330a02397b1c4ef1411ac8fb7c15623d4f84f6cc6c"
---

# Rust contract: crates/samueldb-governance/src/retention.rs

**Revision 045 P046:** [Candidate refinement](../../../docs/implementation/284-p046-retention-and-hold.md). Existing authority remains controlling.

**Revision 044 P015:** [Candidate refinement](../../../docs/implementation/252-p015-media-payload-retention.md). Existing authority remains controlling.

**Revision 043 P014:** [Candidate refinement](../../../docs/implementation/234-p014-compaction-retention-proof.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-governance/src/retention.rs` · **Owner:** [governance authority](../../../docs/implementation/crates/governance.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F28](../../../docs/implementation/features/F28.md), [F51](../../../docs/implementation/features/F51.md), [F70](../../../docs/implementation/features/F70.md), [F71](../../../docs/implementation/features/F71.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Object/copy graph, legal holds, reference pins and cutoff evidence → dry-run retention plan or separately authorized staged reclamation ticket

This file operates inside the governance boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Resolve holds before cutoffs, consider active readers/log/archive dependencies, fence candidate by expected policy/frontier and record residual copies or unavailable evidence. Never delete from alert or stale preview.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Held; Pinned; StaleRetentionPlan; CoverageUnknown.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Object older than TTL retained under legal hold; after release a backup pin still prevents reclamation; report its residual availability honestly.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Current governance at restore publication (R067)

Compare current active hold obligations to mapped target copies. Preserve hold identity, issuance and release authority and register target custody before activation or releasing source pins. Suppression is not disposition; a hold grants no read or placement exception. Unconfirmed transfer preserves pins.

## Shared backup bytes and independent archive authority (R076)

Retiring one archive closes only its own logical access edges. For backing disposal compare exact immutable identity, published edge set and active restores/pins/holds under the same fence as taking a new edge. Unknown committed ancestry or inventory blocks removal; keep bytes charged until verified disposal.

## Attribute provenance and reclassification (R079)

Bind disposal stage to exact rule and taxonomy generation. Classification change after stage but before permit blocks dispatch until reauthorized under current authority; no hold override.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M21-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m21-001), [M57-041](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-041).

Keep residency, active retention, legal hold and erasure verification distinct in logical read, restore and physical reclamation. Expiring history for normal lookup doesn't prove destruction while a pinned policy-compliant backup still retains it. Emit qualified deletion state only after the owning provider and governance authority supply evidence.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**AuthorizeReclamation(staged immutable object/copy digest, live hold/pin generation, ownership proof) → dispatchable ticket or conflicted.** Recompare eligible references under the same disposal fence before owner dispatch. A hold installed after preview blocks the old ticket with no bytes removed; absent destruction evidence never yields completed erasure.

## Paired interface R091 · K08

[Integration rule K08](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k08) · [Counterpart](../../../crates/samueldb-security/src/retention.contract.md).

**K08 consumer ← Security Retention (crates/samueldb-security/src/retention.rs).** Check ScopedRetentionIntent and fresh hold, retention cutoff, reference inventory and owner prerequisites under the disposal fence. A hold inserted after authorization invalidates dispatch. Keep physical storage and associated charge until separately verified disposal.

## Implementation acceptance R094-OPS-20

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**GOV-A01.** Plan deletion for exact archived artifact X while active hold count is 0. Insert one applicable hold before disposal dispatch; assert physical provider call count zero and report not completed. In qualified no-hold fixture only owner-confirmed disposal evidence can change retired byte accounting; orphaned/missing provider result remains unresolved.

## End-to-end schedule R101-O06-2

[Implementation schedule O06](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#o06) · [Step 1](../../../crates/samueldb-security/src/retention.contract.md#end-to-end-schedule-r101-o06-1) · [Step 3](../../../crates/samueldb-governance/src/lib.contract.md#end-to-end-schedule-r101-o06-3). Documentary acceptance only; not executed.

**O06 · Recheck copy graph.** Compare expected live hold/pin generation and immutable object/copy inventory before disposal dispatch. Newly held copy under same display name refuses and preserves bytes/accounting. Unchanged eligible case may obtain an owner ticket, but ticket alone does not prove destruction.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

**Disposal sign-off.** Bind immutable physical artifact and live reference/hold inventory, observing actual provider invocation and completion evidence separately from the governance ticket. Insert hold between staging and owner dispatch: zero remove calls and unchanged physical allocation/accounting. Missing completion witness never proves destruction even after logical visibility expires.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Resolve exact existing RetentionRule, current Hold evidence and immutable logical/physical reference inventory before offering a staged retention decision to storage/backup authority. Inspection and eligibility stay inert; actual disposal status requires that owner's evidence. Unresolved hold/pin scope blocks dispatch without physical erasure claims or bypass on expiry of ordinary reads.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unknown dependency or newly installed hold between preview and dispatch leaves physical deletion not attempted and owner accounting retained; retire preview/dispatch staging. Missing provider completion after authorized dispatch stays unresolved, not verified erasure. Resolve same immutable disposal operation through owner and recheck policy before any new attempt; logical expiry is not proof of destruction.

## Master clause reconciliation R118 M21-008

[Pinned master clause M21-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1087-L1087) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m21-008). Reviewed-partial; design only, runtime NotRun.

Repository of hold evidence shall retain exact protected object/copy scope and authoritative effective generation independently from expiry policy. An at-expiry preview may describe eligibility but cannot release a concurrent hold or an uncertain hold source. Compare hold/inventory at dispatch; authorized removal of one hold cannot imply any other hold, active restore or required copy has ended.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Physical disposal and durable archived history retention are separate optional governance capabilities, not proven by volatile G1-V lifecycle or in-memory pin cleanup. Require exact immutable reference inventory, hold race control and physical owner witness. Until qualified do not advertise completed erasure, retire keys, or infer deletion from logical visibility; revalidate format/custody and policy generation together.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** Governance owns rule/hold evidence over core/types/security/error, not direct backup/storage/transaction erasure. Require current owner copy/reference and disposal evidence through admitted interfaces. Unresolved hold or physical confirmation leaves blocked/incomplete and no removal claim; retention view or classification does not supply physical disposal authority.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

**Hold race worksheet.** Exact governed synthetic copy X is eligible at preview; install independently observed hold before actual provider dispatch. Expected zero disposal and unchanged physical accounting under current hold. Positive comparison may show staged eligibility, not completion until physical owner evidence. Retain copy identity, hold generations and owner accounting/ref cleanup; no destruction inference from hidden rows.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-MED-018 · GovernedRetentionHold](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-018)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: Inputs, outputs and ownership | Review section |
| Ownership | L13: Inputs, outputs and ownership | Review section |
| Does not own | L37: Shared backup bytes and independent archive authority (R076) | Review section |
| Requirements | L18: Behavior and invariants | Review section |
| Invariants | L18: Behavior and invariants | Review section |
| Dependencies | L81: Build prerequisites and handoff R109 | Review section |
| Data model | L16: literal candidate | Review context |
| Interfaces | L13: Inputs, outputs and ownership | Review section |
| Behaviour | L18: Behavior and invariants | Review section |
| Integration | L51: Implementation handoff R086 | Review section |
| Concurrency | L16: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L23: Failure and safety | Review section |
| Security | L23: Failure and safety | Review section |
| Errors | L23: Failure and safety | Review section |
| Recovery | L87: Failure decisions R115 | Review section |
| Serialization | L103: literal candidate | Review context |
| Compatibility | L99: Release qualification relevance R124 | Review section |
| Observability | L75: Implementation sign-off evidence R104 | Review section |
| Testing | L28: Observable acceptance | Review section |
| Acceptance criteria | L28: Observable acceptance | Review section |
| Traceability | L45: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3D179599FEF9A82EF1E2-F7DBDA700C | 18 | requirement_group |
| REQ-3D179599FEF9A82EF1E2-DBDCF8E3CB | 23 | requirement_group |
| TEST-3D179599FEF9A82EF1E2-14F7D18269 | 28 | evidence_group |
| TEST-3D179599FEF9A82EF1E2-A8B18F0624 | 75 | evidence_group |
| TEST-3D179599FEF9A82EF1E2-D207DD3773 | 111 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/governance.md](../../../docs/implementation/crates/governance.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L52–57, Implementation handoff R086; L56: **AuthorizeReclamation(staged immutable object/copy digest, live hold/pin generation, ownership proof) → dispatchable ticket or conflicted.** Recompare eligible references under the same disposal fence before owner dispatch. A hold installed after preview blocks the old ticket with no bytes removed; absent destruction evidence never yields completed erasure. | Review applicability and completeness |
| Required behaviour | L19–23, Behavior and invariants; L20: Resolve holds before cutoffs, consider active readers/log/archive dependencies, fence candidate by expected policy/frontier and record residual copies or unavailable evidence. Never delete from alert or stale preview.; existing IDs REQ-3D179599FEF9A82EF1E2-F7DBDA700C, REQ-3D179599FEF9A82EF1E2-DBDCF8E3CB | Review applicability and completeness |
| Ownership/dependency | L106–111, Dependency and authority boundary R127; L110: **Dependency/authority guard:** Governance owns rule/hold evidence over core/types/security/error, not direct backup/storage/transaction erasure. Require current owner copy/reference and disposal evidence through admitted interfaces. Unresolved hold or physical confirmation leaves blocked/incomplete and no removal claim; retention view or classification does not supply physical disposal authority.; existing IDs TEST-3D179599FEF9A82EF1E2-D207DD3773 | Review applicability and completeness |
| Failure/recovery | L88–93, Failure decisions R115; L92: **Failure decisions:** Unknown dependency or newly installed hold between preview and dispatch leaves physical deletion not attempted and owner accounting retained; retire preview/dispatch staging. Missing provider completion after authorized dispatch stays unresolved, not verified erasure. Resolve same immutable disposal operation through owner and recheck policy before any new attempt; logical expiry is not proof of destruction. | Review applicability and completeness |
| Acceptance evidence | L112–117, Implementation evidence packet R134; L116: **Hold race worksheet.** Exact governed synthetic copy X is eligible at preview; install independently observed hold before actual provider dispatch. Expected zero disposal and unchanged physical accounting under current hold. Positive comparison may show staged eligibility, not completion until physical owner evidence. Retain copy identity, hold generations and owner accounting/ref cleanup; no destruction inference from hidden rows.; existing IDs TEST-3D179599FEF9A82EF1E2-D207DD3773 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-3D179599FEF9A82EF1E2-F7DBDA700C, REQ-3D179599FEF9A82EF1E2-DBDCF8E3CB and existing verification identifiers TEST-3D179599FEF9A82EF1E2-D207DD3773 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Governance resolves current copy graph, hold obligations, dependency pins, approved retention scope and cutoff evidence into a dry-run plan or separately authorized reclamation eligibility ticket. Reclamation owner supplies completion/remaining-copy evidence; the plan itself is not physical erasure.

Related controlling paths: [lineage.contract.md](lineage.contract.md) · [retention.contract.md](../../samueldb-security/src/retention.contract.md) · [284-p046-retention-and-hold.md](../../../docs/implementation/284-p046-retention-and-hold.md) · [234-p014-compaction-retention-proof.md](../../../docs/implementation/234-p014-compaction-retention-proof.md).


**REQ-3D179599FEF9A82EF1E2-R152-01.** Reclamation eligibility MUST be reevaluated when the relevant hold or pin scope changes after the dry run and before release to the reclaiming owner.

**TEST-3D179599FEF9A82EF1E2-R152-01 (NotRun; verifies REQ-3D179599FEF9A82EF1E2-R152-01).** NotRun: Generate an eligible plan for an expired object, then attach a newly registered archive pin before ticket issuance. Assert the object is not released and that previously eligible state is not returned as current.

**REQ-3D179599FEF9A82EF1E2-R152-02.** Incomplete copy-graph evidence MUST leave residual availability unresolved; neither a successful primary-copy removal nor an expired TTL proves all copies reclaimed.

**TEST-3D179599FEF9A82EF1E2-R152-02 (NotRun; verifies REQ-3D179599FEF9A82EF1E2-R152-02).** NotRun: Remove the eligible primary copy while the backup copy location cannot be enumerated. Assert the receipt reports unknown residual coverage rather than complete erasure; a later complete backup inventory is independently re-evaluated.

**Applicability:** Asynchronous reclamation and copy dependencies require bounded traversal and freshness checks; storage and backup owners provide physical results. Governance does not assign an independent persistent object identifier or implement a new deletion mechanism.

**Open before D4:** Copy enumeration consistency under concurrent restore and exact physical deletion evidence adapters remain open for the respective owners; legal eligibility cannot be inferred from this design.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected-candidate defensive authority boundary only. Preserve each existing profile. No new policy grammar, cryptographic mechanism, dependency edge, data effect or release authority.

Controlling design references: [169-p1r1-key-registry-and-rotation.md](../../../docs/implementation/169-p1r1-key-registry-and-rotation.md) · [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-3D179599FEF9A82EF1E2-R163-01.** MUST require authoritative hold and required-copy evidence before eligibility for irreversible custody retirement; an unknown hold or missing dependency pins disposition as unresolved. Existing lease/retirement arbitration owns ordering and cannot be replaced with governance report status.

**TEST-3D179599FEF9A82EF1E2-R163-01 (NotRun; verifies REQ-3D179599FEF9A82EF1E2-R163-01).** NotRun: A retention report lists expiry but archive dependency status is missing while a scoped lease remains active. Do not authorize retirement or advertise erasure, and retain unresolved owner evidence.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 193 — Remaining source-companion contract reconciliation

Maintain eligibility at an authoritative dependency-graph cut with explicit required holds and copy classes. A removal observation for one physical copy is only evidence for that identity; cannot close graph coverage or imply legal authorization. Recheck closure generation before custody retirement and leave unresolved dependencies pinned.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [key_registry.contract.md](../../samueldb-security/src/key_registry.contract.md) · [retention.contract.md](../../samueldb-security/src/retention.contract.md).

**REQ-3D179599FEF9A82EF1E2-R193-01.** Retention expiry cannot replace dependency closure or current erasure permission.

**TEST-3D179599FEF9A82EF1E2-R193-01 (NotRun; verifies REQ-3D179599FEF9A82EF1E2-R193-01).** Primary copy removed, snapshot still pinned and cold archive inventory incomplete. Report primary removal only; graph unresolved, no key retirement/erasure completion.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact copy-graph traversal and hold/fence evidence protocol, external legal policy not assumed..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### GOV0-EVIDENCE selected local contract

Own copy graph dry-run reducer over complete flag and copy closure facts at exact basis; copy state Removed|Retained|Unknown, active hold Known<bool>, required pin Known<bool>. Validate closure basis and checked lengths first. If hold or pin present true ⇒ Blocked; unresolved hold/pin, incomplete graph, Unknown copy ⇒ Unresolved; any retained copy ⇒ ResidualCopies; complete nonempty all Removed and explicit hold=false/pin=false ⇒ ObservedClosed. Empty inventory not closure evidence. Result no deletion/retirement intent.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [284-p046-retention-and-hold.md](../../../docs/implementation/284-p046-retention-and-hold.md) · [276-p029-geo-placement-enforcement.md](../../../docs/implementation/276-p029-geo-placement-enforcement.md) · [309-governance-publication-fence-reconciliation.md](../../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [classification.contract.md](classification.contract.md) · [evidence_scope.contract.md](evidence_scope.contract.md) · [lineage.contract.md](lineage.contract.md) · [provenance.contract.md](provenance.contract.md) · [quality.contract.md](quality.contract.md) · [residency.contract.md](residency.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-3D179599FEF9A82EF1E2-R195-01.** Expired TTL or removed primary MUST not establish all-copy closure without complete authoritative evidence.

**TEST-3D179599FEF9A82EF1E2-R195-01 (NotRun; verifies REQ-3D179599FEF9A82EF1E2-R195-01).** Removed primary + Unknown archive ⇒ Unresolved; all Removed but pin=true ⇒ Blocked; complete nonempty removed copies and hold/pin false ⇒ ObservedClosed only. Empty complete list still Unresolved.

**Design handoff disposition:** GOV0-EVIDENCE scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-governance/src/retention.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): GOV0-EVIDENCE. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-3D179599FEF9A82EF1E2-R196-01.** Preserve exact approved role crates/samueldb-governance/src/retention.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-3D179599FEF9A82EF1E2-R196-01 (NotRun; verifies REQ-3D179599FEF9A82EF1E2-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-governance/src/retention.contract.md membership and scope GOV0-EVIDENCE with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Hold/pin and all-copy closure evidence

**REQ-3D179599FEF9A82EF1E2-R234-01.** Precharge complete copy list plus hold/pin; verify every exact basis, true hold or pin blocks, unknown/empty/incomplete unresolved, retained copy residual, only exact complete nonempty all removed clear holds/pins yields ObservedClosed. No deletion.

**TEST-3D179599FEF9A82EF1E2-R234-01 (NotRun; verifies REQ-3D179599FEF9A82EF1E2-R234-01).** 162 exhaustive two-copy, hold/pin and completeness combinations, observed closure not erase.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.

### Rev251 — exact active-hold continuity metadata for staged restore

**REQ-3D179599FEF9A82EF1E2-R251-01.** Preserve existing disposal/closure reducer semantics; separate restore hold review does not infer preservation from deletion status. Require independently described current exact hold census digest (Known empty list only with known current census; Unknown never means no holds), same exact RestoreGovernanceScope including source/destination/current fence/lineage/hold scope, and source pin Retained metadata; Removed blocks, Unknown unresolved. For every expected current active hold bind original source member/version, exact retained target-copy locator/generation and original hold identity; exact ordered observed registration facts must match expected inventory. Explicit Missing registration blocks, Unknown or incomplete unresolved, duplicates/extra/substitution/foreign generation/fence refuse. Charge complete expected/observed extents, known checks and checked duplicate pair work, no mutation on shortage; known blocked overrides unknown. CandidateContinuity is inert metadata, never actual current census, physical retain/release, erasure/visibility suppression, source removal, active writer or publication proof. Independent Governance/Backup/Platform owners must verify actual current lineage, hidden-erasure suppression and target-copy registrations before separately qualified writer gate; no source pin release inferred from compatibility.

**TEST-3D179599FEF9A82EF1E2-R251-01 (NotRun documentary obligation).** Known empty current census vs unknown, complete exact target hold registrations, missing/unknown/blocked precedence, source pin removed/unknown, missing/extra/duplicate/substituted member-version/target locator/generation/hold, stale governance fence/census, resource shortage preserves allowance. No physical custody or erasure/adoption authority.
