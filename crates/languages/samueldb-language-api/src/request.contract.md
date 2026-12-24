---
document_id: "SDB-DOC-E38FC9E6A2A0C50867EB"
title: "Contract: crates/languages/samueldb-language-api/src/request.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 11
package_revision: 237
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/languages/samueldb-language-api/src/request.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/request.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/request.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E38FC9E6A2A0C50867EB-7F3E86DD5E","REQ-E38FC9E6A2A0C50867EB-R152-01","REQ-E38FC9E6A2A0C50867EB-R152-02","REQ-E38FC9E6A2A0C50867EB-R165-01","REQ-E38FC9E6A2A0C50867EB-R167-01","REQ-E38FC9E6A2A0C50867EB-R168-01","REQ-E38FC9E6A2A0C50867EB-R169-01","REQ-E38FC9E6A2A0C50867EB-R194-01","REQ-E38FC9E6A2A0C50867EB-R219-01","REQ-E38FC9E6A2A0C50867EB-R221-01","REQ-E38FC9E6A2A0C50867EB-R236-01","REQ-E38FC9E6A2A0C50867EB-R237-01"]
test_ids: ["TEST-E38FC9E6A2A0C50867EB-822A5B4516","TEST-E38FC9E6A2A0C50867EB-E2D51FA9E8","TEST-E38FC9E6A2A0C50867EB-9F9797D6C9","TEST-E38FC9E6A2A0C50867EB-R152-01","TEST-E38FC9E6A2A0C50867EB-R152-02","TEST-E38FC9E6A2A0C50867EB-R165-01","TEST-E38FC9E6A2A0C50867EB-R167-01","TEST-E38FC9E6A2A0C50867EB-R168-01","TEST-E38FC9E6A2A0C50867EB-R169-01","TEST-E38FC9E6A2A0C50867EB-R194-01","TEST-E38FC9E6A2A0C50867EB-R219-01","TEST-E38FC9E6A2A0C50867EB-R221-01","TEST-E38FC9E6A2A0C50867EB-R236-01","TEST-E38FC9E6A2A0C50867EB-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "88aa7e0f552d1be1b8666bf65f3d153a6ec37f761f11a2a2bf1ae3850ec1e8e7"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d098cac72621c01e08db84b0a0b8c1778ef0f2b5cf292813fded8a3f72435ce3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-E38FC9E6A2A0C50867EB-7F3E86DD5E","TEST-E38FC9E6A2A0C50867EB-822A5B4516"],"dependency":["TEST-E38FC9E6A2A0C50867EB-9F9797D6C9"],"verification":["TEST-E38FC9E6A2A0C50867EB-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-E38FC9E6A2A0C50867EB-R152-01","test":"TEST-E38FC9E6A2A0C50867EB-R152-01","status":"NotRun"},{"requirement":"REQ-E38FC9E6A2A0C50867EB-R152-02","test":"TEST-E38FC9E6A2A0C50867EB-R152-02","status":"NotRun"},{"requirement":"REQ-E38FC9E6A2A0C50867EB-R165-01","test":"TEST-E38FC9E6A2A0C50867EB-R165-01","status":"NotRun"},{"requirement":"REQ-E38FC9E6A2A0C50867EB-R167-01","test":"TEST-E38FC9E6A2A0C50867EB-R167-01","status":"NotRun"},{"requirement":"REQ-E38FC9E6A2A0C50867EB-R168-01","test":"TEST-E38FC9E6A2A0C50867EB-R168-01","status":"NotRun"},{"requirement":"REQ-E38FC9E6A2A0C50867EB-R169-01","test":"TEST-E38FC9E6A2A0C50867EB-R169-01","status":"NotRun"},{"requirement":"REQ-E38FC9E6A2A0C50867EB-R194-01","test":"TEST-E38FC9E6A2A0C50867EB-R194-01","status":"NotRun"},{"requirement":"REQ-E38FC9E6A2A0C50867EB-R219-01","test":"TEST-E38FC9E6A2A0C50867EB-R219-01","status":"Pass"},{"requirement":"REQ-E38FC9E6A2A0C50867EB-R221-01","test":"TEST-E38FC9E6A2A0C50867EB-R221-01","status":"NotRun"},{"requirement":"REQ-E38FC9E6A2A0C50867EB-R236-01","test":"TEST-E38FC9E6A2A0C50867EB-R236-01","status":"NotRun"},{"requirement":"REQ-E38FC9E6A2A0C50867EB-R237-01","test":"TEST-E38FC9E6A2A0C50867EB-R237-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
---

# Contract: crates/languages/samueldb-language-api/src/request.rs

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: language-api. [Parent contract](../../../../docs/implementation/crates/language-api.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
Version and profile envelope.

## Behavior and authority
Preserve explicit language identity/edition, requested features, declared parameter references and authorized outer request limits; parser cannot edit scope.

## Acceptance
Missing, conflicting or unsupported profile returns typed refusal without dispatch fallback.

## Exact source and dialect boundary (R078)

Bind exact source revision and declared immutable parameter slots. Values never interpolate into source text, including quote/bracket strings. This binding is not authoritative digest for resulting durable effect or proof of execution.

## Implementation handoff R085

[Build order and qualification evidence](../../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input ValidatedSurfaceShape and VersionedLanguageEnvelope; output profile-tagged inert request with declared spans and semantics limits. Validate exact registered kind and source profile before handing to shared binder; keep effects and authority absent from request type. On failure release borrowed input scope without calling query execution. Fixture: known SDL-0 typed read passes; a mutation tag claiming SDL-0 is rejected.

## Paired interface R089 · Q02

[Integration rule Q02](../../../../docs/implementation/420-r089-paired-interface-consistency-review.md#q02) · [Counterpart](../../../../crates/samueldb-query/src/validation.contract.md).

Q02 · Producer for query validation. Carry exact language/edition, inert operation/roles and original parameter references under the authenticated host envelope; parser does not alter caller scope or admitted capabilities. Reject conflicting profile tags at this boundary before dispatch. Fixture: valid native read envelope passes its role chain; a forged DML capability in the request body cannot override the outer read mode.

## Implementation acceptance R096-QUERY-22

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-C22 no scope from body. Valid caller in authorized source scope S submits neutral qualified read request for S; construct unbound request but no snapshot lease. Introduce body claim for S2 while retaining outer scope S, reject conflicting authority rather than reset to default. Evidence separates declared profile/syntax from host-granted scope and proves zero calls to provider on rejection.

## End-to-end schedule R101-L04-3

[Implementation schedule L04](../../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#l04) · [Step 1](../../../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#end-to-end-schedule-r101-l04-1) · [Step 2](../../../../crates/languages/samueldb-language-api/src/surface/media.contract.md#end-to-end-schedule-r101-l04-2). Documentary acceptance only; not executed.

L04 · Step 3 of 3. Wrap the L04 validated surface once with host-selected SDL-MEDIA1, original source generation and immutable slot declarations, returning only an unbound request. In a separate envelope control keep the validated surface but supply a conflicting body scope and a claim that byte access was previously authorized; reject rather than exposing a read handle or widening the outer scope. Record profile/scope decision and zero snapshot, bytes, annotation or extraction calls; syntax success is not a release authorization.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Use a fixed expected envelope for the SDL-MEDIA1 range: original generation, host scope and immutable asset/revision/endpoint declarations, with no release capability. The request owner must attach the accepted unbound envelope trace and the conflicting-body-scope refusal trace. Block sign-off if a forged prior-authorization claim widens scope, yields an envelope or causes a snapshot, byte, annotation or extraction call.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Connect the authenticated host envelope to the versioned surface boundary only after the frontend provides a fully validated inert shape. Compare language, edition, scope, source identity and declared parameter slots to the immutable outer envelope before delivering a read-only unbound intent to query validation. A conflicting body scope or missing host proof stops handoff; syntax claims cannot grant authority.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A complete inert request matching the outer authenticated scope, edition and source generation may pass to query validation but carries no execution grant. A body claiming another scope or reusing the prior generation refuses without opening a snapshot or echoing hidden identifiers. Release borrowed request state; rebuild against a fresh matching host envelope rather than rebasing the untrusted body.

## Master clause reconciliation R118 M15-026

[Pinned master clause M15-026](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L851-L851) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m15-026). Reviewed-partial; design only, runtime NotRun.

For any future independently qualified prepared-statement handoff, keep the exact language/edition and immutable parameter declarations separate from values and scoped authority. The current versioned syntax envelope is not itself a prepared plan handle; reusing its shape cannot bypass fresh binding or override changed catalog/policy evidence.

## Release qualification relevance R122

[Named release boundaries](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

A host-selected SDL 0.1 request envelope carries inert syntax only; G1-V can admit its typed API without accepting native text or versioned language requests. Require parity between the immutable authenticated outer profile/scope and exact source/slot declarations before enabling handoff. Conflicting body authority is a red stop; keep that route disabled rather than accepting unversioned or inferred requests.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

The envelope owns declared profile, source and immutable parameter slot metadata, using only its neutral records and allowed error authority. It must not import catalog, types or query to resolve an offered object name, mint a typed execution handle or turn a caller's feature claim into an effective grant. Query binding receives the unbound request; missing outer host proof stops transfer.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Submit complete inert SDL-MEDIA1 range roles twice under one frozen host envelope, first with matching source/scope and then with a conflicting body scope. Expect one unbound envelope and no accepted control transfer. Retain exact regime, source generation, ordered slot witness and zero snapshot/byte operation counters.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope | Review section |
| Ownership | L8: Behavior and authority | Review section |
| Does not own | L8: Behavior and authority | Review section |
| Requirements | L8: Behavior and authority | Review section |
| Invariants | L16: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R108 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/request.rs | Review section |
| Behaviour | L8: Behavior and authority | Review section |
| Integration | L18: Implementation handoff R085 | Review section |
| Concurrency | L34: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L56: literal candidate | Review context |
| Security | L9: literal candidate | Review context |
| Errors | L54: Failure decisions R113 | Review section |
| Recovery | L54: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R122 | Review section |
| Observability | L42: Implementation sign-off evidence R104 | Review section |
| Testing | L11: Acceptance | Review section |
| Acceptance criteria | L11: Acceptance | Review section |
| Traceability | L14: Exact source and dialect boundary (R078) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E38FC9E6A2A0C50867EB-7F3E86DD5E | 8 | requirement_group |
| TEST-E38FC9E6A2A0C50867EB-822A5B4516 | 11 | evidence_group |
| TEST-E38FC9E6A2A0C50867EB-E2D51FA9E8 | 42 | evidence_group |
| TEST-E38FC9E6A2A0C50867EB-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R085; L23: Input ValidatedSurfaceShape and VersionedLanguageEnvelope; output profile-tagged inert request with declared spans and semantics limits. Validate exact registered kind and source profile before handing to shared binder; keep effects and authority absent from request type. On failure release borrowed input scope without calling query execution. Fixture: known SDL-0 typed read passes; a mutation tag claiming SDL-0 is rejected. | Review applicability and completeness |
| Required behaviour | L9–11, Behavior and authority; L10: Preserve explicit language identity/edition, requested features, declared parameter references and authorized outer request limits; parser cannot edit scope.; existing IDs REQ-E38FC9E6A2A0C50867EB-7F3E86DD5E, TEST-E38FC9E6A2A0C50867EB-822A5B4516 | Review applicability and completeness |
| Ownership/dependency | L73–78, Dependency and authority boundary R126; L77: The envelope owns declared profile, source and immutable parameter slot metadata, using only its neutral records and allowed error authority. It must not import catalog, types or query to resolve an offered object name, mint a typed execution handle or turn a caller's feature claim into an effective grant. Query binding receives the unbound request; missing outer host proof stops transfer.; existing IDs TEST-E38FC9E6A2A0C50867EB-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R113; L59: A complete inert request matching the outer authenticated scope, edition and source generation may pass to query validation but carries no execution grant. A body claiming another scope or reusing the prior generation refuses without opening a snapshot or echoing hidden identifiers. Release borrowed request state; rebuild against a fresh matching host envelope rather than rebasing the untrusted body. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R132; L83: Submit complete inert SDL-MEDIA1 range roles twice under one frozen host envelope, first with matching source/scope and then with a conflicting body scope. Expect one unbound envelope and no accepted control transfer. Retain exact regime, source generation, ordered slot witness and zero snapshot/byte operation counters.; existing IDs TEST-E38FC9E6A2A0C50867EB-9F9797D6C9 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-E38FC9E6A2A0C50867EB-7F3E86DD5E, TEST-E38FC9E6A2A0C50867EB-822A5B4516 and existing verification identifiers TEST-E38FC9E6A2A0C50867EB-9F9797D6C9 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

The language-api envelope receives an exact registered language/edition and immutable source/parameter declarations from the host-selected profile; it returns an inert request for query validation. Only the host supplies scope/capability and only query binding may produce a bound operation.

Related controlling paths: [language-api.md](../../../../docs/implementation/crates/language-api.md) · [validation.contract.md](../../../samueldb-query/src/validation.contract.md) · [107-sdl-universal-ir-and-authority.md](../../../../docs/implementation/107-sdl-universal-ir-and-authority.md).


**REQ-E38FC9E6A2A0C50867EB-R152-01.** MUST distinguish exact registered language/edition from an unsupported or conflicting tag before dispatch; a request body cannot elevate the authenticated host's profile or scope.

**TEST-E38FC9E6A2A0C50867EB-R152-01 (NotRun; verifies REQ-E38FC9E6A2A0C50867EB-R152-01).** NotRun: select SDL-0 in the host envelope and a mutation capability in the body while keeping the same declared parameter; assert typed refusal before binder dispatch, zero lease/provider calls and no fallback to SDL-W1.

**REQ-E38FC9E6A2A0C50867EB-R152-02.** MUST preserve declared immutable slot identities and original source revision without interpreting parameter bytes as source or as durable effect identity.

**TEST-E38FC9E6A2A0C50867EB-R152-02 (NotRun; verifies REQ-E38FC9E6A2A0C50867EB-R152-02).** NotRun: bind a declared TEXT slot containing a closing quote and bracket sequence and compare the inert parsed operation before and after slot substitution; verify identical syntax roles and original source revision, with no authorization or retry identity issued.

**Applicability:** Applies to the neutral frontend envelope, including optional independently qualified frontends. It is not a public AST serialization protocol, nor proof of atomic commit, query execution, or language qualification. Direct internal dependency stays error only.

**Open before D4:** Typed error enum and actual host-to-binder fixture implementation remain unverified; do not claim G1 or optional language enablement until negotiated profile evidence is recorded.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Scope is documentary only. Preserve the existing dependency graph, active typed Rust cell, exact scalar owner semantics, all prior modes and companion IDs. This does not enable SQL0, SDL0 or any optional numerical profile.

Controlling design references: [98-sql0-binding-and-exact-predicates.md](../../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md).

**REQ-E38FC9E6A2A0C50867EB-R165-01.** A neutral read descriptor MUST retain the exact language/edition, source identity and declared slot occurrences; verification MUST reject extra, missing or duplicate named SDL0 binding entries before execution admission, never splice supplied bytes into text.

**TEST-E38FC9E6A2A0C50867EB-R165-01 (NotRun; verifies REQ-E38FC9E6A2A0C50867EB-R165-01).** NotRun: Give one named slot reused in two comparisons, pass two declarations with equal values and a third undeclared name; reject before any row read without changing input.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Surface preserves declared profile, spans and supplied typed parameters. Checked borrowed Q0 capability is host-owned and outside the frontend shape.

Controlling design references: [98-sql0-binding-and-exact-predicates.md](../../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [107-sdl-universal-ir-and-authority.md](../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md).

**REQ-E38FC9E6A2A0C50867EB-R167-01.** Request MUST NOT expose raw ReadTxn, scope grant, cursor or executor handle.

**TEST-E38FC9E6A2A0C50867EB-R167-01 (NotRun; verifies REQ-E38FC9E6A2A0C50867EB-R167-01).** NotRun: Fabricated parent field in caller surface cannot become authority and produces no scan.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed optional frontend-neutral handoff over existing typed Q0 only. No new language, provider, format or dependency allowance, no default build or runtime activation; existing dialect semantics remain distinct.

Controlling design references: [105-sdl-foundation-and-workspace.md](../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [111-sdl-path-overlay.md](../../../../docs/implementation/111-sdl-path-overlay.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [98-sql0-binding-and-exact-predicates.md](../../../../docs/implementation/98-sql0-binding-and-exact-predicates.md) · [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md).

**REQ-E38FC9E6A2A0C50867EB-R168-01.** Neutral request MUST preserve selected edition/profile/source revision, exact source-index references and immutable repeated use sites. Runtime values travel separately for Query binding, never interpolate into source. Q0 requires exact arity/types for contiguous 1-based slots under its existing rules; do not silently remap names, extra/missing values or untyped Null or alter dialect grammar.

**TEST-E38FC9E6A2A0C50867EB-R168-01 (NotRun; verifies REQ-E38FC9E6A2A0C50867EB-R168-01).** NotRun: Supply $1 twice and $2 once, with the value of $2 being text $3. No tokens inserted; both uses of $1 preserve one value. Missing slot, extra value and untyped Null each refuse before scan.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Proposed SDL-neutral local read composition over existing typed Q0, design only. No new public values, syntax, engine authority, dependency ceiling, wire format, activation or runtime evidence. This clarification does not change existing standalone SDL or SQL dialects.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [111-sdl-path-overlay.md](../../../../docs/implementation/111-sdl-path-overlay.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [107-sdl-universal-ir-and-authority.md](../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../samueldb-query/Cargo.toml.contract.md).

**REQ-E38FC9E6A2A0C50867EB-R169-01.** Neutral request MUST keep exact source and SDL-0 case-sensitive named parameter occurrences in their original syntax, checked as inert name ranges with no values. External map of immutable canonical typed runtime arguments travels directly from host to Query and not across this crate. Query validates declared types and one binding per distinct exact name, rejects missing/extra/duplicate or untyped Null, and assigns unique contiguous one-based slots by first source-byte occurrence only for the internal Q0 request. Preserve repeated occurrences as one slot and do not accept positional syntax merely because Q0 uses slots.

**TEST-E38FC9E6A2A0C50867EB-R169-01 (NotRun; verifies REQ-E38FC9E6A2A0C50867EB-R169-01).** NotRun: Input WHERE a = $z OR b = $x OR c = $z plus host binding order x,z yields Q0 slots z=1,x=2 and z reuse=1. Separate $Z mismatch, extra binding, duplicate host name, and $1 grammar case each refuse before scan.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Envelope identifies explicit profile, edition, complete source provenance and PointKV; no descriptor, grant or Get authority fields.

Controlling design references: [language-api.md](../../../../docs/implementation/crates/language-api.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [lookup.contract.md](surface/lookup.contract.md) · [key_lookup.contract.md](../../samueldb-sdl/src/parser/key_lookup.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-E38FC9E6A2A0C50867EB-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-E38FC9E6A2A0C50867EB-R194-01 (NotRun; verifies REQ-E38FC9E6A2A0C50867EB-R194-01).** Valid PointKV rewrapped with mixed-source spans or foreign version refuses before binder.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-E38FC9E6A2A0C50867EB-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. Borrowed LocalRead checks source identity, nonempty projection, linear postorder child/root completeness and operand range containment. Public constructor is not provenance, grant-lineage, or authority proof. neutral_rejects_wrong_source_and_partial_or_forward_tree passed.

**TEST-E38FC9E6A2A0C50867EB-R219-01 (Pass; verifies REQ-E38FC9E6A2A0C50867EB-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-E38FC9E6A2A0C50867EB-R221-01.** Route K1 to the inert fixed LocalLookup carrier without widening existing relation request shape. Existing SDL0 LocalRead and test names stay independently gated; no Resource or execution dependency.

**TEST-E38FC9E6A2A0C50867EB-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


## Revision 236 independently selected syntax-only candidate

REQ-E38FC9E6A2A0C50867EB-R236-01: This role MUST preserve shared borrowed syntax carrier exposes only source-validated shape/projection/predicate and exact extra spans; no execution request. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-E38FC9E6A2A0C50867EB-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.


## Revision 237 — scoped native candidate

REQ-E38FC9E6A2A0C50867EB-R237-01: This role MUST preserve neutral exact-source structural validation for profile-specific atoms and predicates; syntax does not grant typed data or authority. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-E38FC9E6A2A0C50867EB-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
