---
document_id: "SDB-DOC-AF9BCB3AFD953B64D5AB"
title: "SDL-STREAM1 exact change evidence and membership transitions"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 4
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/125-sdl-stream1-change-semantics"
contract_level: 3
design_path: "docs/implementation/125-sdl-stream1-change-semantics.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-AF9BCB3AFD953B64D5AB-R195-01","REQ-AF9BCB3AFD953B64D5AB-R196-01"]
test_ids: ["TEST-AF9BCB3AFD953B64D5AB-R195-01","TEST-AF9BCB3AFD953B64D5AB-R196-01"]
referenced_requirement_ids: []
prior_document_sha256: "fcb6968eb2d34dc7712825324859e5578dfa9a04a247a5832a3fd72a6de13011"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e27eb86e531a50d4e37da242695f01123f34e851cfc8c71847c49f94ba050a24"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-AF9BCB3AFD953B64D5AB-R195-01","test":"TEST-AF9BCB3AFD953B64D5AB-R195-01","status":"NotRun"},{"requirement":"REQ-AF9BCB3AFD953B64D5AB-R196-01","test":"TEST-AF9BCB3AFD953B64D5AB-R196-01","status":"NotRun"}]
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-STREAM1-transition-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
---

# SDL-STREAM1 exact change evidence and membership transitions

**Revision 058:** [Scoped design refinement](391-r058-subscription-depth-contract.md); applies only to the named candidate profiles.

**Design only.** Project committed logical row effects, not WAL frames. The [transaction coordinator](../../crates/samueldb-transaction/src/commit.contract.md) is authoritative for terminal decisions; [CDC](../../crates/samueldb-cdc/src/change_feed.contract.md) verifies and exposes scoped committed effects; SDL evaluates the authorized filter and projection. A file sequence, read of current data, abort receipt, client timeout or in-flight mutation does not prove a change exists.

## Derive eligible changes

1. Use a verified, coherent source lineage and committed transaction batches in logical commit position order; one writer in this first profile. Resolve the exact old live version visible before the transaction and final post-commit row for each affected key. Input records must be same object/tenant/descriptor scope. A real insert/delete sentinel is distinct from Null fields and from missing required image evidence. The preceding MVCC version or an equivalent independently verified typed snapshot evidence must be pinned; if an update/delete lacks required preimage, no guessed event.
2. Coalesce logical mutations to **one original-before/final-after event per canonical key per committed transaction** according to D1C. Intermediate writes and unpublished staged overlays are not visible in CDC. Record checked source order and required coverage; key iteration within a transaction follows D1C deterministic canonical key order for the single admitted object, not host map iteration. Nonmatch does not generate a synthetic abort, row or commit.
3. Evaluate the exact typed WHERE against each authorized present image under the pinned descriptor and parameter scope. Only TRUE is a member; FALSE and UNKNOWN are not. An absent image is nonmember, not a NULL row. NULL in a present row follows SDL-0 three-valued comparison; malformed/damaged data is failure, not a nonmember.
4. Emit transitions below, with operation state and authorized result images. Audit/evidence relating to raw input stays in authorized internal scopes. Split before/after image types from stored row nullability.

| Before membership | After membership | Public event | Images |
|---|---|---|---|
| false | false | none | no projection, heartbeat payload or hidden count |
| false | true | Enter | authorized projected after only |
| true | false | Exit | authorized projected before only |
| true | true | Update | authorized projected before and after, even when projected fields are byte-identical |

Exit means **no longer matches**, not necessarily deleted; Enter can be a new row or an existing row newly matching. Do not add a field that discloses operation class or nonmember image unless a separately authorized profile explicitly supports it. A denied/out-of-scope row is not secretly classified as before=false/after=false if doing so fabricates transitions: compare only the authoritative authorized view, and refuse configurations which cannot safely establish admissible semantics. Data batches include only matched events; no unfiltered row counts, raw WAL positions, hidden keys or old value metadata. Where granted, ordering/evidence handles remain opaque; visibility metadata that can leak unrelated activity needs separate authorization. No claim of side-channel resistance from omitting fields alone.

Each emitted unit is one complete authorized transaction batch of transitions. A failure before the batch is publication-eligible reveals no subset of that batch; previously delivered, authorized batches are not retracted. An empty verified batch advances **internal** scan coverage without emitting a public batch/ack receipt. A schema epoch or current policy change invalidates the lease conservatively in this profile; no producer silently rebinding filters, applying archived policy, or emitting mixed-generation values.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L21: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L12: literal candidate | Review context |
| Integration | L23: literal candidate | Review context |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L10: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L5: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | L1: SDL-STREAM1 exact change evidence and membership transitions | Review section |
| Testing | L1: SDL-STREAM1 exact change evidence and membership transitions | Review section |
| Acceptance criteria | L1: SDL-STREAM1 exact change evidence and membership transitions | Review section |
| Traceability | L9: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 195 — Candidate design closure

### Proposed CDC-FRONTIER0: Pure committed row-membership projection, private/public frontier and conservative pin/slot-reference classification
Inert fixture row image = Missing, Absent or Present {authorized view scalar i64, predicate Truth True/False/Unknown}; same immutable scope, object, definition D32, commit position. Present value is already projected authorized scalar fixture, not raw private field or actual SDL evaluation. Require exact scope and affirmative committed, complete pre/post image, filter-use and projection fixture markers before evaluation. Any missing/denied image yields Gap/Refused, never fabricated nonmember. Absent false membership; Present member iff Truth=True. Truth table false/false None, false/true Enter(after), true/false Exit(before), true/true Update(before,after) even if identical projected values. Only authorized scalar copies, no raw hidden counts, operation class, real event envelope or WAL. Batch reference accepts borrowed strictly key-ordered unique row-image pairs for same commit with complete qualified source/order marker. Validate all and compute count of visible transitions then return explicitly requested nth visible event by same deterministic scan after complete validation (or None when absent after complete scan), not a partial batch emission or external count disclosure. Count only fixture authorized transitions, check count and index, no hidden input length exposed as result. Current policy/definition mismatch refuses entire candidate even after valid prefix.
Private coverage cursor = acknowledged position + private scanned position, optional latest visible candidate with exact BatchID D32 and whole eligible span evidence marker, scope/lease. Advance private scan only on exact expected predecessor, complete committed nonmatch or authorized visible batch; missing input stops as Gap unchanged. ACK candidate requires exact matching outstanding whole visible batch receipt under current fixture lease, and independent complete span marker from previous acknowledged position to candidate position. No public acknowledgment on nonmatch or inferred numerical gaps. A repeated matching current ACK remains existing; stale/wrong lease refuses. Actual progress publication independent.
Retention reference computes min required (inclusive pinned earliest needed frontier) across borrowed exact scoped active leases and independent backup/recovery pins, identities sorted unique; expiry from explicitly supplied current monotone fixture tick not ambient clock, only CDC-owned expired lease may be excluded; other owner's pin remains regardless of CDC expiration unless separately supplied retirement proof. Replacement active lease must be admitted under fixture bound before old release candidate. Return conservative floor or no pins as observation, never actual compaction permission.
C1 slot-reference classification uses inert decoded field descriptors not file bytes; validate expected same store/tenant/subscription/definition/base/epochs under equal fixture marks, slot parity, generations and exact status. Inputs presence/validity per parity plus independently known acknowledged generation and current qualified custody/coverage markers. Genesis single valid active base g0 only with affirmative absent-other-slot and known enrollment fixture marker; later normal pair both valid consecutive g−1,g with latest parity; retired older→active newer invalid; retire latest must preserve old exact cutoff. Latest missing valid coverage or known generation greater than highest excludes ordinary resume; never fall back. If only one non-genesis record, this cell conservatively returns NeedsEvidence (provider-specific prior-authority recovery held). Return candidate most-recent slot descriptor only, not authoritative winning slot, real C1 ACK, source retention or durable progress. Resource grant and all input list work checked; all routines no allocations, O(n) list scan or O(1) fixed scalar.

### Selected roles and dependency closure
The proposed selector cdc-frontier0-reference is default off; exact selected cdc roles: lib.rs, change_record.rs, change_feed.rs, cursor.rs, retention.rs, durable_checkpoint.rs. Normal direct edges cdc→Resource and cdc→Error, both existing g1-v selectors defaults off; Resource→Error, Error→none. Full inherited Resource roles accounting, admission, backpressure, budget, estimate, lib, reservation, usage (not priority); Error roles diagnostic, error, error_category, error_code, error_context, lib, result. Exact closure 21 roles; no new path, external, dev/build/proc-macro dependency or executable target. Native x86_64-unknown-linux-gnu, edition2021 resolver2, Rust/Cargo1.97.1 proposed independently of installed build. No broad g1-v feature union, owner-qualified live attempt RequestGrant reborrow for each inspected sequence; no payload/provider callbacks, no allocation in reducer itself, caller retains original admitted backing. Charge one checked logical work step before each list length/element access and each comparison, and before output candidate creation; exhaustion propagates ResourceExhausted with no success even if a preceding prefix qualifies. Counters/positions checked; pinned immutable input references and fixed scalar output, no dynamic growth. Owner admission/cancellation checked on grant before observation; no new Resource authority. Native Error identities only for actual Resource/validation failure, domain-local fixture statuses are not new public error codes. Separately record actual selected unit graph and P-SAFE/runtime evidence; all NotRun.

### Independent fixture acceptance
CF0-01 before absent, after True 9 → Enter(9); True8→False9 Exit(8); True7→True7 Update(7,7); Unknown→False None; missing preimage Gap; denied filter-use refusal. CF0-02 rows [nonmatch, visible Enter(9), visible Update(7,7)], complete ordered batch gives two authorized transitions, nth1 Update; damaged last image → no candidate even for nth0. CF0-03 ACK40, nonmatches to42, visible B43; no public advance until exact current receipt+span; stale receipt or uncovered 41/42 Gap/no advance. CF0-04 CDC lease floor30 expires but backup floor22 remains min22. Failed B replacement does not release A. CF0-05 genesis g0/A active with proved absence B, matching scope/custody -> candidate; consecutive g6/A,g7/B valid coverage -> candidate B; latest missing H1, known g8 or retired g6→active g7 -> Gap/Conflict, not fallback; g6 single non-genesis NeedsEvidence.

No authority is transferred by this model. A positive fixture output is a deterministic expected observation or candidate transition; actual owner permission, custody, publication or proof must be independently acquired in the broader profile, not constructed from supplied booleans or hashes. Applicability limited to this selected fixture graph. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [cdc.md](crates/cdc.md) · [Cargo.toml.contract.md](../../crates/samueldb-cdc/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-cdc/src/lib.contract.md) · [change_record.contract.md](../../crates/samueldb-cdc/src/change_record.contract.md) · [change_feed.contract.md](../../crates/samueldb-cdc/src/change_feed.contract.md) · [cursor.contract.md](../../crates/samueldb-cdc/src/cursor.contract.md) · [retention.contract.md](../../crates/samueldb-cdc/src/retention.contract.md) · [durable_checkpoint.contract.md](../../crates/samueldb-cdc/src/durable_checkpoint.contract.md) · [128-sdl-stream2-restart-resume.md](128-sdl-stream2-restart-resume.md) · [129-c1-checkpoint-format-and-publication.md](129-c1-checkpoint-format-and-publication.md) · [130-stream2-retention-and-recovery.md](130-stream2-retention-and-recovery.md) · [391-r058-subscription-depth-contract.md](391-r058-subscription-depth-contract.md) · [admission.contract.md](../../crates/samueldb-resource/src/admission.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [error_code.contract.md](../../crates/samueldb-error/src/error_code.contract.md).

**REQ-AF9BCB3AFD953B64D5AB-R195-01.** CDC-FRONTIER0 MUST implement precisely the selected bounded reference algorithm and preserve the separation from actual live authorities.

**TEST-AF9BCB3AFD953B64D5AB-R195-01 (NotRun; verifies REQ-AF9BCB3AFD953B64D5AB-R195-01).** CDC-FRONTIER0: all independent fixture vectors defined above must match expected outputs and negative controls, with no forbidden owner/provider invocation.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

QUERY-STREAM1-transition-fixture: This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Pure one coalesced synthetic before/after row image evaluation under same supplied descriptor, exact key and declared scope (no CDC or delivery). Each image is explicit Absent or Present(full typed row); missing image evidence, denied role or malformed required row is refusal not Absent. Bind exact allowed scalar predicate/projection roles under fixture descriptor and compare immutable key when both present. Only TRUE membership, false/unknown/Absent nonmember; use canonical typed same-domain equality plus explicit Null UNKNOWN. Project authorized before/after fields as required on transition: false/false None, false/true Enter(after), true/false Exit(before), true/true Update(before,after) even equal projection. No operation class, raw key, sequence, receipt, acknowledgement or hidden counts unless projected admitted field. Return synthetic complete transition only, no claim of committed change/CDC batch.

Select separate default-off query-stream1-transition-fixture native library branch only. Query preserves exact earlier 15 shared q0-reference source positions and original direct normal edges catalog/types/numeric/model/transaction/security/resource/error, selects only additional roles execution/subscription_filter.rs. No Query reference scan or live Q0 operation is called by fixture route; shared source roles stay selected but inactive. Retain 146 exact existing normal library paths from approved SDL-K1-local, excluding language packages until explicitly selected neutral, testkit, storage-memory, host and integration target; selected Model profiles contribute only their exact previously approved extra source paths. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-query/Cargo.toml.contract.md) · [subscription_filter.contract.md](../../crates/samueldb-query/src/execution/subscription_filter.contract.md).

**REQ-AF9BCB3AFD953B64D5AB-R196-01.** The selected QUERY-STREAM1-transition-fixture fixture operation MUST evaluate exact complete supplied typed data and preserve the stated ownership and output boundary.

**TEST-AF9BCB3AFD953B64D5AB-R196-01 (NotRun; verifies REQ-AF9BCB3AFD953B64D5AB-R196-01).** Predicate value=1. Absent→Present1 Enter, Present1→Present2 Exit, Present1→Present1 Update even equal projected value, PresentNull→Present2 None. Unknown required preimage refuses, not None. Governing acceptance checks complete reference output, resource and malformed input refusal; actual execution NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-STREAM1-transition-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
