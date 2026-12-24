---
document_id: "SDB-DOC-8863A7AF98DBD50BA987"
title: "Rust contract: crates/samueldb-core/src/database_descriptor.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 223
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-core/src/database_descriptor.rs"
contract_level: 4
design_path: "crates/samueldb-core/src/database_descriptor.contract.md"
implementation_path: "crates/samueldb-core/src/database_descriptor.rs"
parent_contract: "docs/implementation/crates/core.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-8863A7AF98DBD50BA987-813FFB0E44","REQ-8863A7AF98DBD50BA987-6D2BA34116","REQ-8863A7AF98DBD50BA987-R149-01","REQ-8863A7AF98DBD50BA987-R149-02","REQ-8863A7AF98DBD50BA987-R161-01","REQ-8863A7AF98DBD50BA987-R223-01"]
test_ids: ["TEST-8863A7AF98DBD50BA987-A2E94225D0","TEST-8863A7AF98DBD50BA987-045C4D0ACB","TEST-8863A7AF98DBD50BA987-FCECD3959D","TEST-8863A7AF98DBD50BA987-R149-01","TEST-8863A7AF98DBD50BA987-R149-02","TEST-8863A7AF98DBD50BA987-R161-01","TEST-8863A7AF98DBD50BA987-R223-01"]
referenced_requirement_ids: ["F01","F02","F04","F20","P099"]
prior_document_sha256: "c56ffc4ab310e550251780705fc19164544e8c85f50a2396e2e48c8ff4f28305"
source_revision: "Rev145"
coverage_status: "R161 D1C-ID1 scoped module reconciliation; D4 design disposition separately recorded"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "79fd9087c63aaddef82184c15b1e0181510699cf86f452b6dd567bf11ef2c878"
paired_requirement_tests: [{"requirement":"REQ-8863A7AF98DBD50BA987-R149-01","test":"TEST-8863A7AF98DBD50BA987-R149-01","status":"NotRun"},{"requirement":"REQ-8863A7AF98DBD50BA987-R149-02","test":"TEST-8863A7AF98DBD50BA987-R149-02","status":"NotRun"},{"requirement":"REQ-8863A7AF98DBD50BA987-R161-01","test":"TEST-8863A7AF98DBD50BA987-R161-01","status":"NotRun"},{"requirement":"REQ-8863A7AF98DBD50BA987-R223-01","test":"TEST-8863A7AF98DBD50BA987-R223-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-core/src/database_descriptor.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-core/src/database_descriptor.rs` · **Owner:** [core authority](../../../docs/implementation/crates/core.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F01](../../../docs/implementation/features/F01.md), [F04](../../../docs/implementation/features/F04.md), [F20](../../../docs/implementation/features/F20.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Validated store identity, effective profile and engine recovery metadata yield an immutable diagnostic descriptor.

This file operates inside the core boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep stable database identity, optional writer incarnation, effective feature evidence and commit-domain frontier distinct and redact scope-sensitive fields.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Wrong domain or contradictory durability evidence refuses descriptor publication instead of substituting an empty frontier.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Reopen a restored database and distinguish its retained logical identity from its newly fenced writer incarnation.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scoped database handles and truthful public outcomes (R080)

Capture an internally coherent view of the effective profile, database ID and frontier. Project observer-visible fields only after scope validation; an omitted or unsupported frontier is not sequence zero. Test a descriptor requested across a writer handoff: either return an authorized coherent old or new view where eligible, or refuse; do not pair the old frontier with the new writer.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M05-026](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m05-026), [M06-001](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-001), [M06-002](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-002), [M56-009](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-009), [M56-010](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m56-010).

Expose logical capability and configured grant as independent dimensions, with scoped provenance when visible. A supported unbounded-precision domain can have an exhausted operation-specific budget without its type changing; a missing descriptor/provider is separately Unsupported. Change a tenant budget and verify the logical schema and versioned format descriptors stay identical.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#root). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Inputs: authorized diagnostic query and captured coherent root/epoch/frontier. Output: redacted effective profile with exactly that cut. Never resample catalog after frontier capture. Test on a writer pause at publication: either wholly old or wholly new pair is visible, never old catalog with new frontier. No history lookup guarantee is added by exposing this diagnostic.

## Paired interface R090 · F02

[Integration rule F02](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#f02) · [Counterpart](../../../crates/samueldb-composition/src/ports/provider_set.contract.md).

F02 producer for composition/src/ports/provider_set: hand off immutable scoped profile requirements and separate logical identity, provider observation generation and operation guarantees. Descriptor alone grants no adopted port. In a fixture descriptor version matches a competing candidate with weaker persistence semantics; original requirements remain fixed and do not silently downgrade during assembly.

## Implementation acceptance R095-ROOT-03

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#root). This card is proposed; implementation and runtime observation remain unverified.

CP-03. Capture status immediately before and after publishing the first typed relation under authorized G1-V. Verify effective volatile profile plus (catalog epoch,frontier) transition (0,0)→(1,1), never mixed. Request an unqualified durable frontier on its descriptor: report absent/unsupported rather than zero. Evidence ties each projection to same incarnation and owning coherent cut.

## End-to-end schedule R099-T02-3

[Implementation schedule T02](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#t02) · [Step 1](../../../crates/samueldb-core/src/identity.contract.md#end-to-end-schedule-r099-t02-1) · [Step 2](../../../crates/samueldb-core/src/context.contract.md#end-to-end-schedule-r099-t02-2). Documentary acceptance only; not executed.

T02 · Step 3 of 3. Project the permitted descriptor only at current authorized publication boundary, preserving root/epoch/frontier separately from hidden scope facts. Positive active grant returns coherent tuple and no data/route side effects. Revoked or wrong issuer returns nondisclosing refusal with zero emitted hidden readiness, rather than guessing status or returning a less-qualified current descriptor.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R099-T02 the authorized descriptor must agree with one pinned root/epoch/frontier evidence tuple, not a fieldwise mix assembled from two moments. Use a known extra denied scope as redaction control and inspect public representation and diagnostic shape independently. Do not sign off if refusal leaks looked-up readiness or the old authority survives rotation.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Consume a single coherent authoritative root, epoch and frontier tuple after the catalog/context owners pin it and disclosure policy is resolved. Return only the approved descriptor view and documented redactions to the requesting façade. A mixed-time tuple or rotated authority blocks release; refusal must not disclose private readiness or looked-up identity as a side channel.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

An approved descriptor from one pinned root, policy epoch and frontier can yield its authorized view with explicit redaction. Mixed-time evidence, denied scope or rotated authority stops publication without disclosing looked-up identity or readiness. Drop private descriptor material and release only its pins; repeat disclosure with a new coherent cut and current grant rather than replaying an older assembled view.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Bind the observable descriptor to a coherent publish tuple at one cut, then apply current disclosure before returning any selected facts. Keep profile capability, current readiness, root generation and hidden scope distinct; authentication and provider discovery do not imply that information may be emitted. Unknown or stale authority results in nondisclosing refusal.

## Release qualification relevance R123

[Named release boundaries](../../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

First-build G1-V needs coherent surfaced root/epoch/frontier evidence at one permitted cut. A mixed-generation descriptor that happens to contain valid fields is a release blocker; compare with an independent authorized root observation and retain denied scope redaction. No descriptor success qualifies persistence, external role discovery or protected profile behavior.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Core owns lifecycle representation, not catalog/storage, consensus or policy implementation. Construct the scoped descriptor from current engine-port evidence and foundational identity, with the calling boundary doing required disclosure checks. Do not import provider internals to infer missing fields; an incoherent or unauthorized tuple withholds output.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

G1V-DESC-HANDOVER: Keep a genesis handle descriptor beside a fresh descriptor after creating items, then publish a data-only write. Compare each sampled metadata tuple to (frontier, catalog epoch) of (0,0), (1,1) and (2,1) as applicable. Retain separately the handles' pinned versions and current open-state descriptors so a live descriptor cannot pass as an old snapshot proof.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L35: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L35: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R123 | Review section |
| Observability | L61: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-8863A7AF98DBD50BA987-813FFB0E44 | 12 | requirement_group |
| REQ-8863A7AF98DBD50BA987-6D2BA34116 | 17 | requirement_group |
| TEST-8863A7AF98DBD50BA987-A2E94225D0 | 22 | evidence_group |
| TEST-8863A7AF98DBD50BA987-045C4D0ACB | 61 | evidence_group |
| TEST-8863A7AF98DBD50BA987-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consumes authorized descriptor request and one immutable owner-published cut tuple with database identity, incarnation, admitted profile/capability evidence and owner frontier/catalog epoch. Produces redacted diagnostic descriptor or omission/refusal; it is a view, not a snapshot token, readiness authority or permission grant.

Controlling and related design paths: [core.md](../../../docs/implementation/crates/core.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [02-core-api-identities.md](../../../docs/implementation/02-core-api-identities.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [349-r051-first-implementation-handoff.md](../../../docs/implementation/349-r051-first-implementation-handoff.md) · [database.contract.md](database.contract.md) · [context.contract.md](context.contract.md) · [identity.contract.md](identity.contract.md) · [visibility.contract.md](../../samueldb-mvcc/src/visibility.contract.md).

### Normative behaviour and paired verification

**REQ-8863A7AF98DBD50BA987-R149-01.** MUST obtain one coherent tuple from engine/transaction owner and preserve identity, lifecycle/incarnation, effective profile, frontier and catalog epoch distinctions. Never independently resample a component across publication or use missing frontier as genesis zero.

**TEST-8863A7AF98DBD50BA987-R149-01 (NotRun; verifies REQ-8863A7AF98DBD50BA987-R149-01).** Observe metadata at genesis (0,0), schema cut (1,1) and data cut (2,1); pause writer at switch and repeatedly request descriptor. Each admitted tuple must equal authorized complete old/new pair; inject missing frontier and verify it does not become (0,0). Distinguish pinned old read contexts from live descriptor.

**REQ-8863A7AF98DBD50BA987-R149-02.** MUST validate current disclosure scope before deriving/projection of descriptor fields and refuse or explicitly omit unsupported, incoherent or unauthorized evidence. Descriptor publication MUST NOT mint a ready handle, read pin, durable success, recovery or history guarantee.

**TEST-8863A7AF98DBD50BA987-R149-02 (NotRun; verifies REQ-8863A7AF98DBD50BA987-R149-02).** Create two instances with equal numeric frontier but different incarnation, request B descriptor with A authority and compare hook count to valid A request. B reveals no foreign fields, names or existence; inject contradictory claimed durable frontier into volatile descriptor and refuse without issuing readiness or writer token.

### Applicability and open decisions

Core owns representation only; owner facts injected through existing seams; no direct catalog/WAL or storage read. G1-V descriptor contains no durable receipt or recoverable commit history.

**Open before D4:** Exact descriptor/public field schema, authorization projection and coherent capture mechanism await qualified profile implementation and review.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 161 — D1C-ID1 scoped durable module reconciliation

For mode3, descriptor carries reported StoreID, requested/observed profile, owner-admitted frontier and allocation-proof availability only from current qualified source. A copied descriptor/readiness report is not a live provider binding, instance incarnation, lease or permission. Do not expose raw physical/member details or reconstruct H from descriptor counts. No independent serialization format assigned; portable display data cannot deserialize into authority.

Controlling design references: [database.contract.md](database.contract.md) · [capability.contract.md](capability.contract.md) · [readiness.contract.md](../../samueldb-composition/src/readiness.contract.md).

**REQ-8863A7AF98DBD50BA987-R161-01.** MUST keep mode3 descriptor metadata inert and distinguish missing allocation proof from an owner-confirmed qualified frontier.

**TEST-8863A7AF98DBD50BA987-R161-01 (NotRun; verifies REQ-8863A7AF98DBD50BA987-R161-01).** Proposed NotRun: copy a descriptor displaying a valid frontier and high-water; attempt open from copied fields without a live admitted owner binding, expect refusal and no Ready.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Rev223 — selected D1C-ID1 Core owner seam

**REQ-8863A7AF98DBD50BA987-R223-01.** DurableDescriptor is inert diagnostic projection of owner-recovered frontier/catalog and allocation-proof availability. Missing current admission/registry state clears effective capability and allocation-proof flag; copied value cannot construct live scope or recover ownership.

**TEST-8863A7AF98DBD50BA987-R223-01 (verifies REQ-8863A7AF98DBD50BA987-R223-01).** Independent fixture Ready then unresolved/closed displays unavailable effective capability and no allocation-proof flag. Exact local execution evidence separate; full provider, release and production qualification remain NotRun.
