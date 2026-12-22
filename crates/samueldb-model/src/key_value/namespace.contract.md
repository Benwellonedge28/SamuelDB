---
document_id: "SDB-DOC-5DC36BE05F22D97AEC52"
title: "Rust contract: crates/samueldb-model/src/key_value/namespace.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 194
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/key_value/namespace.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/key_value/namespace.contract.md"
implementation_path: "crates/samueldb-model/src/key_value/namespace.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-5DC36BE05F22D97AEC52-9E73E878F3","REQ-5DC36BE05F22D97AEC52-53D0C7ED15","REQ-5DC36BE05F22D97AEC52-R153-01","REQ-5DC36BE05F22D97AEC52-R153-02","REQ-5DC36BE05F22D97AEC52-R155-01","REQ-5DC36BE05F22D97AEC52-R156-01","REQ-5DC36BE05F22D97AEC52-R194-01"]
test_ids: ["TEST-5DC36BE05F22D97AEC52-2B1D6194EB","TEST-5DC36BE05F22D97AEC52-1407B53B47","TEST-5DC36BE05F22D97AEC52-97D40E00E0","TEST-5DC36BE05F22D97AEC52-R153-01","TEST-5DC36BE05F22D97AEC52-R153-02","TEST-5DC36BE05F22D97AEC52-R155-01","TEST-5DC36BE05F22D97AEC52-R156-01","TEST-5DC36BE05F22D97AEC52-R194-01"]
referenced_requirement_ids: ["F15","F16","F38","F39"]
prior_document_sha256: "49d564ac9fa5990cd2e2bebe011637db6c879d84d0b07f5ef45b86023d607902"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ca8b7f3e80b3c68e9e6fb2d3207db685842fec3899a1684300f784b6e189bd97"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-5DC36BE05F22D97AEC52-9E73E878F3","REQ-5DC36BE05F22D97AEC52-53D0C7ED15"],"dependency":["TEST-5DC36BE05F22D97AEC52-97D40E00E0"],"verification":["TEST-5DC36BE05F22D97AEC52-97D40E00E0"]}}
paired_requirement_tests: [{"requirement":"REQ-5DC36BE05F22D97AEC52-R153-01","test":"TEST-5DC36BE05F22D97AEC52-R153-01","status":"NotRun"},{"requirement":"REQ-5DC36BE05F22D97AEC52-R153-02","test":"TEST-5DC36BE05F22D97AEC52-R153-02","status":"NotRun"},{"requirement":"REQ-5DC36BE05F22D97AEC52-R155-01","test":"TEST-5DC36BE05F22D97AEC52-R155-01","status":"NotRun"},{"requirement":"REQ-5DC36BE05F22D97AEC52-R156-01","test":"TEST-5DC36BE05F22D97AEC52-R156-01","status":"NotRun"},{"requirement":"REQ-5DC36BE05F22D97AEC52-R194-01","test":"TEST-5DC36BE05F22D97AEC52-R194-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
---

# Rust contract: crates/samueldb-model/src/key_value/namespace.rs

**Revision 040 controlling candidate:** [Profile](../../../../docs/implementation/195-kv-exact-snapshot-iteration.md) extends the existing contract without changing crate authority.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/key_value/namespace.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed raw identity plus authority scope → stable scoped identifier or lookup

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate domain/length/canonical encoding and keep store incarnation separate; never derive authority from external name

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidIdentity, ScopedNotFound or Denied

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Same raw bytes from wrong namespace cannot validate as target ID
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Model façade, authority and relational binding (R082)

Resolve a namespace name to a typed scoped identity and store incarnation under one pinned catalog view. Deleting and recreating the same printable name cannot revive the old compare-and-set expectation or authorize a stale cursor; namespace equality in display text grants neither key read nor export rights.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindNamespacePointRead takes tenant/snapshot, authorized namespace binding and typed key candidate. Pin namespace object ID, supported exact type and profile before validating key bytes; route once to owner without search or normalized fallback. Fixture empty Bytes key is valid when declared, distinct from empty Text and from verified NotFound; presenting wrong tenant or key type cannot produce credible absence evidence.

## Paired interface R090 · A10

[Integration rule A10](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a10) · [Counterpart](../../../../crates/samueldb-model/src/key_value/mod.contract.md).

A10 → crates/samueldb-model/src/key_value/mod.contract.md. OpenTypedPointRead takes authorized named namespace resolution and exact bound key, then emits scoped point-read request with type and snapshot pinned. No textual fallback or decoding as a different key type. Fixture empty Bytes key and empty Text have distinct identities; wrong type or denied namespace fails before lookup.

## Implementation acceptance R096-MODEL-03

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

In exact qualified D1C KV let tenant A namespace k declare Text keys and tenant B name the same namespace with Bytes keys. A read bound to A/k and Text('m') cannot use B's valid Bytes([6D]) slot or report its existence; assert call trace is one authorized scoped lookup for valid A and zero B probes, with no released name before scope admission and no retained failed namespace pin.

## End-to-end schedule R100-N05-1

[Implementation schedule N05](../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n05) · [Step 2](../../../../crates/samueldb-model/src/key_value/entry.contract.md#end-to-end-schedule-r100-n05-2) · [Step 3](../../../../crates/samueldb-model/src/key_value/mod.contract.md#end-to-end-schedule-r100-n05-3). Documentary acceptance only; not executed.

N05 role 1/3 · Bind D1C KV namespace U@scopeA typed Bytes keys/values to exact generation g and canonical key Bytes([0x7A]); byte-identical Text("z") is wrong type and another scoped U is not an alternate binding. Retain one verified read/put context only under admitted operation authority; reject wrong key before reaching storage.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R100-N05 capture scoped namespace U, pinned generation g, declared Bytes key and exact [7A] proof. Independent typed identity oracle disallows Text("z") and U from another namespace scope despite equal content/name. Require storage-call trace zero on wrong-domain or denied key, no alternate namespace attempt and no retained request/authority handle; successful lookup elsewhere is not evidence.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Require authorized normalized namespace lookup and pinned object generation from catalog owner, then bind exact key/value descriptor and requested operation class. Hand one scoped namespace basis to KV entry/reader through caller without alternative namespace probes or default key typing. Declared key domain mismatch or obsolete scope refuses before provider access, not as apparent key absence.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Scoped namespace/key domain binding establishes which exact namespace may be probed; wrong type or denied namespace refuses without cross-namespace lookup and cannot return verified NotFound. Drop pinned lookup basis after invalidation. Retry needs fresh authorized exact namespace/descriptor and typed key; same display spelling or same bytes across Text/Bytes cannot stand for old scope.

## Master clause reconciliation R119 M09-031

[Pinned master clause M09-031](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L398-L398) · [Reconciliation register](../../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m09-031). Reviewed-partial; design only, runtime NotRun.

Associate each KV namespace with the scoped stable object, kind, exact key/value domains and admitted comparator/profile generation before interpreting keys. Identical Text key bytes in two namespaces are separate point-read addresses even when tenant and display label coincide after renaming. Reusing a namespace label after replacement cannot retarget older handles, and unauthorized namespace cannot be converted into apparent key absence.

## Release qualification relevance R123

[Named release boundaries](../../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

Independently qualified D1C namespace binding: require mode/store/tenant evidence, exact catalog generation and declared Integer/Text/Bytes key orientation before opening typed KV route in the only admitted namespace. Wrong key domain or expired scope is refusal, not NotFound or alternative namespace probe. Exit after synthetic bootstrap and scoped read/open controls agree with [d1c typed embedded profile](../../../../docs/implementation/70-d1c-typed-embedded-profile.md) and [d1c catalog records](../../../../docs/implementation/71-d1c-catalog-records.md); SDL-K1 remains separately qualified.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Authorized namespace descriptor and scoped comparator/domain binding arrive over catalog/schema/core/types/error ownership already allowed. Model returns exact logical namespace operation basis, not MVCC, codec trust or direct provider handle sourced by name. Without current namespace/key domain proof, stop before lookup and never add storage/index/encoding edge to search alternate namespace representations.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-KV-KEYTYPE: first typed D1C namespace U declares Integer key. Exact Integer 7 may bind through pinned U; Text("7") is wrong domain and another same-label U in another scope cannot satisfy lookup. Independent namespace/type/version fixture and zero out-of-scope provider probes are retained; denied key is not verified NotFound.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L29: Model façade, authority and relational binding (R082) | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L63: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L33: Implementation handoff R087 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L15: literal candidate | Review context |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L69: Failure decisions R114 | Review section |
| Serialization | L15: literal candidate | Review context |
| Compatibility | L81: Release qualification relevance R123 | Review section |
| Observability | L57: Implementation sign-off evidence R106 | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L6: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-5DC36BE05F22D97AEC52-9E73E878F3 | 14 | requirement_group |
| REQ-5DC36BE05F22D97AEC52-53D0C7ED15 | 19 | requirement_group |
| TEST-5DC36BE05F22D97AEC52-2B1D6194EB | 24 | evidence_group |
| TEST-5DC36BE05F22D97AEC52-1407B53B47 | 57 | evidence_group |
| TEST-5DC36BE05F22D97AEC52-97D40E00E0 | 93 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L34–39, Implementation handoff R087; L38: BindNamespacePointRead takes tenant/snapshot, authorized namespace binding and typed key candidate. Pin namespace object ID, supported exact type and profile before validating key bytes; route once to owner without search or normalized fallback. Fixture empty Bytes key is valid when declared, distinct from empty Text and from verified NotFound; presenting wrong tenant or key type cannot produce credible absence evidence. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Validate domain/length/canonical encoding and keep store incarnation separate; never derive authority from external name; existing IDs REQ-5DC36BE05F22D97AEC52-9E73E878F3, REQ-5DC36BE05F22D97AEC52-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L88–93, Dependency and authority boundary R128; L92: Authorized namespace descriptor and scoped comparator/domain binding arrive over catalog/schema/core/types/error ownership already allowed. Model returns exact logical namespace operation basis, not MVCC, codec trust or direct provider handle sourced by name. Without current namespace/key domain proof, stop before lookup and never add storage/index/encoding edge to search alternate namespace representations.; existing IDs TEST-5DC36BE05F22D97AEC52-97D40E00E0 | Review applicability and completeness |
| Failure/recovery | L70–75, Failure decisions R114; L74: Scoped namespace/key domain binding establishes which exact namespace may be probed; wrong type or denied namespace refuses without cross-namespace lookup and cannot return verified NotFound. Drop pinned lookup basis after invalidation. Retry needs fresh authorized exact namespace/descriptor and typed key; same display spelling or same bytes across Text/Bytes cannot stand for old scope. | Review applicability and completeness |
| Acceptance evidence | L94–100, Implementation evidence packet R134; L98: V134-KV-KEYTYPE: first typed D1C namespace U declares Integer key. Exact Integer 7 may bind through pinned U; Text("7") is wrong domain and another same-label U in another scope cannot satisfy lookup. Independent namespace/type/version fixture and zero out-of-scope provider probes are retained; denied key is not verified NotFound.; existing IDs TEST-5DC36BE05F22D97AEC52-97D40E00E0 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-5DC36BE05F22D97AEC52-9E73E878F3, REQ-5DC36BE05F22D97AEC52-53D0C7ED15 and existing verification identifiers TEST-5DC36BE05F22D97AEC52-97D40E00E0 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Scoped typed namespace identity with catalog generation → admitted descriptor. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [70-d1c-typed-embedded-profile.md](../../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [71-d1c-catalog-records.md](../../../../docs/implementation/71-d1c-catalog-records.md) · [421-r090-paired-interface-boundary-review.md](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [459-r128-module-dependency-and-authority-round-three.md](../../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md) · [mod.contract.md](mod.contract.md).

### Normative behaviour and paired acceptance

**REQ-5DC36BE05F22D97AEC52-R153-01.** MUST bind store/tenant/incarnation and catalog generation

**TEST-5DC36BE05F22D97AEC52-R153-01 (NotRun; verifies REQ-5DC36BE05F22D97AEC52-R153-01).** same namespace label N in stores A,B: A proof cannot qualify B even with same schema. (NotRun).

**REQ-5DC36BE05F22D97AEC52-R153-02.** MUST preserve declared key-domain orientation independently of key spelling

**TEST-5DC36BE05F22D97AEC52-R153-02 (NotRun; verifies REQ-5DC36BE05F22D97AEC52-R153-02).** Text "1" versus Integer 1 are not aliases; Integer-only namespace refuses Text without converting. (NotRun).

### Applicability and remaining decisions

Independently qualified D1C. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish scoped typed namespace identity with catalog generation under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 155 — G1-V semantic reconciliation

In G1-V, the KV namespace term in this broader model contract denotes a typed KV object handle under the one catalog namespace main, not creation of a second namespace or independent catalog. Bind exact catalog ObjectID, object kind KV, key/value descriptors and captured catalog epoch within the same authorized root/tenant/incarnation. The model wrapper cannot allocate a second ID or qualify a Relation of equal display spelling as KV. Both object kinds share the unique exact-name registry in main. Wider namespace and CAS profiles remain separately gated.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [71-d1c-catalog-records.md](../../../../docs/implementation/71-d1c-catalog-records.md) · [namespace.contract.md](../../../samueldb-catalog/src/namespace.contract.md) · [object.contract.md](../../../samueldb-catalog/src/object.contract.md).

**REQ-5DC36BE05F22D97AEC52-R155-01.** MUST resolve a G1-V KV handle through the single catalog object-name/identity authority under main.

**TEST-5DC36BE05F22D97AEC52-R155-01 (NotRun; verifies REQ-5DC36BE05F22D97AEC52-R155-01).** NotRun: create Relation named X at epoch 1 then request CreateKV X at same main with current epoch; reject collision, preserve frontier/epoch and existing relation. CreateKV x succeeds separately (exact UTF-8), resolve x by returned opaque catalog ID; Relation X cannot bind as KV.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 156 — G1-V semantic reconciliation

The G1-V KV wrapper accepts only the catalog-issued user ObjectID of kind KV with the exact 16-byte nonzero logical payload, admitted opaque incarnation, tenant/main and coherent pinned descriptor. Bytes ...01 remain excluded from user ObjectIDs. A raw logical ObjectID, the same bytes tagged as FieldID, an old retired-instance wrapper or a burned candidate cannot authorize lookup; do not allocate a namespace identity from a name, key bytes or provider path. Successful same-name create after an aborted allocation has the newly issued ObjectID, never the aborted ID. Catalog allocation sequence is unrelated to key comparator, ordinals and data visibility. Existing D1C and optional namespace/CAS semantics remain separate.

Controlling design references: [object_id.contract.md](../../../samueldb-catalog/src/object_id.contract.md) · [object.contract.md](../../../samueldb-catalog/src/object.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [71-d1c-catalog-records.md](../../../../docs/implementation/71-d1c-catalog-records.md) · [namespace.contract.md](../../../samueldb-catalog/src/namespace.contract.md).

**REQ-5DC36BE05F22D97AEC52-R156-01.** MUST consume the catalog-issued KV object identity and authorized incarnation rather than recreating identity in the model namespace.

**TEST-5DC36BE05F22D97AEC52-R156-01 (NotRun; verifies REQ-5DC36BE05F22D97AEC52-R156-01).** NotRun: abort G1-V CreateKV K with issued ID 2, create K under ID 3. Fresh typed KV wrapper binds only ID 3 in matching instance; old candidate ID 2 or matching raw bytes from unrelated incarnation refuse before key seek, no independent namespace registration.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 194 — Scoped design closure

Use exact owner-bound opaque KV descriptor, same Read/epoch/kind/name/type; display spelling is not authority or alternate namespace.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [entry.contract.md](entry.contract.md) · [database.contract.md](../../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-5DC36BE05F22D97AEC52-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-5DC36BE05F22D97AEC52-R194-01 (NotRun; verifies REQ-5DC36BE05F22D97AEC52-R194-01).** Same named KV in unrelated incarnation and Relation kind refuse with zero native Get.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
