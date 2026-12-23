---
document_id: "SDB-DOC-A3F1DDDA9CB852ECA654"
title: "Rust contract: crates/samueldb-storage-lsm/src/bloom.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-lsm/src/bloom.rs"
contract_level: 4
design_path: "crates/samueldb-storage-lsm/src/bloom.contract.md"
implementation_path: "crates/samueldb-storage-lsm/src/bloom.rs"
parent_contract: "docs/implementation/crates/storage-lsm.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A3F1DDDA9CB852ECA654-813FFB0E44","REQ-A3F1DDDA9CB852ECA654-6D2BA34116","REQ-A3F1DDDA9CB852ECA654-R153-01","REQ-A3F1DDDA9CB852ECA654-R153-02","REQ-A3F1DDDA9CB852ECA654-R193-01","REQ-A3F1DDDA9CB852ECA654-R195-01","REQ-A3F1DDDA9CB852ECA654-R196-01"]
test_ids: ["TEST-A3F1DDDA9CB852ECA654-A2E94225D0","TEST-A3F1DDDA9CB852ECA654-BD8C88C062","TEST-A3F1DDDA9CB852ECA654-83E15902D6","TEST-A3F1DDDA9CB852ECA654-R153-01","TEST-A3F1DDDA9CB852ECA654-R153-02","TEST-A3F1DDDA9CB852ECA654-R193-01","TEST-A3F1DDDA9CB852ECA654-R195-01","TEST-A3F1DDDA9CB852ECA654-R196-01"]
referenced_requirement_ids: ["F48"]
prior_document_sha256: "45251ee1eb126ec5cd3607fbaae051d4496df9e9574ab3e1d68ed97463080a92"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "daadcfc052270f5514388d7f4c6da26a7a71fd0295e216673c019e1cae840107"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-A3F1DDDA9CB852ECA654-813FFB0E44","REQ-A3F1DDDA9CB852ECA654-6D2BA34116"],"dependency":["TEST-A3F1DDDA9CB852ECA654-83E15902D6"],"verification":["TEST-A3F1DDDA9CB852ECA654-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-A3F1DDDA9CB852ECA654-R153-01","test":"TEST-A3F1DDDA9CB852ECA654-R153-01","status":"NotRun"},{"requirement":"REQ-A3F1DDDA9CB852ECA654-R153-02","test":"TEST-A3F1DDDA9CB852ECA654-R153-02","status":"NotRun"},{"requirement":"REQ-A3F1DDDA9CB852ECA654-R193-01","test":"TEST-A3F1DDDA9CB852ECA654-R193-01","status":"NotRun"},{"requirement":"REQ-A3F1DDDA9CB852ECA654-R195-01","test":"TEST-A3F1DDDA9CB852ECA654-R195-01","status":"NotRun"},{"requirement":"REQ-A3F1DDDA9CB852ECA654-R196-01","test":"TEST-A3F1DDDA9CB852ECA654-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate LSM provider profile needs exact run/manifest/codec/overlap and retention proof plus selected authority; no baseline storage change."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["LSM-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-lsm/src/bloom.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-lsm/src/bloom.rs` · **Owner:** [storage-lsm authority](../../../docs/implementation/crates/storage-lsm.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F48](../../../docs/implementation/features/F48.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped immutable index-generation/probe → candidate absence or possible match

This file operates inside the storage-lsm boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate comparator/snapshot and use filter only as conservative pruning

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unavailable on stale/unknown generation, fall back to exact lookup

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Collision may over-admit but cannot hide an authorized exact member
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact physical projection and retirement (R080)

A negative answer suppresses only the exact qualified run bearing complete filter and comparator evidence. Missing or invalid optimization bypasses the filter, not the run. A negative from A cannot suppress tombstones in B.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

A negative prefilter consumes exact authenticated immutable run identity and eligible canonical comparator/filter basis. If any qualification check fails, skip the optimization and inspect that same required run; release filter-cache ownership independently of run pins. Fixture run A's valid negative does not suppress a tombstone in run B, and corrupt authoritative run contents cannot be classified as absent through its filter.

## Paired interface R091 · H12

[Integration rule H12](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h12) · [Counterpart](../../../crates/samueldb-storage-lsm/src/compaction.contract.md).

H12 producer of advisory absence evidence to storage-lsm/src/compaction: a qualified filter negative describes only its exact verified run and admitted probe/comparator, without certifying full retained version coverage across runs. Record unqualified/missing filter separately and release only filter scratch after checking; do not drop underlying required run proof. Fixture stale negative for run A cannot prove absence in run B or absence of tombstones.

## Implementation acceptance R096-STORAGE-20

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate NEGATIVE-NOT-DELETION: fixture negative cache carried over across comparator/profile or run-generation change. Correct exact-lookup fallback on qualified run returns value/tombstone instead of trusting stale negative. Independent correct current filter and available exact run may prune only its proved specific scope. Corrupt required run still reports damage; freeing a stale filter entry never retires required run ownership.

## End-to-end schedule R100-S06-2

[Implementation schedule S06](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s06) · [Step 1](../../../crates/samueldb-storage-lsm/src/run.contract.md#end-to-end-schedule-r100-s06-1) · [Step 3](../../../crates/samueldb-storage-lsm/src/compaction.contract.md#end-to-end-schedule-r100-s06-3). Documentary acceptance only; not executed.

S06 advisory lookup, phase 2: query exact-run qualified filter and independent required overlap inventory at pinned horizon. Positive matching filter may prune that run's probe only; cross-run valid-looking negative is unavailable and triggers qualified exact lookup, not proof all versions absent. Drain rejected filter credit while retaining source pins. Damage of required primary run remains typed failure, not another filter miss.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: LSM fixture logs exact verified run/filter qualification, comparator basis and exact lookup result for independent point/tombstone oracle across run transition. Feed otherwise valid negative from another run, require bypass/qualified exact lookup and prevent advisory result from deletion permission. Returning absent from wrong scope, hiding required run damage or freeing underlying run on invalid filter blocks sign-off.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Build handoff: optional filter consumes exact verified immutable run reference, admitted comparator and encoding context from owning LSM provider before returning conservative probe evidence. Reader uses only run-scoped qualification; compaction still needs separate authoritative retention and overlap evidence. Unsupported or stale filter bypasses optimization via qualified exact lookup, not required run access or representation of corruption as absence.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: a valid scoped negative may only suppress its exact qualified run probe; missing or wrong-generation filter bypasses to qualified exact lookup. Corruption of underlying required run is damage, not absence or a reason to rely on filter. Return only cache/temporary filter resources, preserving owning run pins; no retry under a different comparator or removal of retained tombstones on advisory observation.

## Master clause reconciliation R120 M12-041

[Pinned master clause M12-041](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L662-L662) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m12-041). Reviewed-partial; design only, runtime NotRun.

Distinguish optional immutable-run Bloom probes, verified exact lookup after bypass and actual qualifying index/provider activity when counting usage. One successful negative describes only its run and basis; if it is stale or absent, count bypass separately and retain required exact source access. Do not present skipped physical probes as matching user-visible results or offer advisory pruning metrics as permission to drop required versions.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: later optional LSM filtering qualifies conservative negatives only against exact current run/descriptor and qualified comparator/membership. Absent or stale filter safely disables pruning, not required exact run lookup, and damaged run remains damage. Requalify filter completeness for that exact run before pruning; no tombstone shedding, retention or provider release from advisory negative.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: use encoding comparator plus scoped immutable run membership through owning LSM/StoragePort, not index registry, catalog or query internals for trusted absence. A valid negative qualifies same run probe only. Missing or stale evidence bypasses pruning to exact qualified lookup, not ignoring actual run damage or certifying historical drop eligibility.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet BLOOM-WRONG-RUN-NEGATIVE, NotRun: optional exact LSM scope uses known canonical key represented in run B but absent in run A; present valid negative for A to query B, with control a true same-run absence. Independent lookup oracle expects bypass of mismatched filter and exact B result; reviewer captures run identity and fallback outcome, preserving required-run damage distinct from advisory miss and no retirement action.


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
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L65: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A3F1DDDA9CB852ECA654-813FFB0E44 | 12 | requirement_group |
| REQ-A3F1DDDA9CB852ECA654-6D2BA34116 | 17 | requirement_group |
| TEST-A3F1DDDA9CB852ECA654-A2E94225D0 | 22 | evidence_group |
| TEST-A3F1DDDA9CB852ECA654-BD8C88C062 | 55 | evidence_group |
| TEST-A3F1DDDA9CB852ECA654-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: A negative prefilter consumes exact authenticated immutable run identity and eligible canonical comparator/filter basis. If any qualification check fails, skip the optimization and inspect that same required run; release filter-cache ownership independently of run pins. Fixture run A's valid negative does not suppress a tombstone in run B, and corrupt authoritative run contents cannot be classified as absent through its filter. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Validate comparator/snapshot and use filter only as conservative pruning; existing IDs REQ-A3F1DDDA9CB852ECA654-813FFB0E44, REQ-A3F1DDDA9CB852ECA654-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R129; L90: Dependency boundary: use encoding comparator plus scoped immutable run membership through owning LSM/StoragePort, not index registry, catalog or query internals for trusted absence. A valid negative qualifies same run probe only. Missing or stale evidence bypasses pruning to exact qualified lookup, not ignoring actual run damage or certifying historical drop eligibility.; existing IDs TEST-A3F1DDDA9CB852ECA654-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: Failure decision: a valid scoped negative may only suppress its exact qualified run probe; missing or wrong-generation filter bypasses to qualified exact lookup. Corruption of underlying required run is damage, not absence or a reason to rely on filter. Return only cache/temporary filter resources, preserving owning run pins; no retry under a different comparator or removal of retained tombstones on advisory observation. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Worksheet BLOOM-WRONG-RUN-NEGATIVE, NotRun: optional exact LSM scope uses known canonical key represented in run B but absent in run A; present valid negative for A to query B, with control a true same-run absence. Independent lookup oracle expects bypass of mismatched filter and exact B result; reviewer captures run identity and fallback outcome, preserving required-run damage distinct from advisory miss and no retirement action.; existing IDs TEST-A3F1DDDA9CB852ECA654-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-A3F1DDDA9CB852ECA654-813FFB0E44, REQ-A3F1DDDA9CB852ECA654-6D2BA34116 and existing verification identifiers TEST-A3F1DDDA9CB852ECA654-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Qualified immutable run identity and scoped typed key to conservative pruning witness.

Controlling and related design paths: [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [run.contract.md](run.contract.md) · [manifest.contract.md](manifest.contract.md).

### Normative behaviour and paired acceptance

**REQ-A3F1DDDA9CB852ECA654-R153-01.** Negative filter MUST apply only to exact admitted run and comparator generation.

**TEST-A3F1DDDA9CB852ECA654-R153-01 (NotRun; verifies REQ-A3F1DDDA9CB852ECA654-R153-01).** NotRun — Filter for run A/g1 says absent, but lookup selects B/g2; bypass filter and use authorized exact lookup.

**REQ-A3F1DDDA9CB852ECA654-R153-02.** Filter MUST NOT convert underlying required-run corruption to absence.

**TEST-A3F1DDDA9CB852ECA654-R153-02 (NotRun; verifies REQ-A3F1DDDA9CB852ECA654-R153-02).** NotRun — Corrupt run footer while matching filter reports negative; verification reports run damage.

### Applicability and remaining decisions

Qualified existing storage profile only; physical readiness or publication is not proof of logical transaction commitment.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Filter query consumes the admitted exact run identity plus comparator and filter-format identities. Interpret negative only as an optimization for that one already-qualified run; it cannot prove validity of a required run whose integrity was not established. A missing/unsupported filter falls back only to the same run under an independently admitted exact lookup mode, never to another source or global absence.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [run.contract.md](run.contract.md) · [engine.contract.md](engine.contract.md).

**REQ-A3F1DDDA9CB852ECA654-R193-01.** Bloom negative MUST NOT suppress underlying run qualification, error or another run probe, and its result MUST remain local to the exact run.

**TEST-A3F1DDDA9CB852ECA654-R193-01 (NotRun; verifies REQ-A3F1DDDA9CB852ECA654-R193-01).** Admitted run A filter reports absent but A run integrity unresolved; do not publish key absent. Run B has the key under same comparator; an independently valid negative on A cannot suppress B lookup. Unknown filter format yields no negative fact.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate LSM provider profile needs exact run/manifest/codec/overlap and retention proof plus selected authority; no baseline storage change..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### LSM-V1 simple positive reference membership filter
Optional per-run Bloom accelerator is one deterministic one-hash bit vector, accepted configuration b≥1 bits chosen under actual grant; no universal quality/semantic cap. For each original verified record key k (including tombstones) set bit k mod b; index byte=bit//8, mask=1<<(bit%8); byte count b//8+indicator(b%8!=0), unused high final bits zero. Build from empty all-zero preheld exact capacity; verify every original record's bit set before qualifying (can allow conservative additional bits? canonical candidate requires exact bits, compare rebuilt expected or compare each bit against actual run iteration; first selected only own generated sealed vector, no imported bits). Filter is private same run/generation and config proof, no persisted format or unqualified filter use; negative qualifies only after run integrity/identity verified and complete filter build. Positive is possible match, not found; exact lookup determines. If budget denies filter, explicit unavailable (no claim negative); separately admitted exact scan of same run can proceed only in caller-selected no-filter mode, no implicit switch. No external hash or crypto.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [run.contract.md](run.contract.md) · [engine.contract.md](engine.contract.md).

**REQ-A3F1DDDA9CB852ECA654-R195-01.** LSM-V1 Bloom negative MUST be scoped to a verified original run and filter bit-build proof including tombstones; positives require exact lookup, no unsupported filter fallback.

**TEST-A3F1DDDA9CB852ECA654-R195-01 (NotRun; verifies REQ-A3F1DDDA9CB852ECA654-R195-01).** LS-05: b=8 keys1 and9 set only bit1 (02); query1 or9 possible, query17 false-positive possible, query2 negative for same run. Empty run all zero. Different generation and understated filter refuse before negative fact. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-lsm/src/bloom.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): LSM-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-lsm.md](../../../docs/implementation/crates/storage-lsm.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-A3F1DDDA9CB852ECA654-R196-01.** Preserve exact approved role crates/samueldb-storage-lsm/src/bloom.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-A3F1DDDA9CB852ECA654-R196-01 (NotRun; verifies REQ-A3F1DDDA9CB852ECA654-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-lsm/src/bloom.contract.md membership and scope LSM-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-A3F1DDDA9CB852ECA654-R234-01.** Private charged deterministic one-hash bit vector exact original run borrow including tombstone keys; negatives only with same-run proof. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-A3F1DDDA9CB852ECA654-R234-01 (NotRun in design; verifies REQ-A3F1DDDA9CB852ECA654-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
