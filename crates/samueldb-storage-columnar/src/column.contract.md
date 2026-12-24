---
document_id: "SDB-DOC-A49D586600CB938A5FB5"
title: "Rust contract: crates/samueldb-storage-columnar/src/column.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-columnar/src/column.rs"
contract_level: 4
design_path: "crates/samueldb-storage-columnar/src/column.contract.md"
implementation_path: "crates/samueldb-storage-columnar/src/column.rs"
parent_contract: "docs/implementation/crates/storage-columnar.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-A49D586600CB938A5FB5-813FFB0E44","REQ-A49D586600CB938A5FB5-6D2BA34116","REQ-A49D586600CB938A5FB5-R152-01","REQ-A49D586600CB938A5FB5-R152-02","REQ-A49D586600CB938A5FB5-R193-01","REQ-A49D586600CB938A5FB5-R195-01","REQ-A49D586600CB938A5FB5-R196-01"]
test_ids: ["TEST-A49D586600CB938A5FB5-A2E94225D0","TEST-A49D586600CB938A5FB5-1559B87472","TEST-A49D586600CB938A5FB5-462CB555EF","TEST-A49D586600CB938A5FB5-R152-01","TEST-A49D586600CB938A5FB5-R152-02","TEST-A49D586600CB938A5FB5-R193-01","TEST-A49D586600CB938A5FB5-R195-01","TEST-A49D586600CB938A5FB5-R196-01"]
referenced_requirement_ids: ["F47","P099"]
prior_document_sha256: "1418ac9f63d2347eddccfbd8bb39496c87027d8276dc9d450a6fba363debee26"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "948bc1f019b5bfdfe2bb96f4988898b35de416617eb24cc6415b55d1c1917668"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-A49D586600CB938A5FB5-813FFB0E44","REQ-A49D586600CB938A5FB5-6D2BA34116"],"dependency":["TEST-A49D586600CB938A5FB5-462CB555EF"],"verification":["TEST-A49D586600CB938A5FB5-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-A49D586600CB938A5FB5-R152-01","test":"TEST-A49D586600CB938A5FB5-R152-01","status":"NotRun"},{"requirement":"REQ-A49D586600CB938A5FB5-R152-02","test":"TEST-A49D586600CB938A5FB5-R152-02","status":"NotRun"},{"requirement":"REQ-A49D586600CB938A5FB5-R193-01","test":"TEST-A49D586600CB938A5FB5-R193-01","status":"NotRun"},{"requirement":"REQ-A49D586600CB938A5FB5-R195-01","test":"TEST-A49D586600CB938A5FB5-R195-01","status":"NotRun"},{"requirement":"REQ-A49D586600CB938A5FB5-R196-01","test":"TEST-A49D586600CB938A5FB5-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Held — design refined, scoped D4 not asserted","remaining_gate":"Separate columnar projection profile needs exact registry/layout/codec and row/field identity/visibility provider contract; no logical write authority."}
r195_review: {"disposition":"Scoped pure reference design candidate; no durable/provider authority","remaining_gate":"Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed."}
approved_design_scopes: ["COL-V1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-storage-columnar/src/column.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-columnar/src/column.rs` · **Owner:** [storage-columnar authority](../../../docs/implementation/crates/storage-columnar.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F47](../../../docs/implementation/features/F47.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bounded region of typed records plus expected generation → layout fragment or verified decoded range

This file operates inside the storage-columnar boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Check offsets/ordinal/typed representation and build privately before activation

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt/ResourceExhausted on invalid boundary; never truncate committed visible bytes

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Near maximum/padded malformed length safely refuses without excessive allocation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact physical projection and retirement (R080)

Resolve immutable FieldID within pinned schema. A nullable present column with all NULL differs from missing evidence; renames preserve identity, while drop-and-recreate does not. Only the schema authority may permit defaults or conversions.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M12-039](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m12-039), [M12-038](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m12-038).

Compare optional layouts with exact same-field candidate projections and separate supported/unsupported descriptor counts, null/absence incidence and selected-field coverage. A workload requesting only one narrow field does not stand in for all-column retrieval, and missing projection must remain recorded as an unsupported observation, not a compressed null. Advice is not layout selection authority.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Column projection receives pinned schema and immutable field IDs, resolves exact field coverage, then maps authorized verified chunks into same-cut rows with the declared validity semantics. Keep missing projected fields distinct from all-null present fields and release unneeded column pins after drain. Fixture drop/recreate reusing displayed label does not select or default from the old field's data.

## Paired interface R090 · B06

[Integration rule B06](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b06) · [Counterpart](../../../crates/samueldb-storage-columnar/src/chunk.contract.md).

B06 consumer of storage-columnar/src/chunk: assemble projections only from exact field/segment/position evidence and verified coverage of the admitted selection. Keep all-null present data distinct from a missing required chunk; no positional graft across generation. Drain child reads before cleanup. Fixture same-length adjacent chunk does not fill a hole even when its values are all NULL.

## Implementation acceptance R096-STORAGE-18

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate IMMUTABLE-FIELD-RENAME: create authorized rename that preserves field identity and a drop/recreate that reuses display name under new identity. Qualified rename scan can accept exact old field only when admitted schema evolution and cut permits it; recreated field cannot be filled from old same-label bytes. Fail qualification before yielding substituted values and drain only private projection work after refusal.

## End-to-end schedule R100-S05-2

[Implementation schedule S05](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#s05) · [Step 1](../../../crates/samueldb-storage-columnar/src/chunk.contract.md#end-to-end-schedule-r100-s05-1) · [Step 3](../../../crates/samueldb-storage-columnar/src/lib.contract.md#end-to-end-schedule-r100-s05-3). Documentary acceptance only; not executed.

S05 field proof assembly, phase 2: use verified chunk evidence and pinned field identity to assemble only licensed interval and cut. Control preserves present all-NULL values at valid matching interval; fault adjacent chunk cannot fill projected hole. Keep missing coverage distinct from null and maintain original result scope; unwind partially assembled private output after borrowed work drains.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: qualified optional column projection fixture traces immutable field IDs, pinned schema/cut and validity coverage. Independently define same-label fields after rename versus drop/recreate; renamed within allowed scope may reuse identity, recreated field must not consume old projection. Any missing-field substitution with typed NULL or leaked decode/child grant is no-go. Match projected values to exact row oracle, not count.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: for the qualified column path require owner-supplied exact pinned schema and immutable fields plus verified chunk identities under same projection cut. Assemble only licensed complete interval and hand checked field groups to same-cut scan provider. Keep defaults/rename interpretation with existing owner contracts; missing field differs from verified NULL. No independent row commit, query fallback or adjustment to latest schema.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: verified all-NULL field under pinned scope is a successful typed field; missing projection or a reused display name from wrong immutable field refuses separately. Discard partial assembly after borrowed chunks drain. Schema owner may authorize explicit compatible evolution, or planner may choose qualified same-cut source before output; no self-generated default, new schema or narrower result labeled complete.

## Master clause reconciliation R120 M12-038

[Pinned master clause M12-038](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L659-L659) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m12-038). Reviewed-partial; design only, runtime NotRun.

Projection recommendations may observe grouped field-use patterns at the authorized workload scope, including predicates/order fields separately from emitted fields and unavailable projections. Do not infer requested field coverage solely from columns successfully returned by prior narrow projections. Preserve typed exactness and profile context before comparing cohorts. A recommendation influenced by these observations is never authority to use a mismatched projection at execution.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: later optional exact same-cut column projection requires stable field identity, admitted schema and complete verified row coverage before qualifying typed fields. Equal label on recreated field or absent member cannot become all-null output or be filled at another cut. Stop incomplete projection, releasing drained scratch; requalify same immutable field/scope or let owner explicitly approve an eligible same-cut plan.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency check: checked sibling chunks plus types, encoding and authorized projection facts over StoragePort determine assembly; external schema owners supply already admitted field identity/context. No direct catalog/query import may silently apply defaults or switch to latest schema. If known scope cannot align missing or recreated fields, refuse collection without treating missing stripe as typed NULL.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet COLUMN-RENAME-VS-RECREATE, NotRun: under authorized same-cut projection compare exact immutable field preserved by supported rename and same-label field minted by drop/recreate. Independent schema oracle accepts matching qualified identity only; rejects reuse by label and silent fallback/default. Reviewer records old/new field IDs, typed expected rows plus explicit NULL/absence and borrowed column lifetime, not declared field count alone.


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
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L65: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-A49D586600CB938A5FB5-813FFB0E44 | 12 | requirement_group |
| REQ-A49D586600CB938A5FB5-6D2BA34116 | 17 | requirement_group |
| TEST-A49D586600CB938A5FB5-A2E94225D0 | 22 | evidence_group |
| TEST-A49D586600CB938A5FB5-1559B87472 | 61 | evidence_group |
| TEST-A49D586600CB938A5FB5-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: Column projection receives pinned schema and immutable field IDs, resolves exact field coverage, then maps authorized verified chunks into same-cut rows with the declared validity semantics. Keep missing projected fields distinct from all-null present fields and release unneeded column pins after drain. Fixture drop/recreate reusing displayed label does not select or default from the old field's data. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Check offsets/ordinal/typed representation and build privately before activation; existing IDs REQ-A49D586600CB938A5FB5-813FFB0E44, REQ-A49D586600CB938A5FB5-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R128; L96: Dependency check: checked sibling chunks plus types, encoding and authorized projection facts over StoragePort determine assembly; external schema owners supply already admitted field identity/context. No direct catalog/query import may silently apply defaults or switch to latest schema. If known scope cannot align missing or recreated fields, refuse collection without treating missing stripe as typed NULL.; existing IDs TEST-A49D586600CB938A5FB5-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: Failure decision: verified all-NULL field under pinned scope is a successful typed field; missing projection or a reused display name from wrong immutable field refuses separately. Discard partial assembly after borrowed chunks drain. Schema owner may authorize explicit compatible evolution, or planner may choose qualified same-cut source before output; no self-generated default, new schema or narrower result labeled complete. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: Worksheet COLUMN-RENAME-VS-RECREATE, NotRun: under authorized same-cut projection compare exact immutable field preserved by supported rename and same-label field minted by drop/recreate. Independent schema oracle accepts matching qualified identity only; rejects reuse by label and silent fallback/default. Reviewer records old/new field IDs, typed expected rows plus explicit NULL/absence and borrowed column lifetime, not declared field count alone.; existing IDs TEST-A49D586600CB938A5FB5-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-A49D586600CB938A5FB5-813FFB0E44, REQ-A49D586600CB938A5FB5-6D2BA34116 and existing verification identifiers TEST-A49D586600CB938A5FB5-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Column fragments are built or decoded from bounded typed row region spanning an exact pinned schema, immutable FieldID and physical generation. Return verified range only once coverage and checked offsets/ordinal representation qualify.

Related controlling paths: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [chunk.contract.md](chunk.contract.md).


**REQ-A49D586600CB938A5FB5-R152-01.** MUST decide identity and coverage by the admitted immutable field and row identities, not matching display labels, chunk length or all-null payloads. A recreated field requires its own qualified projection.

**TEST-A49D586600CB938A5FB5-R152-01 (NotRun; verifies REQ-A49D586600CB938A5FB5-R152-01).** At schema S1 field id F7 label score covers rows r1,r2 with explicit NULL values; S2 drops F7 and creates F9 also called score. Request F9 under S2 but provide the F7 fragment with matching label and row count. Refuse as incompatible; independent valid F9 fragment of two NULLs succeeds only with its own full row coverage (NotRun).

**REQ-A49D586600CB938A5FB5-R152-02.** MUST align exact admitted row coverage before assembly, distinguishing equal counts from matching row identity. A missing required member is unavailable, not an implicit typed null; reserve/check offsets before reading or allocating.

**TEST-A49D586600CB938A5FB5-R152-02 (NotRun; verifies REQ-A49D586600CB938A5FB5-R152-02).** For same cut, request row identities [r1,r3] and two fields; fragment F2 supplies [r1,r4] with exactly the same byte length as the expected second field. Refuse complete projection despite matching ordinal count; a separately malformed near-maximum offset must fail before allocating or borrowing out of bounds (NotRun).

**Applicability:** Optional exact same-cut column layout, under schema-owner facts and StoragePort; no own schema mapping/default selection or query-planner authority.

**Open before D4:** Deterministic projected row identity alignment, exact checked-layout encoding and resource/failure cases remain design-only and NotRun.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Build one field projection using admitted stable field ID and ordered row identities; check exact chunk intervals for gaps, duplicates and wrong schema incarnation before holding a complete projection. A display label or all-null payload does not recreate an old field. A missing required range is Unavailable, not implicit null padding.

Candidate alignment scan uses parallel iterators over independently admitted row identity interval and decoded column row identities. Position k is credited only after both iterators yield present exact matching authenticated row ID; one-sided EOF is incomplete/extra according to closed evidence, comparator refusal holds. No sorting/reordering to repair differing row order, and no implicit padding. At simultaneous verified EOF only does complete coverage become eligible. Increment checked reviewed coordinate count, not a guessed row cardinality.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [chunk.contract.md](chunk.contract.md) · [segment.contract.md](segment.contract.md).

**REQ-A49D586600CB938A5FB5-R193-01.** Column assembly MUST preserve exact stable field and row-coordinate coverage and MUST NOT fill a missing required chunk with nulls. Projection MUST establish simultaneous original-row closure with ordered per-position identity equality.

**TEST-A49D586600CB938A5FB5-R193-01 (NotRun; verifies REQ-A49D586600CB938A5FB5-R193-01).** Expected field F#2 rows A,B,C; provide F#1 with same display label and all-null values plus valid C chunk from F#2. No F#2 complete column; even equal row count does not qualify. Admitted ordered rows A,B,C and decoded C,B,A have equal set and count but fail position 0; admitted A,B,C vs decoded A,B followed by unconfirmed EOF is incomplete, not padded.

**Design handoff disposition:** Held — design refined, scoped D4 not asserted.

**Remaining qualification gate:** Separate columnar projection profile needs exact registry/layout/codec and row/field identity/visibility provider contract; no logical write authority..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### COL-V1 column assembly
One accepted field identity and immutable same-cut expected row-ID vector (u64 strictly increasing), actual original capture and declared field order. Validate chunks in start order using expected position p=0; next start exactly p, count>0, checked p+count ≤ expected N; each stored actual row ID equals expected p+i. End exactly p=N with complete capture; zero N requires zero chunks. Missing/extra/overlap, same label/different field ID, reordered row identity or unknown scalar mode rejects before field view. Input never sorted to repair mismatch. Maintain fixed per-column cursor and complete proof only then offer borrowed row-at-position, no independent truth or null padding. Required fields have unique stable nonzero IDs; original field metadata and row-ID evidence charged separately and retained until all requested projection output prepared. Complexity linear visited bytes/rows, bounded no recursive parser.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [14-storage-provider-qualification.md](../../../docs/implementation/14-storage-provider-qualification.md) · [chunk.contract.md](chunk.contract.md) · [segment.contract.md](segment.contract.md).

**REQ-A49D586600CB938A5FB5-R195-01.** COL-V1 column MUST establish exact interval closure and row-identity equality for independently admitted field and cut, with explicit missing/extra failure.

**TEST-A49D586600CB938A5FB5-R195-01 (NotRun; verifies REQ-A49D586600CB938A5FB5-R195-01).** CO-03: expected rows 10,20,30 and chunks [0,2),[2,3) valid; second row IDs 30,20, equal length reordered, missing final chunk, duplicate interval or field id swap reject. Empty rows zero chunks valid. NotRun.

**Design handoff disposition:** Scoped pure reference design candidate; no durable/provider authority.

**Remaining gate:** Candidate narrow pure reference scope pending exact owner review; real provider/transaction activation and persisted format qualification are separate, not claimed..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-storage-columnar/src/column.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): COL-V1. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [storage-columnar.md](../../../docs/implementation/crates/storage-columnar.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-A49D586600CB938A5FB5-R196-01.** Preserve exact approved role crates/samueldb-storage-columnar/src/column.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-A49D586600CB938A5FB5-R196-01 (NotRun; verifies REQ-A49D586600CB938A5FB5-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-storage-columnar/src/column.contract.md membership and scope COL-V1 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered structural source

**REQ-A49D586600CB938A5FB5-R234-01.** Ordered exact chunk intervals and independent row identity closure, no missing/extra substitute. Scope remains isolated pure reference only; no active provider, durable format, general logical transaction, physical reorganization or root-workspace activation.

**TEST-A49D586600CB938A5FB5-R234-01 (NotRun in design; verifies REQ-A49D586600CB938A5FB5-R234-01).** Selected exact scoped owner fixtures verify valid candidate and refusal; preserve local execution, source graph, budget and cleanup evidence separately. No production/hosted qualification.
