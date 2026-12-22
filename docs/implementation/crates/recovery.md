---
document_id: "SDB-DOC-324CBB8B95CC80807A07"
title: "Implementation contract: samueldb-recovery"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 197
status: "draft"
implementation_status: "not-assessed"
component: "recovery"
contract_level: 2
design_path: "docs/implementation/crates/recovery.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["checkpoint","wal","transaction","storage-api","catalog","core","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-324CBB8B95CC80807A07-R151-01","REQ-324CBB8B95CC80807A07-R151-02","REQ-324CBB8B95CC80807A07-R197-01"]
test_ids: ["TEST-324CBB8B95CC80807A07-EFF5EF978D","TEST-324CBB8B95CC80807A07-R151-01","TEST-324CBB8B95CC80807A07-R151-02","TEST-324CBB8B95CC80807A07-R197-01"]
referenced_requirement_ids: ["F11","F19"]
prior_document_sha256: "b264642563545a2ce2f288bf7c4fe67f82e1d4a4fa28f5f639bfe57b6be686d7"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b05b659c5ff9889793cdda1278050a003b861d904a712e50461c7ea74c6af736"
paired_requirement_tests: [{"requirement":"REQ-324CBB8B95CC80807A07-R151-01","test":"TEST-324CBB8B95CC80807A07-R151-01","status":"NotRun"},{"requirement":"REQ-324CBB8B95CC80807A07-R151-02","test":"TEST-324CBB8B95CC80807A07-R151-02","status":"NotRun"},{"requirement":"REQ-324CBB8B95CC80807A07-R197-01","test":"TEST-324CBB8B95CC80807A07-R197-01","status":"NotRun"}]
r197_review: {"disposition":"Exact scoped design candidate; owner approval pending; runtime NotRun","remaining_gate":"Owner approval exact provider-independent P011 structural parser/match and private test scope. Real P1R1 cipher, detached authenticated root/current freshness provider, key custody, live open and restore remain held; actual source/runtime NotRun."}
---

# Implementation contract: samueldb-recovery

**Status:** proposed implementation contract. Implement this crate only at its feature gate; do not stub unfinished variants.

## Inputs, outputs and ownership
**Export surfaces:** RecoveryPlan,VerifiedPrefix,ReplayOutcome,QuarantineReason.
**Behavior:** Validate manifest and required history then apply deterministic recorded decisions via transaction port. Never invent mutation from logical query.
**Allowed direct internal dependencies:** [checkpoint](checkpoint.md), [wal](wal.md), [transaction](transaction.md), [storage-api](storage-api.md), [catalog](catalog.md), [core](core.md), [error](error.md).
**Feature work:** [F11](../FEATURE-REGISTER.md#f11), [F19](../FEATURE-REGISTER.md#f19).
**Authority contracts:** [04-wal-and-local-commit](../04-wal-and-local-commit.md).

## Acceptance and failure handling
Replay twice gives equal state and receipts; missing required prefix fails closed; staged dead bytes not authority.
Do not replace a specified error with an unqualified fallback. Use the development defaults for tests and leave unqualified optional capabilities disabled.

## Planned source and manifests
| Path in repository | Module contract | Verification |
|---|---|---|
| `crates/samueldb-recovery/Cargo.toml` | **Cargo:** Declare only approved direct edges from crate contract, feature-gate optional libraries, and expose no unstaged provider by default. | Build default and each qualified feature; run acyclic dependency and lock/provenance checks. |
| `crates/samueldb-recovery/src/lib.rs` | **lib:** Declare owned types and intentionally small public façade; private helpers remain local. This entry point does not create an independent authority. | Compile minimal features and prove disallowed dependency exports absent. |
| `crates/samueldb-recovery/src/replay.rs` | **replay:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |
| `crates/samueldb-recovery/src/analysis.rs` | **analysis:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-recovery/src/redo.rs` | **redo:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-recovery/src/undo.rs` | **undo:** deliver the named crate function through its declared input/scope and result types above. Propagate typed failure; do not add a cross-layer side effect. | Verify nominal result and deterministic refusal using the crate acceptance cases above. |
| `crates/samueldb-recovery/src/validation.rs` | **validation:** Consume verified epoch/snapshot and resource context; return named proposed plan or validation result before side effects. Expose unsupported or stale conditions. | Inject stale snapshot, excessive cost or scope mismatch; no unauthorized or unvalidated activation. |
| `crates/samueldb-recovery/src/recovery_state.rs` | **recovery state:** Handle lifecycle of the named objects from verified immutable identities/frontiers. Future effect may only publish through owner-authorized fenced transition. | Fault either side of owner publication; verify old-state safety and no partial visible success. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Inputs, outputs and ownership | Review section |
| Scope | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L5: Inputs, outputs and ownership | Review section |
| Does not own | L7: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | L7: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | L16: Planned source and manifests | Review section |
| Dependencies | L8: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L5: Inputs, outputs and ownership | Review section |
| Behaviour | L7: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L13: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L12: Acceptance and failure handling | Review section |
| Reliability | L12: Acceptance and failure handling | Review section |
| Recovery | L1: Implementation contract: samueldb-recovery | Review section |
| Persistence | L8: literal candidate | Review context |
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
| TEST-324CBB8B95CC80807A07-EFF5EF978D | 12 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Recovery owns authority-bound analysis, validation, replay plan and private deterministic reconstruction through transaction port; exposes RecoveryPlan, VerifiedPrefix, ReplayOutcome and QuarantineReason. Storage supplies physical facts, checkpoint qualified base, WAL ordered decision evidence; owner controls application/publication. Direct internal ceiling checkpoint/wal/transaction/storage-api/catalog/core/error.

Controlling and related design paths: [Cargo.toml.contract.md](../../../crates/samueldb-recovery/Cargo.toml.contract.md) · [lib.contract.md](../../../crates/samueldb-recovery/src/lib.contract.md) · [analysis.contract.md](../../../crates/samueldb-recovery/src/analysis.contract.md) · [validation.contract.md](../../../crates/samueldb-recovery/src/validation.contract.md) · [replay.contract.md](../../../crates/samueldb-recovery/src/replay.contract.md) · [redo.contract.md](../../../crates/samueldb-recovery/src/redo.contract.md) · [undo.contract.md](../../../crates/samueldb-recovery/src/undo.contract.md) · [recovery_state.contract.md](../../../crates/samueldb-recovery/src/recovery_state.contract.md) · [protected_authority.contract.md](../../../crates/samueldb-recovery/src/protected_authority.contract.md) · [scrub.contract.md](../../../crates/samueldb-recovery/src/scrub.contract.md) · [04-wal-and-local-commit.md](../04-wal-and-local-commit.md) · [91-d1c-crash-evidence-matrix.md](../91-d1c-crash-evidence-matrix.md).

### Normative behaviour and paired verification

**REQ-324CBB8B95CC80807A07-R151-01.** MUST refuse ordinary readiness when selected verified required history cannot be reconstructed, even if another valid older root or candidate looks complete. Pin exact source/root/terminal scope, distinguish blocked evidence from proven corruption, and require coherent replay and independently verified current adoption/reopen.

**TEST-324CBB8B95CC80807A07-R151-01 (NotRun; verifies REQ-324CBB8B95CC80807A07-R151-01).** Execute D1C crash matrix P09 and P12: new selected root lacks required manifest/outcome, or independently acknowledged abort disappears after restart. In both cases no fallback, no new writer, no successful rollback or verified-loss-free claim; retain diagnostic and resolution evidence. An old authority is eligible only if independently proved current and its required chain intact.

**REQ-324CBB8B95CC80807A07-R151-02.** MUST preserve exactly-once ordered logical effects and original outcome evidence, include abort-only physical links, and distinguish readable surviving bytes from qualified durability proof; no reissuing operation or re-querying live state to compensate. Unknown terminal resolves same scoped original identity or remains quarantined.

**TEST-324CBB8B95CC80807A07-R151-02 (NotRun; verifies REQ-324CBB8B95CC80807A07-R151-02).** P03: complete commit bytes readable, sync uncertain. Before recovered provider barrier, remain UnknownOutcome and fence. After same scope/root/terminal verified and barrier re-established, apply once through owner; repeated recovery preserves identical rows and one original receipt. P05 durable abort restores same disposition without changing logical cut.

### Applicability and open decisions

Design-only D1/D1C candidate; G1-V volatile fresh-open not restart recovery. Optional protected, distributed and historical profiles have distinct proof/activation. No implicit durability or authorization.

**Open before D4:** Provider re-established barrier, durable recovery/sync/file namespace, independent crash fault matrix and reviewed activation remain NotRun; no D4 certification.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 197 — Candidate design closure

owner scope REC-BOOT-STRUCT1. REC-BOOT-STRUCT1: proposed default-off rec-boot-struct1 recovery selector, exactly existing lib.rs and protected_authority.rs plus inherited Error seven roles (lib,error,error_category,error_code,error_context,diagnostic,result), one normal Recovery→Error only; Error→none. No dev/build/native/external/proc-macro/host provider, Resource edge, actual manifest or other recovery selector. Native x86_64-unknown-linux-gnu Rust1.97.1/edition2021/resolver2 proposed same reference basis; existing REC-EVIDENCE-V1 unchanged.

Private structural P011 v1.0 parser accepts independently admitted complete immutable envelope span and caller-preheld checked inspection-work allowance, no authority supplied by bytes. Caller scope/profile/completeness/current stop already admitted; local inspect only authorized span, charge actual read/check before each referenced byte; unobserved/resource stop returns actual scoped refusal, never malformed verdict for uninspected content. Require ≥16 bytes completed span before header inspection, exact ASCII SDBBOOT1, decode major/minor little-endian and metadata u32; prove 16+extent equals actual span using checked conversion/add. If registered envelope extent valid but unsupported version, Unsupported without interpreting fields. For exact 1.0 require metadata length125 and file length141. Walk six fields strictly ordered IDs1..6, each header 8 bytes id LE16, flags LE16 exactly1, value length LE32; checked remaining extent before each bounded read, fixed widths [4,16,8,1,32,16]. ID1 exact P1R1; ID2 nonzero StoreID; ID3 generation u64 LE; ID4 one byte equal generation mod2 (0/1); ID5 exact opaque 32-byte claimed digest, not recomputed as proof; ID6 nonzero 16-byte proof-context ID. End precisely141, no trailing. Return structural borrowed BootMetadataView including original exact slice and six typed field views (generation/slot inline); no allocation/normalized reserialization or actual digest/crypto. Verified complete malformed domain returns InvalidValue; unsupported version Unsupported; exhausted inspection/cancel actual reached disposition. Generation value not current authority; zero not automatically invalid because original registry does not specify nonzero generation; parity required. No root/slot lookup, API accepts no path or key, no future minor registry or fallback. Independent scope check BootMatches(view, expected StoreID,generation,slot,digest,proof context) compares field claims with separately admitted expected exact fixture values, returns typed structural match/mismatch only, never evidence of signature/freshness/open or semantic authority. Current expected record deliberately comes from fixture author, not parsed data. No new Error codes/format assignment. Immutable original backing caller-owned, borrow lifetime only; no protected plaintext or provider effects.

Controlling design references: [ARCHITECTURE.md](../../ARCHITECTURE.md) · [204-p011-protected-bootstrap-byte-registry.md](../204-p011-protected-bootstrap-byte-registry.md) · [protected_authority.contract.md](../../../crates/samueldb-recovery/src/protected_authority.contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-recovery/Cargo.toml.contract.md) · [52-safe-rust-and-contract-governance.md](../52-safe-rust-and-contract-governance.md).

**REQ-324CBB8B95CC80807A07-R197-01.** owner MUST preserve exact positive structural P011 parser/match without authenticated root or live capability.

**TEST-324CBB8B95CC80807A07-R197-01 (NotRun; verifies REQ-324CBB8B95CC80807A07-R197-01).** PB-O01 structural success and expected tuple match remain distinct from authentication and freshness; zero live opens. Rust NotRun.

**Design handoff disposition:** Exact scoped design candidate; owner approval pending; runtime NotRun.

**Remaining gate:** Owner approval exact provider-independent P011 structural parser/match and private test scope. Real P1R1 cipher, detached authenticated root/current freshness provider, key custody, live open and restore remain held; actual source/runtime NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.
