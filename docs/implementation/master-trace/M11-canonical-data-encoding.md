---
document_id: "SDB-DOC-183A96528F3CC1AD1A02"
title: "§11: Canonical Data Encoding"
document_type: "traceability-record"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-trace/M11-canonical-data-encoding"
contract_level: 5
design_path: "docs/implementation/master-trace/M11-canonical-data-encoding.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "trace to master"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F08","F49","F56"]
prior_document_sha256: "9c23478c42fe6c8ef44d5d854684c83e69a084941aa2326add4078d0ca723cfe"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1330e5583950268ac866bb99817f184c118bb6df7fbb712ba10af7beb383d976"
coverage_review: {"role":"traceability-record","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# §11: Canonical Data Encoding

[Master audit index](../MASTER-DESIGN-TRACE.md) · [pinned master source](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L577-L603). Source excerpts are shortened; read the linked original for exact wording. Coverage describes designs, not implementation or test evidence.

| Clause / original lines | Source clause excerpt | Disposition | Controlling design and rationale |
|---|---|---|---|
| [M11-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L577-L577) | Canonical encoding is a foundational SamuelDB subsystem. | Cross-cutting | [Draft canonical value profile SDB-CV1](../../design/22-canonical-value-profile-draft.md): CV1 is a foundational versioned typed codec, not a second model. |
| [M11-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L579-L579) | It must define: | Cross-cutting | [Draft canonical value profile SDB-CV1](../../design/22-canonical-value-profile-draft.md): CV1 is a foundational versioned typed codec, not a second model. |
| [M11-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L581-L581) | - Type identifiers. | Existing | [Draft canonical value profile SDB-CV1](../../design/22-canonical-value-profile-draft.md): Stable typed identifiers and registered version metadata have explicit wire handling. |
| [M11-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L582-L582) | - Type versions. | Existing | [Draft canonical value profile SDB-CV1](../../design/22-canonical-value-profile-draft.md): Stable typed identifiers and registered version metadata have explicit wire handling. |
| [M11-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L583-L583) | - Field representation. | Existing | [F08: Canonical typed encoding and explicit key comparators](../features/F08.md): Typed field binding preserves canonical presence and exact interpretation. |
| [M11-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L584-L584) | - Numeric representation. | Existing | [Draft canonical value profile SDB-CV1](../../design/22-canonical-value-profile-draft.md): Exact tag registry specifies numeric/composite/null payload and shortest frame lengths. |
| [M11-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L585-L585) | - Composite-value representation. | Existing | [Draft canonical value profile SDB-CV1](../../design/22-canonical-value-profile-draft.md): Exact tag registry specifies numeric/composite/null payload and shortest frame lengths. |
| [M11-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L586-L586) | - Null representation. | Existing | [Draft canonical value profile SDB-CV1](../../design/22-canonical-value-profile-draft.md): Exact tag registry specifies numeric/composite/null payload and shortest frame lengths. |
| [M11-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L587-L587) | - Length encoding. | Existing | [Draft canonical value profile SDB-CV1](../../design/22-canonical-value-profile-draft.md): Exact tag registry specifies numeric/composite/null payload and shortest frame lengths. |
| [M11-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L588-L588) | - Optional compression metadata. | Existing | [F49: Object tiers, compression, deduplication and erasure](../features/F49.md): Optional compression metadata is bounded and scoped in the separately qualified envelope. |
| [M11-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L589-L589) | - Integrity checks. | Existing | [Concrete physical and wire registries](../20-format-and-wire-registries.md): Domain digest and checked frame CRC differ from authentication. |
| [M11-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L590-L590) | - Compatibility information. | Existing | [Format Compatibility](../../storage/FORMAT_COMPATIBILITY.md): Version and unknown required feature compatibility is explicitly assessed. |
| [M11-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L591-L591) | - Unknown-field behavior. | Existing | [F08: Canonical typed encoding and explicit key comparators](../features/F08.md): Reject unknown required tags; opted-in opaque optional transport is precisely scoped. |
| [M11-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L592-L592) | - Forward and backward compatibility rules. | Existing | [F56: Compatibility, CI and evidence register](../features/F56.md): Operational backward/forward checks bind reader/writer/profile revision. |
| [M11-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L594-L594) | The format must be independent of: | Cross-cutting | [F08: Canonical typed encoding and explicit key comparators](../features/F08.md): No native memory layout, pointer, machine/compiler or private implementation dependency. |
| [M11-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L596-L596) | - Rust struct layout. | Cross-cutting | [F08: Canonical typed encoding and explicit key comparators](../features/F08.md): No native memory layout, pointer, machine/compiler or private implementation dependency. |
| [M11-017](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L597-L597) | - Memory addresses. | Cross-cutting | [F08: Canonical typed encoding and explicit key comparators](../features/F08.md): No native memory layout, pointer, machine/compiler or private implementation dependency. |
| [M11-018](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L598-L598) | - Compiler versions. | Cross-cutting | [F08: Canonical typed encoding and explicit key comparators](../features/F08.md): No native memory layout, pointer, machine/compiler or private implementation dependency. |
| [M11-019](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L599-L599) | - Platform endianness. | Cross-cutting | [Concrete physical and wire registries](../20-format-and-wire-registries.md): Explicit format endian rules never inherit ambient machine ordering. |
| [M11-020](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L600-L600) | - CPU architecture. | Cross-cutting | [F08: Canonical typed encoding and explicit key comparators](../features/F08.md): No native memory layout, pointer, machine/compiler or private implementation dependency. |
| [M11-021](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L601-L601) | - Internal implementation details. | Cross-cutting | [F08: Canonical typed encoding and explicit key comparators](../features/F08.md): No native memory layout, pointer, machine/compiler or private implementation dependency. |
| [M11-022](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L603-L603) | Canonical encoding must support deterministic round trips and integrity verification. | Existing | [F08: Canonical typed encoding and explicit key comparators](../features/F08.md): Canonical golden vectors and strict decode establish deterministic round-trip contract. |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This traceability-record is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
