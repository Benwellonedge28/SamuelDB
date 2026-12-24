---
document_id: "SDB-DOC-1701E4DCDE151C5DBC0F"
title: "Rust contract: fuzz/fuzz_targets/encoding_decode.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 237
status: "draft"
implementation_status: "not-started"
component: "fuzz/fuzz_targets/encoding_decode.rs"
contract_level: 5
design_path: "fuzz/fuzz_targets/encoding_decode.contract.md"
implementation_path: "fuzz/fuzz_targets/encoding_decode.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "declared owner reference"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-1701E4DCDE151C5DBC0F-813FFB0E44","REQ-1701E4DCDE151C5DBC0F-6D2BA34116","REQ-1701E4DCDE151C5DBC0F-R148-01","REQ-1701E4DCDE151C5DBC0F-R148-02","REQ-1701E4DCDE151C5DBC0F-R193-01","REQ-1701E4DCDE151C5DBC0F-R195-01","REQ-1701E4DCDE151C5DBC0F-R196-01","REQ-1701E4DCDE151C5DBC0F-R237-01"]
test_ids: ["TEST-1701E4DCDE151C5DBC0F-A2E94225D0","TEST-1701E4DCDE151C5DBC0F-C5E10E3BB0","TEST-1701E4DCDE151C5DBC0F-D1764D4AC7","TEST-1701E4DCDE151C5DBC0F-R148-01","TEST-1701E4DCDE151C5DBC0F-R148-02","TEST-1701E4DCDE151C5DBC0F-R193-01","TEST-1701E4DCDE151C5DBC0F-R195-01","TEST-1701E4DCDE151C5DBC0F-R196-01","TEST-1701E4DCDE151C5DBC0F-R237-01"]
referenced_requirement_ids: ["F02","F08","P099"]
prior_document_sha256: "b10ac7bc8fa9d8e0d3fbb650c1f1992df240b043edebdac676802f700bbe96f7"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1e31a0ef0916ca044432a230684640a72f97ce39b648d5c4c4f56d078c6cf680"
paired_requirement_tests: [{"requirement":"REQ-1701E4DCDE151C5DBC0F-R148-01","test":"TEST-1701E4DCDE151C5DBC0F-R148-01","status":"NotRun"},{"requirement":"REQ-1701E4DCDE151C5DBC0F-R148-02","test":"TEST-1701E4DCDE151C5DBC0F-R148-02","status":"NotRun"},{"requirement":"REQ-1701E4DCDE151C5DBC0F-R193-01","test":"TEST-1701E4DCDE151C5DBC0F-R193-01","status":"NotRun"},{"requirement":"REQ-1701E4DCDE151C5DBC0F-R195-01","test":"TEST-1701E4DCDE151C5DBC0F-R195-01","status":"NotRun"},{"requirement":"REQ-1701E4DCDE151C5DBC0F-R196-01","test":"TEST-1701E4DCDE151C5DBC0F-R196-01","status":"NotRun"},{"requirement":"REQ-1701E4DCDE151C5DBC0F-R237-01","test":"TEST-1701E4DCDE151C5DBC0F-R237-01","status":"NotRun"}]
r193_review: {"disposition":"Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun","remaining_gate":"Qualified Safe Rust fuzz host and selected exact decoder; F1 tests separate."}
r195_review: {"disposition":"Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun","remaining_gate":"general map/F1, durable physical formats and protected codec remain excluded"}
approved_design_scopes: ["FUZZ-ENCODING_DECODE: D4 scoped; runtime NotRun"]
---

# Rust contract: fuzz/fuzz_targets/encoding_decode.rs

**Status:** proposed design; source not included. **Target type:** Bounded fuzz target.  
**Source:** `fuzz/fuzz_targets/encoding_decode.rs` · **Owner:** [testkit authority](../../docs/implementation/crates/testkit.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F02](../../docs/implementation/features/F02.md), [F08](../../docs/implementation/features/F08.md). [Inventory](../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Safe CV1/F1 decoder fuzz entry point: consume declared scoped synthetic inputs and return a typed "fuzz target" outcome with fixture identity.

This file operates inside the testkit boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Exercise public feature paths through a clean profile; enforce bounded execution and scope; no product bypass or remote side effect.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Record distinct pass/fail/unsupported/skip with seed and eligible evidence. Unexpected errors or source-side changes fail the harness.

**Safe Rust only:** enforce [P-SAFE](../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Budget malformed/truncated frames and require deterministic parser result without allocation/range panics; round-trip accepted canonical bytes.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Defensive scope and parser properties (R082)

Use published canonical typed frames as corpus seeds and generated shortened/extended buffers in a pure bounded decoder. For accepted canonical frames assert exact re-encoding, full consumption and checked work; unsupported variants must not decode as another type. Deterministic seed and grant reproduce outcomes without disk.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M45-003](../../docs/implementation/414-r083-master-clause-contract-audit.md#m45-003).

Separate strict canonical decoder from any explicitly tolerant text reader. Under a pinned registry and grant, canonical Decode→Encode returns identical complete frame and preserves distinct Null/Missing tags. A shortened or extended frame must not be reported as the same accepted complete record. No storage or dispatch attached.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M36-009](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m36-009), [M39-012](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m39-012).

For the same bounded canonical golden frame, decode verdict is independent of storage-engine hints, tenancy placement or retention decisions supplied outside the decoder. Incorporate positive complete decode and deterministic malformed-frame refusal with no storage callbacks. This pure codec property does not authorize a decoded object or storage placement.

## Implementation handoff R087

[Build order and qualification evidence](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Under one registered frame registry, draw complete corpus vectors then split exact length prefix/body into a generated truncated subset. Independent vector metadata says expected type, byte count and completion. Accept only full qualified representation; reserved-tag input must not act as Null and a trailing incomplete fragment cannot become successful exact consumption. Log seed, bounds and typed outcome, no network or filesystem access in harness.

## Paired interface R089 · V05

[Integration rule V05](../../docs/implementation/420-r089-paired-interface-consistency-review.md#v05) · [Counterpart](../../tests/integration/numeric_roundtrip.contract.md).

V05 pure codec half paired with tests/integration/numeric_roundtrip: use published CV1 Rational 1/3 hex 05080302010103020103 (10 bytes). Under matching encoding profile and sufficient grants the pure decoder consumes exactly ten octets and round-trips identical bytes. Truncate after nine and reject complete decode; no dispatch or open store. Emit expected vector ID, consumed-byte verdict and typed result.

## Implementation acceptance R094-TESTS-19

[Evidence protocol and card register](../../docs/implementation/425-r094-implementation-acceptance-cards.md#tests). This card is proposed; implementation and runtime observation remain unverified.

A19 condition: documented CV1 approved golden Rational 1/3 and separate shortened buffer. Interrupt generation at last byte boundary, request pure decode only. Full vector accepts exact ten-byte canonical result while incomplete refuses with no dispatch, no borrowed buffer retained. Record exact consumed length, grant, typed outcome and seed. A decode verdict cannot approve storage.

## End-to-end schedule R101-V01-1

[Implementation schedule V01](../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#v01) · [Step 2](../../tests/integration/exact_intervals_and_units.contract.md#end-to-end-schedule-r101-v01-2) · [Step 3](../../tests/integration/exact_units_and_comparison.contract.md#end-to-end-schedule-r101-v01-3). Documentary acceptance only; not executed.

V01 setup: seed published canonical CV1 Rational 1/3 with bytes 05080302010103020103 and independent positive denominator and complete-frame evidence. Freeze exact ten-byte consumption and typed Rational verdict; shorten one-byte variant and expect no complete value or dispatch. Keep encoding oracle separate from later admitted unit/interval descriptors, with bounded synthetic buffer and no store. NotRun.

## Implementation sign-off evidence R103

[Evidence review rules](../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

For R101-V01 retain published golden digest, profile and grant, fixed 10-byte Rational vector and one-byte-short variant under same target. Independent fixture asserts exact decoder consumption and no value for incomplete prefix; no observed completion/allocation event produces Incomplete, even when decoder stub returns a refusal. Pure parser success cannot confer typed operator or storage admission.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Build against the pure qualified path samueldb-encoding/src/decoder.rs with format authority from samueldb-encoding/src/format_version.rs and independent CV1 canonical seeds. Pin parser-local work grants before decoding; pass observations to codec qualification only, with no provider/store handles. Unavailable registry/seed generator or consumption instrumentation blocks this target; a fuzz harness may not add runtime decoder fallback or activation.

## Failure decisions R113

[Effect, cleanup and retry rules](../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

R101-V01-1: shortened canonical Rational 1/3 vector must refuse/no-value; successful completion or unauthorized coercion upon observed final EOF is Fail. Missing full-consumption or bounded-credit observations leaves Incomplete even if output is empty. Preserve immutable canonical seed and mutated bytes with small synthetic digest, then replay same decoder/profile/limits; don't use a tolerant adapter to reinterpret strict refusal.

## Master clause reconciliation R117 M45-003

[Pinned master clause M45-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2890-L2890) · [Reconciliation register](../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m45-003). Reviewed-partial; design only, runtime NotRun.

Codec fuzz owner checks strict canonical framing rather than just parser robustness: pair one canonical CV1 Rational zero with independently framed equivalent 0/3 and nonminimal prefix variants that strict profile must refuse. Use published canonical seed and independent frame accounting to require exact full consumption and same bytes on re-encoding accepted canonical values, without letting the decoder under test generate the expected negative classifications.

## Release qualification relevance R123

[Named release boundaries](../../docs/implementation/454-r123-profile-blockers-and-release-evidence.md#named-release-boundaries). Design only; runtime NotRun.

This target can supply evidence for qualified G1-V strict CV1 decode, scoped to canonical values and admitted target/grant. Independent expected bytes and bounded failure proofs are required for the codec claim, not a future all-format fuzz campaign. Missing pure decoder/coverage evidence leaves codec qualification incomplete; never activate unrelated interchange, disk format or network decoding capability as fallback.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Invoke pure qualified samueldb-encoding/src/decoder.rs using synthetic immutable corpus and bounded grants for a named format. Fuzzer may compare expected canonical consumed bytes but cannot obtain a capability handle, repair malformed content and count acceptance, or open storage. Absent registry/EOF/consumption evidence makes test Incomplete and must not route rejected frame onward.

## Implementation evidence packet R131

[Packet instructions and review order](../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

VPK14 seed replay: feed known ten-byte Rational 1/3 directly in qualified pure CV1 target, then truncate final octet and constrain work in separate case. Accepted frame consumes exactly ten and retains exact Rational; incomplete cannot return a shorter fallback value. Preserve fixture bytes/corpus digest, selected registry, trace of charged consumption and explicit pure observation; no store or mutable decoder rescue. NotRun.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-VER-006

**Signed zero encoding.**

- **Input and exact expected result:** G1-V canonical CV1 Integer zero golden 030100 and strict wrong-signed/nonempty-zero fixture using approved tag map. Pair with wide N03 published vector to prove bounded full consume at declared length. Independent oracle expects zero tag/state only for canonical zero, not alternative payload matching numeric zero.
- **Scope, failure and reviewer evidence:** Unknown or malformed visible framing follows typed refusal; a budget-denied undeclared tail can't establish canonical validity. Retain canonical fixture digest, full-consumption proof and admission boundary; codec alone cannot qualify storage. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L97: Dependency and authority boundary R127 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L73: Build prerequisites and handoff R108 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L43: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Determinism | L23: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L79: Failure decisions R113 | Review section |
| Serialization | L1: Rust contract: fuzz/fuzz_targets/encoding_decode.rs | Review section |
| Compatibility | L91: Release qualification relevance R123 | Review section |
| Observability | L67: Implementation sign-off evidence R103 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-1701E4DCDE151C5DBC0F-813FFB0E44 | 12 | requirement_group |
| REQ-1701E4DCDE151C5DBC0F-6D2BA34116 | 17 | requirement_group |
| TEST-1701E4DCDE151C5DBC0F-A2E94225D0 | 22 | evidence_group |
| TEST-1701E4DCDE151C5DBC0F-C5E10E3BB0 | 67 | evidence_group |
| TEST-1701E4DCDE151C5DBC0F-D1764D4AC7 | 103 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Bounded testkit fuzz entry consumes bytes, declared CV1 or F1 profile, deterministic seed and finite budget. Output records input identity, typed outcome, consumed/held resources, and optional canonical bytes under the exact profile; no database state or host service invoked.

Controlling and related design paths: [86-g1v-exact-numeric-kernels.md](../../docs/implementation/86-g1v-exact-numeric-kernels.md) · [87-g1v-resources-errors-and-cv1.md](../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [22-canonical-value-profile-draft.md](../../docs/design/22-canonical-value-profile-draft.md) · [decoder.contract.md](../../crates/samueldb-encoding/src/decoder.contract.md) · [validation.contract.md](../../crates/samueldb-encoding/src/validation.contract.md).

### Normative behaviour and paired verification

**REQ-1701E4DCDE151C5DBC0F-R148-01.** MUST keep mutation corpus and independent reference oracle versioned; only admit canonical forms passing complete typed decoding. Decoder success must consume the entire frame, with no trailing bytes, alternate zero, nonminimal LEB128, invalid UTF-8, duplicate/reversed map keys or unknown tags accepted. Wider map/F1 cases only under qualified profile.

**TEST-1701E4DCDE151C5DBC0F-R148-01 (NotRun; verifies REQ-1701E4DCDE151C5DBC0F-R148-01).** Seed 030100 accepted canonical zero; mutate to 03020000, 06810061, 03010000, 0601ff, 0b00: each rejected under appropriate supported CV1 profile. For a later qualified map profile, mutate sorted distinct key pairs into duplicate/reversed order; refuse. Preserve minimized input and reason, not production bytes.

**REQ-1701E4DCDE151C5DBC0F-R148-02.** MUST enforce finite input, nesting, allocation and work grants before decoding materializes attacker-sized claims. Distinguish malformed length from valid canonical length that exceeds policy; after refusal release scratch and retain actual work. No process panic or successful partial decode on admitted recoverable path.

**TEST-1701E4DCDE151C5DBC0F-R148-02 (NotRun; verifies REQ-1701E4DCDE151C5DBC0F-R148-02).** Given syntactically minimal length declaring 128 bytes and complete 128-byte text payload, budget 127 refuses ResourceExhausted at reserve. Unterminated LEB128 at end of input refuses malformed. Instrument actual reads/allocations; neither path publishes partial typed value or leaves a hold.

### Applicability and open decisions

Fuzz scheduler and corpus storage are test tooling, not production policy; no use of untrusted production artifact or external network. No guarantee every physical OOM is recoverable.

**Open before D4:** Need actual supported fuzz toolchain/P-SAFE closure, exact per-profile resource instrumentation and replayable minimized fixtures. All engine fuzz acceptance remains NotRun.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

Fuzzer observes bounded parser results on deterministic seed and selected CV1 dialect, with independent expected bytes and no repair by oracle. This verification contract owns fixture construction, expected observations and evidence discrimination only; no capability activation. A result from the same implementation under test is not the sole expected oracle.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [F02.md](../../docs/implementation/features/F02.md) · [F08.md](../../docs/implementation/features/F08.md) · [52-safe-rust-and-contract-governance.md](../../docs/implementation/52-safe-rust-and-contract-governance.md) · [414-r083-master-clause-contract-audit.md](../../docs/implementation/414-r083-master-clause-contract-audit.md) · [415-r084-master-authority-and-boundary-audit.md](../../docs/implementation/415-r084-master-authority-and-boundary-audit.md) · [418-r087-portability-operations-implementation-handoff.md](../../docs/implementation/418-r087-portability-operations-implementation-handoff.md) · [87-g1v-resources-errors-and-cv1.md](../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-1701E4DCDE151C5DBC0F-R193-01.** A truncated CV1 payload MUST not decode as a shorter complete value.

**TEST-1701E4DCDE151C5DBC0F-R193-01 (NotRun; verifies REQ-1701E4DCDE151C5DBC0F-R193-01).** Seed bytes 07 03 61 62 63 (opaque abc); delete final byte and repeat with one-byte budget. Full canonical bytes round-trip when admitted; truncated frame fails, budget refusal tracked separately; no accepted prefix or uncharged allocation. NotRun; capture the named independent observations, and reject qualification when an observation is missing rather than treating that absence as passing.

**Design handoff disposition:** Specific fixture and independent acceptance design added; scope/provider qualification remains held; NotRun.

**Remaining qualification gate:** Qualified Safe Rust fuzz host and selected exact decoder; F1 tests separate..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Use only public checked G1-V strict CV1 scalar decode and authorized exact complete span. Independent fixed tiny golden frame classifier: label the known bytes for Integer zero, exact wide Integer, Rational 1/3, Text ab; compare full consumption and value. Mutations whose validity is not independently knowable have weaker invariants (no panic, full input consumed before success, charges exact) and do not earn canonical-validity credit. Differentiate role Unsupported from scalar-invalid tag. Exact proposed isolated standard test target encoding_decode at fuzz_targets/encoding_decode.rs in samueldb-reference-fuzz; feature fuzz-g1v-cv1 only, normal optional edges encoding, types, numeric, resource, error with g1-v; zero dev/build/external and no product reachability. Use bounded synthetic deterministic seed/mutation corpus, actual owner public entry and independent oracle. No full-mode execution or live data. Source, defined seed iteration order, budget and selected graph immutable in one evidence run.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md) · [BUILD.md](../../docs/ci-cd/BUILD.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [88-g1v-acceptance-and-release-order.md](../../docs/implementation/88-g1v-acceptance-and-release-order.md) · [87-g1v-resources-errors-and-cv1.md](../../docs/implementation/87-g1v-resources-errors-and-cv1.md) · [decoder.contract.md](../../crates/samueldb-encoding/src/decoder.contract.md) · [lib.contract.md](../../crates/samueldb-encoding/src/lib.contract.md).

**REQ-1701E4DCDE151C5DBC0F-R195-01.** Each fixed oracle case MUST classify according to authorized complete extent and grant, with no shortened prefix value or alternate typed fallback.

**TEST-1701E4DCDE151C5DBC0F-R195-01 (NotRun; verifies REQ-1701E4DCDE151C5DBC0F-R195-01).** NotRun: 030100 Integer zero; 05080302010103020103 Rational 1/3; 06026162 Text(ab). Truncate every prefix independently, append 00, overlong 06810061, alternate zero 03020000 => no scalar success; scalar input 0900 invalid, separately requested generic-map role Unsupported/no read. Same complete input with insufficient body grant yields ResourceExhausted, no retained partial result. Record full extent, typed oracle and measured custody.

**Design handoff disposition:** Proposed exact verification-only design closure; existing semantic scope approved, newly proposed target admission and documentary scope approval needed; NotRun.

**Remaining gate:** general map/F1, durable physical formats and protected codec remain excluded.

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion fuzz/fuzz_targets/encoding_decode.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): FUZZ-ENCODING_DECODE. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [testkit.md](../../docs/implementation/crates/testkit.md) · [343-r050-file-contract-readiness-gate.md](../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-1701E4DCDE151C5DBC0F-R196-01.** Preserve exact approved role fuzz/fuzz_targets/encoding_decode.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-1701E4DCDE151C5DBC0F-R196-01 (NotRun; verifies REQ-1701E4DCDE151C5DBC0F-R196-01).** RV196-APPROVAL: compare exact fuzz/fuzz_targets/encoding_decode.contract.md membership and scope FUZZ-ENCODING_DECODE with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 237 — Exact CV1 verification graph

**REQ-1701E4DCDE151C5DBC0F-R237-01.** Execute actual public typed scalar decoder under real Registry reviewed static inert fixture and Core negotiation, while original fixture remains live; no provider or engine calls. Fixed literal Integer zero, 9007199254740993, Rational 1/3, Text ab exact independently specified limbs/sign/value. All prefixes and trailing byte, nonminimal length, alternate zero and unsupported generic-map route; one-bit mutations require no panic, full exact extent on success, no leaked backing, not independent validity coverage. Undergrant input refuses. Charge bounded synthetic generation work, settle actual resource ledger every case.

**TEST-1701E4DCDE151C5DBC0F-R237-01 (NotRun in design; verifies REQ-1701E4DCDE151C5DBC0F-R237-01).** Selected native compiler graph, independent fixtures and budgets, negative feature composition, no runtime authority. Actual local evidence indexed separately.
