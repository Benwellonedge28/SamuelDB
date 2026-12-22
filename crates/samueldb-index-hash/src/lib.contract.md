---
document_id: "SDB-DOC-EA082BE534D257F98B82"
title: "Rust contract: crates/samueldb-index-hash/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 164
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-index-hash/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-index-hash/src/lib.contract.md"
implementation_path: "crates/samueldb-index-hash/src/lib.rs"
parent_contract: "docs/implementation/crates/index-hash.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EA082BE534D257F98B82-813FFB0E44","REQ-EA082BE534D257F98B82-6D2BA34116","REQ-EA082BE534D257F98B82-R153-01","REQ-EA082BE534D257F98B82-R153-02","REQ-EA082BE534D257F98B82-R164-01"]
test_ids: ["TEST-EA082BE534D257F98B82-A2E94225D0","TEST-EA082BE534D257F98B82-054E306228","TEST-EA082BE534D257F98B82-65BCA1FC25","TEST-EA082BE534D257F98B82-R153-01","TEST-EA082BE534D257F98B82-R153-02","TEST-EA082BE534D257F98B82-R164-01"]
referenced_requirement_ids: ["F18","P099"]
prior_document_sha256: "a21d5a6ca19938c4d2d036b7e9fa2ec9c2fa2e14dec07680615f2448a48a5e74"
source_revision: "Rev145"
coverage_status: "R164 typed reference Query and advisory index design; Q0 scoped gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6822343c0043363f37e2466593ffdfdffb5f43dfb8d67872486bc4332b812ada"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-EA082BE534D257F98B82-813FFB0E44","REQ-EA082BE534D257F98B82-6D2BA34116"],"dependency":["TEST-EA082BE534D257F98B82-65BCA1FC25"],"verification":["TEST-EA082BE534D257F98B82-65BCA1FC25"]}}
paired_requirement_tests: [{"requirement":"REQ-EA082BE534D257F98B82-R153-01","test":"TEST-EA082BE534D257F98B82-R153-01","status":"NotRun"},{"requirement":"REQ-EA082BE534D257F98B82-R153-02","test":"TEST-EA082BE534D257F98B82-R153-02","status":"NotRun"},{"requirement":"REQ-EA082BE534D257F98B82-R164-01","test":"TEST-EA082BE534D257F98B82-R164-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-index-hash/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-index-hash/src/lib.rs` · **Owner:** [index-hash authority](../../../docs/implementation/crates/index-hash.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F18](../../../docs/implementation/features/F18.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Canonical typed equality key and snapshot-compatible generation → row candidates validated by typed equality.

This file operates inside the index-hash boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Hash within configured scope and check original typed keys for every candidate rather than trusting hash identity.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unverified generation or malformed key yields ineligibility, not a fabricated no-match or raw collision metadata.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A provider test forces two unequal typed keys into one bucket; seeking one only returns rows equal to that key.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Derived index keys, candidate evidence and provider dispatch (R082)

Bucket by configured approved scope and key digest but keep typed key and row identity for refinement. A digest collision between two unequal values must not assert equality or erase one entry; test with injected equal digest and logically distinct keys, then show deleting one row preserves the other's qualifying lookup.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M39-142](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-142).

Under the local exact hash-index design, hash selects a bucket and never proves key equality. Recheck every candidate with the pinned exact typed equality and row version at the same cut; inject a pair of distinct keys with identical hashes and verify neither a false match nor missing duplicate occurrences. Ordered range semantics are not implied.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input TypedEqualityProbe and leased bucket generation; output candidates rechecked under authoritative equality and visibility. Check key type/comparator, scan bucket and exact-evaluate key per candidate, retain independent occurrences and proof, then release bucket leases. Fixture: deliberately colliding keys 1 and 2 return only rows for 1 under a probe for 1; a missing/corrupt bucket is not verified empty.

## Paired interface R093 · Q13

[Integration rule Q13](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q13) · [Counterpart](../../../crates/samueldb-index-api/src/lib.contract.md).

Q13 producer for index-api façade. Return bucket occurrence candidates and admitted scope/coverage metadata; recheck equality under pinned key role and never imply sorted order. Fixture: injected collision with equal hashes still distinguishes keys; empty bucket without cover proof is not complete absent.

## Implementation acceptance R094-QUERY-07

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A07 same bucket different keys. Synthetic admitted provider intentionally maps two typed Integer keys 1 and 2 to shared test bucket. Probe for 2, refine each by exact equality and row version, output only committed key 2 under current gate. Control remove bucket cover and keep returned candidate solely 2: result still cannot claim verified complete via index alone. Record separately candidate generation and authoritative refinement proof.

## End-to-end schedule R101-Q04-1

[Implementation schedule Q04](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q04) · [Step 2](../../../crates/samueldb-index-api/src/index_provider.contract.md#end-to-end-schedule-r101-q04-2) · [Step 3](../../../crates/samueldb-index-api/src/index.contract.md#end-to-end-schedule-r101-q04-3). Documentary acceptance only; not executed.

Q04 role 1. Optional exact hash probe under scoped qualified descriptor tests synthetic collision bucket for Integer keys 1 and 2, expected request 2. Return matched candidate occurrence/proof under pinned scope, not authority by equal hash. Control missing bucket coverage or generation mismatch refuses closure, retires probe lease; never report plain empty bucket merely because provider stopped.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Record held bucket generation, key binding, actual occurrence identities and exact equality/visibility refinement for deliberate collision 1 and 2. Independent authorized key scan must return exactly the occurrence for key 2 at pinned cut. Counting collision as duplicate hit, treating missing bucket cover as absence, or another scope using byte-identical key evidence blocks signoff.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Consume scoped index descriptor, exact equality key and provider port under approved family registration; probe bucket under exact read lease, preserving occurrence identity and completeness evidence. Return only candidate/refinement inputs to query so collisions do not stand for equality. Missing bucket cover, wrong comparator or retired generation is explicit ineligibility, not verified empty or a mint of reference authorization.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

For verified equality-bucket coverage under typed key 2, exact refinement can select the right occurrence even when key 1 collides. Missing bucket witness or wrong equality generation refuses completed lookup; close owned bucket lease without deleting authoritative rows. Retry only via same-cut qualified reference or fresh matching index lease, not raw hash match, implied key absence or newer snapshot.

## Master clause reconciliation R118 M16-003

[Pinned master clause M16-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L877-L877) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m16-003). Reviewed-partial; design only, runtime NotRun.

Bind equality-domain identity in the bucket access witness before digest comparison; the ordered canonical key is still resolved and refined after the probe. A collision bucket can close only when every admitted candidate under its leased generation has been visited or independently accounted for, so deleting an entry while old reader is pinned does not change old-cut coverage. Hash evidence alone conveys no range or order semantics.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified hash index optional; G1-V point-read exact identity can use admitted owned reference logic without enabling derived hash provider. Require forced-collision and key equality scope, actual bucket coverage/refinement and stale-generation cleanup controls before registration supports exact path. While gated no hash-only matches or certified no-row results from incomplete buckets.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use index-api/types/encoding/resource/error to interpret scoped canonical key/equality roles and probe through admitted provider path. Distinguish bucket evidence from exact row/refinement authority held by query/committed data owner; no query backedge to resolve type coercions and no catalog writer for capture. Missing bucket cover or stale scope refuses instead of granting empty, and collisions never count as match proofs.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Force synthetic collision for approved Integer keys 1 and 2 in qualified optional exact hash access. Independent same-cut primary-key equality read of 2 yields exactly its occurrence; candidate proof cannot count 1 despite equal hash. Remove required bucket cover as control, no exact success from cursor exhaustion. Retain admitted equality descriptor, key-role and candidate/refinement trace plus actual release of hash lease.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-009

**Exact hash collision separated.**

- **Input and exact expected result:** In separately qualified optional hash provider, force synthetic hash equality for Integer 9007199254740992 and 9007199254740993; probe latter and exact reference returns only its row independent of equal host float/hash. Preserve any distinct authorized occurrence identity under admitted role
- **Scope, failure and reviewer evidence:** If candidate bucket cover missing or wrong key generation, refuse exact completion or authorized same-cut reference; not a successful absence. Keep scoped collision witness and typed refined IDs, and point out G1-V is independent of secondary hash.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R086 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R114 | Review section |
| Serialization | L95: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L27: Derived index keys, candidate evidence and provider dispatch (R082) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-index-hash/src/lib.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-EA082BE534D257F98B82-813FFB0E44 | 12 | requirement_group |
| REQ-EA082BE534D257F98B82-6D2BA34116 | 17 | requirement_group |
| TEST-EA082BE534D257F98B82-A2E94225D0 | 22 | evidence_group |
| TEST-EA082BE534D257F98B82-054E306228 | 61 | evidence_group |
| TEST-EA082BE534D257F98B82-65BCA1FC25 | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/index-hash.md](../../../docs/implementation/crates/index-hash.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R086; L42: Input TypedEqualityProbe and leased bucket generation; output candidates rechecked under authoritative equality and visibility. Check key type/comparator, scan bucket and exact-evaluate key per candidate, retain independent occurrences and proof, then release bucket leases. Fixture: deliberately colliding keys 1 and 2 return only rows for 1 under a probe for 1; a missing/corrupt bucket is not verified empty. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Hash within configured scope and check original typed keys for every candidate rather than trusting hash identity.; existing IDs REQ-EA082BE534D257F98B82-813FFB0E44, REQ-EA082BE534D257F98B82-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: Use index-api/types/encoding/resource/error to interpret scoped canonical key/equality roles and probe through admitted provider path. Distinguish bucket evidence from exact row/refinement authority held by query/committed data owner; no query backedge to resolve type coercions and no catalog writer for capture. Missing bucket cover or stale scope refuses instead of granting empty, and collisions never count as match proofs.; existing IDs TEST-EA082BE534D257F98B82-65BCA1FC25 | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R114; L78: For verified equality-bucket coverage under typed key 2, exact refinement can select the right occurrence even when key 1 collides. Missing bucket witness or wrong equality generation refuses completed lookup; close owned bucket lease without deleting authoritative rows. Retry only via same-cut qualified reference or fresh matching index lease, not raw hash match, implied key absence or newer snapshot. | Review applicability and completeness |
| Acceptance evidence | L98–103, Implementation evidence packet R132; L102: Force synthetic collision for approved Integer keys 1 and 2 in qualified optional exact hash access. Independent same-cut primary-key equality read of 2 yields exactly its occurrence; candidate proof cannot count 1 despite equal hash. Remove required bucket cover as control, no exact success from cursor exhaustion. Retain admitted equality descriptor, key-role and candidate/refinement trace plus actual release of hash lease.; existing IDs TEST-EA082BE534D257F98B82-65BCA1FC25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-EA082BE534D257F98B82-813FFB0E44, REQ-EA082BE534D257F98B82-6D2BA34116 and existing verification identifiers TEST-EA082BE534D257F98B82-65BCA1FC25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Canonical typed equality key and pinned bucket generation to validated candidate identities.

Controlling and related design paths: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [index-hash.md](../../../docs/implementation/crates/index-hash.md).

### Normative behaviour and paired acceptance

**REQ-EA082BE534D257F98B82-R153-01.** Hash provider MUST compare original typed values after bucket collision.

**TEST-EA082BE534D257F98B82-R153-01 (NotRun; verifies REQ-EA082BE534D257F98B82-R153-01).** NotRun — Force Int(12) and Int(91) into one digest bucket; seek 91 and exclude 12.

**REQ-EA082BE534D257F98B82-R153-02.** Bucket gap MUST not be translated into absence.

**TEST-EA082BE534D257F98B82-R153-02 (NotRun; verifies REQ-EA082BE534D257F98B82-R153-02).** NotRun — Remove one verified extent for bucket 21 while searching key 42; no successful empty result.

### Applicability and remaining decisions

Qualified existing candidate profile only; candidate evidence is not authoritative query result or commit proof.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Design-only first G1-V adjunct. The reference implementation is the only selected query path; no physical provider, online activation, dependency, format, write, runtime claim or D4 promotion is implied.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [index_descriptor.contract.md](../../samueldb-index-api/src/index_descriptor.contract.md) · [index_provider.contract.md](../../samueldb-index-api/src/index_provider.contract.md) · [index_scan.contract.md](../../samueldb-index-api/src/index_scan.contract.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md).

**REQ-EA082BE534D257F98B82-R164-01.** Hash candidate MUST remain unavailable to first G1-V execution; future selection only qualifies an exact typed equality bucket, not ordered or range access, and independently proves complete bucket coverage plus authoritative key and visibility refinement.

**TEST-EA082BE534D257F98B82-R164-01 (NotRun; verifies REQ-EA082BE534D257F98B82-R164-01).** NotRun: Use two distinct typed keys with an injected equal bucket label and a third matching visible key missing from the bucket: typed recheck alone cannot qualify completeness, and reference evaluation supplies all eligible results.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.
