---
document_id: "SDB-DOC-165F4CE905AF5D976A56"
title: "Contract: crates/samueldb-query/src/execution/historical.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 17
package_revision: 250
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/historical.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/historical.contract.md"
implementation_path: "crates/samueldb-query/src/execution/historical.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-165F4CE905AF5D976A56-R153-01","REQ-165F4CE905AF5D976A56-R153-02","REQ-165F4CE905AF5D976A56-R193-01","REQ-165F4CE905AF5D976A56-R197-01","REQ-165F4CE905AF5D976A56-R198-01","REQ-165F4CE905AF5D976A56-R240-01","REQ-165F4CE905AF5D976A56-R241-01","REQ-165F4CE905AF5D976A56-R242-01","REQ-165F4CE905AF5D976A56-R243-01","REQ-165F4CE905AF5D976A56-R244-01","REQ-165F4CE905AF5D976A56-R245-01","REQ-165F4CE905AF5D976A56-R246-01","REQ-165F4CE905AF5D976A56-R247-01","REQ-165F4CE905AF5D976A56-R248-01","REQ-165F4CE905AF5D976A56-R249-01","REQ-165F4CE905AF5D976A56-R250-01"]
test_ids: ["TEST-165F4CE905AF5D976A56-F7A86C685F","TEST-165F4CE905AF5D976A56-5396811B67","TEST-165F4CE905AF5D976A56-0DE88809FB","TEST-165F4CE905AF5D976A56-R153-01","TEST-165F4CE905AF5D976A56-R153-02","TEST-165F4CE905AF5D976A56-R193-01","TEST-165F4CE905AF5D976A56-R197-01","TEST-165F4CE905AF5D976A56-R198-01","TEST-165F4CE905AF5D976A56-R240-01","TEST-165F4CE905AF5D976A56-R241-01","TEST-165F4CE905AF5D976A56-R242-01","TEST-165F4CE905AF5D976A56-R243-01","TEST-165F4CE905AF5D976A56-R244-01","TEST-165F4CE905AF5D976A56-R245-01","TEST-165F4CE905AF5D976A56-R246-01","TEST-165F4CE905AF5D976A56-R247-01","TEST-165F4CE905AF5D976A56-R248-01","TEST-165F4CE905AF5D976A56-R249-01","TEST-165F4CE905AF5D976A56-R250-01"]
referenced_requirement_ids: []
prior_document_sha256: "ab4de2c9adb30b7c25c4b802a2979b4f52a466e8d1e2226702c786fafeecc24d"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3e851d1f29b7dc40b21dac05e2f193e3c948bb4b86343f9aa9314bf4f4619e2c"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-165F4CE905AF5D976A56-0DE88809FB"],"verification":["TEST-165F4CE905AF5D976A56-0DE88809FB"]}}
paired_requirement_tests: [{"requirement":"REQ-165F4CE905AF5D976A56-R153-01","test":"TEST-165F4CE905AF5D976A56-R153-01","status":"NotRun"},{"requirement":"REQ-165F4CE905AF5D976A56-R153-02","test":"TEST-165F4CE905AF5D976A56-R153-02","status":"NotRun"},{"requirement":"REQ-165F4CE905AF5D976A56-R193-01","test":"TEST-165F4CE905AF5D976A56-R193-01","status":"NotRun"},{"requirement":"REQ-165F4CE905AF5D976A56-R197-01","test":"TEST-165F4CE905AF5D976A56-R197-01","status":"NotRun"},{"requirement":"REQ-165F4CE905AF5D976A56-R198-01","test":"TEST-165F4CE905AF5D976A56-R198-01","status":"NotRun"},{"requirement":"REQ-165F4CE905AF5D976A56-R240-01","test":"TEST-165F4CE905AF5D976A56-R240-01","status":"NotRun"},{"requirement":"REQ-165F4CE905AF5D976A56-R241-01","test":"TEST-165F4CE905AF5D976A56-R241-01","status":"NotRun"},{"requirement":"REQ-165F4CE905AF5D976A56-R242-01","test":"TEST-165F4CE905AF5D976A56-R242-01","status":"NotRun"},{"requirement":"REQ-165F4CE905AF5D976A56-R243-01","test":"TEST-165F4CE905AF5D976A56-R243-01","status":"NotRun"},{"requirement":"REQ-165F4CE905AF5D976A56-R244-01","test":"TEST-165F4CE905AF5D976A56-R244-01","status":"NotRun"},{"requirement":"REQ-165F4CE905AF5D976A56-R245-01","test":"TEST-165F4CE905AF5D976A56-R245-01","status":"NotRun"},{"requirement":"REQ-165F4CE905AF5D976A56-R246-01","test":"TEST-165F4CE905AF5D976A56-R246-01","status":"NotRun"},{"requirement":"REQ-165F4CE905AF5D976A56-R247-01","test":"TEST-165F4CE905AF5D976A56-R247-01","status":"NotRun"},{"requirement":"REQ-165F4CE905AF5D976A56-R248-01","test":"TEST-165F4CE905AF5D976A56-R248-01","status":"NotRun"},{"requirement":"REQ-165F4CE905AF5D976A56-R249-01","test":"TEST-165F4CE905AF5D976A56-R249-01","status":"NotRun"},{"requirement":"REQ-165F4CE905AF5D976A56-R250-01","test":"TEST-165F4CE905AF5D976A56-R250-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"T1 verified history source, current policy fence and immutable historical catalog"}
r197_review: {"disposition":"Positive exact narrowly scoped private design candidate, not live authority or build evidence","remaining_gate":"Owner approval of exact QUERY-T1-base-fixture private positive typed fixture role; Actual sealed typed HistorySource, independently verified B1/H1 source/cut/catalog/lease and real current-policy release remain held; physical archive verification must not be mistaken for typed historical execution. Actual source/build/runtime NotRun."}
approved_design_scopes: ["QUERY-T1-base-fixture: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-query/src/execution/historical.rs

**Proposed Safe Rust source; design only.** Owner: query. [SDL-T1 profile](../../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Bind SELECT against a sealed injected read-only history view. Preserve historical catalog/types, current authorization and exact authorized cutoff.

## Acceptance
Unavailable HistorySource, mismatched cursor, rights revocation or budget failure releases pins and returns no rows; no provider/backup runtime dependency.

## Query semantics and completion (R080)

Bind a verified typed historical coordinate; COMMIT and TERMINAL are distinct. A later abort that leaves data unchanged cannot move a pinned COMMIT cut to its later terminal coordinate; missing evidence never substitutes latest.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input AuthorizedHistoryView and typed CutSelector; output single bounded read with evidence for that exact cut. Verify selector scope/coverage before binding historic schema, keep present publication authorization, and release history pins after sealing or refusal. Fixture: a later abort at commit position 2 does not change CommitThrough(2); a typed cursor from another archive cannot silently fall back to latest.

## Paired interface R093 · Q17

[Integration rule Q17](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q17) · [Counterpart](../../../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md).

Q17 consumer of bound temporal target and independent history evidence. Resolve selector against authenticated extent, preserve exact authorized cut and current policy through publication, and release view pins on refusal. Fixture: exact terminal target can distinguish same-data-cut history outcomes; malformed/expired selector never defaults to latest or nearest history.

## Implementation acceptance R094-QUERY-18

[Evidence protocol and card register](../../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A18 exact target vs later abort. Under individually qualified SDL-T1 HistorySource at base 0 with verified commit 2 followed by a terminal abort, request COMMIT 2 and then the typed abort TERMINAL cursor; witness final cuts must be different even if row values equal. Wrong-source cursor refuses prior to evaluation and pin release is verified. No timestamp syntax or writable restore is implied.

## End-to-end schedule R100-Q01-3

[Implementation schedule Q01](../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q01) · [Step 1](../../../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#end-to-end-schedule-r100-q01-1) · [Step 2](../../../../crates/languages/samueldb-language-api/src/surface/temporal.contract.md#end-to-end-schedule-r100-q01-2). Documentary acceptance only; not executed.

Q01 role 3. Under independent qualified read-only history proof resolve COMMIT 2 exactly; later abort with same data frontier does not broaden cutoff. Positive coherent authorized result releases under live gate; control valid-shaped cursor from another archive or missing target coverage refuses, releases attempt pins and never reads latest. Preserve actual bound target/coverage proof and typed failure labels.

## Implementation sign-off evidence R103

[Evidence review rules](../../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For individually qualified SDL-T1, record selected host history, typed target mapping, decoded verified cut, accepted scope and current live release evidence. Independently walk the fixture's commit/abort order and compare CommitThrough(2) to later TERMINAL despite equal row state. Treat output on wrong-archive cursor, guessed cut or revoked rights as signoff blocker; fixture does not qualify writable promotion.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Consume an injected qualified history view with authenticated extent, exact typed target and independent current authorization, not backup/WAL/provider implementations. Bind read schema under captured history cut, stage authorized bounded results privately and deliver through current gate. Missing cut/source/selector proof returns refusal, releases history lease and never retargets to latest, nearest clock point or storage-repair path.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Qualified exact CommitThrough(2) history coverage with live permissions yields only its authorized cut; it neither advances to later same-data abort nor promotes writable state. A terminal cursor from wrong archive or missing authorized extent refuses; release history pin and private results. Retry only after newly qualified exact historical cut and current rights, not nearest/latest selection or unintended restore.

## Master clause reconciliation R120 M09-043

[Pinned master clause M09-043](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L413-L413) · [Reconciliation register](../../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-043). Reviewed-partial; design only, runtime NotRun.

When qualifying historical analysis bind the selected temporal target and archived descriptor roles under one verified HistorySource extent, then acquire current authorization separately from snapshot contents. History does not replay old field-use rights, and identical current and historic projected values cannot satisfy missing historic cover. A pinned historical cut expires when its evidence no longer qualifies, not automatically when newer times exist.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-T1 read-only historical and distinct durable H1 evidence; G1-V volatile in-process retained pins do not imply replay or across-restart history. Require exact host-owned history/target scope, coverage and current authorization witnesses. While gated refuse AS OF operations rather than redirect to current view or enable writable restoration; present in-memory readers keep their ordinary pin semantics only.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Accept a verified authorized read-only history port and typed historical target bound by existing source route; do not add link to backup restore engine, filesystem writer or durable promotion machinery. History owner certifies exact extent and current gate certifies exposure, query only stages read results. Unsupported/missing cut returns typed refusal, never this module promoting a restore or falling back to current data.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Independently qualify first SDL-T1 with known sealed history where commit 2 is followed by a verified abort terminal at same data frontier. Reference terminal walk proves COMMIT 2 and TERMINAL abort bind distinct accepted positions even if returned rows match. Wrong archive token/expired grant yields zero ordinary rows; reviewers retain typed target identity, verified extent and history-pin release plus evidence no writable promotion occurred.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L19: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L69: Dependency and authority boundary R127 | Review section |
| Requirements | L31: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Dependencies | L45: Build prerequisites and handoff R109 | Review section |
| Data model | L13: literal candidate | Review context |
| Interfaces | L15: Implementation handoff R087 | Review section |
| Behaviour | L49: literal candidate | Review context |
| Integration | L15: Implementation handoff R087 | Review section |
| Concurrency | L61: literal candidate | Review context |
| Scalability | L9: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L9: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L51: Failure decisions R113 | Review section |
| Recovery | L51: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L63: Release qualification relevance R123 | Review section |
| Observability | L39: Implementation sign-off evidence R103 | Review section |
| Testing | L8: Acceptance | Review section |
| Acceptance criteria | L8: Acceptance | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-165F4CE905AF5D976A56-F7A86C685F | 8 | evidence_group |
| TEST-165F4CE905AF5D976A56-5396811B67 | 39 | evidence_group |
| TEST-165F4CE905AF5D976A56-0DE88809FB | 75 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L16–21, Implementation handoff R087; L20: Input AuthorizedHistoryView and typed CutSelector; output single bounded read with evidence for that exact cut. Verify selector scope/coverage before binding historic schema, keep present publication authorization, and release history pins after sealing or refusal. Fixture: a later abort at commit position 2 does not change CommitThrough(2); a typed cursor from another archive cannot silently fall back to latest. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L70–75, Dependency and authority boundary R127; L74: Accept a verified authorized read-only history port and typed historical target bound by existing source route; do not add link to backup restore engine, filesystem writer or durable promotion machinery. History owner certifies exact extent and current gate certifies exposure, query only stages read results. Unsupported/missing cut returns typed refusal, never this module promoting a restore or falling back to current data.; existing IDs TEST-165F4CE905AF5D976A56-0DE88809FB | Review applicability and completeness |
| Failure/recovery | L52–57, Failure decisions R113; L56: Qualified exact CommitThrough(2) history coverage with live permissions yields only its authorized cut; it neither advances to later same-data abort nor promotes writable state. A terminal cursor from wrong archive or missing authorized extent refuses; release history pin and private results. Retry only after newly qualified exact historical cut and current rights, not nearest/latest selection or unintended restore. | Review applicability and completeness |
| Acceptance evidence | L76–82, Implementation evidence packet R132; L80: Independently qualify first SDL-T1 with known sealed history where commit 2 is followed by a verified abort terminal at same data frontier. Reference terminal walk proves COMMIT 2 and TERMINAL abort bind distinct accepted positions even if returned rows match. Wrong archive token/expired grant yields zero ordinary rows; reviewers retain typed target identity, verified extent and history-pin release plus evidence no writable promotion occurred.; existing IDs TEST-165F4CE905AF5D976A56-0DE88809FB | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Sealed injected history view with typed coordinate and current scope → private selected historical rows.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [validation.contract.md](../validation.contract.md) · [policy_barrier.contract.md](policy_barrier.contract.md).

### Normative behaviour and paired acceptance

**REQ-165F4CE905AF5D976A56-R153-01.** MUST bind COMMIT and TERMINAL as distinct verified cuts without substituting latest

**TEST-165F4CE905AF5D976A56-R153-01 (NotRun; verifies REQ-165F4CE905AF5D976A56-R153-01).** NotRun: Provide commit c4 then aborted terminal t5; request COMMIT c4 and verify no silent t5/latest substitution.

**REQ-165F4CE905AF5D976A56-R153-02.** MUST enforce current authorization despite historically valid access

**TEST-165F4CE905AF5D976A56-R153-02 (NotRun; verifies REQ-165F4CE905AF5D976A56-R153-02).** NotRun: Historical catalog resolves field but current grant revoked; assert no rows and history pin released.

### Applicability and remaining decisions

Read-only history provider injection, not backup/runtime dependency or historical right revival.

**Open before D4:** Verified historical coordinate and live permission integration remain unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Bind selected sealed cut and historical catalog before query; apply current authorization to historical facts, not past privileges. Hold original evidence through final result fence including empty rows. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [116-sdl-t1-historical-query-profile.md](../../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [424-r093-complete-cross-module-handoff.md](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md).

**REQ-165F4CE905AF5D976A56-R193-01.** Bind selected sealed cut and historical catalog before query; apply current authorization to historical facts, not past privileges; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-165F4CE905AF5D976A56-R193-01 (NotRun; verifies REQ-165F4CE905AF5D976A56-R193-01).** Request historical terminal cursor then swap history incarnation; no rows return even if commit number matches.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** T1 verified history source, current policy fence and immutable historical catalog.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

QUERY-T1-base-fixture: Select only exact independently expected BASE fixture by source/incarnation/cut/catalog identity; bind historical object/fields by original descriptor under separate fixture authorization, verify complete eligible row extent, run exact typed scalar filter/projection and return original fixture cut metadata. No fake cursor, archive proof or live/latest read.

This narrow positive role is a real deterministic private typed operation on an admitted complete synthetic fixture; not mocked EnginePort, actual network, history archive, live source, provider proof, policy grant, clock, receipt or publicly authorized database result. Fixture authority freezes expected identity/type/use context independently of arrived material. Hold original input immutable until complete semantic result or refusal; use original admitted Resource-owned grant, RetainedTicket and ChargedBuffer for exact logical backing, checked host conversions only after extent admission, measured fallible allocation, prepay output/copy/scratch and exact comparison/numeric limb work. No implicit fallback, partial success, provider activation, I/O or secret disclosure. Candidate/result remains fixture-owned and local. Actual implementation, selected build graph and runtime NotRun; live authority independently held.

Controlling exact interface and algorithm is the governing profile above; existing broader runtime gates unchanged.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [117-sdl-t1-authorized-snapshot-binding.md](../../../../docs/implementation/117-sdl-t1-authorized-snapshot-binding.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [lib.contract.md](../lib.contract.md) · [361-r053-query-implementation-handoff.md](../../../../docs/implementation/361-r053-query-implementation-handoff.md) · [116-sdl-t1-historical-query-profile.md](../../../../docs/implementation/116-sdl-t1-historical-query-profile.md) · [95-d1c-h1-exact-target-restore.md](../../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [point_in_time.contract.md](../../../samueldb-backup/src/point_in_time.contract.md).

**REQ-165F4CE905AF5D976A56-R197-01.** This execution/historical MUST produce the exact complete private typed operation result only after independent expected context/input coverage and ownership check.

**TEST-165F4CE905AF5D976A56-R197-01 (NotRun; verifies REQ-165F4CE905AF5D976A56-R197-01).** BASE b1 at cut2 epoch3 R1 values10,20 filtered value20 returns old20, not later same-name R2/value99; mismatch of original descriptor, missing expected key and denied historical identity all refuse. COMMIT/TERMINAL unsupported before view selection. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive exact narrowly scoped private design candidate, not live authority or build evidence.

**Remaining gate:** Owner approval of exact QUERY-T1-base-fixture private positive typed fixture role; Actual sealed typed HistorySource, independently verified B1/H1 source/cut/catalog/lease and real current-policy release remain held; physical archive verification must not be mistaken for typed historical execution. Actual source/build/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion crates/samueldb-query/src/execution/historical.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): QUERY-T1-base-fixture. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-165F4CE905AF5D976A56-R198-01.** Preserve exact approved role crates/samueldb-query/src/execution/historical.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-165F4CE905AF5D976A56-R198-01 (NotRun; verifies REQ-165F4CE905AF5D976A56-R198-01).** RV198-APPROVAL: compare exact crates/samueldb-query/src/execution/historical.contract.md membership and scope QUERY-T1-base-fixture with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev236 — exact selected fixture source

**REQ-165F4CE905AF5D976A56-R236-01.** Exact independently supplied BASE identity and historical descriptor/cut/catalog binding, no COMMIT/TERMINAL or latest fallback; complete original expected row keys, synthetic current permission and scalar equality filter/projection. Existing actual provider, authorization and release scopes held independently.

**TEST-165F4CE905AF5D976A56-R236-01 (NotRun in design; verifies REQ-165F4CE905AF5D976A56-R236-01).** Selected local graph and complete positive/negative fixture controls with native work/resource evidence separately recorded; no hosted or live runtime qualification.


## Revision 240 — Narrow historical point design boundary

**REQ-165F4CE905AF5D976A56-R240-01.** Retain existing query-t1-base-fixture BASE only; no D1C/G1V feature union. Proposed history-commit-point1 exact after-base mode3 single immutable relation ObjectID, one typed key, ordered distinct nonempty field projection, no predicate/order/scan/KV/SDL/SQL. Use proposed static StorageApi HistoryPointPort and original Core/Security current permit. After preauthorization decode actual original historical descriptor via decode_d1c_descriptor, encode key via encode_d1c_key, exact owner point and decode_d1c_row; preserve original typed primary/key and layout, return only projected values. Tombstone/missing map to authorized absent only after complete verified source and presence rights, unavailable/corrupt never absent. Move charged nested values into private result and settle unprojected; Core shared gate final release only. No direct Backup/Recovery/WAL/Encoding/provider graph. Exact design signatures in Temporal master.

**TEST-165F4CE905AF5D976A56-R240-01 (NotRun; verifies REQ-165F4CE905AF5D976A56-R240-01).** Wide Integer key 9007199254740993, arbitrary precision Rational/Decimal, nullable field and selected ordered IDs; wrong primary, malformed trailing bytes, bad descriptor/types, hidden-vs-absent, denied field/key/presence, corrupt later verified scope/unknown drain refuse. Actual current source/release not yet approved.

Controlling proposal: [Temporal master](../../../samueldb-temporal/SAMUELDB-TEMPORAL.md). No actual source/feature/API approval, no runtime qualification or D4; earlier contracts preserved.


## Revision 241 — Private historical typed point projection candidate

**REQ-165F4CE905AF5D976A56-R241-01.** Private D1C typed point projection consumes actual StorageApi HistoricalPointFactFixture, exact current original fixture check, same-attempt lineage and typed key backing, matching independent HistoricalFixtureBinding/object, original descriptor, canonical key encode and full canonical row decode via StorageApi. Distinct nonempty immutable projected IDs checked against exact relation, nested charged fields moved in caller order, unselected and all failure values settled, exact finish only diagnostic completion. ReportedAbsent/tombstone remain detached reported absence, unavailable never absence; no authority, pin, source enrollment, semantic archive proof or final result release. Verify wide key 9007199254740993, exact Decimal/Rational/Text/Bytes/Null and projection order; malformed key/row/truncation, duplicate/empty/unknown projection, foreign sibling grant/key/object, cancel and one-work-unit-short late completion refuse with cleanup. Preserve original BASE exposure and test semantics.

**TEST-165F4CE905AF5D976A56-R241-01 (NotRun; verifies REQ-165F4CE905AF5D976A56-R241-01).** Exact selected native isolated graph, independent typed value oracles, refusal and measured original lineage/candidate settlement. Local actual evidence separately registered; ordinary G1V BASE and default-off regressions. No historical execution/publication/production qualification.

### Rev241 owner decision and restored local candidate

On 23 December 2026 the owner approved isolated historical query candidate and internal edges. Only the necessary optional Query-to-StorageAPI internal edge is introduced; no direct Core dependency or external package. The lock has exactly a single existing StorageAPI name added to Query. No production authorization, public result release, writable recovery, deployment, hosted CI or encryption activated. Earlier proposed-edge statements remain historical and are superseded only for the test-private local projection scope. Restored from the exact Rev240 baseline after interrupted working-disk reset, independently reverified before handoff.


## Revision 242 — Detached actual owner bound historical point composition

**REQ-165F4CE905AF5D976A56-R242-01.** Preserve private selected historical point kernel and existing graph, no new public Query export, Core edge, Backup/Recovery/WAL/Native dependency or workspace target. Actual Backup `TypedH1Selection::observe_point_fixture` under its separate archive-history-point-fixture selector derives exact descriptor and point from the retained selected source, verifies original B1+H1 footers/selected commit/catalog/object/key and same-attempt lineage, and returns borrowed StorageApi `HistoricalPointFactFixture`. The existing private `project_bound_fixture` consumes that same fact, independently compares expected binding/object and requested typed key and projection, retains only selected typed fields and completes the exact original diagnostic fixture. Source-derived ReportedAbsent and Tombstone remain detached fixture observations, not publicly authorized absence. The linked verification-only host is an independently composed scratch unit, compiling the exact existing Query historical.rs with one nested diagnostic test attachment and no visibility alterations; do not register its direct owner dependencies or infer production Query graph qualification from it. All ordinary historical point authority still requires explicitly approved static host binding and genuine Core/Security release/policy provenance. Core d1c-historical-release-fixture and Security historical-point-policy-fixture are separate test-private cells, not exported source/authorization tokens. Backup exact typed archive selection protects detached source provenance but cannot mint current policy, acquired lease or release witness. StorageApi fixture completion is inert local typestate, not provider drain or Core witness. No conversion by copied cut/label/digest equality, no result publication.

**TEST-165F4CE905AF5D976A56-R242-01 (NotRun in design; verifies REQ-165F4CE905AF5D976A56-R242-01).** Independently frozen linked genesis B1/H1 typed fixture exact CommitThrough F1 reports missing row; F3 projects price 12.3 and exact Integer key 9007199254740993, F4 price 12.5, F5 tombstone reports absence, F6 restores price 12.3. Verify explicit projection order, exact wide key, requested field set, diagnostic completion and zero retained ledger after known cleanup. Refuse same-frontier Abort and Allocation selectors (including actual selected structural/typed cut), wrong expected extent or commit, wrong independently bound Query source or key, invalid projected field and KV shape. Preserve full-history invalid-old-row/original-digest and cancellation/foreign scope refusals. Actual selected scratch observations indexed separately: no new owner graph, genuine source pin, current Security/ Core publication or runtime qualification.

References: [Backup restore](../../../samueldb-backup/src/restore.contract.md) · [StorageApi engine](../../../samueldb-storage-api/src/engine.contract.md) · [Core lifecycle](../../../samueldb-core/src/lifecycle.contract.md) · [Security authorization](../../../samueldb-security/src/authorization.contract.md). Prior scope unchanged.


## Revision 243 — Concrete static local diagnostic composition

**REQ-165F4CE905AF5D976A56-R243-01.** The reviewed static verification host MUST use the actual adopted D1C Core Registry lease registration and original move-only policy/source slots. Security binds the original DurablePrincipal and exact fixture policy, authorizes the registered immutable source/point/key/ordered projection before any protected source lookup, and revalidates on that same attempt. Backup binds `TypedH1Selection::bind_history_fixture_source` with the moved source slot and current permit; `observe_point` requires the same original attempt and permission; the private Query `project_bound_fixture` consumes the exact original StorageApi fact and returns private typed pending fields plus neutral completion. `complete_point` requires exact source origin and current permit; same-label unbound completion and repeated observation MUST refuse. Query MUST settle the original key and nested typed pending fields, including on cancellation before completion. The scratch diagnostic gate accepts only an original-lineage charged marker after independent typed oracle and settlement; it does not transfer row data or constitute live result authority. Core `prepare_diagnostic` and `finish` exercise counted custody and final current source/policy gate; `settle` remains explicit. The fixture disposition is diagnostic only; no raw result or production drain witness. No Query runtime API or new Query graph edge: the independent scratch host compiles the unchanged private kernel with a nested verification-only attachment and actual owner fixture features. Existing ordinary G1-V/BASE and private D1C graph remain unchanged.

**TEST-165F4CE905AF5D976A56-R243-01 (NotRun in design; verifies REQ-165F4CE905AF5D976A56-R243-01).** Execute retained actual typed H1 CommitThrough F3 with the literal independent exact ordered projection of price 12.3 and Integer 9007199254740993. Verify original policy precheck success and missing-field refusal before calling the source, repeat observe denial, same-label unbound neutral completion refusal followed by successfully completing the actual origin, cancellation before source completion, revocation after Core prepare, source invalidation after Core prepare, known disposition and explicit grant settlement. Compare exact values using the private original kernel, not the diagnostic marker. Retain prior F1/F3/F4/F5/F6 and corruption controls and final zero-held Resource ledger. Local actual tests recorded separately; no hosted, production, public history, actual durable source installation or ordinary row gate release qualified.


## Revision 244 — Nonempty reopened typed historical point diagnostic composition

**REQ-165F4CE905AF5D976A56-R244-01.** The selected nonempty source fixture MUST retain the exact native reopened B1 proof and H1 suffix selection, not a caller's replacement by equal bytes or labels. The same static Core counted attempt and one-shot current Security authority must authorize source/key/presence and each projected field before the selected Backup lease binds or observes. `TypedNonemptyH1Selection::bind_history_fixture_source` returns `NonemptyHistoryFixtureSourceLease`; its fact carries the original source marker and same attempt; the unchanged private Query `project_bound_fixture` consumes the fact, and complete_point verifies original marker and exact current source/policy. Same-content alternate selected proof may be independently verified but its detached neutral completion cannot settle this original lease, including under the same lineage or a foreign sibling grant. Repeated observation fails. Only the exact original completion can discharge the counted source work. If observed data is discarded or completion otherwise remains unknown, retain/fence original source work and registration, never fabricate drain or release. After known complete source, final revocation, invalidation or cancellation can refuse and settle diagnostic custody under Core. The verification-only marker follows exact typed oracle and private nested-value settlement; no actual row result crosses Core. No product Query Rust or dependency change.

**TEST-165F4CE905AF5D976A56-R244-01 (NotRun in design; verifies REQ-165F4CE905AF5D976A56-R244-01).** Actual native reopened B1 F6/E2/H4 with nonempty relation/KV and WAL8 sealed H1 suffix; exact CommitThrough F7/E2/H4 projects ordered fields price 12.5 and wide Integer primary 9007199254740993. Under original current Security/Source/Core registration, refuse unauthorized field before owner lookup, duplicate successful permission issuance, repeated observation, separately verified same-content alternate neutral completion and its foreign-lineage variant. Exact origin completion remains valid. Gate diagnostic marker only: successful qualified fixture disposition; policy revoked, source invalidated and canceled after prepare each refused after known source completion; explicit original cleanup and zero remaining ledger. Preserve prior corruption/missing member and full suffix verification. Unknown observed-source debt must fence and remain counted; separate owner fixture verifies loss path, not a successful Query drain. Local source-linked host evidence recorded separately from the repository graph, hosted runtime or live authorization.


## Revision 245 — Actual local Native drain before diagnostic marker gate

**REQ-165F4CE905AF5D976A56-R245-01.** In the reviewed verification-only static host, retain exact Core counted original registration and provider work token, the original Resource `DiagnosticDrainCharge`, and exact original Native `NativeReadDrainIdentity`. Current Security precheck precedes source lookup; the original nonempty Backup selected lease observes and completes the unchanged private Query typed point. Settle actual projected values and typed key privately; prepare only a one-byte diagnostic marker, not actual row data. Register provider work before actual source acquisition; `HistoryFixturePrepared` may exist with pending provider work but MUST NOT finish or settle while pending. After preparation, `NonemptyHistoryFixtureSourceLease::recheck_completed_source` and `HistoricalPointFixtureAuthority::recheck_current_owner` recheck the exact prepared source/custody and original current permission; observed mutation/invalidation/revocation/cancellation must refuse. Once all source/selection/archive borrows end, consume exact `ReopenInspection::finish_read_checked_with_charge` through Native and Platform, independently verify the concrete opaque drain result matches the exact original identity and not an equal-content duplicate, then forward only exact original Resource settlement to `HistoryFixtureProviderWork::finish_local`. Core disposition remains diagnostic only; Resource settlement is not an OS or production provider-drain proof. Failure consumes the actual Native inspection, but no success evidence, no marker transfer and unresolved original provider work/ledger fencing. Confirm zero held resources only on known settlement. Current-policy check and physical unlock before diagnostic transfer do not supply an atomically retained production source/policy pin. No public row transfer, new Query graph edge or product source change.

**TEST-165F4CE905AF5D976A56-R245-01 (NotRun in design; verifies REQ-165F4CE905AF5D976A56-R245-01).** Five distinct local source-linked scenarios over actual Native reopened nonempty F6/E2/H4 and sealed H1 F7/E2/H4. Verify exact price 12.5 and Integer 9007199254740993 ordered projection, original positive checked Native member/fence disposal and exact Resource/identity marker; same-content duplicate captured Native identity cannot match result. Mutated CURRENT.B after preparation must fail final source recheck and actual Native checked drain, refuse original prepared marker and counted settlement and fence original ledger; never assert zero on unknown. Original durable-policy revocation, explicit source invalidation and cancellation after preparation each require actual Native checked drain + exact Resource settlement followed by Core diagnostic refusal and zero held resources. Prior eight local tests remain. These local results are separately registered, not production historical result or hosted runtime qualification.


## Revision 246 — Original exclusive Native retention through terminal diagnostic

**REQ-165F4CE905AF5D976A56-R246-01.** The selected static verification host MUST separately register original counted provider and retention work before source observation. After exact prior nonempty Backup source/point completion and private typed Query field settlement, prepare only the diagnostic marker, not row data. After all source/selection/member borrows end, consume the exact original Native observation with `drain_members_retaining_read` using original opaque Native identity and distinct original provider/retention Resource charges. Provider accounting marker settles only provider work; retain the concrete original exclusive Platform fence and exact live retention charge through the terminal Core gate. Independently recheck actual retained identity and exact current grant; equal-content duplicate identity and sibling grant MUST refuse. The chosen host verifies actual independent file-lock contender cannot acquire before the terminal diagnostic decision or after terminal while retention remains held. `finish_retained(&retention_work, native_retained.retention_charge(), g)` requires still-live exact original charge and counted provider completion; same-attempt alternate live charge cannot substitute, unknown debt fences and never yields terminal release. Only exact terminal `postterminal_release` permit may consume actual retained Native fence, verify original Native drained receipt, settle original retention marker, then finish original counted registration. Independent contender and successor root can acquire only after that known release. Actual read member disposal cannot itself release retention. Revoke/current ordinary policy observation, source invalidation, cancellation and close before terminal MUST refuse diagnostic transfer yet permit known postterminal owner cleanup. Mutation before member drain cannot produce a positive drain, marker or ordinary result. Local lock enforces cooperative writers only; it does not qualify production immutable source retention, arbitrary hostile writer exclusion, atomic live policy or public result transfer. No Query Rust or product graph changes.

**TEST-165F4CE905AF5D976A56-R246-01 (NotRun in design; verifies REQ-165F4CE905AF5D976A56-R246-01).** Actual nonempty Native F6/E2/H4 with sealed H1 F7/E2/H4, exact price 12.5 and Integer 9007199254740993 private ordered projection. Dispose members while original local lock remains held; deny contender before gate, after terminal before release; verify exact Native/Resource original, contender acquisition and successor actual root acquisition only after postterminal release. Test old duplicate identity and sibling grant rejection, altered CURRENT.B before drain fences, live policy revoke, explicit source invalidation, cancel and close winner refuse without ordinary transfer; known cleanup and zero ledger. Same-attempt sibling live charge cannot substitute through terminal gate and original unknown debt remains fenced. Preserve prior private Query and Native archive regressions. Local evidence separately registered, no production result or hosted CI qualification.

### Next nonduplicative Query scope (review proposal)

The next independent historical-comparison kernel should reuse this existing `historical.rs` owner, not create Temporal source roles. TMP-020/TMP-023/TMP-037 first narrow cell compares two exact independently selected committed relation point facts for one immutable object, canonical primary key and identical declared field IDs/domain/null policy. Require both original point-source, key-use, presence and field rights and independently retained source/attempt completion; absence, tombstone, unavailable and schema mismatch stay distinct. Do not equate raw row bytes, compare latest fallback, invent dynamic type descriptors or infer authority from equal labels. Types `equal_retained_durable_value` already owns exact equality under a real `DurableTypeDescriptor` and same ledger; the private current `D1cDescriptorView` is neutral borrowed wire metadata, not such a descriptor. A reviewed typed owner binding and dual-source original lease/one final gate plan are prerequisites before comparison can leave a scratch fixture. Cases: exact same/different Decimal 12.3 vs 12.5 and wide Integer key, Null vs value, differing descriptor creation/type, wrong cut, absent vs unavailable, partial second source/current policy/cleanup failure. No scan, historical SQL/SDL, valid-time, cross-model, public comparison or new role admitted here.


## Revision 247 — Exact dual-cut private comparison fixture

**REQ-165F4CE905AF5D976A56-R247-01.** `compare_bound_fixture` accepts two independently current exact original neutral point facts, independently expected same store/source/extent/base, strictly increasing committed cuts, same immutable object, byte-identical canonical original descriptor and key and descriptor creation, same distinct nonempty ordered projection and two exact Types-owned descriptors per field. Require original Security comparison-pair precheck before any concrete source lookup, and original lease on each side; private kernel validates structural/canonical/lineage only, not authorization. Live/live only, absent/tombstone/unavailable or incompatible metadata refuse. Existing Types owner equality compares all projected fields without short circuit; settle both private typed projections even on comparison failure, settle left if right fails. Return private Boolean and two original neutral completions only; each actual original lease MUST complete separately. No public equality/disclosure authority. The actual source-linked genesis archive host verifies two original separately counted registrations, current permits, original F3/F4/F6 selections, and local source settlement without any diagnostic transfer. Separately scoped Core paired diagnostic gate is not this test: actual simultaneous dual retained physical provider obligations and common paired final transfer still require integrated proof.

**TEST-165F4CE905AF5D976A56-R247-01 (NotRun in design; verifies REQ-165F4CE905AF5D976A56-R247-01).** Actual F3/F4 changed (price 12.3 to 12.5), F3/F6 exact equal (price 12.3 restored), exact wide Integer key 9007199254740993, price nullable true as canonical declaration. Reversed cuts, wrong current grant, wrong expected cut, wrong declared field role refuse; both original source completions and zero ledger on known local cleanup. No sequential or synthetic physical pair publication. Verify actual external-linked host and ordinary private point regressions; full dual Native-retained transfer remains held.


## Revision 248 — Actual dual physically enrolled historical source comparison diagnostic

**REQ-165F4CE905AF5D976A56-R248-01.** The isolated static host MUST register two independently counted earlier/later roles under the one original Core comparison gate, not two sequential terminal transfers. Current Security independently authorizes both actual original roles and prechecks the exact common logical source/store/extent/base, object, key and ordered projection before protected lookup. Two actual distinct Native genesis fixture roots independently reopen and compare exact B1 members against the independent B1 footer/cut; each enrolls the exact fixed-name immutable physical H1 fixture archive under its original exclusive fence, validates independently pinned whole-byte digest, and borrows only that original retained H1 member for separately verified structural and semantic replay. Native H1 enrollment is not a real archive discovery/production source registration or WAL publication; equal bytes do not substitute original physical identity, membership or custody. Capture original Native identities only after exact H1 enrollment. The existing private Query `compare_bound_fixture` compares same descriptor creation and canonical bytes, exact key and ordered fields under both original typed field descriptors and grants. Complete both exact original source-origin observations, settle actual key and projected values privately, prepare only diagnostic markers (no row/ordinary comparison disclosure). Recheck both exact prepared sources and issued permissions, and both original physical B1/H1 sources; release all archive/selection borrows before independent Native member drain while retaining each actual original cooperative exclusive fence and its live charge. Provider markers settle only original provider work. Before one atomic terminal pair `finish`, independently recheck both retained original identities and live charges; foreign other-root identity cannot qualify either. Both independent real contender locks must remain blocked through terminal; only each original postterminal permit can release that actual retained fence/charge. Releasing left must not unlock right. Independently match each Native drained receipt and exact retention marker, then settle both counted registrations. Verify actual successor reacquisition on each physical root. Any altered CURRENT or enrolled H1 member after preparation must fail actual Native recheck/drain, withhold paired transfer and fence both original obligations; do not infer successful cleanup from a failed observation. Right revoke, left cancel or close winner cause single paired diagnostic refusal and known independent terminal cleanup. No production source enrollment, arbitrary hostile writer exclusion, production joint release/current-policy linearization, or ordinary result transfer. Product Query and Types source and dependency graph unchanged.

**TEST-165F4CE905AF5D976A56-R248-01 (NotRun in design; verifies REQ-165F4CE905AF5D976A56-R248-01).** Actual same common native genesis B1 logical source, independently created physical H1 members of exact pinned 3838 bytes; independently select F3/F4 (Decimal price changed 12.3 to 12.5) and F3/F6 (equal price 12.3), same ordered projection and wide exact primary key 9007199254740993. Actual two separate physical root identities, original independently current Security permissions and exact private typed comparison, two original completed neutral receipts, one paired terminal diagnostic. Test foreign opposite-root native identity, both actual lock contenders blocked before and after terminal, releasing left alone keeps right blocked, each exact Native postterminal receipt/Resource charge and successor root reacquisition. Right revoke, left cancel and close choose paired refusal with zero remaining ledger on known cleanup. Actual right CURRENT.A mutation and same-length enrolled physical H1 byte mutation after prepare fail Native drain, withhold pair transfer and fence original ledger. Prior private point/malformed history/descriptor controls preserved; no production data or hosted CI qualification.


## Revision 249 — Authorized local one-Boolean comparison output after dual cleanup

**REQ-165F4CE905AF5D976A56-R249-01.** Use the existing actual dual physically retained B1/H1 source fixture and paired Core gate. One exact original derived-disclosure slot must enroll while both roles Registered, before either begins; Security explicit independently scoped equality-only right and both original current point permits, same exact logical source/extent/base, cuts, key, field order and identity, before any protected provider lookup. `PendingComparisonAnswer::reserve` charges one byte each MemoryBytes, RetainedBytes and OutputBytes from exact original earlier grant, checks both distinct root lineages. `record` consumes private actual `ComparisonObservation`, retains computed Boolean (never caller-provided expected value), returns only original neutral completions. No preterminal result accessor. Bind original charged answer backing and exact current roots with Security `bind_answer_buffer`; both original prepared roles checked by same original Security comparison permission, then single Core `finish_disclosure` produces opaque successful terminal marker only, never data. Core gate disposition is not actual buffer movement; reviewed local host verifies both original Native postterminal release permits, exact Resource/identity receipts, independent actual lock release/reacquisition and both original counted registrations settled. Only then Query `release_after_known_cleanup` validates original buffer custody and consumes exact Security terminal acceptance to move one charged Boolean buffer to local fixture consumer; result-first marker does not imply production authority. Sibling buffer, omitted current check, absent equality right, revoke/cancel/close, unknown physical drain or cleanup failure withhold any Boolean. Explicit known refusal disposes original charge; uncertain abandonment Drop fences original ledger/retains answer charge, never infers cleanup. No rows/raw keys/schema/receipt, no ordinary production API, no atomic ordinary shared policy/physical retention qualification.

**TEST-165F4CE905AF5D976A56-R249-01 (NotRun in design; verifies REQ-165F4CE905AF5D976A56-R249-01).** Actual F3/F4 computed false and F3/F6 computed true from independent retained H1 selections, only read after both exact physical postterminal releases+original registrations settlement. Test no equality right before provider, derived-right revoke, omitted final Security owner check and genuine marker cannot disclose, sibling same-lineage buffer substitution, prior right revoke/cancel/close, actual CURRENT/H1 mutations fence without result. Output-byte exhausted before allocation, one exact output byte charged, abandoned answer fences. Private import compile-negative and known zero ledger after output consumer settles. No ordinary public transfer.


## R250 Single original retained live point output (test-private only)

**REQ-165F4CE905AF5D976A56-R250-01.** Preauthorize exact current original Security source, key, presence and ordered fields before source observation. Reserve a caller-admitted nonzero OutputBytes ceiling from the exact original root before provider work, leaving independent provider budget in the original grant. Consume the exact owner-bound typed live projection and original source completion; no absence/tombstone answer in this cell. Checked local output representation extent is projected field count times native size_of(D1cDecodedField) plus actual nested Integer limbs, Decimal coefficient/exponent limbs, Rational numerator/denominator limbs, Text and Bytes logical backing lengths; Null/Boolean have no nested allocation. Checked arithmetic and selected field identity and original nested attempt lineage, no unselected row bytes, wire-size or semantic cap claim. Split exact measured output charge from prepaid ceiling and settle excess, retain exact projected vector and nested original backing. Bind opaque exact projection buffer custody to original one-shot Security authority; complete actual source and exact current prepared check, retained physical source recheck and exact member disposal, one Core retained disclosure terminal with original Security slot and Native live retention charge. Marker alone contains no row. Independently release original Native exclusive lock through exact postterminal permit and actual Resource marker. Consume Security terminal into opaque accepted projection with no field accessor, because Security/marker borrow original registration; drop original authority and settle counted original registration before static host converts accepted projection to result. Only then local fixture reads ordered exact selected fields; caller explicitly releases all nested values, outer vector and output charge. Known local record refusal (including tombstone or insufficient precharged output extent) explicitly disposes original ceiling/fields and preserves exact neutral completion separately from the local answer error; actual host completes original source, records non-disclosing terminal refusal, then settles exact retained provider and registration. Uncertain drop fences nested and outer charges. No public row, ordinary source-policy registration, ordinary authority co-revocation, decoder wire output or production result claim.

**TEST-165F4CE905AF5D976A56-R250-01 (NotRun; verifies REQ-165F4CE905AF5D976A56-R250-01).** Actual independently pinned physical B1/H1 F3 and F4 live relation, exact ordered Decimal 12.3/12.5 and Integer 9007199254740993; neither field inspected before terminal and cleanup. Check output ceiling admission, foreign lineage, retained lock through terminal, exact projected fields after cleanup, zero ledger; omitted current check produces no disclosure marker, revocation and cancellation produce no projected output, altered actual enrolled H1 member fences without output. Actual F5 tombstone and insufficient output extent must complete original source, decline any output marker, and achieve known physical/registration cleanup. Broader absent/tombstone result held. Actual selected source and host evidence tracked separately.
