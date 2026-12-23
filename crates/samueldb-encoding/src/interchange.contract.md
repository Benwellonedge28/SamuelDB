---
document_id: "SDB-DOC-E39CBB7F9B19EACE0E2A"
title: "Rust contract: crates/samueldb-encoding/src/interchange.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 222
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-encoding/src/interchange.rs"
contract_level: 4
design_path: "crates/samueldb-encoding/src/interchange.contract.md"
implementation_path: "crates/samueldb-encoding/src/interchange.rs"
parent_contract: "docs/implementation/crates/encoding.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-E39CBB7F9B19EACE0E2A-813FFB0E44","REQ-E39CBB7F9B19EACE0E2A-6D2BA34116","REQ-E39CBB7F9B19EACE0E2A-R148-01","REQ-E39CBB7F9B19EACE0E2A-R148-02","REQ-E39CBB7F9B19EACE0E2A-R193-01","REQ-E39CBB7F9B19EACE0E2A-R196-01","REQ-E39CBB7F9B19EACE0E2A-R197-01","REQ-E39CBB7F9B19EACE0E2A-R222-01"]
test_ids: ["TEST-E39CBB7F9B19EACE0E2A-A2E94225D0","TEST-E39CBB7F9B19EACE0E2A-BD8C88C062","TEST-E39CBB7F9B19EACE0E2A-765BC025D7","TEST-E39CBB7F9B19EACE0E2A-R148-01","TEST-E39CBB7F9B19EACE0E2A-R148-02","TEST-E39CBB7F9B19EACE0E2A-R193-01","TEST-E39CBB7F9B19EACE0E2A-R196-01","TEST-E39CBB7F9B19EACE0E2A-R197-01","TEST-E39CBB7F9B19EACE0E2A-R222-01"]
referenced_requirement_ids: ["F61"]
prior_document_sha256: "be90873923f7bed0490dac05a16223eab9ed55a8526a753a1383931501d22771"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fdfd34f17dc9ff63016cf9d2dae847bfa6bc977f07b351f9dec6948c62b2ba6a"
paired_requirement_tests: [{"requirement":"REQ-E39CBB7F9B19EACE0E2A-R148-01","test":"TEST-E39CBB7F9B19EACE0E2A-R148-01","status":"NotRun"},{"requirement":"REQ-E39CBB7F9B19EACE0E2A-R148-02","test":"TEST-E39CBB7F9B19EACE0E2A-R148-02","status":"NotRun"},{"requirement":"REQ-E39CBB7F9B19EACE0E2A-R193-01","test":"TEST-E39CBB7F9B19EACE0E2A-R193-01","status":"NotRun"},{"requirement":"REQ-E39CBB7F9B19EACE0E2A-R196-01","test":"TEST-E39CBB7F9B19EACE0E2A-R196-01","status":"NotRun"},{"requirement":"REQ-E39CBB7F9B19EACE0E2A-R197-01","test":"TEST-E39CBB7F9B19EACE0E2A-R197-01","status":"NotRun"},{"requirement":"REQ-E39CBB7F9B19EACE0E2A-R222-01","test":"TEST-E39CBB7F9B19EACE0E2A-R222-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Per-carrier versioned mapping registry and exact inverse oracle are still required."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["CV1-MAP-LOCAL1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-encoding/src/interchange.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-encoding/src/interchange.rs` · **Owner:** [encoding authority](../../../docs/implementation/crates/encoding.md) · **Origin:** [26-universality-work-packages](../../../docs/implementation/26-universality-work-packages.md).  
**Feature obligations:** [F61](../../../docs/implementation/features/F61.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed value and qualified codec → exact canonical bytes/structural result

This file operates inside the encoding boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Validate tags/lengths, normalize, check exactness or require explicit conversion

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
InvalidEncoding, Unsupported or Inexact instead of lossy default

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Large numeric and typed Scale round-trip; reject unknown required tag
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Scientific artifact portability (R079)

Canonical logical digest covers registered descriptor and ordered values, independent of transport chunking and compression. Verify complete typed evidence before sealing; staged transfer is not a typed publication.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

CarryTypedOrOpaque takes scoped declared export mode, exact registered type/edition and receiver support evidence. Verify mandatory type/lineage metadata can be represented before emitting complete envelope; only an explicitly permitted opaque carrier may preserve original uninterpreted bytes when semantics are unavailable. Fixture unrecognized comparator cannot qualify semantic import, and missing expected provenance cannot be repaired by labeling an opaque payload typed.

## Paired interface R089 · N05

[Integration rule N05](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n05) · [Counterpart](../../../crates/samueldb-types/src/extension.contract.md).

N05 ← crates/samueldb-types/src/extension.contract.md. ForwardExtensionCarrier(receivedEnvelope,opaquePermit,grant) checks exact identity/version/recipient obligations and preserves permitted bytes unchanged, with no comparator or provider invocation. Fixture an otherwise valid registered payload after hard revoke cannot be used to satisfy a semantic write just because opaque retention is still allowed; unknown required provenance denies any promised lossless carrier.

## Implementation acceptance R096-MODEL-27

[Evidence protocol and card register](../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

Fixture explicitly qualified opaque carrier preserving original payload 00 FF plus its required exact TypeID/version and scoped provenance; verify same bytes leave only the authorized transport path with no callback. A receiver unable to preserve a required provenance element must refuse promised exact carriage, even if payload digest matches; zero published partial carrier.

## End-to-end schedule R100-N08-3

[Implementation schedule N08](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n08) · [Step 1](../../../crates/samueldb-types/src/type_version.contract.md#end-to-end-schedule-r100-n08-1) · [Step 2](../../../crates/samueldb-encoding/src/compatibility.contract.md#end-to-end-schedule-r100-n08-2). Documentary acceptance only; not executed.

N08 role 3/3 · Stage complete authorized opaque carrier with original T/v2, payload 00 FF and mandatory provenance only after receiver qualification. Inject mid-transfer truncation or recipient scope change: discard private envelope and withhold lossless/import success. A completed opaque carrier grants no semantic provider invocation or committed destination value.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

For R100-N08 retain exact original T/v2 identity, provenance and payload 00 FF as expected bytes, with receiver authorization and carrier-only mode observed. Introduce truncation or scope revoke before export admission: require no successful lossless-transport status, no retained partial envelope, and no semantic provider calls. Successful opaque carriage cannot qualify ordered access or write interpretation.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Accept explicitly qualified transport mode, registered source/destination version/direction and required scope/lineage representation evidence. Preserve canonical typed semantics only where destination qualification affords it; otherwise route an explicitly authorized opaque carrier without invoking semantic providers. Hand off complete envelope, not a destination commit or import permission. Missing mandatory metadata or unsupported typed preservation blocks promised lossless delivery rather than silently degrading.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

Approved opaque carriage preserves original bytes and necessary metadata without qualifying typed semantics. Missing mandatory provenance or unsupported typed destination blocks the promised lossless import/export instead of silently downgrading; discard incomplete outgoing envelope and do not claim any destination revision. Retry under separately authorized compatible carrier or typed route with exact original evidence and current receiver scope.

## Master clause reconciliation R120 M11-013

[Pinned master clause M11-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L591-L591) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m11-013). Reviewed-partial; design only, runtime NotRun.

Unknown mandatory field/representation blocks semantic interchange before typed adoption. Optional unknown fields may be retained only by a separately qualified carrier proving it preserved original context and bytes; stripping them cannot count as exact lossless typed transfer. Preserve documented scope/authority separately from contents, and never treat parsed optional metadata as an instruction to open a provider or reinterpret a newer type in an older handler.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later qualified logical scientific/typed interchange: required type edition, data role and provenance must be representable in recipient mode. Typed adoption refuses when semantics are unsupported; an explicitly authorized opaque carrier preserves only original bytes and metadata without semantic qualification. Exit with role-preserving typed round-trip and unsupported receiver controls under [22 lossless interchange](../../../docs/implementation/22-lossless-interchange.md) and [302 p095 scientific observations](../../../docs/implementation/302-p095-scientific-observations.md); no inferred destination write grant.

## Dependency and authority boundary R126

[Scoped implementation decision](../../../docs/implementation/457-r126-complete-release-index-and-dependency-boundaries.md#dependency-and-authority). Design only; runtime NotRun.

Encoding can consume checked types/numeric values and declared resource/platform/error semantics; it does not depend directly on model, query, catalog or transaction to choose a destination authority. Caller supplies approved scoped representation/lineage/direction, codec guarantees only its exact authorized carrier. Unavailable receiver metadata blocks claimed typed losslessness or stage transfer, not an invented destination effect or automatic opaque weakening.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-MEDIA-CARRIER: in explicitly eligible opaque transfer keep original payload bytes 89 50 and mandatory exact source-revision/role custody unchanged. Receiver that cannot retain required representation context must refuse claimed lossless carriage even if content digest matches. Compare observed original/destination opaque envelopes against independent field-and-byte fixture, plus no partial released asset or original-content guarantee from a text derivative.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-ENC-011

**Ap1 logical coverage.**

- **Input and exact expected result:** Optional read-only AP1 CV1 fixture carries one eligible logical field Integer 2^128+1; independent typed oracle expects distinct result from neighboring 2^128 even with equal magnitude width. Subject/cut proof binds exact expected value and membership; copied matching value under different field identity does not fill missing scope.
- **Scope, failure and reviewer evidence:** Reviewer records exact represented type, approved logical field/coverage and independent archive verification; AP1 cannot imply D1C physical restore, destination import or runtime durable status.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R126 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R109 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R114 | Review section |
| Serialization | L1: Rust contract: crates/samueldb-encoding/src/interchange.rs | Review section |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-E39CBB7F9B19EACE0E2A-813FFB0E44 | 12 | requirement_group |
| REQ-E39CBB7F9B19EACE0E2A-6D2BA34116 | 17 | requirement_group |
| TEST-E39CBB7F9B19EACE0E2A-A2E94225D0 | 22 | evidence_group |
| TEST-E39CBB7F9B19EACE0E2A-BD8C88C062 | 55 | evidence_group |
| TEST-E39CBB7F9B19EACE0E2A-765BC025D7 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Scoped caller-declared export/import representation mode and pinned type/edition, mapping, comparator and metadata support evidence → complete lossless, explicitly converted or authorized opaque envelope evidence; never proof of destination application.

Controlling and related design paths: [22-canonical-value-profile-draft.md](../../../docs/design/22-canonical-value-profile-draft.md) · [22-lossless-interchange.md](../../../docs/implementation/22-lossless-interchange.md) · [246-p086-versioned-interchange.md](../../../docs/implementation/246-p086-versioned-interchange.md) · [372-r055-data-interchange-contract.md](../../../docs/implementation/372-r055-data-interchange-contract.md) · [compatibility.contract.md](compatibility.contract.md).

### Normative behaviour and paired verification

**REQ-E39CBB7F9B19EACE0E2A-R148-01.** MUST preserve exact logical type, CV1 bytes, mandatory companion metadata and declared comparator/lineage; ExactLogical fails when any mandatory mapping absent. ExactWithCompanion requires verified pair, not main-alone lossless claim; ExplicitConversion separate mode with approved conversion/exactness markers.

**TEST-E39CBB7F9B19EACE0E2A-R148-01 (NotRun; verifies REQ-E39CBB7F9B19EACE0E2A-R148-01).** Export Decimal 12.30 canonical 04 08 03 02 01 7B 03 02 02 01 plus declared display scale 2. Destination lacks scale: ExactLogical refuses. Qualified ExactWithCompanion preserves value and metadata bound to same record/plan; remove or replace companion and lossless pair verification refuses. No host-double reconstruction.

**REQ-E39CBB7F9B19EACE0E2A-R148-02.** MUST distinguish Null/absence, Text/Bytes and unsupported exact rationals. Opaque forward route only explicit, complete and permitted; cannot confer semantics or publication permission. Import effect, destination current authorization and original identity resolution remain owner seams.

**TEST-E39CBB7F9B19EACE0E2A-R148-02 (NotRun; verifies REQ-E39CBB7F9B19EACE0E2A-R148-02).** Qualified logical transfer of Rational(1/3) = 05 08 03 02 01 01 03 02 01 03, empty bytes and explicit Null distinct from missing: fixed-decimal-only target without mapping refuses ExactLogical, not 0.333. Same opaque payload if explicitly qualified remains opaque; valid archived bytes alone cannot authorize target write.

### Applicability and open decisions

G1-V exact CV1 values only; interchange/export/import F61/F64 stages separately gated, no external I/O or credentials, no migration commit. Caller supplies scoped mapping and archive proof.

**Open before D4:** Need approved per-carrier capability matrix, independent companion/envelope verification and destination owner evidence; no exact interoperability claim for unqualified external adapter.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

Model an interchange request as source format/version and capability plus target type/format/version and explicit mapping kind. Validate the whole source extent and only then stage target conversion using owner-supplied typed semantics. ExactLogical requires a lossless reversible interpretation at declared target semantics, not byte equality between unlike carriers. Any unsupported type, semantic loss or missing mapping refuses before target bytes are released; separately qualified opaque archival transfer carries bytes without typed interpretation or destination-write authority.

Controlling design references: [encoding.md](../../../docs/implementation/crates/encoding.md) · [329-r049-schema-and-interchange-contract.md](../../../docs/implementation/329-r049-schema-and-interchange-contract.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-E39CBB7F9B19EACE0E2A-R193-01.** Exact interchange MUST preserve distinctions among absent, explicit Null, empty bytes and unavailable mappings without introducing a default.

**TEST-E39CBB7F9B19EACE0E2A-R193-01 (NotRun; verifies REQ-E39CBB7F9B19EACE0E2A-R193-01).** Fixture source has field A absent, B Null, C Bytes(empty) and D Rational(1/7). Target supports null and bytes but only finite decimal: ExactLogical refuses D with zero target-byte publication; qualified opaque archival path can preserve original bytes while reporting no typed import.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Per-carrier versioned mapping registry and exact inverse oracle are still required..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

CV1-MAP-LOCAL1 default-off proposed cv1-map-local1 selector, Encoding g1-v baseline ten canonical,compatibility,composite_encoding,decoder,encoder,format_version,lib,numeric_encoding,type_encoding,validation plus interchange only; checksum/W1 selectors excluded. Exact normal Encoding→Types,Numeric,Resource,Platform,Error; Platform→Error,Resource; inherited existing G1-V Types9,Numeric13,Core11,Registry7,Resource8,Error7,Platform6; Encoding11+61 inherited=72 exact roles. Existing native x86_64-unknown-linux-gnu edition2021 lib, all dependencies g1-v defaults off, no new edge/dev/build/proc-macro/external target. Positive private exact logical field mapping, original and target each admitted existing CV1 scalar carrier same edition, no generic format or external destination/import/companion. Independently admitted source/target complete field inventories with exact stable FieldID, scalar descriptor/edition, nullable/optional, comparator, required metadata including presentation scale and original ordinal. Plan validates complete duplicate-free bijection of fields with exact semantic type/metadata support, scope and descriptor identities, explicit target projection order maps same stable IDs and retains original ordinals. No inferred mapping by display or value equality. Input separately enumerated each source FieldID exactly once with private Absent or Present(canonical complete CV1 scalar frame)—Absent allowed only optional, stays explicit absence metadata (not serialized Null); Null frame only nullable. Decode complete canonical scalar frame via existing strict decoder, verify exact type and metadata, re-encode using owner encoder and compare original exact bytes under same declared canonical type; type/identity and required metadata separately verified, not just byte or numeric agreement. Stage full target-ordered typed transfer list with field IDs, original ordinal, exact byte frame and presence; if any mapping, metadata, extent or exact scalar type unavailable refuse entire stage. Optional unknown companion/lossy formats not admitted; no target row/DDL or public envelope format. Original RequestGrant, measured charged scratch/output, complete enumeration and current scope/stop recheck before whole private output; never connector/writer, original input unchanged. Actual graph/source/runtime NotRun.

Controlling design references: [encoding.md](../../../docs/implementation/crates/encoding.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [decoder.contract.md](decoder.contract.md) · [encoder.contract.md](encoder.contract.md) · [22-lossless-interchange.md](../../../docs/implementation/22-lossless-interchange.md).

**REQ-E39CBB7F9B19EACE0E2A-R196-01.** CV1-MAP-LOCAL1 MUST establish complete exact private field correspondence preserving scalar type, stable identity, presence and required metadata before stage transfer.

**TEST-E39CBB7F9B19EACE0E2A-R196-01 (NotRun; verifies REQ-E39CBB7F9B19EACE0E2A-R196-01).** CM01 source F1 Rational1/3, F2 optional absent, F3 nullable Null, F4 Decimal12.30 scale2; target order [F3,F1,F4,F2] explicit bijection preserves presence/frames/metadata. Missing scale or substitute equal displayed Text refuses entire stage. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-encoding/src/interchange.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): CV1-MAP-LOCAL1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [encoding.md](../../../docs/implementation/crates/encoding.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-E39CBB7F9B19EACE0E2A-R197-01.** Preserve exact approved role crates/samueldb-encoding/src/interchange.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-E39CBB7F9B19EACE0E2A-R197-01 (NotRun; verifies REQ-E39CBB7F9B19EACE0E2A-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-encoding/src/interchange.contract.md membership and scope CV1-MAP-LOCAL1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 222 — Scoped private CV1 map candidate

**REQ-E39CBB7F9B19EACE0E2A-R222-01.** CV1-MAP-LOCAL1 requires independent caller-admitted source and target full inventories under exact owner LayoutIdentity; FieldRole must match its associated layout, and stable IDs plus source ordinal must form a duplicate-free bijection. Type descriptor role/version, optionality, exact comparator and Decimal display scale are separately checked. Display scale is an exact canonical nonnegative Integer frame (no machine integer conversion), absent for non-Decimal. An explicit input Absent is permitted only for optional fields; a Present canonical Null frame is distinct and validated by nullable TypeDescriptor. Reuse the exact typed CV1 decoder and bound provider encoder on original and target descriptor, require exact roundtrip bytes, and retain only a fully staged target-ordered list with borrowed immutable declaration metadata and original charged frames. The owner-supplied checkpoint is required before work, each mapping/field and whole private result; no independent permission or destination-write authority. Every variable allocation uses the original Resource grant; checked release disposes nested buffers before outer stage. No new serialization format, conversion, IO or provider activation.

**TEST-E39CBB7F9B19EACE0E2A-R222-01 (verifies REQ-E39CBB7F9B19EACE0E2A-R222-01).** External synthetic exact native host fixture checks CM01 Rational1/3, optional absent, nullable explicit Null and Decimal12.30 with canonical scale 2; actual target reordered, final cancellation and missing scale, swapped same-name type, malformed frame and nonoptional absence refuse with exact held settlement. Integration evidence separately recorded. Local source and verification candidate only; wider interoperability, hosted CI, provider and runtime release remain NotRun.

R222 cooperative checkpoints occur at each individual inspected declaration and duplicate comparison in both inventories/input, every ordinal mapping and searched input position, before allocation, between source and target codec operations and before releasing the complete private stage. Constant-size inspection/lookup work and both variable scale extents are charged; existing decoder/encoder account exact scalar framing and arithmetic.
