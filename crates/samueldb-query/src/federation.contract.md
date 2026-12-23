---
document_id: "SDB-DOC-1B8D24211CD4E1E45B15"
title: "Rust contract: crates/samueldb-query/src/federation.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 198
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/federation.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/federation.contract.md"
implementation_path: "crates/samueldb-query/src/federation.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1B8D24211CD4E1E45B15-9E73E878F3","REQ-1B8D24211CD4E1E45B15-53D0C7ED15","REQ-1B8D24211CD4E1E45B15-R153-01","REQ-1B8D24211CD4E1E45B15-R153-02","REQ-1B8D24211CD4E1E45B15-R193-01","REQ-1B8D24211CD4E1E45B15-R197-01","REQ-1B8D24211CD4E1E45B15-R198-01"]
test_ids: ["TEST-1B8D24211CD4E1E45B15-2B1D6194EB","TEST-1B8D24211CD4E1E45B15-045C4D0ACB","TEST-1B8D24211CD4E1E45B15-65BCA1FC25","TEST-1B8D24211CD4E1E45B15-R153-01","TEST-1B8D24211CD4E1E45B15-R153-02","TEST-1B8D24211CD4E1E45B15-R193-01","TEST-1B8D24211CD4E1E45B15-R197-01","TEST-1B8D24211CD4E1E45B15-R198-01"]
referenced_requirement_ids: ["F62","P087"]
prior_document_sha256: "5d70d1f1a42978dd979fde70710bf1d780a0efe988747aa402706897abb3ffa5"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8b13f8f1ac9f0f5092162d27dacffda8857bccdc64cca0f505fecaabdf4566ba"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-1B8D24211CD4E1E45B15-9E73E878F3","REQ-1B8D24211CD4E1E45B15-53D0C7ED15"],"dependency":["TEST-1B8D24211CD4E1E45B15-65BCA1FC25"],"verification":["TEST-1B8D24211CD4E1E45B15-65BCA1FC25"]}}
paired_requirement_tests: [{"requirement":"REQ-1B8D24211CD4E1E45B15-R153-01","test":"TEST-1B8D24211CD4E1E45B15-R153-01","status":"NotRun"},{"requirement":"REQ-1B8D24211CD4E1E45B15-R153-02","test":"TEST-1B8D24211CD4E1E45B15-R153-02","status":"NotRun"},{"requirement":"REQ-1B8D24211CD4E1E45B15-R193-01","test":"TEST-1B8D24211CD4E1E45B15-R193-01","status":"NotRun"},{"requirement":"REQ-1B8D24211CD4E1E45B15-R197-01","test":"TEST-1B8D24211CD4E1E45B15-R197-01","status":"NotRun"},{"requirement":"REQ-1B8D24211CD4E1E45B15-R198-01","test":"TEST-1B8D24211CD4E1E45B15-R198-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"P087 endpoint/source equivalence, scoped remote read and coverage qualification"}
r197_review: {"disposition":"Positive exact narrowly scoped private design candidate, not live authority or build evidence","remaining_gate":"Owner approval of exact QUERY-FED1-observation-fixture private positive typed fixture role; Actual trusted connector, egress/identity/policy, remote capability/predicate coverage proof, transport/page digest authentication and global/live result release remain held; never claim connector bytes alone prove coverage. Actual source/build/runtime NotRun."}
approved_design_scopes: ["QUERY-FED1-observation-fixture: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-query/src/federation.rs

**Revision 043 P087:** [Candidate refinement](../../../docs/implementation/247-p087-federated-predicate-pushdown.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-query/src/federation.rs` · **Owner:** [query authority](../../../docs/implementation/crates/query.md) · **Origin:** [26-universality-work-packages](../../../docs/implementation/26-universality-work-packages.md).  
**Feature obligations:** [F62](../../../docs/implementation/features/F62.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped source handle, projection and versioned snapshot policy → read-only fragment and source completeness

This file operates inside the query boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Require allowlisted endpoint and no unapproved egress; push down only equivalent operations and close resources

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported cross-source write, Unavailable or Incomplete on required source loss

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Drop source mid-stream and require explicit terminal state; no writes or leaked credentials
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Complete federated observations (R074)

Require independently qualified terminal/coverage proof bound to each observation, terminal sequence and verified page chain. A connector-authored hash only binds observed bytes; qualification must separately establish complete predicate/superset coverage. Verified zero-page terminal can prove empty; failed source cannot. Keep per-source cuts distinct, no global snapshot claim.

## Exact observations and bounded native execution (R082)

Bind completeness to the advertised consistency class, stable source/projection identity and exact pinned observation for every required source; local recheck can narrow an admitted conservative candidate filter but cannot fix false-negative pushdown. Fixture: a remote collation that might omit a valid local Text row must not receive that filter; after source expiry an already streamed provisional prefix is not promoted to complete or silently continued at a different snapshot.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input EgressGrant, FrozenSourceObservation and requested predicate/fields; output verified observed rows plus exact per-source terminal evidence. Verify connector/cut/semantic capability before dispatch, validate each page and completeness role, and apply any required exact local residual. Do not retry with more fields or weaker predicate under old grant; close cursors on failure. Fixture: qualified zero-page terminal proves empty, while same bytes with absent terminal or wrong semantic epoch cannot.

## Paired interface R092 · Q10

[Integration rule Q10](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#q10) · [Counterpart](../../../crates/samueldb-query/src/execution/distributed.contract.md).

Q10 source qualification control for execution/distributed where federated observations are composed. Emit source-specific evidence only after checking egress, pinned observation, ordered terminal cover and exact admitted pushdown/residual semantics. Fixture: verified empty source may satisfy its role; connector disconnect or unknown cover cannot. Never issue a global-cut witness from independent per-source cuts.

## Implementation acceptance R094-QUERY-19

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A19 authenticated empty vs absent proof. Optional admitted federation source F may certify a zero-page authorized result with qualified terminal cover for bound read. Reuse all public shape and record no successful terminal: any observed staged rows remain provisional and no new query or egress scope is opened automatically. Capture source semantic epoch, terminal proof class and cutoff; avoid global snapshot label.

## End-to-end schedule R098-Q05-1

[Implementation schedule Q05](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#q05) · [Step 2](../../../crates/samueldb-query/src/execution/distributed.contract.md#end-to-end-schedule-r098-q05-2) · [Step 3](../../../crates/samueldb-query/src/physical_plan.contract.md#end-to-end-schedule-r098-q05-3). Documentary acceptance only; not executed.

Q05/1 distinct observation rights. Optional federation requires A at approved per-source cut a and B at cut b, independent egress. A returns row x and proof, B returns verified zero-page terminal. Bind source semantic epoch, projection and terminal cover; do not claim global snapshot. Control B disappears after A has buffered its row; no automatic broader B request or new credentials, close cursors and keep A evidence provisional.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

On optional authorized synthetic federation record exact source/egress grants, separate observation cuts, page-chain/terminal and provider-close counters. Independent replay of A with row x and qualified B zero-page terminal yields per-source complete result only. B disconnect or altered coverage epoch must leave globally unqualified or refused output, never expanded egress or a global exact-cut label; either violation blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Consume injected qualified connector abstraction with preauthorized egress, frozen source projection, semantic version and proof class; query does not depend on adapter/transport implementation. Keep observations provisional until independent per-source coverage and terminal evidence match, then deliver bounded source evidence to owning query plan. Lost coverage closes sources and refuses ordinary completion; do not broaden credentials, infer global cut or select alternate source automatically.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

A qualified zero-page terminal with exact source scope, cut and coverage can prove empty to the query owner. A dropped connector, absent completion proof or incompatible semantic epoch leaves an unavailable mandatory observation; close the affected cursor and siblings where owned, discard normal result, and do not widen egress or switch source under prior grant. A separate authorized same-cut plan is required before retry.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/23-read-only-federation.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Authorize connector, projected fields and allowed delegated predicate independently for each frozen observation. A connector unable to prove supplied exact filter/predicate behavior may use only a separately approved conservative request and local refinement, not silently transmit more fields. Completed source cover remains an observation-specific proof and cannot confer common-cut assurance or rights to subsequent observations.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified optional read-only federation, entirely outside G1-V in-process/no-network release. Requires separately approved egress and source projection scope, semantic/delegation parity plus independently witnessed per-source terminal coverage; valid local cut does not certify global read. While gated no connector/network action; false empty or approximate partial completion cannot substitute for refused federation.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use injected read-only qualified connector observation capability via existing scoped query/security/resource boundary, not direct remote driver, network authority, foreign optimizer or federation registry publication. Query binds approved source/projection/egress and owns use of returned evidence; connector cannot confer exact or cross-source committed cut. Lost scope or terminal cover refuses completion and cannot widen egress.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Qualified optional source A gives x and verified cover at cut a; B independently qualifies a zero-page terminal at b. Independent per-source oracle returns [x] with per-source consistency—not a global exact label. Replace B terminal with disconnect after A and require incomplete/refused response without broadened egress. Audit approved request fields, source identity/terminal proof, cancellation/closure and authorized delivery disposition.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L71: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L73: Failure decisions R112 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R122 | Review section |
| Observability | L61: Implementation sign-off evidence R103 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1B8D24211CD4E1E45B15-9E73E878F3 | 14 | requirement_group |
| REQ-1B8D24211CD4E1E45B15-53D0C7ED15 | 19 | requirement_group |
| TEST-1B8D24211CD4E1E45B15-2B1D6194EB | 24 | evidence_group |
| TEST-1B8D24211CD4E1E45B15-045C4D0ACB | 61 | evidence_group |
| TEST-1B8D24211CD4E1E45B15-65BCA1FC25 | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R086; L42: Input EgressGrant, FrozenSourceObservation and requested predicate/fields; output verified observed rows plus exact per-source terminal evidence. Verify connector/cut/semantic capability before dispatch, validate each page and completeness role, and apply any required exact local residual. Do not retry with more fields or weaker predicate under old grant; close cursors on failure. Fixture: qualified zero-page terminal proves empty, while same bytes with absent terminal or wrong semantic epoch ca […] | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Require allowlisted endpoint and no unapproved egress; push down only equivalent operations and close resources; existing IDs REQ-1B8D24211CD4E1E45B15-9E73E878F3, REQ-1B8D24211CD4E1E45B15-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: Use injected read-only qualified connector observation capability via existing scoped query/security/resource boundary, not direct remote driver, network authority, foreign optimizer or federation registry publication. Query binds approved source/projection/egress and owns use of returned evidence; connector cannot confer exact or cross-source committed cut. Lost scope or terminal cover refuses completion and cannot widen egress.; existing IDs TEST-1B8D24211CD4E1E45B15-65BCA1FC25 | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R112; L78: A qualified zero-page terminal with exact source scope, cut and coverage can prove empty to the query owner. A dropped connector, absent completion proof or incompatible semantic epoch leaves an unavailable mandatory observation; close the affected cursor and siblings where owned, discard normal result, and do not widen egress or switch source under prior grant. A separate authorized same-cut plan is required before retry. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R132; L102: Qualified optional source A gives x and verified cover at cut a; B independently qualifies a zero-page terminal at b. Independent per-source oracle returns [x] with per-source consistency—not a global exact label. Replace B terminal with disconnect after A and require incomplete/refused response without broadened egress. Audit approved request fields, source identity/terminal proof, cancellation/closure and authorized delivery disposition.; existing IDs TEST-1B8D24211CD4E1E45B15-65BCA1FC25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-1B8D24211CD4E1E45B15-9E73E878F3, REQ-1B8D24211CD4E1E45B15-53D0C7ED15 and existing verification identifiers TEST-1B8D24211CD4E1E45B15-65BCA1FC25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Authorized source handle, projected roles and pinned snapshot policy → read fragment and completeness.

Controlling and related design paths: [query.md](../../../docs/implementation/crates/query.md) · [distributed.contract.md](execution/distributed.contract.md) · [physical_plan.contract.md](physical_plan.contract.md).

### Normative behaviour and paired acceptance

**REQ-1B8D24211CD4E1E45B15-R153-01.** MUST contact only allowlisted source and project only approved fields

**TEST-1B8D24211CD4E1E45B15-R153-01 (NotRun; verifies REQ-1B8D24211CD4E1E45B15-R153-01).** NotRun: Provide an unapproved endpoint and a query requesting approved field; verify no endpoint contact despite valid projection.

**REQ-1B8D24211CD4E1E45B15-R153-02.** MUST refuse complete result when required source cannot attest complete fragment; no implicit cross-source write

**TEST-1B8D24211CD4E1E45B15-R153-02 (NotRun; verifies REQ-1B8D24211CD4E1E45B15-R153-02).** NotRun: Two required sources, second unavailable; verify Incomplete, not single-source successful completion; mutation shape likewise Unsupported.

### Applicability and remaining decisions

Qualified read-only federation only, no endpoint registration or distributed commit.

**Open before D4:** Provider trust, egress and snapshot evidence remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Bind each pushed predicate/projection to source capability and equivalence evidence; remote filter cannot remove local required policy evaluation. Track original requested source coverage separately from received row count. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [247-p087-federated-predicate-pushdown.md](../../../docs/implementation/247-p087-federated-predicate-pushdown.md) · [26-universality-work-packages.md](../../../docs/implementation/26-universality-work-packages.md) · [F62.md](../../../docs/implementation/features/F62.md) · [RUST-CONTRACT-INDEX.md](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

**REQ-1B8D24211CD4E1E45B15-R193-01.** Bind each pushed predicate/projection to source capability and equivalence evidence; remote filter cannot remove local required policy evaluation; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-1B8D24211CD4E1E45B15-R193-01 (NotRun; verifies REQ-1B8D24211CD4E1E45B15-R193-01).** Remote reports 0 rows without complete source coverage; no complete successful federation result. Unknown egress permission results in zero dispatch.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** P087 endpoint/source equivalence, scoped remote read and coverage qualification.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

QUERY-FED1-observation-fixture: Own exact frozen source observation/page-chain validation against complete independent synthetic key inventory and current fixture use mapping. Verify all sources, then strict local scalar predicate/projection, preserve per-source labeling and occurrences. No actual connector/credential/egress or global commitment.

This narrow positive role is a real deterministic private typed operation on an admitted complete synthetic fixture; not mocked EnginePort, actual network, history archive, live source, provider proof, policy grant, clock, receipt or publicly authorized database result. Fixture authority freezes expected identity/type/use context independently of arrived material. Hold original input immutable until complete semantic result or refusal; use original admitted Resource-owned grant, RetainedTicket and ChargedBuffer for exact logical backing, checked host conversions only after extent admission, measured fallible allocation, prepay output/copy/scratch and exact comparison/numeric limb work. No implicit fallback, partial success, provider activation, I/O or secret disclosure. Candidate/result remains fixture-owned and local. Actual implementation, selected build graph and runtime NotRun; live authority independently held.

Controlling exact interface and algorithm is the governing profile above; existing broader runtime gates unchanged.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [247-p087-federated-predicate-pushdown.md](../../../docs/implementation/247-p087-federated-predicate-pushdown.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [361-r053-query-implementation-handoff.md](../../../docs/implementation/361-r053-query-implementation-handoff.md) · [foreign_source.contract.md](../../samueldb-client/src/foreign_source.contract.md) · [310-client-stream-and-telemetry-reconciliation.md](../../../docs/implementation/310-client-stream-and-telemetry-reconciliation.md) · [distributed.contract.md](execution/distributed.contract.md).

**REQ-1B8D24211CD4E1E45B15-R197-01.** This federation MUST produce the exact complete private typed operation result only after independent expected context/input coverage and ownership check.

**TEST-1B8D24211CD4E1E45B15-R197-01 (NotRun; verifies REQ-1B8D24211CD4E1E45B15-R197-01).** A Text values "A","a" under exact predicate picks only "A"; B valid empty terminal represented as verified fixture-empty. Missing B marker, wrong cut or page predecessor refuses. Matching B row adds second equal projected occurrence; per-source cut labels remain distinct. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive exact narrowly scoped private design candidate, not live authority or build evidence.

**Remaining gate:** Owner approval of exact QUERY-FED1-observation-fixture private positive typed fixture role; Actual trusted connector, egress/identity/policy, remote capability/predicate coverage proof, transport/page digest authentication and global/live result release remain held; never claim connector bytes alone prove coverage. Actual source/build/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion crates/samueldb-query/src/federation.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): QUERY-FED1-observation-fixture. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1B8D24211CD4E1E45B15-R198-01.** Preserve exact approved role crates/samueldb-query/src/federation.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1B8D24211CD4E1E45B15-R198-01 (NotRun; verifies REQ-1B8D24211CD4E1E45B15-R198-01).** RV198-APPROVAL: compare exact crates/samueldb-query/src/federation.contract.md membership and scope QUERY-FED1-observation-fixture with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev236 — exact selected fixture source

**REQ-1B8D24211CD4E1E45B15-R236-01.** Complete source-labeled synthetic page chain and exact frozen key inventory, explicit terminal/drained marker, exact replay compares typed values, local predicate and projection preserve independent source observations and cuts including verified empty. Existing actual provider, authorization and release scopes held independently.

**TEST-1B8D24211CD4E1E45B15-R236-01 (NotRun in design; verifies REQ-1B8D24211CD4E1E45B15-R236-01).** Selected local graph and complete positive/negative fixture controls with native work/resource evidence separately recorded; no hosted or live runtime qualification.
