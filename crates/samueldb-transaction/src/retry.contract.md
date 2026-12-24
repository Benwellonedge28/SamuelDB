---
document_id: "SDB-DOC-22F92F4991ED9592EB04"
title: "Rust contract: crates/samueldb-transaction/src/retry.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 13
package_revision: 229
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-transaction/src/retry.rs"
contract_level: 4
design_path: "crates/samueldb-transaction/src/retry.contract.md"
implementation_path: "crates/samueldb-transaction/src/retry.rs"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-22F92F4991ED9592EB04-813FFB0E44","REQ-22F92F4991ED9592EB04-6D2BA34116","REQ-22F92F4991ED9592EB04-R150-01","REQ-22F92F4991ED9592EB04-R150-02","REQ-22F92F4991ED9592EB04-R159-01","REQ-22F92F4991ED9592EB04-R160-01","REQ-22F92F4991ED9592EB04-R160-02","REQ-22F92F4991ED9592EB04-R161-01","REQ-22F92F4991ED9592EB04-R162-01","REQ-22F92F4991ED9592EB04-R163-01","REQ-22F92F4991ED9592EB04-R224-01","REQ-22F92F4991ED9592EB04-R225-01","REQ-22F92F4991ED9592EB04-R226-01","REQ-22F92F4991ED9592EB04-R227-01","REQ-22F92F4991ED9592EB04-R228-01","REQ-22F92F4991ED9592EB04-R229-01"]
test_ids: ["TEST-22F92F4991ED9592EB04-A2E94225D0","TEST-22F92F4991ED9592EB04-AEE86CD38A","TEST-22F92F4991ED9592EB04-D02B76DF0E","TEST-22F92F4991ED9592EB04-R150-01","TEST-22F92F4991ED9592EB04-R150-02","TEST-22F92F4991ED9592EB04-R159-01","TEST-22F92F4991ED9592EB04-R160-01","TEST-22F92F4991ED9592EB04-R160-02","TEST-22F92F4991ED9592EB04-R161-01","TEST-22F92F4991ED9592EB04-R162-01","TEST-22F92F4991ED9592EB04-R163-01","TEST-22F92F4991ED9592EB04-R224-01","TEST-22F92F4991ED9592EB04-R225-01","TEST-22F92F4991ED9592EB04-R226-01","TEST-22F92F4991ED9592EB04-R227-01","TEST-22F92F4991ED9592EB04-R228-01","TEST-22F92F4991ED9592EB04-R229-01"]
referenced_requirement_ids: ["F04","F11","P099"]
prior_document_sha256: "39839b92c2df9d3819b350dfa685cd7d4b5a43b85660cb6583e5b69adc4e1e2f"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "474c5ae7ab031d6c9a04248335cad4a909a1ff598b7cbe21ef2a767ffb8e5c2c"
paired_requirement_tests: [{"requirement":"REQ-22F92F4991ED9592EB04-R150-01","test":"TEST-22F92F4991ED9592EB04-R150-01","status":"NotRun"},{"requirement":"REQ-22F92F4991ED9592EB04-R150-02","test":"TEST-22F92F4991ED9592EB04-R150-02","status":"NotRun"},{"requirement":"REQ-22F92F4991ED9592EB04-R159-01","test":"TEST-22F92F4991ED9592EB04-R159-01","status":"NotRun"},{"requirement":"REQ-22F92F4991ED9592EB04-R160-01","test":"TEST-22F92F4991ED9592EB04-R160-01","status":"NotRun"},{"requirement":"REQ-22F92F4991ED9592EB04-R160-02","test":"TEST-22F92F4991ED9592EB04-R160-02","status":"NotRun"},{"requirement":"REQ-22F92F4991ED9592EB04-R161-01","test":"TEST-22F92F4991ED9592EB04-R161-01","status":"NotRun"},{"requirement":"REQ-22F92F4991ED9592EB04-R162-01","test":"TEST-22F92F4991ED9592EB04-R162-01","status":"NotRun"},{"requirement":"REQ-22F92F4991ED9592EB04-R163-01","test":"TEST-22F92F4991ED9592EB04-R163-01","status":"NotRun"},{"requirement":"REQ-22F92F4991ED9592EB04-R224-01","test":"TEST-22F92F4991ED9592EB04-R224-01","status":"NotRun"},{"requirement":"REQ-22F92F4991ED9592EB04-R226-01","test":"TEST-22F92F4991ED9592EB04-R226-01","status":"NotRun"},{"requirement":"REQ-22F92F4991ED9592EB04-R227-01","test":"TEST-22F92F4991ED9592EB04-R227-01","status":"NotRun"},{"requirement":"REQ-22F92F4991ED9592EB04-R228-01","test":"TEST-22F92F4991ED9592EB04-R228-01","status":"NotRun"},{"requirement":"REQ-22F92F4991ED9592EB04-R229-01","test":"TEST-22F92F4991ED9592EB04-R229-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-transaction/src/retry.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-transaction/src/retry.rs` · **Owner:** [transaction authority](../../../docs/implementation/crates/transaction.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F04](../../../docs/implementation/features/F04.md), [F11](../../../docs/implementation/features/F11.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Tenant operation window, stable key and canonical digest produce prior receipt or retry advice.

This file operates inside the transaction boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Resolve with trusted outcome evidence and reject changed bytes or expired identity reuse.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
KeyDigestConflict or OutcomeUnknown never automatically emits a fresh operation key.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Replay same key with different digest after lost ACK and observe one original effect.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## D1C scope and original evidence (R061)

Pin exact StoreID, synthetic scoped tenant, provisioned retry epoch 1 and kind d1c.create or d1c.write, operation key and original canonical logical-request digest; do not key by readable path, process lifetime or current catalog generation. Authorized same tuple/digest returns original proven terminal, changed digest conflicts without a second effect, and unresolved state returns scoped resolution failure. Keep relevant terminal evidence subject to profile prerequisites; this first subset refuses new work before evicting required outcomes. No profiles, windows, or durable identity are created by timeout. Check current scoped rights before disclosing any prior result. Reopen with changed local WriterID preserves eligible same-store receipt when independently verified, but a new StoreID cannot resolve it without separately approved mapping.

## OFF1 schema cutover authority (R066)

Expose only currently authorized projected original evidence; no payload decoder or effect admission in resolution. Before any linked successor require definitive no-effect proof plus closure of the original reservation against in-flight decisions. Expired, unavailable or absent evidence alone is Unknown.

## Restart receipt evidence (R069)

After qualified checkpoint/WAL retirement preserve exact valid commit and abort lookups with original scope and terminal locator provenance. Retiring physical objects does not convert an admitted request into NotAdmitted or extend/clear its replay window.

## Transaction ownership, identities and staged resource lifetimes (R081)

First check authorized original scope and operation window, then match exact canonical digest and any qualified retained evidence. A caller cannot regain fresh admission by reusing the expired key after the ordinary lookup record is gone. If the caller changes any effect-bearing input, the original receipt cannot confirm the modified request, even when the SQL or SDL text is unchanged.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M14-058](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m14-058).

Bind idempotency to immutable canonical intent and original authority scope. Retry after loss of delivery resolves the known request or keeps it in doubt; a divergent payload under reused key is conflict even if final row bytes might coincide. Lookup requires current authorization but not a fresh apply grant.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: qualified D1C operation kind, original scoped replay key, expected epoch and exact frozen canonical digest. Output: eligible new admission, existing original disposition, or refusal. Check scope and window before inspecting retained key; compare digest and operation class, then either return receipt evidence or defer to authority. Test replay after later row mutations: original digest still resolves; re-derived digest from later base conflicts instead of applying a second effect. G1-V exports no retry identity.

## Paired interface R089 · T06

[Integration rule T06](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#t06) · [Counterpart](../../../crates/samueldb-transaction/src/job_receipts.contract.md).

T06 producer for samueldb-transaction/src/job_receipts: submit original scoped key and frozen canonical intent digest to resolution; target matching receipt preserves its original disposition. Never rebuild intent from an advanced snapshot, receipt projection or retired alias. Fixture same canonical request with different transport delivery ID must have exact original resolution lookup; changed digest refuses without a new mutation.

## Implementation acceptance R094-ROOT-10

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#root). This card is proposed; implementation and runtime observation remain unverified.

LV-R094-10. Under D1C epoch 1 freeze d1c.write digest for exact original base and retry key, lose original response after authoritative terminal, then perform unrelated published mutation. Retry original digest resolves original receipt exactly once: effect count from separate owner ledger remains one for that key. Mutate only canonical digest with same key; refuse without staging. Readable row equality after later writes is not an accepted substitute for original receipt evidence.

## End-to-end schedule R098-T03-3

[Implementation schedule T03](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#t03) · [Step 1](../../../crates/samueldb-transaction/src/transaction.contract.md#end-to-end-schedule-r098-t03-1) · [Step 2](../../../crates/samueldb-transaction/src/durability.contract.md#end-to-end-schedule-r098-t03-2). Documentary acceptance only; not executed.

T03 · Step 3 of 3, resolve original. On authorized reconnect resolve K against pinned original framed digest; committed branch returns original receipt without replay, unknown branch preserves unresolved unless qualified recovery finds proof. A cloned K with recomputed digest from newer c3 returns mismatch/refusal without effect. Compare original application count and terminal evidence to transport attempts independently.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R098-T03 reconnect with the same canonical request and independently check original committed effect count and lookup scope. A firm original receipt can be replayed without another physical publication; equivocal evidence returns Unknown and preserves original hold. Compare with mismatched-intent retry which cannot start another operation or expose a result using the shared label.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Wire only after original scoped outcome lookup is authoritative under the named durable profile. Bind current access and original canonical intent, lookup before admitting any repeat effect, and return the immutable receipt or typed uncertainty; a conflicting, expired or mismatched request must not create a fresh operation ID or use a volatile retry promise.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

Under the qualified durable profile, a current authorized request with identical original intent and independently proved receipt may replay only that receipt. If the label matches but intent differs, reject with no new effect or disclosure; expiry or wrong scope is not authorization to expose prior evidence. If original disposition remains unknown, retain the original lookup identity and do not allocate or auto-send a replacement effect.

## Master clause reconciliation R117 M14-014

[Pinned master clause M14-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L712-L712) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-014). Reviewed-partial; design only, runtime NotRun.

Bind replay to exact original store, scope, writer incarnation, canonical intent and current read authority. Matching proved terminal evidence returns the original result with zero additional effects. Same label with changed intent refuses without leaking prior result; missing proof must re-enter original lookup, not create an independently allowed-looking write.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Only the independently qualified mode has durable retry evidence; do not export a durable token from G1-V. Exact D1C original scoped intent, identity and verified terminal receipt are prerequisites to replay after an ambiguous response. Missing lookup proof preserves original uncertainty, and an effectful fresh retry cannot qualify recovery correctness.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use the transaction owner's exact allowed receipt/state inputs and current security/core scope. Transport, client or query cannot decide replay by calling a new operation after ambiguity, and transaction cannot infer commitment from their statuses. No matching original intent and receipt proof means refusal or unresolved, never a new write.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet D1C-RETRY-ORIGINAL-TERMINAL, NotRun: synthetic local D1C epoch 1 uses original admitted key/digest, then loses reply across checkpoint/reopen. Independent expected receipt and terminal locator show allowed exact authenticated retry resolves original, and altered digest fails without new decisions. Reviewer records row/effect count, eligible receipts and original scope, plus refusal of other epochs or request beyond immutable authority; no automatic pruning or synthetic closed-window successor.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L31: OFF1 schema cutover authority (R066) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L79: Build prerequisites and handoff R108 | Review section |
| Data model | L31: OFF1 schema cutover authority (R066) | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L49: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L1: Rust contract: crates/samueldb-transaction/src/retry.rs | Review section |
| Serialization | L83: literal candidate | Review context |
| Compatibility | L97: Release qualification relevance R122 | Review section |
| Observability | L27: D1C scope and original evidence (R061) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L39: Transaction ownership, identities and staged resource lifetimes (R081) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-22F92F4991ED9592EB04-813FFB0E44 | 12 | requirement_group |
| REQ-22F92F4991ED9592EB04-6D2BA34116 | 17 | requirement_group |
| TEST-22F92F4991ED9592EB04-A2E94225D0 | 22 | evidence_group |
| TEST-22F92F4991ED9592EB04-AEE86CD38A | 73 | evidence_group |
| TEST-22F92F4991ED9592EB04-D02B76DF0E | 109 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Owns original effect lookup/admission routing on verified durable scope, operation kind, replay window/epoch, key and frozen canonical digest. Returns retained original receipt, eligible new admission or explicit refusal; does not itself repeat business work.

Controlling and related design paths: [transaction.md](../../../docs/implementation/crates/transaction.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [412-r069-checkpoint-receipt-evidence-retirement.md](../../../docs/implementation/412-r069-checkpoint-receipt-evidence-retirement.md) · [closed_scope.contract.md](closed_scope.contract.md) · [job_receipts.contract.md](job_receipts.contract.md) · [commit.contract.md](commit.contract.md).

### Normative behaviour and paired verification

**REQ-22F92F4991ED9592EB04-R150-01.** MUST validate current authorized scope and admitted replay epoch/window before any key existence inspection. Exact same original key/kind/digest returns retained proved disposition or unresolved, changed digest/kind conflicts without second effect; no recompute original request from later logical base or transport delivery metadata.

**TEST-22F92F4991ED9592EB04-R150-01 (NotRun; verifies REQ-22F92F4991ED9592EB04-R150-01).** D1C commit row k value v with key K,digest D then lose reply and later authorized independent operation changes k. Exact original K,D resolves original outcome, not new row; rederived digest from current row and same K conflicts; wrong tenant K hides result existence. Count original terminal/row effects exactly one.

**REQ-22F92F4991ED9592EB04-R150-02.** MUST apply expired-window fence and preserve uncertainty: missing/retired receipt is not NotAdmitted without proof, unknown terminal never auto-mints replacement key or fresh effect. G1-V has no durable exported replay identity; explicit new local attempt is separate authorized work.

**TEST-22F92F4991ED9592EB04-R150-02 (NotRun; verifies REQ-22F92F4991ED9592EB04-R150-02).** D1C retire eligible receipt coverage/checkpoint and request exact original K from expired epoch; refuse/unknown according to qualified outcome policy, no re-admission. Separately missing barrier proof returns original unknown and remains fenced rather than auto retry; G1-V attempt durable replay lookup unsupported.

### Applicability and open decisions

Durable D1C replay scope only when qualified; optional job, SDL-W1 and other profiles use named owner handoffs. No receipt format or transport retry policy ownership.

**Open before D4:** Actual retention/fencing, receipt recovery and canonical digest proof require controlled runtime fixtures.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

NotAdmitted versus historical absence.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-22F92F4991ED9592EB04-R159-01.** Retry MUST treat unknown or expired durable lookup as nonpermission to reexecute; NotAdmitted MUST require positive original first-call pre-reservation evidence, not a no-row result.

**TEST-22F92F4991ED9592EB04-R159-01 (NotRun; verifies REQ-22F92F4991ED9592EB04-R159-01).** NotRun: Compare first-call proven pre-reservation refusal with same scoped identity queried after missing receipt; only first returns NotAdmitted; latter does not execute.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Burned-but-nonterminal reservation cannot reexecute. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

For ID1, original create digest includes internally selected candidate ObjectID, so after lost initial response the authorized caller may know original scoped replay key but not the digest. Existing Resolve-by-current-authorized-known-key (56) remains a read-only lookup, not a new execution or name-based lookup. Bind exact StoreID/tenant/client/window/kind/key; return only eligible original terminal result and its original owner proof/digest, or UnknownOutcome for reserve-only/missing/unresolved evidence. A key-only lookup may not bind arbitrary new payload, allocate ID, expose another scope, grant descriptor authority or infer equal request semantics. If caller presents a digest or frozen request, require exact original match for retry/lookup; mismatch conflict with privacy filtering, never recompute using new H+1. The returned digest is inert; authorization remains current owner scope.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [90-d1c-genesis-rotation-and-ack.md](../../../docs/implementation/90-d1c-genesis-rotation-and-ack.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md) · [database.contract.md](../../samueldb-core/src/database.contract.md).

**REQ-22F92F4991ED9592EB04-R160-01.** Authorized same-scope mode3 retry MUST inspect immutable original reservation binding and proved terminal evidence. Identical reserve-only lookup is unresolved and must not resubmit create or allocate another ID; changed digest/kind conflicts under existing scoped policy; positive NotAdmitted is only proved before any accepted reserve/effect.

**TEST-22F92F4991ED9592EB04-R160-01 (NotRun; verifies REQ-22F92F4991ED9592EB04-R160-01).** NotRun: Recover full verified ID2 reservation with no TxBegin; same selector returns Unknown and no allocation, changed evidence conflicts, new distinctly authorized operation can consider3 only after eligible Ready. Foreign scope nondiscloses.

**REQ-22F92F4991ED9592EB04-R160-02.** The ID1 retry owner MUST support the existing read-only authorized original-key Resolve when the internally assigned ID/digest response was lost, without treating that key as a new effect request.

**TEST-22F92F4991ED9592EB04-R160-02 (NotRun; verifies REQ-22F92F4991ED9592EB04-R160-02).** NotRun: lose reply immediately after reachable reserve of ID2, restart and Resolve exact authorized original key without digest; return UnknownOutcome, no extra allocation. In separate known committed case return original terminal proof/digest; mismatching supplied digest conflicts; foreign caller receives nondisclosing refusal.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

Mode 3 D1C-ID1 only. Resolve MUST distinguish reserve-only unknown from a qualified terminal outcome without reporting an allocated ID as committed or admitting new execution. No change to G1-V, existing formats, or positive reclaim/repair qualification.

Controlling design references: [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-22F92F4991ED9592EB04-R161-01.** Resolve MUST distinguish reserve-only unknown from a qualified terminal outcome without reporting an allocated ID as committed or admitting new execution.

**TEST-22F92F4991ED9592EB04-R161-01 (NotRun; verifies REQ-22F92F4991ED9592EB04-R161-01).** Lose reply after qualified reserve 02 before TxBegin. Authorized original scoped key without digest returns unresolved and produces no new append.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

B1-ID1/H1-ID1 design candidate only; current D1C-ID1, G1-V and B1/H1 mode2 remain unchanged. No source authority, reclaim or writable historical promotion.

Controlling design references: [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md).

**REQ-22F92F4991ED9592EB04-R162-01.** Scoped historical Resolve MUST gate by current authority then by the selected prefix, returning only independently qualified original terminal receipts; reserve-only remains Unknown and later receipt existence is not exposed or used for new execution.

**TEST-22F92F4991ED9592EB04-R162-01 (NotRun; verifies REQ-22F92F4991ED9592EB04-R162-01).** NotRun: Key K reserved before selection and commits afterward; authorized lookup at the selected cut remains Unknown, another scope receives no disclosure, and no write callback runs.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

For future protected composition, resolve by original scoped identity through authorized current authority decision lineage; a newer root may include an authenticated proof of original allocation-only or terminal successor, but cannot substitute an unrelated latest decision. Root CAS timeout with no authoritative resolution retains UnknownOutcome and fence; no second reserve or re-encryption. Historical cutoff returns only exact qualified prefix under current release rights.

Controlling design references: [170-p1r1-authority-backup-and-restore.md](../../../docs/implementation/170-p1r1-authority-backup-and-restore.md) · [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-22F92F4991ED9592EB04-R163-01.** Protected retry MUST distinguish proved no-submission, authenticated original allocation-only decision, exact terminal outcome and unresolved authority; return no unauthorized identity/digest.

**TEST-22F92F4991ED9592EB04-R163-01 (NotRun; verifies REQ-22F92F4991ED9592EB04-R163-01).** NotRun: lost root CAS after reserve then unrelated key rotation; current authority lacks original decision lineage, so still UnknownOutcome/no new create; later proof of original reserve settles only burn.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Rev224 — D1C-ID1 transaction replay and stage prerequisite

**REQ-22F92F4991ED9592EB04-R224-01.** ReplayState is a private owned charged candidate (not verified provider state). Store, tenant, client, epoch1, exact d1c.create kind/key and initial digest/TxID/ObjectID retained. Checkpoint allocation ledger must seed 2..H contiguous with exact original reservation origin; existing terminal entries match one actual original allocation and nonconflicting terminal locator. Exact owner window fence keeps retired keys ineligible. Public mode3 suffix reducer consumes actual complete WAL SegmentScan, exact owner/object/writer/ordinal and cached full observed digest, no splicing distinct same-label bytes; foreign ledger or pre-cancel refusal cannot mutate candidate. Valid reserve H+1 affects only H, no F/E or result. Begin must match original, no reuse after observed begin/terminal; mutation/intent count and exact commit range/position checked in addition to WAL full-batch digest validation. Terminal decision candidate advances decision frontier/catalog epoch only; actual coherent applied state remains unqualified. Exact key-only or matching digest inspection returns candidate unknown/reserve-only/terminal/retired/conflict, never retry permission or external result.

**TEST-22F92F4991ED9592EB04-R224-01 (verifies REQ-22F92F4991ED9592EB04-R224-01).** Actual WAL reserve→abort and SHA-validated Begin/Mutation/Commit segments; original scoped key/digest and F/E/H; same-label scan splice refusal, foreign-ledger/pre-cancel refusal, checkpoint contiguous seed/retired fence, invalid duplicate reservation blocks candidate. Exact local scoped evidence recorded separately; whole-provider and production qualification remain NotRun.


## Rev225 — selected D1C-ID1 candidate custody

**REQ-22F92F4991ED9592EB04-R225-01.** Preflight MUST reserve exact retained replay key and existing outer entry slot before possible submit. Prepare does not burn H; candidate reconciliation may record exact original checked barrier only as inert replay evidence, never a stable ID. Mismatched or uncertain observation retains original evidence and fences candidate without H/F/E advancement. Terminal prepare validates exact private scan and has no physical effect; reconciliation compares scan digest and first/last coordinate before candidate cut advancement. Unknown terminal retains original ledger debt and cannot be retried as new work. Actual provider adoption and coherent typed publication remain unqualified. Selected create-only ledger requires reservation for each terminal; independently qualified nonallocation outcome-only abort is outside this restricted candidate scope (no separate outcome authority invented).

**TEST-22F92F4991ED9592EB04-R225-01.** Pass: preallocated-capacity refusal and discard before submit; actual WAL scanned exact terminal candidate, mutated descriptor and cancelled/wrong ordinal refusal before mutation. Actual qualified native barrier and uncertainty observations NotRun.


## Rev226 — canonical D1C create request and mutation binding

**REQ-22F92F4991ED9592EB04-R226-01.** Exact terminal plan uses recomputed canonical descriptor request digest, not caller-supplied matching mutation bytes as semantic proof. Original reservation and terminal observations remain separately scoped, no change to H/F/E before evidence or replay. Historical structural replay candidate remains inert and requires separately qualified semantic adoption.

**TEST-22F92F4991ED9592EB04-R226-01 (NotRun documentary status; actual local evidence separately tracked).** Native selected regression reconstructs a canonical KV descriptor and frozen digest, checks terminal cut, altered descriptor, wrong first ordinal and cancellation; only independently replayed structural commit advances candidate H/F/E.


## Rev227 — exact cross-dispatch first closed-root owner

**REQ-22F92F4991ED9592EB04-R227-01.** The actual first-root owner MUST check complete empty genesis, F0/E0/H1, no physical coverage, no allocation ledger entries, no retired windows, and no possibly submitted prior reservation. If post-submission logical installation or exact cleanup cannot be proven, fence all original charged replay entries, allocation-key custody, window inventory and any uncertain reservation, never permit speculative retry or refund.

**TEST-22F92F4991ED9592EB04-R227-01 (NotRun design status; execution evidence tracked separately).** Verify existing allocation/replay/terminal test suites, and actual independent private native fixture preserves pre-submit H and only advances from positive original evidence. Unknown owner cleanup remains fenced.


## Rev228 — successive exact creates and selected historical verification

**REQ-22F92F4991ED9592EB04-R228-01.** Expose a separate strict create-only record replay entry that checks each exact Commit range through the shared canonical owner verifier before changing F/E, including earlier commits of a complete sealed segment. Any corruption fences the candidate. Preserve existing structural diagnostic entry and make no claim that mixed or structural historical entry supplies typed readiness. Standalone allocation-only/aborted structural candidate cannot establish ordinary writer or a public receipt; row-only outcome accounting remains independently held.

**TEST-22F92F4991ED9592EB04-R228-01 (NotRun documentary status; actual local execution separately registered).** Existing selected actual create fixture replays strict positive and separate rehashed alternate invalid range, preserving H and previous F/E on refusal; structural legacy tests remain unchanged, all relevant profile regressions pass.

## Revision 229 — Separate row-only original outcome custody

**REQ-22F92F4991ED9592EB04-R229-01.** The row outcome ledger MUST retain a separately charged scoped operation identity (StoreID, tenant=StoreID, client, window 1, exact kind d1c.write, complete caller key, TxID, original request digest), rather than manufacturing a catalog allocation or row ObjectID for an outcome. Candidate history checks the exact contiguous physical range, current prior F/E, exact canonical row request and typed descriptor binding for Commit, ordered nonempty row mutations, all original fields and the actual structural terminal. Commit advances F once; named standalone or linked Abort advances physical coverage only. E and H remain unchanged in either case. Historical seed and outcomes are inert until independent owner qualification; exact previous durability, old-value visibility, and current authorization remain external prerequisites. Live preallocation holds the candidate before possible submit; only exact current original binding, terminal identity, full candidate digest and WAL-owned exact written-prefix barrier may advance a private candidate. Uncertain or mismatched stage retains exact original ledger debt and fences; no resubmission, public receipt, arbitrary semantic key limit or fabricated abort.

**TEST-22F92F4991ED9592EB04-R229-01 (NotRun; verifies REQ-22F92F4991ED9592EB04-R229-01).** Run actual checked row Commit, standalone Abort and linked Abort ranges over same physical scope; compare recorded original, conflict digest, F/E/H, physical coverage, cancellation and all charges. Wrong request, reused keys/TxID, incompatible cuts and unresolved drop MUST NOT advance or authorize a new operation. Physical end proof and Model apply are separately qualified by the coordinator.

Design requirement and runtime evidence remain distinct. This append-only body does not activate any new production profile.

## Rev254 — pre-submission replay allocation refusal cleanup

**REQ-22F92F4991ED9592EB04-R254-01.** On second retained replay-container allocation refusal, release the first charged reservation before returning. If copying a new replay key fails for work or capacity reasons, release the exact unpublished key buffer before returning. No uncertainty is fabricated for work not submitted to a physical provider. Existing unknown-after-submission retention and original operation identity rules remain unchanged.

**TEST-22F92F4991ED9592EB04-R254-01.** With retained and memory allowance sized for the first replay-entry allocation alone, constructing the second container refuses; explicit grant release settles the whole ledger to zero.
