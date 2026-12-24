---
document_id: "SDB-DOC-DB35EF5E247E48E0B6AF"
title: "Contract: crates/samueldb-query/src/execution/document_path.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-query/src/execution/document_path.rs"
contract_level: 4
design_path: "crates/samueldb-query/src/execution/document_path.contract.md"
implementation_path: "crates/samueldb-query/src/execution/document_path.rs"
parent_contract: "docs/implementation/crates/query.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DB35EF5E247E48E0B6AF-R153-01","REQ-DB35EF5E247E48E0B6AF-R153-02","REQ-DB35EF5E247E48E0B6AF-R193-01","REQ-DB35EF5E247E48E0B6AF-R196-01","REQ-DB35EF5E247E48E0B6AF-R197-01"]
test_ids: ["TEST-DB35EF5E247E48E0B6AF-4133F1CAD4","TEST-DB35EF5E247E48E0B6AF-031101AF3E","TEST-DB35EF5E247E48E0B6AF-R153-01","TEST-DB35EF5E247E48E0B6AF-R153-02","TEST-DB35EF5E247E48E0B6AF-R193-01","TEST-DB35EF5E247E48E0B6AF-R196-01","TEST-DB35EF5E247E48E0B6AF-R197-01"]
referenced_requirement_ids: ["P099"]
prior_document_sha256: "04ba37a04768cca5f6637e5f95b85dd189c34a2a7575ed0f9ff960233ee70d55"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "94abcb7b6703b3cd0d67facca97a6b25bd7c13e2e80a62b910af9a0df1e6deb3"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-DB35EF5E247E48E0B6AF-031101AF3E"],"verification":["TEST-DB35EF5E247E48E0B6AF-031101AF3E"]}}
paired_requirement_tests: [{"requirement":"REQ-DB35EF5E247E48E0B6AF-R153-01","test":"TEST-DB35EF5E247E48E0B6AF-R153-01","status":"NotRun"},{"requirement":"REQ-DB35EF5E247E48E0B6AF-R153-02","test":"TEST-DB35EF5E247E48E0B6AF-R153-02","status":"NotRun"},{"requirement":"REQ-DB35EF5E247E48E0B6AF-R193-01","test":"TEST-DB35EF5E247E48E0B6AF-R193-01","status":"NotRun"},{"requirement":"REQ-DB35EF5E247E48E0B6AF-R196-01","test":"TEST-DB35EF5E247E48E0B6AF-R196-01","status":"NotRun"},{"requirement":"REQ-DB35EF5E247E48E0B6AF-R197-01","test":"TEST-DB35EF5E247E48E0B6AF-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"D1 bound path view, complete authorized release and exact profile"}
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact QUERY-DOC1-path-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
approved_design_scopes: ["QUERY-DOC1-path-fixture: D4 scoped; runtime NotRun"]
---

# Contract: crates/samueldb-query/src/execution/document_path.rs

**Proposed Safe Rust source; not implemented.** Owner: query. [Document profile](../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Responsibility
Evaluate scoped descriptor-bound path steps to Present, Null or Missing without bypassing denied fields or malformed-source errors.

## Required acceptance
Exact member spelling and array state verified; denied property is not Missing; required absent field is not Null.

## Exact source and dialect boundary (R078)

Bind exact selector kind, schema and purpose context. Distinguish Null leaf, Missing and TypeMismatch and reauthorize before publication. In [null], index 0 is Null, index 1 Missing; positional map lookup is TypeMismatch.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M15-005](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m15-005).

Read typed path segments against the policy-admitted document projection, carrying unknown/unavailable dependency separately from logical Missing. With document {a:null}, a resolves present Null, b is Missing, and a child below Null follows the qualified path's wrong-container behavior. A denied dependency never becomes observable Missing just to preserve a filter result; this path is read-only.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input BoundNativeReadPath and AuthenticatedDocumentAtCut; output scoped Present(value), Missing, or typed refusal. Verify source revision and scope, evaluate ordered typed Member/Index steps without fallbacks, then admit only authorized value projection. Release owned path scratch on failure. Fixture: Member("0") retrieves its map value; Index(0) on that map does not reinterpret it as text; a denied path never becomes Missing.

## Paired interface R093 · Q16

[Integration rule Q16](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q16) · [Counterpart](../../../../crates/samueldb-query/src/expression.contract.md).

Q16 producer of qualified typed path observations under an admitted document predicate profile. Return explicit Missing, PresentNull, PresentValue or refusal tagged to exact scope/role before expression evaluation. Fixture: absent member is Missing, typed Null stays present, and denied dependency does not emit either.

## Implementation acceptance R095-QUERY-16

[Evidence protocol and card register](../../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B16 authorized role and invalid container. With approved document containing map member "0" set to Null, bound Member("0") returns PresentNull. Control use typed Index(0) on that same map; registered wrong-container outcome, not reinterpretation as Member("0"). Denying path dependency yields distinct refusal rather than Missing. Retire private traversal scope and record type/role without original content.

## End-to-end schedule R100-Q07-3

[Implementation schedule Q07](../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q07) · [Step 1](../../../../crates/languages/samueldb-sdl/src/parser/document_read.contract.md#end-to-end-schedule-r100-q07-1) · [Step 2](../../../../crates/samueldb-query/src/language/document/mod.contract.md#end-to-end-schedule-r100-q07-2). Documentary acceptance only; not executed.

Q07 role 3. Fixture map has member "0" present Null, so read yields typed PresentNull while a different authorized missing member is Missing. Refused denied dependency/control cannot become either successful absence state. Publish only bounded authorized result with exact version/path role; release selector scratch on both terminal paths.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Record Member/Index role path under exact pinned document version and permitted scope, distinguished Missing/PresentNull/value and error states. Independent typed map lookup maps Member("0") to existing Null and a different authorized member to Missing. Denied path or wrongly substituted Index(0) cannot produce a successful Missing, and any presence/visibility leak or retained scratch on refusal blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Use model-owned typed paths and authorized document/cut evidence already bound by query. Resolve Member and Index roles exactly, propagate present Null, Missing or typed refusal privately to the expression/projection consumer, then rely on final release gate. Denial or wrong container is not logical absence; no implicit path construction, JSON runtime, normalization, filesystem lookup or direct provider fallback.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

At authorized pinned doc, Member("0") with explicit Null returns PresentNull while a separate authorized missing member yields Missing. Denied field role, wrong container or an unavailable revision does not become either successful state. Drop temporary path and read scratch; retry only exact role under valid scope or independently requested version, never Member/Index coercion or implicit root/child expansion.

## Local profile reconciliation R121

[Controlling local design](../../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md) · [Per-file source and profile register](../../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

A qualified JSON-compatible adapter may convey explicit null, absent object member and array positions only with proven mapping to native typed path roles. Member text "0" and numerical index 0 are never interchangeable, and normalized string display is not a membership proof. When an adapter collapses missing and null, operations observing that distinction refuse instead of silently qualifying an incorrect typed predicate.

## Release qualification relevance R124

[Named release boundaries](../../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later separately qualified SDL-D1 optional native document-path read, not G1-V initial typed relation/KV. Require exact Member/Index role and authorized same-version path oracle, Missing/Null distinction and refusal without hidden disclosure. While disabled no automatic JSON-like traversal/interpolation from typed field name or treating unsupported container role as Missing.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use model's exact document descriptor, authorized typed read view and query-bound Member/Index steps through existing catalog/model/security ports, not direct document store or frontend interpreted JSON adapter. Query owns private evaluation and executor owns release. Missing path coverage or denied use cannot become ordinary Missing; decline incompatible path rather than coercing its representation.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

In optional native document read map Member("0") to explicit Null, approved Member("absent") to Missing, and use Index(0) as wrong-container control under matching scope. Independent typed path oracle separates present null/missing/refusal and denied dependency policy. Record actual role/descriptor cut and authorized outcome, no guessed JSON Pointer conversion or unauthorized leaking field count.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L13: literal candidate | Review context |
| Ownership | L5: Responsibility | Review section |
| Does not own | L11: Exact source and dialect boundary (R078) | Review section |
| Requirements | L15: P099 · Contract-level requirement audit (R083) | Review section |
| Invariants | L19: literal candidate | Review context |
| Dependencies | L51: Build prerequisites and handoff R111 | Review section |
| Data model | L6: literal candidate | Review context |
| Interfaces | L21: Implementation handoff R087 | Review section |
| Behaviour | L31: literal candidate | Review context |
| Integration | L21: Implementation handoff R087 | Review section |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L43: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L59: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L57: Failure decisions R114 | Review section |
| Recovery | L57: Failure decisions R114 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L69: Release qualification relevance R124 | Review section |
| Observability | L45: Implementation sign-off evidence R105 | Review section |
| Testing | L8: Required acceptance | Review section |
| Acceptance criteria | L8: Required acceptance | Review section |
| Traceability | L11: Exact source and dialect boundary (R078) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-DB35EF5E247E48E0B6AF-4133F1CAD4 | 45 | evidence_group |
| TEST-DB35EF5E247E48E0B6AF-031101AF3E | 81 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/query.md](../../../../docs/implementation/crates/query.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L22–27, Implementation handoff R087; L26: Input BoundNativeReadPath and AuthenticatedDocumentAtCut; output scoped Present(value), Missing, or typed refusal. Verify source revision and scope, evaluate ordered typed Member/Index steps without fallbacks, then admit only authorized value projection. Release owned path scratch on failure. Fixture: Member("0") retrieves its map value; Index(0) on that map does not reinterpret it as text; a denied path never becomes Missing. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L76–81, Dependency and authority boundary R129; L80: Use model's exact document descriptor, authorized typed read view and query-bound Member/Index steps through existing catalog/model/security ports, not direct document store or frontend interpreted JSON adapter. Query owns private evaluation and executor owns release. Missing path coverage or denied use cannot become ordinary Missing; decline incompatible path rather than coercing its representation.; existing IDs TEST-DB35EF5E247E48E0B6AF-031101AF3E | Review applicability and completeness |
| Failure/recovery | L58–63, Failure decisions R114; L62: At authorized pinned doc, Member("0") with explicit Null returns PresentNull while a separate authorized missing member yields Missing. Denied field role, wrong container or an unavailable revision does not become either successful state. Drop temporary path and read scratch; retry only exact role under valid scope or independently requested version, never Member/Index coercion or implicit root/child expansion. | Review applicability and completeness |
| Acceptance evidence | L82–88, Implementation evidence packet R133; L86: In optional native document read map Member("0") to explicit Null, approved Member("absent") to Missing, and use Index(0) as wrong-container control under matching scope. Independent typed path oracle separates present null/missing/refusal and denied dependency policy. Record actual role/descriptor cut and authorized outcome, no guessed JSON Pointer conversion or unauthorized leaking field count.; existing IDs TEST-DB35EF5E247E48E0B6AF-031101AF3E | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Descriptor-bound authorized document and path → typed Present/Null/Missing or safe refusal.

Controlling and related design paths: [query.md](../../../../docs/implementation/crates/query.md) · [mod.contract.md](../language/document/mod.contract.md) · [filter.contract.md](filter.contract.md).

### Normative behaviour and paired acceptance

**REQ-DB35EF5E247E48E0B6AF-R153-01.** MUST distinguish Null, Missing and wrong-container type without guessing

**TEST-DB35EF5E247E48E0B6AF-R153-01 (NotRun; verifies REQ-DB35EF5E247E48E0B6AF-R153-01).** NotRun: Evaluate paths a, b and a.child for {a:null}; assert Null, Missing and qualified wrong-container behavior.

**REQ-DB35EF5E247E48E0B6AF-R153-02.** MUST never represent a denied dependency as logical Missing

**TEST-DB35EF5E247E48E0B6AF-R153-02 (NotRun; verifies REQ-DB35EF5E247E48E0B6AF-R153-02).** NotRun: Deny member secret and request its exact spelling; assert protected refusal behavior, not Missing used to satisfy filter.

### Applicability and remaining decisions

Read-only qualified document path evaluation, not authorization issuance or schema mutation.

**Open before D4:** Provider malformed-path and permission integration remains unexecuted.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Authorize every path in filter and projection, including implicit order key use, before inspecting a document. SDL-D1 LIMIT 0 binds and authorizes all paths but performs no scan. Nonzero cap applies after only TRUE predicates are included; a hidden required field cannot be projected as nullable. Retain the original cut and actual final authorization, including empty output. This slice does not expand baseline Q0 to LIMIT.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [136-sdl-d1-document-and-hierarchy-profile.md](../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [52-safe-rust-and-contract-governance.md](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../../../docs/implementation/414-r083-master-clause-contract-audit.md) · [418-r087-portability-operations-implementation-handoff.md](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md).

**REQ-DB35EF5E247E48E0B6AF-R193-01.** The SDL-D1 executor MUST bind and authorize every requested field before any LIMIT-0 short-circuit, and apply nonzero cap only after admitted predicate evaluation.

**TEST-DB35EF5E247E48E0B6AF-R193-01 (NotRun; verifies REQ-DB35EF5E247E48E0B6AF-R193-01).** Request LIMIT 0 over an otherwise empty fixture with a denied hidden filter field; refusal and zero scan calls. Grant that field and repeat: complete typed empty projection and zero scan calls. Nonzero fixture verifies FALSE/UNKNOWN rows do not consume output cap before TRUE rows.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** D1 bound path view, complete authorized release and exact profile.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

QUERY-DOC1-path-fixture: Use Model path helper on complete supplied immutable DocValue documents; bind every projection/filter prefix before scans, compare only typed scalar leaf/explicit Presence; cap after TRUE predicate.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

For DOC1 only select existing Types edge with separate doc1-typed feature (Types 12 selected source roles including array/map/composite, plus exact 46 inherited roles in coordinated DOC1-TYPED scope). Consume original immutable flat arena views; no baseline Value expansion or CV1, duplicate tree representation or new dependency. Model path uses same approved carrier and resource-owner custody; query fixture selects matching Model and Types branch.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [136-sdl-d1-document-and-hierarchy-profile.md](../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [mod.contract.md](../language/document/mod.contract.md) · [document.contract.md](../../../samueldb-model/src/document/document.contract.md) · [mod.contract.md](../../../samueldb-model/src/document/mod.contract.md) · [path.contract.md](../../../samueldb-model/src/document/path.contract.md) · [types.md](../../../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../../../samueldb-types/Cargo.toml.contract.md) · [lib.contract.md](../../../samueldb-types/src/lib.contract.md) · [value.contract.md](../../../samueldb-types/src/value.contract.md) · [type_descriptor.contract.md](../../../samueldb-types/src/type_descriptor.contract.md) · [map.contract.md](../../../samueldb-types/src/map.contract.md) · [array.contract.md](../../../samueldb-types/src/array.contract.md) · [composite.contract.md](../../../samueldb-types/src/composite.contract.md) · [137-sdl-d1-path-state-and-bounds.md](../../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md).

**REQ-DB35EF5E247E48E0B6AF-R196-01.** This execution/document_path role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-DB35EF5E247E48E0B6AF-R196-01 (NotRun; verifies REQ-DB35EF5E247E48E0B6AF-R196-01).** Three valid fixtures with present/nullable/absent ancestor return [Present("X"),Missing,Missing] in numeric identity order. IS MISSING filters rows 2,3; denied field rejects LIMIT0 without traversal. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact QUERY-DOC1-path-fixture typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-query/src/execution/document_path.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): QUERY-DOC1-path-fixture. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [query.md](../../../../docs/implementation/crates/query.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-DB35EF5E247E48E0B6AF-R197-01.** Preserve exact approved role crates/samueldb-query/src/execution/document_path.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-DB35EF5E247E48E0B6AF-R197-01 (NotRun; verifies REQ-DB35EF5E247E48E0B6AF-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-query/src/execution/document_path.contract.md membership and scope QUERY-DOC1-path-fixture with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Selected native reference candidate

Bind all authorized descriptor routes through Model before data traversal and LIMIT zero; preserve Missing/Null/present scalar and copied output alias. Refuse absent inventory or duplicate aliases. Existing owner types, direct approved graph, immutable fixture scope and grant custody remain authoritative. No live provider, EnginePort route, deployment, durability, or production qualification.

**REQ-DB35EF5E247E48E0B6AF-R237-01.** The role MUST preserve its Revision 196/197 selected fixture scope and reject inconsistent original inputs rather than publish partial output.

**TEST-DB35EF5E247E48E0B6AF-R237-01 (NotRun in contract; actual local evidence separately retained).** Independently exercise the exact selected profile and its original positive and refusal controls, compare ordinary selected source graph and run strict Clippy.
