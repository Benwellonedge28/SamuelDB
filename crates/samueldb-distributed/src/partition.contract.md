---
document_id: "SDB-DOC-385AB5F5C35C880EC2C2"
title: "Rust contract: crates/samueldb-distributed/src/partition.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-distributed/src/partition.rs"
contract_level: 4
design_path: "crates/samueldb-distributed/src/partition.contract.md"
implementation_path: "crates/samueldb-distributed/src/partition.rs"
parent_contract: "docs/implementation/crates/distributed.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-385AB5F5C35C880EC2C2-9E73E878F3","REQ-385AB5F5C35C880EC2C2-53D0C7ED15","REQ-385AB5F5C35C880EC2C2-R154-01","REQ-385AB5F5C35C880EC2C2-R154-02","REQ-385AB5F5C35C880EC2C2-R193-01","REQ-385AB5F5C35C880EC2C2-R195-01","REQ-385AB5F5C35C880EC2C2-R196-01"]
test_ids: ["TEST-385AB5F5C35C880EC2C2-2B1D6194EB","TEST-385AB5F5C35C880EC2C2-34388968DE","TEST-385AB5F5C35C880EC2C2-D4C24235AF","TEST-385AB5F5C35C880EC2C2-R154-01","TEST-385AB5F5C35C880EC2C2-R154-02","TEST-385AB5F5C35C880EC2C2-R193-01","TEST-385AB5F5C35C880EC2C2-R195-01","TEST-385AB5F5C35C880EC2C2-R196-01"]
referenced_requirement_ids: ["F11","F31","F32","F33","P030","P099"]
prior_document_sha256: "5c0d31db68cbd9665af209a86be19d61ae6f836eeb81e741de7e6bf6f90861e8"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e47498c80e9ebd030b9c737c80faabc54c9be5c30b2d4a900bea7279d1786cc9"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-385AB5F5C35C880EC2C2-9E73E878F3","REQ-385AB5F5C35C880EC2C2-53D0C7ED15"],"dependency":["TEST-385AB5F5C35C880EC2C2-D4C24235AF"],"verification":["TEST-385AB5F5C35C880EC2C2-D4C24235AF"]}}
paired_requirement_tests: [{"requirement":"REQ-385AB5F5C35C880EC2C2-R154-01","test":"TEST-385AB5F5C35C880EC2C2-R154-01","status":"NotRun"},{"requirement":"REQ-385AB5F5C35C880EC2C2-R154-02","test":"TEST-385AB5F5C35C880EC2C2-R154-02","status":"NotRun"},{"requirement":"REQ-385AB5F5C35C880EC2C2-R193-01","test":"TEST-385AB5F5C35C880EC2C2-R193-01","status":"NotRun"},{"requirement":"REQ-385AB5F5C35C880EC2C2-R195-01","test":"TEST-385AB5F5C35C880EC2C2-R195-01","status":"NotRun"},{"requirement":"REQ-385AB5F5C35C880EC2C2-R196-01","test":"TEST-385AB5F5C35C880EC2C2-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact range/key comparator and partition-map serialization/coverage interface remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["DT1-LEDGER0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-distributed/src/partition.rs

**Revision 045 P030:** [Candidate refinement](../../../docs/implementation/277-p030-partial-network-partitions.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-distributed/src/partition.rs` · **Owner:** [distributed authority](../../../docs/implementation/crates/distributed.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F31](../../../docs/implementation/features/F31.md), [F32](../../../docs/implementation/features/F32.md), [F33](../../../docs/implementation/features/F33.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Pinned source range, approved target, placement proof and prepared-work state → fenced split, merge or move progression.

This file operates inside the distributed boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Stage and catch up to agreed frontier before source fencing and authoritative map publication, keeping both histories pinned until references retire.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
OutstandingPrepare or UnverifiedCut blocks publication while old authority follows its last verified fence.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Interrupt a split after copy but before final fence and prove staged ranges accept no committed writes before cutover.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Distributed decision and application evidence (R078)

ResolutionDeferred is a nonterminal scheduling state. Resume on qualified reconnect with bounded retry; exhaustion does not release prepared locks or turn uncertainty into abort. A stale peer cannot take over the enrolled home resolver.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M19-017](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m19-017), [M07-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m07-003).

Bind partition choices to approved map and comparator, validating exact nonoverlapping coverage at the intended authority transition. A valid-looking candidate where the split pivot is excluded by both child intervals is invalid even when current data has no pivot row. Designing partition providers does not authorize autonomous resizing in the default profile.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input canonical normalized key and pinned approved map; output exactly one scoped route or map failure. Check comparator version and disjoint, qualified coverage before selecting owner using canonical half-open interval semantics; free decode scratch when refusing a boundary from a different key domain. Fixture [0,10), [10,20) resolves 10 only to second range; an overlapping replacement has no writable route.

## Paired interface R090 · F11

[Integration rule F11](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f11) · [Counterpart](../../../crates/samueldb-cluster/src/placement.contract.md).

F11 consumer of cluster/src/placement: independently check comparator edition, exact normalized coverage and authority activation eligibility before accepting route evidence; the proposal itself is not writable. At pivot 10 only [10,20) owns logical key 10 after committed split; proposed overlaps or gaps refuse without modifying the old map or using a fallback owner.

## Implementation acceptance R095-ROOT-18

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-18. At split pivot 5 choose two canonical half-open spans [0,5), [5,10); exact test key 5 routes only right. Alter one span to [6,10) with same nearby sampled rows and require incomplete authoritative cover rather than ownership fallback. Stale candidate map cannot become writable; verify original topology remains live until fenced publish proof.

## End-to-end schedule R101-T05-3

[Implementation schedule T05](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#t05) · [Step 1](../../../crates/samueldb-cluster/src/node.contract.md#end-to-end-schedule-r101-t05-1) · [Step 2](../../../crates/samueldb-cluster/src/rebalancing.contract.md#end-to-end-schedule-r101-t05-2). Documentary acceptance only; not executed.

T05 · Step 3 of 3. Require exact verified destination cut and independent enrolled-work fence under current committed generation before any map transition. A delayed old prepare blocks even after the copy completes. Positive pinned/caught-up closure may progress through the authoritative map transition; retire source pins only after all original readers and holds release.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

In R101-T05 save closed range coverage and frontier equivalence separately from actual admission closure for outstanding prepares. Introduce one valid delayed enrolled prepare after copy completion and before proposed cutover; read map state independently. Continuing old ownership and required retention must both be proved or mark Incomplete, and publishing the new map while the prepare is outstanding is Fail.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Require current committed range/version and qualified placement plus covered copy/catch-up evidence. Stage privately, verify protection of old readers and all enrolled/possibly prepared work, fence old owner, and submit exact successor map through the authorized owner. A full copied range is not proof of closure; missing predecessor or drain evidence blocks ownership and leaves old holds intact.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A complete comparable copy plus independently closed prepared-work and verified predecessor fence can reach map adoption through the committed authority. A full copy with outstanding or unknown prepare cannot change routing or release old protections. Drop or retain the losing private stage according to its valid owner and retry with a current fence and actual drain evidence, never a route guess.

## Master clause reconciliation R118 M19-005

[Pinned master clause M19-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L974-L974) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m19-005). Reviewed-partial; design only, runtime NotRun.

Before a split or move, prove exact source coverage, scoped destination eligibility and verified closure of enrolled old work. A staged full copy does not end the source's authority or protect an overlapping range. Require the authoritative committed map gate to hand off ownership after fence, then retire predecessor resources only as existing borrowers release.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

The optional partition movement surface requires verified coverage of the exact committed predecessor range, qualified destination and closed enrolled/prepare obligations. A full copy with unknown drain must not change committed map or release old holds; that window blocks release if unobserved. No local G1-V or synthetic D1C success substitutes.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Distributed coordination consumes existing committed cluster topology, replica coverage, transaction closure and scoped policy/resource evidence. It does not import concrete storage layouts or WAL to approve partition from byte counts. An unauthenticated copied candidate or outstanding prepared work leaves old authority in place until scoped closure.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

R133-DF07: Give the owner an exact range split [0,8) to [0,3),[3,8) and alternatives with an overlap or gap. Compare canonical coverage to a handwritten 0–7 key-position table; only the equal union can be considered complete after other profile conditions. Keep topology publication evidence separate from mathematical correctness.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R127 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R109 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L6: literal candidate | Review context |
| Determinism | L43: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L75: Failure decisions R113 | Review section |
| Serialization | L43: literal candidate | Review context |
| Compatibility | L87: Release qualification relevance R124 | Review section |
| Observability | L29: Distributed decision and application evidence (R078) | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L33: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-385AB5F5C35C880EC2C2-9E73E878F3 | 14 | requirement_group |
| REQ-385AB5F5C35C880EC2C2-53D0C7ED15 | 19 | requirement_group |
| TEST-385AB5F5C35C880EC2C2-2B1D6194EB | 24 | evidence_group |
| TEST-385AB5F5C35C880EC2C2-34388968DE | 63 | evidence_group |
| TEST-385AB5F5C35C880EC2C2-D4C24235AF | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/distributed.md](../../../docs/implementation/crates/distributed.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R086; L44: Input canonical normalized key and pinned approved map; output exactly one scoped route or map failure. Check comparator version and disjoint, qualified coverage before selecting owner using canonical half-open interval semantics; free decode scratch when refusing a boundary from a different key domain. Fixture [0,10), [10,20) resolves 10 only to second range; an overlapping replacement has no writable route. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Stage and catch up to agreed frontier before source fencing and authoritative map publication, keeping both histories pinned until references retire.; existing IDs REQ-385AB5F5C35C880EC2C2-9E73E878F3, REQ-385AB5F5C35C880EC2C2-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R127; L98: Distributed coordination consumes existing committed cluster topology, replica coverage, transaction closure and scoped policy/resource evidence. It does not import concrete storage layouts or WAL to approve partition from byte counts. An unauthenticated copied candidate or outstanding prepared work leaves old authority in place until scoped closure.; existing IDs TEST-385AB5F5C35C880EC2C2-D4C24235AF | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R113; L80: A complete comparable copy plus independently closed prepared-work and verified predecessor fence can reach map adoption through the committed authority. A full copy with outstanding or unknown prepare cannot change routing or release old protections. Drop or retain the losing private stage according to its valid owner and retry with a current fence and actual drain evidence, never a route guess. | Review applicability and completeness |
| Acceptance evidence | L100–106, Implementation evidence packet R133; L104: R133-DF07: Give the owner an exact range split [0,8) to [0,3),[3,8) and alternatives with an overlap or gap. Compare canonical coverage to a handwritten 0–7 key-position table; only the equal union can be considered complete after other profile conditions. Keep topology publication evidence separate from mathematical correctness.; existing IDs TEST-385AB5F5C35C880EC2C2-D4C24235AF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-385AB5F5C35C880EC2C2-9E73E878F3, REQ-385AB5F5C35C880EC2C2-53D0C7ED15 and existing verification identifiers TEST-385AB5F5C35C880EC2C2-D4C24235AF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Pinned source range, placement and prepared-state evidence to split/merge/move plan.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [distributed.md](../../../docs/implementation/crates/distributed.md) · [shard.contract.md](shard.contract.md) · [routing.contract.md](routing.contract.md) · [recovery.contract.md](recovery.contract.md).

### Normative behaviour and paired acceptance

**REQ-385AB5F5C35C880EC2C2-R154-01.** Partition cutover MUST require complete affected range and version/tombstone coverage.

**TEST-385AB5F5C35C880EC2C2-R154-01 (NotRun; verifies REQ-385AB5F5C35C880EC2C2-R154-01).** NotRun — Move [20,40), leave tombstone for key 23 absent; target cannot activate.

**REQ-385AB5F5C35C880EC2C2-R154-02.** Partition MUST fence predecessor and protect prepared intent before target serves writes.

**TEST-385AB5F5C35C880EC2C2-R154-02 (NotRun; verifies REQ-385AB5F5C35C880EC2C2-R154-02).** NotRun — Copy key 31 with unresolved prepare to target; loss before fence keeps target nonserving.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Represent admitted partition interval with explicit boundary convention from existing range contract; reject unresolved overlaps/gaps, duplicate stable range generation and unknown comparator. Check requested range membership against exact map generation before enrolling, not using a hash alone. Unknown affected spans widen or reject according to approved policy.

Readiness: targeted design refinement only. Exact range/key comparator and partition-map serialization/coverage interface remain open. No activation or implementation conformance is claimed.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md) · [212-p002-disjoint-interval-sets.md](../../../docs/implementation/212-p002-disjoint-interval-sets.md).

**REQ-385AB5F5C35C880EC2C2-R193-01.** Partition enrollment MUST fail if exact affected-span closure cannot be established under the current partition map.

**TEST-385AB5F5C35C880EC2C2-R193-01 (NotRun; verifies REQ-385AB5F5C35C880EC2C2-R193-01).** Map covers [0,100) and [100,200); request [99,101) under same exact comparator. Both must be enrolled; omit latter witness or use stale map and no distributed admission.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact range/key comparator and partition-map serialization/coverage interface remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Validate all half-open signed i64 fixture ranges sorted exactly touching, unique identities, expected generation; locate containing index interval by exact overlap without endpoint arithmetic.

Scoped only to DT1-LEDGER0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [192-distributed-durable-decision-fencing.md](../../../docs/implementation/192-distributed-durable-decision-fencing.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [193-distributed-participant-outcome-recovery.md](../../../docs/implementation/193-distributed-participant-outcome-recovery.md) · [382-r057-cross-shard-transaction-contract.md](../../../docs/implementation/382-r057-cross-shard-transaction-contract.md) · [275-p028-shard-split-merge.md](../../../docs/implementation/275-p028-shard-split-merge.md).

**REQ-385AB5F5C35C880EC2C2-R195-01.** Partition fixture MUST not report coverage over gaps or overlaps and must include all crossing ranges.

**TEST-385AB5F5C35C880EC2C2-R195-01 (NotRun; verifies REQ-385AB5F5C35C880EC2C2-R195-01).** DTM-04 [99,101) returns both adjacent rows; missing B or overlap refuses.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-distributed/src/partition.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): DT1-LEDGER0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [distributed.md](../../../docs/implementation/crates/distributed.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-385AB5F5C35C880EC2C2-R196-01.** Preserve exact approved role crates/samueldb-distributed/src/partition.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-385AB5F5C35C880EC2C2-R196-01 (NotRun; verifies REQ-385AB5F5C35C880EC2C2-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-distributed/src/partition.contract.md membership and scope DT1-LEDGER0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev235 — registered isolated synthetic reference source

**REQ-385AB5F5C35C880EC2C2-R235-01.** Complete unique sorted touching half-open i64 map, exact full coverage and contiguous ordinal range only after all validation. No live consensus, durable transaction, routing, network or production capability follows.

**TEST-385AB5F5C35C880EC2C2-R235-01 (NotRun in design; verifies REQ-385AB5F5C35C880EC2C2-R235-01).** Exact selected graph and bounded independent local fixture outcomes and refusal controls; actual execution evidence retained separately.
