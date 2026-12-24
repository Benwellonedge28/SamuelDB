---
document_id: "SDB-DOC-DD0AA4AD2DB6EB78100A"
title: "Rust contract: crates/samueldb-storage-lsm/src/manifest.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-lsm/src/manifest.rs"
contract_level: 4
design_path: "crates/samueldb-storage-lsm/src/manifest.contract.md"
implementation_path: "crates/samueldb-storage-lsm/src/manifest.rs"
parent_contract: "docs/implementation/crates/storage-lsm.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DD0AA4AD2DB6EB78100A-813FFB0E44","REQ-DD0AA4AD2DB6EB78100A-6D2BA34116","REQ-DD0AA4AD2DB6EB78100A-R153-01","REQ-DD0AA4AD2DB6EB78100A-R153-02","REQ-DD0AA4AD2DB6EB78100A-R193-01","REQ-DD0AA4AD2DB6EB78100A-R195-01","REQ-DD0AA4AD2DB6EB78100A-R196-01"]
test_ids: ["TEST-DD0AA4AD2DB6EB78100A-A2E94225D0","TEST-DD0AA4AD2DB6EB78100A-054E306228","TEST-DD0AA4AD2DB6EB78100A-462CB555EF","TEST-DD0AA4AD2DB6EB78100A-R153-01","TEST-DD0AA4AD2DB6EB78100A-R153-02","TEST-DD0AA4AD2DB6EB78100A-R193-01","TEST-DD0AA4AD2DB6EB78100A-R195-01","TEST-DD0AA4AD2DB6EB78100A-R196-01"]
referenced_requirement_ids: ["F48","P099"]
prior_document_sha256: "c15d3178dfe67984123fbd23049f9fd07e5c029b9e3b35a93ee74f3544e5e8c3"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d7bfa988c82814fb4e596fae61383513fb1c461478773d687fc00f42fe5b8afb"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-DD0AA4AD2DB6EB78100A-813FFB0E44","REQ-DD0AA4AD2DB6EB78100A-6D2BA34116"],"dependency":["TEST-DD0AA4AD2DB6EB78100A-462CB555EF"],"verification":["TEST-DD0AA4AD2DB6EB78100A-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-DD0AA4AD2DB6EB78100A-R153-01","test":"TEST-DD0AA4AD2DB6EB78100A-R153-01","status":"NotRun"},{"requirement":"REQ-DD0AA4AD2DB6EB78100A-R153-02","test":"TEST-DD0AA4AD2DB6EB78100A-R153-02","status":"NotRun"},{"requirement":"REQ-DD0AA4AD2DB6EB78100A-R193-01","test":"TEST-DD0AA4AD2DB6EB78100A-R193-01","status":"NotRun"},{"requirement":"REQ-DD0AA4AD2DB6EB78100A-R195-01","test":"TEST-DD0AA4AD2DB6EB78100A-R195-01","status":"NotRun"},{"requirement":"REQ-DD0AA4AD2DB6EB78100A-R196-01","test":"TEST-DD0AA4AD2DB6EB78100A-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate LSM provider profile needs exact run/manifest/codec/overlap and retention proof plus selected authority; no baseline storage change."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["LSM-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-lsm/src/manifest.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-lsm/src/manifest.rs` · **Owner:** [storage-lsm authority](../../../docs/implementation/crates/storage-lsm.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F48](../../../docs/implementation/features/F48.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Qualified object refs and verified expected generation → bounded storage plan/manifest/operation result

This file operates inside the storage-lsm boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify durable referenced bytes and authorization before publish; release old only when pins allow

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt or UnknownOutcome on verification/barrier failure

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Crash before authority swap retains old root; verified published root can reopen
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact physical projection and retirement (R080)

Bind added and removed run identities to exact predecessor and applicable physical proof. An absent authoritative run is damage, not proof that a replacement won; never infer active roots by newest directory entry.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M12-018](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m12-018).

In the optional LSM provider, stage a manifest for one expected predecessor plus exact required run memberships and pinned comparator. Publish only with qualified storage proof at its sole conditional authority; a prepared manifest stays private if its predecessor changes. A fixture crash after durable run creation but before manifest activation must preserve the old run authority even if the replacement run is larger or newer.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Manifest plan consumes exact predecessor, byte-qualified replacement refs and eligible writer authority; compare approved coverage and referenced dependencies, then conditionally install under expected authority. Unknown installation retains prior runs until settled, and late observation cannot repurpose original recommendation. Fixture replacement includes key range but omits required version evidence: keep old manifest and return refusal.

## Paired interface R089 · S11

[Integration rule S11](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#s11) · [Counterpart](../../../crates/samueldb-storage-lsm/src/run.contract.md).

S11 consumer of storage-lsm/src/run: compare candidate's exact member proof and retention/coverage against current expected predecessor and writer fence, then install only through qualified publication. Local existence, freshness or readable prefix cannot satisfy sealed run proof; drain private work but retain prior inputs while uncertain. Fixture truncated candidate with readable prefix and matching row count sample never becomes the authoritative run set.

## Implementation acceptance R096-STORAGE-21

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate CONDITIONAL-SOURCE-SWAP: stage two fully valid alternative run sets against same predecessor, then inject unknown result after first conditional install. Do not publish second under refreshed expected root or retire the predecessor until independent exact result resolves. Control resolves first success and pins previous owners still eligible, preserving required versions. Same key coverage does not reduce exact replacement distinction.

## End-to-end schedule R099-S05-2

[Implementation schedule S05](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s05) · [Step 1](../../../crates/samueldb-storage-lsm/src/memtable.contract.md#end-to-end-schedule-r099-s05-1) · [Step 3](../../../crates/samueldb-storage-lsm/src/engine.contract.md#end-to-end-schedule-r099-s05-3). Documentary acceptance only; not executed.

S05 run activation, phase 2: compare exact expected predecessor and verified A replacements, then exercise known pre-install failure and lost activation reply after possible install. Known failure leaves old manifest authoritative; lost reply retains both necessary proof scopes until exact owner resolution. Control publishes complete replacement under qualified provider and preserves live B tombstone via owning coherent view; submitted run filename never decides authority.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: for named LSM conditional manifest installation capture exact expected predecessor, object membership evidence and matched writer fence; independently drive race with two candidates and lost first activation acknowledgement. No source retirement, newest-name selection or publishing second under rebound authority before exact resolution. Known control confirmation permits only documented route switch; old needed runs remain until independently collectible.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build handoff: require exact approved predecessor manifest, qualified staged run proofs from sibling verifier and active writer/barrier evidence via StoragePort. Check copy-on-write replacement and dependency coverage before conditional install, then return installed or unresolved result to engine/retirement coordinator. Native provider remains behind common port, not a concrete dependency; lost publish does not authorize deleting prior runs or resubmitting under a different root.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: complete verified private replacement plus current predecessor/owner proofs merely admits the conditional publish attempt. Known stale compare preserves old qualified runs and allows proven unreachable stage cleanup; uncertain publish retains both required scopes until authority resolves original attempt. Do not delete previous inputs, retry on fresh manifest or select latest run by filename while publication unproved.

## Master clause reconciliation R119 M39-084

[Pinned master clause M39-084](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2571-L2571) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m39-084). Reviewed-partial; design only, runtime NotRun.

The LSM manifest builder owns membership proof for one immutable run set under exact predecessor and semantic comparator. A replacement's admissibility requires complete exact removed/added dependency mapping, not merely higher generation and valid run digests. If false membership would hide retained versions, fail before reassigning authority; incomplete replacements remain staged until exact owner closure and safe retirement are independently qualified.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: qualified optional LSM replacement stays private until actual predecessor compare and owner publication establish current selected run inventory. Complete durable run creation alone, stale compare or unknown activation cannot license old input deletion or serve newer scan coverage. Requalify exact published manifest and run proof; release other inputs only against independent eligible-reader/retention closure.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: sibling immutable run evidence and StoragePort/platform qualified writer/barrier inputs support conditional membership installation. LSM need not import concrete native manifest, WAL or transaction to select a named LSM root. Missing exact predecessor, unresolved outcome or required retained-version closure keeps source runs protected and success withheld; provider metadata visibility is never logical decision authority.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet LSM-STALE-COMPARE-VS-LOST-ACK, NotRun: use two preverified immutable replacements for same predecessor, reject second stale comparison after first could have installed with lost reply. Independent installation trace expects exact first ambiguity, no auto-install of second and no release of prior read/run ownership. Reviewer saves candidate/member digests, compare result proof and retirement isolation through topology resolution.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L61: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-DD0AA4AD2DB6EB78100A-813FFB0E44 | 12 | requirement_group |
| REQ-DD0AA4AD2DB6EB78100A-6D2BA34116 | 17 | requirement_group |
| TEST-DD0AA4AD2DB6EB78100A-A2E94225D0 | 22 | evidence_group |
| TEST-DD0AA4AD2DB6EB78100A-054E306228 | 61 | evidence_group |
| TEST-DD0AA4AD2DB6EB78100A-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: Manifest plan consumes exact predecessor, byte-qualified replacement refs and eligible writer authority; compare approved coverage and referenced dependencies, then conditionally install under expected authority. Unknown installation retains prior runs until settled, and late observation cannot repurpose original recommendation. Fixture replacement includes key range but omits required version evidence: keep old manifest and return refusal. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Verify durable referenced bytes and authorization before publish; release old only when pins allow; existing IDs REQ-DD0AA4AD2DB6EB78100A-813FFB0E44, REQ-DD0AA4AD2DB6EB78100A-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R127; L96: Dependency and authority boundary: sibling immutable run evidence and StoragePort/platform qualified writer/barrier inputs support conditional membership installation. LSM need not import concrete native manifest, WAL or transaction to select a named LSM root. Missing exact predecessor, unresolved outcome or required retained-version closure keeps source runs protected and success withheld; provider metadata visibility is never logical decision authority.; existing IDs TEST-DD0AA4AD2DB6EB78100A-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R113; L78: Failure decisions: complete verified private replacement plus current predecessor/owner proofs merely admits the conditional publish attempt. Known stale compare preserves old qualified runs and allows proven unreachable stage cleanup; uncertain publish retains both required scopes until authority resolves original attempt. Do not delete previous inputs, retry on fresh manifest or select latest run by filename while publication unproved. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: Worksheet LSM-STALE-COMPARE-VS-LOST-ACK, NotRun: use two preverified immutable replacements for same predecessor, reject second stale comparison after first could have installed with lost reply. Independent installation trace expects exact first ambiguity, no auto-install of second and no release of prior read/run ownership. Reviewer saves candidate/member digests, compare result proof and retirement isolation through topology resolution.; existing IDs TEST-DD0AA4AD2DB6EB78100A-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-DD0AA4AD2DB6EB78100A-813FFB0E44, REQ-DD0AA4AD2DB6EB78100A-6D2BA34116 and existing verification identifiers TEST-DD0AA4AD2DB6EB78100A-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Expected current generation and durable verified replacement refs to conditional owner publication.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [run.contract.md](run.contract.md) · [engine.contract.md](engine.contract.md).

### Normative behaviour and paired acceptance

**REQ-DD0AA4AD2DB6EB78100A-R153-01.** Manifest MUST reject publication with missing required object proof.

**TEST-DD0AA4AD2DB6EB78100A-R153-01 (NotRun; verifies REQ-DD0AA4AD2DB6EB78100A-R153-01).** NotRun — New run set references sealed R1 and unverified R2; selected manifest remains previous.

**REQ-DD0AA4AD2DB6EB78100A-R153-02.** Unknown manifest selection MUST preserve both prior and proposed sources while resolving exact attempt.

**TEST-DD0AA4AD2DB6EB78100A-R153-02 (NotRun; verifies REQ-DD0AA4AD2DB6EB78100A-R153-02).** NotRun — Interrupt receipt after conditional swap M5→M6; neither M5 nor M6 retired from timeout alone.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Manifest selection is one owner-fenced operation over the exact predecessor and complete candidate object inventory. Each admitted object must carry immutable extent/identity proof; equal file count or overall size is insufficient. Store private selection state for the original operation separately from publication response and hold both predecessor and new objects on unknown selection.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [run.contract.md](run.contract.md) · [compaction.contract.md](compaction.contract.md) · [engine.contract.md](engine.contract.md).

**REQ-DD0AA4AD2DB6EB78100A-R193-01.** Manifest MUST reject candidate lacking one original required object identity even when total declared bytes or count match.

**TEST-DD0AA4AD2DB6EB78100A-R193-01 (NotRun; verifies REQ-DD0AA4AD2DB6EB78100A-R193-01).** Expected runs A,B; present valid A twice under two candidate labels with equal aggregate size. Refuse publication; neither selection nor retirement. In valid A,B case simulate lost decision reply: protect both generations and resolve original attempt.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate LSM provider profile needs exact run/manifest/codec/overlap and retention proof plus selected authority; no baseline storage change..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### LSM-V1 closed original run inventory
Private manifest is logical immutable proof record, not serialized/persisted root: exact nonzero fixture generation, finite vector of admitted run references by contiguous ordinal 0..R−1 for that generation, each exact independently verified frame and original custody; independent source scope/cut and lower retained horizon F from caller fixture. No mixed generation or skipped/duplicated ordinal identity. Empty inventory is explicitly verified closed empty. Validate all original frame extents and metadata before aggregate proof; preserve original run-owner leases and no alteration by lookup or compaction. Synthetic scope explicitly declares complete authoritative fixture inventory (including frozen inputs as already sealed runs before selection), no hidden levels, external overlapping range, unsealed memtable, unknown retention or distributed participant. This completeness is test-side supplied admission requirement only, not derived from listing or digest. Candidate compaction returns new separately verified closed run inventory (one canonical run at ordinal0 and distinct admitted generation; even empty output one empty frame), not publisher. Private candidate and predecessor charges coexist; unknown disposal retains exact owner, no reclamation/real selection from proof. No public/wal/transaction manifest wire schema assignment.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [run.contract.md](run.contract.md) · [compaction.contract.md](compaction.contract.md) · [engine.contract.md](engine.contract.md).

**REQ-DD0AA4AD2DB6EB78100A-R195-01.** LSM-V1 manifest MUST verify complete exact original synthetic run inventory and retained horizon authority before lookup/compaction and keep old and candidate generations distinct.

**TEST-DD0AA4AD2DB6EB78100A-R195-01 (NotRun; verifies REQ-DD0AA4AD2DB6EB78100A-R195-01).** LS-03: admitted ordinal0 and1, substitute same-content slot1 from generation2, reject complete proof. R=0 explicitly closed yields empty; interrupted missing ordinal1 no global absence. New candidate ordinal0 generation2 remains separate, previous handles intact. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-lsm/src/manifest.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): LSM-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-DD0AA4AD2DB6EB78100A-R196-01.** Preserve exact approved role crates/samueldb-storage-lsm/src/manifest.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-DD0AA4AD2DB6EB78100A-R196-01 (NotRun; verifies REQ-DD0AA4AD2DB6EB78100A-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-lsm/src/manifest.contract.md membership and scope LSM-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-DD0AA4AD2DB6EB78100A-R234-01.** Complete ordered same-generation inventory and caller synthetic retention facts, full duplicate proof before exposing; compacted run minimum floor cannot be silently lowered; even explicitly empty inventory retains zero-capacity charged owner identity and rejects foreign grant. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-DD0AA4AD2DB6EB78100A-R234-01 (NotRun in design; verifies REQ-DD0AA4AD2DB6EB78100A-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
