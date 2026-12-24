---
document_id: "SDB-DOC-089B5A02FD931DE60462"
title: "Rust contract: crates/samueldb-transaction/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 18
package_revision: 232
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-transaction/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-transaction/src/lib.contract.md"
implementation_path: "crates/samueldb-transaction/src/lib.rs"
parent_contract: "docs/implementation/crates/transaction.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-089B5A02FD931DE60462-813FFB0E44","REQ-089B5A02FD931DE60462-6D2BA34116","REQ-089B5A02FD931DE60462-R150-01","REQ-089B5A02FD931DE60462-R150-02","REQ-089B5A02FD931DE60462-R156-01","REQ-089B5A02FD931DE60462-R159-01","REQ-089B5A02FD931DE60462-R196-01","REQ-089B5A02FD931DE60462-R216-01","REQ-089B5A02FD931DE60462-R219-01","REQ-089B5A02FD931DE60462-R220-01","REQ-089B5A02FD931DE60462-R220-02","REQ-089B5A02FD931DE60462-R221-01","REQ-089B5A02FD931DE60462-R221-K1-01","REQ-089B5A02FD931DE60462-R222-01","REQ-089B5A02FD931DE60462-R224-01","REQ-089B5A02FD931DE60462-R225-01","REQ-089B5A02FD931DE60462-R227-01","REQ-089B5A02FD931DE60462-R229-01","REQ-089B5A02FD931DE60462-R231-01","REQ-089B5A02FD931DE60462-R232-01"]
test_ids: ["TEST-089B5A02FD931DE60462-A2E94225D0","TEST-089B5A02FD931DE60462-9FC8F8A341","TEST-089B5A02FD931DE60462-A565AFE1CA","TEST-089B5A02FD931DE60462-R150-01","TEST-089B5A02FD931DE60462-R150-02","TEST-089B5A02FD931DE60462-R156-01","TEST-089B5A02FD931DE60462-R159-01","TEST-089B5A02FD931DE60462-R196-01","TEST-089B5A02FD931DE60462-R216-01","TEST-089B5A02FD931DE60462-R219-01","TEST-089B5A02FD931DE60462-R220-01","TEST-089B5A02FD931DE60462-R220-02","TEST-089B5A02FD931DE60462-R221-01","TEST-089B5A02FD931DE60462-R221-K1-01","TEST-089B5A02FD931DE60462-R222-01","TEST-089B5A02FD931DE60462-R224-01","TEST-089B5A02FD931DE60462-R225-01","TEST-089B5A02FD931DE60462-R227-01","TEST-089B5A02FD931DE60462-R229-01","TEST-089B5A02FD931DE60462-R231-01","TEST-089B5A02FD931DE60462-R232-01"]
referenced_requirement_ids: ["F04","F11","F13","F67","P099"]
prior_document_sha256: "f87403cb5d401bed7b2971a055be981cdd3de6fc6b4c5511cfd6d169f0555b1c"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f4524b9e222ee6b60eb98910cf6532a3b308ee6c0050ed485c490f49185cdcee"
paired_requirement_tests: [{"requirement":"REQ-089B5A02FD931DE60462-R150-01","test":"TEST-089B5A02FD931DE60462-R150-01","status":"NotRun"},{"requirement":"REQ-089B5A02FD931DE60462-R150-02","test":"TEST-089B5A02FD931DE60462-R150-02","status":"NotRun"},{"requirement":"REQ-089B5A02FD931DE60462-R156-01","test":"TEST-089B5A02FD931DE60462-R156-01","status":"NotRun"},{"requirement":"REQ-089B5A02FD931DE60462-R159-01","test":"TEST-089B5A02FD931DE60462-R159-01","status":"NotRun"},{"requirement":"REQ-089B5A02FD931DE60462-R196-01","test":"TEST-089B5A02FD931DE60462-R196-01","status":"NotRun"},{"requirement":"REQ-089B5A02FD931DE60462-R216-01","test":"TEST-089B5A02FD931DE60462-R216-01","status":"NotRun"},{"requirement":"REQ-089B5A02FD931DE60462-R219-01","test":"TEST-089B5A02FD931DE60462-R219-01","status":"NotRun"},{"requirement":"REQ-089B5A02FD931DE60462-R220-01","test":"TEST-089B5A02FD931DE60462-R220-01","status":"NotRun"},{"requirement":"REQ-089B5A02FD931DE60462-R220-02","test":"TEST-089B5A02FD931DE60462-R220-02","status":"NotRun"},{"requirement":"REQ-089B5A02FD931DE60462-R221-01","test":"TEST-089B5A02FD931DE60462-R221-01","status":"NotRun"},{"requirement":"REQ-089B5A02FD931DE60462-R221-K1-01","test":"TEST-089B5A02FD931DE60462-R221-K1-01","status":"NotRun"},{"requirement":"REQ-089B5A02FD931DE60462-R222-01","test":"TEST-089B5A02FD931DE60462-R222-01","status":"NotRun"},{"requirement":"REQ-089B5A02FD931DE60462-R224-01","test":"TEST-089B5A02FD931DE60462-R224-01","status":"NotRun"},{"requirement":"REQ-089B5A02FD931DE60462-R227-01","test":"TEST-089B5A02FD931DE60462-R227-01","status":"NotRun"},{"requirement":"REQ-089B5A02FD931DE60462-R229-01","test":"TEST-089B5A02FD931DE60462-R229-01","status":"NotRun"},{"requirement":"REQ-089B5A02FD931DE60462-R231-01","test":"TEST-089B5A02FD931DE60462-R231-01","status":"NotRun"},{"requirement":"REQ-089B5A02FD931DE60462-R232-01","test":"TEST-089B5A02FD931DE60462-R232-01","status":"NotRun"}]
r196_review: {"disposition":"Exact scoped design candidate; owner review pending, runtime NotRun","remaining_gate":"Pure transaction decision-plan fixture pending scope approval. Real lock authority, durable receipts, root transaction/owner lease arbitration and actual resource release stay held."}
r216_prior_document_sha256: "2fb1da168d38e3c8d628539312da06540169d4c90e095d7fb61f821d18c3ad93"
r219_prior_document_sha256: "0fc9e2fd3a200d102213412d56ec5420b4c11358ae67603ae7468eddb4f49221"
r220_prior_document_sha256: "37951a8addceff2e692a6ba6087e34a058140bc8efa2d26665f92bd4391c53a6"
r221_prior_document_sha256: "2449cda2429fe2cb974c9b20a72fffa44bf50dd356692a9c82da64576da7df29"
r221_review: {"disposition":"owner-test-pass","remaining_gate":"Exact selected host integration and release/hosted qualification tracked separately; prior paired statuses preserved."}
r221_integrated_review: {"join_source":"8ceb3decbbd2d7e5774828002548deea4f8946ffd318639ff6b8c6907c322225","k1_source":"060675dbf9172c06fc1ea0e00b119c67b6afa0c17578d9772942668f3edfc0fc","scope":"Original base contract preserved; both separately scoped implementation candidate clauses, paired tests, and build features retained. Actual host and release evidence recorded separately."}
---

# Rust contract: crates/samueldb-transaction/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-transaction/src/lib.rs` · **Owner:** [transaction authority](../../../docs/implementation/crates/transaction.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F04](../../../docs/implementation/features/F04.md), [F11](../../../docs/implementation/features/F11.md), [F13](../../../docs/implementation/features/F13.md), [F67](../../../docs/implementation/features/F67.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the transaction boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for transaction; bind declared sibling modules (closed_scope, commit, deadlock, durability, isolation, job_receipts, manager, retry, rollback, savepoint and other declared peers), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## AP1 verdict composition and lifecycle façades (R082)

Expose begin/submit/resolve via the owner without a public setter for commit position or fabricated terminal evidence. Scoped write admission creates an opaque operation context, not a committed receipt. An in-process caller holding a preview or savepoint cannot mint terminal success or bypass the isolation admission path.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M04-005](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m04-005), [M06-007](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-007), [M56-014](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-014), [M57-022](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-022).

The façade expresses one typed logical effect and its admitted isolation/durability, leaving decisions to transaction authority. A local atomic volatile path satisfies specified local effect and visibility but is not durable ACID. A caller may not use the common API to acquire write authority by creating a receipt object or use default settings to silently select weaker isolation.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#fixtures). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Use same public begin/submit surface for two explicitly different eligible profiles. G1-V admits one local writer and returns only CommittedVolatile after coherent root switch; verified D1C Resolve may return existing original durable result under authorized evidence. Passing former outcome, preview or unqualified reservation back in as durability proof refuses before admission. Verify private constructors, terminal current-scope fence and no optional profile activation by import.

## Paired interface R092 · R07

[Integration rule R07](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r07) · [Counterpart](../../../crates/samueldb-resource/src/priority.contract.md).

R07 consumer of resource/src/priority: enforce requested isolation and current ownership after eligible scheduler dispatch; a queue slot is not a writer permit. In explicit single-writer profile a higher-priority contender sees Busy/qualified wait rather than preempting an already-admitted applicable durable decision. Use one authority outcome and exact charge release for a withdrawn request.

## Implementation acceptance R097-ROOT-10

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#root). This card is proposed; implementation and runtime observation remain unverified.

AC-D10. Under explicit local volatile profile run BeginRead, then permitted BeginWrite under dedicated writer handle. Reject conversion of the first immutable reader into a writer merely by obtaining later schema or correctly spelled key. The writer creates one eligible volatile effect, shows no durable receipt, and independently ends read pin. Compare type/call failure and actual effect count through public entry surface.

## End-to-end schedule R102-T04-3

[Implementation schedule T04](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t04) · [Step 1](../../../crates/samueldb-resource/src/lib.contract.md#end-to-end-schedule-r102-t04-1) · [Step 2](../../../crates/samueldb-distributed/src/transaction.contract.md#end-to-end-schedule-r102-t04-2). Documentary acceptance only; not executed.

T04 · Step 3 of 3. Compare matching authoritative common decision control with interrupted lookup. The first exposes one scoped terminal disposition and actual effects under the profile's rules; the latter exposes unresolved outcome, never per-participant success. Cleanup releases request-local charges but leaves durable prepare protections until qualified resolution; reattempt does not allocate an unrelated transaction ID.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R102-T04 compare independently observed participants' durable prepares and one scoped common decision in the permitted control. Drop the decision lookup after both prepares in negative and observe no per-participant success or presumed abort. Release request-local grants but retain qualified durable protections; the same original operation identity remains available for lawful resolution.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Expose existing typed transaction boundaries after named profile, authoritative engine port and resource ownership are qualified. Route scoped attempts through the existing manager/state/effect owners, leaving durable and distributed decision evidence to their real owners. Never pass a staged receipt or a partial participant result as terminal success; unresolved protection survives facade cleanup.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

If the exact original owner proves a known terminal result, the transaction facade can return that authorized result without adding effects. A known pre-effect refusal can release only the current private stage; a missing common decision after preparation must preserve unknown outcome and the original holds. Resolve the exact operation with current scope before any effectful retry, never synthesize abort or participant success.

## Master clause reconciliation R117 M14-001

[Pinned master clause M14-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L697-L697) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m14-001). Reviewed-partial; design only, runtime NotRun.

Resolve feature-specific stage requests through one root transaction authority. Open admission and resource ownership before write staging, then expose only a decision issued by the admitted attempt's owner. Index, catalog and model adapters cannot make their own terminal decisions. Unsupported profiles expose neither a fake empty success nor an unqualified terminal receipt.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

First G1-V requires exact typed route through the established state/manager owners, one-writer visibility and known pre-effect cleanup, without a durable API claim. D1C/DT1 qualification remains separate. Missing observed original effect or hidden retry fallback blocks the asserted profile; an apparently successful operation cannot stand in for broader transaction proof.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

The facade may expose owned typed transaction operations over the declared core/resource/WAL/MVCC/catalog/model/schema/security and storage/index interface edges. It must not pull in concrete storage, a server, replication or distributed coordination to complete ordinary local APIs. An unavailable qualified owner produces scoped refusal rather than a temporary competing terminal-decision implementation.

## Implementation evidence packet R135

[Complete worksheet index and review order](../../../docs/implementation/466-r135-complete-implementation-evidence-index.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet PUBLIC-PROFILE-AUTHORITY, NotRun: compare explicit admitted G1-V root operation with same typed request demanding synthetic D1C durability but no qualified provider. Independent oracle admits only named volatile control, while durable refusal changes no state and cannot obtain ACK or new profile by public helper. Reviewer retains planned API misuse/negative compile case, active-provider/effect trace and scoped grant release; typed handle alone cannot create durable outcome.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-089B5A02FD931DE60462-813FFB0E44 | 12 | requirement_group |
| REQ-089B5A02FD931DE60462-6D2BA34116 | 17 | requirement_group |
| TEST-089B5A02FD931DE60462-A2E94225D0 | 22 | evidence_group |
| TEST-089B5A02FD931DE60462-9FC8F8A341 | 61 | evidence_group |
| TEST-089B5A02FD931DE60462-A565AFE1CA | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 150 — transaction, snapshot and provider authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Transaction crate root façade binds declared owner-local modules and reviewed public semantic interfaces Transaction, CommitCoordinator, CommitReceipt, OutcomeLookup under explicit qualified profile. Importing namespace creates no writer or runtime service.

Controlling and related design paths: [transaction.md](../../../docs/implementation/crates/transaction.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [transaction.contract.md](transaction.contract.md) · [manager.contract.md](manager.contract.md) · [commit.contract.md](commit.contract.md) · [retry.contract.md](retry.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

### Normative behaviour and paired verification

**REQ-089B5A02FD931DE60462-R150-01.** MUST keep direct internal dependency ceiling wal/mvcc/catalog/schema/model/security/storage-api/index-api/core/resource/error, no concrete recovery/native storage or transport/client dependencies; bind only declared modules and public narrow owner interface. No wildcard private validators, raw writer/receipt constructors, hidden provider initialization.

**TEST-089B5A02FD931DE60462-R150-01 (NotRun; verifies REQ-089B5A02FD931DE60462-R150-01).** Inspect compile namespace and approved dependency declaration for each enabled target; attempt exposed raw writer manufacture or reverse recovery dependency, fail API/activation. Minimal explicit volatile façade import causes zero provider open, WAL or writer hooks. Runtime compile NotRun until source.

**REQ-089B5A02FD931DE60462-R150-02.** MUST gate operation profiles through reviewed capability and authority evidence; volatile G1-V does not expose durable receipt/resolve, optional OCC/savepoint/deadlock/job receipts remain unsupported until independent qualification; no feature default silently widens public semantics.

**TEST-089B5A02FD931DE60462-R150-02 (NotRun; verifies REQ-089B5A02FD931DE60462-R150-02).** Request each of durable replay, savepoint or multiple concurrent writers against minimum volatile façade; reject except named baseline Busy for second writer, no optional authority. Qualified future D1C may expose original lookup with proper proof; enabling one module does not enable others.

### Applicability and open decisions

No source/API activation or stable Rust representation negotiated; parent crate owns decision semantics while implementation composition is separate.

**Open before D4:** Actual public names, visibility, feature selectors and locked dependency closure remain implementation choices subject to review.

**Revision history:** R150 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 156 — G1-V semantic reconciliation

Declare VolatileAdapter<S: VolatileStorePort> as the existing transaction-owned reusable public assembly type for the explicit G1-V host. Construction from supplied safe storage-api provider and approved local owner context is inert: it cannot create Registry QualifiedPort, Core permits or public Ready. Public Core EnginePort implementation uses model-owned canonical operation request/results and transaction-owner CommittedVolatile; opaque associated token constructors, provider internals, private stage and mutable state remain inaccessible through public exports. The host/example supplies concrete provider and static registry binding, not transaction semantics. No concrete storage-memory, direct types or composition edge is needed. Exact model types are reached through model's own public request/response carriers; no duplicate type or direct type-pass-through workaround.

Controlling design references: [transaction.contract.md](transaction.contract.md) · [lib.contract.md](../../samueldb-core/src/lib.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [transaction.md](../../../docs/implementation/crates/transaction.md).

**REQ-089B5A02FD931DE60462-R156-01.** The transaction facade MUST expose reusable generic VolatileAdapter without exporting constructors for owner tokens or Core/registry qualification proofs.

**TEST-089B5A02FD931DE60462-R156-01 (NotRun; verifies REQ-089B5A02FD931DE60462-R156-01).** NotRun: example assembles one admitted adapter against memory provider; integration fixture selects same reusable adapter against qualified test port. Public negative compile probe for private writer-token constructor or QualifiedPort construction fails; import/adapter construction performs no storage or network open.

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 157 — G1-V semantic reconciliation

The reusable adapter's public EnginePort implementation selects the exact revised model operation/result carriers and transaction-owned AbortedVolatile and CommittedVolatile associated outcome types; private provider member-borrow, prepared-root and writer/read tokens are never public constructors. The only encoding invocation route is the narrow existing encoding-owner entry roles re-exported via approved storage-api, for canonical model carrier values; no direct transaction→types, encoding, storage-memory or composition dependency added. Exact close/retirement observations remain owner lifecycle results, no durable receipt or optional profile activated.

### Rev157 first-profile module admission register

For the explicit first G1-V library cell, the eligible planned source module set (relative to this crate src directory, with .rs suffix) is: `commit.rs`, `durability.rs`, `isolation.rs`, `lib.rs`, `manager.rs`, `rollback.rs`, `state.rs`, `transaction.rs`, `transaction_id.rs`. Exclude from this cell: `closed_scope.rs`, `deadlock.rs`, `job_receipts.rs`, `retry.rs`, `savepoint.rs`. Reusable VolatileAdapter generic over storage-api, exact local single writer, typed staging, isolation, cleanup and commit. Durability branch only explicit unsupported required durable and known volatile result; no WAL/receipt, retry resolver, job receipts, lock/deadlock/savepoint or optional OCC. This is an owner-constrained proposed module admission set, not an observed module import graph or an instruction to implement an entire shared module. Restrict each included shared module to the stated first-profile branch; expose only the qualified re-exports and keep internal helpers private. Explicitly cfg-exclude other files and non-G1-V code paths from this cell. If an included module requires an excluded module, an unreviewed import or an absent helper, stop before changing the graph and reconcile the owning port; do not remove a required fixture or add a default feature to make the build pass. The actual Rust module/import/target graph, cfgs, compilation and behavioral acceptance remain NotRun.

Controlling design references: [transaction.contract.md](transaction.contract.md) · [database.contract.md](../../samueldb-core/src/database.contract.md) · [model.contract.md](../../samueldb-model/src/model.contract.md) · [engine.contract.md](../../samueldb-storage-api/src/engine.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [transaction.md](../../../docs/implementation/crates/transaction.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [commit.contract.md](commit.contract.md) · [durability.contract.md](durability.contract.md) · [isolation.contract.md](isolation.contract.md) · [manager.contract.md](manager.contract.md) · [rollback.contract.md](rollback.contract.md) · [state.contract.md](state.contract.md) · [transaction_id.contract.md](transaction_id.contract.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Facade leaks optional/durable authority across profiles.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md) · [89-d1c-safe-provider-and-fencing.md](../../../docs/implementation/89-d1c-safe-provider-and-fencing.md).

**REQ-089B5A02FD931DE60462-R159-01.** Facade MUST expose first durable features only under qualified D1C owner/provider, without treating volatile tokens, job callbacks, savepoints or deadlock capability as durable constructors.

**TEST-089B5A02FD931DE60462-R159-01 (NotRun; verifies REQ-089B5A02FD931DE60462-R159-01).** NotRun: Attempt durable Resolve via volatile facade and baseline savepoint via durable facade; reject before dependent allocation or append.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

### Rev160 D1C-ID1 planned module admission register

The exact scoped mode3 library source module set (relative to src, all existing paths) is: `closed_scope.rs`, `commit.rs`, `durability.rs`, `isolation.rs`, `lib.rs`, `manager.rs`, `retry.rs`, `rollback.rs`, `state.rs`, `transaction.rs`, `transaction_id.rs`. Exclude from this cell: `deadlock.rs`, `job_receipts.rs`, `savepoint.rs`. Role: Single writer and exact immutable durable original key/digest, mode3 standalone reservation, qualified terminal and coherent publication, scoped historical Resolve, distinct cleanup. No deadlock victims, job receipts, savepoints, or optional concurrent-write. The listed module presence specifies only this branch; optional sibling branches stay cfg-excluded. Existing G1-V register, if present, remains unchanged. Actual selected import/export graph, feature closure and source compilation are NotRun. No new source or directory path.

Controlling design references: [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [closed_scope.contract.md](closed_scope.contract.md) · [commit.contract.md](commit.contract.md) · [durability.contract.md](durability.contract.md) · [isolation.contract.md](isolation.contract.md) · [manager.contract.md](manager.contract.md) · [retry.contract.md](retry.contract.md) · [rollback.contract.md](rollback.contract.md) · [state.contract.md](state.contract.md) · [transaction.contract.md](transaction.contract.md) · [transaction_id.contract.md](transaction_id.contract.md).

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 196 — Candidate design closure

Separate default-off tx-plan-v1 selected lib/deadlock/job_receipts/savepoint and Resource/Error; positive pure complete decision-plan helpers on synthetic immutable original identities and bounded state. No actual lock manager, root commit/abort, durable receipt, storage write, global grant or persistent job. Preserve existing G1-V/D1C and optional selected profiles unchanged; no graph union. Result proposals are inert to actual owner authority.

Controlling design references: [transaction.md](../../../docs/implementation/crates/transaction.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [315-r047-transaction-recovery-contract.md](../../../docs/implementation/315-r047-transaction-recovery-contract.md).

**REQ-089B5A02FD931DE60462-R196-01.** Transaction pure proposal facade MUST not convert positive finite computation into actual abort/commit/release authorization.

**TEST-089B5A02FD931DE60462-R196-01 (NotRun; verifies REQ-089B5A02FD931DE60462-R196-01).** TP-01: selected positive graph/receipt/marker fixtures return proposal data; no API to effect actual owner/publication. Default inert. NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner review pending, runtime NotRun.

**Remaining gate:** Pure transaction decision-plan fixture pending scope approval. Real lock authority, durable receipts, root transaction/owner lease arbitration and actual resource release stay held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 216 — Qualified static extension façade

**REQ-089B5A02FD931DE60462-R216-01.** The explicit extension MAY expose Q0Adapter and reviewed evaluator/role-restricted scanner interfaces plus checked row-result disposal. These interfaces MUST NOT create an operation permit, provider/row lease, independent public pre-release result or per-call evaluator injection. Existing baseline exports remain independent of the optional selector.

**TEST-089B5A02FD931DE60462-R216-01 (NotRun for complete production contract).** Compile the native trusted static Query evaluator binding through actual registered adapter; confirm no public constructor for scanner row or pre-release staging token, and no ordinary Scan path activation.


## Revision 219 — static AGG0 owner interface and shared read lifecycle

**REQ-089B5A02FD931DE60462-R219-01.** The q0-read-extension facade exports the distinct Q0AggregateEvaluator, Q0AggregateAdapter, Q0AggregateScanner and private-field Q0AggregateScanRow role interface alongside the existing projection Q0 exports. These names do not mint an engine registration, scanner, permit, row or provider; aggregate scanner omits physical count and lends operands only. The existing Core Q0EnginePort, cancellation and sole result transfer are unchanged; neither SQL/SDL nor grouped aggregate activation is implied.

**TEST-089B5A02FD931DE60462-R219-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Selected Transaction compilation and clippy passed, all 5 unit and 4 compile-fail doctests passed. New public aggregate scanner compile-negative confirms no physical count method; public construction of aggregate lending row denied. Ordinary/default compatibility evidence separately recorded.

This exact native volatile candidate changes no package edges, source formats, Core gate, external service, runtime activation or wider profile maturity. Earlier clauses remain authoritative outside this scoped refinement.


## Revision 220 — GROUP0 grouped owner integration

**REQ-089B5A02FD931DE60462-R220-01.** Under the existing q0-read-extension facade, expose distinct Q0GroupedAdapter, Q0GroupedEvaluator, Q0GroupedScanner and private-field Q0GroupedScanRow role interfaces; no new package or dependency edge. Scanner provides only owner-lent authorized grouping key/operand references and cooperative current-attempt checkpoints. No raw-row constructor, physical-count accessor, public provider, result-transfer or authorization mint exists. GROUP0 registration and the agg0-grouped Query selector remain separate from AGG0 and ordinary Q0.

**TEST-089B5A02FD931DE60462-R220-01 (NotRun for full acceptance; scoped executed evidence recorded separately).** Source and selected compile checks recorded separately; negative scanner/row controls target the exact public seam. Full acceptance outside this scoped native profile remains NotRun.

This exact local candidate changes no package edges, source format, Core gate, external service or wider profile maturity. Earlier clauses remain authoritative outside this scoped refinement.


## Revision 220 — approved exact Q0-ORDER1 original owner handoff

**REQ-089B5A02FD931DE60462-R220-02.** Facade exports only separately reviewed ORDER1 adapter/evaluator, typed lending row/scan seam and post-drain check-only checkpoint under existing q0-read-extension. No new package, feature, direct dependency, provider API, source/finish token or authority constructor is created. Existing baseline and aggregate interfaces remain distinct.

**TEST-089B5A02FD931DE60462-R220-02 (NotRun for full acceptance; scoped local evidence follows).** Scoped Transaction q0-read-extension check, all-target Clippy -D warnings, 5 unit tests + 5 compile-fail doctests passed. ORDER1 row-private constructor denial is a new negative control. Registered live Query, graph and final host evidence independently run; broader acceptance NotRun.


### Joint Rev220 integration note

The GROUP0 and Q0-ORDER1 clauses above share the single inherited Transaction inventory/scan, explicit EOF, checked drain and Core transfer gate. The prechecked object selector now distinguishes Aggregate, Grouped and Ordered purpose variants without converting any one role to another. GROUP0 retains exact pre-scan charged preparation and single consumption; ORDER1 uses the distinct post-drain private materialization and cooperative current-attempt checkpoint. Each remains separately reviewed and activated, with no mixed request or new dependency.


## Revision 221 — SQL-J1 local reference owner implementation

**REQ-089B5A02FD931DE60462-R221-01.** Export Q0JoinAdapter, Q0JoinEvaluator, Q0JoinScanner and opaque constructor-private Q0JoinScanRow only with join-read-extension. The reviewed owner seam exposes role fields and checked scanner transitions, not raw provider handles, counts, descriptor authority or caller-created source rows. Existing ordinary typed Q0, aggregate, group and order exports unchanged.

**TEST-089B5A02FD931DE60462-R221-01.** Compile-fail doctests Q0JoinScanRow::new and Q0JoinScanner::row_bound prove no external constructor or physical count API; selected local Transaction checks pass. No claim that compile-fail proves semantic authorization.


## Rev221 — SDL-K1 transaction implementation

**REQ-089B5A02FD931DE60462-R221-K1-01.** K1 facade exposes independently gated typed K1Evaluator, K1Adapter, K1PointBacking and checked release; original native result enum is retained in one charged positional buffer, exactly Found or NotFound. It cannot synthesize provider pins, promote a scan proof, or publish a result. Existing selected facades unchanged.

**TEST-089B5A02FD931DE60462-R221-K1-01 (verifies REQ-089B5A02FD931DE60462-R221-K1-01).** Check default-off surface, K1 selected compile, and invalid cross-class publication/proof in independent tests. Independent final integration evidence is recorded in the separate verification register; hosted CI and production qualification remain NotRun.


### Joint Rev221 integration note

SQL-J1 and SDL-K1 remain separate, default-off statically reviewed roles on the same original Core transfer/cancellation gate. Join requires its exact same-pin left/right replay closure and may not substitute point evidence; K1 requires its exact single point child and may not substitute scan evidence. Both manifest feature selections can compile together without cross-admitting a request. No additional provider, publication gate, or dependency edge is introduced.

Rev221 R194 exact selector clarification: the request supplies only an inert stable ID and neutral syntax, not a raw-name ObjectRef. The trusted registered adapter checks current rights and retrieves the exact immutable descriptor by stable ID under the original captured Catalog cut; Model mints its opaque ObjectRef::Handle locally before Query receives any descriptor/key binding. No second lookup, caller-minted handle, or raw-name fallback is admitted. The handle is not returned to the requestor.


## Rev222 — selected TX-PLAN-V1 implementation

**REQ-089B5A02FD931DE60462-R222-01.** The independently gated deadlock, job_receipts and savepoint modules expose only inert synthetic plan APIs, never commit, abort, release of actual resource tokens or live ownership authority. No operational graph union. Exact borrowed synthetic AtomicBool cancellation is checked before every charged observation and final plan output; failure never constitutes a success or actual owner cancellation authority.

**TEST-089B5A02FD931DE60462-R222-01 (verifies REQ-089B5A02FD931DE60462-R222-01).** TP-01: select tx-plan-v1 with and without g1-v; actual synthetic tests and prior scope regressions, mixed compile refusal. Actual local execution evidence is tracked separately; whole-program and production acceptance remain NotRun.


## Rev224 — D1C-ID1 transaction replay and stage prerequisite

**REQ-089B5A02FD931DE60462-R224-01.** Mode3 separate source set includes exact existing planned closed_scope and retry; previous volatile source symbols remain cfg-gated by g1-v, synthetic plan symbols independently gated. Replay and stage assessment export candidate/prerequisite APIs only, not serving D1C EnginePort or durable receipts. No direct recovery integration or new authority.

**TEST-089B5A02FD931DE60462-R224-01 (verifies REQ-089B5A02FD931DE60462-R224-01).** Run candidate structural replay fixture/strict checks under exact d1c-id1, prior profile suites, and mixed refusal. Exact local scoped evidence recorded separately; whole-provider and production qualification remain NotRun.


## Rev225 — selected D1C-ID1 candidate custody

**REQ-089B5A02FD931DE60462-R225-01.** Expose only selected mode3 private candidate staging/reconciliation, distinct from the previous volatile and plan cells. No new normal dependency or native serving adapter. Candidate API conveys no Ready, stable ObjectID or external terminal receipt.

**TEST-089B5A02FD931DE60462-R225-01.** Pass: selected D1C candidate suite and strict Clippy. Native/coherent root qualification NotRun.


## Rev227 — exact cross-dispatch first closed-root owner

**REQ-089B5A02FD931DE60462-R227-01.** The selected D1C-ID1 feature exports LocalCreateCoordinator, LocalWalTarget and LocalCreateProgress only as the exact first closed-root private owner cell; no DurableEnginePort, public committed receipt, encryption, or ordinary Ready is introduced.

**TEST-089B5A02FD931DE60462-R227-01 (NotRun design status; execution evidence tracked separately).** Independent linked actual Core/Registry/Native/WAL/Transaction fixture calls the exact staged/reservation/commit sequence; checks private status and coordinates without external receipt.

## Revision 229 — Separate row outcome and fixed-catalog private coordinator exports

**REQ-089B5A02FD931DE60462-R229-01.** The d1c-id1 independent feature MAY export RowReplayBinding, RowOutcomeLedger, PreparedRowTerminal and LocalRowCoordinator as owner-local checked candidate seams. Keep existing feature exclusions and source roles. The unforgeable current physical attempt, exact native barrier and coherent typed private Model installation are separate from candidate outcomes. These exports MUST NOT imply public commit receipts, serving readiness, recovered writer admission or other profile activation. No new direct dependency or unsafe exception.

**TEST-089B5A02FD931DE60462-R229-01 (NotRun; verifies REQ-089B5A02FD931DE60462-R229-01).** Compile selected independent D1C and every previous volatile/query/plan feature scope; verify no cross-feature activation and that row-only terminal cannot mint an allocation or public commit receipt.

Design requirement and runtime evidence remain distinct. This append-only body does not activate any new production profile.

## Revision 231 — Private point result type in independent D1C profile

**REQ-089B5A02FD931DE60462-R231-01.** Export LocalPointResult only alongside the existing d1c-id1 local row coordinator. Its construction is private to current checked Get path. It exposes a charged owner-local typed row or authorized absence and its exact current frontier/original position, with consuming checked disposal. No public database release permit, commit receipt, writer capability, read pin, historical selector or profile activation is created by the type. Earlier features remain mutually exclusive and unchanged.

**TEST-089B5A02FD931DE60462-R231-01 (NotRun; verifies REQ-089B5A02FD931DE60462-R231-01).** Compile d1c-id1 and all prior feature scopes. Confirm LocalPointResult construction cannot be fabricated from public raw fields and existing public writer/receipt APIs are not widened.

The documented requirement and actual runtime evidence are distinct; this amendment preserves prior bodies and adds no public profile activation.

## Revision 232 — Owner-private Scan types in independent durable feature

**REQ-089B5A02FD931DE60462-R232-01.** Export LocalScanResult and LocalScanRow only under d1c-id1 alongside selected current local row coordinator. Private constructors, original frontier and visible row positions, borrowed read-only access to charged copied typed keys/rows, private has-more fact and consuming checked disposal. Neither export is a public result-release permit, cursor, pin, historical read authority or write admission. Existing profiles, dependency edges and feature exclusions remain unchanged.

**TEST-089B5A02FD931DE60462-R232-01 (NotRun; verifies REQ-089B5A02FD931DE60462-R232-01).** Build/test selected D1C and prior independent volatile/query/plan features, compile-negative attempts at forged result fields, and verify caller disposes copied page without retiring original history.

This append-only design adds owner-private candidate scope only. Runtime evidence, public result publication and full profile qualification remain distinct.

## Rev254 — selected private staged import inspection export

**REQ-089B5A02FD931DE60462-R254-01.** Existing default-off d1c-id1 MAY export PrivateImportStage and RecoveredImportStageCandidate as exact checked private create+insert-only staged census. Neither carries writer, receipt, model or owner-publication authority. No feature or dependency is added; full owner authority remains separately held. Companion [state.contract.md](state.contract.md) owns exact checks, scope and testing.

## Rev256 — prospective private import plan export

**REQ-089B5A02FD931DE60462-R256-01.** Existing default-off d1c-id1 MAY export PreparedPrivateImportPlan and PlannedPrivateImportOperation as inert move-only original-prefix/typed exact planned request custody with checked disposal. This is not a public write, receipt, grant or native owner admission. No feature/dependency or default activation changes. See [state.contract.md](state.contract.md) for exact constraints, owner boundaries and tests.

## Rev257 — private original terminal and inert prospective image exports

**REQ-089B5A02FD931DE60462-R257-01.** Existing default-off d1c-id1 MAY export PrivateCreateTerminal and ProspectivePrivateImportImage as inert exact original replay observation and owned prospective bytes. Neither issues a receipt, grant, writer, resolved public child or authority. Existing selected feature edges remain unchanged; companion [state.contract.md](state.contract.md) defines validation and ownership.

## Rev258 — private-only selected original logical disposition exports

**REQ-089B5A02FD931DE60462-R258-01.** Only default-off private-staging-settlement-fixture exports PrivateOriginalLogicalDrain and PrivateImportSettlementDisposition; both are inert exact selected proof inputs/outputs, no constructor from caller labels, no child/lease release authority or public receipt. Original actual Catalog/replay disposal, full roster preflight and checked once-only old diagnostic/marker disposal own source details in [transaction.contract.md](transaction.contract.md) and [state.contract.md](state.contract.md).

## Rev259 — selected private successor intent export

**REQ-089B5A02FD931DE60462-R259-01.** Only separate default-off private-staging-successor-fixture exports PrivateNextStageIntent. This is one-use immutable first proposed stage and complete retained roster custody, not writer admission, actual terminal, receipt or ordinary Core operation. Source detail and current-owner boundaries: [state.contract.md](state.contract.md).

## Rev260 — selected private first extent and typed post-effect evidence exports

**REQ-089B5A02FD931DE60462-R260-01.** Separate default-off private-staging-dispatch-fixture exports PreparedPrivateNextExtent and PrivateStageReplayCandidate, exact first prospective extent and independent actual typed replay evidence only. Neither contains a write permit, positive Native barrier proof, Model installation, public result or next-stage authority. See [state.contract.md](state.contract.md).

## R262 — selected retained plan and disposition interface
**REQ-089B5A02FD931DE60462-R262-01.** Export only move-only RetainedPrivateImportPlan and borrowed PrivateImportDisposition under the separate default-off selector. Exact row-owner Retirement transfers existing immutable plan and independently observed actual postimage into separate retained diagnostic custody, not new retirement authority. Borrow results from original plan, live selected post-retirement permit and independently read scan; no receipt, writer or subsequent dispatch surface.

## R263 — retargeted immutable whole-plan intent
**REQ-089B5A02FD931DE60462-R263-01.** Export selected RetargetedPrivateImportIntent only. It owns the same move-only original complete retained roster, actual prior postimage, charged exact next Core owner record and inert next-only prospective extent, with checked fresh identity/cut. Getters are inert borrowed diagnostics, not a permit, physical write, actual terminal, public Model state or receipt. Original normal and selected prefix encoders retain existing byte format.

## R264 — exact second prospective/actual typed evidence
**REQ-089B5A02FD931DE60462-R264-01.** Export selected PrivateFollowingDispatchExtent (borrows immutable next extent under exact Prepared permit) and PrivateFollowingStageReplayCandidate (retained strict actual complete typed replay evidence under genuine Pending). Neither owns physical submission, file barrier, current Security policy, public Model installation, normal result, receipt, retirement or any third operation.
