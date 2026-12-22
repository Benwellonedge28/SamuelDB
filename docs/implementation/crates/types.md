---
document_id: "SDB-DOC-A348F852B79094E60FFC"
title: "Implementation contract: samueldb-types"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 196
status: "draft"
implementation_status: "not-assessed"
component: "types"
contract_level: 2
design_path: "docs/implementation/crates/types.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["core","numeric","registry","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-A348F852B79094E60FFC-R148-01","REQ-A348F852B79094E60FFC-R148-02","REQ-A348F852B79094E60FFC-R195-01","REQ-A348F852B79094E60FFC-R196-01"]
test_ids: ["TEST-A348F852B79094E60FFC-EFF5EF978D","TEST-A348F852B79094E60FFC-R148-01","TEST-A348F852B79094E60FFC-R148-02","TEST-A348F852B79094E60FFC-R195-01","TEST-A348F852B79094E60FFC-R196-01"]
referenced_requirement_ids: ["F06","F07","F08","F43","F44","F57"]
prior_document_sha256: "2d3b61d42f0713c2259441940bbcc2d0f4435fe8d2f168db233027e99b341a85"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9578e08c9c8b0caaa8967b0b2cd15ce260b356b3b218112f9fa57a4c4670fb03"
paired_requirement_tests: [{"requirement":"REQ-A348F852B79094E60FFC-R148-01","test":"TEST-A348F852B79094E60FFC-R148-01","status":"NotRun"},{"requirement":"REQ-A348F852B79094E60FFC-R148-02","test":"TEST-A348F852B79094E60FFC-R148-02","status":"NotRun"},{"requirement":"REQ-A348F852B79094E60FFC-R195-01","test":"TEST-A348F852B79094E60FFC-R195-01","status":"NotRun"},{"requirement":"REQ-A348F852B79094E60FFC-R196-01","test":"TEST-A348F852B79094E60FFC-R196-01","status":"NotRun"}]
r195_review: {"disposition":"D4 candidate scoped as specified; owner approval pending","remaining_gate":"Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact DOC1-TYPED design selection. Model must separately qualify path authorization and profile; no public generic nested encoding, persistence or update authority; actual graph/runtime NotRun."}
---

# Implementation contract: samueldb-types

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** TypeId,Value,TypeDescriptor,ComparatorId,FieldId.
**Behavior:** Map typed values and equality/options; distinguish null/missing/tombstone. Register limited extensions.
**Allowed direct internal dependencies:** [core](core.md), [numeric](numeric.md), [registry](registry.md), [error](error.md).
**Feature work:** [F06](../FEATURE-REGISTER.md#f06), [F07](../FEATURE-REGISTER.md#f07), [F08](../FEATURE-REGISTER.md#f08), [F43](../FEATURE-REGISTER.md#f43), [F44](../FEATURE-REGISTER.md#f44), [F57](../FEATURE-REGISTER.md#f57).
**Authority contracts:** [05-numeric-algorithms](../05-numeric-algorithms.md), [08-model-feature-contracts](../08-model-feature-contracts.md).

## Acceptance and failure handling
On same type and comparator/order domain compare consistently; unknown operator must not reinterpret bytes.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-types/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-types/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-types/src/type_id.rs` | **type id:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-types/src/type_descriptor.rs` | **type descriptor:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-types/src/type_version.rs` | **type version:** Define held identity/version/profile for the named contract. Validate input against typed descriptors and return approved immutable scope or explicit incompatibility. | Old/new mismatch, foreign scope, overflow or unavailable required capability rejects without mutation. |
| `crates/samueldb-types/src/value.rs` | **value:** Transform bounded structured values in the named role, using qualified version, encoding and comparator. Return typed invalid/incompatible/budget faults, not an approximate value. | Canonical/typed golden, malformed input, exhausted work and round-trip. |
| `crates/samueldb-types/src/scalar.rs` | **scalar:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-types/src/composite.rs` | **composite:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-types/src/optional.rs` | **optional:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-types/src/reference.rs` | **reference:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-types/src/array.rs` | **array:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-types/src/map.rs` | **map:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-types/src/record.rs` | **record:** Implement scoped lifecycle, typed inputs and owned resource cleanup for the named module. Consume declared ordering and publish only through assigned authority. | Cancel, replay or resume around an interruption; distinguish a proven outcome from unknown and leave no leaked grant. |
| `crates/samueldb-types/src/validation.rs` | **validation:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-types/src/extension.rs` | **extension:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L13: literal candidate | Review context |
| Requirements | L13: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L13: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | L6: literal candidate | Review context |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | L13: literal candidate | Review context |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Extensibility | L14: literal candidate | Review context |
| Configuration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L12: Acceptance and failure handling | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L12: Acceptance and failure handling | Review section |
| Traceability | L16: Planned source and manifests | Review section |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L12: Acceptance and failure handling | Review section |
| Open issues | L14: literal candidate | Review context |
| References | L16: Planned source and manifests | Review section |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-A348F852B79094E60FFC-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Types owner governs registered logical identities, immutable descriptors, exact domain carriers and equality/role checks; direct dependency ceiling core/numeric/registry/error. Numeric owns kernels, encoding owns framing, catalog/schema binds and publishes, model/transaction owns effects.

Controlling and related design paths: [85-g1v-embedded-api-and-snapshots.md](../85-g1v-embedded-api-and-snapshots.md) · [type_descriptor.contract.md](../../../crates/samueldb-types/src/type_descriptor.contract.md) · [type_id.contract.md](../../../crates/samueldb-types/src/type_id.contract.md) · [type_version.contract.md](../../../crates/samueldb-types/src/type_version.contract.md) · [record.contract.md](../../../crates/samueldb-types/src/record.contract.md) · [validation.contract.md](../../../crates/samueldb-types/src/validation.contract.md) · [value.contract.md](../../../crates/samueldb-types/src/value.contract.md) · [M08-composite-and-temporal-types.md](../master-subdesigns/M08-composite-and-temporal-types.md) · [73-d1c-rows-keys-and-reads.md](../73-d1c-rows-keys-and-reads.md) · [472-r141-universal-data-type-catalog-and-contracts.md](../472-r141-universal-data-type-catalog-and-contracts.md) · [numeric.md](numeric.md).

### Normative behaviour and paired verification

**REQ-A348F852B79094E60FFC-R148-01.** MUST expose only qualified exact G1-V roles: Integer/Text/Bytes keys, declared scalar values and explicitly allowed Null only in nullable full rows; no arbitrary composite, extension, temporal or numeric-domain coercion under minimal G1-V. Maintain qualifier and comparator proof.

**TEST-A348F852B79094E60FFC-R148-01 (NotRun; verifies REQ-A348F852B79094E60FFC-R148-01).** Independently inspect typed role table for Integer(-3), Text(aa), Bytes(00), Boolean(false), Decimal(12,-1), Rational(2/3), explicit Null. Only first three key types admitted; standalone Null, arbitrary typed map and Boolean key refuse. Negative admission must show zero provider calls.

**REQ-A348F852B79094E60FFC-R148-02.** MUST keep logical validated type/output independent from physical representation and effect ownership; reject mismatch of pinned descriptor/version/scope, duplicate/missing fields, wrong primary key or unsupported required operation. No fallback to encoded byte ordering, host label alias or guessed edition.

**TEST-A348F852B79094E60FFC-R148-02 (NotRun; verifies REQ-A348F852B79094E60FFC-R148-02).** Under descriptor ordered IDs 7,2,3, compare full row candidate with duplicate ID2, then wrong scope, then correct fields but mismatched separate key. All refuse with no provider staging; positively accepted candidate ordered [7,2,3]. Exact Integer key order -2,1,257 independent of complete frame ordering.

### Applicability and open decisions

Per-owner hierarchy only; broader catalog entries remain conditional; G1-V no durable receipts/storage/network/SQL. Explicit inherited resource, error, registered comparison and Safe Rust contracts.

**Open before D4:** Actual type API/descriptor and comparator registry representation, per-profile target closure, independent codec and row integration fixtures and D4 semantic review remain open.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 195 — Candidate design closure

COLLECTION-LOCAL1 is the proposed private collection family with actual positive typed operations for array/list, tuple/union/Integer set, Text map. Use existing native x86_64-unknown-linux-gnu and edition2021, default-off g1-v Types baseline 9 roles (lib, optional, record, scalar, type_descriptor, type_id, type_version, validation, value) plus only declared optional leaves. Types→Core, Numeric, Registry, Error; Core→Error, Resource, Registry; Registry→Error, Resource; Numeric→Resource, Error; Resource→Error; Error→none. All dependencies existing g1-v defaults off, including Numeric's exact 13 roles, Core 11, Registry 7 (discovery excluded), Resource 8 (priority excluded), Error 7. No direct Types→Resource edge: original resource-owned capabilities via Core narrow re-export. No dev/build/proc-macro/external edges, new source, actual manifest change or target. Private same-leaf unit fixtures, no public Value enum extension. Candidate selectors mutually exclusive and off by default. Actual graph/runtime NotRun. No public Value variants or new codec/descriptor registry. All input scalar values use existing owner and case/shape descriptor witnesses. The local typed operation uses the currently admitted RequestGrant and existing G1vError/resource owners. Validate controlling scope/profile and current clock/stop/grant in the documented native priority before inspecting admitted payload; return only the disposition reached on charged observations. Proved malformed domain uses InvalidValue; unsupported selected operation/profile Unsupported; exact scalar nontermination/inexact as existing; a missed inspection or allocation/work hold is ResourceExhausted, never a guessed semantic result. Native checked counters and fallible Vec/limb backing use exact measured capacity with original RetainedTicket and ChargedBuffer; every independently retained copy has its own held charge. Keep all intermediates and outputs private; peak accounting includes simultaneous live backing, checked before each acquisition. Dispose scratch before refund and retain unresolved custody if disposal unconfirmed. Hold no effectful locks across compute or cleanup; final local transfer rechecks admission and stop, transfers one complete owned result, with no partial publication or inference of database commit. Do not use native float, hidden allocation, infallible allocating Clone, unchecked code, fixed mathematical limits, or provider callbacks. No persistent/external format selected.

Shared local scalar carrier boundary: **COLLECTION-LOCAL1** selector types-collection-local1 adds exactly array.rs, composite.rs, map.rs to baseline Types. Real private immutable carriers for flat existing G1-V scalar values, no recursive Value expansion, tensor/wire/registry activation. Input descriptor witness is caller-admitted immutable ordered scalar domain + nullable bit for each element/field, exact scope/version identity; use existing TypeId/type_version and scalar validation, never match by display. Value remains closed G1-V; private collection carriers are not Values. Element copy obeys existing fallible charged scalar owner copy (Numeric exact scalar, Types Text/Bytes, inline Boolean/Null), no escaped borrowed child; explicit Null only for nullable descriptor. Missing not a Value, refuse missing position/key-value then no constructor result. Original descriptor identity and ordinal metadata immutable and retained. No foreign provider or external format. All operations serial, exact descriptor checks before private transfer.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [array.contract.md](../../../crates/samueldb-types/src/array.contract.md) · [composite.contract.md](../../../crates/samueldb-types/src/composite.contract.md) · [map.contract.md](../../../crates/samueldb-types/src/map.contract.md) · [lib.contract.md](../../../crates/samueldb-types/src/lib.contract.md) · [value.contract.md](../../../crates/samueldb-types/src/value.contract.md) · [87-g1v-resources-errors-and-cv1.md](../87-g1v-resources-errors-and-cv1.md).

**REQ-A348F852B79094E60FFC-R195-01.** Private collection scope MUST not activate public recursive types or grant new dependency/codec.

**TEST-A348F852B79094E60FFC-R195-01 (NotRun; verifies REQ-A348F852B79094E60FFC-R195-01).** Select 12 Types roles (9+3) with inherited Numeric13/Core11/Registry7/Resource8/Error7=58 total paths; unselected extension/reference/temporal remain absent. Positive CL01–03 local results and exact baseline Value semantics unchanged.

**Design handoff disposition:** D4 candidate scoped as specified; owner approval pending.

**Remaining gate:** Owner approval of precise design scope; runtime/build/actual graph NotRun, wider descriptor/encoding not qualified..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Candidate design closure

Types owner defines the new narrowly exposed stable document carrier separate from Value for Model DOC1, all field/child ownership and type proof remain here.

DOC1-TYPED proposed default-off Types selector doc1-typed, implies existing g1-v in Types and selects exactly baseline 9 (lib,optional,record,scalar,type_descriptor,type_id,type_version,validation,value) plus array,map,composite. All other optional Types siblings excluded; no collection-local1 co-selection. Existing direct normal Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none; dependency selectors g1-v defaults off, existing native x86_64-unknown-linux-gnu edition2021. 12 Types + 46 inherited dependency roles =58 exact source roles. Scope exposes only descriptor-qualified DocDescriptor, DocValue and immutable borrowed DocDescView/DocView (semantic names), distinct from baseline closed Value; Model can select exact doc1-typed dependency and own path operations, cannot activate generic public Value, CV1, persistence, schema DDL or provider. No actual source/build/manifest, no runtime test.

Exact grant uses original RequestGrant/RetainedTicket/ChargedBuffer via Core narrow reexport, not direct Types→Resource. Construct under admitted owner scope/profile and descriptor edition. Check current authority/stop/grant before charged inspection; no semantic verdict on uninspected payload. Backing is native checked fallible measured Vec capacity, each independently retained key/leaf/child record charged; preserve charge through complete output transfer. Owned copy requires fresh admission, not allocating Clone. Atomic local construction and transfer; no public partial DocValue, no recursive destructor or unbounded native stack. Dispose private failed arena/child backing before refund; retain unresolved cleanup custody. Scope has arbitrary logical depth/count within actual granted work/host limits, no hardcoded semantic maxima. Serialization N/A local borrowed typed document: public nested codec, storage and external descriptor registry held.

Carrier: DocDescriptor separate immutable arena of descriptor nodes (each has nullable bool, kind Scalar with existing exact scalar descriptor | Object, declared ordered list of distinct checked Text member keys, each child descriptor index and optional flag | Seq with one homogeneous child descriptor index). Object names exact raw UTF8 bytes, canonical member order ascending byte comparison, no name normalization. Descriptor node IDs internal native indices, all child indices < parent index in admitted complete postorder input, root last and every node reachable, no cycles/dangling references; sharing same descriptor subtree allowed because immutable; validate every node and required scalar role using existing owner. Scope/version identity exact, no global ID/format assignment.

DocValue immutable arena separate from descriptor, root last, flat node array with child indices < parent index and exact descriptor node attachment. Value nodes Null (only if descriptor nullable), Scalar(existing immutable exact G1-V Value variant except Null), Object (ordered unique exact Text member key + child index from declared member, no undeclared field), Sequence (ordered child indices of same declared homogeneous child descriptor). Missing is absence of a declared optional member, not node; required member absent invalid. No sharing of actual value nodes within tree; each nonroot index has exactly one incoming parent occurrence, every node reachable, no dangling/cycle. This is tree value semantics with flat arena; descriptor may reuse child descriptors, value children own independent charged copies. Validate complete spans in postorder, recording parent occurrence counts under checked allocated scratch; descriptor-linked type match, scalar validation, optional/required/null checks, declared membership and child type complete before transfer. Objects sort keys by raw UTF8 with charged stable insertion, reject duplicates; sequence retains exact ordinal, not shape conversion. Use flat charged Vec<Node>, Object and Sequence children in their own charged backing; scalar bytes/numeric buffers retain own existing ticket. Drop traverses flat ownership, no recursive value destructor. No source structure mutation.

Accessors: DocDescView.kind/nullable, member_decl(&CheckedText)→Option<MemberDecl {optional,bool child:DocDescView}> only for Object, and seq_child→DocDescView only for Seq; invalid kind typed refusal, undeclared name None but Model treats unknown descriptor per profile, not observed Missing. DocView.state→Null|Scalar(&Value)|Object|Seq; descriptor() exact DocDescView, member(&CheckedText)→Result<Missing|Present(DocView)> only declared exact member on present Object, Missing only when declared optional absent; seq_len returns exact nonnegative count from measured arena using checked u64 on target and exposes no internal index; seq_index(&BigInt canonical nonnegative) compares exact against length before native conversion, returns Missing when >=length else borrowed Present(DocView). Null data never returned as Missing here, wrong container refuses, required absence constructor invalid. Accessors are checked borrowed non-authorizing views, tied to original carrier lifetime. Model ensures prefix/object authorization before any allowlisted accessor, owns Null/Missing descent semantics, typed Member/Index steps and public result release. Scope proof, not key/name string, grants access. Complete clone_owned(&DocValue,admitted grant) creates new independent payload and arena by charged postorder scan preserving witness/attachment/shape, no uncharged copies. Complete constructor also accepts newly assembled private tree input with explicit matching existing descriptor, so a separately authorized Model replacement stage can use it; this does not itself design patch/update effects or permit a write.

Independent default-off Types selectors types-ref-carrier1→reference only, types-ext-opaque1→extension only, types-time-resolve1→temporal_context only; not combined with DOC1-TYPED or prior flat collection. Independent default-off Types local cell selects g1-v baseline nine roles lib,optional,record,scalar,type_descriptor,type_id,type_version,validation,value plus exact named one leaf. No DOC1-TYPED or collection-local1 selector co-selection, no public Value variant. Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none; inherited 46 roles, Types10=56 exact source roles. Native existing x86_64-unknown-linux-gnu edition2021 lib, no dev/build/proc-macro/external/target additions. Independently admitted immutable local synthetic fixture source/registration via Core/Registry; no live registry or public format. Existing original Resource grant via Core reexport, checked measured fallible backing and charged owned copy; scope/profile/stop/current grant before inspection, final complete local transfer recheck. Keep source unchanged, cleanup before refund, unresolved custody retained. No unsafe or mathematical cap; runtime and actual graph NotRun.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [Cargo.toml.contract.md](../../../crates/samueldb-types/Cargo.toml.contract.md) · [value.contract.md](../../../crates/samueldb-types/src/value.contract.md) · [array.contract.md](../../../crates/samueldb-types/src/array.contract.md) · [map.contract.md](../../../crates/samueldb-types/src/map.contract.md) · [composite.contract.md](../../../crates/samueldb-types/src/composite.contract.md) · [type_descriptor.contract.md](../../../crates/samueldb-types/src/type_descriptor.contract.md) · [137-sdl-d1-path-state-and-bounds.md](../137-sdl-d1-path-state-and-bounds.md) · [reference.contract.md](../../../crates/samueldb-types/src/reference.contract.md) · [extension.contract.md](../../../crates/samueldb-types/src/extension.contract.md) · [temporal_context.contract.md](../../../crates/samueldb-types/src/temporal_context.contract.md).

**REQ-A348F852B79094E60FFC-R196-01.** DOC1-TYPED MUST supply one canonical descriptor-associated immutable document arena and narrow scoped Types→Model read/construct interface, without altering baseline Value.

**TEST-A348F852B79094E60FFC-R196-01 (NotRun; verifies REQ-A348F852B79094E60FFC-R196-01).** DT01 descriptor {n optional nullable object {k required Text}, arr required Seq(Integer)} accepts n absent or explicit Null with [] arr; present n:{} invalid; n:{k:Text} valid. No generic CV1 or public baseline variant. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact DOC1-TYPED design selection. Model must separately qualify path authorization and profile; no public generic nested encoding, persistence or update authority; actual graph/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
