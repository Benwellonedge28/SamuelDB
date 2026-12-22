---
document_id: "SDB-DOC-3BFC3643FB66B5282244"
title: "Rust contract: crates/samueldb-storage-native/src/page.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 151
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-storage-native/src/page.rs"
contract_level: 4
design_path: "crates/samueldb-storage-native/src/page.contract.md"
implementation_path: "crates/samueldb-storage-native/src/page.rs"
parent_contract: "docs/implementation/crates/storage-native.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-3BFC3643FB66B5282244-813FFB0E44","REQ-3BFC3643FB66B5282244-6D2BA34116","REQ-3BFC3643FB66B5282244-R151-01","REQ-3BFC3643FB66B5282244-R151-02"]
test_ids: ["TEST-3BFC3643FB66B5282244-A2E94225D0","TEST-3BFC3643FB66B5282244-1559B87472","TEST-3BFC3643FB66B5282244-988B5DEC8E","TEST-3BFC3643FB66B5282244-R151-01","TEST-3BFC3643FB66B5282244-R151-02"]
referenced_requirement_ids: ["F09","F10","F22","P099"]
prior_document_sha256: "f38d2f4364e9b1f17b7fa5773b63f2356bf530ef87eab9f958c12a9d08b5455d"
source_revision: "Rev145"
coverage_status: "R151 scoped semantic clarification; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9fa1a00d5a4ce311d8cd47b3ef57fef7e92b6ebf604640c94406307a38d852ff"
paired_requirement_tests: [{"requirement":"REQ-3BFC3643FB66B5282244-R151-01","test":"TEST-3BFC3643FB66B5282244-R151-01","status":"NotRun"},{"requirement":"REQ-3BFC3643FB66B5282244-R151-02","test":"TEST-3BFC3643FB66B5282244-R151-02","status":"NotRun"}]
---

# Rust contract: crates/samueldb-storage-native/src/page.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-storage-native/src/page.rs` · **Owner:** [storage-native authority](../../../docs/implementation/crates/storage-native.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F10](../../../docs/implementation/features/F10.md), [F22](../../../docs/implementation/features/F22.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Page bytes and required header facts produce a bounded decoded page.

This file operates inside the storage-native boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate header, length and required integrity before decoding typed payload.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Corrupt refuses a truncated declared page rather than interpreting unwritten bytes as zeros.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Declare 64 payload bytes but provide 63 and verify no page is returned.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact physical projection and retirement (R080)

Check fixed prefix, extent, integrity and authoritative identity before parsing a typed body. Reject truncation and unqualified trailing bytes, never return bytes left in a buffer from an earlier successful decode.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M13-010](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m13-010), [M39-090](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-090).

For an admitted native layout, validate declared span and registered framing against exact object-qualified bytes before exposing a decoded page. Fault oracle alters a payload byte, then separately alters both payload and untrusted local checksum; the former fails checksum and the latter still cannot replace an authoritative member identified by independently expected digest. No repair by silently zero-filling or accepting a shorter page.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input expected object reference, measured file extent and checked header/payload grants; output a private verified page or scoped damage. Validate fixed fields before allocating the variable extent, require consumed bytes to agree with the selected layout, then apply its registered checksum/identity checks before returning. Release buffer charges on all failures. An exactly bounded valid page passes; one extra unexplained byte or exhausted grant returns no stale prior page.

## Paired interface R091 · H03

[Integration rule H03](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#h03) · [Counterpart](../../../crates/samueldb-storage-native/src/checksum.contract.md).

H03 consumer of storage-native/src/checksum: validate exact declared extent and matching checksum domain, then validate authoritative identity and any required protection before passing typed payload onward. On mismatch expose no decoded page and drain buffers; no zero-fill or fallback checksum. Fixture altered data with recomputed CRC may pass the structural test but still fails the authoritative member digest/identity check.

## Implementation acceptance R094-STORAGE-01

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate PAGE-EXACT: under exact descriptor, parse fixed metadata with two resource thresholds for stored and decoded extents, prove source length/integrity, then yield one private typed page. Replay identical source with grants exactly cost and cost minus one: first succeeds; second reaches no typed output. A complete old scratch buffer must not satisfy a shorter current read. Return decoder charge on failure, preserving only caller-owned descriptor pin.

## End-to-end schedule R101-S05-2

[Implementation schedule S05](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#s05) · [Step 1](../../../crates/samueldb-storage-native/src/lib.contract.md#end-to-end-schedule-r101-s05-1) · [Step 3](../../../crates/samueldb-recovery/src/scrub.contract.md#end-to-end-schedule-r101-s05-3). Documentary acceptance only; not executed.

S05 bounded member decode, phase 2: run valid page with exact authorized descriptor and compare malformed same-size page whose local CRC was recomputed after identity/payload substitution. Structural decoder cannot bypass missing authoritative exact member match. Return only proved typed content and exact covered range; fault produces scoped damage and no stale buffered page. Return per-read allocations after drain, retain read pin as contracted.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

Design sign-off NotRun: in qualified native page reader target compare independently authored declared extent, complete scoped member digest and parsed payload; fault recomputes local checksum after substituting different valid exact-length bytes. No typed page may pass expected descriptor identity. Charge decode and physical read grants separately; malformed attempt cannot surface old buffer contents or grow accepted extent from unexplained trailing bytes.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Build handoff: require exact native PageId-qualified bounded handle, selected extent and existing registered byte/payload semantics before constructing checked private page. Validate extent and required checksum/object proof before supplying typed content to same-authority consumer, never readiness or write authority. Stop on unsupported layout/truncation and preserve scoped evidence; do not fill missing bytes, switch identity, or validate newer page for old root.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Failure decision: complete bounded page with expected identity and layout may expose private decoded data; short read, extra unexplained bytes or mismatch refuses with no prior buffer leakage. Clean disposable decoder state while owner protects expected member; a qualified re-read can resolve only original scoped page. Plausible page on different object or zero-filled tail is not repair or authoritative coverage.

## Master clause reconciliation R117 M12-003

[Pinned master clause M12-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L613-L613) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m12-003). Reviewed-partial; design only, runtime NotRun.

Page lease ownership must cover deferred decoding of any borrowed field, not merely retrieval of its page header. If a page is read in slices, attach all reads and typed borrowed views to the exact same immutable member pin until drained; reusing a decoder buffer from a succeeding page cannot change a previously returned field. Refuse a resumed slice under a different page identity rather than treating the same slot and length as proof. No mmap or new layout is implied.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: synthetic D1C native page read may deliver typed private output only after exact expected identity, qualified extent and required byte proof. Corrupt/short/unsupported read releases no partial page, preserving authorized root evidence rather than borrowing older same-sized page. Requalify matching scoped handle and complete integrity distinctly from logical application; neither successful layout nor repair candidate activates service.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency boundary: decode exact scoped qualified pages from platform/storage-api using existing encoding and protected/security proof where selected. Do not import query, recovery or transaction to determine shape, source selection or commit eligibility. Missing required extent or context fails private decode before exposing typed data; no fallback materialization from a readable unrelated member or old root.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

Worksheet PAGE-ROLE-IDENTITY-SUBSTITUTE, NotRun: expected native page and separate CRC-valid exact length page at a wrong object identity. Independent trusted member inventory requires only matched identity yield bounded typed page. Reviewer retains declared extents and actual bytes/roles, checks failure does not return old reusable buffer content or fill gaps and source unchanged; complete layout is not authority/current readiness by itself.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-016

**Physical page extent.**

- **Input and exact expected result:** Synthetic scoped native physical read contains independently formed CV1 2^128+1 field in exact authorized member extent; adjacent fault drops final low byte and returns original claim. Complete control decodes distinct value from 2^128, fault no typed page or zero padding reuse.
- **Scope, failure and reviewer evidence:** Reviewer keeps exact measured byte evidence, scope/identity and bounded read grants. Source damage doesn't authorize older member fallback or D1C commit; fixture uses admitted native layout only.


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
| Dependencies | L67: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | L29: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-3BFC3643FB66B5282244-813FFB0E44 | 12 | requirement_group |
| REQ-3BFC3643FB66B5282244-6D2BA34116 | 17 | requirement_group |
| TEST-3BFC3643FB66B5282244-A2E94225D0 | 22 | evidence_group |
| TEST-3BFC3643FB66B5282244-1559B87472 | 61 | evidence_group |
| TEST-3BFC3643FB66B5282244-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Expected immutable page identity/role, approved layout, measured file extent and resource grant yield privately fully verified bounded page or scoped structural failure.

Controlling and related design paths: [page_id.contract.md](page_id.contract.md) · [checksum.contract.md](checksum.contract.md) · [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md).

### Normative behaviour and paired verification

**REQ-3BFC3643FB66B5282244-R151-01.** MUST validate fixed fields and checked total extent before allocating payload; require exact declared length and consumption, verify selected layout/checksum/identity before returning page. Missing bytes never normalize to zero or prior page.

**TEST-3BFC3643FB66B5282244-R151-01 (NotRun; verifies REQ-3BFC3643FB66B5282244-R151-01).** Fixture page declares 12 payload bytes, actual 11: refuse as truncated, no successful page or zero-fill. Separate actual 13 with unexplained tail also refuses; complete 12 under admitted budget passes structural check alone (NotRun).

**REQ-3BFC3643FB66B5282244-R151-02.** MUST hold private buffer/charge until required page verification completes; failure or resource denial releases only its owned staging. Protected framing is separate qualified profile with authorized context and complete tag before plaintext; no fallback to unprotected or unrelated readable page.

**TEST-3BFC3643FB66B5282244-R151-02 (NotRun; verifies REQ-3BFC3643FB66B5282244-R151-02).** Prepare page whose payload is otherwise valid under exact layout but exceeds grant by 1; verify ResourceExhausted before full materialization and previous selected page unaffected. Supply equal-size wrong role/identity: refuse, no cached page returned (NotRun).

### Applicability and open decisions

Page support derives only from admitted native layout; G1-V memory does not imply native page formats; logical data semantics remain with encoding/types owners.

**Open before D4:** Actual admitted layout/roles and immutable page test vectors, allocator/resource integration and host exact-range proof need target qualification.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.
