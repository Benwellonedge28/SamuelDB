---
document_id: "SDB-DOC-FEB60BE71866EB31822E"
title: "Rust contract: crates/samueldb-encoding/src/compatibility.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 4
package_revision: 160
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-encoding/src/compatibility.rs"
contract_level: 4
design_path: "crates/samueldb-encoding/src/compatibility.contract.md"
implementation_path: "crates/samueldb-encoding/src/compatibility.rs"
parent_contract: "docs/implementation/crates/encoding.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-FEB60BE71866EB31822E-813FFB0E44","REQ-FEB60BE71866EB31822E-6D2BA34116","REQ-FEB60BE71866EB31822E-R148-01","REQ-FEB60BE71866EB31822E-R148-02","REQ-FEB60BE71866EB31822E-R159-01","REQ-FEB60BE71866EB31822E-R160-01"]
test_ids: ["TEST-FEB60BE71866EB31822E-A2E94225D0","TEST-FEB60BE71866EB31822E-8B424E012D","TEST-FEB60BE71866EB31822E-988B5DEC8E","TEST-FEB60BE71866EB31822E-R148-01","TEST-FEB60BE71866EB31822E-R148-02","TEST-FEB60BE71866EB31822E-R159-01","TEST-FEB60BE71866EB31822E-R160-01"]
referenced_requirement_ids: ["F08","F09","F61","F64","P099"]
prior_document_sha256: "465fa76e0dba142727de950f1b6d621ce521e6aefcbded3a5037d8e5e9c8e052"
source_revision: "Rev145"
coverage_status: "R160 D1C-ID1 separately versioned candidate design; D4 external qualification held"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "b1751c5b9b05a8e4322a381f11478d248a6f5ecfc1d71b152ca22cdde2b25d68"
paired_requirement_tests: [{"requirement":"REQ-FEB60BE71866EB31822E-R148-01","test":"TEST-FEB60BE71866EB31822E-R148-01","status":"NotRun"},{"requirement":"REQ-FEB60BE71866EB31822E-R148-02","test":"TEST-FEB60BE71866EB31822E-R148-02","status":"NotRun"},{"requirement":"REQ-FEB60BE71866EB31822E-R159-01","test":"TEST-FEB60BE71866EB31822E-R159-01","status":"NotRun"},{"requirement":"REQ-FEB60BE71866EB31822E-R160-01","test":"TEST-FEB60BE71866EB31822E-R160-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-encoding/src/compatibility.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-encoding/src/compatibility.rs` · **Owner:** [encoding authority](../../../docs/implementation/crates/encoding.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F08](../../../docs/implementation/features/F08.md), [F09](../../../docs/implementation/features/F09.md), [F61](../../../docs/implementation/features/F61.md), [F64](../../../docs/implementation/features/F64.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Requested and actually qualified capabilities/encodings → version intersection and effective support

This file operates inside the encoding boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate mandatory and optional flags, verify scope/epochs before admitting operation

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unsupported when required profile absent; no silent downgrade

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Unknown required flag refuses before state mutation
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scientific artifact portability (R079)

A lossless bridge requires forward and inverse canonical logical identity and all mandatory evidence. Target-readable one-way widening cannot advertise legacy exact round trip; test retained profile independently.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M11-012](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-012), [M11-013](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-013), [M11-014](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m11-014).

Declare compatibility by direction, exact codec and enclosing authenticated schema obligations. Strict unknown required fields or tags refuse; unknown optional metadata survives only when that envelope independently qualifies opaque retention. Qualified opaque read-through is not typed write compatibility, and an unknown field is not implicitly defaulted. Fixture newer envelope with mandatory unexpected content cannot be claimed readable by the older strict typed decoder.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

CheckCodecCompatibility takes exact source edition, destination edition, direction/operation and declared compatibility evidence. Resolve required fields before touching payload, separate inspection/opaque forwarding from typed use, and admit only if no obligation is inferred from parseability. Fixture a foreign optional opaque field can be preserved by an authorized forwarder, but an unknown mandatory flag blocks typed input before conversion and successful reads prove no write parity.

## Paired interface R092 · N09

[Integration rule N09](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#n09) · [Counterpart](../../../crates/samueldb-types/src/type_version.contract.md).

N09 ← crates/samueldb-types/src/type_version.contract.md. VerifyTypedCodecMigration checks compatibility decision against that exact directed proof, format edition and mandatory fields before handoff. Fixture v2→v1 typed export refuses with only v1→v2 read qualification, even when frames parse both ways; permitted opaque forwarding cannot stand in for typed export.

## Implementation acceptance R095-MODEL-09

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Use paired fixture where a receiver can preserve permitted optional opaque bytes but cannot interpret a newer required schema qualifier. Authorized opaque-forward operation can keep source bytes only; typed write request fails with explicit unsupported compatibility before dispatch and no changes. Reversing direction of existing compatibility evidence cannot satisfy the required proof even when codec parses both representations.

## End-to-end schedule R100-N08-2

[Implementation schedule N08](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n08) · [Step 1](../../../crates/samueldb-types/src/type_version.contract.md#end-to-end-schedule-r100-n08-1) · [Step 3](../../../crates/samueldb-encoding/src/interchange.contract.md#end-to-end-schedule-r100-n08-3). Documentary acceptance only; not executed.

N08 role 2/3 · Compare target carrier edition against that exact N08 direction, required provenance/fields and receiver qualification prior to dispatch. Fixture receiver can preserve opaque bytes 00 FF and required metadata but lacks v2 semantic comparator; explicit opaque carriage may qualify while exact typed insertion refuses. Required-field loss is refusal even if payload remains byte-identical.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

In R100-N08 capture immutable TypeID/version and both directed capability decisions for T/v2's authorized opaque-forward route and unsupported semantic write route. Independent fixture pins [00,FF] plus required provenance, compares exact admitted carrier and refusal evidence, and checks zero typed decoder/index/provider calls on refusal. A generic compatibility badge or successful parse cannot qualify reverse direction or semantic write.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Take immutable requested format/operation direction and exact type/edition compatibility evidence from the owning descriptor or registry boundary through caller. Check mandatory obligations before parsing or producing a complete carrier; return exact format/transport qualification to caller, not symmetric compatibility or authorization. Missing directed semantic proof can allow only explicitly qualified opaque path, never typed write, guessed substitution or successful downgrade.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

A qualified opaque-forward case preserves permitted exact bytes and mandatory metadata; unsupported typed import/write direction refuses even if syntax decodes or reverse-direction evidence exists. Discard incomplete carrier or typed candidate on mandatory-field deficiency; no hidden fallback/partial adaptation. Retry only after separately authoritative target/role qualification or explicit authorized opaque mode, not by relabeling bytes as semantic proof.

## Master clause reconciliation R118 M11-014

[Pinned master clause M11-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L592-L592) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m11-014). Reviewed-partial; design only, runtime NotRun.

Qualify backwards read and forward carriage independently against exact stored format, request role and required flags. A future edition's unknown optional data can survive only in an explicitly qualified opaque route preserving bytes and metadata; this does not authorize older semantic write or reverse conversion. Unknown mandatory flags or unproved semantics refuse before typed materialization, even when the prefix looks backwards-compatible.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Independently qualified D1C mode compatibility: mode 2 typed durable opening must not auto-accept D1 mode 1 or infer role from a valid inner CV1 frame. Unknown required capability or unsupported predecessor/successor evidence refuses admission; structural inspection serves no durable typed data. Exit with explicit mode/capability and wrong-mode negative fixtures in [70 d1c typed embedded profile](../../../docs/implementation/70-d1c-typed-embedded-profile.md); receiver compatibility stays distinct from authorization.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use explicit version/role/type evidence from caller and declared types/numeric/resource/platform/error seams; encoding judges accepted transport direction, not provider install, schema migration or store selection authority. Do not import registry/catalog/backup as a way to discover fallback layout. Missing required compatibility stays unsupported, including where qualified opaque bytes can still be preserved under a distinct route.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-ROLE-DIRECTION: scoped Type T v2 allows opaque forwarding of payload AA 00 and mandatory context but only v1 typed read qualifies. Independently specified direction/operation matrix expects v2 opaque output and v2 typed write refusal with no semantic provider call. Reviewer keeps version-policy evidence and exact persisted bytes of permitted output. Parsing v2 or preserving metadata does not qualify reverse mapping or semantic conversion.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-010

**Version compatibility no cross type.**

- **Input and exact expected result:** Use canonical Integer 10^10000 and Decimal (1,10000), which are exactly numerically equal if compared by authorized exact arithmetic but have different declared tags and canonical bytes. A compatibility request for exact typed Integer interchange must preserve Integer rather than shrink by changing type.
- **Scope, failure and reviewer evidence:** Record independent equality reasoning and type expectations, target capability and refusal for unsupported exact typed delivery. No wire profile promotion, automatic decimal conversion, binary float approximation or AP1 import convergence claim.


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
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L29: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R113 | Review section |
| Serialization | L1: Rust contract: crates/samueldb-encoding/src/compatibility.rs | Review section |
| Compatibility | L1: Rust contract: crates/samueldb-encoding/src/compatibility.rs | Review section |
| Observability | L61: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-FEB60BE71866EB31822E-813FFB0E44 | 12 | requirement_group |
| REQ-FEB60BE71866EB31822E-6D2BA34116 | 17 | requirement_group |
| TEST-FEB60BE71866EB31822E-A2E94225D0 | 22 | evidence_group |
| TEST-FEB60BE71866EB31822E-8B424E012D | 61 | evidence_group |
| TEST-FEB60BE71866EB31822E-988B5DEC8E | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Caller-supplied qualified source/destination codec or edition, direction, role and mandatory descriptor semantics produce eligible typed mapping, separately eligible opaque carrier, or refusal. No migration or provider selection.

Controlling and related design paths: [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [22-lossless-interchange.md](../../../docs/implementation/22-lossless-interchange.md) · [format_version.contract.md](format_version.contract.md) · [interchange.contract.md](interchange.contract.md).

### Normative behaviour and paired verification

**REQ-FEB60BE71866EB31822E-R148-01.** MUST validate directional compatibility of requested type/codec/profile and exact cardinality of mandatory obligations, not infer symmetry from reverse evidence or simple parseability. Unknown mandatory semantics cannot silently downgrade to earlier format.

**TEST-FEB60BE71866EB31822E-R148-01 (NotRun; verifies REQ-FEB60BE71866EB31822E-R148-01).** Offer D1 mode-1 reader a valid synthetic D1C mode-2 container, including plausible CV1 payload: without mode-2 qualification it refuses before typed body dispatch, without fallback or source alteration. Reverse direction evidence alone cannot approve the requested typed transfer.

**REQ-FEB60BE71866EB31822E-R148-02.** MUST separate inspection/opaque forwarding from semantic use; only explicitly qualified opaque carrier may preserve complete original bytes and required metadata without interpretation, never advertise typed value preservation from unknown comparator. If requested exact mode lacks mapping/metadata, refuse instead of converting.

**TEST-FEB60BE71866EB31822E-R148-02 (NotRun; verifies REQ-FEB60BE71866EB31822E-R148-02).** Registered but unavailable extension version offered to explicit authorized opaque-carrier role vs typed import: former preserves exact bytes when qualified; latter Unsupported. Strip required comparator metadata: exact typed import refuses even if opaque bytes still readable; no commit or automatic role switch.

### Applicability and open decisions

Compatibility describes existing format capabilities; registry/schema owns type/edition qualification, migration owns destination publication, access/policy supplied by caller. Numeric scale conversion is not compatibility guesswork.

**Open before D4:** Exact edition/direction support evidence and format qualification await appropriate gates; no W1 or opaque profile implied by G1-V.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Clarify the two candidate modes are neither input sniffing nor a writable compatibility bridge.

Controlling design references: [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md).

**REQ-FEB60BE71866EB31822E-R159-01.** Compatibility MUST keep D1 mode 1 and D1C mode 2 separate and cannot implement a silent format conversion on open.

**TEST-FEB60BE71866EB31822E-R159-01 (NotRun; verifies REQ-FEB60BE71866EB31822E-R159-01).** NotRun: request a mode-2 writable open of a verified mode-1 directory. Return mismatch, preserve all bytes, and do not call the writer path.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Historical modes retain exact fixture and format semantics. No scope-comparable migration via flag flip or max object ID.

Controlling design references: [23-durable-file-envelope-draft.md](../../../docs/design/23-durable-file-envelope-draft.md) · [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md) · [66-manifest-and-checkpoint-payloads.md](../../../docs/implementation/66-manifest-and-checkpoint-payloads.md).

**REQ-FEB60BE71866EB31822E-R160-01.** A legacy reader MUST reject candidate required bits/tags without an alternate decoder, implicit truncation, or old-writer admission.

**TEST-FEB60BE71866EB31822E-R160-01 (NotRun; verifies REQ-FEB60BE71866EB31822E-R160-01).** NotRun: Present legacy reader valid-looking candidate outcome with bit3 and extra suffix. Unsupported, not successful decoding of base fields.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.
