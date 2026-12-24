---
document_id: "SDB-DOC-91C38352459630946B8B"
title: "Rust contract: crates/samueldb-replication/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-replication/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-replication/src/lib.contract.md"
implementation_path: "crates/samueldb-replication/src/lib.rs"
parent_contract: "docs/implementation/crates/replication.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-91C38352459630946B8B-813FFB0E44","REQ-91C38352459630946B8B-6D2BA34116","REQ-91C38352459630946B8B-R154-01","REQ-91C38352459630946B8B-R154-02","REQ-91C38352459630946B8B-R193-01","REQ-91C38352459630946B8B-R195-01","REQ-91C38352459630946B8B-R196-01","REQ-91C38352459630946B8B-R196-02"]
test_ids: ["TEST-91C38352459630946B8B-A2E94225D0","TEST-91C38352459630946B8B-9FC8F8A341","TEST-91C38352459630946B8B-462CB555EF","TEST-91C38352459630946B8B-R154-01","TEST-91C38352459630946B8B-R154-02","TEST-91C38352459630946B8B-R193-01","TEST-91C38352459630946B8B-R195-01","TEST-91C38352459630946B8B-R196-01","TEST-91C38352459630946B8B-R196-02"]
referenced_requirement_ids: ["F29","F30","F31","P099"]
prior_document_sha256: "17fd3c2b3431711a5d4562ba5504348f2913a3accc98d9528366772cc858e7a8"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7dbb98cd7972ee37983f8d85f78a8240092b6390156d1903b59af458e8aa24f3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-91C38352459630946B8B-813FFB0E44","REQ-91C38352459630946B8B-6D2BA34116"],"dependency":["TEST-91C38352459630946B8B-462CB555EF"],"verification":["TEST-91C38352459630946B8B-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-91C38352459630946B8B-R154-01","test":"TEST-91C38352459630946B8B-R154-01","status":"NotRun"},{"requirement":"REQ-91C38352459630946B8B-R154-02","test":"TEST-91C38352459630946B8B-R154-02","status":"NotRun"},{"requirement":"REQ-91C38352459630946B8B-R193-01","test":"TEST-91C38352459630946B8B-R193-01","status":"NotRun"},{"requirement":"REQ-91C38352459630946B8B-R195-01","test":"TEST-91C38352459630946B8B-R195-01","status":"NotRun"},{"requirement":"REQ-91C38352459630946B8B-R196-01","test":"TEST-91C38352459630946B8B-R196-01","status":"NotRun"},{"requirement":"REQ-91C38352459630946B8B-R196-02","test":"TEST-91C38352459630946B8B-R196-02","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact G4 selected graph and opaque certificate visibility remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["REPL-MODEL0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-replication/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-replication/src/lib.rs` · **Owner:** [replication authority](../../../docs/implementation/crates/replication.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../../docs/implementation/features/F29.md), [F30](../../../docs/implementation/features/F30.md), [F31](../../../docs/implementation/features/F31.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the replication boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for replication; bind declared sibling modules (acknowledgement, apply, lag, repair, replica, stream, verification), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact ownership through movement and replication (R081)

Expose replication evidence and typed exchange separately from write authorization. A build with generic stream types does not grant membership or imply quorum durability. Verify a stream-only caller cannot manufacture an applied frontier from message delivery or use it to enable writes.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M19-016](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m19-016).

Require independently qualified evidence for a named consensus implementation, wire edition, crash model and membership transitions before authority activation; a transport adapter or happy-path simulator is not consensus proof. Disable election and durable distributed admission if the required dependency or safety closure is unavailable, without silently deploying a bespoke fallback.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OpenReplicationView accepts exact group/configuration, scoped member authority and named role evidence. Make observation, committed-data application and decision-vote requests distinct and pass each to its proper owner. A stream delivering persisted payload can acknowledge transport only until verified role/application proof exists. No listener or quorum claim arises from linking the library.

## Paired interface R093 · P04

[Integration rule P04](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#p04) · [Counterpart](../../../crates/samueldb-replication/src/acknowledgement.contract.md).

P04 consumer boundary for replication/src/acknowledgement: expose Term, LogIndex, ReplicaState, AppendEntries and InstallSnapshot without conversion from raw replica observations to current authority or application success. Preserve received-versus-durable-proven-versus-applied evidence stage. Refused qualification releases temporary response storage, not unresolved outcome dependencies. Fixture valid quorum reply supports named durable witness, but caller cannot use it alone to claim all effects applied or expose unrestricted follower reads.

## Implementation acceptance R097-STORAGE-12

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate PUBLIC-APPEND-NOT-ACK: instantiate public AppendEntries and InstallSnapshot requests with plausible indices and then try to treat them as durable acknowledgments. Request exposure must not allow fabrication of verified progress or consumption as application receipt. Verified single-group admitted proof can advance only its owner interface. Failed request drops candidate buffers; membership and scope rejection cannot release another member's retained outcome.

## End-to-end schedule R102-T03-2

[Implementation schedule T03](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t03) · [Step 1](../../../crates/samueldb-cluster/src/lib.contract.md#end-to-end-schedule-r102-t03-1) · [Step 3](../../../crates/samueldb-distributed/src/lib.contract.md#end-to-end-schedule-r102-t03-3). Documentary acceptance only; not executed.

T03 · Step 2 of 3. Read successor evidence only from the qualified replica and compare exact group, term and applied frontier. Negative same-looking bytes from H cannot advertise readiness or acquire retention rights. Control reports independent durable/applied facts; transport receipt and healthy process are never equivalent.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

At R102-T03 observe received, durably stored and applied frontiers from their real owners for the precise authenticated G tuple. Submit an H fixture with identical bytes and same displayed position; refusal must yield no G progress, retained borrow, routing eligibility or election. Matching G payload is not applied until independent application evidence is present.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build the replica facade after authenticated group identity and existing log/apply/proof contracts are qualified for the exact profile. Keep transport reception distinct from authoritative durability and applied state and hand off only the actual observed dimension. Missing group or current term blocks private intake or produces bounded refusal without election, rerouting or write grants.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A qualified authenticated group can read the appropriately verified replica dimensions. A foreign group with identical claimed coordinates or a reachable incomplete receiver must not publish write/read readiness or get retention permission. Release only request-local lookup borrows; reconnect through matching qualified role and preserve original committed and applied evidence.

## Master clause reconciliation R119 M18-004

[Pinned master clause M18-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L959-L959) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m18-004). Reviewed-partial; design only, runtime NotRun.

An explicit qualified replicated deployment loads the narrow authenticated replica facade only with the named mode, independently verified group/configuration and actual log, durability and apply owner evidence. Replica role or discovery labels alone supply no applied frontier, write readiness or quorum. Embedded volatile and synthetic local durable routes must not build or open replica services by default.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later replicated profile admission needs current authenticated exact group role plus separately qualified log, transport and apply owners. A peer in another scope with byte-identical payload is not eligible. No unrelated write or durable success may be inferred, and unauthenticated/missing owner evidence keeps the corresponding service closed, independently of G1-V.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Dependency boundary: expose replication-owned Term, LogIndex, ReplicaState, AppendEntries and InstallSnapshot only over documented cluster, WAL, transaction, storage-api, platform, protocol, core and error seams. No direct edge to distributed, backup or concrete storage-provider internals; routes and replication-derived decision remain distinct from service activation and local apply receipt. Incomplete proof or unsupported profile denies requested readiness without activating a fallback at import.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Run eligible single-group G local replica admission with exact term/config and independently observed storage/WAL proof; configuring an unauthenticated peer from H or removing WAL proof must not expose an AppendEntries/InstallSnapshot route for that peer. Retain qualified instance/profile metadata, route count and service-start counters, distinguishing replication proof from local apply or listener availability.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L71: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-91C38352459630946B8B-813FFB0E44 | 12 | requirement_group |
| REQ-91C38352459630946B8B-6D2BA34116 | 17 | requirement_group |
| TEST-91C38352459630946B8B-A2E94225D0 | 22 | evidence_group |
| TEST-91C38352459630946B8B-9FC8F8A341 | 61 | evidence_group |
| TEST-91C38352459630946B8B-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/replication.md](../../../docs/implementation/crates/replication.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: OpenReplicationView accepts exact group/configuration, scoped member authority and named role evidence. Make observation, committed-data application and decision-vote requests distinct and pass each to its proper owner. A stream delivering persisted payload can acknowledge transport only until verified role/application proof exists. No listener or quorum claim arises from linking the library. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for replication; bind declared sibling modules (acknowledgement, apply, lag, repair, replica, stream, verification), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-91C38352459630946B8B-813FFB0E44, REQ-91C38352459630946B8B-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R130; L96: Dependency boundary: expose replication-owned Term, LogIndex, ReplicaState, AppendEntries and InstallSnapshot only over documented cluster, WAL, transaction, storage-api, platform, protocol, core and error seams. No direct edge to distributed, backup or concrete storage-provider internals; routes and replication-derived decision remain distinct from service activation and local apply receipt. Incomplete proof or unsupported profile denies requested readiness without activating a fallback at impo […]; existing IDs TEST-91C38352459630946B8B-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: A qualified authenticated group can read the appropriately verified replica dimensions. A foreign group with identical claimed coordinates or a reachable incomplete receiver must not publish write/read readiness or get retention permission. Release only request-local lookup borrows; reconnect through matching qualified role and preserve original committed and applied evidence. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: Run eligible single-group G local replica admission with exact term/config and independently observed storage/WAL proof; configuring an unauthenticated peer from H or removing WAL proof must not expose an AppendEntries/InstallSnapshot route for that peer. Retain qualified instance/profile metadata, route count and service-start counters, distinguishing replication proof from local apply or listener availability.; existing IDs TEST-91C38352459630946B8B-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-91C38352459630946B8B-813FFB0E44, REQ-91C38352459630946B8B-6D2BA34116 and existing verification identifiers TEST-91C38352459630946B8B-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Side-effect-free replication namespace of qualified election/log/snapshot interfaces.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [replication.md](../../../docs/implementation/crates/replication.md) · [replica.contract.md](replica.contract.md) · [acknowledgement.contract.md](acknowledgement.contract.md).

### Normative behaviour and paired acceptance

**REQ-91C38352459630946B8B-R154-01.** Import MUST NOT create election, replication I/O or persisted vote.

**TEST-91C38352459630946B8B-R154-01 (NotRun; verifies REQ-91C38352459630946B8B-R154-01).** NotRun — Load minimal namespace without configured node; zero network and vote mutations.

**REQ-91C38352459630946B8B-R154-02.** Façade MUST NOT bypass qualified persistence barriers using apparent peer readiness.

**TEST-91C38352459630946B8B-R154-02 (NotRun; verifies REQ-91C38352459630946B8B-R154-02).** NotRun — Call proposed ACK path after peer memory append only; no durable ACK.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Expose distinct authoritative replicated decision and advisory peer observation types; persisted vote and append processing live under qualified group profile, never fall back to local writer if quorum unavailable. Public inspection must not construct authorizing quorum from raw indexes.

Readiness: targeted design refinement only. Exact G4 selected graph and opaque certificate visibility remain open. No activation or implementation conformance is claimed.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [379-r056-replicated-authority-contract.md](../../../docs/implementation/379-r056-replicated-authority-contract.md).

**REQ-91C38352459630946B8B-R193-01.** Replication façade MUST require selected enrolled group profile and current quorum evidence for replicated operation admission.

**TEST-91C38352459630946B8B-R193-01 (NotRun; verifies REQ-91C38352459630946B8B-R193-01).** Invoke replicated commit API without enrolled group, with local durable receipt and healthy peer observation. Refuse before mutation, no local fallback or synthetic replicated stamp.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact G4 selected graph and opaque certificate visibility remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Expose fixed-size pure model transitions only; no consensus leader/follower, persistent replica or authenticated network adapter.

Scoped only to REPL-MODEL0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [379-r056-replicated-authority-contract.md](../../../docs/implementation/379-r056-replicated-authority-contract.md) · [253-p017-replica-repair-evidence.md](../../../docs/implementation/253-p017-replica-repair-evidence.md).

**REQ-91C38352459630946B8B-R195-01.** Replica model MUST not confer writer/vote/serving authority.

**TEST-91C38352459630946B8B-R195-01 (NotRun; verifies REQ-91C38352459630946B8B-R195-01).** RM-01,05 successful match or verified-stage classification cannot authorize a live receipt.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-replication/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): REPL-MODEL0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-91C38352459630946B8B-R196-01.** Preserve exact approved role crates/samueldb-replication/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-91C38352459630946B8B-R196-01 (NotRun; verifies REQ-91C38352459630946B8B-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-replication/src/lib.contract.md membership and scope REPL-MODEL0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. repl-model0-reference -> tests/fault/replica_failure.rs (relative ../../../tests/fault/replica_failure.rs).

Controlling design references: [replication.md](../../../docs/implementation/crates/replication.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [replica_failure.contract.md](../../../tests/fault/replica_failure.contract.md).

**REQ-91C38352459630946B8B-R196-02.** crates/samueldb-replication/src/lib.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-91C38352459630946B8B-R196-02 (NotRun; verifies REQ-91C38352459630946B8B-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/fault/replica_failure.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-91C38352459630946B8B-R235-01.** Default-off exact scalar reference facade and registered private fault verification child; no dependencies or live providers. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-91C38352459630946B8B-R235-01 (NotRun in design; verifies REQ-91C38352459630946B8B-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
