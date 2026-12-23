---
document_id: "SDB-DOC-C91067412FBA15D6C70D"
title: "Rust contract: examples/relational/src/main.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "examples/relational/src/main.rs"
contract_level: 4
design_path: "examples/relational/src/main.contract.md"
implementation_path: "examples/relational/src/main.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C91067412FBA15D6C70D-813FFB0E44","REQ-C91067412FBA15D6C70D-6D2BA34116","REQ-C91067412FBA15D6C70D-R154-01","REQ-C91067412FBA15D6C70D-R154-02","REQ-C91067412FBA15D6C70D-R193-01","REQ-C91067412FBA15D6C70D-R195-01","REQ-C91067412FBA15D6C70D-R196-01","REQ-C91067412FBA15D6C70D-R237-01"]
test_ids: ["TEST-C91067412FBA15D6C70D-A2E94225D0","TEST-C91067412FBA15D6C70D-FEAEA5B23F","TEST-C91067412FBA15D6C70D-3C46EDE415","TEST-C91067412FBA15D6C70D-R154-01","TEST-C91067412FBA15D6C70D-R154-02","TEST-C91067412FBA15D6C70D-R193-01","TEST-C91067412FBA15D6C70D-R195-01","TEST-C91067412FBA15D6C70D-R196-01","TEST-C91067412FBA15D6C70D-R237-01"]
referenced_requirement_ids: ["F14","F15","F17"]
prior_document_sha256: "84b11d1de0de792598876d243d79945b54f20cf7502cf76e31ab7e73f93e18d9"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "32854b2cd49f60232a87b0367d26c3e43c7d7f6632b65ea180b200ccb2bd71c0"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C91067412FBA15D6C70D-813FFB0E44","REQ-C91067412FBA15D6C70D-6D2BA34116"],"dependency":["TEST-C91067412FBA15D6C70D-3C46EDE415"],"verification":["TEST-C91067412FBA15D6C70D-3C46EDE415"]}}
paired_requirement_tests: [{"requirement":"REQ-C91067412FBA15D6C70D-R154-01","test":"TEST-C91067412FBA15D6C70D-R154-01","status":"NotRun"},{"requirement":"REQ-C91067412FBA15D6C70D-R154-02","test":"TEST-C91067412FBA15D6C70D-R154-02","status":"NotRun"},{"requirement":"REQ-C91067412FBA15D6C70D-R193-01","test":"TEST-C91067412FBA15D6C70D-R193-01","status":"NotRun"},{"requirement":"REQ-C91067412FBA15D6C70D-R195-01","test":"TEST-C91067412FBA15D6C70D-R195-01","status":"NotRun"},{"requirement":"REQ-C91067412FBA15D6C70D-R196-01","test":"TEST-C91067412FBA15D6C70D-R196-01","status":"NotRun"},{"requirement":"REQ-C91067412FBA15D6C70D-R237-01","test":"TEST-C91067412FBA15D6C70D-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified exact mutation and uniqueness enforcement; ordered example composition and any foreign-key scope separately qualified."}
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"Insert-only duplicate-PK, foreign-key and multi-model mutation capabilities remain unapproved"}
approved_design_scopes: ["EXAMPLE-RELATIONAL-G1V: D4 scoped; runtime NotRun"]
---

# Rust contract: examples/relational/src/main.rs

**Status:** proposed design; source not included. **Target type:** Synthetic example.  
**Source:** `examples/relational/src/main.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F15](../../../docs/implementation/features/F15.md), [F17](../../../docs/implementation/features/F17.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Small typed row and exact constraint/query scenario: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reject conflicting primary/foreign key under atomic mutation and reproduce typed ordered result.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Executable examples and independent proof boundaries (R081)

Demonstrate qualified FK lineage on parent keys 1 and 2 and child (10,1). If a later atomic operation stages a valid child and gets an FK refusal on a second, neither becomes visible. An unavailable FK profile cannot be emulated by a client-side preflight.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Under qualified relationship enforcement, create parent keys [2,4] and children 10→4,11→2. An explicit ORDER BY child key produces [10,11] despite inverse parent sort. A staged attempt referencing nonexistent key 3 under separately authorized FK check produces no affected children; compare data and outcome envelopes.

## Paired interface R093 · V01

[Integration rule V01](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#v01) · [Counterpart](../../../tests/integration/isolation.contract.md).

V01 typed façade half paired with integration/isolation: in admitted G1-V create items with Integer primary key id and nullable Decimal price, then write (9007199254740993,12.30). Label create frontier/epoch (1,1) and put (2,1). Old reader from after create sees no row; new reader sees unchanged wide key and normalized price 12.3. Typed Text key of equivalent spelling refuses at bind; lexical equality is not typed equality. No SQL, FK, network or WAL is needed for this first-build demo.

## Implementation acceptance R096-TESTS-26

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C26 fixture: approved G1-V create items, insert Integer keys −1,2,256, then same typed snapshot enumerates positive order over exact key comparator expected [−1,2,256]. Interrupt after first page and try old cursor in another transaction: explicit scope refusal, positive original authorized current reader may continue within same snapshot. No SQL or foreign-key support implied. Emit typed order and no durable receipt.

## End-to-end schedule R102-N02-3

[Implementation schedule N02](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#n02) · [Step 1](../../../crates/samueldb-schema/src/schema_version.contract.md#end-to-end-schedule-r102-n02-1) · [Step 2](../../../crates/samueldb-schema/src/constraint.contract.md#end-to-end-schedule-r102-n02-2). Documentary acceptance only; not executed.

N02 role 3/3 · Use only the admitted public relationship profile in synthetic fixture; after rejected two-child batch from N02, same authorized new cut has neither child ID. Independent success control later inserts 20→8 with no concurrent deletion and observes exactly child 20. If FK profile is unavailable, report unsupported rather than replacing it with G1-V client preflight. Check no foreign stage is exposed, buffers/handles close, and controls record observed errors rather than fabricating durable evidence.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

For R102-N02-3 attach example target and explicit optional relationship capability tuple; initial rejected two-child batch must expose neither child under a fresh admitted reader, while independently valid 20→8 inserts child 20 only. Capture whole-transaction decision and reference/child observations; missing admission/visibility event marks Incomplete, and unsupported profile is not simulated via G1-V preflight.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Build base typed demo after samueldb-core/src/database.rs and samueldb-storage-memory/src/engine.rs admit exact local relation fixtures. Relationship enforcement example separately needs samueldb-schema/src/constraint.rs and transaction admission for named FK profile; stage parent before child with independent expected reference result. Onboarding consumes explicitly labelled controls; missing FK qualification must leave that lane unsupported, never a client-side check claimed as engine enforcement.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

R102-N02-3: independently qualified reference violation refuses both batch children; observing either child through that authorized fresh cut is Fail. Missing commit/visibility check is Incomplete; no FK capability remains Unsupported rather than client-enforced pass. Keep synthetic descriptor, before/after cut and scope, drain candidate stages, rerun clean parent fixture and separate authorized 20→8 positive control.

## Master clause reconciliation R120 M46-003

[Pinned master clause M46-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2905-L2905) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m46-003). Reviewed-partial; design only, runtime NotRun.

Provide only a potential PostgreSQL relational comparison input, not an engine ranking. Freeze typed parent/child select/join fixture and independent ordered multiset/count oracle before evaluating whether both engine versions and requested isolation/durability/constraint modes are genuinely comparable. Record dataset, plan/profile and qualified run scope. If SamuelDB instance is volatile and comparator run durably acknowledges, label separate series and refuse a raw throughput ratio.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

The typed relation example has a G1-V core lane for admitted schema and exact scalar rows, while relationship-enforcement sample needs its own qualified profile and owner. Missing independent FK/commit refusal trace blocks that example mode, never allows client preflight as engine constraint. Requalify target after schema/key comparator or driver changes; no SQL adapter qualification flows from the typed example.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Public example uses samueldb-core/src/database.rs and only admitted constraints from samueldb-schema/src/constraint.rs via transaction authority; cannot privately inspect memory provider, simulate a failed FK using preflight reads or invent a receipt. Under unqualified relationship mode, show Unsupported. Under qualified negative observed refused batch, fresh public reader must see no child stage; proof comes from authorized outcome and independent read, not fixture mutation.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK16 public typed order packet: create qualified G1-V relation then insert exact Integer keys 256,−1,2; two-row half-open/unbounded typed scan yields −1,2 then 256 using same authorized handle and cut. Cursor in fresh transaction refuses. Keep input fixture, exact reference order, same-cut continuation and contextual refusal count separate; no SQL adapter or FK capability assumed. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-012

**Wide key order.**

- **Input and exact expected result:** G1-V typed relation uses exact Integer keys −2^64, 2^64−1, 2^64 and 2^64+1. In independent numeric order under explicit snapshot the half-open [2^64−1,2^64+1) yields exactly [2^64−1,2^64], pagination size one. Fresh unauthorized context cannot use original cursor.
- **Scope, failure and reviewer evidence:** No SQL coercion, float/lexical byte sorting or previous-cut substitution. Retain typed expected order, pinned cursor witness and memory/grant observations; missing comparator or pin prevents claimed ordered scan, not a benchmarked result. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C91067412FBA15D6C70D-813FFB0E44 | 12 | requirement_group |
| REQ-C91067412FBA15D6C70D-6D2BA34116 | 17 | requirement_group |
| TEST-C91067412FBA15D6C70D-A2E94225D0 | 22 | evidence_group |
| TEST-C91067412FBA15D6C70D-FEAEA5B23F | 55 | evidence_group |
| TEST-C91067412FBA15D6C70D-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/core.md](../../../docs/implementation/crates/core.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: Under qualified relationship enforcement, create parent keys [2,4] and children 10→4,11→2. An explicit ORDER BY child key produces [10,11] despite inverse parent sort. A staged attempt referencing nonexistent key 3 under separately authorized FK check produces no affected children; compare data and outcome envelopes. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-C91067412FBA15D6C70D-813FFB0E44, REQ-C91067412FBA15D6C70D-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R126; L90: Public example uses samueldb-core/src/database.rs and only admitted constraints from samueldb-schema/src/constraint.rs via transaction authority; cannot privately inspect memory provider, simulate a failed FK using preflight reads or invent a receipt. Under unqualified relationship mode, show Unsupported. Under qualified negative observed refused batch, fresh public reader must see no child stage; proof comes from authorized outcome and independent read, not fixture mutation.; existing IDs TEST-C91067412FBA15D6C70D-3C46EDE415 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R114; L72: R102-N02-3: independently qualified reference violation refuses both batch children; observing either child through that authorized fresh cut is Fail. Missing commit/visibility check is Incomplete; no FK capability remains Unsupported rather than client-enforced pass. Keep synthetic descriptor, before/after cut and scope, drain candidate stages, rerun clean parent fixture and separate authorized 20→8 positive control. | Review applicability and completeness |
| Acceptance evidence | L92–97, Implementation evidence packet R131; L96: VPK16 public typed order packet: create qualified G1-V relation then insert exact Integer keys 256,−1,2; two-row half-open/unbounded typed scan yields −1,2 then 256 using same authorized handle and cut. Cursor in fresh transaction refuses. Keep input fixture, exact reference order, same-cut continuation and contextual refusal count separate; no SQL adapter or FK capability assumed. NotRun.; existing IDs TEST-C91067412FBA15D6C70D-3C46EDE415 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C91067412FBA15D6C70D-813FFB0E44, REQ-C91067412FBA15D6C70D-6D2BA34116 and existing verification identifiers TEST-C91067412FBA15D6C70D-3C46EDE415 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic typed row fixture with explicit profile and pinned read → typed result plus visible outcomes.

Controlling and related design paths: [isolation.contract.md](../../../tests/integration/isolation.contract.md) · [lib.contract.md](../../../crates/samueldb-core/src/lib.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

### Normative behaviour and paired acceptance

**REQ-C91067412FBA15D6C70D-R154-01.** MUST preserve exact wide integer keys and snapshot isolation in admitted G1-V typed path

**TEST-C91067412FBA15D6C70D-R154-01 (NotRun; verifies REQ-C91067412FBA15D6C70D-R154-01).** NotRun: After schema create, old reader opens; insert key 9007199254740993 and price Decimal 12.30; old reader empty, new exact key and normalized 12.3.

**REQ-C91067412FBA15D6C70D-R154-02.** MUST distinguish typed key identity and independently qualified constraints from lexical similarity

**TEST-C91067412FBA15D6C70D-R154-02 (NotRun; verifies REQ-C91067412FBA15D6C70D-R154-02).** NotRun: Look up wide integer key using Text of same spelling; refuse typed mismatch; do not turn on SQL/FK to make example work.

### Applicability and remaining decisions

Small typed synthetic demonstration; optional constraints require separate profile, no network or durability inferred.

**Open before D4:** Actual exact value/snapshot observer and control remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Separate admitted typed relation fixtures from constraints and ordered-query scope; do not imply generic SQL support. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. The synthetic example is not evidence of a production guarantee.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [F14.md](../../../docs/implementation/features/F14.md) · [F15.md](../../../docs/implementation/features/F15.md) · [F17.md](../../../docs/implementation/features/F17.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [424-r093-complete-cross-module-handoff.md](../../../docs/implementation/424-r093-complete-cross-module-handoff.md) · [isolation.contract.md](../../../tests/integration/isolation.contract.md).

**REQ-C91067412FBA15D6C70D-R193-01.** A duplicate primary-key mutation MUST not produce a second row or silently replace existing values.

**TEST-C91067412FBA15D6C70D-R193-01 (NotRun; verifies REQ-C91067412FBA15D6C70D-R193-01).** Insert (key 7,value 12), then attempt duplicate key 7/value 99 under no-upsert operation. Independent ordered scan returns one (7,12); verify constraint disposition through owner receipt. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified exact mutation and uniqueness enforcement; ordered example composition and any foreign-key scope separately qualified..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Use public Core factory with selected reusable Transaction-owned EnginePort and storage-memory provider, just as approved embedded host. Open fresh volatile fixture, create one Relation items with exact Integer PK, nonnullable Integer value; perform explicit typed full-row Put and pinned read. This is a sample of first-profile single relation and PK, not insert-only duplicate-key semantics, foreign-key, join, arbitrary SQL or generic update semantics. Proposed exact package samueldb-example-relational, existing binary name relational, path src/main.rs in examples/relational/Cargo.toml, native x86_64-unknown-linux-gnu, edition2021, workspace resolver2, feature g1-v defaults off forwarded precisely to each selected owner. Normal direct edges core, registry, resource, error, transaction, storage-memory, types, numeric, model, schema, security; no dev, build, external or macro edges, no auto-discovery or new source path. All transitive roles inherit the already approved G1-V owner graph, no workspace feature union or testkit runtime reachability. A new example package is a distinct selected build cell, not a dependency of the existing embedded runtime.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [database.contract.md](../../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-C91067412FBA15D6C70D-R195-01.** Example MUST distinguish malformed row failure from owner commit and preserve original immutable reader cut.

**TEST-C91067412FBA15D6C70D-R195-01 (NotRun; verifies REQ-C91067412FBA15D6C70D-R195-01).** NotRun: create relation at F1/E1; stage (7,12), commit F2/E1. On fresh writer issue full-row Put requesting key7 but row PK8/value99; reject key-cell mismatch and abort unchanged F2/E1. Old genesis read cannot bind relation, fresh admitted reader returns exactly [(7,12)]. Compare independent map and frontier; no SQL parser, provider or implicit upsert called.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** Insert-only duplicate-PK, foreign-key and multi-model mutation capabilities remain unapproved.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion examples/relational/src/main.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): EXAMPLE-RELATIONAL-G1V. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C91067412FBA15D6C70D-R196-01.** Preserve exact approved role examples/relational/src/main.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C91067412FBA15D6C70D-R196-01 (NotRun; verifies REQ-C91067412FBA15D6C70D-R196-01).** RV196-APPROVAL: compare exact examples/relational/src/main.contract.md membership and scope EXAMPLE-RELATIONAL-G1V with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Approved minimal local fixture host graph and selected implementation

Actual synthetic local relation id/amount exact integer nonnullable, genesis read empty, F1/E1 create, (7,12) committed F2/E1, private mismatch row PK8 for requested key7 refused and writer abort; prior pinned cut absent, final exact one complete row and current owner close. Default-off local fixture only; no SQL, nullable fallback, foreign keys, durable outcome.

**REQ-C91067412FBA15D6C70D-R237-01.** Preserve exact owner-approved local fixture scope, first-party host-only dependency correction, and fail-closed runtime boundary.

**TEST-C91067412FBA15D6C70D-R237-01 (NotRun contract register; verifies REQ-C91067412FBA15D6C70D-R237-01).** Independently reproduce the exact native selected fixture and graph checks; local evidence is recorded separately. No production or hosted activation follows.
