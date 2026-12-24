---
document_id: "SDB-DOC-41087AE3AF21B4C32D4A"
title: "Rust contract: examples/document/src/main.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 198
status: "draft"
implementation_status: "not-started"
component: "examples/document/src/main.rs"
contract_level: 4
design_path: "examples/document/src/main.contract.md"
implementation_path: "examples/document/src/main.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-41087AE3AF21B4C32D4A-813FFB0E44","REQ-41087AE3AF21B4C32D4A-6D2BA34116","REQ-41087AE3AF21B4C32D4A-R154-01","REQ-41087AE3AF21B4C32D4A-R154-02","REQ-41087AE3AF21B4C32D4A-R193-01","REQ-41087AE3AF21B4C32D4A-R197-01","REQ-41087AE3AF21B4C32D4A-R198-01"]
test_ids: ["TEST-41087AE3AF21B4C32D4A-A2E94225D0","TEST-41087AE3AF21B4C32D4A-E3641F06A0","TEST-41087AE3AF21B4C32D4A-765BC025D7","TEST-41087AE3AF21B4C32D4A-R154-01","TEST-41087AE3AF21B4C32D4A-R154-02","TEST-41087AE3AF21B4C32D4A-R193-01","TEST-41087AE3AF21B4C32D4A-R197-01","TEST-41087AE3AF21B4C32D4A-R198-01"]
referenced_requirement_ids: ["F08","F38","P032"]
prior_document_sha256: "a57c98a00bcc2519f6f6aef120055dbaf0e2c6d6e0a18576fcc211bee458cca3"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "82207285c560faa34a68011de8b99bbe9034c3573f9223cce82fc6ab1b5af33d"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-41087AE3AF21B4C32D4A-813FFB0E44","REQ-41087AE3AF21B4C32D4A-6D2BA34116"],"dependency":["TEST-41087AE3AF21B4C32D4A-765BC025D7"],"verification":["TEST-41087AE3AF21B4C32D4A-765BC025D7"]}}
paired_requirement_tests: [{"requirement":"REQ-41087AE3AF21B4C32D4A-R154-01","test":"TEST-41087AE3AF21B4C32D4A-R154-01","status":"NotRun"},{"requirement":"REQ-41087AE3AF21B4C32D4A-R154-02","test":"TEST-41087AE3AF21B4C32D4A-R154-02","status":"NotRun"},{"requirement":"REQ-41087AE3AF21B4C32D4A-R193-01","test":"TEST-41087AE3AF21B4C32D4A-R193-01","status":"NotRun"},{"requirement":"REQ-41087AE3AF21B4C32D4A-R197-01","test":"TEST-41087AE3AF21B4C32D4A-R197-01","status":"NotRun"},{"requirement":"REQ-41087AE3AF21B4C32D4A-R198-01","test":"TEST-41087AE3AF21B4C32D4A-R198-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified document descriptor and atomic typed patch authority."}
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"Actual document storage, query/Model path authority, protected/access policy and atomic patch remain outside example scope."}
approved_design_scopes: ["EXAMPLE-DOC1-TYPED-CARRIER: D4 scoped; runtime NotRun"]
---

# Rust contract: examples/document/src/main.rs

**Status:** proposed design; source not included. **Target type:** Synthetic example.  
**Source:** `examples/document/src/main.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F38](../../../docs/implementation/features/F38.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed document mode fixture: consume declared scoped synthetic inputs and return a typed "synthetic example" outcome with fixture identity.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Absent/null distinction and authorized patch, no momentary partial document.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Executable examples and independent proof boundaries (R081)

Show a present member "0" with NULL and an absent member as distinct observations. Qualified removal changes the present member to absent, not NULL. A cross-shape Index(0) patch against an object cannot partially apply valid siblings in the same request.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Begin with document containing array [4,5] and field m=Null. Patch typed Index(0) to 7 and Remove Member(m), then show array [7,5] and Missing m under same committed revision. Under stale expected revision, both values remain unchanged; print no successful revision. Optional patch profile must be separately admitted.

## Paired interface R092 · V09

[Integration rule V09](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#v09) · [Counterpart](../../../tests/integration/typed_document_patch.contract.md).

V09 presentation half: example shows named member 0 changing from 7→9 and nested array element index 0 removed from [8,10] to [10] under one separately qualified patch. Negative stale expected revision leaves both unchanged relative to its explicit starting control and prints no successful new revision. Display path rendering does not become AST or authority.

## Implementation acceptance R097-TESTS-03

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#tests). This card is proposed; implementation and runtime observation remain unverified.

D03 positive: qualified patch enables Remove of member m=Null and Set of previously absent n to Null in one expected-revision transaction. Show m as Missing and n as explicit Null; before root visibility both old values persist to prior pin. Negative extension uses Member(0) semantics on array index or stale revision; refuse whole requested effect and close candidate, printing neither successful revision nor default guessed key conversion.

## End-to-end schedule R100-V04-3

[Implementation schedule V04](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#v04) · [Step 1](../../../tests/integration/temporal_and_spatial_profiles.contract.md#end-to-end-schedule-r100-v04-1) · [Step 2](../../../tests/integration/typed_document_patch.contract.md#end-to-end-schedule-r100-v04-2). Documentary acceptance only; not executed.

V04 independent observable: qualified document example displays only its actual typed patch result: competing revision remains unchanged by stale patch. Independent temporal harness compares corrected instant 4 and endpoint-excluded 5 against its own expected cut and checks old C1 pin. Emit distinct evidence for two scopes, never claiming these make one cross-profile operation. Scenario NotRun.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R100-V04-3 preserve exact document patch target/scope and stale expected revision trace; independently verify current revision remained unchanged after stale attempt. Temporal C1/C2 readings at instants 4 and 5 form a separate oracle under their own qualified fixture, not evidence of cross-profile atomic publication. If document or temporal controls aren't observed, that lane is Incomplete rather than guessed from display.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Wire only when samueldb-model/src/document/path.rs and samueldb-model/src/document/update.rs own qualified typed patch semantics together with the current revision check of samueldb-transaction/src/commit.rs. Freeze exact path and initial revision fixtures first; use public conditional operation then separate authorized read. Documentation consumer gets explicit path/result identity; absent patch capability or revision check means unsupported, not replacing owner validation in example code.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R100-V04-3: stale expected revision must refuse the separately approved document patch without partial field change. Reached changed field under stale basis or printed success without observed publication is Fail; missing concurrent revision/publication observation is Incomplete. Preserve synthetic descriptor/draft/reference snapshots and replay in isolated fresh revision fixture; temporal check remains separate, not a retry via changed profile.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/206-p032-exact-document-patch.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

The example's scope proof is exact typed path and affected-location authorization, not a JSON-like rendering. Make one control object Member("0") and an independent Array Index(0), each initially one exact value. Matching display segment cannot authorize changing the other. Show qualified all-step publication only after expected revision recheck; if stale, neither partial lifecycle label nor output implies new revision, and pending stage cleanup stays with the admitted operation.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later P032 typed patch demonstration, not enabled by base G1-V. Model/path owner and transaction revision fence must independently show exact Member/Index, Missing/Null and no partial publication. Missing qualified expected revision/path grant leaves unsupported or explicit refusal and cleans only owned draft. Requalify on path grammar, policy or document-version changes; never silently substitute a generic JSON patch wrapper.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Example uses typed Member/Index and documented owner patch via samueldb-model/src/document/update.rs with revision authority in samueldb-transaction/src/commit.rs; only when the qualified P032 API is actually exposed. No private JSON helper applying a partial patch and reporting engine success. Missing comparator, revision or profile state causes refusal before publication and releases example-owned context only.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

VP03 document worksheet: qualified typed patch maps Member("0")→9 while separate nested Index(0) removal transforms array [8,10] to [10]. After competing revision predicate, original staged patch must not publish either effect. Retain exact path segments, expected/actual revision and independent whole-document comparison before/after, with zero incomplete effects. G1-V core without patch profile explicitly unsupported. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R127 | Review section |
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
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | L65: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-41087AE3AF21B4C32D4A-813FFB0E44 | 12 | requirement_group |
| REQ-41087AE3AF21B4C32D4A-6D2BA34116 | 17 | requirement_group |
| TEST-41087AE3AF21B4C32D4A-A2E94225D0 | 22 | evidence_group |
| TEST-41087AE3AF21B4C32D4A-E3641F06A0 | 55 | evidence_group |
| TEST-41087AE3AF21B4C32D4A-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/core.md](../../../docs/implementation/crates/core.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R087; L36: Begin with document containing array [4,5] and field m=Null. Patch typed Index(0) to 7 and Remove Member(m), then show array [7,5] and Missing m under same committed revision. Under stale expected revision, both values remain unchanged; print no successful revision. Optional patch profile must be separately admitted. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.; existing IDs REQ-41087AE3AF21B4C32D4A-813FFB0E44, REQ-41087AE3AF21B4C32D4A-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R127; L90: Example uses typed Member/Index and documented owner patch via samueldb-model/src/document/update.rs with revision authority in samueldb-transaction/src/commit.rs; only when the qualified P032 API is actually exposed. No private JSON helper applying a partial patch and reporting engine success. Missing comparator, revision or profile state causes refusal before publication and releases example-owned context only.; existing IDs TEST-41087AE3AF21B4C32D4A-765BC025D7 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R113; L72: R100-V04-3: stale expected revision must refuse the separately approved document patch without partial field change. Reached changed field under stale basis or printed success without observed publication is Fail; missing concurrent revision/publication observation is Incomplete. Preserve synthetic descriptor/draft/reference snapshots and replay in isolated fresh revision fixture; temporal check remains separate, not a retry via changed profile. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R133; L96: VP03 document worksheet: qualified typed patch maps Member("0")→9 while separate nested Index(0) removal transforms array [8,10] to [10]. After competing revision predicate, original staged patch must not publish either effect. Retain exact path segments, expected/actual revision and independent whole-document comparison before/after, with zero incomplete effects. G1-V core without patch profile explicitly unsupported. NotRun.; existing IDs TEST-41087AE3AF21B4C32D4A-765BC025D7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-41087AE3AF21B4C32D4A-813FFB0E44, REQ-41087AE3AF21B4C32D4A-6D2BA34116 and existing verification identifiers TEST-41087AE3AF21B4C32D4A-765BC025D7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Synthetic typed document profile and explicit revision → observable typed path/patch outcome.

Controlling and related design paths: [typed_document_patch.contract.md](../../../tests/integration/typed_document_patch.contract.md) · [document_path.contract.md](../../../crates/samueldb-query/src/execution/document_path.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

### Normative behaviour and paired acceptance

**REQ-41087AE3AF21B4C32D4A-R154-01.** MUST preserve distinct member and array selector identities and atomic qualified patch revision

**TEST-41087AE3AF21B4C32D4A-R154-01 (NotRun; verifies REQ-41087AE3AF21B4C32D4A-R154-01).** NotRun: Set named member "0" from 7 to 9 and remove Index(0) from [8,10] under one admitted patch; verify {"0":9} and [10] same revision.

**REQ-41087AE3AF21B4C32D4A-R154-02.** MUST refuse stale expected revision without partial changes or successful new revision

**TEST-41087AE3AF21B4C32D4A-R154-02 (NotRun; verifies REQ-41087AE3AF21B4C32D4A-R154-02).** NotRun: Repeat two-step patch against stale expected revision; original member and array unchanged and no successful new revision printed.

### Applicability and remaining decisions

Public typed document demonstration; patch requires independently admitted profile and display path is not executable authority.

**Open before D4:** Actual typed revision and atomic mutation observer remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Point the typed document example at owner operations rather than direct map edits; Missing remains distinct from Null. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. The synthetic example is not evidence of a production guarantee.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [F08.md](../../../docs/implementation/features/F08.md) · [F38.md](../../../docs/implementation/features/F38.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [418-r087-portability-operations-implementation-handoff.md](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [423-r092-paired-admission-and-retirement-review.md](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md) · [typed_document_patch.contract.md](../../../tests/integration/typed_document_patch.contract.md) · [428-r097-complete-acceptance-inventory.md](../../../docs/implementation/428-r097-complete-acceptance-inventory.md).

**REQ-41087AE3AF21B4C32D4A-R193-01.** An unsuccessful patch MUST leave the original entire visible revision intact.

**TEST-41087AE3AF21B4C32D4A-R193-01 (NotRun; verifies REQ-41087AE3AF21B4C32D4A-R193-01).** Start {a:null,b:7}; inspect missing c separately from a, then stage change b=8 followed by a path precondition guaranteed false. Compare pre/post immutable map and revision from independent read; no partial b=8. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified document descriptor and atomic typed patch authority..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

Use explicitly public DOC1-TYPED checked construction and borrowed DocDescView/DocView accessors only; create synthetic complete postordered immutable descriptor with Object members a(nullable Integer required), b(optional Integer), c(required Sequence Integer), and admitted homogeneous children. Owner owns all tree validation, exact key comparison and access. Independent oracle compares Presence, explicit Null and exact Integer without collapsing missing to zero. No mutation or real storage. Proposed separate existing example package samueldb-example-document, binary document at src/main.rs only; native x86_64-unknown-linux-gnu edition2021 resolver2, default-off isolated doc1-carrier-example selector forwards types/doc1-typed and core/g1-v, numeric/g1-v, registry/g1-v, resource/g1-v, error/g1-v, exactly these six normal direct edges, zero dev/build/external edges and no provider. Types inherits exact approved 12+46 source closure; other edges only already selected dependencies within it. One new example source role over inherited library graph and no runtime reverse path, no Model path/patch, no ordinary Value recursive type. Fixture caller explicitly admits synthetic local resource/scope through existing Core/Registry/Resource interfaces, binds original owner descriptor, never manufactures grant.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-types/src/lib.contract.md) · [composite.contract.md](../../../crates/samueldb-types/src/composite.contract.md) · [array.contract.md](../../../crates/samueldb-types/src/array.contract.md).

**REQ-41087AE3AF21B4C32D4A-R197-01.** Complete example MUST preserve declared optional absence, explicit Null and exact wide element value as distinct outcomes.

**TEST-41087AE3AF21B4C32D4A-R197-01 (NotRun; verifies REQ-41087AE3AF21B4C32D4A-R197-01).** NotRun: construct value a=Null, b omitted, c=[7,9007199254740993]. Borrow declared a -> Present(Null), b -> Missing, c length2 and index1 exact wide Integer, index2 Missing. Unknown descriptor member is not absence, and dropping required a or adding undeclared field rejects complete construction. Independent literal descriptor tree/values and observed owned-charge disposal; no native/Query/provider effect. Exact selected example graph separately verified.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** Actual document storage, query/Model path authority, protected/access policy and atomic patch remain outside example scope..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion examples/document/src/main.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): EXAMPLE-DOC1-TYPED-CARRIER. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [core.md](../../../docs/implementation/crates/core.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-41087AE3AF21B4C32D4A-R198-01.** Preserve exact approved role examples/document/src/main.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-41087AE3AF21B4C32D4A-R198-01 (NotRun; verifies REQ-41087AE3AF21B4C32D4A-R198-01).** RV198-APPROVAL: compare exact examples/document/src/main.contract.md membership and scope EXAMPLE-DOC1-TYPED-CARRIER with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — exact selected native implementation handoff

Build actual Types-owned DOC1 immutable postordered descriptor and value using qualified static host context. Explicit Null, optional Missing, exact wide sequence value, out-of-range and undeclared/required-shape refusal; release independent charges. No Model patch or live provider.

**REQ-R237-EXAMPLES-DOCUMENT-SRC-MAIN-RS-01.** Preserve the scoped owner obligation above, fail closed on mismatched supplied identity or graph, and do not promote fixture evidence to live authority.

**TEST-R237-EXAMPLES-DOCUMENT-SRC-MAIN-RS-01 (NotRun pending independent release qualification).** Validate exact selected graph and real local scoped fixture output; verify incompatible selection or input refuses without authoritative result. Actual selected native execution evidence is tracked separately from design status.
