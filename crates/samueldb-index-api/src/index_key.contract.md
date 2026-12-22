---
document_id: "SDB-DOC-87EF42B297BD5DF1A31F"
title: "Rust contract: crates/samueldb-index-api/src/index_key.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-index-api/src/index_key.rs"
contract_level: 4
design_path: "crates/samueldb-index-api/src/index_key.contract.md"
implementation_path: "crates/samueldb-index-api/src/index_key.rs"
parent_contract: "docs/implementation/crates/index-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-87EF42B297BD5DF1A31F-813FFB0E44","REQ-87EF42B297BD5DF1A31F-6D2BA34116","REQ-87EF42B297BD5DF1A31F-R153-01","REQ-87EF42B297BD5DF1A31F-R153-02"]
test_ids: ["TEST-87EF42B297BD5DF1A31F-A2E94225D0","TEST-87EF42B297BD5DF1A31F-FEAEA5B23F","TEST-87EF42B297BD5DF1A31F-3C46EDE415","TEST-87EF42B297BD5DF1A31F-R153-01","TEST-87EF42B297BD5DF1A31F-R153-02"]
referenced_requirement_ids: ["F18","F46"]
prior_document_sha256: "9a20d8671d2c74a0d0abe0fae3f2c9b3458622d468e45899c0cce0b87c238e8a"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7f195d253aacbdae8e7134393f2489fd30d7146f3487f7102bdea358e5c60a5f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-87EF42B297BD5DF1A31F-813FFB0E44","REQ-87EF42B297BD5DF1A31F-6D2BA34116"],"dependency":["TEST-87EF42B297BD5DF1A31F-3C46EDE415"],"verification":["TEST-87EF42B297BD5DF1A31F-3C46EDE415"]}}
paired_requirement_tests: [{"requirement":"REQ-87EF42B297BD5DF1A31F-R153-01","test":"TEST-87EF42B297BD5DF1A31F-R153-01","status":"NotRun"},{"requirement":"REQ-87EF42B297BD5DF1A31F-R153-02","test":"TEST-87EF42B297BD5DF1A31F-R153-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-index-api/src/index_key.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-index-api/src/index_key.rs` · **Owner:** [index-api authority](../../../docs/implementation/crates/index-api.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F18](../../../docs/implementation/features/F18.md), [F46](../../../docs/implementation/features/F46.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Qualified field types, row identity and typed values → provider key plus named equality/order context.

This file operates inside the index-api boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep stable row identity for duplicates and make physical bytes subordinate to the qualified comparator, not host layout.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported order or incompatible key version returns ineligible rather than applying a byte-order approximation.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Signed keys -2, 0 and 257 retain signed comparator order despite a physical encoding whose lexicographic order differs.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Derived index keys, candidate evidence and provider dispatch (R082)

Keep equality input separate from row-identity tie-break and record physical encoding version with its comparator contract. Equal typed values may produce distinct physical entries for separate row IDs. Any encoding whose physical byte order is not proven order-preserving must delegate bounds to the typed comparator instead of using raw lexicographic seeks.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input QualifiedAccessDescriptor and TypedPrimaryKey; output exact equality key bytes and registered logical comparator identity, as different concerns. Bind scope and type, canonicalize once and retain comparator dependency under pin; no ordering from full-frame bytes. On unsupported type/Null key, drop transient output. Fixture: text aa orders before z despite frame length; bytes and text with same payload cannot share a declared domain.

## Paired interface R090 · C08

[Integration rule C08](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#c08) · [Counterpart](../../../crates/samueldb-index-api/src/index_descriptor.contract.md).

C08 consumer of index_descriptor. Use its exact equality canonicalization and registered logical comparator under the admitted scope; return provider key and equality/order identity as distinct evidence. Fixture: text aa sorts before z in the registered order regardless of frame lengths; a key minted for another descriptor/comparator cannot serve lookup even if bytes match.

## Implementation acceptance R094-QUERY-06

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A06 exact comparator witness. Under qualified Text primary key, check aa,z produce logical ascending order aa,z even if complete frame widths differ. Reuse same payload bytes tagged as Bytes with Text witness, expect refusal prior to provider seek. Retain comparator generation, canonical key IDs and typed ordering evidence separately; no equality theorem from frame length.

## End-to-end schedule R100-Q04-1

[Implementation schedule Q04](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#q04) · [Step 2](../../../crates/samueldb-index-btree/src/lib.contract.md#end-to-end-schedule-r100-q04-2) · [Step 3](../../../crates/samueldb-index-api/src/index_error.contract.md#end-to-end-schedule-r100-q04-3). Documentary acceptance only; not executed.

Q04 role 1. In separately qualified optional B-tree key access for typed local relation, prepare exact Text bounds ['aa','z') and registered ascending comparator at admitted cut. Distinguish complete frame identity from semantic order. Control same payload as Bytes or stale comparator before seek: refuse and release provisional key scratch.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Capture canonical equality key bytes, logical comparator identity and range ordering independently. Qualified Text reference compares payload aa before z regardless of full CV1 frame widths; test identical payload tagged Bytes and same bytes under stale comparison. Conflating byte-frame lexicographic order or cross-domain key equality with qualified typed order blocks signoff, as does any provider seek before refusal.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Consume the admitted index descriptor's typed field roles, canonical equality context, logical comparator and scoped read basis through existing core/types interfaces. Build equality bytes and order context as separate private products, then return both to provider/query consumer with generation identity. Mismatched scalar domain, comparator revision or missing scope refuses before seek; no local frame-byte or host layout fallback.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Canonical exact reference Text key under admitted comparator builds scoped equality key and ordered-context evidence separately. Bytes-tagged copy or same Text under unqualified comparator refuses before seek; destroy temporary key buffer without changing descriptor ownership. Retry only with original typed key/domain and matching qualifier or explicit authorized rebind, not frame-order comparison as placeholder.

## Master clause reconciliation R119 M39-142

[Pinned master clause M39-142](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2647-L2647) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m39-142). Reviewed-partial; design only, runtime NotRun.

Keep canonical equality key evidence namespaced by exact typed domain/version and stable scoped role across hash access. Distinguish logical ordering and collision candidate proof from equality. Wrong input domain or stale comparator refuses before bucket seek rather than attempting raw payload hash comparison and guessing an authoritative match.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

G1-V requires logical typed primary-key identity/comparator and LV6 ordered scan parity, not optional index provider or a mandatory dependency on this derived-index module. A G1-V reference may collect and sort under declared budget. Do not advertise secondary-index eligibility from passing key comparison; optional derived access requires same-cut cover and authoritative refinement beyond reference parity.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Consume admitted typed role, key-domain and comparator from existing core/types/resource contracts; construct private exact equality identity and logical-order context without choosing query semantics. Query binder owns expression meaning and committed rows remain authoritative. Do not depend directly on numeric/query implementation to coerce mismatched keys; missing descriptor scope or comparator refuses before access.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Use approved typed local primary-key comparison vectors independent of optional derived index providers. Read keys -1,2,256 in numerical order and aa,z in payload order, retaining canonical identity bytes independently where certified. Reject Null or wrong key type (Text versus Bytes) before typed seek. Record actual comparator metadata/cut and reference result; this comparison boundary does not activate any secondary index family.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-007

**Typed primary range ordered oracle.**

- **Input and exact expected result:** For typed G1-V primary reference comparison, Integer sequence [−(2^60+1),−1,2,256,2^60+1] is exact ascending; half-open [−1,256) yields −1 and 2. This proves semantic order not complete CV1 byte order, and requires no index provider
- **Scope, failure and reviewer evidence:** Bound role with Bytes/Text or wrong comparator refuses before seeking, empty output is not substitute. Retain typed logical key IDs/order, exact bounds and known covered terminal in reference path; optional index needs separate proof.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-PRI-010 · Primitive Integer key](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-010)
- [TYPE-PRI-011 · Primitive Text key](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-011)
- [TYPE-PRI-012 · Primitive Bytes key](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-pri-012)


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
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L1: Rust contract: crates/samueldb-index-api/src/index_key.rs | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L83: literal candidate | Review context |
| Determinism | L35: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | L23: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R122 | Review section |
| Observability | L27: Derived index keys, candidate evidence and provider dispatch (R082) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-index-api/src/index_key.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-87EF42B297BD5DF1A31F-813FFB0E44 | 12 | requirement_group |
| REQ-87EF42B297BD5DF1A31F-6D2BA34116 | 17 | requirement_group |
| TEST-87EF42B297BD5DF1A31F-A2E94225D0 | 22 | evidence_group |
| TEST-87EF42B297BD5DF1A31F-FEAEA5B23F | 55 | evidence_group |
| TEST-87EF42B297BD5DF1A31F-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/index-api.md](../../../docs/implementation/crates/index-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R085; L36: Input QualifiedAccessDescriptor and TypedPrimaryKey; output exact equality key bytes and registered logical comparator identity, as different concerns. Bind scope and type, canonicalize once and retain comparator dependency under pin; no ordering from full-frame bytes. On unsupported type/Null key, drop transient output. Fixture: text aa orders before z despite frame length; bytes and text with same payload cannot share a declared domain. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Keep stable row identity for duplicates and make physical bytes subordinate to the qualified comparator, not host layout.; existing IDs REQ-87EF42B297BD5DF1A31F-813FFB0E44, REQ-87EF42B297BD5DF1A31F-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R127; L90: Consume admitted typed role, key-domain and comparator from existing core/types/resource contracts; construct private exact equality identity and logical-order context without choosing query semantics. Query binder owns expression meaning and committed rows remain authoritative. Do not depend directly on numeric/query implementation to coerce mismatched keys; missing descriptor scope or comparator refuses before access.; existing IDs TEST-87EF42B297BD5DF1A31F-3C46EDE415 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: Canonical exact reference Text key under admitted comparator builds scoped equality key and ordered-context evidence separately. Bytes-tagged copy or same Text under unqualified comparator refuses before seek; destroy temporary key buffer without changing descriptor ownership. Retry only with original typed key/domain and matching qualifier or explicit authorized rebind, not frame-order comparison as placeholder. | Review applicability and completeness |
| Acceptance evidence | L92–97, Implementation evidence packet R131; L96: Use approved typed local primary-key comparison vectors independent of optional derived index providers. Read keys -1,2,256 in numerical order and aa,z in payload order, retaining canonical identity bytes independently where certified. Reject Null or wrong key type (Text versus Bytes) before typed seek. Record actual comparator metadata/cut and reference result; this comparison boundary does not activate any secondary index family.; existing IDs TEST-87EF42B297BD5DF1A31F-3C46EDE415 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-87EF42B297BD5DF1A31F-813FFB0E44, REQ-87EF42B297BD5DF1A31F-6D2BA34116 and existing verification identifiers TEST-87EF42B297BD5DF1A31F-3C46EDE415 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Qualified typed values and row identity to physical key with comparator and encoding role.

Controlling and related design paths: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [index-api.md](../../../docs/implementation/crates/index-api.md) · [index_descriptor.contract.md](index_descriptor.contract.md) · [index.contract.md](index.contract.md).

### Normative behaviour and paired acceptance

**REQ-87EF42B297BD5DF1A31F-R153-01.** Key construction MUST retain stable row identity separately from logical equality.

**TEST-87EF42B297BD5DF1A31F-R153-01 (NotRun; verifies REQ-87EF42B297BD5DF1A31F-R153-01).** NotRun — Encode Int(7) for R1 and R2; both retain one equality group and distinct row references.

**REQ-87EF42B297BD5DF1A31F-R153-02.** Bounds MUST use named typed comparator unless physical order preservation is qualified.

**TEST-87EF42B297BD5DF1A31F-R153-02 (NotRun; verifies REQ-87EF42B297BD5DF1A31F-R153-02).** NotRun — Use encoded keys 255 and 256 whose byte order is reversed under a fixture codec; numeric bounds [250,300) still include both.

### Applicability and remaining decisions

Qualified existing candidate profile only; candidate evidence is not authoritative query result or commit proof.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
