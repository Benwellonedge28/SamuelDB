---
document_id: "SDB-DOC-C130B088A16523C5D222"
title: "Rust contract: crates/samueldb-model/src/temporal_relationship.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/temporal_relationship.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/temporal_relationship.contract.md"
implementation_path: "crates/samueldb-model/src/temporal_relationship.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C130B088A16523C5D222-9E73E878F3","REQ-C130B088A16523C5D222-53D0C7ED15","REQ-C130B088A16523C5D222-R153-01","REQ-C130B088A16523C5D222-R153-02","REQ-C130B088A16523C5D222-R165-01","REQ-C130B088A16523C5D222-R193-01","REQ-C130B088A16523C5D222-R195-01","REQ-C130B088A16523C5D222-R196-01","REQ-C130B088A16523C5D222-R235-01"]
test_ids: ["TEST-C130B088A16523C5D222-2B1D6194EB","TEST-C130B088A16523C5D222-DCB9B47944","TEST-C130B088A16523C5D222-374CE85C3B","TEST-C130B088A16523C5D222-R153-01","TEST-C130B088A16523C5D222-R153-02","TEST-C130B088A16523C5D222-R165-01","TEST-C130B088A16523C5D222-R193-01","TEST-C130B088A16523C5D222-R195-01","TEST-C130B088A16523C5D222-R196-01","TEST-C130B088A16523C5D222-R235-01"]
referenced_requirement_ids: ["F73","P036","P099"]
prior_document_sha256: "b91d88064dea2d9134fded162218db34623ae3a90d07e1e1e53baae4da549178"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "94f974e3ff56e33c8cdf23fafda304571ca4cf9075295348fe9ef5a3c6795c5c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C130B088A16523C5D222-9E73E878F3","REQ-C130B088A16523C5D222-53D0C7ED15"],"dependency":["TEST-C130B088A16523C5D222-374CE85C3B"],"verification":["TEST-C130B088A16523C5D222-374CE85C3B"]}}
paired_requirement_tests: [{"requirement":"REQ-C130B088A16523C5D222-R153-01","test":"TEST-C130B088A16523C5D222-R153-01","status":"NotRun"},{"requirement":"REQ-C130B088A16523C5D222-R153-02","test":"TEST-C130B088A16523C5D222-R153-02","status":"NotRun"},{"requirement":"REQ-C130B088A16523C5D222-R165-01","test":"TEST-C130B088A16523C5D222-R165-01","status":"NotRun"},{"requirement":"REQ-C130B088A16523C5D222-R193-01","test":"TEST-C130B088A16523C5D222-R193-01","status":"NotRun"},{"requirement":"REQ-C130B088A16523C5D222-R195-01","test":"TEST-C130B088A16523C5D222-R195-01","status":"NotRun"},{"requirement":"REQ-C130B088A16523C5D222-R196-01","test":"TEST-C130B088A16523C5D222-R196-01","status":"NotRun"},{"requirement":"REQ-C130B088A16523C5D222-R235-01","test":"TEST-C130B088A16523C5D222-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Versioned interval and historical transaction evidence qualification"}
r195_review: {"disposition":"Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification","remaining_gate":"Explicit approval of exact MODEL-TEMP1-overlap-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held."}
approved_design_scopes: ["MODEL-TEMP1-overlap-pure: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/temporal_relationship.rs

**Revision 043 P036:** [Candidate refinement](../../../docs/implementation/236-p036-bitemporal-mutations.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/temporal_relationship.rs` · **Owner:** [model authority](../../../docs/implementation/crates/model.md) · **Origin:** [49-audit-work-packages](../../../docs/implementation/49-audit-work-packages.md).  
**Feature obligations:** [F73](../../../docs/implementation/features/F73.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed scoped endpoints with valid/recorded intervals → staged edge or filtered historical result

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check endpoint visibility and overlap at same qualified frontier; maintain valid/effective and record history independently

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
HistoryUnavailable or ConstraintViolation on expired/invalid graph interval

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Adjacent [1,3) and [3,5) do not overlap and backdated correction preserves historical fact
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Endpoint-version temporal range joins (R073)

Join one visible edge version and both endpoint versions at the same recorded cut. For each eligible triple emit overlap only if max of query, edge and both endpoint starts is strictly less than min of their ends. Verify source nonoverlap per identity or refuse ambiguity; later corrections do not alter earlier recorded cuts. A known retained gap is absence; unavailable history is not.

## Scoped graph, spatial incidence and temporal identity (R081)

At one pinned recorded cut intersect valid intervals of the edge and both authorized endpoint versions. For edge [1,8), left version [2,5) and right version [5,9), the intersection is empty, not a single match at tick 5. Adjacent results with equal visible properties retain exact version identities; missing coverage is not a known valid-time gap.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-029](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-029), [M15-021](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m15-021).

A separately qualified temporal range join intersects the valid ranges of the edge and its two authorized endpoint versions at a shared recorded cut; compute the extent before projecting endpoint values. Touching half-open [1,5) and [5,7) never match, and omitted endpoint-version history is not proof of an authoritative gap. No wall-clock fallback.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BuildEndpointRangeWitness takes required relationship interval, exact endpoint history descriptors and recorded cut. Resolve endpoint versions within that cut; distinguish complete history evidence for the requested region from a known gap in valid-time presence. For a read join emit each strict nonempty edge/endpoint/query intersection; only a write constraint explicitly requiring endpoint presence throughout tests continuous valid coverage. Fixture [0,5) and [5,10) cover [0,10) for that write constraint; [0,5) and [6,10) does not, though a complete read history can still yield two disjoint overlaps.

## Paired interface R093 · N05

[Integration rule N05](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#n05) · [Counterpart](../../../crates/samueldb-model/src/spatial/mod.contract.md).

N05 ← crates/samueldb-model/src/spatial/mod.contract.md. JoinQualifiedTemporalRelationship takes exact eligible geometry evidence only for an explicitly admitted temporal/spatial profile, matches identities and endpoint versions at the same recorded cut, and computes strict nonempty valid-time overlap independently. Fixture corner-touch geometry true with validity [0,5) versus [5,8) yields no temporal intersection; later-cut geometry or unavailable endpoint history refuses completeness rather than becoming that known empty intersection.

## Implementation acceptance R095-MODEL-20

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

At one authorized recorded cut, query valid [1,8), edge [0,10), left [2,6), right [4,9) yield exact overlap [4,6). Right [6,9) instead gives a known empty intersection only with complete admitted history. An omitted or newly substituted endpoint version invalidates proof; no partial overlaps or inferred history are released.

## End-to-end schedule R101-N02-2

[Implementation schedule N02](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n02) · [Step 1](../../../crates/samueldb-types/src/temporal_context.contract.md#end-to-end-schedule-r101-n02-1) · [Step 3](../../../crates/samueldb-model/src/graph/path.contract.md#end-to-end-schedule-r101-n02-3). Documentary acceptance only; not executed.

N02 role 2/3 · At that cut, edge valid [2,11), endpoint left [4,9) and right [5,10), requested [0,8) intersect in exactly [5,8). If right starts at 8 instead, qualified complete histories prove no overlap; expired right-history proof cannot masquerade as that known gap. Return version-bound overlap evidence only on complete authorized inputs.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R101-N02 independently compute max(2,4,5,0)=5 and min(11,9,10,8)=8 from edge, endpoint versions and query at recorded R12. Require observed overlap [5,8) with endpoint identities, not just times. A history omission must differ from verified no overlap when right begins at tick 8; stale/current-cut endpoint fallback or exposing partial history evidence blocks observed qualification.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Consume authorized edge and endpoint versions with same recorded cut and comparable valid-time domain plus complete required history from owning model/store caller. Intersect declared ranges only after provenance and required coverage are confirmed, then hand dated evidence or staged relationship constraint to caller. Unavailable history is not known gap, and mismatched endpoint versions cannot be filled from later recorded cuts.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

At common recorded cut, a nonempty strict valid-time intersection emits the scoped endpoint/edge versions; touching half-open bounds may prove an empty intersection only when required histories are complete. Missing or expired history remains HistoryUnavailable rather than a gap. Drop staged overlap on refusal and retry with authorized retained cut/version evidence, not replacing one side with newer endpoints.

## Master clause reconciliation R117 M09-029

[Pinned master clause M09-029](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L393-L393) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m09-029). Reviewed-partial; design only, runtime NotRun.

Partition read evidence by exact edge and endpoint versions even when projected values agree. At recorded cut R12, edge [0,10), left version L1 [0,5), left L2 [5,10), right [0,10) yields two contiguous version-specific overlaps, not one witness that hides left change. Only a separately approved aggregation can collapse projection values; a lost endpoint history proof is unavailable coverage, not an authoritative valid-time gap.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified temporal relationship joins: exact endpoint versions and complete authorized valid-time coverage under one recorded cut are prerequisites. Missing or purged history cannot be reported as a proved empty intersection, and separately visible later versions cannot fill earlier evidence. Exit with half-open and correction/history controls in [38 temporal relationships and recursion](../../../docs/implementation/38-temporal-relationships-and-recursion.md); SDL-G1 single-edge reads do not enable this profile.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Require validated endpoint identities/versions, compatible exact temporal evidence and same recorded cut from shared model/caller owner interfaces. Do not reach directly into MVCC, storage, query or host time to fill temporal history and make overlap appear complete. Missing required history cannot become a known disjoint interval; return version-bound logical overlap only when all applicable evidence qualifies.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-REL-TIME: in an admitted exact relationship read at recorded cut R, query [0,7), edge [1,8), left [2,5), right [3,6) intersect in [3,5). Independent max/min oracle gives empty when right starts at 5 and coverage is proved. Missing right-endpoint history instead refuses; retain versions, verified coverage and no early/partial historical projection.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-TIM-012 · ValidTimeInterval](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-012)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R130 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R110 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L89: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L79: Failure decisions R116 | Review section |
| Serialization | L111: literal candidate | Review context |
| Compatibility | L29: Endpoint-version temporal range joins (R073) | Review section |
| Observability | L67: Implementation sign-off evidence R106 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L37: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C130B088A16523C5D222-9E73E878F3 | 14 | requirement_group |
| REQ-C130B088A16523C5D222-53D0C7ED15 | 19 | requirement_group |
| TEST-C130B088A16523C5D222-2B1D6194EB | 24 | evidence_group |
| TEST-C130B088A16523C5D222-DCB9B47944 | 67 | evidence_group |
| TEST-C130B088A16523C5D222-374CE85C3B | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R087; L48: BuildEndpointRangeWitness takes required relationship interval, exact endpoint history descriptors and recorded cut. Resolve endpoint versions within that cut; distinguish complete history evidence for the requested region from a known gap in valid-time presence. For a read join emit each strict nonempty edge/endpoint/query intersection; only a write constraint explicitly requiring endpoint presence throughout tests continuous valid coverage. Fixture [0,5) and [5,10) cover [0,10) for that write  […] | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Check endpoint visibility and overlap at same qualified frontier; maintain valid/effective and record history independently; existing IDs REQ-C130B088A16523C5D222-9E73E878F3, REQ-C130B088A16523C5D222-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R130; L102: Require validated endpoint identities/versions, compatible exact temporal evidence and same recorded cut from shared model/caller owner interfaces. Do not reach directly into MVCC, storage, query or host time to fill temporal history and make overlap appear complete. Missing required history cannot become a known disjoint interval; return version-bound logical overlap only when all applicable evidence qualifies.; existing IDs TEST-C130B088A16523C5D222-374CE85C3B | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R116; L84: At common recorded cut, a nonempty strict valid-time intersection emits the scoped endpoint/edge versions; touching half-open bounds may prove an empty intersection only when required histories are complete. Missing or expired history remains HistoryUnavailable rather than a gap. Drop staged overlap on refusal and retry with authorized retained cut/version evidence, not replacing one side with newer endpoints. | Review applicability and completeness |
| Acceptance evidence | L104–109, Implementation evidence packet R134; L108: V134-REL-TIME: in an admitted exact relationship read at recorded cut R, query [0,7), edge [1,8), left [2,5), right [3,6) intersect in [3,5). Independent max/min oracle gives empty when right starts at 5 and coverage is proved. Missing right-endpoint history instead refuses; retain versions, verified coverage and no early/partial historical projection.; existing IDs TEST-C130B088A16523C5D222-374CE85C3B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C130B088A16523C5D222-9E73E878F3, REQ-C130B088A16523C5D222-53D0C7ED15 and existing verification identifiers TEST-C130B088A16523C5D222-374CE85C3B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Endpoint version and valid/recorded intervals → scoped historical relation. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../docs/implementation/crates/model.md) · [38-temporal-relationships-and-recursion.md](../../../docs/implementation/38-temporal-relationships-and-recursion.md) · [461-r130-complete-dependency-and-authority-register.md](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md) · [mod.contract.md](spatial/mod.contract.md) · [path.contract.md](graph/path.contract.md).

### Normative behaviour and paired acceptance

**REQ-C130B088A16523C5D222-R153-01.** MUST keep valid interval and recorded cut distinct

**TEST-C130B088A16523C5D222-R153-01 (NotRun; verifies REQ-C130B088A16523C5D222-R153-01).** Relationship valid [4,8) added at recorded c12; query c11 cannot infer it from later record, c12 permits matching t6. (NotRun).

**REQ-C130B088A16523C5D222-R153-02.** MUST refuse proven-empty claim when required endpoint/history is unavailable

**TEST-C130B088A16523C5D222-R153-02 (NotRun; verifies REQ-C130B088A16523C5D222-R153-02).** At valid t7 endpoint B coverage purged at requested c9; report unavailable, not no relationship. (NotRun).

### Applicability and remaining decisions

Later temporal relationship joins. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish endpoint version and valid/recorded intervals under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [118-sdl-bitemporal-and-clock-boundary.md](../../../docs/implementation/118-sdl-bitemporal-and-clock-boundary.md) · [236-p036-bitemporal-mutations.md](../../../docs/implementation/236-p036-bitemporal-mutations.md).

**REQ-C130B088A16523C5D222-R165-01.** Temporal relationship MUST validate same-cut endpoint coverage and independently apply effective and recorded dimensions; correction preserves prior recorded relation and cannot satisfy a missing retained cutoff with latest state.

**TEST-C130B088A16523C5D222-R165-01 (NotRun; verifies REQ-C130B088A16523C5D222-R165-01).** NotRun: Correction moves valid interval [2,5) to [3,5) at recorded 20; lookup recorded 19 still sees [2,5), and unavailable recorded 19 refuses rather than uses 20.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Retain effective interval and recorded evidence independently. Adjacent half-open intervals meet but do not overlap; backdated replacement stages new recorded version rather than rewriting earlier history. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [236-p036-bitemporal-mutations.md](../../../docs/implementation/236-p036-bitemporal-mutations.md) · [49-audit-work-packages.md](../../../docs/implementation/49-audit-work-packages.md) · [F73.md](../../../docs/implementation/features/F73.md) · [RUST-CONTRACT-INDEX.md](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

**REQ-C130B088A16523C5D222-R193-01.** Retain effective interval and recorded evidence independently; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-C130B088A16523C5D222-R193-01 (NotRun; verifies REQ-C130B088A16523C5D222-R193-01).** [1,3) and [3,5) yield no overlap; a correction recorded later remains absent from prior snapshot.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Versioned interval and historical transaction evidence qualification.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Compute exact max-start/min-end for supplied edge and both endpoint versions and requested interval after matching identity and fixture recorded-cut/axis. Only strict lo<hi yields overlap; no historical source reads, no proof of continuous write constraint. Pure finite typed fixture operation, no actual authenticated database/view, catalog discovery, storage, provider, clock access, source mutation, transaction, durable receipt or output authority. Caller supplies a fully owned immutable fixture, explicit compatible descriptor/provenance and bounded work/retention grant; any scope evidence herein identifies only fixture origin, never authenticates live data. Check exact typed identities and checked host indexing; all backing/scratch allocations fallible and charged under original Resource custody via Core; no new allocator or direct dependency. Work exhaustion or malformed input discards private result; no partial output or guessed absence. Keep immutable source intact. No serialized ABI/physical layout. Actual implementation and runtime acceptance NotRun.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [31-temporal-and-measurement-contexts.md](../../../docs/implementation/31-temporal-and-measurement-contexts.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-C130B088A16523C5D222-R195-01.** This temporal_relationship role MUST perform its exact fixture computation and retain the stated owner boundary, not infer authorization or completeness from unrelated evidence.

**TEST-C130B088A16523C5D222-R195-01 (NotRun; verifies REQ-C130B088A16523C5D222-R195-01).** At one fixture cut edge[1,8), left[2,6), right[4,9), request[0,10) returns [4,6); right start=6 gives Disjoint; missing version or different recorded cut refuses. Actual acceptance NotRun.

**Design handoff disposition:** Positive narrowly scoped pure logical design candidate, subject to approval; no runtime qualification.

**Remaining gate:** Explicit approval of exact MODEL-TEMP1-overlap-pure pure logical fixture scope and closed native Model graph; no actual database feature activation. Broader owner/provider authority remains separately held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-model/src/temporal_relationship.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): MODEL-TEMP1-overlap-pure. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C130B088A16523C5D222-R196-01.** Preserve exact approved role crates/samueldb-model/src/temporal_relationship.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C130B088A16523C5D222-R196-01 (NotRun; verifies REQ-C130B088A16523C5D222-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-model/src/temporal_relationship.contract.md membership and scope MODEL-TEMP1-overlap-pure with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## R235 integrated isolated Model fixture candidate

**REQ-C130B088A16523C5D222-R235-01.** Validate all intervals and recorded cut/axis before exact comparison; max starts/min ends, strict overlap only. Maintain original exact Model normal edges and no live provider authority, durable claim or source mutation. Original contract and prior scope remain controlling.

**TEST-C130B088A16523C5D222-R235-01 (NotRun in documentary register; separate local evidence).** Actual [4,6), touching disjoint, missing/changed cut refusal. External owner supplies exact typed inputs and original Resource custody without Model dev/build edge. Unavailable source roles and private unit children remain separately held.
