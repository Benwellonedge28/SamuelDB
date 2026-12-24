---
document_id: "SDB-DOC-4D35ADA55A7AA5FF2866"
title: "Rust contract: crates/samueldb-types/src/type_descriptor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 247
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-types/src/type_descriptor.rs"
contract_level: 4
design_path: "crates/samueldb-types/src/type_descriptor.contract.md"
implementation_path: "crates/samueldb-types/src/type_descriptor.rs"
parent_contract: "docs/implementation/crates/types.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-4D35ADA55A7AA5FF2866-813FFB0E44","REQ-4D35ADA55A7AA5FF2866-6D2BA34116","REQ-4D35ADA55A7AA5FF2866-R148-01","REQ-4D35ADA55A7AA5FF2866-R148-02","REQ-4D35ADA55A7AA5FF2866-R158-01","REQ-4D35ADA55A7AA5FF2866-R196-01","REQ-4D35ADA55A7AA5FF2866-R223-01","REQ-4D35ADA55A7AA5FF2866-R247-01"]
test_ids: ["TEST-4D35ADA55A7AA5FF2866-A2E94225D0","TEST-4D35ADA55A7AA5FF2866-1559B87472","TEST-4D35ADA55A7AA5FF2866-FCECD3959D","TEST-4D35ADA55A7AA5FF2866-R148-01","TEST-4D35ADA55A7AA5FF2866-R148-02","TEST-4D35ADA55A7AA5FF2866-R158-01","TEST-4D35ADA55A7AA5FF2866-R196-01","TEST-4D35ADA55A7AA5FF2866-R223-01","TEST-4D35ADA55A7AA5FF2866-R247-01"]
referenced_requirement_ids: ["F08","F43","F68","P003","P099"]
prior_document_sha256: "2b344940d904cad0207800c271dd30cea6b3adea988554025e5e10c3d1b23b9b"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "bedd3fa3c41a58ad181ea846142153752cea93cf0cc7db7049d5c7c0ec5b8553"
paired_requirement_tests: [{"requirement":"REQ-4D35ADA55A7AA5FF2866-R148-01","test":"TEST-4D35ADA55A7AA5FF2866-R148-01","status":"NotRun"},{"requirement":"REQ-4D35ADA55A7AA5FF2866-R148-02","test":"TEST-4D35ADA55A7AA5FF2866-R148-02","status":"NotRun"},{"requirement":"REQ-4D35ADA55A7AA5FF2866-R158-01","test":"TEST-4D35ADA55A7AA5FF2866-R158-01","status":"NotRun"},{"requirement":"REQ-4D35ADA55A7AA5FF2866-R196-01","test":"TEST-4D35ADA55A7AA5FF2866-R196-01","status":"NotRun"},{"requirement":"REQ-4D35ADA55A7AA5FF2866-R223-01","test":"TEST-4D35ADA55A7AA5FF2866-R223-01","status":"NotRun"},{"requirement":"REQ-4D35ADA55A7AA5FF2866-R247-01","test":"TEST-4D35ADA55A7AA5FF2866-R247-01","status":"NotRun"}]
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact DOC1-TYPED design selection. Model must separately qualify path authorization and profile; no public generic nested encoding, persistence or update authority; actual graph/runtime NotRun."}
---

# Rust contract: crates/samueldb-types/src/type_descriptor.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-types/src/type_descriptor.rs` · **Owner:** [types authority](../../../docs/implementation/crates/types.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F43](../../../docs/implementation/features/F43.md), [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
A type ID/version, structural shape and qualified comparator/context yield an immutable TypeDescriptor.

This file operates inside the types boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate child arity and descriptors before advertising comparability, and bind nullable and display-scale behavior explicitly.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown required child type or absent comparator cannot be promoted into ordered key support.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** A custom type without a qualified comparator may transport opaquely where allowed but cannot build an ordered key.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Typed values, shape and ownership (R081)

Resolve child descriptors by exact identity, edition and admitted operation; advertise storage, equality, ordering and conversion qualification independently. Recursive declarations are not permission for unbounded validation: accept them only in a profile with explicit bounded traversal rules, and reject unresolved children before typed interpretation. Fixture: a descriptor can support equality and encoding without an ordered-key comparator, and may not acquire one from its parent.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M08-045](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-045), [M08-048](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-048), [M08-051](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-051), [M08-052](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m08-052).

Freeze descriptor shape/metadata and pin comparator identity if the type has meaningful comparison. Index use and query operator applicability are separate opt-in qualifications, with equality/order exactness checked against the registered key domain. An opaque blob with dedicated equality may still reject ordering and sorted index admission.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#num). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

BindScalarOperation takes authorized descriptor snapshot, logical type/profile version, requested operation and admitted comparator; returns a pinned typed operation binding. Bind D1C declared Integer/Text/Bytes key order only, compare complete CV1 identity only for typed equality where required, not ordering. Fixture a canonical Boolean value validates but cannot gain key access, and a decimal appearing parseable still cannot bind a D1C comparator for a key.

## Paired interface R091 · G04

[Integration rule G04](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#g04) · [Counterpart](../../../crates/samueldb-types/src/validation.contract.md).

G04 → crates/samueldb-types/src/validation.contract.md. BindTypeCheckPlan(immutableDescriptor,profile,operation) freezes required member IDs, exact typing/nullability and approved bounds policy before checking any value. A plan authorizes a validation strategy but is not evidence that a payload passed. Fixture canonical Boolean is an admitted value type yet cannot flow through an Integer-only key plan.

## Implementation acceptance R097-MODEL-20

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#model). This card is proposed; implementation and runtime observation remain unverified.

For D1C declared Boolean value descriptor, canonical true qualifies a non-key value slot. Bind same descriptor as a primary-key comparator: unsupported even if true has canonical bytes. Evaluation before descriptor proof is forbidden; assert zero key comparison/query call and no staging ownership on failed request, while successful value validation remains distinguishable from order qualification.

## End-to-end schedule R100-N02-3

[Implementation schedule N02](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n02) · [Step 1](../../../crates/samueldb-numeric/src/precision.contract.md#end-to-end-schedule-r100-n02-1) · [Step 2](../../../crates/samueldb-numeric/src/bigfloat.contract.md#end-to-end-schedule-r100-n02-2). Documentary acceptance only; not executed.

N02 role 3/3 · Accept completed rounded candidate only under the exact recorded P003 edition, bounded exponent and explicit output type. A candidate carrying current p=4 or compared as exact unrounded Rational 19/8 cannot be rebound under p=3 just because the profile family is known. Reject context substitution before result ownership and no rounded computation enters G1-V/D1C as exact scalar.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

For R100-N02 retain exact P003 type edition and p=3, finite exponent policy and ties-even from admitted descriptor, independently confirm 19/8 rounds to valid typed 5/2. Offer a result carrying p=4 or absent context with equivalent display: no same-type witness or output. Typed descriptor validation alone cannot qualify the arithmetic route, and accidental admission into exact G1-V/D1C scalar classes is a blocker.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Require canonical type identity/version from the type/registry seam, caller's scoped pinned model/schema basis and explicit profile operation. Validate qualifier, child arity and type/comparator applicability before binding typed value or field checks. Return the immutable type descriptor/eligible operation to validation, not a catalog mutation. Readable metadata, opaque carrier and semantic order are separate; absence of eligible operation/comparator blocks key or ordered use.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A type may have proven inspection or equality but no ordering comparator, and absent key eligibility cannot be filled by canonical byte order. Refuse the requested semantic operation before constructing an order/key handle and discard private binding while preserving authorized metadata. Retry with a separately qualified comparator context or a different explicit operation, never with descriptor display identity as proof.

## Master clause reconciliation R118 M08-048

[Pinned master clause M08-048](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L346-L346) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m08-048). Reviewed-partial; design only, runtime NotRun.

Qualify comparison by operation, not merely presence of a comparator ID field. A descriptor can admit equality for typed predicates while declining total order and ordered key use; entering a key binding needs its distinct profile and ordering proof. For example D1C Boolean value equality does not qualify Boolean primary order. Unavailable context must remain a refusal, not comparison of canonical frames or use of display ordering.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V required for complete typed fields and exact eligible operation binding. A type that admits a scalar does not thereby obtain key comparator, cast or extension behavior; missing profile/descriptor/comparator evidence blocks the requested operation rather than choosing a generic comparator. Exit once first narrow descriptor set and key eligibility, generation and exact domain controls hold under [ r051 first implementation handoff](../../../docs/implementation/349-r051-first-implementation-handoff.md) and [g1v embedded api and snapshots](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Build descriptors from the exact registered identity/edition and qualified operation context delivered through registry/core, keeping numeric value kernels in the numeric dependency. Types must not load schema/catalog/encoding to install meanings or a second comparator authority. Missing required child/edition or comparator proof can leave separately authorized metadata inspection but blocks semantic validation/order, not a guessed order from encoded bytes.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1-V specimen V131-TYPE-ROLE: declare an admitted relation with Bytes key and Boolean value cell, verify qualified exact Bytes key comparison and explicit FALSE Boolean admission. Attempt declaring Boolean as key under same profile; require refusal before owner stage. Record independently matched type-to-role matrix and scoped descriptor generation, without treating canonical Boolean encoding as a key comparator.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-PRI-020 · Primitive Text collation qualifier](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-020)
- [TYPE-EXT-003 · Type descriptor](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-003)
- [TYPE-EXT-007 · Semantic comparator identity](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-007)
- [TYPE-EXT-013 · Enumeration value](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-013)
- [TYPE-EXT-019 · UuidValue](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-ext-019)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-4D35ADA55A7AA5FF2866-813FFB0E44 | 12 | requirement_group |
| REQ-4D35ADA55A7AA5FF2866-6D2BA34116 | 17 | requirement_group |
| TEST-4D35ADA55A7AA5FF2866-A2E94225D0 | 22 | evidence_group |
| TEST-4D35ADA55A7AA5FF2866-1559B87472 | 61 | evidence_group |
| TEST-4D35ADA55A7AA5FF2866-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume exact registered TypeId+edition, shape/field constraints, current role/profile proof and qualified comparator/context; construct immutable descriptor candidate or refusal. Types validates structure, not catalog installation or comparator registration.

Controlling and related design paths: [types.md](../../../docs/implementation/crates/types.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [M08-composite-and-temporal-types.md](../../../docs/implementation/master-subdesigns/M08-composite-and-temporal-types.md) · [472-r141-universal-data-type-catalog-and-contracts.md](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md) · [type_id.contract.md](type_id.contract.md) · [type_version.contract.md](type_version.contract.md) · [validation.contract.md](validation.contract.md) · [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [registry.md](../../../docs/implementation/crates/registry.md).

### Normative behaviour and paired verification

**REQ-4D35ADA55A7AA5FF2866-R148-01.** MUST validate descriptor shape, child arity and exact domain, permitted nullable state and comparator proof before advertising value/key roles. No ordering inferred from a codec or opaque type; G1-V only Integer/Text/Bytes ordered key.

**TEST-4D35ADA55A7AA5FF2866-R148-01 (NotRun; verifies REQ-4D35ADA55A7AA5FF2866-R148-01).** Construct admitted Bytes key and nullable Decimal value descriptor; valid. Change key to Decimal or Boolean or remove comparator proof while leaving valid wire codec: value metadata may inspect separately, ordered key declaration refuses before staging.

**REQ-4D35ADA55A7AA5FF2866-R148-02.** MUST pin exact version/role/context evidence; unresolved required child, stale edition or incompatible shape must not be repaired by lookup of similarly named descriptor. Descriptor construction cannot publish catalog or reactivate registry.

**TEST-4D35ADA55A7AA5FF2866-R148-02 (NotRun; verifies REQ-4D35ADA55A7AA5FF2866-R148-02).** Descriptor T/v1 with two children, second required child ID C; submit T/v2 same display name with unresolved C or extra child, refuse semantic construction, no catalog callbacks. Prior immutable T/v1 remains unchanged.

### Applicability and open decisions

Descriptor metadata inspection may remain separately allowed; wider types/comparators/opaque roles only admitted by qualified profile. Catalog/schema own names, bindings, publication; encoding owns bytes.

**Open before D4:** Exact descriptor API and independently qualified comparator registry and role table must pass source/runtime gate.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 158 — G1-V semantic reconciliation

First G1-V declared role set uses precisely the existing 73 logical codes 1 Integer, 2 Decimal, 3 Rational, 4 Text, 5 Bytes, 6 Boolean. These are existing profile-local declared type codes, neither global TypeID assignments nor CV1 tag numbers. Null is explicit Value only in nullable field, never key or standalone KV value; complete Record is descriptor-bound shape, not seventh scalar. Key comparators exist only for Integer signed mathematical order and Text/Bytes payload lexicographic order within declared domain. No cross-type or other ordering claimed. Existing owner-reviewed static profile binding supplies exact built-in descriptor edition/operation context; resolve code only with that binding and current scope, do not allocate global TypeID or infer edition from code, name, codec tags or compiled branch. Unknown code, wrong edition/role or unsupported comparator refuses before semantic value transfer or scan. Presentation scale not inferred from normalized Decimal. Wider registry/extension profiles remain gated.

Controlling design references: [73-d1c-rows-keys-and-reads.md](../../../docs/implementation/73-d1c-rows-keys-and-reads.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [type_id.contract.md](type_id.contract.md) · [type_version.contract.md](type_version.contract.md) · [value.contract.md](value.contract.md) · [comparison.contract.md](../../samueldb-numeric/src/comparison.contract.md) · [registry.contract.md](../../samueldb-registry/src/registry.contract.md).

**REQ-4D35ADA55A7AA5FF2866-R158-01.** MUST qualify initial declared type by its selected static profile-local code/context and permit key ordering only in exact approved domains.

**TEST-4D35ADA55A7AA5FF2866-R158-01 (NotRun; verifies REQ-4D35ADA55A7AA5FF2866-R158-01).** NotRun: code 1,4,5 admit exact key comparators; 2,3,6 and Null as key refuse. Unknown code and matching display name but unqualified edition refuse. Decimal code 2 is not CV1 tag and cannot inherit Integer comparator.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 196 — Candidate design closure

DocDescriptor is separate from existing exact scalar descriptor role; every document scalar node reuses checked scalar descriptor and own nullable flag. Child IDs checked postorder, scope/version exact. Borrowed descriptor access provides declared member/optional/child independent of current value presence.

DOC1-TYPED proposed default-off Types selector doc1-typed, implies existing g1-v in Types and selects exactly baseline 9 (lib,optional,record,scalar,type_descriptor,type_id,type_version,validation,value) plus array,map,composite. All other optional Types siblings excluded; no collection-local1 co-selection. Existing direct normal Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none; dependency selectors g1-v defaults off, existing native x86_64-unknown-linux-gnu edition2021. 12 Types + 46 inherited dependency roles =58 exact source roles. Scope exposes only descriptor-qualified DocDescriptor, DocValue and immutable borrowed DocDescView/DocView (semantic names), distinct from baseline closed Value; Model can select exact doc1-typed dependency and own path operations, cannot activate generic public Value, CV1, persistence, schema DDL or provider. No actual source/build/manifest, no runtime test.

Exact grant uses original RequestGrant/RetainedTicket/ChargedBuffer via Core narrow reexport, not direct Types→Resource. Construct under admitted owner scope/profile and descriptor edition. Check current authority/stop/grant before charged inspection; no semantic verdict on uninspected payload. Backing is native checked fallible measured Vec capacity, each independently retained key/leaf/child record charged; preserve charge through complete output transfer. Owned copy requires fresh admission, not allocating Clone. Atomic local construction and transfer; no public partial DocValue, no recursive destructor or unbounded native stack. Dispose private failed arena/child backing before refund; retain unresolved cleanup custody. Scope has arbitrary logical depth/count within actual granted work/host limits, no hardcoded semantic maxima. Serialization N/A local borrowed typed document: public nested codec, storage and external descriptor registry held.

Carrier: DocDescriptor separate immutable arena of descriptor nodes (each has nullable bool, kind Scalar with existing exact scalar descriptor | Object, declared ordered list of distinct checked Text member keys, each child descriptor index and optional flag | Seq with one homogeneous child descriptor index). Object names exact raw UTF8 bytes, canonical member order ascending byte comparison, no name normalization. Descriptor node IDs internal native indices, all child indices < parent index in admitted complete postorder input, root last and every node reachable, no cycles/dangling references; sharing same descriptor subtree allowed because immutable; validate every node and required scalar role using existing owner. Scope/version identity exact, no global ID/format assignment.

DocValue immutable arena separate from descriptor, root last, flat node array with child indices < parent index and exact descriptor node attachment. Value nodes Null (only if descriptor nullable), Scalar(existing immutable exact G1-V Value variant except Null), Object (ordered unique exact Text member key + child index from declared member, no undeclared field), Sequence (ordered child indices of same declared homogeneous child descriptor). Missing is absence of a declared optional member, not node; required member absent invalid. No sharing of actual value nodes within tree; each nonroot index has exactly one incoming parent occurrence, every node reachable, no dangling/cycle. This is tree value semantics with flat arena; descriptor may reuse child descriptors, value children own independent charged copies. Validate complete spans in postorder, recording parent occurrence counts under checked allocated scratch; descriptor-linked type match, scalar validation, optional/required/null checks, declared membership and child type complete before transfer. Objects sort keys by raw UTF8 with charged stable insertion, reject duplicates; sequence retains exact ordinal, not shape conversion. Use flat charged Vec<Node>, Object and Sequence children in their own charged backing; scalar bytes/numeric buffers retain own existing ticket. Drop traverses flat ownership, no recursive value destructor. No source structure mutation.

Accessors: DocDescView.kind/nullable, member_decl(&CheckedText)→Option<MemberDecl {optional,bool child:DocDescView}> only for Object, and seq_child→DocDescView only for Seq; invalid kind typed refusal, undeclared name None but Model treats unknown descriptor per profile, not observed Missing. DocView.state→Null|Scalar(&Value)|Object|Seq; descriptor() exact DocDescView, member(&CheckedText)→Result<Missing|Present(DocView)> only declared exact member on present Object, Missing only when declared optional absent; seq_len returns exact nonnegative count from measured arena using checked u64 on target and exposes no internal index; seq_index(&BigInt canonical nonnegative) compares exact against length before native conversion, returns Missing when >=length else borrowed Present(DocView). Null data never returned as Missing here, wrong container refuses, required absence constructor invalid. Accessors are checked borrowed non-authorizing views, tied to original carrier lifetime. Model ensures prefix/object authorization before any allowlisted accessor, owns Null/Missing descent semantics, typed Member/Index steps and public result release. Scope proof, not key/name string, grants access. Complete clone_owned(&DocValue,admitted grant) creates new independent payload and arena by charged postorder scan preserving witness/attachment/shape, no uncharged copies. Complete constructor also accepts newly assembled private tree input with explicit matching existing descriptor, so a separately authorized Model replacement stage can use it; this does not itself design patch/update effects or permit a write.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [value.contract.md](value.contract.md) · [array.contract.md](array.contract.md) · [map.contract.md](map.contract.md) · [composite.contract.md](composite.contract.md) · [137-sdl-d1-path-state-and-bounds.md](../../../docs/implementation/137-sdl-d1-path-state-and-bounds.md).

**REQ-4D35ADA55A7AA5FF2866-R196-01.** Descriptor construction MUST reject duplicate declared Text names, malformed child relation, unavailable scalar role and incompatible edition without publishing partial descriptor.

**TEST-4D35ADA55A7AA5FF2866-R196-01 (NotRun; verifies REQ-4D35ADA55A7AA5FF2866-R196-01).** DTD01 declare raw names C3 A9 and 65 CC81 as distinct, exact duplicates invalid; child index self/backedge invalid; scoped descriptor of another version cannot create value. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact DOC1-TYPED design selection. Model must separately qualify path authorization and profile; no public generic nested encoding, persistence or update authority; actual graph/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev223 — D1C-ID1 shared typed prerequisite

**REQ-4D35ADA55A7AA5FF2866-R223-01.** Separate DurableTypeDescriptor borrows exact current Core DurableAttempt with independently qualified durable capability, explicit declared type and role; rejects historical Resolve and unavailable authority. Caller must independently admit actual descriptor shape and scope; this is a structural binding only, no actual Catalog layout or permission. G1-V EffectiveCapabilities accepts only exact selected volatile profile, role and edition, never converts to durable. Private descriptor fields deny caller fabrication.

**TEST-4D35ADA55A7AA5FF2866-R223-01 (verifies REQ-4D35ADA55A7AA5FF2866-R223-01).** Compile-negative forged descriptor; selected mode3 compilation with actual Core accessors, original G1V regression. Actual provider-authorized durable layout and native execution are held. Actual integrated evidence is recorded separately.


## Revision 247 — Exact original historical field type binding

**REQ-4D35ADA55A7AA5FF2866-R247-01.** `HistoricalFixtureTypeDescriptor::bind` accepts actual original Core HistoryFixtureAttempt, immutable field ID in exact original projection once, explicit declared domain and nullability, and exact current grant. This structural candidate is separate from existing ordinary DurableTypeDescriptor and cannot authorize a catalog/source. Query MUST compare declared field metadata against exact original canonical descriptor. Validate exact backing lineage and current gate, pair must have same original instance/scope, distinct attempt lineage, same field/domain/nullability; no raw ordinary attempt substitution.

**TEST-4D35ADA55A7AA5FF2866-R247-01 (NotRun in design; verifies REQ-4D35ADA55A7AA5FF2866-R247-01).** Actual two independent history attempts under same Core instance; price field nullable true per canonical metadata, wrong supplied Integer role refuses, exact original per-side typed projection accepted. Prior ordinary descriptor tests unchanged.
