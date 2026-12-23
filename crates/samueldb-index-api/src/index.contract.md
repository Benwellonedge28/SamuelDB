---
document_id: "SDB-DOC-8E8599949AE7A7D9E2F3"
title: "Rust contract: crates/samueldb-index-api/src/index.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-index-api/src/index.rs"
contract_level: 4
design_path: "crates/samueldb-index-api/src/index.contract.md"
implementation_path: "crates/samueldb-index-api/src/index.rs"
parent_contract: "docs/implementation/crates/index-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8E8599949AE7A7D9E2F3-813FFB0E44","REQ-8E8599949AE7A7D9E2F3-6D2BA34116","REQ-8E8599949AE7A7D9E2F3-R153-01","REQ-8E8599949AE7A7D9E2F3-R153-02","REQ-8E8599949AE7A7D9E2F3-R164-01","REQ-8E8599949AE7A7D9E2F3-R193-01","REQ-8E8599949AE7A7D9E2F3-R196-01","REQ-8E8599949AE7A7D9E2F3-R197-01","REQ-8E8599949AE7A7D9E2F3-R234-01"]
test_ids: ["TEST-8E8599949AE7A7D9E2F3-A2E94225D0","TEST-8E8599949AE7A7D9E2F3-E3641F06A0","TEST-8E8599949AE7A7D9E2F3-765BC025D7","TEST-8E8599949AE7A7D9E2F3-R153-01","TEST-8E8599949AE7A7D9E2F3-R153-02","TEST-8E8599949AE7A7D9E2F3-R164-01","TEST-8E8599949AE7A7D9E2F3-R193-01","TEST-8E8599949AE7A7D9E2F3-R196-01","TEST-8E8599949AE7A7D9E2F3-R197-01","TEST-8E8599949AE7A7D9E2F3-R234-01"]
referenced_requirement_ids: ["F18","F46"]
prior_document_sha256: "14515d30084f40fb682737758d5a585ea7f7ac8f8d3ac112f70273297901bf69"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "feb61fd87a764704ffad76cb0dd619fd137a70f4a4e52708de2612cda7ea4d45"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-8E8599949AE7A7D9E2F3-813FFB0E44","REQ-8E8599949AE7A7D9E2F3-6D2BA34116"],"dependency":["TEST-8E8599949AE7A7D9E2F3-765BC025D7"],"verification":["TEST-8E8599949AE7A7D9E2F3-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-8E8599949AE7A7D9E2F3-R153-01","test":"TEST-8E8599949AE7A7D9E2F3-R153-01","status":"NotRun"},{"requirement":"REQ-8E8599949AE7A7D9E2F3-R153-02","test":"TEST-8E8599949AE7A7D9E2F3-R153-02","status":"NotRun"},{"requirement":"REQ-8E8599949AE7A7D9E2F3-R164-01","test":"TEST-8E8599949AE7A7D9E2F3-R164-01","status":"NotRun"},{"requirement":"REQ-8E8599949AE7A7D9E2F3-R193-01","test":"TEST-8E8599949AE7A7D9E2F3-R193-01","status":"NotRun"},{"requirement":"REQ-8E8599949AE7A7D9E2F3-R196-01","test":"TEST-8E8599949AE7A7D9E2F3-R196-01","status":"NotRun"},{"requirement":"REQ-8E8599949AE7A7D9E2F3-R197-01","test":"TEST-8E8599949AE7A7D9E2F3-R197-01","status":"NotRun"},{"requirement":"REQ-8E8599949AE7A7D9E2F3-R234-01","test":"TEST-8E8599949AE7A7D9E2F3-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Exact selected provider/coverage witness format and query admission profile unresolved."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["IX-BTREE-F1: D4 scoped; runtime NotRun","IX-HASH-F1: D4 scoped; runtime NotRun","IX-INVERTED-F1: D4 scoped; runtime NotRun","IX-SPATIAL-F1: D4 scoped; runtime NotRun","IX-VECTOR-F1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-index-api/src/index.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-index-api/src/index.rs` · **Owner:** [index-api authority](../../../docs/implementation/crates/index-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F18](../../../docs/implementation/features/F18.md), [F46](../../../docs/implementation/features/F46.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Qualified index descriptor/candidate range and snapshot → bounded candidates

This file operates inside the index-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Verify epoch, comparator and staged activation; evaluate authoritative typed rows as applicable

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
StaleIndex or unsupported profile; exact plan or refuse

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Unactivated shadow cannot alter query result or constraint truth
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Derived index keys, candidate evidence and provider dispatch (R082)

Each open candidate run captures descriptor generation, snapshot, predicate fingerprint and equality/order profile. Check incoming page evidence against that captured run before accepting candidate IDs. Attaching a valid page from a different predicate under the same generation fails or invalidates the whole run, never extends its successful result.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AuthorizedAccessPlan, InUseGeneration and exact refinement requirement; output private typed candidate stream with live lease and evidence class. Match descriptor and coverage before use, qualify reference replacement independently, and close cursor before any generation release. Fixture: verified empty index span may complete; a structurally missing page refuses and cannot suppress authoritative rows.

## Paired interface R092 · Q09

[Integration rule Q09](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q09) · [Counterpart](../../../crates/samueldb-index-btree/src/lib.contract.md).

Q09 consumer of qualified B-tree provider evidence. Accept candidate range stream only with matching authorized generation, cut, comparator and half-open bound proof. Distinguish private candidate lease from authoritative row refinement. Fixture: complete [a,c) stream may refine a,b; stale generation cannot report verified empty just because its cursor exhausted.

## Implementation acceptance R097-QUERY-07

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D07 complete empty vs stale empty. Admit optional indexed extent under pinned qualified descriptor and sealed empty cover; reference verifies no visible rows, and exact empty can complete. Control change only proof generation while keeping no candidate rows; cannot treat expired generation cursor exhaustion as exact empty. Close provider lease, and separately admit same-cut reference or return refusal.

## End-to-end schedule R101-Q04-3

[Implementation schedule Q04](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q04) · [Step 1](../../../crates/samueldb-index-hash/src/lib.contract.md#end-to-end-schedule-r101-q04-1) · [Step 2](../../../crates/samueldb-index-api/src/index_provider.contract.md#end-to-end-schedule-r101-q04-2). Documentary acceptance only; not executed.

Q04 role 3. Allow same-cut exact reference or eligible covered candidate path, not silent read at latest. Positive fixture yields visible key 2 once despite collision under qualified index route. Mis-scoped/partial probe cannot suppress authoritative record or create successful zero-row result. Require exact lease return/charge release, with scoped proof and typed refusal logged privately.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Record cut, qualified exact equality descriptor, candidate collision bucket and authoritative row identity retained during scoped probe. Independently scan typed Integer keys 1 and 2 to confirm key 2 appears exactly once after collision refinement. A stale probe that switches to latest or maps missing coverage into ordinary absent row blocks signoff; count actual attempt- and provider-owned lease release separately.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build candidate-port entry over qualified descriptor, expected coverage class and caller-held snapshot/capability evidence. Check scoped lease before dispatch, route only the selected family, and return private candidates plus typed complete/incomplete disposition to the authorized query refiner. Candidate provider owns neither final policy nor authoritative rows. If generation/cover is uncertain, close candidate lease and report ineligible; do not substitute current generation or assume EOF.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

A qualified extent plus same-cut scope, comparator and verified terminal may feed exact authoritative refinement; a stale lease or apparently empty cursor with incomplete cover cannot suppress authoritative rows. Close provisional owned cursor and preserve old retained generation pins; retry only under independently authorized same-cut reference or qualified lease. Never substitute latest scope, broaden access or use provider fallback to report empty.

## Master clause reconciliation R119 M16-008

[Pinned master clause M16-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L883-L883) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m16-008). Reviewed-partial; design only, runtime NotRun.

Carry additional-family proof classes into candidate handoff despite a common abstract API. Coverage is sufficient only for the qualified residual, projection and scope; recognizing structure family does not imply exact result ownership. Unknown qualifier releases candidate lease before independently routing same-cut reference, never verified empty.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Optional family-qualified candidate access over committed underlying rows, later than G1-V reference. Need exact scoped lease, cover and authoritative refinement parity from responsible owners, including incomplete-empty and collision controls. While gated use independently admitted same-cut reference or refuse, never using candidate EOF as proved absence or promising same-filter/latest fallback.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use admitted descriptor, scope, cut and cover class from authorized query with provider evidence through allowed typed/resource ports. Keep candidate cursor and generation witness distinct from authoritative row/result ownership; no direct catalog writer, scheduler or query implementation reverse edge. Unsupported generation/refinement proof yields ineligible private access, not successful exact-empty result or wider access.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Optional exact hash family first approved with pinned descriptor and verified zero candidate cover. Independent authoritative reference confirms empty for same-cut fixture; control serves same empty payload from retired generation without cover and must not certify empty. Save lease identity, candidate qualification/refusal, underlying reference gate and actual lease release proof rather than interpreting cursor exhaustion as success.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-020

**Exact indexless candidate safety.**

- **Input and exact expected result:** Optional exact candidate path over typed wide values 2^100,2^100+1 with range [2^100+1,+unbounded) must retain the latter only under qualified reference order. Independently compare exact integers and authoritative visibility; a candidate missing the eligible latter cannot be silently certified because staged result is empty
- **Scope, failure and reviewer evidence:** Missing proof or wrong comparator closes candidate lease, use only independently qualified same-cut reference or refuse. Record candidate class, refined occurrence and no inferred completeness, baseline G1-V needs no index.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-index-api/src/index.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L27: Derived index keys, candidate evidence and provider dispatch (R082) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-index-api/src/index.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8E8599949AE7A7D9E2F3-813FFB0E44 | 12 | requirement_group |
| REQ-8E8599949AE7A7D9E2F3-6D2BA34116 | 17 | requirement_group |
| TEST-8E8599949AE7A7D9E2F3-A2E94225D0 | 22 | evidence_group |
| TEST-8E8599949AE7A7D9E2F3-E3641F06A0 | 55 | evidence_group |
| TEST-8E8599949AE7A7D9E2F3-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/index-api.md](../../../docs/implementation/crates/index-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: Input AuthorizedAccessPlan, InUseGeneration and exact refinement requirement; output private typed candidate stream with live lease and evidence class. Match descriptor and coverage before use, qualify reference replacement independently, and close cursor before any generation release. Fixture: verified empty index span may complete; a structurally missing page refuses and cannot suppress authoritative rows. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Verify epoch, comparator and staged activation; evaluate authoritative typed rows as applicable; existing IDs REQ-8E8599949AE7A7D9E2F3-813FFB0E44, REQ-8E8599949AE7A7D9E2F3-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R128; L90: Use admitted descriptor, scope, cut and cover class from authorized query with provider evidence through allowed typed/resource ports. Keep candidate cursor and generation witness distinct from authoritative row/result ownership; no direct catalog writer, scheduler or query implementation reverse edge. Unsupported generation/refinement proof yields ineligible private access, not successful exact-empty result or wider access.; existing IDs TEST-8E8599949AE7A7D9E2F3-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: A qualified extent plus same-cut scope, comparator and verified terminal may feed exact authoritative refinement; a stale lease or apparently empty cursor with incomplete cover cannot suppress authoritative rows. Close provisional owned cursor and preserve old retained generation pins; retry only under independently authorized same-cut reference or qualified lease. Never substitute latest scope, broaden access or use provider fallback to report empty. | Review applicability and completeness |
| Acceptance evidence | L92–97, Implementation evidence packet R133; L96: Optional exact hash family first approved with pinned descriptor and verified zero candidate cover. Independent authoritative reference confirms empty for same-cut fixture; control serves same empty payload from retired generation without cover and must not certify empty. Save lease identity, candidate qualification/refusal, underlying reference gate and actual lease release proof rather than interpreting cursor exhaustion as success.; existing IDs TEST-8E8599949AE7A7D9E2F3-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-8E8599949AE7A7D9E2F3-813FFB0E44, REQ-8E8599949AE7A7D9E2F3-6D2BA34116 and existing verification identifiers TEST-8E8599949AE7A7D9E2F3-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Private candidates with cut, generation, descriptor and cover evidence to query-owner refinement.

Controlling and related design paths: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [index-api.md](../../../docs/implementation/crates/index-api.md) · [index_descriptor.contract.md](index_descriptor.contract.md) · [index_scan.contract.md](index_scan.contract.md).

### Normative behaviour and paired acceptance

**REQ-8E8599949AE7A7D9E2F3-R153-01.** Candidate dispatch MUST require exact admitted descriptor generation, cut and cover class.

**TEST-8E8599949AE7A7D9E2F3-R153-01 (NotRun; verifies REQ-8E8599949AE7A7D9E2F3-R153-01).** NotRun — Admit generation G1 at cut 103, then expose a valid range from G2; verify no candidate dispatch.

**REQ-8E8599949AE7A7D9E2F3-R153-02.** Returned candidate run MUST not claim authoritative predicate completion on incomplete coverage.

**TEST-8E8599949AE7A7D9E2F3-R153-02 (NotRun; verifies REQ-8E8599949AE7A7D9E2F3-R153-02).** NotRun — Lose final page of range spanning 100–120 and assert incomplete result, not exact empty or complete prefix.

### Applicability and remaining decisions

Qualified existing candidate profile only; candidate evidence is not authoritative query result or commit proof.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 164 — Typed reference query and advisory index reconciliation

Design-only first G1-V adjunct. The reference implementation is the only selected query path; no physical provider, online activation, dependency, format, write, runtime claim or D4 promotion is implied.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [index_provider.contract.md](index_provider.contract.md) · [index_scan.contract.md](index_scan.contract.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md).

**REQ-8E8599949AE7A7D9E2F3-R164-01.** For first G1-V the adjunct MUST return only private AdvisoryEligible or typed AdvisoryIneligible classification to the owning query path; do not construct candidate streams, leases or alternate output/cursors. Eligibility alone never substitutes for reference evaluation.

**TEST-8E8599949AE7A7D9E2F3-R164-01 (NotRun; verifies REQ-8E8599949AE7A7D9E2F3-R164-01).** NotRun: Classify exact eligible Integer interval with a fabricated descriptor and a spy provider; spy stays unopened and only reference pages are observable.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.


## Revision 193 — Remaining source-companion contract reconciliation

Represent the private index operation as an admitted descriptor identity, predicate/range, cut, comparator edition, current pin and completeness classification. Validate same descriptor and pin throughout the candidate stream; completion is a separate end marker bound to this request. Cancellation or failed final proof leaves no complete candidate set; query may request a separately authorized exact scan but must not merge a partial candidate stream into a new result by default.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md).

**REQ-8E8599949AE7A7D9E2F3-R193-01.** Index candidate results MUST remain private until cut/coverage proof is complete, including the zero-candidate case.

**TEST-8E8599949AE7A7D9E2F3-R193-01 (NotRun; verifies REQ-8E8599949AE7A7D9E2F3-R193-01).** At cut 20, an empty first fragment arrives without terminal coverage. Treat as incomplete; at same cut a complete empty stream with valid proof allows candidate exhaustion but not authoritative query release. An end marker for another predicate must refuse.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Exact selected provider/coverage witness format and query admission profile unresolved..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Execute(bound fixture provider,family-specific predicate,grant)→complete private candidate or scoped refusal. Route exact selected operation; admit stage/query at original witness, verify complete result and current grant in scan boundary, move whole result once. No live provider, actual query rewrite, activation or commit proof.

IX-*-F1 synthetic immutable candidate profiles: actual typed candidate index construction/retrieval on complete admitted in-memory original fixture source; no live provider, persistence, transaction maintenance, catalog activation, public query release or policy implementation. Each family independently selected. Scope=(source identity,tenant,relation,catalog/descriptor epoch,policy scope,original cut,generation), each identity exact owner-supplied fixture witness. Row identity nonzero private 16-byte identity separate from logical key. Expected complete row ID inventory separately supplied before family stage, exact comparison of independently supplied identities against complete observed records; reject duplicates/missing/additions after charged original enumeration, never infer empty from incomplete. Private IndexStage retains exact descriptor/generation and origin source borrow tied to lifetime; no new live lease. Current fixture policy/scope checked at admission and final candidate transfer; no live authority claim. Candidate result = complete private ordered list of row IDs, optionally positions/scores as named family plus exact origin/descriptor/cut witness. Candidate completeness only relative to declared fixture predicate; not public result, public row truth or actual database coverage. No fallback, automatic provider installation or cursor migration.

Use existing RequestGrant, immutable borrowed inputs and measured retained tickets/charged backing. Exact same-domain Types comparators when admitted; Rational math only through a selected permitted Numeric edge. Checked extent/work, fallible measured capacity, no unchecked code or infallible allocating Clone. Validate scope/selector/cut/generation/descriptor and current stop before payload. Invalid semantic evidence only after charged complete observation; unsupported operation distinct from incomplete/corrupt proof; uninspected data gives only actual scoped refusal. Stage all private row IDs/keys/scores/positions separately charged; final whole result after origin proof and current grant; no partial prefix. Dispose each backing before refund, retain unresolved custody on uncertain cleanup. Stable exact comparisons, no fixed logical limit or host float. No live provider/cutover qualification.

Graph: existing x86_64-unknown-linux-gnu edition2021 lib targets, default-off independent family selector ix-btree-f1/ix-hash-f1/ix-inverted-f1/ix-spatial-f1/ix-vector-f1 selects index-api local-fixture selector and existing g1-v default-off dependencies. Index API exact seven roles index,index_descriptor,index_error,index_key,index_provider,index_scan,lib; API→Types,Core,Resource,Error. Family one existing lib.rs; family→API,Types,Resource,Error; additional Encoding for B-tree/Hash and Numeric for Spatial/Vector only. Inherited closure Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. If Encoding selected Encoding→Types,Numeric,Resource,Platform,Error; Platform→Error,Resource. Existing G1-V roles Types9, Numeric13, Core11, Registry7, Resource8, Error7; B-tree/Hash add Encoding10,Platform6. API+family+55 dependencies=63, B-tree/Hash add16=79. No other role, source, dependency, proc-macro/dev/build/external edge or target. Private fixtures inside existing lib; no actual manifest or source, no build or runtime evidence.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md) · [type_descriptor.contract.md](../../samueldb-types/src/type_descriptor.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md).

**REQ-8E8599949AE7A7D9E2F3-R196-01.** Dispatch MUST produce complete original-fixture result through exact selected operation only.

**TEST-8E8599949AE7A7D9E2F3-R196-01 (NotRun; verifies REQ-8E8599949AE7A7D9E2F3-R196-01).** IX01 Btree equality same Text keys returns both rows key/ID order; final-generation mismatch returns no list, never dispatch Hash. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-index-api/src/index.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): IX-BTREE-F1; IX-HASH-F1; IX-INVERTED-F1; IX-SPATIAL-F1; IX-VECTOR-F1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [index-api.md](../../../docs/implementation/crates/index-api.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-8E8599949AE7A7D9E2F3-R197-01.** Preserve exact approved role crates/samueldb-index-api/src/index.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-8E8599949AE7A7D9E2F3-R197-01 (NotRun; verifies REQ-8E8599949AE7A7D9E2F3-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-index-api/src/index.contract.md membership and scope IX-BTREE-F1; IX-HASH-F1; IX-INVERTED-F1; IX-SPATIAL-F1; IX-VECTOR-F1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 selected immutable fixture source candidate

REQ-8E8599949AE7A7D9E2F3-R234-01: Borrow original complete fixture records and charged independently verified order; no active index or public receipt.

TEST-8E8599949AE7A7D9E2F3-R234-01: Independent expected row inventory, wrong scope/duplicate/missing and settled holds. Local independently selected build evidence is separate. No live provider, public query result, new external dependency, workspace activation, persistence or cutover claim.
