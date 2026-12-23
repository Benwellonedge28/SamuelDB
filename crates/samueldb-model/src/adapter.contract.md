---
document_id: "SDB-DOC-4AFC87D8A6711E31EE2D"
title: "Rust contract: crates/samueldb-model/src/adapter.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 218
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-model/src/adapter.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/adapter.contract.md"
implementation_path: "crates/samueldb-model/src/adapter.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4AFC87D8A6711E31EE2D-813FFB0E44","REQ-4AFC87D8A6711E31EE2D-6D2BA34116","REQ-4AFC87D8A6711E31EE2D-R153-01","REQ-4AFC87D8A6711E31EE2D-R153-02","REQ-4AFC87D8A6711E31EE2D-R194-01","REQ-4AFC87D8A6711E31EE2D-R218-01"]
test_ids: ["TEST-4AFC87D8A6711E31EE2D-A2E94225D0","TEST-4AFC87D8A6711E31EE2D-E2DCB101A1","TEST-4AFC87D8A6711E31EE2D-374CE85C3B","TEST-4AFC87D8A6711E31EE2D-R153-01","TEST-4AFC87D8A6711E31EE2D-R153-02","TEST-4AFC87D8A6711E31EE2D-R194-01","TEST-4AFC87D8A6711E31EE2D-R218-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "165f61b09a63583b3f26b3952aeee4a2d833a335a62a4423e64b3a8bfbdc26d8"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e146562b865c1f9b694f22f6f8a2cd9cebb7845d05ba11bdf6b8e0a52e8bedbf"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-4AFC87D8A6711E31EE2D-813FFB0E44","REQ-4AFC87D8A6711E31EE2D-6D2BA34116"],"dependency":["TEST-4AFC87D8A6711E31EE2D-374CE85C3B"],"verification":["TEST-4AFC87D8A6711E31EE2D-374CE85C3B"]}}
paired_requirement_tests: [{"requirement":"REQ-4AFC87D8A6711E31EE2D-R153-01","test":"TEST-4AFC87D8A6711E31EE2D-R153-01","status":"NotRun"},{"requirement":"REQ-4AFC87D8A6711E31EE2D-R153-02","test":"TEST-4AFC87D8A6711E31EE2D-R153-02","status":"NotRun"},{"requirement":"REQ-4AFC87D8A6711E31EE2D-R194-01","test":"TEST-4AFC87D8A6711E31EE2D-R194-01","status":"NotRun"},{"requirement":"REQ-4AFC87D8A6711E31EE2D-R218-01","test":"TEST-4AFC87D8A6711E31EE2D-R218-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
r218_prior_document_sha256: "f7307542ba8cef74c4897ad243b2faf9a6684bc7f971cc91445120360af87aaf"
---

# Rust contract: crates/samueldb-model/src/adapter.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/adapter.rs` · **Owner:** [model authority](../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../docs/implementation/features/F15.md), [F16](../../../docs/implementation/features/F16.md), [F38](../../../docs/implementation/features/F38.md), [F39](../../../docs/implementation/features/F39.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Approved provider and typed request → scoped provider result

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Translate without widening authority; validate each response under negotiated schema/version

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Reject unknown capability before delegation

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Adapter with narrower capabilities must refuse instead of downgrading
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed document and event API boundaries (R082)

Bind consumer authority, model descriptor and declared value/absence/error mapping before provider dispatch. Only a qualified adapter can translate Null versus Missing; a provider with one shared absence token cannot support a model operation that observes both. Distinguish unsupported adaptation, denied use and qualified observed absence without broadening the provider request.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-001](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-001), [M09-062](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-062), [M09-063](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-063), [M09-065](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-065), [M09-066](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-066), [M09-067](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-067), [M09-068](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-068), [M09-070](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-070), [M39-136](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-136).

A custom model adapter accepts registered schema/type/policy/codec/resource capabilities and emits scoped provisional operations with explicit absence/coverage semantics, then delegates authority to the shared kernel. An unqualified adapter cannot cross a descriptor mismatch by serializing to a string, reserve a separate unlimited budget, or conceal missing field provenance. This is a bounded selection boundary, not arbitrary custom-model qualification.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M31-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-001), [M31-002](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-002), [M31-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-003), [M31-007](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m31-007).

Separate logical portability from physical provider and execution capability. Requested exact export must preserve type versions and typed roles of known classical or scientific carriers; archive successful byte integrity cannot alone qualify semantic validation. Fixture storage provided by a new CPU architecture changes neither immutable experiment identity nor simulation/observation provenance.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

AdmitModelAdapter takes an approved provider descriptor, exact inbound/outbound model schema and one requested operation. Verify operation/direction qualification and same authorized model snapshot before calling the provider, then check result representation, typed presence and coverage against the pinned descriptor. Fixture an adapter can preserve a document's absent field or explicit Null exactly, but a backend that replaces both with Null may not advertise exact reads or retain an unchecked translated result.

## Paired interface R090 · A09

[Integration rule A09](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a09) · [Counterpart](../../../crates/samueldb-model/src/model_descriptor.contract.md).

A09 ← crates/samueldb-model/src/model_descriptor.contract.md. ValidateAdaptedResponse compares operation role, exact descriptor generation, logical presence and coverage against frozen basis before giving caller owned typed result. Fixture a response that drops an authorized Missing field into returned Null changes meaning and refuses, even if every received scalar is valid independently.

## Implementation acceptance R097-MODEL-01

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

Supply a qualified D1C adapter with an authorized ascending Text key request over stored keys "bb" and "z"; exact response order is ["bb","z"] despite encoded lengths. A backend returning ["z","bb"] without qualified bounded reorder fails reference parity and may not publish a page or continuation. Check role and footprint before delegate, discard private buffer on failure, and keep base state untouched.

## End-to-end schedule R101-N05-3

[Implementation schedule N05](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n05) · [Step 1](../../../crates/samueldb-model/src/model_descriptor.contract.md#end-to-end-schedule-r101-n05-1) · [Step 2](../../../crates/samueldb-model/src/model.contract.md#end-to-end-schedule-r101-n05-2). Documentary acceptance only; not executed.

N05 role 3/3 · For authorized D1C exact ascending Text fixture keys "ab","z", validate output ordering ["ab","z"] against comparator and coverage. Candidate ["z","ab"] needs a separately qualified bounded reorder or refuses; no cursor or complete page released with stale basis or insufficient footprint proof. No staged write owned by the adapter.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R101-N05 collect the requested D1C exact ascending Text comparator, cut and complete eligible membership, and observed returned keys. An independent raw-payload oracle gives ["ab","z"] despite CV1 length prefix order. Reordered provider input must either use a separately qualified bounded reorder and retain coverage, or refuse; an unchecked page/cursor or relabeled incomplete source blocks adapter signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Consume scoped bound model descriptor, explicit requested operation and separately qualified provider/compatibility evidence through the owner caller. Pin source cut, type/value semantics and authorized footprint before dispatch, then validate returned role/coverage against the same basis. Missing exact semantic parity or wrong generation blocks handoff to the model/consumer; no permissive translation or provider registration from model.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Syntactically valid provider rows can still be out of declared order, wrong snapshot, or missing required coverage. Use separately qualified reorder only where exact reference behavior is proven; otherwise refuse before page/cursor release. Drop private response under revoked/stale scope without wider provider call. Retry via current authorized descriptor and provider proof, not reusing matching visible row payload as eligibility.

## Master clause reconciliation R120 M09-067

[Pinned master clause M09-067](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L450-L450) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m09-067). Reviewed-partial; design only, runtime NotRun.

Carry current source and destination scoped authorization through a cross-model adapter as independent prerequisites for the actual requested use. A valid source read or byte-compatible output does not grant destination commit, cache publication or wider field visibility. Recheck context before ordinary output; revoked scope prevents staging/a visible projection rather than quietly filtering unauthorized fields into an apparently complete exact adapter result.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Independent synthetic D1C typed adapter gate for read operations: exact descriptor, ascending typed key order and pinned provider coverage must agree with the qualified read. Wrong order/context cannot be passed as complete without separately proven bounded reorder; no generic wire/model or mutation capability follows. Reopen and exact typed key/order failure evidence are the exit for this role under [73 d1c rows keys and reads](../../../docs/implementation/73-d1c-rows-keys-and-reads.md).

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Model may depend on types/schema/catalog/core/error to consume scoped shape/identity and binding proofs, not introduce a back edge to query execution, storage or wire transport. Return logical representations and validated response evidence via owning caller/provider port; caller selects approved provider and terminal behavior. If authorized version/order/coverage proof is unavailable, refuse adapter use rather than reaching around authority or filling missing bytes.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-ADAPTER-ORDER: independently sort authorized Text keys "a", "aaa", "b" by raw UTF-8 payload under D1C and compare observed adapter page. An unordered ["a","b","aaa"] without qualified reorder/coverage cannot issue a cursor or complete page. Retain requested comparator edition, exact result order, provider coverage and observed scope-safe refusal.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | L65: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R115 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R125 | Review section |
| Observability | L67: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-4AFC87D8A6711E31EE2D-813FFB0E44 | 12 | requirement_group |
| REQ-4AFC87D8A6711E31EE2D-6D2BA34116 | 17 | requirement_group |
| TEST-4AFC87D8A6711E31EE2D-A2E94225D0 | 22 | evidence_group |
| TEST-4AFC87D8A6711E31EE2D-E2DCB101A1 | 67 | evidence_group |
| TEST-4AFC87D8A6711E31EE2D-374CE85C3B | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R088; L48: AdmitModelAdapter takes an approved provider descriptor, exact inbound/outbound model schema and one requested operation. Verify operation/direction qualification and same authorized model snapshot before calling the provider, then check result representation, typed presence and coverage against the pinned descriptor. Fixture an adapter can preserve a document's absent field or explicit Null exactly, but a backend that replaces both with Null may not advertise exact reads or retain an unchecked  […] | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Translate without widening authority; validate each response under negotiated schema/version; existing IDs REQ-4AFC87D8A6711E31EE2D-813FFB0E44, REQ-4AFC87D8A6711E31EE2D-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R126; L102: Model may depend on types/schema/catalog/core/error to consume scoped shape/identity and binding proofs, not introduce a back edge to query execution, storage or wire transport. Return logical representations and validated response evidence via owning caller/provider port; caller selects approved provider and terminal behavior. If authorized version/order/coverage proof is unavailable, refuse adapter use rather than reaching around authority or filling missing bytes.; existing IDs TEST-4AFC87D8A6711E31EE2D-374CE85C3B | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R115; L84: Syntactically valid provider rows can still be out of declared order, wrong snapshot, or missing required coverage. Use separately qualified reorder only where exact reference behavior is proven; otherwise refuse before page/cursor release. Drop private response under revoked/stale scope without wider provider call. Retry via current authorized descriptor and provider proof, not reusing matching visible row payload as eligibility. | Review applicability and completeness |
| Acceptance evidence | L104–110, Implementation evidence packet R134; L108: V134-ADAPTER-ORDER: independently sort authorized Text keys "a", "aaa", "b" by raw UTF-8 payload under D1C and compare observed adapter page. An unordered ["a","b","aaa"] without qualified reorder/coverage cannot issue a cursor or complete page. Retain requested comparator edition, exact result order, provider coverage and observed scope-safe refusal.; existing IDs TEST-4AFC87D8A6711E31EE2D-374CE85C3B | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-4AFC87D8A6711E31EE2D-813FFB0E44, REQ-4AFC87D8A6711E31EE2D-6D2BA34116 and existing verification identifiers TEST-4AFC87D8A6711E31EE2D-374CE85C3B are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Typed provider request and approved descriptor → scoped verified result. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../docs/implementation/crates/model.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [415-r084-master-authority-and-boundary-audit.md](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [421-r090-paired-interface-boundary-review.md](../../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [model_descriptor.contract.md](model_descriptor.contract.md) · [model.contract.md](model.contract.md).

### Normative behaviour and paired acceptance

**REQ-4AFC87D8A6711E31EE2D-R153-01.** MUST reject unsupported capability instead of narrowing it

**TEST-4AFC87D8A6711E31EE2D-R153-01 (NotRun; verifies REQ-4AFC87D8A6711E31EE2D-R153-01).** Provider A allows point lookup only; request ordered range, no call to A for a downgraded point result. (NotRun).

**REQ-4AFC87D8A6711E31EE2D-R153-02.** MUST verify exact cut and typed key order before admitting results

**TEST-4AFC87D8A6711E31EE2D-R153-02 (NotRun; verifies REQ-4AFC87D8A6711E31EE2D-R153-02).** At c7 keys -2,1,10 delivered 1,-2,10; reject unsorted output unless independently qualified reorder, and never accept c8 rows. (NotRun).

### Applicability and remaining decisions

D1C synthetic adapter reads only. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish typed provider request and approved descriptor under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 158 — G1-V semantic reconciliation

### First G1-V local adapter role
The R153 D1C read applicability remains a later, independently qualified route. For the included G1-V source module in the R157 model/lib register, restrict this branch to qualification of the already admitted typed logical request/result: check current scoped ObjectRef kind and coherent descriptor, retain exact key/value types and key ordering, and verify the caller-provided scoped result proof without calling a concrete provider. The transaction adapter implements the admitted Core EnginePort/StoragePort boundary and obtains physical member/CV1 mapping and exact coverage from its owners; neither this model helper nor importing it may initialize storage, inspect a private provider, create grant evidence, sort unqualified partial data into a successful page, publish an effect, or invoke D1C/native/wire/optional query routes. Return checked owned logical evidence or native scoped refusal, dropping private scratch on error; no separate allocator or codec implementation. This limits the included module to its first-profile role, not a new dependency or runtime ABI. Existing R153 unsupported-range and wrong-cut/order checks apply to the same logical boundary; first G1-V observations are the model R157 and actual transaction integration cases.

Controlling design references: [model.contract.md](model.contract.md) · [lib.contract.md](lib.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 194 — Scoped design closure

Model validates logical point evidence passed by owner, not provider or publication authority; exact identity/kind/type and original cut must match.

Controlling design references: [model.md](../../../docs/implementation/crates/model.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [namespace.contract.md](key_value/namespace.contract.md) · [entry.contract.md](key_value/entry.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-4AFC87D8A6711E31EE2D-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-4AFC87D8A6711E31EE2D-R194-01 (NotRun; verifies REQ-4AFC87D8A6711E31EE2D-R194-01).** Mismatched typed key/domain or wrong cut cannot become NotFound or fallback scan.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 218 — exact local SQL0-Q0 owner binding

**REQ-4AFC87D8A6711E31EE2D-R218-01.** The SQL0-Q0 projection accepts only the actual retained Catalog DescriptorView, after the coordinator checked the exact observed name, ID, same-instance and current object authorization. It projects the existing model shape, never accepts raw descriptor bytes, issues no authority and performs no second lookup. Existing native name/handle resolver is unchanged.

**TEST-4AFC87D8A6711E31EE2D-R218-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Integrated original-reader SQL0-Q0 fixtures exercise exact field/name layout, stable ID refusal and valid pinned read; broad model qualification remains NotRun.

No new package edges, Core gate, provider activation, runtime release, durable/wire format or general query compatibility is granted by this scoped safe-Rust candidate. Prior clauses and design maturity outside this exact profile remain unchanged.
