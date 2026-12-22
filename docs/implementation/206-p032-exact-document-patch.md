---
document_id: "SDB-DOC-C951624CCCB0D883D9E6"
title: "P032: exact typed document patch"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/206-p032-exact-document-patch"
contract_level: 3
design_path: "docs/implementation/206-p032-exact-document-patch.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C951624CCCB0D883D9E6-R196-01"]
test_ids: ["TEST-C951624CCCB0D883D9E6-R196-01"]
referenced_requirement_ids: ["F38","P032"]
prior_document_sha256: "f895dc174b310333365802a890289cae273f474818f0d020c2ee5efdaa2f9a94"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ff234bc7bcd2528d62c4e9e5dab1812285e52a0e8271b35db2401c86c715b1fd"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-C951624CCCB0D883D9E6-R196-01","test":"TEST-C951624CCCB0D883D9E6-R196-01","status":"NotRun"}]
r196_review: {"disposition":"Positive narrow typed fixture design, no actual implementation or live provider/authority","remaining_gate":"Explicit approval of exact MODEL-DOC1-set-proposal typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified."}
---

# P032: exact typed document patch

**Proposed F38 local profile.** Native patch request binds tenant/collection/key, schema/path profile, exact expected visible document revision, writer fence, current authorization, scoped replay key and canonical typed digest. Native segments are explicitly typed Member(exact key) or Index(nonnegative integer); root is the empty path. No inference between key "0" and index 0, special sentinels, wildcards, missing-container growth or Unicode normalization. Optional [JSON Pointer](https://www.rfc-editor.org/rfc/rfc6901.html) and [JSON Patch](https://www.rfc-editor.org/rfc/rfc6902.html) adapters need separate conformance and refuse an unmapped operation rather than advertise full compatibility. No JSON-mediated precision loss or Null/Missing collapse.

Set at root replaces one document value; Remove root is unsupported (use authorized document delete). Set to an object member can create an authorized final member, not an intermediate path. Set to array position replaces an existing element only. Remove requires existing member/element and shifts array tail when applicable. ArrayInsert addresses an existing array plus position in [0,length] and shifts its tail. A set to typed Null keeps presence; Remove yields Missing. Check array indexes, shifts, path depth, typed encodings and allocation budget before accessing/applying. Evaluate ordered steps on a private staged copy; earlier steps change the paths seen by later steps.

Check path-level write permission and scope on each touched location and affected elements, and final schema/visibility before publication. If protected provenance cannot be checked, refuse nondisclosingly. For shifted arrays, require authorized mutation of the affected array region and evaluate destination-index policy, not only the inserted element. Bind exact revision, schema, policy and writer epoch at serialized commit; even disjoint patches from same revision may conflict. Commit new revision, changes and scoped receipt together; any malformed, denied, resource-exhausted or failed step leaves original revision intact. Resolve unknown result with same key/digest and current receipt rights.

Fixtures: Set Null vs Remove; member "0" vs index 0; insert then remove a shifted element; invalid last step publishes none; concurrent distinct edits under same expected revision conflict; lost response resolves once; revoked receipt reveals no protected values.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L7: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L3: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L5: literal candidate | Review context |
| Determinism | L3: literal candidate | Review context |
| Resource safety | L5: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L5: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L3: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L3: literal candidate | Review context |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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


## Revision 196 — Candidate design closure

MODEL-DOC1-set-proposal: This positive reference cell accepts an explicitly constructed finite synthetic immutable typed fixture, already selected eligible fields/objects/coordinates in that fixed fixture scope. It is not a mock EnginePort or fabricated live database proof. Input is an owned/bounded private fixture and its typed descriptor plus exact immutable identity basis, predeclared allowed field-use/operation and finite work/retention grant. Only fixtures whose complete input extent is present in the supplied object can qualify; no arbitrary provider callback, cursor, network, storage, database pin, real authorization token or inferred data coverage. Synthetic fixture permission descriptor is checked before evaluation and output; no public live result, ledger/receipt or current policy claim. Preserve exact typed Value/Presence/comparator roles under original Types/model ownership; borrow immutable input, stage private output and account fallible scratch, comparison limb work, owned result copies and measured logical retained capacity before admission. Check counts/products before host conversion, no semantic precision/size cap. Cancel or inconsistent fixture/failed grant returns error with no partial artifact; dispose scratch independently, immutable input unchanged. On complete result transfer to fixture caller via existing fallible owned return path only, not Core database result release. Live engine selection, actual provider verification/final fence and runtime remain separate. No new source path/manifest or test execution.

Pure staged typed replacement proposal on already fully validated complete immutable Types DocDescriptor/DocValue from DOC1-TYPED. Narrow actual positive operator set Set existing terminal scalar leaf (including explicit Null only if nullable) or existing scalar array slot at typed route; no root shape replacement, remove, insert, missing member growth, index shifts, schema evolution or writer/transaction. Bind all supplied ordered typed path routes via Model typed Member/Index descriptor/authorized fixture prefix and verify existing target terminal before staging; reject ancestor shape changes and non-scalar terminal. Ordered repeated Set same exact leaf means later value wins; no path rebase or alternate identity. Preserve private list of checked leaf replacement descriptors with borrowed immutable source and owned charged replacement scalar values (not model-local recursive tree); iterate original supplied tree in existing deterministic postorder, for each terminal choose last matching exact typed route and feed original/changed child material to existing Types complete constructor to create one new immutable independently charged DocValue. Validation of complete output/descriptor and exact stage identity required before returning proposal, no partial output. Keep original source alive and unchanged, no mutation effect or commit. Type layer must provide approved complete constructor/owned copy and stable borrowed traversal over declared children; if exact safe assembly unavailable hold scope, no direct mutable arena or generic deep clone. Live patch/receipt remains gated.

Select separate default-off model-doc1-set-proposal native library branch only. Preserve existing exact qualified G1-V Model library 13 roles plus 73 transitive owner roles, add only document/document.rs, document/mod.rs, document/path.rs, document/update.rs. Model normal edges types/schema/catalog/core/error unchanged. No extra external/build/dev dependency, provider, host, test target or feature union. Exact selected source list recorded in scope inventory; actual graph NotRun.

For DOC1 only select existing Types edge with separate doc1-typed feature (Types 12 selected source roles including array/map/composite, plus exact 46 inherited roles in coordinated DOC1-TYPED scope). Consume original immutable flat arena views; no baseline Value expansion or CV1, duplicate tree representation or new dependency. Model path uses same approved carrier and resource-owner custody; query fixture selects matching Model and Types branch.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../crates/samueldb-model/Cargo.toml.contract.md) · [document.contract.md](../../crates/samueldb-model/src/document/document.contract.md) · [mod.contract.md](../../crates/samueldb-model/src/document/mod.contract.md) · [path.contract.md](../../crates/samueldb-model/src/document/path.contract.md) · [update.contract.md](../../crates/samueldb-model/src/document/update.contract.md) · [types.md](crates/types.md) · [Cargo.toml.contract.md](../../crates/samueldb-types/Cargo.toml.contract.md) · [lib.contract.md](../../crates/samueldb-types/src/lib.contract.md) · [value.contract.md](../../crates/samueldb-types/src/value.contract.md) · [type_descriptor.contract.md](../../crates/samueldb-types/src/type_descriptor.contract.md) · [map.contract.md](../../crates/samueldb-types/src/map.contract.md) · [array.contract.md](../../crates/samueldb-types/src/array.contract.md) · [composite.contract.md](../../crates/samueldb-types/src/composite.contract.md) · [137-sdl-d1-path-state-and-bounds.md](137-sdl-d1-path-state-and-bounds.md).

**REQ-C951624CCCB0D883D9E6-R196-01.** The selected MODEL-DOC1-set-proposal fixture operation MUST evaluate exact complete supplied typed data and preserve the stated ownership and output boundary.

**TEST-C951624CCCB0D883D9E6-R196-01 (NotRun; verifies REQ-C951624CCCB0D883D9E6-R196-01).** Original map required scalar a=1,b=2. Set a=3, Set a=4 then b=5 gives separately staged complete a4,b5; original unchanged. Set a=Null with nonnullable descriptor, invalid terminal and grant failure during materialization refuse no replacement. Repeated set to existing typed array slot preserves extent. No transaction effect. Governing acceptance checks complete reference output, resource and malformed input refusal; actual execution NotRun.

**Design handoff disposition:** Positive narrow typed fixture design, no actual implementation or live provider/authority.

**Remaining gate:** Explicit approval of exact MODEL-DOC1-set-proposal typed fixture scope; existing owner profiles and selected graph must match. Live provider, scope authorization, durable result/final release and actual runtime remain unqualified..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
