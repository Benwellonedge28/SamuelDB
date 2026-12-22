---
document_id: "SDB-DOC-874CC0537DBD7B0FBCFB"
title: "Rust contract: crates/samueldb-catalog/src/version.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 164
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-catalog/src/version.rs"
contract_level: 4
design_path: "crates/samueldb-catalog/src/version.contract.md"
implementation_path: "crates/samueldb-catalog/src/version.rs"
parent_contract: "docs/implementation/crates/catalog.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-874CC0537DBD7B0FBCFB-813FFB0E44","REQ-874CC0537DBD7B0FBCFB-6D2BA34116","REQ-874CC0537DBD7B0FBCFB-R149-01","REQ-874CC0537DBD7B0FBCFB-R149-02","REQ-874CC0537DBD7B0FBCFB-R160-01","REQ-874CC0537DBD7B0FBCFB-R164-01"]
test_ids: ["TEST-874CC0537DBD7B0FBCFB-A2E94225D0","TEST-874CC0537DBD7B0FBCFB-FEAEA5B23F","TEST-874CC0537DBD7B0FBCFB-3C46EDE415","TEST-874CC0537DBD7B0FBCFB-R149-01","TEST-874CC0537DBD7B0FBCFB-R149-02","TEST-874CC0537DBD7B0FBCFB-R160-01","TEST-874CC0537DBD7B0FBCFB-R164-01"]
referenced_requirement_ids: ["F14","F73"]
prior_document_sha256: "ed928a3a90ccdd510a457378519929d510ba648bff78c39cf03262522167613a"
source_revision: "Rev145"
coverage_status: "R164 typed reference Query and advisory index design; Q0 scoped gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6f679efdc2616b7c8743c76bca404e164fe1533c3cffdaa489bf392ea198571b"
paired_requirement_tests: [{"requirement":"REQ-874CC0537DBD7B0FBCFB-R149-01","test":"TEST-874CC0537DBD7B0FBCFB-R149-01","status":"NotRun"},{"requirement":"REQ-874CC0537DBD7B0FBCFB-R149-02","test":"TEST-874CC0537DBD7B0FBCFB-R149-02","status":"NotRun"},{"requirement":"REQ-874CC0537DBD7B0FBCFB-R160-01","test":"TEST-874CC0537DBD7B0FBCFB-R160-01","status":"NotRun"},{"requirement":"REQ-874CC0537DBD7B0FBCFB-R164-01","test":"TEST-874CC0537DBD7B0FBCFB-R164-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-catalog/src/version.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-catalog/src/version.rs` · **Owner:** [catalog authority](../../../docs/implementation/crates/catalog.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F14](../../../docs/implementation/features/F14.md), [F73](../../../docs/implementation/features/F73.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Captured catalog identity and epoch plus a qualified change → checked provisional successor coordinate or refusal.

This file operates inside the catalog boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Keep exact catalog coordinate separate from format capability negotiation, data frontier and publication authority.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported when required profile absent; no silent downgrade

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Unknown required flag refuses before state mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Pinned catalog and schema compatibility (R080)

Check expected catalog generation independently of codec and capability editions. Refuse unknown required flags even if a reader parses every descriptor; preserve an optional field opaquely only on a qualified forwarding path.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input CapturedCatalogEpoch and ValidatedCreate; output successor catalog coordinate as part of the private candidate. Check expected current epoch and checked successor, distinguish catalog epoch from data frontier, and publish only with coordinator decision. Overflow/stale values leave both coordinates untouched. Fixture: qualified create at epoch 1 can produce 2; read-only finish and an abort never advance it.

## Paired interface R091 · J06

[Integration rule J06](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#j06) · [Counterpart](../../../crates/samueldb-catalog/src/transaction.contract.md).

J06 producer for catalog transaction staging. Check catalog coordinate, base epoch, checked successor and no wrap before exposing proposed successor, never treating resource flags as an epoch generator. Evidence is provisional and captured-root scoped. Fixture: base epoch 1 can reserve candidate 2; overflow cannot wrap to zero even with approved DDL.

## Implementation acceptance R095-QUERY-02

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-B02 catalog coordinate is not a data counter. At synthetic D1C catalog epoch 1 and commit 4, admit one row-only write yielding commit 5 with epoch 1, then a separately replay-keyed qualified create may yield epoch 2/commit 6. Control stage create with stale expected epoch 1 after it has advanced; refuse before new attempt admission rather than minting another successor. Record authoritative paired coordinate in receipt disposition and release any provisional allocator reservation.

## End-to-end schedule R099-Q02-1

[Implementation schedule Q02](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#q02) · [Step 2](../../../crates/samueldb-schema/src/field.contract.md#end-to-end-schedule-r099-q02-2) · [Step 3](../../../crates/samueldb-catalog/src/transaction.contract.md#end-to-end-schedule-r099-q02-3). Documentary acceptance only; not executed.

Q02/1 candidate epoch. Begin with synthetic qualified D1C catalog epoch 1, commit position 3, current authorized exclusive writer, and a single CreateRelation request. Derive checked candidate epoch 2 distinct from commit coordinate, only provisional before decision. Exhausted/stale expected epoch fails without changing frontier or retaining usable tentative candidate.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Measure actual before/after catalog epoch paired with data commit frontier across one row-only write, qualified create and authorized abort fixtures. Independent counter oracle increments catalog epoch only for valid known create, not any terminal or row commit. Wrapped successor, exposing provisional epoch before decision or treating stale expected epoch as a fresh proposal blocks qualification without regard to final names.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Derive provisional catalog successor from authorized frozen root/epoch evidence through catalog's allowed core/types/error edges. Check exact expected epoch and checked increment, pass candidate coordinate to catalog transaction boundary, and publish only with matching authoritative decision. A stale/exhausted coordinate or unknown result leaves prior epoch intact; neither row advancement nor physical manifest generation substitutes for catalog publication.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A checked catalog successor of epoch 2 from authorized prior epoch 1 remains provisional until authoritative known create result. If old epoch is stale, increment unavailable or result unresolved, catalog owner keeps prior coordinate and releases only known-unused candidate state. Retry only from freshly bound qualified create conditions or resolve original uncertain decision via receipt; no counter wrap, guessed increment or fresh retry identity for accepted uncertain operation.

## Local profile reconciliation R121

[Controlling local design](../../../docs/implementation/71-d1c-catalog-records.md) · [Per-file source and profile register](../../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Reconcile the catalog epoch of each accepted synthetic D1C create with its authoritative decision position and ordered descriptor history before trusting a checkpoint base. Catalog epoch must advance only for the exact qualified committed catalog operation; abort-only terminal coverage and idle checkpoint generation cannot manufacture epoch gaps or successors. Descriptor epoch matching a position numerically does not replace coordinate provenance.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

G1-V required typed catalog coordinate independent of data frontier. LV2 should show create at 1/1, LV3 row write at frontier 2 with catalog epoch still 1, and refused/no-op attempt preserving both. Checked exhaustion and cancellation before publication cannot expose provisional successor. Gate first build if fail; no fallback to plain integer wrap, physical manifest generations or invented logical receipt.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Derive typed candidate coordinate using current catalog-root/expected epoch through permitted core/types evidence. Keep catalog coordinate divorced from manifest generation, provider counter and allocator representative. Transaction/recovery owner supplies authoritative decision before current version changes; no direct WAL-dependent publication or counter guessed from disk. Overflow, stale expectation and unknown effect stop without new committed epoch.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Measure pairs (commit frontier,catalog epoch) across first G1-V single create then valid row-only write and canceled next write before publication. Independent model expects (1,1),(2,1),(2,1), with canceled attempt exposing no candidate successor. Record exact scoped API labels and retain version-token rejection near overflow as a separate bounded negative; do not treat fixture arithmetic as observed runtime evidence.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-QRY-002

**Separate catalog and data coordinates.**

- **Input and exact expected result:** Synthetic G1-V create at frontier 1 and catalog epoch 1, then row-only Put of id=2^60+1 at frontier 2 and unchanged epoch 1. Independently compare exact key 1152921504606846977 to 2^60=1152921504606846976; row magnitude is not a catalog counter
- **Scope, failure and reviewer evidence:** Refuse stale or counter-exhausted next admission without wrap. Capture coherent (root,frontier,catalog epoch), exact key witness and canceled/no-effect unchanged coordinates; no WAL attribution.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R110 | Review section |
| Data model | L27: Pinned catalog and schema compatibility (R080) | Review section |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L95: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R113 | Review section |
| Serialization | L13: literal candidate | Review context |
| Compatibility | L1: Rust contract: crates/samueldb-catalog/src/version.rs | Review section |
| Observability | L55: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-874CC0537DBD7B0FBCFB-813FFB0E44 | 12 | requirement_group |
| REQ-874CC0537DBD7B0FBCFB-6D2BA34116 | 17 | requirement_group |
| TEST-874CC0537DBD7B0FBCFB-A2E94225D0 | 22 | evidence_group |
| TEST-874CC0537DBD7B0FBCFB-FEAEA5B23F | 55 | evidence_group |
| TEST-874CC0537DBD7B0FBCFB-3C46EDE415 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 149 — lifecycle, capability and catalog authority reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Input: authorized captured catalog identity/root/epoch and validated proposed change; output: checked provisional successor catalog coordinate or typed refusal. Catalog epoch is distinct from data frontier, schema/type editions, manifest generation and provider counters; coordinator alone establishes publication.

Controlling and related design paths: [catalog.md](../../../docs/implementation/crates/catalog.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [88-g1v-acceptance-and-release-order.md](../../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [transaction.contract.md](transaction.contract.md) · [validation.contract.md](validation.contract.md).

### Normative behaviour and paired verification

**REQ-874CC0537DBD7B0FBCFB-R149-01.** MUST derive successor from admitted current expected epoch using checked increment within the profile-declared representation, retain it privately and install only after matching owner decision. Stale epoch or overflow rejects without consuming name, ID, epoch or advancing data frontier; no wrap or gap.

**TEST-874CC0537DBD7B0FBCFB-R149-01 (NotRun; verifies REQ-874CC0537DBD7B0FBCFB-R149-01).** NotRun: start qualified epoch 7/frontier 12, stage successor 8. Cancel before owner switch: tuple stays (12,7), candidate invisible. With expected epoch 6 refuse before candidate; maximum u64 D1C epoch plus create refuses, never wraps to genesis.

**REQ-874CC0537DBD7B0FBCFB-R149-02.** MUST preserve catalog epoch on read-only and row-only operations; data frontier advances independently on qualified data commit. Empty genesis (0,0) has no hidden bootstrap event. Unsupported required semantic/format flag cannot be repaired by selecting a different catalog generation.

**TEST-874CC0537DBD7B0FBCFB-R149-02 (NotRun; verifies REQ-874CC0537DBD7B0FBCFB-R149-02).** NotRun: G1-V genesis (frontier,epoch)=(0,0); single create commits (1,1), row-only write commits (2,1), read end and canceled candidate preserve (2,1). Independently attempt required unsupported capability with otherwise valid epoch 1 and verify refusal, no fallback or new version.

### Applicability and open decisions

G1-V uses volatile catalog coordinate and no durable historical receipt; D1C positive u64 descriptor epoch and manifest checks inherit exact physical profile. Schema and codec versions remain separate owners.

**Open before D4:** Open: concrete version type and checked limit, publication/cut synchronization and overflow test under compiled profile; no invented version number.

**Revision history:** R149 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Candidate D1C-ID1, provisional fresh-store mode 3 only; synthetic, not activated. Mode 1, mode 2 preassigned fixtures, G1-V, and all existing encodings and fixtures remain unchanged. This adds no dependency edge or authority.

Controlling design references: [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [71-d1c-catalog-records.md](../../../docs/implementation/71-d1c-catalog-records.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md).

**REQ-874CC0537DBD7B0FBCFB-R160-01.** MUST keep catalog epoch, committed frontier and allocation H separate: one verified create increments epoch, data-only retains it, reservation and abort do not advance it; known stale epoch rejects before submitting reservation.

**TEST-874CC0537DBD7B0FBCFB-R160-01 (NotRun; verifies REQ-874CC0537DBD7B0FBCFB-R160-01).** NotRun: Clean E=0/F=0/H=1 -> reserve ...02 -> abort yields E=0/F=0/H=2; reserve ...03 followed by committed create yields E=1/H=3.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 164 — Typed reference query and advisory index reconciliation

Separate opt-in G1-V typed reference query only; existing G1-V API and selectors are unchanged. Catalog version binding MUST use exact admitted epoch, not a version inferred from a matching schema name or field count. No executable code or production activation.

Controlling design references: [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-874CC0537DBD7B0FBCFB-R164-01.** Catalog version binding MUST use exact admitted epoch, not a version inferred from a matching schema name or field count.

**TEST-874CC0537DBD7B0FBCFB-R164-01 (NotRun; verifies REQ-874CC0537DBD7B0FBCFB-R164-01).** Pass E2 descriptor with E1 data and same two visible field names; fail scope verification before evaluation.

This amendment scopes proposed G1-V-Q0 and distinct future index eligibility. It neither activates a build cell nor changes earlier profiles, protected qualification, runtime evidence, or formats.
