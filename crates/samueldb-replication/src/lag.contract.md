---
document_id: "SDB-DOC-BA2ECEEF689920ED7788"
title: "Rust contract: crates/samueldb-replication/src/lag.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-replication/src/lag.rs"
contract_level: 4
design_path: "crates/samueldb-replication/src/lag.contract.md"
implementation_path: "crates/samueldb-replication/src/lag.rs"
parent_contract: "docs/implementation/crates/replication.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-BA2ECEEF689920ED7788-813FFB0E44","REQ-BA2ECEEF689920ED7788-6D2BA34116","REQ-BA2ECEEF689920ED7788-R154-01","REQ-BA2ECEEF689920ED7788-R154-02","REQ-BA2ECEEF689920ED7788-R193-01","REQ-BA2ECEEF689920ED7788-R195-01","REQ-BA2ECEEF689920ED7788-R196-01"]
test_ids: ["TEST-BA2ECEEF689920ED7788-A2E94225D0","TEST-BA2ECEEF689920ED7788-E3641F06A0","TEST-BA2ECEEF689920ED7788-8FD252933C","TEST-BA2ECEEF689920ED7788-R154-01","TEST-BA2ECEEF689920ED7788-R154-02","TEST-BA2ECEEF689920ED7788-R193-01","TEST-BA2ECEEF689920ED7788-R195-01","TEST-BA2ECEEF689920ED7788-R196-01"]
referenced_requirement_ids: ["F12","F29","F30","F31"]
prior_document_sha256: "83569c7218eaa14cab975363463e72d4ddb715e900d085f2411959b08b8c881a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "4ea7cb7f7ef93bba03880c08f81a208033d993b3bb2dfc19e94c170041f44358"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-BA2ECEEF689920ED7788-813FFB0E44","REQ-BA2ECEEF689920ED7788-6D2BA34116"],"dependency":["TEST-BA2ECEEF689920ED7788-8FD252933C"],"verification":["TEST-BA2ECEEF689920ED7788-8FD252933C"]}}
paired_requirement_tests: [{"requirement":"REQ-BA2ECEEF689920ED7788-R154-01","test":"TEST-BA2ECEEF689920ED7788-R154-01","status":"NotRun"},{"requirement":"REQ-BA2ECEEF689920ED7788-R154-02","test":"TEST-BA2ECEEF689920ED7788-R154-02","status":"NotRun"},{"requirement":"REQ-BA2ECEEF689920ED7788-R193-01","test":"TEST-BA2ECEEF689920ED7788-R193-01","status":"NotRun"},{"requirement":"REQ-BA2ECEEF689920ED7788-R195-01","test":"TEST-BA2ECEEF689920ED7788-R195-01","status":"NotRun"},{"requirement":"REQ-BA2ECEEF689920ED7788-R196-01","test":"TEST-BA2ECEEF689920ED7788-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact sampling timestamp/coordinate and observation publication contract remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["REPL-MODEL0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-replication/src/lag.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-replication/src/lag.rs` · **Owner:** [replication authority](../../../docs/implementation/crates/replication.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../../docs/implementation/features/F29.md), [F30](../../../docs/implementation/features/F30.md), [F31](../../../docs/implementation/features/F31.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Comparable replica, commit and applied positions → scoped backlog/status estimates with separate durability and apply coordinates.

This file operates inside the replication boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Compare only same group and qualified epoch/coordinate mapping, avoid inventing elapsed time from ordinal distance, and label stale/unknown explicitly.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
IncomparableFrontier or UnknownLag never converts missing observations to zero lag.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Log durable index 40 and applied index 35 show five unapplied entries without claiming an elapsed-time SLA or a qualified strong read.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Reconfiguration identity and vote qualification (R078)

Lag observations from different configuration or leader generations are incomparable until independently refreshed under one basis. Keep old values labeled informational; a stale zero cannot certify current catch-up, read wait or promotion.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input reference cut and measured member receipt/apply frontiers in comparable qualified domains; output separately labelled lag measures or unavailable. Require exact membership generation and coordinate-type match before subtraction, then release probe snapshots without treating measurement as authority. Local apply at position 18 with received position 20 is not caught-up application at 20; unmatched membership yields no numeric lag.

## Paired interface R090 · F12

[Integration rule F12](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f12) · [Counterpart](../../../crates/samueldb-cluster/src/health.contract.md).

F12 producer for cluster/src/health: report separately source committed, follower seen, durable, and verified applied positions with exact lineage and observation freshness. Gap or unknown clock basis prevents elapsed lag claims. Fixture durable ACK at n with applied n−1 reports separate counters; it cannot emit a ready strong frontier marked n.

## Implementation acceptance R097-STORAGE-11

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate DOMAIN-MISMATCH: collect applied and received frontiers for one member; after membership change try to subtract new reference from earlier frontier. Compare incarnation and coordinate domain first; same-scope numeric measurement can report distinct receive/apply lag, cross-epoch emits unavailable without clamping to zero. Return probe loans while keeping retained legitimate applied proofs unchanged.

## End-to-end schedule R100-T06-3

[Implementation schedule T06](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t06) · [Step 1](../../../crates/samueldb-replication/src/verification.contract.md#end-to-end-schedule-r100-t06-1) · [Step 2](../../../crates/samueldb-replication/src/repair.contract.md#end-to-end-schedule-r100-t06-2). Documentary acceptance only; not executed.

T06 · Step 3 of 3. Compare independently typed received, applied and source frontiers under the same term and config. The negative staged-but-unadopted case cannot raise verified applied or report zero lag. After authentic same-scope adoption control, allow a lag measurement from resulting observation alone, never a leadership or routing grant.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

At R100-T06 read received and applied frontiers from their respective owners after repair staging and before adoption. If c42 is received and c41 still applied on the same comparable scope, distinguish lagging application from ingestion; different term/epoch is incomparable. Polling dashboards or transport progress cannot mark zero verified lag or confer write authority.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Accept separately proved received, applied and advertised committed positions from their respective scoped owners. Compare only matching group, term and timeline, produce bounded lag/readiness inputs for diagnostics and never change authority. Incomparable cuts or unknown application cannot be normalized to zero lag; a transport observation cannot raise the applied position.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Comparable committed and applied observations allow a meaningful lag report; received-but-not-applied work still leaves application lag. Other term/cut or absent ownership proof yields incomparable/unknown, not zero lag or read readiness. Poll exact owners under fresh matching scope; don't mutate frontier or leadership from a diagnostic.

## Master clause reconciliation R117 M19-031

[Pinned master clause M19-031](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1010-L1010) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m19-031). Reviewed-partial; design only, runtime NotRun.

Measure received versus independently confirmed applied coordinates against the same authorized group/configuration. Equal highest byte-receipt positions cannot imply zero application lag; positions from incomparable terms produce bounded unknown instead. Expose monitoring evidence without determining leader or relaxing read/write admission.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

The later replica monitoring target needs same-scope comparable committed and verified applied observations, not merely received bytes. Show observed distinction through interruption, and prove incomparable term/frontier does not falsely report caught up. With evidence missing, keep applied readiness unknown and do not use monitoring to promote a peer.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Dependency boundary: calculate backlog from qualified same-group membership and exact comparable progress facts supplied by approved cluster/WAL and replica application owners, maintaining separate received, durable and applied coordinates. No distributed scheduler, observability backend or backup import to reinterpret lag as quorum/currentness or declare new membership. Missing mapping, incomparable epoch or stale sample produces unavailable/incomparable, not zero lag or stronger read readiness.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

R132-REPF18: Provide matching term and configuration but set received, durable and applied progress to three distinct coordinates. Have an external oracle compare each against its corresponding reference coordinate; then change the configuration for the applied coordinate and require no comparable value for it. Save typed observations, not one misleading scalar lag.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L65: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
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
| REQ-BA2ECEEF689920ED7788-813FFB0E44 | 12 | requirement_group |
| REQ-BA2ECEEF689920ED7788-6D2BA34116 | 17 | requirement_group |
| TEST-BA2ECEEF689920ED7788-A2E94225D0 | 22 | evidence_group |
| TEST-BA2ECEEF689920ED7788-E3641F06A0 | 55 | evidence_group |
| TEST-BA2ECEEF689920ED7788-8FD252933C | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/replication.md](../../../docs/implementation/crates/replication.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R086; L36: Input reference cut and measured member receipt/apply frontiers in comparable qualified domains; output separately labelled lag measures or unavailable. Require exact membership generation and coordinate-type match before subtraction, then release probe snapshots without treating measurement as authority. Local apply at position 18 with received position 20 is not caught-up application at 20; unmatched membership yields no numeric lag. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Compare only same group and qualified epoch/coordinate mapping, avoid inventing elapsed time from ordinal distance, and label stale/unknown explicitly.; existing IDs REQ-BA2ECEEF689920ED7788-813FFB0E44, REQ-BA2ECEEF689920ED7788-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Dependency boundary: calculate backlog from qualified same-group membership and exact comparable progress facts supplied by approved cluster/WAL and replica application owners, maintaining separate received, durable and applied coordinates. No distributed scheduler, observability backend or backup import to reinterpret lag as quorum/currentness or declare new membership. Missing mapping, incomparable epoch or stale sample produces unavailable/incomparable, not zero lag or stronger read readiness […]; existing IDs TEST-BA2ECEEF689920ED7788-8FD252933C | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: Comparable committed and applied observations allow a meaningful lag report; received-but-not-applied work still leaves application lag. Other term/cut or absent ownership proof yields incomparable/unknown, not zero lag or read readiness. Poll exact owners under fresh matching scope; don't mutate frontier or leadership from a diagnostic. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R132; L96: R132-REPF18: Provide matching term and configuration but set received, durable and applied progress to three distinct coordinates. Have an external oracle compare each against its corresponding reference coordinate; then change the configuration for the applied coordinate and require no comparable value for it. Save typed observations, not one misleading scalar lag.; existing IDs TEST-BA2ECEEF689920ED7788-8FD252933C | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-BA2ECEEF689920ED7788-813FFB0E44, REQ-BA2ECEEF689920ED7788-6D2BA34116 and existing verification identifiers TEST-BA2ECEEF689920ED7788-8FD252933C are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Comparable term/configuration and durability/apply positions to scoped lag status.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [replication.md](../../../docs/implementation/crates/replication.md) · [replica.contract.md](replica.contract.md) · [apply.contract.md](apply.contract.md).

### Normative behaviour and paired acceptance

**REQ-BA2ECEEF689920ED7788-R154-01.** Lag MUST distinguish durable backlog from applied progress.

**TEST-BA2ECEEF689920ED7788-R154-01 (NotRun; verifies REQ-BA2ECEEF689920ED7788-R154-01).** NotRun — Leader commit 52, replica durable 50 and applied 47; report durable gap 2 and applied gap 5, no latency claim.

**REQ-BA2ECEEF689920ED7788-R154-02.** Lag comparator MUST refuse incomparable scope or epoch.

**TEST-BA2ECEEF689920ED7788-R154-02 (NotRun; verifies REQ-BA2ECEEF689920ED7788-R154-02).** NotRun — Compare unqualified old-group position 90 to new-group 90; do not report zero lag.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Compute advisory progress deltas only using comparable same group/incarnation, config and cut coordinates; track sent, durable-match, committed and applied separately. Unknown/unavailable frontier must remain unknown; do not subtract incomparable or negative counters with saturation masquerading as zero-lag.

Readiness: targeted design refinement only. Exact sampling timestamp/coordinate and observation publication contract remain open. No activation or implementation conformance is claimed.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [379-r056-replicated-authority-contract.md](../../../docs/implementation/379-r056-replicated-authority-contract.md).

**REQ-BA2ECEEF689920ED7788-R193-01.** Lag MUST distinguish incomparable history from verified zero lag and never grant strong serving authority.

**TEST-BA2ECEEF689920ED7788-R193-01 (NotRun; verifies REQ-BA2ECEEF689920ED7788-R193-01).** Leader current incarnation index 50, follower older incarnation also 50; lag is NotComparable. Same incarnation current commit 50 and applied 49 gives applied gap 1 advisory only.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact sampling timestamp/coordinate and observation publication contract remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Compare only same group/config/incarnation frontiers, check local ordering applied≤commit≤durable and leader bound before checked subtraction; derived advisory only.

Scoped only to REPL-MODEL0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [379-r056-replicated-authority-contract.md](../../../docs/implementation/379-r056-replicated-authority-contract.md) · [253-p017-replica-repair-evidence.md](../../../docs/implementation/253-p017-replica-repair-evidence.md).

**REQ-BA2ECEEF689920ED7788-R195-01.** Lag model MUST not convert incomparable or impossible frontiers to zero.

**TEST-BA2ECEEF689920ED7788-R195-01 (NotRun; verifies REQ-BA2ECEEF689920ED7788-R195-01).** RM-04 gap0 durable and gap2 applied; old incarnation NotComparable.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-replication/src/lag.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): REPL-MODEL0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-BA2ECEEF689920ED7788-R196-01.** Preserve exact approved role crates/samueldb-replication/src/lag.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-BA2ECEEF689920ED7788-R196-01 (NotRun; verifies REQ-BA2ECEEF689920ED7788-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-replication/src/lag.contract.md membership and scope REPL-MODEL0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-BA2ECEEF689920ED7788-R235-01.** Like group/config/incarnation and valid frontier ordering, checked difference from leader committed cut; incomparable evidence returns None. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-BA2ECEEF689920ED7788-R235-01 (NotRun in design; verifies REQ-BA2ECEEF689920ED7788-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
