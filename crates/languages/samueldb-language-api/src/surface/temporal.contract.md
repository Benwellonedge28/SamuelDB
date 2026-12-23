---
document_id: "SDB-DOC-8B4504FC2FBDC89BE6A1"
title: "Contract: crates/languages/samueldb-language-api/src/surface/temporal.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "crates/languages/samueldb-language-api/src/surface/temporal.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/surface/temporal.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/surface/temporal.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8B4504FC2FBDC89BE6A1-R153-01","REQ-8B4504FC2FBDC89BE6A1-R153-02","REQ-8B4504FC2FBDC89BE6A1-R193-01","REQ-8B4504FC2FBDC89BE6A1-R195-01","REQ-8B4504FC2FBDC89BE6A1-R196-01","REQ-8B4504FC2FBDC89BE6A1-R236-01"]
test_ids: ["TEST-8B4504FC2FBDC89BE6A1-F7A86C685F","TEST-8B4504FC2FBDC89BE6A1-BE183EDA05","TEST-8B4504FC2FBDC89BE6A1-ABF6A0061D","TEST-8B4504FC2FBDC89BE6A1-R153-01","TEST-8B4504FC2FBDC89BE6A1-R153-02","TEST-8B4504FC2FBDC89BE6A1-R193-01","TEST-8B4504FC2FBDC89BE6A1-R195-01","TEST-8B4504FC2FBDC89BE6A1-R196-01","TEST-8B4504FC2FBDC89BE6A1-R236-01"]
referenced_requirement_ids: []
prior_document_sha256: "4e5e6b4ff27633537ef58a54626d33b7e17f9184d9a90b5f9244201f888e90d4"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "204f267d48d180ddeb971951231bfd547da63a5abee77109d3f25fca3d6d612b"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-8B4504FC2FBDC89BE6A1-ABF6A0061D"],"verification":["TEST-8B4504FC2FBDC89BE6A1-ABF6A0061D"]}}
paired_requirement_tests: [{"requirement":"REQ-8B4504FC2FBDC89BE6A1-R153-01","test":"TEST-8B4504FC2FBDC89BE6A1-R153-01","status":"NotRun"},{"requirement":"REQ-8B4504FC2FBDC89BE6A1-R153-02","test":"TEST-8B4504FC2FBDC89BE6A1-R153-02","status":"NotRun"},{"requirement":"REQ-8B4504FC2FBDC89BE6A1-R193-01","test":"TEST-8B4504FC2FBDC89BE6A1-R193-01","status":"NotRun"},{"requirement":"REQ-8B4504FC2FBDC89BE6A1-R195-01","test":"TEST-8B4504FC2FBDC89BE6A1-R195-01","status":"NotRun"},{"requirement":"REQ-8B4504FC2FBDC89BE6A1-R196-01","test":"TEST-8B4504FC2FBDC89BE6A1-R196-01","status":"NotRun"},{"requirement":"REQ-8B4504FC2FBDC89BE6A1-R236-01","test":"TEST-8B4504FC2FBDC89BE6A1-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"T1 sealed HistorySource and catalog/cursor binding"}
r195_review: {"disposition":"Narrow positive design candidate pending explicit scope approval; no runtime activation","remaining_gate":"Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun."}
approved_design_scopes: ["SDL-T1-syntax: D4 scoped; runtime NotRun"]
---

# Contract: crates/languages/samueldb-language-api/src/surface/temporal.rs

**Proposed Safe Rust source; design only.** Owner: language-api. [SDL-T1 profile](../../../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [Safe Rust](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Carry an unbound historical selector union and typed cursor slot name; no archive paths, writer authority or guessed timestamps.

## Acceptance
Reject unknown shape, raw offset or unversioned selector; target parameter cannot be a normal scalar operand.

## Endpoint-version temporal range joins (R073)

Negotiate TJOIN-RANGE1 explicitly, binding both valid-time comparator/basis and recorded cut. Do not fall back to current-only or wall-time join. Result binds immutable identities and authorized range projection; unavailable history is not an empty successful response.

## Typed frontend request boundaries (R081)

Keep an explicitly named historical selector and exact access-cut slot attached to the query shape through adapter lowering. A missing bound cut, a scalar value in the cursor slot, or unsupported history selector requires refusal; cache reuse cannot strip the requested temporal mode to run a current read.

## Implementation handoff R086

[Build order and qualification evidence](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input exact selected history basis or dedicated opaque target role; output bound candidate retaining known BASE/COMMIT/TERMINAL distinction. Equal numeric positions in different extents or roles never unify. A verified aborted terminal whose data equals an earlier commit may yield same values, but target and receipt scope stay different. Retain authorized history dependency until query-owner release.

## Paired interface R090 · C02

[Integration rule C02](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c02) · [Counterpart](../../../../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md).

C02 consumer of SDL parser/temporal. Preserve target role and pinned profile requirements into shared binder, not runtime authority. A TERMINAL slot is distinct from ordinary typed scalar; reject attempts to substitute a number, source path or wall-clock into the tagged union. Fixture: CommitThrough(2) and Terminal(slot) remain distinct; missing host-selected history never triggers a latest query.

## Paired interface R093 · Q17

[Integration rule Q17](../../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q17) · [Counterpart](../../../../../crates/samueldb-query/src/execution/historical.contract.md).

Q17 controlling inert source for execution/historical via binder. Keep requested BASE/COMMIT/TERMINAL target kind and opaque parameter reference distinct from result type and signed position authority. Fixture: a syntactically admitted TERMINAL slot cannot replace current history source with string or path.

## Implementation acceptance R097-LANGUAGE-11

[Evidence protocol and card register](../../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Send SDL-T1 BASE and TERMINAL requests against a fixture where base and an abort terminal yield equal data; assert distinct target roles and retained independent history/receipt evidence, not a merged request. Replace the trusted terminal argument with its printable ordinal: assert refusal before restore and no latest-snapshot open.

## End-to-end schedule R100-Q01-2

[Implementation schedule Q01](../../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q01) · [Step 1](../../../../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#end-to-end-schedule-r100-q01-1) · [Step 3](../../../../../crates/samueldb-query/src/execution/historical.contract.md#end-to-end-schedule-r100-q01-3). Documentary acceptance only; not executed.

Q01 role 2. Preserve tagged CommitThrough(2) and independent host-selected history context into shared bind; do not reinterpret as terminal physical coverage. Control attempt to supply a numeric offset where typed TERMINAL parameter required: fail before acquiring a read view. Evidence is inert target role, not authorized cursor.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Use a fixed comparator that pairs the host-selected history with tagged CommitThrough(2), distinct from TERMINAL's typed opaque slot. The temporal surface owner must record that inert tag/context pair and the numeric-offset refusal trace with read-view counts. Synthesizing a cursor, trying latest, or acquiring a history view for the refused offset blocks sign-off.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Accept only a complete edition-qualified SDL-T1 shape from its parser and preserve the BASE, COMMIT or TERMINAL tag plus the dedicated parameter role. Deliver that inert target and dependency on separately host-selected history to authoritative binding. A missing role or numeric substitute for the opaque slot stops qualification; the surface cannot choose latest or acquire a read view.

## Failure decisions R112

[Design review rules](../../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

An admitted SDL-T1 COMMIT target covered by the host-selected history can bind an exact read; a TERMINAL parameter requires its separately trusted opaque evidence. A numeric substitute or valid cursor from another extent refuses without reading latest, publishing rows or leaking archive detail. Retire private attempt state; retry only with a qualified exact target and matching extent, not a guessed offset.

## Master clause reconciliation R117 M15-021

[Pinned master clause M15-021](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L846-L846) · [Reconciliation register](../../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m15-021). Reviewed-partial; design only, runtime NotRun.

For SDL-T1 historical reads keep BASE, exact COMMIT and typed opaque TERMINAL distinctly tagged through binding. An abort terminal may share data values with an earlier commit but not its target or receipt coverage. The master temporal-query requirement does not enable wall-clock conversion or fallback to latest.

## Release qualification relevance R122

[Named release boundaries](../../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

SDL-T1 depends on independently verified B1 and on qualified H1 for the applicable terminal/history extent; volatile G1-V does not imply verified archive history. Require an exact target tag, matching scoped proof and no fallback to latest. If coverage or target proof is missing, leave historical reads disabled for that profile/scope without relabeling live state as historical result.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Use only the language-api target role for BASE, COMMIT or dedicated opaque TERMINAL reference. Do not add recovery/archive, storage or MVCC dependencies to resolve a physical cut. The qualified history/query binder alone proves exact retained scope and terminal coverage; when that proof is unavailable, refuse the historical request without opening current data or fabricating a position.

## Implementation evidence packet R131

[Packet instructions and review order](../../../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Bind an SDL-T1 COMMIT target and a trusted abort TERMINAL in a qualified range where both yield identical row values. Assert independent target and receipt-coverage witnesses even when projections match. Supply the terminal's printable ordinal instead of its approved token and observe no history view or latest read. Retain authorized archive/source scope and typed target evidence rather than inferring it from row equality.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L23: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L79: Dependency and authority boundary R126 | Review section |
| Requirements | L47: literal candidate | Review context |
| Invariants | L23: literal candidate | Review context |
| Dependencies | L55: Build prerequisites and handoff R108 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/surface/temporal.rs | Review section |
| Behaviour | L9: literal candidate | Review context |
| Integration | L19: Implementation handoff R086 | Review section |
| Concurrency | L6: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | L61: Failure decisions R112 | Review section |
| Recovery | L61: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: Endpoint-version temporal range joins (R073) | Review section |
| Observability | L49: Implementation sign-off evidence R104 | Review section |
| Testing | L8: Acceptance | Review section |
| Acceptance criteria | L8: Acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-8B4504FC2FBDC89BE6A1-F7A86C685F | 8 | evidence_group |
| TEST-8B4504FC2FBDC89BE6A1-BE183EDA05 | 49 | evidence_group |
| TEST-8B4504FC2FBDC89BE6A1-ABF6A0061D | 85 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L20–25, Implementation handoff R086; L24: Input exact selected history basis or dedicated opaque target role; output bound candidate retaining known BASE/COMMIT/TERMINAL distinction. Equal numeric positions in different extents or roles never unify. A verified aborted terminal whose data equals an earlier commit may yield same values, but target and receipt scope stay different. Retain authorized history dependency until query-owner release. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L80–85, Dependency and authority boundary R126; L84: Use only the language-api target role for BASE, COMMIT or dedicated opaque TERMINAL reference. Do not add recovery/archive, storage or MVCC dependencies to resolve a physical cut. The qualified history/query binder alone proves exact retained scope and terminal coverage; when that proof is unavailable, refuse the historical request without opening current data or fabricating a position.; existing IDs TEST-8B4504FC2FBDC89BE6A1-ABF6A0061D | Review applicability and completeness |
| Failure/recovery | L62–67, Failure decisions R112; L66: An admitted SDL-T1 COMMIT target covered by the host-selected history can bind an exact read; a TERMINAL parameter requires its separately trusted opaque evidence. A numeric substitute or valid cursor from another extent refuses without reading latest, publishing rows or leaking archive detail. Retire private attempt state; retry only with a qualified exact target and matching extent, not a guessed offset. | Review applicability and completeness |
| Acceptance evidence | L86–92, Implementation evidence packet R131; L90: Bind an SDL-T1 COMMIT target and a trusted abort TERMINAL in a qualified range where both yield identical row values. Assert independent target and receipt-coverage witnesses even when projections match. Supply the terminal's printable ordinal instead of its approved token and observe no history view or latest read. Retain authorized archive/source scope and typed target evidence rather than inferring it from row equality.; existing IDs TEST-8B4504FC2FBDC89BE6A1-ABF6A0061D | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Versioned historical selector union and typed cursor slot; archive authority excluded.

Controlling and related design paths: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [116-sdl-t1-historical-query-profile.md](../../../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [temporal.contract.md](../../../samueldb-sdl/src/parser/temporal.contract.md).

### Normative behaviour and paired acceptance

**REQ-8B4504FC2FBDC89BE6A1-R153-01.** MUST keep recorded-cut selector distinct from valid-time range endpoints without inferred timestamp meaning

**TEST-8B4504FC2FBDC89BE6A1-R153-01 (NotRun; verifies REQ-8B4504FC2FBDC89BE6A1-R153-01).** NotRun: construct cut ordinal 12 and valid-time endpoint 12 under respective roles and assert distinct tagged fields

**REQ-8B4504FC2FBDC89BE6A1-R153-02.** MUST refuse raw offset or normal scalar in opaque historical target slot, without reducing it to latest snapshot

**TEST-8B4504FC2FBDC89BE6A1-R153-02 (NotRun; verifies REQ-8B4504FC2FBDC89BE6A1-R153-02).** NotRun: insert numeric scalar into cursor-target arm and assert shape rejection before historical resolution

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Historical selector forms preserve BASE, COMMIT and TERMINAL as distinct variants. The terminal cursor slot is typed separately from scalar values and cannot be reconstructed from a commit integer. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [116-sdl-t1-historical-query-profile.md](../../../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [417-r086-optional-profile-implementation-handoff.md](../../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md) · [421-r090-paired-interface-boundary-review.md](../../../../../docs/implementation/421-r090-paired-interface-boundary-review.md).

**REQ-8B4504FC2FBDC89BE6A1-R193-01.** Historical selector forms preserve BASE, COMMIT and TERMINAL as distinct variants; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-8B4504FC2FBDC89BE6A1-R193-01 (NotRun; verifies REQ-8B4504FC2FBDC89BE6A1-R193-01).** Commit 2 and a terminal slot containing 2 are distinct request shapes; malformed selector refuses without live read.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** T1 sealed HistorySource and catalog/cursor binding.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

SDL-T1-syntax: Own only the positively constructible selected inert neutral variant. Retain BASE, positive canonical COMMIT position and TERMINAL named cursor reference as disjoint tags. Preserve projection, scalar predicate, optional explicit order and cap as syntax only. COMMIT 0, timestamp clause, raw offset, unqualified latest or write forbidden. No cursor verification or history lookup. Neutral record preserves edition/profile and original span provenance, cannot carry executable handle; valid artifact produced without owner dispatch.

Specific carrier observation: downstream neutral temporal variant has explicit grammar tags and original occurrence order, not an AST-owned authority token or inferred bound descriptor.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [116-sdl-t1-historical-query-profile.md](../../../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [106-sdl0-grammar-and-type-rules.md](../../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [105-sdl-foundation-and-workspace.md](../../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [107-sdl-universal-ir-and-authority.md](../../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [temporal.contract.md](../../../samueldb-sdl/src/parser/temporal.contract.md).

**REQ-8B4504FC2FBDC89BE6A1-R195-01.** Neutral variant MUST retain exact syntax discriminants and explicit roles without synthesizing authority or defaults.

**TEST-8B4504FC2FBDC89BE6A1-R195-01 (NotRun; verifies REQ-8B4504FC2FBDC89BE6A1-R195-01).** Neutral temporal carrier: using the complete syntax fixture, inspect exact discriminant, role/field order and span correspondence at the lower-to-neutral boundary, not scanner or parser counts. An injected wrong variant/profile, omitted required neutral field or fabricated authority slot must not be admitted. Shared syntax fixtures: Positive parse FROM items AS OF TERMINAL $cut SELECT id; verify the complete neutral discriminant, ordered fields/roles/tagged atoms and full EOF provenance. Independent example FROM items AS OF COMMIT 2 SELECT id; negative FROM items AS OF COMMIT 0 SELECT id; append another statement to positive and require no neutral result or effect. Same positive with insufficient final neutral-buffer grant yields refusal and no partial output. NotRun.

**Design handoff disposition:** Narrow positive design candidate pending explicit scope approval; no runtime activation.

**Remaining gate:** Owner approval of exact syntax-only library cell, no provider or query execution. Actual build/test NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/languages/samueldb-language-api/src/surface/temporal.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): SDL-T1-syntax. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [language-api.md](../../../../../docs/implementation/crates/language-api.md) · [343-r050-file-contract-readiness-gate.md](../../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-8B4504FC2FBDC89BE6A1-R196-01.** Preserve exact approved role crates/languages/samueldb-language-api/src/surface/temporal.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-8B4504FC2FBDC89BE6A1-R196-01 (NotRun; verifies REQ-8B4504FC2FBDC89BE6A1-R196-01).** RV196-APPROVAL: compare exact crates/languages/samueldb-language-api/src/surface/temporal.contract.md membership and scope SDL-T1-syntax with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 independently selected syntax-only candidate

REQ-8B4504FC2FBDC89BE6A1-R236-01: This role MUST preserve explicit system-time selector and projection/residual source spans; no clock interpretation or snapshot acquisition. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-8B4504FC2FBDC89BE6A1-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.
