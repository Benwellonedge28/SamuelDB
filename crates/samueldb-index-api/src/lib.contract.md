---
document_id: "SDB-DOC-1599EAABD9725114DB2C"
title: "Rust contract: crates/samueldb-index-api/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-index-api/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-index-api/src/lib.contract.md"
implementation_path: "crates/samueldb-index-api/src/lib.rs"
parent_contract: "docs/implementation/crates/index-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1599EAABD9725114DB2C-813FFB0E44","REQ-1599EAABD9725114DB2C-6D2BA34116","REQ-1599EAABD9725114DB2C-R153-01","REQ-1599EAABD9725114DB2C-R153-02","REQ-1599EAABD9725114DB2C-R193-01","REQ-1599EAABD9725114DB2C-R196-01","REQ-1599EAABD9725114DB2C-R197-01","REQ-1599EAABD9725114DB2C-R234-01"]
test_ids: ["TEST-1599EAABD9725114DB2C-A2E94225D0","TEST-1599EAABD9725114DB2C-1559B87472","TEST-1599EAABD9725114DB2C-988B5DEC8E","TEST-1599EAABD9725114DB2C-R153-01","TEST-1599EAABD9725114DB2C-R153-02","TEST-1599EAABD9725114DB2C-R193-01","TEST-1599EAABD9725114DB2C-R196-01","TEST-1599EAABD9725114DB2C-R197-01","TEST-1599EAABD9725114DB2C-R234-01"]
referenced_requirement_ids: ["F18","F46","P099"]
prior_document_sha256: "a18663990ccffef64a027ce809db8d3eed0e2b044cdf4d70580a2d378fd689b2"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ed81aca8297c1bac58b1e8dfae0765d77c206ba2e8d4c4854eb907617a467f2c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1599EAABD9725114DB2C-813FFB0E44","REQ-1599EAABD9725114DB2C-6D2BA34116"],"dependency":["TEST-1599EAABD9725114DB2C-988B5DEC8E"],"verification":["TEST-1599EAABD9725114DB2C-988B5DEC8E"]}}
paired_requirement_tests: [{"requirement":"REQ-1599EAABD9725114DB2C-R153-01","test":"TEST-1599EAABD9725114DB2C-R153-01","status":"NotRun"},{"requirement":"REQ-1599EAABD9725114DB2C-R153-02","test":"TEST-1599EAABD9725114DB2C-R153-02","status":"NotRun"},{"requirement":"REQ-1599EAABD9725114DB2C-R193-01","test":"TEST-1599EAABD9725114DB2C-R193-01","status":"NotRun"},{"requirement":"REQ-1599EAABD9725114DB2C-R196-01","test":"TEST-1599EAABD9725114DB2C-R196-01","status":"NotRun"},{"requirement":"REQ-1599EAABD9725114DB2C-R197-01","test":"TEST-1599EAABD9725114DB2C-R197-01","status":"NotRun"},{"requirement":"REQ-1599EAABD9725114DB2C-R234-01","test":"TEST-1599EAABD9725114DB2C-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Approve actual facade exports, selected module list and direct dependency graph."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["IX-BTREE-F1: D4 scoped; runtime NotRun","IX-HASH-F1: D4 scoped; runtime NotRun","IX-INVERTED-F1: D4 scoped; runtime NotRun","IX-SPATIAL-F1: D4 scoped; runtime NotRun","IX-VECTOR-F1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-index-api/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-index-api/src/lib.rs` · **Owner:** [index-api authority](../../../docs/implementation/crates/index-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F18](../../../docs/implementation/features/F18.md), [F46](../../../docs/implementation/features/F46.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the index-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for index-api; bind declared sibling modules (index, index_descriptor, index_error, index_key, index_provider, index_scan), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Derived index keys, candidate evidence and provider dispatch (R082)

Export descriptors and candidate-scan interfaces without constructors for activation or completeness proof. Compiling one provider module into the profile does not register or activate it; an unactivated but constructible descriptor remains ineligible through the public façade.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M16-008](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m16-008).

A new family requires an admitted descriptor/scan/evidence bundle tied to its qualifying reference operator, not merely successful trait registration. A column pruning summary cannot supply graph-adjacency cover even when the same page comparator is available. Missing bundle field refuses candidate suppression.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input RegisteredFamily and optional access qualification; output typed candidate-port façade, never an exact authority by itself. Resolve family descriptor/proof role then require comparator, cover and scope proof before issuing live lease to owner. Missing evidence drops provisional handles. Fixture: candidate-only plugin cannot claim complete exact ordering or mutate catalog generation through a registration hook.

## Paired interface R093 · Q13

[Integration rule Q13](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q13) · [Counterpart](../../../crates/samueldb-index-hash/src/lib.contract.md).

Q13 controlling consumer of hash-provider registration/evidence. Advertise only declared equality/coverage class after qualification; route ordered range separately. Fixture: valid covered exact-key probe may choose admitted hash provider; a request for ascending range cannot reuse hash-only bucket order as comparator evidence.

## Implementation acceptance R097-QUERY-06

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D06 provider advertised is not enabled. Register an approved candidate-only provider and prove its qualified capability query returns declared comparator/evidence role, not automatic activation. Control ask façade for range/order operation not included in registered bundle, require Unsupported before opening provider and preserve unrelated capabilities. Record qualified operation set, zero unauthorized provider calls, and unchanged catalog.

## End-to-end schedule R102-Q03-2

[Implementation schedule Q03](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#q03) · [Step 1](../../../crates/samueldb-query/src/logical_plan.contract.md#end-to-end-schedule-r102-q03-1) · [Step 3](../../../crates/samueldb-query/src/execution/spatial_join.contract.md#end-to-end-schedule-r102-q03-3). Documentary acceptance only; not executed.

Q03 role 2. Any optional derived spatial provider may offer only conservative candidate hints under Q03 same typed extent and fully qualified cover. Valid evidence retains the corner candidate independently of row projection. Control missing right extent proof or unknown boundary rule prohibits exact exclusion; close tentative provider lease and proceed only through independently eligible same-cut reference, not latest/cached hidden extent.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Measure selected optional spatial provider registration, authorized family qualifier, candidate span coverage and actual capability exposure, independent of count of catalog or write ports. Reference closed-extent oracle retains an eligible corner candidate without asserting exact result truth. A provider without right-side coverage cannot authorize exclusion; advertising exact output or starting unrequested activation is a signoff blocker.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Expose only qualified descriptor/candidate/evidence contracts and allowed typed resource/capability ports, never concrete index implementations or query authority. Route registrations through independently provided provider and owner eligibility, then hand candidate handles to query under scope/generation. Missing family/profile/coverage or unsafe closure refuses instead of provisioning a hidden default plugin, index activation or sorted range on hash-only support.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Exactly registered family with qualified descriptor and requested evidence class can create candidate-side access, but unsupported sorted scan on hash-only provider or shadow lacking live generation proof refuses dispatch. Release provisional registration/lease without changing catalog. Retry through separately qualified provider at original cut and same semantics, never broadening default-family behavior or mutating owner data through API.

## Master clause reconciliation R119 M09-069

[Pinned master clause M09-069](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L452-L452) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m09-069). Reviewed-partial; design only, runtime NotRun.

Common index adapter exposes role-qualified candidate semantics, not authority from equal value shape across models. Compare stable model roles, exact equality and scope before reusing index family; mismatched shape semantics refuses shared access even if key bytes equal. Independent authorized operand references may still be evaluated through their own qualified ports.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Optional derived-index façade, not a requirement to implement G1-V typed reference scan; first lexical/physical family activation is its own gate. Require actual exact candidate/refinement and owned generation/coverage proof for selected registered family before advertisement. While gated do not expose approximation as primary scan, autoload an index implementation or substitute a differently covered provider.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Expose intentionally small typed provider/candidate/evidence boundaries using allowed types/core/resource/error, not concrete index families or catalog/optimizer runtime. Composition/provider registration supplies explicitly qualified implementations; query refines against authoritative committed rows. Unknown family or incomplete required qualifier has no access handle; do not select a default family or activate a metadata generation merely because crate is compiled.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Register an optional family scoped to candidate-only equality access. Independent dispatch matrix predicts exposed qualified equality role but no ordered-range result/grant; unrecognized required qualifier also blocks. Record compile/selected feature closure, actual provider invocation count and mode decision, validating no provider opening or catalog activation on unsupported range. G1-V typed reference path qualifies independently.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-index-api/src/lib.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L41: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L27: Derived index keys, candidate evidence and provider dispatch (R082) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-index-api/src/lib.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1599EAABD9725114DB2C-813FFB0E44 | 12 | requirement_group |
| REQ-1599EAABD9725114DB2C-6D2BA34116 | 17 | requirement_group |
| TEST-1599EAABD9725114DB2C-A2E94225D0 | 22 | evidence_group |
| TEST-1599EAABD9725114DB2C-1559B87472 | 61 | evidence_group |
| TEST-1599EAABD9725114DB2C-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/index-api.md](../../../docs/implementation/crates/index-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R088; L42: Input RegisteredFamily and optional access qualification; output typed candidate-port façade, never an exact authority by itself. Resolve family descriptor/proof role then require comparator, cover and scope proof before issuing live lease to owner. Missing evidence drops provisional handles. Fixture: candidate-only plugin cannot claim complete exact ordering or mutate catalog generation through a registration hook. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for index-api; bind declared sibling modules (index, index_descriptor, index_error, index_key, index_provider, index_scan), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-1599EAABD9725114DB2C-813FFB0E44, REQ-1599EAABD9725114DB2C-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R128; L96: Expose intentionally small typed provider/candidate/evidence boundaries using allowed types/core/resource/error, not concrete index families or catalog/optimizer runtime. Composition/provider registration supplies explicitly qualified implementations; query refines against authoritative committed rows. Unknown family or incomplete required qualifier has no access handle; do not select a default family or activate a metadata generation merely because crate is compiled.; existing IDs TEST-1599EAABD9725114DB2C-988B5DEC8E | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: Exactly registered family with qualified descriptor and requested evidence class can create candidate-side access, but unsupported sorted scan on hash-only provider or shadow lacking live generation proof refuses dispatch. Release provisional registration/lease without changing catalog. Retry through separately qualified provider at original cut and same semantics, never broadening default-family behavior or mutating owner data through API. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R133; L102: Register an optional family scoped to candidate-only equality access. Independent dispatch matrix predicts exposed qualified equality role but no ordered-range result/grant; unrecognized required qualifier also blocks. Record compile/selected feature closure, actual provider invocation count and mode decision, validating no provider opening or catalog activation on unsupported range. G1-V typed reference path qualifies independently.; existing IDs TEST-1599EAABD9725114DB2C-988B5DEC8E | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1599EAABD9725114DB2C-813FFB0E44, REQ-1599EAABD9725114DB2C-6D2BA34116 and existing verification identifiers TEST-1599EAABD9725114DB2C-988B5DEC8E are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Side-effect-free façade of declared index API contracts and gated eligibility interfaces.

Controlling and related design paths: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [index-api.md](../../../docs/implementation/crates/index-api.md) · [index_provider.contract.md](index_provider.contract.md) · [index_error.contract.md](index_error.contract.md).

### Normative behaviour and paired acceptance

**REQ-1599EAABD9725114DB2C-R153-01.** Façade MUST NOT depend on or re-export concrete providers as implicit capability.

**TEST-1599EAABD9725114DB2C-R153-01 (NotRun; verifies REQ-1599EAABD9725114DB2C-R153-01).** NotRun — Compile only index API with no eligible family; imported namespace contains no concrete hash-provider alias.

**REQ-1599EAABD9725114DB2C-R153-02.** Registration MUST leave unsupported family-operation combinations ineligible without leaking provisional leases.

**TEST-1599EAABD9725114DB2C-R153-02 (NotRun; verifies REQ-1599EAABD9725114DB2C-R153-02).** NotRun — Request ordered scan through registered equality-only family at cut 77; no ordered dispatch and provisional lease released.

### Applicability and remaining decisions

Qualified existing candidate profile only; candidate evidence is not authoritative query result or commit proof.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

The API facade exposes abstract immutable descriptor, provider eligibility, typed candidate and error contracts; concrete provider admission belongs to composition. Import creates no provider or storage lease. Make fallible operations consume only explicitly admitted handles, preserving private candidate scope and disallowing generic untyped index-name routing.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md).

**REQ-1599EAABD9725114DB2C-R193-01.** The index API facade MUST separate capability declarations from admitted provider handles and concrete dispatch.

**TEST-1599EAABD9725114DB2C-R193-01 (NotRun; verifies REQ-1599EAABD9725114DB2C-R193-01).** A valid descriptor without live pinned provider evidence cannot be used to open a cursor via facade. A provider reporting stale generation cannot cause another automatically; importing facade alone has zero provider creation.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Approve actual facade exports, selected module list and direct dependency graph..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Fixture API facade exposes only fixture-qualified types/safe constructors to concrete family crate, no unchecked raw handle or concrete provider reexport. Static checked family admission seam only, no I/O on import; existing live ActiveIndex API unqualified. Private original fixture result cannot become active index witness.

IX-*-F1 synthetic immutable candidate profiles: actual typed candidate index construction/retrieval on complete admitted in-memory original fixture source; no live provider, persistence, transaction maintenance, catalog activation, public query release or policy implementation. Each family independently selected. Scope=(source identity,tenant,relation,catalog/descriptor epoch,policy scope,original cut,generation), each identity exact owner-supplied fixture witness. Row identity nonzero private 16-byte identity separate from logical key. Expected complete row ID inventory separately supplied before family stage, exact comparison of independently supplied identities against complete observed records; reject duplicates/missing/additions after charged original enumeration, never infer empty from incomplete. Private IndexStage retains exact descriptor/generation and origin source borrow tied to lifetime; no new live lease. Current fixture policy/scope checked at admission and final candidate transfer; no live authority claim. Candidate result = complete private ordered list of row IDs, optionally positions/scores as named family plus exact origin/descriptor/cut witness. Candidate completeness only relative to declared fixture predicate; not public result, public row truth or actual database coverage. No fallback, automatic provider installation or cursor migration.

Use existing RequestGrant, immutable borrowed inputs and measured retained tickets/charged backing. Exact same-domain Types comparators when admitted; Rational math only through a selected permitted Numeric edge. Checked extent/work, fallible measured capacity, no unchecked code or infallible allocating Clone. Validate scope/selector/cut/generation/descriptor and current stop before payload. Invalid semantic evidence only after charged complete observation; unsupported operation distinct from incomplete/corrupt proof; uninspected data gives only actual scoped refusal. Stage all private row IDs/keys/scores/positions separately charged; final whole result after origin proof and current grant; no partial prefix. Dispose each backing before refund, retain unresolved custody on uncertain cleanup. Stable exact comparisons, no fixed logical limit or host float. No live provider/cutover qualification.

Graph: existing x86_64-unknown-linux-gnu edition2021 lib targets, default-off independent family selector ix-btree-f1/ix-hash-f1/ix-inverted-f1/ix-spatial-f1/ix-vector-f1 selects index-api local-fixture selector and existing g1-v default-off dependencies. Index API exact seven roles index,index_descriptor,index_error,index_key,index_provider,index_scan,lib; API→Types,Core,Resource,Error. Family one existing lib.rs; family→API,Types,Resource,Error; additional Encoding for B-tree/Hash and Numeric for Spatial/Vector only. Inherited closure Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. If Encoding selected Encoding→Types,Numeric,Resource,Platform,Error; Platform→Error,Resource. Existing G1-V roles Types9, Numeric13, Core11, Registry7, Resource8, Error7; B-tree/Hash add Encoding10,Platform6. API+family+55 dependencies=63, B-tree/Hash add16=79. No other role, source, dependency, proc-macro/dev/build/external edge or target. Private fixtures inside existing lib; no actual manifest or source, no build or runtime evidence.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md) · [type_descriptor.contract.md](../../samueldb-types/src/type_descriptor.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-1599EAABD9725114DB2C-R196-01.** Facade MUST expose scoped fixture interfaces, never concrete provider activation, transaction or implicit family import.

**TEST-1599EAABD9725114DB2C-R196-01 (NotRun; verifies REQ-1599EAABD9725114DB2C-R196-01).** IXL01 private selected family fixture build/seek works; external import of concrete provider from API and live ActiveIndex from fixture result unavailable; default selector disabled. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-index-api/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): IX-BTREE-F1; IX-HASH-F1; IX-INVERTED-F1; IX-SPATIAL-F1; IX-VECTOR-F1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1599EAABD9725114DB2C-R197-01.** Preserve exact approved role crates/samueldb-index-api/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1599EAABD9725114DB2C-R197-01 (NotRun; verifies REQ-1599EAABD9725114DB2C-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-index-api/src/lib.contract.md membership and scope IX-BTREE-F1; IX-HASH-F1; IX-INVERTED-F1; IX-SPATIAL-F1; IX-VECTOR-F1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 selected immutable fixture source candidate

REQ-1599EAABD9725114DB2C-R234-01: Default-off local-fixture shared seven-role API only; concrete family independent selection, no live authority or new dependency.

TEST-1599EAABD9725114DB2C-R234-01: Six isolated selected graphs, no production activation; compile and tests in separate local evidence. Local independently selected build evidence is separate. No live provider, public query result, new external dependency, workspace activation, persistence or cutover claim.
