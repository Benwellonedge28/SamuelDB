---
document_id: "SDB-DOC-4637CEE3A80C27DF43D3"
title: "Rust contract: tests/integration/model_interoperability.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 195
status: "draft"
implementation_status: "not-started"
component: "tests/integration/model_interoperability.rs"
contract_level: 5
design_path: "tests/integration/model_interoperability.contract.md"
implementation_path: "tests/integration/model_interoperability.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4637CEE3A80C27DF43D3-C6867AC191","REQ-4637CEE3A80C27DF43D3-7DB322AFFE","REQ-4637CEE3A80C27DF43D3-R153-01","REQ-4637CEE3A80C27DF43D3-R153-02","REQ-4637CEE3A80C27DF43D3-R170-01","REQ-4637CEE3A80C27DF43D3-R193-01","REQ-4637CEE3A80C27DF43D3-R194-01","REQ-4637CEE3A80C27DF43D3-R195-01"]
test_ids: ["TEST-4637CEE3A80C27DF43D3-1190F25CA0","TEST-4637CEE3A80C27DF43D3-7014960348","TEST-4637CEE3A80C27DF43D3-CA1DDABD64","TEST-4637CEE3A80C27DF43D3-R153-01","TEST-4637CEE3A80C27DF43D3-R153-02","TEST-4637CEE3A80C27DF43D3-R170-01","TEST-4637CEE3A80C27DF43D3-R193-01","TEST-4637CEE3A80C27DF43D3-R194-01","TEST-4637CEE3A80C27DF43D3-R195-01"]
referenced_requirement_ids: ["F15","F38","F39","F59","P099"]
prior_document_sha256: "bf6a6e9da4366f7ab071b7682726378aea00a46a6c3abe2a5c08a8225aefadb3"
source_revision: "Rev145"
coverage_status: "R195 approved prior scope and/or candidate design closure; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "77c892c8391c1d17b161a50846006a34536e87cdf119d2a6414dd17fecc429b7"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-4637CEE3A80C27DF43D3-C6867AC191","REQ-4637CEE3A80C27DF43D3-7DB322AFFE"],"dependency":["TEST-4637CEE3A80C27DF43D3-CA1DDABD64"],"verification":["TEST-4637CEE3A80C27DF43D3-CA1DDABD64"]}}
paired_requirement_tests: [{"requirement":"REQ-4637CEE3A80C27DF43D3-R153-01","test":"TEST-4637CEE3A80C27DF43D3-R153-01","status":"NotRun"},{"requirement":"REQ-4637CEE3A80C27DF43D3-R153-02","test":"TEST-4637CEE3A80C27DF43D3-R153-02","status":"NotRun"},{"requirement":"REQ-4637CEE3A80C27DF43D3-R170-01","test":"TEST-4637CEE3A80C27DF43D3-R170-01","status":"NotRun"},{"requirement":"REQ-4637CEE3A80C27DF43D3-R193-01","test":"TEST-4637CEE3A80C27DF43D3-R193-01","status":"NotRun"},{"requirement":"REQ-4637CEE3A80C27DF43D3-R194-01","test":"TEST-4637CEE3A80C27DF43D3-R194-01","status":"NotRun"},{"requirement":"REQ-4637CEE3A80C27DF43D3-R195-01","test":"TEST-4637CEE3A80C27DF43D3-R195-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified cross-model write/authority coordination; narrow SQL-J1 read does not qualify multi-model mutation."}
r194_review: {"disposition":"D4 scoped documentary handoff for inherited SQL-J1-local exact relational join verification only; runtime NotRun","remaining_gate":"Broader roles remain outside this scoped D4: Document/graph atomic mutation and all broader SQL syntax, distributed join and heterogeneous semantics. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute."}
approved_design_scopes: ["SQL-J1-local exact relational join verification: D4 scoped; runtime NotRun"]
---

# Rust contract: tests/integration/model_interoperability.rs

**SQL-J1 seam:** Run SQL-J1’s exact duplicate, NULL extension, ON vs WHERE and LIMIT fixtures with the two roles sharing a pinned snapshot. Do not treat local relational joins as cross-model qualification. [Join design](../../docs/implementation/104-sqlj1-goldens-and-qualification.md).

**SQL0 seam:** Run the SQL0 typed oracle cases against an independently seeded relation and separately qualify each underlying profile. No reference result is an engine result. [SQL0 design](../../docs/implementation/100-sql0-goldens-and-conformance.md).

**Status:** proposed design; source not included. **Target type:** Integration/test fixture.  
**Source:** `tests/integration/model_interoperability.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../docs/implementation/features/F15.md), [F38](../../docs/implementation/features/F38.md), [F39](../../docs/implementation/features/F39.md), [F59](../../docs/implementation/features/F59.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Cross-model qualified transaction and query fixture: consume declared scoped synthetic inputs and return a typed "test harness" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Atomic scoped row+document/edge mutation, alias version and strict exact-typed join results.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## JPAR1 exact parallel equijoin (R065)

Test two left and three right distinct occurrences on equivalent decimals: six pairs in canonical order despite reversed completion, retained under duplicate projection. With forced hash collision unequal decimals never qualify. ON true + WHERE false suppresses both the real row and synthesis; ON UNKNOWN only yields one LEFT extension if WHERE accepts it. Delete an expected last or empty right page after staging; exact LIMIT must fail on JPAR1 envelope. At six required output rows and a five-row staging grant, no success. Unchanged reference LIMIT may stop before a damaged tail; LIMIT 0 and empty-left result do not open right data.

## Endpoint-version temporal range joins (R073)

At C, query [2,9), edge [0,10), left L1[0,4) L2[4,10), right R1[3,7) R2[7,10) must yield [3,4),[4,7),[7,9) with the corresponding endpoint-version IDs. Suppressing R1 yields only [7,9); moving R1 start to 5 at a later recorded cut yields [5,7),[7,9) only at that later cut. Unknown authorized retained coverage refuses; adjacency alone does not overlap.

## Atomic time-series correction across buckets (R075)

Width 5, A tick 4 value 3 and B tick 5 value 7: initial count/sum (1,3),(1,7). Move A to tick 5 value 4: (0,Null),(2,11), old cut unchanged. Retry original receipt unchanged. Then correct same tick to 6: only one bucket becomes (2,13). Expired old bucket coverage or failed seal cannot publish one side.

## Exact cosine ranking without numeric scores (R076)

Fixed q=(1,0): A=(1,1),B=(2,2) tie and typed A precedes B; C=(0,1) next; D=(−1,2) before E=(−1,1) because absolute ratio squared is smaller. Supply eligible zero norm and exhaust comparison budget separately: no ordinary complete result. A denied zero row must not change the result.

## Independent integration oracles (R082)

Stage a relation row and an authorized document link plus a graph edge in one admitted multi-model commit. Use a denied graph endpoint fixture and require no row/document publication; then permit all and check each view at the same authoritative cut. Compare exact typed join keys, not rendered values.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M36-007](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m36-007), [M36-012](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m36-012).

Construct typed document/graph projection against one authorized source cut. A type or model constructor may validate identity or shape, but independent side-effect spy must see no persistent storage selection or write during pure validation. Multi-model facade can only request writes through the single admitted transaction authority.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Using exact SDL-V1 squared L2 and query (0,0), stream candidate order C=(2,0), B=(0,1), A=(1,0), k=2. Oracle is exact scores 4,1,1 sorted by typed primary identity A before B, regardless of completion order. Remove authorized terminal evidence after staging both winners; exact profile returns no successful prefix. Emit distance domain, tie keys and authenticated completeness separately.

## Paired interface R092 · V10

[Integration rule V10](../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v10) · [Counterpart](../../examples/vector/src/main.contract.md).

V10 ordering half paired with vector example: admit SDL-V1 squared L2 query (1,0), candidates A=(2,0), B=(1,1), C=(0,2); exact scores 1,1,5. K2 must choose A then B by authorized stable typed keys independently of completion order. Bad comparison-space identity refuses qualified bind or completion as appropriate. Emit score context, tie evidence and authorized final candidates independently.

## Implementation acceptance R097-TESTS-09

[Evidence protocol and card register](../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D09 positive: use shared authorized cut with row key Integer 7 and document member carrying typed Integer 7, exact explicit interop relation matches. Negative comparable display Text 7 supplied under unqualified coercion must not be treated as same typed key. Refuse invalid binding or distinct-domain match per exact specification; no model-specific reinterpretation. Emit bound type identities, shared cut and zero staged mutation.

## End-to-end schedule R099-V04-3

[Implementation schedule V04](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v04) · [Step 1](../../examples/graph/src/main.contract.md#end-to-end-schedule-r099-v04-1) · [Step 2](../../tests/integration/document_graph_authority.contract.md#end-to-end-schedule-r099-v04-2). Documentary acceptance only; not executed.

V04 independent observable: disclosed pair set for explicit depth-1 result is exactly A0,B1, complete full bound positive A0,B1,C2, while unknown coverage full emits no ordinary complete result. Compare typed node IDs and qualified completeness flag; correct set under narrow scope is not proof of full path coverage.

## Implementation sign-off evidence R106

[Evidence collection and review](../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R099-V04-3 use same exact graph/model target and independent fixed adjacency enumerator for A0,B1,C2. Qualified depth-one and complete full result have different semantics; missing B adjacency cannot turn staged A0/B1 into successful full closure. Missing output completeness flag or actual scan termination event is Incomplete, not a validated fallback from similar visible results.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Use registered stable type bindings and shared effects through samueldb-transaction/src/transaction.rs, then admitted planner/execution via samueldb-query/src/execution/executor.rs before running cross-model fixtures. Freeze independent same-cut authoritative tuples and conversion descriptors rather than trusting one model's projection as oracle. Query/release review reads bound identities and explicit comparator; missing shared scope, provider or coherent cut blocks interop proof.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R099-V04-3: depth-one A0/B1 is legitimate under declared cutoff, but identical prefix as complete full closure under missing required proof is Fail. Unrecorded query bound, authorized adjacency or final completeness flag leaves Incomplete, and unavailable exact graph profile is Unsupported. Preserve finite reference graph/cut and typing evidence, drain visited state before pin release, rerun only with matched scope and cutoff.

## Local profile reconciliation R121

[Controlling local design](../../docs/implementation/406-r065-native-parallel-equijoin.md) · [Per-file source and profile register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Interop runner for admitted JPAR1 preserves occurrence identity across different typed model projections into the same qualified key domain. With left occurrences two and right three, expected complete join has six distinct pairs even if projected labels coincide; reversed completion cannot alter canonical ordering. Constrain fallback to separately validated exact plan/cut, and refuse unknown terminal coverage even if observed value set appears complete.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later exact interoperability claims beyond admitted local typed scalar/relation primitives. Model, UIR and transaction owners must demonstrate same qualified cut/type/authority rather than equality of rendered results. If qualified common projection or exact comparator absent, refuse that combination and don't approximate or fan out writes independently. Requalify changed descriptor/audience/qualifying cross-model plan before asserting composed semantics.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Expected join or multi-model oracle may compute independent typed relations but only samueldb-query/src/execution/executor.rs and samueldb-transaction/src/transaction.rs can supply shared execution/effect authority. Do not join underlying model stores directly to simulate atomic cross-model result. Missing exact same-cut/typed comparator or common policy observation blocks qualified output rather than coercing superficially equal names/rows.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR09 fixture: qualified shared typed key Integer 7 from relational field and document member matches under exact admitted join; same-rendered Text 7 must refuse required cross-domain binding or not match according to qualified semantics. Independently freeze expected same-cut pair identity and zero mutation. Keep model/profile, source-cut, key type and exact result multiplicity separate from rendering. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-019

**Same typed wide join.**

- **Input and exact expected result:** Later qualified exact join uses relational Integer 2^128+1 and document typed Integer same key. Independent expected match exactly one occurrence; adjacent key 2^128 and same display Text are not sufficient comparator equivalence under declared linked type/role. Required semantic coverage independently proved at same admitted cut.
- **Scope, failure and reviewer evidence:** If target adapter cannot carry wide typed key or exhaustion prevents comparison refuse/null eligibility only as specified, never normalize through host double. Retain typed domains, explicit binding and exact occurrence oracle with scope and work attribution, no measured execution claim. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L111: Dependency and authority boundary R129 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L87: Build prerequisites and handoff R111 | Review section |
| Data model | L5: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L1: Rust contract: tests/integration/model_interoperability.rs | Review section |
| Concurrency | L31: JPAR1 exact parallel equijoin (R065) | Review section |
| Scalability | L17: literal candidate | Review context |
| Determinism | L33: literal candidate | Review context |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L93: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L35: Endpoint-version temporal range joins (R073) | Review section |
| Observability | L81: Implementation sign-off evidence R106 | Review section |
| Testing | L1: Rust contract: tests/integration/model_interoperability.rs | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L51: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-4637CEE3A80C27DF43D3-C6867AC191 | 16 | requirement_group |
| REQ-4637CEE3A80C27DF43D3-7DB322AFFE | 21 | requirement_group |
| TEST-4637CEE3A80C27DF43D3-1190F25CA0 | 26 | evidence_group |
| TEST-4637CEE3A80C27DF43D3-7014960348 | 81 | evidence_group |
| TEST-4637CEE3A80C27DF43D3-CA1DDABD64 | 117 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L58–63, Implementation handoff R086; L62: Using exact SDL-V1 squared L2 and query (0,0), stream candidate order C=(2,0), B=(0,1), A=(1,0), k=2. Oracle is exact scores 4,1,1 sorted by typed primary identity A before B, regardless of completion order. Remove authorized terminal evidence after staging both winners; exact profile returns no successful prefix. Emit distance domain, tie keys and authenticated completeness separately. | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-4637CEE3A80C27DF43D3-C6867AC191, REQ-4637CEE3A80C27DF43D3-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L112–117, Dependency and authority boundary R129; L116: Expected join or multi-model oracle may compute independent typed relations but only samueldb-query/src/execution/executor.rs and samueldb-transaction/src/transaction.rs can supply shared execution/effect authority. Do not join underlying model stores directly to simulate atomic cross-model result. Missing exact same-cut/typed comparator or common policy observation blocks qualified output rather than coercing superficially equal names/rows.; existing IDs TEST-4637CEE3A80C27DF43D3-CA1DDABD64 | Review applicability and completeness |
| Failure/recovery | L94–99, Failure decisions R115; L98: R099-V04-3: depth-one A0/B1 is legitimate under declared cutoff, but identical prefix as complete full closure under missing required proof is Fail. Unrecorded query bound, authorized adjacency or final completeness flag leaves Incomplete, and unavailable exact graph profile is Unsupported. Preserve finite reference graph/cut and typing evidence, drain visited state before pin release, rerun only with matched scope and cutoff. | Review applicability and completeness |
| Acceptance evidence | L118–123, Implementation evidence packet R134; L122: WR09 fixture: qualified shared typed key Integer 7 from relational field and document member matches under exact admitted join; same-rendered Text 7 must refuse required cross-domain binding or not match according to qualified semantics. Independently freeze expected same-cut pair identity and zero mutation. Keep model/profile, source-cut, key type and exact result multiplicity separate from rendering. NotRun.; existing IDs TEST-4637CEE3A80C27DF43D3-CA1DDABD64 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-4637CEE3A80C27DF43D3-C6867AC191, REQ-4637CEE3A80C27DF43D3-7DB322AFFE and existing verification identifiers TEST-4637CEE3A80C27DF43D3-CA1DDABD64 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Independent cross-model fixture captures exact typed key domains, pinned source cut and operation profile for prepared logical relation/document/edge effects, verifies multiplicity, typed result and shared coordinator publication separately.

Controlling and related design paths: [model.md](../../docs/implementation/crates/model.md) · [transaction.md](../../docs/implementation/crates/transaction.md) · [85-g1v-embedded-api-and-snapshots.md](../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

### Normative behaviour and paired acceptance

**REQ-4637CEE3A80C27DF43D3-R153-01.** MUST compare shared admitted typed identities under the declared join/comparator; same display string in another domain cannot match by implicit coercion. Preserve multiplicity and pinned row/document version basis.

**TEST-4637CEE3A80C27DF43D3-R153-01 (NotRun; verifies REQ-4637CEE3A80C27DF43D3-R153-01).** Relational Integer key 7 and document member Integer 7 match exactly under qualified cross-model typed join. Same-rendered Text “7” must refuse required incompatible binding or not match under declared operator semantics; assert exact result pair IDs and multiplicity, zero writes.

**REQ-4637CEE3A80C27DF43D3-R153-02.** MUST exercise mixed-model effects only in the qualified shared transaction profile, including invalid second effect and owner-authorized publication. Model representations may not create independent commits or repair an incomplete batch.

**TEST-4637CEE3A80C27DF43D3-R153-02 (NotRun; verifies REQ-4637CEE3A80C27DF43D3-R153-02).** Stage qualified row update plus document/edge intent in same admitted profile; invalidate second required field/domain at final validation. Both original authoritative views unchanged. Positive same cut/valid batch publishes all complete effects under one decision. G1-V unsupported mix refuses before staging.

### Applicability and remaining decisions

No separate model engine, provider or commit authority; synthetic profile evidence only.

**Open before D4:** Actual qualified model/transaction interfaces, exact type adapters and cross-model atomicity tests NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 170 — SQL-J1 local exact reference join handoff

Separate proposed SQL-J1-local / sqlj1-local reference candidate only. Preserve legacy SQL-J1 and original J/JN case IDs, SQL0-Q0, SDL-Q0 and one-relation Q0 graph and semantics. No runtime/source or fixture execution evidence; no new target or dependency. The older SQL-J1 LIMIT cases remain historical. If this testing contract is later independently selected for this local subset, compare exact LJ vectors including duplicate occurrences, real versus null-extended right evidence, and ON-before-WHERE with both sources from one borrowed cut. Do not count this as model-interoperability, legacy LIMIT, index or optional JPAR qualification. Presence of this companion does not add an integration target to existing selected graph.

Controlling design references: [104-sqlj1-goldens-and-qualification.md](../../docs/implementation/104-sqlj1-goldens-and-qualification.md) · [101-sqlj1-dialect-and-binding.md](../../docs/implementation/101-sqlj1-dialect-and-binding.md) · [103-sqlj1-plan-parity-and-failures.md](../../docs/implementation/103-sqlj1-plan-parity-and-failures.md).

**REQ-4637CEE3A80C27DF43D3-R170-01.** MUST preserve local reference join scope and compare typed multiplicity/NULL provenance independently of broader model-interoperability or plan claims.

**TEST-4637CEE3A80C27DF43D3-R170-01 (NotRun; verifies REQ-4637CEE3A80C27DF43D3-R170-01).** Proposed NotRun: LJ10 equal projected tuples from distinct qualifying pairs must retain both instances; moving ON into WHERE changes LJ03/LJ04 and is rejected. No separate graph result is inferred.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Compare common identity/cut across row, document and graph participants rather than joining display aliases. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [104-sqlj1-goldens-and-qualification.md](../../docs/implementation/104-sqlj1-goldens-and-qualification.md) · [100-sql0-goldens-and-conformance.md](../../docs/implementation/100-sql0-goldens-and-conformance.md) · [F15.md](../../docs/implementation/features/F15.md) · [F38.md](../../docs/implementation/features/F38.md) · [F39.md](../../docs/implementation/features/F39.md) · [F59.md](../../docs/implementation/features/F59.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md).

**REQ-4637CEE3A80C27DF43D3-R193-01.** A failed participant mutation MUST not leave published row-only effects as cross-model success.

**TEST-4637CEE3A80C27DF43D3-R193-01 (NotRun; verifies REQ-4637CEE3A80C27DF43D3-R193-01).** Stage row r7, document d8 and edge r7→d8; make d8 fail required descriptor validation. Compare original three participant states unchanged and zero commit receipt; independently check exact joined IDs/values in admitted positive case. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified cross-model write/authority coordination; narrow SQL-J1 read does not qualify multi-model mutation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 194 — Scoped design closure

Only the independently admitted sqlj1-local selector and existing model_interoperability target; no general cross-model mutation, document/graph or foreign provider. One original parent Read cut and explicit two separately bound AS roles of the permitted local Relation, qualified equality/residual and one complete nested-loop attempt. Preserve owner fixed fixture suite LJ01–LJ10. Existing package target is samueldb-example-embedded, explicit integration name model_interoperability, manifest-relative ../../tests/integration/model_interoperability.rs. No new member, target or direct edge is introduced: reuse the exact per-feature graph in the root and host manifest, the existing verification-only dev dependencies testkit and encoding, zero build edges, no default/all-features. In this target only the named case branch is selected under its corresponding already approved profile; unrelated optional cases remain excluded or explicitly Unsupported as their controlling contracts require. Public owner API is the exercised entry; never private owner state mutation. Capture expected and observed evidence separately, record actual source/lock/target/config/feature hashes and exact graph before any future run. Missing observation is incomplete, not pass.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../examples/embedded/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../crates/samueldb-testkit/Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [104-sqlj1-goldens-and-qualification.md](../../docs/implementation/104-sqlj1-goldens-and-qualification.md) · [361-r053-query-implementation-handoff.md](../../docs/implementation/361-r053-query-implementation-handoff.md) · [join.contract.md](../../crates/samueldb-query/src/execution/join.contract.md).

**REQ-4637CEE3A80C27DF43D3-R194-01.** The scoped SQL-J1 join test MUST demonstrate matching pair multiplicity and LEFT ON semantics without reusing a production join operator as its expected pair oracle.

**TEST-4637CEE3A80C27DF43D3-R194-01 (NotRun; verifies REQ-4637CEE3A80C27DF43D3-R194-01).** NotRun: under the qualified owner LJ10 fixture compare each expected pair by independently enumerating both frozen input rows, preserve equal projected tuples from distinct qualifying pairs as two occurrences. Run LJ03/LJ04 ON-versus-WHERE distinction with independent outer NULL-extension oracle; a filtered-out result cannot manufacture an unmatched left row. Wrong cut/cancel before transfer yields no final output. Distinguish complete pair collection/EOF/drain from a prefix and compare original Read identity.

**Design handoff disposition:** D4 scoped documentary handoff for inherited SQL-J1-local exact relational join verification only; runtime NotRun.

**Remaining gate:** Broader roles remain outside this scoped D4: Document/graph atomic mutation and all broader SQL syntax, distributed join and heterogeneous semantics. Actual source, selected Cargo unit and runtime/provider evidence NotRun, not an approval to build or execute..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 195 — Approved Rev194 design scope

Source companion tests/integration/model_interoperability.contract.md is now approved as an implementation-ready design role (D4 scoped) only in the following Rev194 cell(s): SQL-J1-local exact relational join verification. The role-specific Rev194 interface, algorithms, authority, resource and acceptance clauses continue to govern. No broad maturity change, new manifestation of a type, enabling any feature, actual source or build/test permission follows. Earlier independent profile contracts and excluded behavior remain unchanged. A future verification result must identify exact selected scope and actual target/units; all runtime and acceptance observations NotRun.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-4637CEE3A80C27DF43D3-R195-01.** Preserve the approved role boundary for SQL-J1-local exact relational join verification; do not use its documented handoff to widen the component or assert execution.

**TEST-4637CEE3A80C27DF43D3-R195-01 (NotRun; verifies REQ-4637CEE3A80C27DF43D3-R195-01).** RV195-APPROVAL-model_interoperability.contract.md: verify this exact role against Rev194 scope membership SQL-J1-local exact relational join verification; candidate narrower approved design distinct from all other modes and actual runtime. No evidence claim from approval.

**Design handoff disposition:** Owner-approved Rev194 scoped design-only handoff; runtime NotRun.

**Remaining gate:** Actual source, selected unit graph, P-SAFE, qualification and runtime remain NotRun; independent broader design profiles remain held..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 237 — exact selected native implementation handoff

Exact named SQL-J1-local verification target receives original six real native host cases formerly attached to isolation; local synthetic relational join, not cross-model production qualification. Preserve literal golden outputs, one pinned parent, typed slots, security nondisclosure, cancellation custody and actual owner transfer. Existing host fixture utility subset local; no new dependency.

**REQ-R237-TESTS-INTEGRATION-MODEL_INTEROPERABILITY-RS-01.** Preserve the scoped owner obligation above, fail closed on mismatched supplied identity or graph, and do not promote fixture evidence to live authority.

**TEST-R237-TESTS-INTEGRATION-MODEL_INTEROPERABILITY-RS-01 (NotRun pending independent release qualification).** Validate exact selected graph and real local scoped fixture output; verify incompatible selection or input refuses without authoritative result. Actual selected native execution evidence is tracked separately from design status.
