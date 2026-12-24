---
document_id: "SDB-DOC-130547DA7006A5691924"
title: "Rust contract: sdks/rust/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 8
package_revision: 236
status: "draft"
implementation_status: "not-started"
component: "sdks/rust/src/lib.rs"
contract_level: 4
design_path: "sdks/rust/src/lib.contract.md"
implementation_path: "sdks/rust/src/lib.rs"
parent_contract: "docs/implementation/crates/client.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-130547DA7006A5691924-813FFB0E44","REQ-130547DA7006A5691924-6D2BA34116","REQ-130547DA7006A5691924-R154-01","REQ-130547DA7006A5691924-R154-02","REQ-130547DA7006A5691924-R165-01","REQ-130547DA7006A5691924-R193-01","REQ-130547DA7006A5691924-R197-01","REQ-130547DA7006A5691924-R198-01","REQ-130547DA7006A5691924-R236-01"]
test_ids: ["TEST-130547DA7006A5691924-A2E94225D0","TEST-130547DA7006A5691924-C5E10E3BB0","TEST-130547DA7006A5691924-D1764D4AC7","TEST-130547DA7006A5691924-R154-01","TEST-130547DA7006A5691924-R154-02","TEST-130547DA7006A5691924-R165-01","TEST-130547DA7006A5691924-R193-01","TEST-130547DA7006A5691924-R197-01","TEST-130547DA7006A5691924-R198-01","TEST-130547DA7006A5691924-R236-01"]
referenced_requirement_ids: ["F25","F54","F81","P099"]
prior_document_sha256: "3e6a68288d6cfffe0f9e90c4a9e9185b476055972d23e129522d388c4cdf4728"
source_revision: "Rev145"
coverage_status: "Rev197 owner-approved scoped design; actual implementation and runtime evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e8926c2d8b29311f24b35a9fa4069c04800d3aa996380f4d124e6299256e6747"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-130547DA7006A5691924-813FFB0E44","REQ-130547DA7006A5691924-6D2BA34116"],"dependency":["TEST-130547DA7006A5691924-D1764D4AC7"],"verification":["TEST-130547DA7006A5691924-D1764D4AC7"]}}
paired_requirement_tests: [{"requirement":"REQ-130547DA7006A5691924-R154-01","test":"TEST-130547DA7006A5691924-R154-01","status":"NotRun"},{"requirement":"REQ-130547DA7006A5691924-R154-02","test":"TEST-130547DA7006A5691924-R154-02","status":"NotRun"},{"requirement":"REQ-130547DA7006A5691924-R165-01","test":"TEST-130547DA7006A5691924-R165-01","status":"NotRun"},{"requirement":"REQ-130547DA7006A5691924-R193-01","test":"TEST-130547DA7006A5691924-R193-01","status":"NotRun"},{"requirement":"REQ-130547DA7006A5691924-R197-01","test":"TEST-130547DA7006A5691924-R197-01","status":"NotRun"},{"requirement":"REQ-130547DA7006A5691924-R198-01","test":"TEST-130547DA7006A5691924-R198-01","status":"NotRun"},{"requirement":"REQ-130547DA7006A5691924-R236-01","test":"TEST-130547DA7006A5691924-R236-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified W1/client typed SDK lifecycle and actual process/transport boundaries."}
r197_review: {"disposition":"Candidate scoped D4 design pending owner approval; no wider readiness; NotRun","remaining_gate":"Owner approval of exact native local Rust SDK public wrapper and separately selected same-owner compatibility verification target; no remote/W1/durable/cross-language SDK claim."}
approved_design_scopes: ["RSDK-LOCAL1: D4 scoped; runtime NotRun","RSDK-LOCAL1-VERIFY: D4 scoped; runtime NotRun"]
---

# Rust contract: sdks/rust/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Interop boundary.  
**Source:** `sdks/rust/src/lib.rs` · **Owner:** [client authority](../../../docs/implementation/crates/client.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F25](../../../docs/implementation/features/F25.md), [F54](../../../docs/implementation/features/F54.md), [F81](../../../docs/implementation/features/F81.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authenticated profile and typed API inputs → Safe Rust channel client, exact typed results and scoped receipt state.

This file operates inside the client boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose small checked façade over qualified embedded/remote adapters; separate transport request identity from durable outcome key.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Refuse unqualified profile; report unknown as a scoped resolution path, not fresh retry.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Show exact wide numeric owned result and released stream grants on cancellation.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Client and server authority handoff (R081)

Expose known committed, known rejected and indeterminate as disjoint typed outcomes, with resolution capability requested explicitly under an authorized profile. Lossless methods must refuse an unavailable numeric projection rather than coerce or approximate. A response loss during an embedded-to-remote adapter change cannot create a new operation key.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M27-013](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m27-013).

Use the same native typed fixtures as the stable façade reference before comparing wire projections; exact numerical domain, terminal disposition and scope must be observable without relying on JSON or a socket. Reference fixtures cannot mark optional foreign clients qualified from Rust-only success.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M53-003](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-003), [M53-004](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-004), [M53-005](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m53-005).

Application SDK profiles use generic relational and document types, not implicit application schemas. Ensure the same exact numeric value survives each supported adapter while absent document field and null remain distinct. An application-specific type alias must never silently change core equality or inject consumer privileges.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**OpenEmbedded(explicit G1-V profile, typed grants, volatile configuration) → embedded handle or pre-open refusal.** Verify G1-V bounds and expose only local qualified APIs. Exact typed read/write fixture works without network or durable medium; passing a W1-only endpoint or requesting a durable receipt refuses instead of silently upgrading or pretending durable support.

## Paired interface R092 · U04

[Integration rule U04](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#u04) · [Counterpart](../../../crates/samueldb-client/src/lib.contract.md).

**U04 consumer ← Client Library (crates/samueldb-client/src/lib.rs).** Bind prepared requests through explicit qualified local or remote route, preserving typed exact values and stable original operation identity. G1-V embedded direct needs no W1 session and cannot claim durable remote receipt behavior. If remote mode is unqualified, dispose staged request without attempting network fallback.

## Implementation acceptance R097-OPS-36

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-D36.** Native G1-V fixture returns exact rational 1/3 and preserves decimal scale when configured, with zero sockets opened and no durable restart claim. Request a W1-only or durable operation from that same embedded handle: typed unsupported before dispatch, without upgrading, coercing or allocating a remote lease.

## End-to-end schedule R100-O02-3

[Implementation schedule O02](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#o02) · [Step 1](../../../crates/samueldb-client/src/lib.contract.md#end-to-end-schedule-r100-o02-1) · [Step 2](../../../crates/samueldb-client/src/client.contract.md#end-to-end-schedule-r100-o02-2). Documentary acceptance only; not executed.

**O02 · Publish typed result.** Authorized embedded read returns 1/3 unchanged, no inferred durable receipt or remote outcome. If exact output projection cannot represent the typed value, refuse rather than round. Successful and failed call fixtures release local snapshot pins and perform no remote requests.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Rust surface signoff.** Use a qualified G1-V direct fixture and independently observed connection/durability factory counters when requesting exact rational and decimal outputs. Verify rational 1/3 and unchanged decimal qualifier with no socket or durable evidence. Unsupported remote-only request produces zero owner dispatch and a typed refusal; note unsupported variants as unqualified rather than infer SDK parity.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Build exact typed input/output handling over core DatabaseHandle and qualified client façade; select the local G1-V surface before any optional remote adapter. Keep owner-provided value and operation disposition intact until authorized SDK projection. SDK must reject a request for durable receipt from volatile context, not silently provide transport identity or a weaker numeric encoding.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Requesting a durable or remote-only capability on G1-V embedded handle refuses before route/owner entry and creates no remote lease. If exact typed result exceeds caller's chosen projection, return local refusal without approximate output or synthetic persistent receipt. Retry only supported projection or explicit separately qualified profile, and release local snapshot/control resources.

## Master clause reconciliation R117 M27-013

[Pinned master clause M27-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1215-L1215) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m27-013). Reviewed-partial; design only, runtime NotRun.

The native Rust first tranche is a qualified direct G1-V typed path on explicit volatile scope: embedded read/write and value authority do not depend on a W1 server, foreign SDK or durable receipt adapter. Exercise exact values and no network as separate acceptance obligations. Qualification of this tranche leaves protocol/driver and optional durable paths explicitly unqualified.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Required for the native Rust G1-V direct surface, not evidence for W1, D1C, foreign SDKs or protected persistence. Admission needs actual qualified Safe Rust closure and independently exercised volatile LV schedules, including exact 1/3 and no durable receipt. Keep remote and persistence methods unqualified when absent; no network/runtime initialization merely by importing.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

**Dependency/authority guard:** Build SDK on approved client/native core typed surfaces, using qualified protocol through admitted client route; no direct server, transaction, WAL or provider implementation dependency to mint session, outcome or durability. Explicit local G1-V keeps network absent. Missing exact profile/representation refuses without approximate conversion or implicit durable/remote upgrade.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** Run LV1 and LV8 through the native Rust public facade with explicit G1-V config: durable open refuses before profile fixture touches archive or durability factory; volatile open starts empty and old handles refuse a fresh incarnation. Independent oracle joins open/destruction events and resource counters by private fixture identity, not by display path. Review artifact includes exact admitted profile and no-network/no-durable factory traces; does not qualify W1.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-001

**Sdk g1 big.**

- **Input and exact expected result:** Direct typed G1-V reads Integer 1361129467683753853853498429727072845947 unchanged; independently compare G1V-N03 expected CV1 031201040000000000000000000000000000007b only where canonical projection is requested.
- **Scope, failure and reviewer evidence:** Before output allocation confirm caller's admitted result budget; refusal never emits host float or opens network/durable provider. Retain integer oracle, actual returned type, zero endpoint counters and release of read lease.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Client and server authority handoff (R081) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L27: Client and server authority handoff (R081) | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L118: literal candidate | Review context |
| Determinism | L117: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R114 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L91: Release qualification relevance R122 | Review section |
| Observability | L67: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-130547DA7006A5691924-813FFB0E44 | 12 | requirement_group |
| REQ-130547DA7006A5691924-6D2BA34116 | 17 | requirement_group |
| TEST-130547DA7006A5691924-A2E94225D0 | 22 | evidence_group |
| TEST-130547DA7006A5691924-C5E10E3BB0 | 67 | evidence_group |
| TEST-130547DA7006A5691924-D1764D4AC7 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/client.md](../../../docs/implementation/crates/client.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L44–49, Implementation handoff R085; L48: **OpenEmbedded(explicit G1-V profile, typed grants, volatile configuration) → embedded handle or pre-open refusal.** Verify G1-V bounds and expose only local qualified APIs. Exact typed read/write fixture works without network or durable medium; passing a W1-only endpoint or requesting a durable receipt refuses instead of silently upgrading or pretending durable support. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose small checked façade over qualified embedded/remote adapters; separate transport request identity from durable outcome key.; existing IDs REQ-130547DA7006A5691924-813FFB0E44, REQ-130547DA7006A5691924-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L98–103, Dependency and authority boundary R130; L102: **Dependency/authority guard:** Build SDK on approved client/native core typed surfaces, using qualified protocol through admitted client route; no direct server, transaction, WAL or provider implementation dependency to mint session, outcome or durability. Explicit local G1-V keeps network absent. Missing exact profile/representation refuses without approximate conversion or implicit durable/remote upgrade.; existing IDs TEST-130547DA7006A5691924-D1764D4AC7 | Review applicability and completeness |
| Failure/recovery | L80–85, Failure decisions R114; L84: **Failure decisions:** Requesting a durable or remote-only capability on G1-V embedded handle refuses before route/owner entry and creates no remote lease. If exact typed result exceeds caller's chosen projection, return local refusal without approximate output or synthetic persistent receipt. Retry only supported projection or explicit separately qualified profile, and release local snapshot/control resources. | Review applicability and completeness |
| Acceptance evidence | L104–109, Implementation evidence packet R131; L108: **First-build evidence:** Run LV1 and LV8 through the native Rust public facade with explicit G1-V config: durable open refuses before profile fixture touches archive or durability factory; volatile open starts empty and old handles refuse a fresh incarnation. Independent oracle joins open/destruction events and resource counters by private fixture identity, not by display path. Review artifact includes exact admitted profile and no-network/no-durable factory traces; does not qualify W1.; existing IDs TEST-130547DA7006A5691924-D1764D4AC7 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-130547DA7006A5691924-813FFB0E44, REQ-130547DA7006A5691924-6D2BA34116 and existing verification identifiers TEST-130547DA7006A5691924-D1764D4AC7 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Explicit typed SDK profile and grants → local or negotiated channel with exact values and scoped outcome state.

Controlling and related design paths: [lib.contract.md](../../../crates/samueldb-core/src/lib.contract.md) · [transaction.contract.md](../../../crates/samueldb-client/src/transaction.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

### Normative behaviour and paired acceptance

**REQ-130547DA7006A5691924-R154-01.** MUST keep G1-V local embedded scope nondurable and network-free without inferred W1 activation

**TEST-130547DA7006A5691924-R154-01 (NotRun; verifies REQ-130547DA7006A5691924-R154-01).** NotRun: Open embedded G1-V fixture then request remote endpoint or durable receipt; refuse before remote owner entry and no remote lease.

**REQ-130547DA7006A5691924-R154-02.** MUST preserve original durable operation identity separately from transport request ID when remote profile separately admitted

**TEST-130547DA7006A5691924-R154-02 (NotRun; verifies REQ-130547DA7006A5691924-R154-02).** NotRun: Lose qualified response then reconnect with new transport correlation; resolve same original operation through permitted route, no new Apply or synthetic receipt.

### Applicability and remaining decisions

Safe Rust SDK façade only; client/core authorities own qualified operation/identity and protocol semantics, no direct server/provider.

**Open before D4:** Actual feature graph, typed carrier and resolver evidence remain unexecuted.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Conditional presentation/test contract only. Existing G1-V, D1C-ID1, archive-id1 and protected/remote gates remain unchanged; no new CLI/server/SDK/test selection. An eventual qualified Rust SDK adapts owner typed results without broadening capabilities. Carry requested/actual profile and original scoped identity into documented Resolve through existing owner interface, with current authorization; no durable claim for G1-V, no writer handle from archive inspection, no unqualified protected output. Exact numeric owned values and caller resource cleanup stay separate from owner disposition.

Controlling design references: [196-sdk-opaque-operation-and-reconnect.md](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [database.contract.md](../../../crates/samueldb-core/src/database.contract.md).

**REQ-130547DA7006A5691924-R165-01.** MUST keep profile-specific owner results and original durable identity intact at SDK projection boundary.

**TEST-130547DA7006A5691924-R165-01 (NotRun; verifies REQ-130547DA7006A5691924-R165-01).** Proposed NotRun: project synthetic CommittedVolatile, unknown mode3 original outcome and verified read-only archive result; distinct types/statuses, no durable receipt or writer readiness inferred.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

The wrapper owns transport-facing typed state and retained result custody; it delegates underlying truth and authority. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [F25.md](../../../docs/implementation/features/F25.md) · [F54.md](../../../docs/implementation/features/F54.md) · [F81.md](../../../docs/implementation/features/F81.md) · [52-safe-rust-and-contract-governance.md](../../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../../docs/implementation/414-r083-master-clause-contract-audit.md) · [415-r084-master-authority-and-boundary-audit.md](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md).

**REQ-130547DA7006A5691924-R193-01.** Disconnect/cancel MUST NOT convert an unresolved owner operation into a new automatic request or erase exact value distinctions.

**TEST-130547DA7006A5691924-R193-01 (NotRun; verifies REQ-130547DA7006A5691924-R193-01).** Receive Integer 9007199254740993 as owned exact data; cancel a subsequent stream before result publication. Compare original exact digits and independent grant release evidence. Simulate lost operation reply and require original identity on Resolve, not a retry with new ID. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified W1/client typed SDK lifecycle and actual process/transport boundaries..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 197 — Candidate design closure

RSDK-LOCAL1 delegates actual public owner APIs using generic P:Core EnginePort, with private sdk LocalDb/LocalRead/LocalWrite wrappers owning actual opaque Core handle/token wrappers under original borrow lifetimes. No concrete type/provider/registry duplication, raw token, new public authority or transport. Open or WrapLocal only via original qualified Core admission/moved existing ready handle. BeginRead/BeginWrite, exact associated ReadRequest/ReadResult and mutating WriteRequest/WriteResult, Commit/Abort/End, logically consuming Close fence and cleanup-only continuation all forward same native owner types/grants unchanged. Commit wrapper consumes its local write ownership, no replay method. Drop uses original bounded no-panic owner cleanup fallback. No value conversion or secondary errors; caller borrows current handle, result custody original. See exact signatures and independent positive actual SDK/native comparison in P061 handoff. Reject unavailable profile before factory/owner; no W1/durable fallback.
New independent proposed package name samueldb-sdk-rust, library target samueldb_sdk_rust existing sdks/rust/src/lib.rs, local-only selector rsdk-local1 default off; direct normal edges only samueldb-core/g1-v and samueldb-error/g1-v defaults off. Core transitive Resource and Registry, Registry→Resource/Error, Resource→Error, Error→none. No direct concrete provider/transaction/storage/Model/Types or Client/Protocol packages in SDK normal closure. Exact selected normal SDK facet roles: 11 Core+7 Registry+8 Resource+7 Error=33 plus SDK lib=34. Actual host must independently select public concrete G1-V owner adapter. x86_64-unknown-linux-gnu host/target, edition2021, resolver2, Rust/Cargo1.97.1 proposed; default features disabled, no external/dev/build/proc-macro dependency unless exactly stated, no actual build.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [289-p061-rust-sdk-lifecycle.md](../../../docs/implementation/289-p061-rust-sdk-lifecycle.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [database.contract.md](../../../crates/samueldb-core/src/database.contract.md) · [lib.contract.md](../../../crates/samueldb-core/src/lib.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [model.contract.md](../../../crates/samueldb-model/src/model.contract.md) · [transaction.contract.md](../../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-130547DA7006A5691924-R197-01.** SDK local facet MUST preserve owner exact associated type, grant, transaction receipt and handle lifetime through real public Core delegation.

**TEST-130547DA7006A5691924-R197-01 (NotRun; verifies REQ-130547DA7006A5691924-R197-01).** SK-01 actual SDK Get returns Integer 9007199254740993 as original owner value; no alternate representation; SK-02 explicit Close/foreign scope/Busy semantics match Core; actual tests NotRun.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; no wider readiness; NotRun.

**Remaining gate:** Owner approval of exact native local Rust SDK public wrapper and separately selected same-owner compatibility verification target; no remote/W1/durable/cross-language SDK claim..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 198 — Approved Rev197 design scope

Source companion sdks/rust/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev197 cell(s): RSDK-LOCAL1; RSDK-LOCAL1-VERIFY. Apply the existing Rev197 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [client.md](../../../docs/implementation/crates/client.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-130547DA7006A5691924-R198-01.** Preserve exact approved role sdks/rust/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-130547DA7006A5691924-R198-01 (NotRun; verifies REQ-130547DA7006A5691924-R198-01).** RV198-APPROVAL: compare exact sdks/rust/src/lib.contract.md membership and scope RSDK-LOCAL1; RSDK-LOCAL1-VERIFY with pinned Rev197 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev197 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 236 — Selected local implementation

LocalDb::wrap_local consumes a genuine Ready owner handle; stale lifecycle refuses. BeginRead/BeginWrite, associated exact read/write results, consuming End/Commit/Abort, same Core close fence are directly delegated. Commit consumes the writer; original Core Drop performs terminal custody disposal without overriding the receipt or retrying. SDK adds no provider construction or representation conversion. Compile-negative borrowed read cannot outlive original database. Detached real host parity tested separately; native registered SDK compatibility target remains held pending host graph correction.

**REQ-130547DA7006A5691924-R236-01.** Preserve the original approved scoped owner path and fail closed outside its selected contract.

**TEST-130547DA7006A5691924-R236-01 (NotRun contractual register; verifies REQ-130547DA7006A5691924-R236-01).** Reproduce the exact selected and negative observations above against actual owners. Local execution evidence is recorded separately; this amendment makes no production/hosted readiness assertion.
