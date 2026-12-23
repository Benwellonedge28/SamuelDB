---
document_id: "SDB-DOC-1F11997DAB91E96C32A5"
title: "Rust contract: crates/samueldb-query/src/reproducibility.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/reproducibility.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/reproducibility.contract.md"
implementation_path: "crates/samueldb-query/src/reproducibility.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1F11997DAB91E96C32A5-813FFB0E44","REQ-1F11997DAB91E96C32A5-6D2BA34116","REQ-1F11997DAB91E96C32A5-R153-01","REQ-1F11997DAB91E96C32A5-R153-02","REQ-1F11997DAB91E96C32A5-R188-01","REQ-1F11997DAB91E96C32A5-R193-01","REQ-1F11997DAB91E96C32A5-R196-01","REQ-1F11997DAB91E96C32A5-R197-01"]
test_ids: ["TEST-1F11997DAB91E96C32A5-A2E94225D0","TEST-1F11997DAB91E96C32A5-1490C7B0CB","TEST-1F11997DAB91E96C32A5-96E7C47316","TEST-1F11997DAB91E96C32A5-R153-01","TEST-1F11997DAB91E96C32A5-R153-02","TEST-1F11997DAB91E96C32A5-R188-01","TEST-1F11997DAB91E96C32A5-R193-01","TEST-1F11997DAB91E96C32A5-R196-01","TEST-1F11997DAB91E96C32A5-R197-01"]
referenced_requirement_ids: ["F66"]
prior_document_sha256: "c15c1aa080f02e7225a0d0bbeeada1e3b5923fa450da4c40361d1e8da94345b0"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "39280ffbad4c4ab26b83c01d71c60d4bab6713ce47a370bd8d42c7e7b3eb351d"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1F11997DAB91E96C32A5-813FFB0E44","REQ-1F11997DAB91E96C32A5-6D2BA34116"],"dependency":["TEST-1F11997DAB91E96C32A5-96E7C47316"],"verification":["TEST-1F11997DAB91E96C32A5-96E7C47316"]}}
paired_requirement_tests: [{"requirement":"REQ-1F11997DAB91E96C32A5-R153-01","test":"TEST-1F11997DAB91E96C32A5-R153-01","status":"NotRun"},{"requirement":"REQ-1F11997DAB91E96C32A5-R153-02","test":"TEST-1F11997DAB91E96C32A5-R153-02","status":"NotRun"},{"requirement":"REQ-1F11997DAB91E96C32A5-R188-01","test":"TEST-1F11997DAB91E96C32A5-R188-01","status":"NotRun"},{"requirement":"REQ-1F11997DAB91E96C32A5-R193-01","test":"TEST-1F11997DAB91E96C32A5-R193-01","status":"NotRun"},{"requirement":"REQ-1F11997DAB91E96C32A5-R196-01","test":"TEST-1F11997DAB91E96C32A5-R196-01","status":"NotRun"},{"requirement":"REQ-1F11997DAB91E96C32A5-R197-01","test":"TEST-1F11997DAB91E96C32A5-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"Canonical comparison/preimage and scoped replay authority"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-REPRO1-semantic-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-REPRO1-semantic-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/reproducibility.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/reproducibility.rs` · **Owner:** [query authority](../../../docs/implementation/crates/query.md) · **Origin:** [35-advanced-features-work-packages](../../../docs/implementation/35-advanced-features-work-packages.md).  
**Feature obligations:** [F66](../../../docs/implementation/features/F66.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Versioned authorized input digests, profile and result snapshot → comparable reference/evidence

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Capture exactness/coverage, hash typed ordering/multiplicity and keep signer proof separate from semantic replay

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Incomparable or Incomplete when authorized inputs missing

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Different ordered outputs distinguished; duplicate-preserving permitted bag comparison
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact binary SQL set operations (R077)

Verify unordered canonical tuple multisets with checked exact occurrence counts, not row positions or pagination. L=[1.0,1.00,NULL,NULL,7], R=[1.000,NULL,9]: INTERSECT ALL yields one 1 and one NULL; EXCEPT ALL adds one 7; UNION ALL keeps all eight original typed inputs.

## Redacted signed evidence without private linkage (R077)

Typed proof declares whether it verifies a redacted projection or a private execution chain. A projection signature verifies approved fields only, not private completeness or reproducibility of hidden input. Keep private chain/digest and resolver mapping unavailable to normal query output.

## Query semantics and completion (R080)

Where order is unconstrained, compare typed bags without dropping duplicates and include completion status. [x,x] differs from [x], and zero delivered rows after error differs from verified empty result.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input TwoQualifiedResultObservations and public proof ProjectionGrant; output parity verdict only over admitted dimensions. Check identical scope/profile/cut and completion; compare exact typed sequences or occurrence bags per declaration, and redact unapproved evidence. Fixture: [x,x] differs from [x] even under unordered mode; verified successful empty differs from failed zero-row observation.

## Paired interface R093 · Q15

[Integration rule Q15](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q15) · [Counterpart](../../../crates/samueldb-query/src/execution/aggregation.contract.md).

Q15 consumer of exact aggregate evidence. Compare descriptors, complete coverage, values and result order or declared bags using exact typed identities, not display rows. Fixture: SUM zero from positive/negative inputs is not SUM Null; failure with zero delivered rows cannot equal completed ungrouped empty result.

## Implementation acceptance R097-QUERY-29

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-D29 complete bag vs complete set. Optional exact unordered result [x,x] equals its permutation by qualified occurrence comparison, but not [x] or failed zero-row result. Test same typed shape with hidden differing provenance only compares within permitted proof class. Record bag/completion verdict and redact unapproved input identities; no assertion of private reproducibility from a public projection.

## End-to-end schedule R100-Q05-3

[Implementation schedule Q05](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q05) · [Step 1](../../../crates/samueldb-query/src/execution/incremental_view.contract.md#end-to-end-schedule-r100-q05-1) · [Step 2](../../../crates/samueldb-query/src/optimizer/mod.contract.md#end-to-end-schedule-r100-q05-2). Documentary acceptance only; not executed.

Q05 role 3. Compare qualified materialized result with same-cut exact authoritative reference; preserve SUM zero versus Null and declared bag multiplicity/complete-result state. Control stale/incomplete candidate is not equivalent merely because visible values match; discard private differential sample, expose only approved proof class and leave view generation unchanged.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Capture exact typed ordered/bag result witness, completion class and scoped permitted proof projection independently. Recompute qualified exact view/reference fixture to distinguish SUM=0, SUM=NULL, missing-group and failed zero-row outcomes; reorder unordered rows but retain occurrence multiplicity. Accepting stale/incomplete parity from displayed equality or exposing hidden digests through public proof blocks signoff.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Use qualified result/report descriptors and approved typed value/ordering contract from query boundary; compare exact outcomes, authorized scope class and complete ordered or occurrence-bag evidence without acquiring execution provider. Return parity/diagnosis only under permitted projection, not runtime reproducibility claim from unsupported private evidence. Unknown completeness, mismatch cut or insufficient budget refuses verdict rather than comparing render strings or silently hiding duplicates.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Matching complete exact evidence under same semantic/cut class can yield parity verdict preserving bags/status. An incomplete/stale or differently scoped result with same displayed rows cannot certify parity; discard private comparisons and keep protected proof outside publication. Retry only with coherent currently authorized comparable evidence, never normalizing failure to empty or claiming private proof from public summary.

## Master clause reconciliation R117 M10-068

[Pinned master clause M10-068](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L564-L564) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m10-068). Reviewed-partial; design only, runtime NotRun.

An exact numerical parity check must compare typed exact meaning under the admitted context: a displayed zero cannot stand for a rounded status or a Null aggregate. Parity evidence must record whether outcomes compare by ordered sequence, declared bag, or scoped projection only, together with completeness and attempt semantics. Absence of order guarantee permits bag comparison, not reordering of a declared ordered paging stream. Keep independent error/release classes; successful empty and pre-release refusal may have identical projected payload but not equal execution outcomes.

## Release qualification relevance R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#release-qualification). Design only; runtime NotRun.

Shift from documentary reference toward runtime qualification only after independent coherent evidence of actual ordered result or typed occurrence bag, complete scope/cut, Null/zero and error outcomes. G1-V first-cut acceptance oracles remain required in their own harness; this general query-level comparator/federation evidence is later and individually scoped. No generic production-equivalence claim or public proof of hidden chain from projections; failed parity holds the corresponding optional gate closed.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Compare independently qualified result descriptors using admitted types/numeric and scoped query evidence, not direct backing store or unauthorized proof lookup. This comparator owns parity classification only; execution/publication remain with their existing owners. Unknown coverage, crossed cut or missing proof class means no verdict of equal outcomes, and public envelope comparison never asserts hidden chain completeness.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Recompute LV3/LV6 outputs through independent typed-state sequence over keys -1,2,256 and exact wide integer/Decimal, verifying ordered pages and exact value meaning without reusing candidate pipeline. Actual first-profile test reports visible order, full completion and volatile position, not generic engine parity. An early-failed zero-row result cannot equal an approved empty scan, and no optional query release follows from matching typed reference outcomes.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-018

**Bag reproducibility wide.**

- **Input and exact expected result:** Under declared optional unordered occurrence-bag comparison, [2^100,2^100,2^100+1] equals its typed permutation but not [2^100,2^100+1] or [2^100,2^100,2^100]. Independent exact deltas establish neighbors distinct by 1 and multiplicities differ despite plausible host-float output
- **Scope, failure and reviewer evidence:** Record typed IDs, exact occurrence counts, snapshot/status and qualified comparison class. Wrong comparator context or failed incomplete envelope cannot be called parity; budget refusal may not downgrade to set/string comparison.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R087 | Review section |
| Concurrency | L8: literal candidate | Review context |
| Scalability | L73: literal candidate | Review context |
| Determinism | L1: Rust contract: crates/samueldb-query/src/reproducibility.rs | Review section |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L75: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L87: Release qualification relevance R126 | Review section |
| Observability | L31: Redacted signed evidence without private linkage (R077) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1F11997DAB91E96C32A5-813FFB0E44 | 12 | requirement_group |
| REQ-1F11997DAB91E96C32A5-6D2BA34116 | 17 | requirement_group |
| TEST-1F11997DAB91E96C32A5-A2E94225D0 | 22 | evidence_group |
| TEST-1F11997DAB91E96C32A5-1490C7B0CB | 63 | evidence_group |
| TEST-1F11997DAB91E96C32A5-96E7C47316 | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R087; L44: Input TwoQualifiedResultObservations and public proof ProjectionGrant; output parity verdict only over admitted dimensions. Check identical scope/profile/cut and completion; compare exact typed sequences or occurrence bags per declaration, and redact unapproved evidence. Fixture: [x,x] differs from [x] even under unordered mode; verified successful empty differs from failed zero-row observation. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Capture exactness/coverage, hash typed ordering/multiplicity and keep signer proof separate from semantic replay; existing IDs REQ-1F11997DAB91E96C32A5-813FFB0E44, REQ-1F11997DAB91E96C32A5-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R130; L98: Compare independently qualified result descriptors using admitted types/numeric and scoped query evidence, not direct backing store or unauthorized proof lookup. This comparator owns parity classification only; execution/publication remain with their existing owners. Unknown coverage, crossed cut or missing proof class means no verdict of equal outcomes, and public envelope comparison never asserts hidden chain completeness.; existing IDs TEST-1F11997DAB91E96C32A5-96E7C47316 | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R115; L80: Matching complete exact evidence under same semantic/cut class can yield parity verdict preserving bags/status. An incomplete/stale or differently scoped result with same displayed rows cannot certify parity; discard private comparisons and keep protected proof outside publication. Retry only with coherent currently authorized comparable evidence, never normalizing failure to empty or claiming private proof from public summary. | Review applicability and completeness |
| Acceptance evidence | L100–105, Implementation evidence packet R131; L104: Recompute LV3/LV6 outputs through independent typed-state sequence over keys -1,2,256 and exact wide integer/Decimal, verifying ordered pages and exact value meaning without reusing candidate pipeline. Actual first-profile test reports visible order, full completion and volatile position, not generic engine parity. An early-failed zero-row result cannot equal an approved empty scan, and no optional query release follows from matching typed reference outcomes.; existing IDs TEST-1F11997DAB91E96C32A5-96E7C47316 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1F11997DAB91E96C32A5-813FFB0E44, REQ-1F11997DAB91E96C32A5-6D2BA34116 and existing verification identifiers TEST-1F11997DAB91E96C32A5-96E7C47316 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized versioned digests, profile and result cut → comparable reference evidence.

Controlling and related design paths: [query.md](../../../docs/implementation/crates/query.md) · [physical_plan.contract.md](physical_plan.contract.md) · [pipeline.contract.md](execution/pipeline.contract.md).

### Normative behaviour and paired acceptance

**REQ-1F11997DAB91E96C32A5-R153-01.** MUST bind typed order and multiplicity in evidence, not just value equality

**TEST-1F11997DAB91E96C32A5-R153-01 (NotRun; verifies REQ-1F11997DAB91E96C32A5-R153-01).** NotRun: Compare outputs [a,b,b] and [b,a] under same ordered profile; assert mismatch despite value-set equality.

**REQ-1F11997DAB91E96C32A5-R153-02.** MUST separate authenticated signer proof from semantic replay and report missing authorized inputs incomplete

**TEST-1F11997DAB91E96C32A5-R153-02 (NotRun; verifies REQ-1F11997DAB91E96C32A5-R153-02).** NotRun: Supply signed digest without required source cut evidence; verify cannot certify reproducible semantic result.

### Applicability and remaining decisions

Query reproducibility evidence, not signature issuance or durable result receipt.

**Open before D4:** Actual canonical evidence and replay oracle remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 188 — Proposed Q0-ORDER1 bounded permutation and evidence

For the proposed cell, documentary identity includes selected profile, exact bound Relation, original cut, filter and projection FieldIds, exact key type and ranking rule, original authorized grants and ordered result observations. Compare ordered sequences including multiplicity, not sets, encoded-key order or a digest of an arbitrary prefix. Page boundaries and batch segmentation may vary only within the same qualified original cut; actual work charges may vary. No claim of replay from changed cut or incomplete observation, and no new evidence wire format.

Controlling design references: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [sort.contract.md](execution/sort.contract.md) · [executor.contract.md](execution/executor.contract.md) · [fixtures.contract.md](../../samueldb-testkit/src/fixtures.contract.md).

**REQ-1F11997DAB91E96C32A5-R188-01.** Replay evidence MUST bind the same original input and actual ordered occurrence sequence, including equal-key ties and duplicates.

**TEST-1F11997DAB91E96C32A5-R188-01 (NotRun; verifies REQ-1F11997DAB91E96C32A5-R188-01).** O-25: compare page boundary variants on same input; separate new cut with identical displayed labels is not replay evidence.


## Revision 193 — Remaining source-companion contract reconciliation

Compare results only under matching profile, source identity/cut, exactness and ordering mode. For admitted bag comparison preserve multiplicity; cannot use deduplicating set digest. Separate authentication from semantic parity. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [35-advanced-features-work-packages.md](../../../docs/implementation/35-advanced-features-work-packages.md) · [F66.md](../../../docs/implementation/features/F66.md) · [RUST-CONTRACT-INDEX.md](../../../docs/implementation/RUST-CONTRACT-INDEX.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md).

**REQ-1F11997DAB91E96C32A5-R193-01.** Compare results only under matching profile, source identity/cut, exactness and ordering mode; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-1F11997DAB91E96C32A5-R193-01 (NotRun; verifies REQ-1F11997DAB91E96C32A5-R193-01).** Bag [A,A,B] versus [A,B] differs; [B,A,A] compares equal only under admitted unordered mode, not ordered mode.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** Canonical comparison/preimage and scoped replay authority.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-REPRO1-semantic-fixture: Compare complete supplied typed sequences with exact declaration and explicit ordered/bag policy; count multiplicity; no digest/signature or replay authority.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [F66.md](../../../docs/implementation/features/F66.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-1F11997DAB91E96C32A5-R196-01.** This reproducibility role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-1F11997DAB91E96C32A5-R196-01 (NotRun; verifies REQ-1F11997DAB91E96C32A5-R196-01).** Ordered [A,A,B] vs [B,A,A] differs but bag equal, duplicated value omitted differs, incomplete side no equal assertion. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-REPRO1-semantic-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/reproducibility.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-REPRO1-semantic-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1F11997DAB91E96C32A5-R197-01.** Preserve exact approved role crates/samueldb-query/src/reproducibility.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1F11997DAB91E96C32A5-R197-01 (NotRun; verifies REQ-1F11997DAB91E96C32A5-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/reproducibility.contract.md membership and scope QUERY-REPRO1-semantic-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev236 — exact selected fixture source

**REQ-1F11997DAB91E96C32A5-R236-01.** Complete typed immutable sequence comparison under exact matching context; ordered or explicit bag, Missing/Null/Present distinct, checked index sort and exact multiplicity, no digest/replay claim. Existing actual provider, authorization and release scopes held independently.

**TEST-1F11997DAB91E96C32A5-R236-01 (NotRun in design; verifies REQ-1F11997DAB91E96C32A5-R236-01).** Selected local graph and complete positive/negative fixture controls with native work/resource evidence separately recorded; no hosted or live runtime qualification.
