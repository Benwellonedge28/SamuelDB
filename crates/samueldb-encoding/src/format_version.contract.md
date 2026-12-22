---
document_id: "SDB-DOC-EEFBD82E3AB50147C985"
title: "Rust contract: crates/samueldb-encoding/src/format_version.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 163
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-encoding/src/format_version.rs"
contract_level: 4
design_path: "crates/samueldb-encoding/src/format_version.contract.md"
implementation_path: "crates/samueldb-encoding/src/format_version.rs"
parent_contract: "docs/implementation/crates/encoding.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EEFBD82E3AB50147C985-813FFB0E44","REQ-EEFBD82E3AB50147C985-6D2BA34116","REQ-EEFBD82E3AB50147C985-R148-01","REQ-EEFBD82E3AB50147C985-R148-02","REQ-EEFBD82E3AB50147C985-R159-01","REQ-EEFBD82E3AB50147C985-R160-01","REQ-EEFBD82E3AB50147C985-R162-01","REQ-EEFBD82E3AB50147C985-R163-01"]
test_ids: ["TEST-EEFBD82E3AB50147C985-A2E94225D0","TEST-EEFBD82E3AB50147C985-5C3208C2F6","TEST-EEFBD82E3AB50147C985-D309996E76","TEST-EEFBD82E3AB50147C985-R148-01","TEST-EEFBD82E3AB50147C985-R148-02","TEST-EEFBD82E3AB50147C985-R159-01","TEST-EEFBD82E3AB50147C985-R160-01","TEST-EEFBD82E3AB50147C985-R162-01","TEST-EEFBD82E3AB50147C985-R163-01"]
referenced_requirement_ids: ["F08","F09","F61","F64"]
prior_document_sha256: "8e7312aa26d2dce760c36f0aeb4f3c2436b73f3909c25b3f529cd05659781627"
source_revision: "Rev145"
coverage_status: "R163 protected security/authority candidate reconciliation; exact composition and provider gate pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "eb91e543b444f94d7cd7b8985d349c6dd539fc9c3912de0b32a1aef1dee80933"
paired_requirement_tests: [{"requirement":"REQ-EEFBD82E3AB50147C985-R148-01","test":"TEST-EEFBD82E3AB50147C985-R148-01","status":"NotRun"},{"requirement":"REQ-EEFBD82E3AB50147C985-R148-02","test":"TEST-EEFBD82E3AB50147C985-R148-02","status":"NotRun"},{"requirement":"REQ-EEFBD82E3AB50147C985-R159-01","test":"TEST-EEFBD82E3AB50147C985-R159-01","status":"NotRun"},{"requirement":"REQ-EEFBD82E3AB50147C985-R160-01","test":"TEST-EEFBD82E3AB50147C985-R160-01","status":"NotRun"},{"requirement":"REQ-EEFBD82E3AB50147C985-R162-01","test":"TEST-EEFBD82E3AB50147C985-R162-01","status":"NotRun"},{"requirement":"REQ-EEFBD82E3AB50147C985-R163-01","test":"TEST-EEFBD82E3AB50147C985-R163-01","status":"NotRun"}]
---

# Rust contract: crates/samueldb-encoding/src/format_version.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-encoding/src/format_version.rs` · **Owner:** [encoding authority](../../../docs/implementation/crates/encoding.md) · **Origin:** Pinned blueprint.  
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

## Exact carrier projection and advisory metadata (R077)

Decode strict typed envelope and required tag members without duplication. Permit advisory data only in a versioned bounded separate map, never consumed as semantics, authorization or original request digest material. Required presentation scale, unit or null/missing metadata is not advisory by default.

## Scientific artifact portability (R079)

Verify required typed profile and digest versions before accepting typed success. Supporting waveform data does not authorize lossy numeric projection of a quantum histogram. Unknown required roles may only take separately authorized opaque route.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

SelectFormatLayout takes observable envelope header, required capability set and authorized supported profile registry. Validate magic/version/required flags under the claimed format before body dispatch, and freeze one effective decoder; never try an older layout if stronger proof is missing. Fixture supported F1 header with an unknown required flag refuses even if payload resembles CV1; documented advisory metadata can be preserved only by explicitly qualified carrier rules.

## Paired interface R089 · N06

[Integration rule N06](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n06) · [Counterpart](../../../crates/samueldb-encoding/src/checksum.contract.md).

N06 ← crates/samueldb-encoding/src/checksum.contract.md. SelectQualifiedFrameRole(header,scope,requiredFeatures,structuralProof) use only structural proof for that role/object and never bypass protected envelope requirements. Verify negotiated profile and required features before body dispatch; require qualified protection proof explicitly. Fixture valid CRC over recomputed altered bytes reaches no trusted plaintext on failed authentication, and an optional disabled reader cannot be selected by trying plaintext as fallback.

## Implementation acceptance R096-MODEL-26

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

Known F1 structural edition with all registered required bits and bounded prefix selects one exact layout. A fixture adding an unknown mandatory bit but otherwise valid lengths and CRC refuses before payload dispatch; no fallback to earlier layout even if CV1 body would parse. Layout selection transfers no semantic value, releases header work on refusal and does not activate optional protection by implication.

## End-to-end schedule R099-N03-1

[Implementation schedule N03](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#n03) · [Step 2](../../../crates/samueldb-encoding/src/checksum.contract.md#end-to-end-schedule-r099-n03-2) · [Step 3](../../../crates/samueldb-encoding/src/decoder.contract.md#end-to-end-schedule-r099-n03-3). Documentary acceptance only; not executed.

N03 role 1/3 · In separately qualified F1 role freeze exact admitted header/required features, protected mode when qualified and owner-declared known record kind. Mutate an unknown required bit with recomputed structural checks and refuse before payload interpretation; do not probe older layouts or activate protected decode by configuration alone.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Record exact F1 reader/profile choice, observed declared required bits and accepted header boundary for R099-N03. Recompute otherwise valid structural checks after introducing an unknown mandatory bit; instrument no payload parser invocation or retained typed value and no fallback standard/layout dispatch even when observed inner bytes resemble CV1. Empty result alone cannot prove refusal without typed status and zero dispatch evidence.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Consume observable declared envelope fields and authorized required-feature set before selecting exactly one admitted codec/layout. Validate required version bits and qualification evidence, then return framing selection to decoder or outer owner; do not inspect protected bodies to infer an alternate profile. Unknown required flags or inability to qualify the selected format stop the build/run path without fallback to enabled older codec.

## Failure decisions R112

[Design review rules](../../../docs/implementation/443-r112-complete-build-handoffs-and-failure-decisions.md#failure-decisions). Design only; NotRun.

An unknown required-version/feature marker refuses named layout admission even if recognizable inner bytes or checksum would otherwise parse; explicitly qualified optional advisory metadata may be preserved without gaining semantics. Neither refusal nor advisory preservation creates a semantic payload grant. Keep rejected body unopened, close private header state and do not retry by guessing older layout or plaintext mode.

## Master clause reconciliation R119 M11-010

[Pinned master clause M11-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L588-L588) · [Reconciliation register](../../../docs/implementation/450-r119-pinned-master-clause-reconciliation-round-three.md#m11-010). Reviewed-partial; design only, runtime NotRun.

Optional compression is format metadata and requires an explicitly qualified version/algorithm and bounded expansion path before a body can be interpreted. D1/F1 first candidate refuses compression/extra payload rather than attempting decompression by recognizing a byte prefix. For any separately admitted carrier keep stored-byte verification and decoded-length/resource proof distinct; absence of required compression metadata or unknown required algorithm blocks decode without unqualified fallback.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

Independently qualified D1C mode negotiation: verified Store.meta mode 2 and matching object/profile evidence choose typed decoder; mode 1, unknown mandatory features or plausible detached bytes cannot choose D1C. Safe gate behavior is refusal or structural inspection in its separate scope, never a downgrade to volatile/D1. Exit needs verified bootstrap/provider and version distinction fixtures under [d1c typed embedded profile](../../../docs/implementation/70-d1c-typed-embedded-profile.md).

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Choose one qualified codec layout from authorized required-capability evidence provided by the outer owner. Planned encoding dependencies allow bounded typed/platform format work, not importing registry, catalog or storage to try alternative provider/layout authority. Unknown mandatory required bits, unresolved edition or missing protected-mode proof stops body dispatch; recognizable prefix never enables fallback interpretation.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-F1-REQUIRED: use qualified D1C bootstrap mode 2 with declared known required features and associated verified candidate object; successful layout choice must not claim logical runtime ready. Produce separate owner fixture with recomputed header integrity but unknown mandatory flag, and observe Unsupported before any payload dispatch. Retain header/flags and actual callback count; mode 1 or plausible inner CV1 cannot serve as downgrade.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-007

**Bootstrap before values.**

- **Input and exact expected result:** Present same standalone eligible CV1 Integer 2^128 inside inspected fixture members from candidate D1 mode 1 and D1C Store.meta mode 2. Identical value decode is structural only; D1C typed data semantics require verified mode 2 and matching selected membership.
- **Scope, failure and reviewer evidence:** Reviewer compares separate bootstrap/role decisions and exact value bytes, not guessed mode from tag 03. Wrong required mode refuses D1C; no in-place rewrite, downgrade or durability assertion from scalar bytes.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L89: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L65: Build prerequisites and handoff R109 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L35: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L71: Failure decisions R112 | Review section |
| Serialization | L1: Rust contract: crates/samueldb-encoding/src/format_version.rs | Review section |
| Compatibility | L1: Rust contract: crates/samueldb-encoding/src/format_version.rs | Review section |
| Observability | L59: Implementation sign-off evidence R104 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-EEFBD82E3AB50147C985-813FFB0E44 | 12 | requirement_group |
| REQ-EEFBD82E3AB50147C985-6D2BA34116 | 17 | requirement_group |
| TEST-EEFBD82E3AB50147C985-A2E94225D0 | 22 | evidence_group |
| TEST-EEFBD82E3AB50147C985-5C3208C2F6 | 59 | evidence_group |
| TEST-EEFBD82E3AB50147C985-D309996E76 | 95 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Observable exact format envelope fields, requested read/write role, required capabilities and authorized qualification evidence → one immutable selected version/layout with capability set or Unsupported. Does not establish evidence from payload shape.

Controlling and related design paths: [23-durable-file-envelope-draft.md](../../../docs/design/23-durable-file-envelope-draft.md) · [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md) · [20-format-and-wire-registries.md](../../../docs/implementation/20-format-and-wire-registries.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [compatibility.contract.md](compatibility.contract.md).

### Normative behaviour and paired verification

**REQ-EEFBD82E3AB50147C985-R148-01.** MUST verify named format/kind/version, required-feature registry and exact supported header layout before dispatch; unknown required or unqualified mandatory layout refuses. In D1/D1C unknown optional flags reject under candidate profile; no generic optional skip until explicit registry qualification.

**TEST-EEFBD82E3AB50147C985-R148-01 (NotRun; verifies REQ-EEFBD82E3AB50147C985-R148-01).** Synthetic D1 WAL candidate with valid known required bit 1 and valid header CRC: layout eligible only under matching proof. Toggle a required unassigned registry bit and recompute header CRC: refuse before payload parse. D1 candidate with unknown optional bit similarly refuses despite all other fields valid.

**REQ-EEFBD82E3AB50147C985-R148-02.** MUST freeze one selected layout and never sniff fallback. D1C mode 2 requires separate verified bootstrap; P1R1 requires both bits 0 and 8 and exact 100-byte header in its own qualified path, not the historical P1 bit-0-only sketch. Matching CRC or recognized major version alone cannot enable protection.

**TEST-EEFBD82E3AB50147C985-R148-02 (NotRun; verifies REQ-EEFBD82E3AB50147C985-R148-02).** Under D1 request recognizable protected bit 0 header: Unsupported; no fallback. Separate P1R1 qualification test compares correct bits 0+8 and exact immutable 100-byte header against bit-0-only or extension-length mismatch: no valid protected route for either malformed/unsupported input.

### Applicability and open decisions

Registry format identifiers remain unchanged; storage/security/registry own qualified proof and provider admission. G1-V has no F1 physical layout.

**Open before D4:** Verify named target/role registry compatibility and exact header bytes against independent fixture corpus; no production-format freeze or provider qualification.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 159 — G2-D1/D1C durable candidate reconciliation

Store mode and F1/CV1 versions are independent selectors; F1 1.0 alone does not identify mode 1 or mode 2.

Controlling design references: [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md) · [70-d1c-typed-embedded-profile.md](../../../docs/implementation/70-d1c-typed-embedded-profile.md).

**REQ-EEFBD82E3AB50147C985-R159-01.** Version admission MUST accept only the exact profile tuple supplied by the verified bootstrap owner; reject unknown or mismatched tuples before decoding typed values.

**TEST-EEFBD82E3AB50147C985-R159-01 (NotRun; verifies REQ-EEFBD82E3AB50147C985-R159-01).** NotRun: present same supported F1 header version with a documented but disallowed bootstrap mode; reject before the value decoder callback.

This amendment is limited to the named synthetic durable candidate and leaves the Rev158 G1-V selection unchanged. It neither authorizes later profiles nor asserts runtime conformance or stable public format approval.


## Revision 160 — D1C-ID1 durable identity candidate reconciliation

Mode3 provisional tuple includes family-specific bit3; same F1 width/version never implies fallback.

Controlling design references: [23-durable-file-envelope-draft.md](../../../docs/design/23-durable-file-envelope-draft.md) · [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [64-store-bootstrap-and-authority-slots.md](../../../docs/implementation/64-store-bootstrap-and-authority-slots.md).

**REQ-EEFBD82E3AB50147C985-R160-01.** Version admission MUST bind verified Store.meta and family mask; reject cross-profile frames before interpreting typed bytes.

**TEST-EEFBD82E3AB50147C985-R160-01 (NotRun; verifies REQ-EEFBD82E3AB50147C985-R160-01).** NotRun: Use same F1 1.0 header with mode-2 metadata and new WAL mask 10. Return mismatch without invoking mode-3 payload reader.

This amendment is limited to the proposed synthetic mode3 D1C-ID1 design. Rev158 G1-V and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

The archive variant tuple includes family magic, version, required flags, independently expected role and source mode; F1 bit3 is unrelated to archive header bit0.
For archive-id1 the encoding owner supplies qualified bounded primitive field/CV1/F1/digest roles only through the existing storage-api dependency/forwarded role. Backup owns B1/H1 header/member enumeration, coverage/cardinality, preimage composition and external-cut reconciliation; these rules are not a duplicate full archive implementation in encoding and do not create a backup→encoding direct edge. Any structural result is inert.

Controlling design references: [77-d1c-b1-archive-byte-format.md](../../../docs/implementation/77-d1c-b1-archive-byte-format.md) · [94-d1c-h1-binary-extent.md](../../../docs/implementation/94-d1c-h1-binary-extent.md) · [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [archive.contract.md](../../samueldb-backup/src/archive.contract.md) · [lib.contract.md](../../samueldb-storage-api/src/lib.contract.md).

**REQ-EEFBD82E3AB50147C985-R162-01.** Dispatch MUST refuse unknown variant/version or required flag and mode mismatch before reading role-specific members, preserving 1.0 mode2 meanings unchanged.

**TEST-EEFBD82E3AB50147C985-R162-01 (NotRun; verifies REQ-EEFBD82E3AB50147C985-R162-01).** NotRun: Ask for H1-ID1 but supply SDBBKP01 1.1/flag1; wrong family then no B1 fallback, even though version/flag is otherwise valid.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 163 — Protected storage, authority and durable identity reconciliation

Profile selection distinguishes existing protected admission from synthetic ID1 and mode-specific B/H readers. Combined request has no registered carrier; not a nested CV1 decoding problem.

Controlling design references: [63-g2-durable-format-profile.md](../../../docs/implementation/63-g2-durable-format-profile.md) · [168-p1r1-protected-object-format.md](../../../docs/implementation/168-p1r1-protected-object-format.md) · [204-p011-protected-bootstrap-byte-registry.md](../../../docs/implementation/204-p011-protected-bootstrap-byte-registry.md).

**REQ-EEFBD82E3AB50147C985-R163-01.** Format-version entry MUST reject unsupported combined profile before shape-based dispatch. Unknown profile is not an invalid CV1 tag or a resource fallback.

**TEST-EEFBD82E3AB50147C985-R163-01 (NotRun; verifies REQ-EEFBD82E3AB50147C985-R163-01).** NotRun: Use recognizable protected metadata plus parseable nested CV1 candidate from mode3. Combined request refuses before nested parser, with no alternative role attempted.

This amendment is limited to a protected design review and conditional future strong-ID compatibility; it does not assign or activate a combined profile. Rev158 G1-V, D1C-ID1, archive-id1 and existing P1R1 and mode1/2 assignments and bytes remain unchanged. No runtime qualification or stable public format approval.
