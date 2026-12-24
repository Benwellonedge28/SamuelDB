---
document_id: "SDB-DOC-EA082BE534D257F98B82"
title: "Rust contract: crates/samueldb-index-hash/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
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
requirement_ids: ["REQ-EA082BE534D257F98B82-813FFB0E44","REQ-EA082BE534D257F98B82-6D2BA34116","REQ-EA082BE534D257F98B82-R153-01","REQ-EA082BE534D257F98B82-R153-02","REQ-EA082BE534D257F98B82-R164-01","REQ-EA082BE534D257F98B82-R193-01","REQ-EA082BE534D257F98B82-R196-01","REQ-EA082BE534D257F98B82-R197-01","REQ-EA082BE534D257F98B82-R234-01"]
test_ids: ["TEST-EA082BE534D257F98B82-A2E94225D0","TEST-EA082BE534D257F98B82-054E306228","TEST-EA082BE534D257F98B82-65BCA1FC25","TEST-EA082BE534D257F98B82-R153-01","TEST-EA082BE534D257F98B82-R153-02","TEST-EA082BE534D257F98B82-R164-01","TEST-EA082BE534D257F98B82-R193-01","TEST-EA082BE534D257F98B82-R196-01","TEST-EA082BE534D257F98B82-R197-01","TEST-EA082BE534D257F98B82-R234-01"]
referenced_requirement_ids: ["F18","P099"]
prior_document_sha256: "a21d5a6ca19938c4d2d036b7e9fa2ec9c2fa2e14dec07680615f2448a48a5e74"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7876ecf8faa44fe4474781cd16abcdfab6a3cefc60a900d9f24565b25864dbd8"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-EA082BE534D257F98B82-813FFB0E44","REQ-EA082BE534D257F98B82-6D2BA34116"],"dependency":["TEST-EA082BE534D257F98B82-65BCA1FC25"],"verification":["TEST-EA082BE534D257F98B82-65BCA1FC25"]}}
paired_requirement_tests: [{"requirement":"REQ-EA082BE534D257F98B82-R153-01","test":"TEST-EA082BE534D257F98B82-R153-01","status":"NotRun"},{"requirement":"REQ-EA082BE534D257F98B82-R153-02","test":"TEST-EA082BE534D257F98B82-R153-02","status":"NotRun"},{"requirement":"REQ-EA082BE534D257F98B82-R164-01","test":"TEST-EA082BE534D257F98B82-R164-01","status":"NotRun"},{"requirement":"REQ-EA082BE534D257F98B82-R193-01","test":"TEST-EA082BE534D257F98B82-R193-01","status":"NotRun"},{"requirement":"REQ-EA082BE534D257F98B82-R196-01","test":"TEST-EA082BE534D257F98B82-R196-01","status":"NotRun"},{"requirement":"REQ-EA082BE534D257F98B82-R197-01","test":"TEST-EA082BE534D257F98B82-R197-01","status":"NotRun"},{"requirement":"REQ-EA082BE534D257F98B82-R234-01","test":"TEST-EA082BE534D257F98B82-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Select hash/equality algorithms, seed/version and collision/chain format without arbitrary numeric truncation."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["IX-HASH-F1: D4 scoped; runtime NotRun"]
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


## Revision 193 — Remaining source-companion contract reconciliation

Hash matching is candidate routing, not canonical typed equality. Use registered hash/equality pair; compare candidate typed keys under named descriptor for every matching bucket. Keep all row identities for a logical equality group, and treat truncated bucket chain as incomplete rather than empty. Hash seed/version is descriptor-bound; no ordered range claim.

Controlling design references: [index-hash.md](../../../docs/implementation/crates/index-hash.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md).

**REQ-EA082BE534D257F98B82-R193-01.** Hash lookup MUST verify typed equality despite collisions and complete bucket coverage before empty candidate proof.

**TEST-EA082BE534D257F98B82-R193-01 (NotRun; verifies REQ-EA082BE534D257F98B82-R193-01).** Inject a fixture hash mapping Int(3) and Int(4) to the same bucket. Lookup of 3 returns rows for 3 only after equality refinement and complete chain; missing trailing chain cannot prove emptiness.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Select hash/equality algorithms, seed/version and collision/chain format without arbitrary numeric truncation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Immutable exact equality buckets. Encode each checked Text key via existing CV1 Text owner; local reference Sum64 digest is sum unsigned canonical frame octets modulo 2^64 by explicitly defined modular arithmetic, deliberately collision-prone single synthetic routing oracle, not production hash/security. Choose admitted bucket count B≥1, route digest mod B into charged vectors; retain every row/key/digest, original closed inventory. Lookup obtains complete query frame, digest, scans complete bucket; compare full typed Text bytes exactly for each matching digest, then retain all equal row IDs sorted by raw ID. Verify bucket completion before empty result. No range, security signature, ordered key semantics, production seed or persistence.

IX-*-F1 synthetic immutable candidate profiles: actual typed candidate index construction/retrieval on complete admitted in-memory original fixture source; no live provider, persistence, transaction maintenance, catalog activation, public query release or policy implementation. Each family independently selected. Scope=(source identity,tenant,relation,catalog/descriptor epoch,policy scope,original cut,generation), each identity exact owner-supplied fixture witness. Row identity nonzero private 16-byte identity separate from logical key. Expected complete row ID inventory separately supplied before family stage, exact comparison of independently supplied identities against complete observed records; reject duplicates/missing/additions after charged original enumeration, never infer empty from incomplete. Private IndexStage retains exact descriptor/generation and origin source borrow tied to lifetime; no new live lease. Current fixture policy/scope checked at admission and final candidate transfer; no live authority claim. Candidate result = complete private ordered list of row IDs, optionally positions/scores as named family plus exact origin/descriptor/cut witness. Candidate completeness only relative to declared fixture predicate; not public result, public row truth or actual database coverage. No fallback, automatic provider installation or cursor migration.

Use existing RequestGrant, immutable borrowed inputs and measured retained tickets/charged backing. Exact same-domain Types comparators when admitted; Rational math only through a selected permitted Numeric edge. Checked extent/work, fallible measured capacity, no unchecked code or infallible allocating Clone. Validate scope/selector/cut/generation/descriptor and current stop before payload. Invalid semantic evidence only after charged complete observation; unsupported operation distinct from incomplete/corrupt proof; uninspected data gives only actual scoped refusal. Stage all private row IDs/keys/scores/positions separately charged; final whole result after origin proof and current grant; no partial prefix. Dispose each backing before refund, retain unresolved custody on uncertain cleanup. Stable exact comparisons, no fixed logical limit or host float. No live provider/cutover qualification.

Graph: existing x86_64-unknown-linux-gnu edition2021 lib targets, default-off independent family selector ix-btree-f1/ix-hash-f1/ix-inverted-f1/ix-spatial-f1/ix-vector-f1 selects index-api local-fixture selector and existing g1-v default-off dependencies. Index API exact seven roles index,index_descriptor,index_error,index_key,index_provider,index_scan,lib; API→Types,Core,Resource,Error. Family one existing lib.rs; family→API,Types,Resource,Error; additional Encoding for B-tree/Hash and Numeric for Spatial/Vector only. Inherited closure Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. If Encoding selected Encoding→Types,Numeric,Resource,Platform,Error; Platform→Error,Resource. Existing G1-V roles Types9, Numeric13, Core11, Registry7, Resource8, Error7; B-tree/Hash add Encoding10,Platform6. API+family+55 dependencies=63, B-tree/Hash add16=79. No other role, source, dependency, proc-macro/dev/build/external edge or target. Private fixtures inside existing lib; no actual manifest or source, no build or runtime evidence.

Controlling design references: [index-hash.md](../../../docs/implementation/crates/index-hash.md) · [index-api.md](../../../docs/implementation/crates/index-api.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md) · [type_descriptor.contract.md](../../samueldb-types/src/type_descriptor.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [index.contract.md](../../samueldb-index-api/src/index.contract.md).

**REQ-EA082BE534D257F98B82-R196-01.** IX-HASH-F1 MUST build and retrieve actual complete original-fixture candidates under its named exact algorithm, no live effect.

**TEST-EA082BE534D257F98B82-R196-01 (NotRun; verifies REQ-EA082BE534D257F98B82-R196-01).** IH01 same length Text ab/ba have equal Sum64 because same frame header and same octet sum; collision lookup ab returns only ab rows, all retained; range unsupported. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-index-hash/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): IX-HASH-F1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [index-hash.md](../../../docs/implementation/crates/index-hash.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-EA082BE534D257F98B82-R197-01.** Preserve exact approved role crates/samueldb-index-hash/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-EA082BE534D257F98B82-R197-01 (NotRun; verifies REQ-EA082BE534D257F98B82-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-index-hash/src/lib.contract.md membership and scope IX-HASH-F1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 selected immutable fixture source candidate

REQ-EA082BE534D257F98B82-R234-01: Immutable bucket ranges from charged canonical Encoding CV1 Text Sum64, explicit modulo routing, full Text comparison for collisions and all matched row identities in stable order. Only equality.

TEST-EA082BE534D257F98B82-R234-01: IH01 actual host-linked ab/ba equal digest, ab-only complete results and wrong scope refusal. Local independently selected build evidence is separate. No live provider, public query result, new external dependency, workspace activation, persistence or cutover claim.
