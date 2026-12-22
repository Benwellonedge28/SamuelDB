---
document_id: "SDB-DOC-D096465A464D9FB83425"
title: "§27: SDKs and Interfaces"
document_type: "traceability-record"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-trace/M27-sdks-and-interfaces"
contract_level: 5
design_path: "docs/implementation/master-trace/M27-sdks-and-interfaces.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "trace to master"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F17","F24","F25","F54","F55","F81"]
prior_document_sha256: "3b2b037549dfa571bcab196024220d8b38e28df10aa9388be17948febfa1a709"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d439081fd4fd3f257f51587e5d4593ec09664f0ae2b6e963c5aed265cc9292d5"
coverage_review: {"role":"traceability-record","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# §27: SDKs and Interfaces

[Master audit index](../MASTER-DESIGN-TRACE.md) · [pinned master source](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1201-L1217). Source excerpts are shortened; read the linked original for exact wording. Coverage describes designs, not implementation or test evidence.

| Clause / original lines | Source clause excerpt | Disposition | Controlling design and rationale |
|---|---|---|---|
| [M27-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1201-L1201) | Planned interfaces: | Cross-cutting | [Developer ecosystem profiles and deterministic documentation generation](../46-developer-contracts-and-doc-generation.md): Grouped interface roadmap has explicit enablement and version fences |
| [M27-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1203-L1203) | - Native Rust SDK. | Existing | [F25: Rust SDK and typed REST adapter](../features/F25.md): Typed native Rust client preserves exact values and scoped outcome lookup |
| [M27-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1204-L1204) | - C ABI. | Superseded | [Safe Rust policy reconciliation of earlier revisions](../54-safe-rust-policy-reconciliation.md): No native C ABI; preserve interoperability through qualified versioned wire only |
| [M27-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1205-L1205) | - Python SDK. | Existing | [F54: C-compatible wire and external language interoperability](../features/F54.md): Python exact integer decimal rational mapping via process boundary, not bundled native shim |
| [M27-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1206-L1206) | - JavaScript SDK. | Existing | [F54: C-compatible wire and external language interoperability](../features/F54.md): JavaScript BigInt/tagged values and scoped wire capability negotiation |
| [M27-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1207-L1207) | - TypeScript SDK. | Existing | [F81: Ecosystem releases and deterministic documentation generation](../features/F81.md): Typed JavaScript/TypeScript manifests and generated compatibility evidence |
| [M27-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1208-L1208) | - Java SDK. | Existing | [F54: C-compatible wire and external language interoperability](../features/F54.md): Java exact number mapping and versioned wire result/receipt contracts |
| [M27-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1209-L1209) | - Go SDK. | Existing | [F54: C-compatible wire and external language interoperability](../features/F54.md): Go exact numeric mapping via public wire, without cgo |
| [M27-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1210-L1210) | - REST API. | Existing | [F25: Rust SDK and typed REST adapter](../features/F25.md): REST remains authenticated adapter with domain outcome independent of HTTP status |
| [M27-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1211-L1211) | - Streaming API. | Existing | [F24: W1 network handshake, TLS and streaming credits](../features/F24.md): W1 scoped stream credit, cancellation and terminal disposition |
| [M27-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1212-L1212) | - SQL interface. | Existing | [F17: SQL binding, exact reference evaluation and optimizer parity](../features/F17.md): SQL parsing, binding and qualified shared logical operators |
| [M27-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1213-L1213) | - CLI. | Existing | [F55: Studio, schema designer, queries and observation](../features/F55.md): CLI uses public authorized typed API with no raw store access |
| [M27-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1215-L1215) | The native Rust API should be developed first. | Cross-cutting | [Implementation order, acceptance IDs and release evidence](../18-conformance-and-implementation-order.md): Qualify native core/SDK first under ordered foundation and interface gates |
| [M27-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1217-L1217) | Other language SDKs should be introduced after stable protocol and API contracts exist. | Cross-cutting | [F81: Ecosystem releases and deterministic documentation generation](../features/F81.md): Later language delivery blocked until wire, typed semantics and evidence stabilize |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This traceability-record is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
