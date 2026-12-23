---
document_id: "SDB-DOC-060C6F9F04254E5AB85A"
title: "Rust contract: crates/samueldb-model/src/document/update.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 197
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/document/update.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/document/update.contract.md"
implementation_path: "crates/samueldb-model/src/document/update.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-060C6F9F04254E5AB85A-C6867AC191","REQ-060C6F9F04254E5AB85A-7DB322AFFE","REQ-060C6F9F04254E5AB85A-R152-01","REQ-060C6F9F04254E5AB85A-R152-02","REQ-060C6F9F04254E5AB85A-R165-01","REQ-060C6F9F04254E5AB85A-R193-01","REQ-060C6F9F04254E5AB85A-R196-01","REQ-060C6F9F04254E5AB85A-R196-02","REQ-060C6F9F04254E5AB85A-R197-01"]
test_ids: ["TEST-060C6F9F04254E5AB85A-1190F25CA0","TEST-060C6F9F04254E5AB85A-CC6A21A591","TEST-060C6F9F04254E5AB85A-E7C1DD2897","TEST-060C6F9F04254E5AB85A-R152-01","TEST-060C6F9F04254E5AB85A-R152-02","TEST-060C6F9F04254E5AB85A-R165-01","TEST-060C6F9F04254E5AB85A-R193-01","TEST-060C6F9F04254E5AB85A-R196-01","TEST-060C6F9F04254E5AB85A-R196-02","TEST-060C6F9F04254E5AB85A-R197-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P032","P033","P099"]
prior_document_sha256: "f9a4fa7377436136f98c4232667b9d3a49a0e8a2d87f406fa3ce7ea53f14ef09"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f12ff0bd88e46f911ede0a79765d56802b9f240c0b9b61af1dd1bb62a24b72f8"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-060C6F9F04254E5AB85A-C6867AC191","REQ-060C6F9F04254E5AB85A-7DB322AFFE"],"dependency":["TEST-060C6F9F04254E5AB85A-E7C1DD2897"],"verification":["TEST-060C6F9F04254E5AB85A-E7C1DD2897"]}}
paired_requirement_tests: [{"requirement":"REQ-060C6F9F04254E5AB85A-R152-01","test":"TEST-060C6F9F04254E5AB85A-R152-01","status":"NotRun"},{"requirement":"REQ-060C6F9F04254E5AB85A-R152-02","test":"TEST-060C6F9F04254E5AB85A-R152-02","status":"NotRun"},{"requirement":"REQ-060C6F9F04254E5AB85A-R165-01","test":"TEST-060C6F9F04254E5AB85A-R165-01","status":"NotRun"},{"requirement":"REQ-060C6F9F04254E5AB85A-R193-01","test":"TEST-060C6F9F04254E5AB85A-R193-01","status":"NotRun"},{"requirement":"REQ-060C6F9F04254E5AB85A-R196-01","test":"TEST-060C6F9F04254E5AB85A-R196-01","status":"NotRun"},{"requirement":"REQ-060C6F9F04254E5AB85A-R196-02","test":"TEST-060C6F9F04254E5AB85A-R196-02","status":"NotRun"},{"requirement":"REQ-060C6F9F04254E5AB85A-R197-01","test":"TEST-060C6F9F04254E5AB85A-R197-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive role-level reconciliation; D4 scoped closure pending","remaining_gate":"P032 patch operator registry and whole-document transaction qualification"}
r196_review: {"disposition":"Joint owner scope and private test attachment proposal","remaining_gate":"Actual source and test graph NotRun."}
approved_design_scopes: ["MODEL-DOC1-set-proposal: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-model/src/document/update.rs

**Revision 042 P033:** [Candidate refinement](../../../../docs/implementation/217-p033-document-schema-evolution.md). Existing authority remains controlling.

**Revision 041 P032:** [Controlling candidate refinement](../../../../docs/implementation/206-p032-exact-document-patch.md); no authority transfer.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/document/update.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized document version plus ordered typed patch → staged replacement and version dependency.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Apply patch atomically to the staged document, distinguish remove from set NULL and validate under the whole-document conflict model.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
On bad path or lost version, reject without leaving earlier patch steps visible or merging automatically.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Two patches from the same base editing different fields cannot both assume whole-document replacement won; an invalid second step leaves the committed document unchanged.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed document and event API boundaries (R082)

Run each step against the result of preceding staged steps. ArrayInsert at 0 into [A,B] then Remove Index(1) yields [X,B] if authorized, not [X,A]; authorize the entire affected shifted region, including destination indexes. An invalid final operation discards earlier staged edits and no data fingerprint from the discarded image may be returned as a committed effect.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-017](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-017), [M09-019](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-019).

In native local patch, bind every ordered Member/Index path to the staged version produced by preceding steps, including shift rights and final schema. An authorized Set Null retains the field while Remove makes it absent; an invalid later path rolls back the entire staged patch and returns no successful version. No intermediate container creation, wildcard expansion or inference of JSON Patch conformance.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M09-064](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m09-064), [M09-074](../../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m09-074).

Stage document revision dependency and immutable provisional effect in the shared transaction. A valid patch joined with an endpoint-invalid edge insert leaves both original states intact under a profile qualified for both; a mode not qualified for both refuses before staging. No document-side subcommit on patch constructor success.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

StageTypedPatch takes immutable expected revision, ordered typed steps and writer context; grant effects per touched and shifted region, apply only to private state, then validate final shape and retain a proposal for the transaction authority. Fixture insert at 0 then remove at 1 uses updated indexes, but a denied destination-index shift on the final step discards the staged revision and offers no commit receipt.

## Paired interface R090 · A04

[Integration rule A04](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a04) · [Counterpart](../../../../crates/samueldb-model/src/document/document.contract.md).

A04 ← crates/samueldb-model/src/document/document.contract.md. ProposePatchOnPin takes frozen base revision and scoped writer, validates ordered path effects on a private staging copy, and passes exact expected base/version with proposal to serialization. Fixture two disjoint edits staged against revision 7 may both stage, but the loser after revision 8 publishes must conflict rather than auto-rebase or report an already published patch.

## Implementation acceptance R096-MODEL-02

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

In qualified P032 apply ordered steps ArrayInsert at index 1 then Remove index 2 on [A,B,C] with inserted X; final revision contains [A,X,C]. Fault the final Remove by denying the shifted destination range or using out-of-range index 4: retain original version, zero authoritative patch effects and no terminal receipt fabricated by staging. Independent lists establish exact expected result.

## End-to-end schedule R098-N04-3

[Implementation schedule N04](../../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#n04) · [Step 1](../../../../crates/samueldb-types/src/map.contract.md#end-to-end-schedule-r098-n04-1) · [Step 2](../../../../crates/samueldb-model/src/document/path.contract.md#end-to-end-schedule-r098-n04-2). Documentary acceptance only; not executed.

N04 role 3/3 · In qualified P032 stage ArrayInsert X at docK member "0" index 1, then Remove index 2 from its staged array; result [A,X,C] at docK proposal. Inject revocation after first internal shift or competing docK@8 before publication: entire candidate discarded, original pinned evidence retained only if allowed, zero partial revision. Apply only via exact-basis transaction authority.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For qualified P032 R098-N04 record authorized docK@7 and independent ordered edit oracle: insert X at 1 into [A,B,C], then remove index 2, giving [A,X,C]. Inject after first private shift and again after competing docK@8 commits. Retain old or winning authorized version intact, no partial revision/effect or auto-rebase, and actual private release evidence; final correct display alone cannot qualify atomicity.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Optional P032 starts only after exact document revision, qualified schema/path descriptors, requested effect scope and owner writer evidence. Walk typed steps privately, validate final image and affected permission footprint, then return one logical revision proposal and expected-version evidence through the transaction owner. Missing shift/domain authorization or stale revision refuses without new codec/storage edge or newly qualified write profile.

## Failure decisions R112

[Design review rules](../../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

A rejected prepublication P032 step or stale expected revision discards the entire private patch and leaves original revision unchanged; unknown result after possible publication requires original scoped key/digest resolution rather than a new patch. Retain governed lineage/receipt evidence at the owner, release only private scratch, and do not auto-rebase successful prefix edits or assume abort from a lost reply.

## Master clause reconciliation R117 M09-019

[Pinned master clause M09-019](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L380-L380) · [Reconciliation register](../../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m09-019). Reviewed-partial; design only, runtime NotRun.

For P032, pin authorization of shifted array uses to both old and destination positions, then re-evaluate ordered steps against the staged image. Example if Insert at 0 moves protected element from index 1 to 2, a caller allowed to write 0 and 1 but not the affected destination 2 cannot publish by claiming only one element was inserted. Any refused shift discards the entire private patch; lost decision resolves original key rather than replaying just remaining steps.

## Release qualification relevance R122

[Named release boundaries](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Later P032 candidate: typed patch requires exact authorized revision/path, affected-position permission and atomic commit evidence beyond document read. Missing writer/profile or shift-footprint proof refuses entire private proposal, not silent partial update or generic JSON patch fallback. Exit requires qualified ordered patch, stale revision and lost-reply original-identity controls in [ p032 exact document patch](../../../../docs/implementation/206-p032-exact-document-patch.md); SDL-D1 read remains separately gated.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume qualified typed paths/shape and caller's scoped base/writer/affected-field evidence over existing allowed model interfaces. Ordered private patch validation returns proposed logical effects plus expected version, while transaction owner serializes commit/CAS. No model dependency on transaction, storage or codec to settle outcome; stale original revision or missing shift permission refuses the entire proposal, not trailing patch only.

## Implementation evidence packet R133

[Evidence and remaining work](../../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-P032-SHIFT: qualified exact patch on [K,L,M] inserts X at index 1 then removes index 0, so independent staged result [X,L,M]. Deny write authority for affected destination index 3 on first shift or race newer base version before publication; whole proposal refuses without retained partial revision. Keep original/observed array, ordered steps, touched-region grant and authoritative revision counts; no JSON Patch or read-to-write implication.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-STR-015 · DocumentPatch](../../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-str-015)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R129 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R108 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R087 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L83: Failure decisions R112 | Review section |
| Serialization | L57: literal candidate | Review context |
| Compatibility | L95: Release qualification relevance R122 | Review section |
| Observability | L71: Implementation sign-off evidence R106 | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-060C6F9F04254E5AB85A-C6867AC191 | 16 | requirement_group |
| REQ-060C6F9F04254E5AB85A-7DB322AFFE | 21 | requirement_group |
| TEST-060C6F9F04254E5AB85A-1190F25CA0 | 26 | evidence_group |
| TEST-060C6F9F04254E5AB85A-CC6A21A591 | 71 | evidence_group |
| TEST-060C6F9F04254E5AB85A-E7C1DD2897 | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L48–53, Implementation handoff R087; L52: StageTypedPatch takes immutable expected revision, ordered typed steps and writer context; grant effects per touched and shifted region, apply only to private state, then validate final shape and retain a proposal for the transaction authority. Fixture insert at 0 then remove at 1 uses updated indexes, but a denied destination-index shift on the final step discards the staged revision and offers no commit receipt. | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Apply patch atomically to the staged document, distinguish remove from set NULL and validate under the whole-document conflict model.; existing IDs REQ-060C6F9F04254E5AB85A-C6867AC191, REQ-060C6F9F04254E5AB85A-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L102–107, Dependency and authority boundary R129; L106: Consume qualified typed paths/shape and caller's scoped base/writer/affected-field evidence over existing allowed model interfaces. Ordered private patch validation returns proposed logical effects plus expected version, while transaction owner serializes commit/CAS. No model dependency on transaction, storage or codec to settle outcome; stale original revision or missing shift permission refuses the entire proposal, not trailing patch only.; existing IDs TEST-060C6F9F04254E5AB85A-E7C1DD2897 | Review applicability and completeness |
| Failure/recovery | L84–89, Failure decisions R112; L88: A rejected prepublication P032 step or stale expected revision discards the entire private patch and leaves original revision unchanged; unknown result after possible publication requires original scoped key/digest resolution rather than a new patch. Retain governed lineage/receipt evidence at the owner, release only private scratch, and do not auto-rebase successful prefix edits or assume abort from a lost reply. | Review applicability and completeness |
| Acceptance evidence | L108–113, Implementation evidence packet R133; L112: V133-P032-SHIFT: qualified exact patch on [K,L,M] inserts X at index 1 then removes index 0, so independent staged result [X,L,M]. Deny write authority for affected destination index 3 on first shift or race newer base version before publication; whole proposal refuses without retained partial revision. Keep original/observed array, ordered steps, touched-region grant and authoritative revision counts; no JSON Patch or read-to-write implication.; existing IDs TEST-060C6F9F04254E5AB85A-E7C1DD2897 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-060C6F9F04254E5AB85A-C6867AC191, REQ-060C6F9F04254E5AB85A-7DB322AFFE and existing verification identifiers TEST-060C6F9F04254E5AB85A-E7C1DD2897 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

Model receives exact authorized document version and ordered typed path operations; it derives private staged replacement plus version dependency, leaving transaction commit, authorization decision, schema evolution and physical mutation with their controlling owners.

Related controlling paths: [path.contract.md](path.contract.md) · [206-p032-exact-document-patch.md](../../../../docs/implementation/206-p032-exact-document-patch.md) · [217-p033-document-schema-evolution.md](../../../../docs/implementation/217-p033-document-schema-evolution.md).


**REQ-060C6F9F04254E5AB85A-R152-01.** MUST retain the semantic distinction between a missing member and a present member with typed NULL in staged images and in any dependency or output presented to the caller; invalid later steps discard the entire private sequence, including earlier remove or NULL writes.

**TEST-060C6F9F04254E5AB85A-R152-01 (NotRun; verifies REQ-060C6F9F04254E5AB85A-R152-01).** Document {a:{x:7,y:8}}: remove a.x and set a.y to authorized typed NULL; independently assert x absent and y present-null in the staged image. Append a final operation on an invalid typed path; assert no replacement escapes and the committed x=7,y=8 remains unchanged (NotRun).

**REQ-060C6F9F04254E5AB85A-R152-02.** MUST keep whole-document predecessor identity as the conflict dependency even when the staged patch only changes an unrelated sibling; no merge or independent commit inferred from disjoint field paths.

**TEST-060C6F9F04254E5AB85A-R152-02 (NotRun; verifies REQ-060C6F9F04254E5AB85A-R152-02).** At version v7 {left:1,right:2}, stage patch A setting left=3 and patch B setting right=4. Commit A through the authoritative transaction owner as v8; B's v7 precondition now fails. No fabricated {left:3,right:4} image or successful B receipt before an explicitly new authorized operation (NotRun).

**Applicability:** Native exact typed document patch and separately qualified schema-evolution paths only; no implicit wildcard, JSON Patch, online conversion or cross-model commit promise.

**Open before D4:** Executable model/path and transaction integration fixtures, policy validation of affected paths and exact public error labels remain unverified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Design-only refinement for the named owner and a separately admitted applicable profile. No new representation, provider, dependency, published format, implementation or release maturity is asserted.

Controlling design references: [136-sdl-d1-document-and-hierarchy-profile.md](../../../../docs/implementation/136-sdl-d1-document-and-hierarchy-profile.md) · [206-p032-exact-document-patch.md](../../../../docs/implementation/206-p032-exact-document-patch.md) · [217-p033-document-schema-evolution.md](../../../../docs/implementation/217-p033-document-schema-evolution.md).

**REQ-060C6F9F04254E5AB85A-R165-01.** Patch MUST apply each ordered operation to private candidate state against one original authorized exact whole-document revision and bound schema, then stage once; later step refusal or stale revision discards the entire candidate and cannot return partial modification.

**TEST-060C6F9F04254E5AB85A-R165-01 (NotRun; verifies REQ-060C6F9F04254E5AB85A-R165-01).** NotRun: Remove key A, set key B to NULL, then traverse a scalar in step three; original A/B unchanged and no patch commit receipt.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Validate patch in original order against a privately staged representation. Failure after staging an earlier valid step discards all private edits; publication checks original version rather than adopting a newer value. This is a design clarification of the named role, not a new runtime capability.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [217-p033-document-schema-evolution.md](../../../../docs/implementation/217-p033-document-schema-evolution.md) · [206-p032-exact-document-patch.md](../../../../docs/implementation/206-p032-exact-document-patch.md) · [F15.md](../../../../docs/implementation/features/F15.md) · [F16.md](../../../../docs/implementation/features/F16.md).

**REQ-060C6F9F04254E5AB85A-R193-01.** Validate patch in original order against a privately staged representation; preserve the declared owner boundary and do not publish an unqualified result.

**TEST-060C6F9F04254E5AB85A-R193-01 (NotRun; verifies REQ-060C6F9F04254E5AB85A-R193-01).** Apply set-null then malformed second step, and separately remove existing value; first case retains original document, second distinguishes absent from null.

**Design handoff disposition:** Substantive role-level reconciliation; D4 scoped closure pending.

**Remaining qualification gate:** P032 patch operator registry and whole-document transaction qualification.

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

MODEL-DOC1-set-proposal: Implement ordered existing scalar Set proposal via original Types DocDescriptor and immutable DocValue borrowed source, validate terminal routes and staged replacements, construct complete new typed tree with owner constructor. No Remove/Insert/growth/root reset or writer authority.
This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

For DOC1 only select existing Types edge with separate doc1-typed feature (Types 12 selected source roles including array/map/composite, plus exact 46 inherited roles in coordinated DOC1-TYPED scope). Consume original immutable flat arena views; no baseline Value expansion or CV1, duplicate tree representation or new dependency. Model path uses same approved carrier and resource-owner custody; query fixture selects matching Model and Types branch.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [206-p032-exact-document-patch.md](../../../../docs/implementation/206-p032-exact-document-patch.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [document.contract.md](document.contract.md) · [mod.contract.md](mod.contract.md) · [path.contract.md](path.contract.md) · [types.md](../../../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../../../samueldb-types/Cargo.toml.contract.md) · [lib.contract.md](../../../samueldb-types/src/lib.contract.md) · [value.contract.md](../../../samueldb-types/src/value.contract.md) · [type_descriptor.contract.md](../../../samueldb-types/src/type_descriptor.contract.md) · [map.contract.md](../../../samueldb-types/src/map.contract.md) · [array.contract.md](../../../samueldb-types/src/array.contract.md) · [composite.contract.md](../../../samueldb-types/src/composite.contract.md) · [137-sdl-d1-path-state-and-bounds.md](../../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md).

**REQ-060C6F9F04254E5AB85A-R196-01.** This document/update role MUST implement its stated exact positive fixture semantics, preserve exact typed source context and return no unqualified or partial result.

**TEST-060C6F9F04254E5AB85A-R196-01 (NotRun; verifies REQ-060C6F9F04254E5AB85A-R196-01).** Two sets of same leaf followed by another leaf produce last values in new immutable tree while original remains unchanged; wrong typed leaf/Null or failed full allocation returns no replacement proposal. Actual implementation acceptance NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact MODEL-DOC1-set-proposal typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

Propose one private cfg(test) child attachment of tests/integration/typed_document_patch.rs (relative ../../../../tests/integration/typed_document_patch.rs) to crates/samueldb-model/src/document/update.rs only under exact named model-doc1-set-proposal unit selector. Same Rev196 owner proposal MODEL-DOC1-set-proposal plus DOC1-TYPED and this test attachment require JOINT explicit approval; no previously approved public runtime role or graph broadened. Preserve prior owner inline fixtures. No separate Cargo target, edges, new path, public exposure, or ordinary module inclusion; reject duplicate same-path target.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [typed_document_patch.contract.md](../../../../tests/integration/typed_document_patch.contract.md).

**REQ-060C6F9F04254E5AB85A-R196-02.** crates/samueldb-model/src/document/update.contract.md MUST select only exact private tests/integration/typed_document_patch.rs source under model-doc1-set-proposal and never export it.

**TEST-060C6F9F04254E5AB85A-R196-02 (NotRun; verifies REQ-060C6F9F04254E5AB85A-R196-02).** NotRun: validate model-doc1-set-proposal ordinary versus unit source graph; duplicate separate tests/integration/typed_document_patch.rs target or ordinary include fails.

**Design handoff disposition:** Joint owner scope and private test attachment proposal.

**Remaining gate:** Actual source and test graph NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-model/src/document/update.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): MODEL-DOC1-set-proposal. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [343-r050-file-contract-readiness-gate.md](../../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-060C6F9F04254E5AB85A-R197-01.** Preserve exact approved role crates/samueldb-model/src/document/update.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-060C6F9F04254E5AB85A-R197-01 (NotRun; verifies REQ-060C6F9F04254E5AB85A-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-model/src/document/update.contract.md membership and scope MODEL-DOC1-set-proposal with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — selected native fixture implementation

Validate all ordered existing scalar Set operations including overwritten invalid values, coalesce only by opaque original node identity, and delegate complete immutable typed rebuild to Types. No root reset, insertion, growth, removal or public writer authority.

**REQ-R236-SRC-DOCUMENT-UPDATE-RS-01.** Preserve the exact selected private fixture obligation above using approved owner interfaces and explicit checked grant custody; no live authority follows.

**TEST-R236-SRC-DOCUMENT-UPDATE-RS-01 (NotRun pending independent release qualification).** Compare exact selected native graph, strict Clippy and direct fixture outcomes; verify refused scope, shape or malformed input retains no partial authoritative result. Local independent execution evidence is tracked separately; prior design and qualification states are preserved.


## Revision 237 — approved fixture-only graph correction

Attach exactly existing tests/integration/typed_document_patch.rs only as private cfg(test) child under model-doc1-set-proposal + explicit model-fixture-verification; ordinary graph and public exports unchanged.

The explicit owner-approved verification graph is separate from ordinary and default selections. Local execution evidence remains separate from release qualification (NotRun). No live authority, unsupported scope or new production capability.
