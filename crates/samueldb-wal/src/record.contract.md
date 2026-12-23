---
document_id: "SDB-DOC-2649B6376DE87BEFBCC3"
title: "Rust contract: crates/samueldb-wal/src/record.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 224
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-wal/src/record.rs"
contract_level: 4
design_path: "crates/samueldb-wal/src/record.contract.md"
implementation_path: "crates/samueldb-wal/src/record.rs"
parent_contract: "docs/implementation/crates/wal.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-2649B6376DE87BEFBCC3-813FFB0E44","REQ-2649B6376DE87BEFBCC3-6D2BA34116","REQ-2649B6376DE87BEFBCC3-R151-01","REQ-2649B6376DE87BEFBCC3-R151-02","REQ-2649B6376DE87BEFBCC3-R159-01","REQ-2649B6376DE87BEFBCC3-R160-01","REQ-2649B6376DE87BEFBCC3-R163-01","REQ-2649B6376DE87BEFBCC3-R197-01","REQ-2649B6376DE87BEFBCC3-R224-01"]
test_ids: ["TEST-2649B6376DE87BEFBCC3-A2E94225D0","TEST-2649B6376DE87BEFBCC3-045C4D0ACB","TEST-2649B6376DE87BEFBCC3-FCECD3959D","TEST-2649B6376DE87BEFBCC3-R151-01","TEST-2649B6376DE87BEFBCC3-R151-02","TEST-2649B6376DE87BEFBCC3-R159-01","TEST-2649B6376DE87BEFBCC3-R160-01","TEST-2649B6376DE87BEFBCC3-R163-01","TEST-2649B6376DE87BEFBCC3-R197-01","TEST-2649B6376DE87BEFBCC3-R224-01"]
referenced_requirement_ids: ["F09","F11","P099"]
prior_document_sha256: "1b560e8cc5b6e3770805df5c92b44359efb85107725ffd1ee36b588cd35cc318"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fe9901c04b8a239beacf4b06253073d191c4b7bdd3d53b05877d29cde864e8bd"
paired_requirement_tests: [{"requirement":"REQ-2649B6376DE87BEFBCC3-R151-01","test":"TEST-2649B6376DE87BEFBCC3-R151-01","status":"NotRun"},{"requirement":"REQ-2649B6376DE87BEFBCC3-R151-02","test":"TEST-2649B6376DE87BEFBCC3-R151-02","status":"NotRun"},{"requirement":"REQ-2649B6376DE87BEFBCC3-R159-01","test":"TEST-2649B6376DE87BEFBCC3-R159-01","status":"NotRun"},{"requirement":"REQ-2649B6376DE87BEFBCC3-R160-01","test":"TEST-2649B6376DE87BEFBCC3-R160-01","status":"NotRun"},{"requirement":"REQ-2649B6376DE87BEFBCC3-R163-01","test":"TEST-2649B6376DE87BEFBCC3-R163-01","status":"NotRun"},{"requirement":"REQ-2649B6376DE87BEFBCC3-R197-01","test":"TEST-2649B6376DE87BEFBCC3-R197-01","status":"NotRun"},{"requirement":"REQ-2649B6376DE87BEFBCC3-R224-01","test":"TEST-2649B6376DE87BEFBCC3-R224-01","status":"NotRun"}]
r197_review: {"disposition":"Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun","remaining_gate":"F1 unsealed-versus-sealed history recovery classification and actual crash/replay/provider proof remain independently held; no WAL replay implementation implied."}
---

# Rust contract: crates/samueldb-wal/src/record.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-wal/src/record.rs` · **Owner:** [wal authority](../../../docs/implementation/crates/wal.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F09](../../../docs/implementation/features/F09.md), [F11](../../../docs/implementation/features/F11.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Scoped begin, mutation, intent and commit data produce bounded F1 records.

This file operates inside the wal boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind ordered batch bytes and header identity with the registry digest.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
FrameRejected denies unknown required kinds, overflow or inconsistent bounds.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Change one intent byte after commit marker creation; validating batch fails.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Verified WAL and checkpoint replay boundaries (R079)

Context-bind decoded terminal kind and full payload to Begin and exact mutation digest. Unsupported required kind is not ignorable control data. Recomputed CRC with trailing bytes does not qualify a Commit payload.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M14-033](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-033), [M14-034](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-034), [M14-043](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m14-043).

For synthetic D1C/F1 use the existing 16-byte record prefix, exact payload extent, then CRC32C stored little-endian over prefix plus payload. Parse and budget declared lengths before allocation; reject unknown required kind/flag and exact-length mismatches even with valid CRC. Independent fixture CRC32C of ASCII 123456789 is e3069283 numeric, serialized 839206e3.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#storage). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input one bounded F1 frame and admitted role/schema/profile; output a checked D1C variant or precise refusal. Read fixed prefix, check kind and ordinal expectations and extent charge, verify CRC, then decode nested fields inside their own bounded sub-slices and require exact consumption. Release private scratch on failed nested decode. Valid TxBegin with canonical empty permitted optional slot consumes exactly; a checksum-valid trailing byte inside its payload is still rejected.

## Paired interface R090 · B03

[Integration rule B03](../../../docs/implementation/421-r090-paired-interface-boundary-review.md#b03) · [Counterpart](../../../crates/samueldb-wal/src/validation.contract.md).

B03 producer to wal/src/validation: decode one bounded existing F1 record under exact header/object context, checking declared extent, fixed fields and CRC before returning the checked typed payload with required raw preimage slices. Free private scratch on decode failure; never normalize record bytes then use re-encoding as the validation preimage. Fixture one trailing byte inside a payload with updated CRC cannot become a typed record.

## Implementation acceptance R094-STORAGE-06

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate F1-RECORD: verify exact scope/header before reading records, allocate bounded payload only after declared-length check, validate CRC over registered F1 prefix and payload, then consume exact typed payload. Parameterize fault fixture at all four bytes of stored CRC and one required payload byte; no malformed frame advances typed scan. An identical valid frame decoded over every possible split of the bounded input yields the same result.

## End-to-end schedule R099-S01-1

[Implementation schedule S01](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#s01) · [Step 2](../../../crates/samueldb-wal/src/reader.contract.md#end-to-end-schedule-r099-s01-2) · [Step 3](../../../crates/samueldb-wal/src/validation.contract.md#end-to-end-schedule-r099-s01-3). Documentary acceptance only; not executed.

S01 decode, phase 1: under admitted synthetic D1C/F1, encode an existing typed record, then append an unconsumed byte inside its declared payload and recompute F1 CRC. Both variants are delivered with exact declared extent. Valid control yields bounded typed record, CRC-valid malformed variant refuses exact typed decoding rather than interpreting extension/padding. Release private payload buffers without moving any terminal coordinate.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

Design-only signoff, NotRun: build the planned D1C/F1 WAL decoder target under P-SAFE; capture bounded input-read positions, allocation debit and typed outcome for an independently authored valid fixture and exact same frame with a valid recomputed CRC but unconsumed payload byte. Compare exact consumed extent against a separately supplied byte table, not encoder self-roundtrip. Any typed success, extra read/charge, or undefined outcome on the malformed frame blocks this target.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build cut: require encoding's existing F1 envelope/CV1 typed primitives and core identity domains before implementing bounded synthetic D1C payload parsing. Keep raw registered preimage alongside checked fields for exact frozen batch validation, returning structural evidence before decision ownership. An unsupported feature, overflow or noncanonical typed extent blocks decode; never reconstruct accepted WAL bytes from normalized values or borrow another provider's version rules.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

Failure decisions: structurally checked canonical F1 record supplies physical/typed evidence to WAL validation only, not append or logical decision authority. CRC-valid but malformed payload is known structural refusal; discard private decode scratch, report matched failed scope, and do not reconstruct or silently normalize bytes for retry. Owning reader protects required object and separately distinguishes required damage from unrequired trailing observations.

## Master clause reconciliation R118 M14-034

[Pinned master clause M14-034](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L741-L741) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m14-034). Reviewed-partial; design only, runtime NotRun.

Reject a frame whose nested value decoder stops before the end of its declared record payload, even when remaining bytes are zeros and local CRC is valid. Record acceptance requires exact variant extent under the admitted F1/D1C registry; only a separately versioned explicitly allowed extension may own additional bytes. Return typed exact payload/preimage facts without filling missing fields, dropping surplus bytes or guessing intended record kind.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Release relevance: D1C/F1 first structural decoding follows exact registered record kind, canonical payload, checked extent and compatible admitted profile; no record observation by itself issues durable decision. Unknown required kind, bounded-input exhaustion or malformed nested typed bytes stops eligibility for the affected sequence before replay. Preserve required physical evidence and discard decoder work, without weaker re-encoding or unqualified salvage.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Dependency and authority boundary: encoding owns F1 framing/CV1 canonical values while core supplies scoped identity and resource supplies budgets. WAL typed frame decoder returns exact checked bytes/roles, not a transaction receipt. No direct transaction, catalog or recovery import to decide outcome from a parse; unsupported exact variant, missing fields or extra payload must refuse without normalization or speculative next-frame inference.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Durable build evidence D1C-UNCONSUMED-FRAME, NotRun: independently prepare valid synthetic D1C F1 frame and alter one known variant with extra payload byte and recomputed frame CRC. Capture declared/actual parse extents and accepted variant. Valid accepts exact expected body; malformed refuses beyond correct structural CRC, without consuming a following record as padding. Retain fixture role and expected ordinal evidence, no new fields or optional flag reinterpretation.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-018

**Mutation type and batch preimage.**

- **Input and exact expected result:** For synthetic mode-2 D1C use existing Mutation payload carrying exact typed 2^128+1 key/value under admitted binding; independent fault changes value to 2^128 of same width and recomputes local CRC while original terminal proof stays frozen. Frame alone may parse, original end-to-end exact batch proof must not validate altered bytes.
- **Scope, failure and reviewer evidence:** Reviewer captures exact payload bytes and enclosing format references rather than inventing full WAL hex. Structural frame validation is not owner decision, barrier proof or repair authorization.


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
| Dependencies | L67: Build prerequisites and handoff R108 | Review section |
| Data model | L4: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R085 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | L41: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L41: literal candidate | Review context |
| Compatibility | L85: Release qualification relevance R122 | Review section |
| Observability | L61: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-2649B6376DE87BEFBCC3-813FFB0E44 | 12 | requirement_group |
| REQ-2649B6376DE87BEFBCC3-6D2BA34116 | 17 | requirement_group |
| TEST-2649B6376DE87BEFBCC3-A2E94225D0 | 22 | evidence_group |
| TEST-2649B6376DE87BEFBCC3-045C4D0ACB | 61 | evidence_group |
| TEST-2649B6376DE87BEFBCC3-FCECD3959D | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 151 — durable storage, WAL, checkpoint and recovery reconciliation

This scoped owner refinement preserves earlier design clauses and authority, with no new format IDs or activated runtime. Interface labels are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Record boundary consumes frozen scoped typed logical payload and existing F1/CV1 registry or one bounded received frame; outputs registered checked fields and exact physical/raw logical preimage bytes, never a new format ID or transaction decision.

Controlling and related design paths: [wal.md](../../../docs/implementation/crates/wal.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [04-wal-and-local-commit.md](../../../docs/implementation/04-wal-and-local-commit.md) · [validation.contract.md](validation.contract.md) · [decoder.contract.md](../../samueldb-encoding/src/decoder.contract.md).

### Normative behaviour and paired verification

**REQ-2649B6376DE87BEFBCC3-R151-01.** MUST decode existing F1 prefix (kind u16, flags u16, payload length u32, ordinal u64), exact payload and little-endian CRC32C with checked extent before allocation. Validate declared role, permitted flags and expected ordinal, then consume nested typed fields exactly. CRC-correct extra or missing payload must refuse.

**TEST-2649B6376DE87BEFBCC3-R151-01 (NotRun; verifies REQ-2649B6376DE87BEFBCC3-R151-01).** Construct independent registered TxBegin with canonical absence flag 0; append an extra byte to its payload and recompute length and CRC. Original exact frame parses; mutated frame rejects typed extent despite CRC. Independent CRC32C ASCII 123456789 equals numeric e3069283/stored 839206e3; malformed frame cannot consume following bytes.

**REQ-2649B6376DE87BEFBCC3-R151-02.** MUST preserve existing typed per-kind constraints and exact raw digest preimage: tombstone kind0 empty value, Put only qualified value, Commit scoped nonzero position and inclusive logical range, TxAbort original replay identity, no commit position and qualifying optional same-Tx begin. Do not normalize accepted bytes or add wire IDs.

**TEST-2649B6376DE87BEFBCC3-R151-02 (NotRun; verifies REQ-2649B6376DE87BEFBCC3-R151-02).** Use valid Mutation tombstone then mutate to nonempty value while recalculating CRC; reject. Build TxAbort with presence flag 1 pointing to unrelated TxBegin and require validation to reject scoped link; parse observation alone cannot qualify an outcome. Keep original payload bytes for exact validator.

### Applicability and open decisions

Candidate existing D1/F1 and D1C logical payloads only; optional protection/other frame modes remain independently qualified. Encoding owns framing/CV1 primitive semantics.

**Open before D4:** Frozen actual format/version and Safe Rust implementation-dependent parser/extents, receipt role tests and resource fault evidence NotRun.

**Revision history:** R151 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and paths retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Abort interpreted as commit-coordinate result or readability as proof.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [91-d1c-crash-evidence-matrix.md](../../../docs/implementation/91-d1c-crash-evidence-matrix.md).

**REQ-2649B6376DE87BEFBCC3-R159-01.** Existing F1 typed TxAbort MUST carry only its registered fields/optional valid same attempt begin and advance physical ordinal only; decoding MUST NOT confer durable result.

**TEST-2649B6376DE87BEFBCC3-R159-01 (NotRun; verifies REQ-2649B6376DE87BEFBCC3-R159-01).** NotRun: Decode qualifying abort-only existing-format fixture with no logical position; before proven barrier no abort receipt; wrong begin binding refuses despite valid frame extent.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

New allocation evidence is not terminal or logical state. Candidate only for separately verified fresh mode3; not a migration or change to mode1/2 or G1-V. Binary registry, transaction owner and qualified provider boundaries remain separate.

Controlling design references: [56-terminal-outcome-and-wal-decision-format.md](../../../docs/implementation/56-terminal-outcome-and-wal-decision-format.md) · [65-wal-payload-and-chain-encoding.md](../../../docs/implementation/65-wal-payload-and-chain-encoding.md) · [72-d1c-transaction-execution.md](../../../docs/implementation/72-d1c-transaction-execution.md).

**REQ-2649B6376DE87BEFBCC3-R160-01.** Mode3 WAL record consumers MUST decode IdentityReservationV1 only at the registered new type/required format, reject malformed or mixed-mode frames, and preserve standalone classification with no commit frontier, terminal disposition or catalog epoch. Binary definition remains the WAL registry's sole authority.

**TEST-2649B6376DE87BEFBCC3-R160-01 (NotRun; verifies REQ-2649B6376DE87BEFBCC3-R160-01).** NotRun: Read same reserved record with qualified mode3 and in old mode2: structural classification only in mode3, old reader rejects. Insert between TxBegin and terminal; semantic validation rejects.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Protected authority design reconciliation only. This conditional behavior neither selects a protected compatibility profile nor changes the existing mode3, B1-ID1/H1-ID1, mode1/2, G1-V or existing P1R1 formats, dependencies, providers or release status.

Controlling design references: [214-p012-protected-wal-frontier.md](../../../docs/implementation/214-p012-protected-wal-frontier.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md) · [354-r052-protected-custody-evidence.md](../../../docs/implementation/354-r052-protected-custody-evidence.md).

**REQ-2649B6376DE87BEFBCC3-R163-01.** WAL record admission MUST reject a protected allocation record unless the externally selected exact protected compatibility profile has explicitly admitted that kind and layout; local mode3 recognition is not evidence of such a decision.

**TEST-2649B6376DE87BEFBCC3-R163-01 (NotRun; verifies REQ-2649B6376DE87BEFBCC3-R163-01).** NotRun: The local mode3 record validates in its original fixture, then is offered under existing protected profile with no allocation admission; refuse, do not infer a registry change.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.


## Revision 197 — Candidate design closure

New private verification source proposal: exact fuzz/fuzz_targets/wal_replay.rs relative ../../../fuzz/fuzz_targets/wal_replay.rs to crates/samueldb-wal/src/record.rs as one private cfg(test)-only child under existing native d1c-id1 selected owner unit target. No standalone Cargo integration/fuzz target, dependency, production module, public export, changed previous ordinary graph or relocation. Preserve existing owner inline tests; exact independent future compiler path, owner role/feature closure, and P-SAFE unit graph must be confirmed; duplicate target or ordinary inclusion refuses. Existing fuzz package target matrix not expanded; this source is a private WAL unit child, not a new runtime or fuzz executable.

Controlling design references: [wal.md](../../../docs/implementation/crates/wal.md) · [Cargo.toml.contract.md](../../../Cargo.toml.contract.md) · [BUILD.md](../../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [wal_replay.contract.md](../../../fuzz/fuzz_targets/wal_replay.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-2649B6376DE87BEFBCC3-R197-01.** crates/samueldb-wal/src/record.contract.md MUST admit exactly one new private child only under d1c-id1 cfg(test) for the stated named scope.

**TEST-2649B6376DE87BEFBCC3-R197-01 (NotRun; verifies REQ-2649B6376DE87BEFBCC3-R197-01).** NotRun: inspect crates/samueldb-wal/src/record.contract.md normal/selected test source units, verify fuzz/fuzz_targets/wal_replay.rs only as one private child. Reject duplicate external fuzz/fuzz_targets/wal_replay.rs target or ordinary inclusion.

**Design handoff disposition:** Narrow positive design candidate under exact named selector; explicit owner design approval pending; NotRun.

**Remaining gate:** F1 unsealed-versus-sealed history recovery classification and actual crash/replay/provider proof remain independently held; no WAL replay implementation implied..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 224 — D1C-ID1 scoped WAL implementation

**REQ-2649B6376DE87BEFBCC3-R224-01.** Parse exact F1 via Encoding owner. Standalone mode3 0x0016 body StoreID, TxID, BE ObjectID, retry epoch1, CV1 OperationKey d1c.create and exact original D32, no trailing. Independently owner-validated structural TxBegin, Mutation (including known ChunkRef structural count/sum, no actual chunks), Intent, Commit inclusive range/count, End, TxAbort reason/optional fields. CV1 Text/Bytes atom envelope is borrowed from Encoding, not a second decoder; typed mutation meaning remains Model/Transaction owner. Checked monotone cursor and fixed checked lengths, source extent and work charged. Exact R198 private fuzz role only cfg(test), no independent target.

**TEST-2649B6376DE87BEFBCC3-R224-01 (verifies REQ-2649B6376DE87BEFBCC3-R224-01).** Doc67 independent ID1-F exact record plus exact every-byte truncation, retained CRC corruption, extra octet and insufficient budget. Final exact local evidence is separate; full runtime, provider crash/restart qualification and stable public format approval remain NotRun.


## Rev225 exact record Bytes atom projection

`decode_bytes_atom` invokes the existing Encoding-owned exact canonical Bytes envelope verifier with cancellation and caller grant, preserving the original borrowed payload. WAL does not infer a logical target ID, schema, authorization, or catalogue applicability from that payload; Transaction/Catalog independently compare it with the qualified identity. No duplicated CV1 grammar or dependency admission.
