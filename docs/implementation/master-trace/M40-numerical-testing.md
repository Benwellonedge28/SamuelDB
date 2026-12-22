---
document_id: "SDB-DOC-D735B6D57F3B90AFB602"
title: "§40: Numerical Testing"
document_type: "traceability-record"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-trace/M40-numerical-testing"
contract_level: 5
design_path: "docs/implementation/master-trace/M40-numerical-testing.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "trace to master"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F02","F05","F06","F07","F08","F44","F56"]
prior_document_sha256: "15e6698386c7f20335d8e14e4ef198c11c5c93acb3bcda64e969c449e5a17700"
source_revision: "Rev145"
coverage_status: "R152 supporting-reference-preserved"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d2c4d8017185645980644aec48955aa9811aefef404efbc35ef8aeecc5dc2f60"
coverage_review: {"role":"traceability-record","source":"Rev151 exact body","disposition":"supporting-reference-preserved","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending"}
---

# §40: Numerical Testing

[Master audit index](../MASTER-DESIGN-TRACE.md) · [pinned master source](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2801-L2818). Source excerpts are shortened; read the linked original for exact wording. Coverage describes designs, not implementation or test evidence.

| Clause / original lines | Source clause excerpt | Disposition | Controlling design and rationale |
|---|---|---|---|
| [M40-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2801-L2801) | Test: | Existing | [F56: Compatibility, CI and evidence register](../features/F56.md): Design/test observables for test: through F56; no proof that tests were run. |
| [M40-002](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2803-L2803) | - Positive and negative values. | Existing | [F05: Canonical arbitrary-width signed integers](../features/F05.md): Design/test observables for positive and negative values through F05; no proof that tests were run. |
| [M40-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2804-L2804) | - Zero. | Existing | [F05: Canonical arbitrary-width signed integers](../features/F05.md): Design/test observables for zero through F05; no proof that tests were run. |
| [M40-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2805-L2805) | - Very large values. | Existing | [F05: Canonical arbitrary-width signed integers](../features/F05.md): Design/test observables for very large values through F05; no proof that tests were run. |
| [M40-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2806-L2806) | - Very small values. | Existing | [F06: Exact decimals, separate scale and explicit rounding](../features/F06.md): Design/test observables for very small values through F06; no proof that tests were run. |
| [M40-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2807-L2807) | - Division. | Existing | [F05: Canonical arbitrary-width signed integers](../features/F05.md): Design/test observables for division through F05; no proof that tests were run. |
| [M40-007](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2808-L2808) | - Remainders. | Existing | [F05: Canonical arbitrary-width signed integers](../features/F05.md): Design/test observables for remainders through F05; no proof that tests were run. |
| [M40-008](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2809-L2809) | - GCD. | Existing | [F07: Reduced rationals and strict typed conversion](../features/F07.md): Design/test observables for gcd through F07; no proof that tests were run. |
| [M40-009](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2810-L2810) | - Rational normalization. | Existing | [F07: Reduced rationals and strict typed conversion](../features/F07.md): Design/test observables for rational normalization through F07; no proof that tests were run. |
| [M40-010](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2811-L2811) | - Decimal scale behavior. | Existing | [F06: Exact decimals, separate scale and explicit rounding](../features/F06.md): Design/test observables for decimal scale behavior through F06; no proof that tests were run. |
| [M40-011](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2812-L2812) | - Floating-point precision. | Existing | [F44: BigFloat, interval and complex numerical contexts](../features/F44.md): Design/test observables for floating-point precision through F44; no proof that tests were run. |
| [M40-012](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2813-L2813) | - Rounding modes. | Existing | [F06: Exact decimals, separate scale and explicit rounding](../features/F06.md): Design/test observables for rounding modes through F06; no proof that tests were run. |
| [M40-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2814-L2814) | - Conversion. | Existing | [F07: Reduced rationals and strict typed conversion](../features/F07.md): Design/test observables for conversion through F07; no proof that tests were run. |
| [M40-014](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2815-L2815) | - Serialization. | Existing | [F08: Canonical typed encoding and explicit key comparators](../features/F08.md): Design/test observables for serialization through F08; no proof that tests were run. |
| [M40-015](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2816-L2816) | - Resource exhaustion. | Existing | [F02: Budgeted admission, accounting and cancellation](../features/F02.md): Design/test observables for resource exhaustion through F02; no proof that tests were run. |
| [M40-016](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L2818-L2818) | Use property-based and differential testing against trusted numerical implementations where appropriate. | Existing | [F56: Compatibility, CI and evidence register](../features/F56.md): Design/test observables for use property-based and differential testing against trusted numerical implementations where appropriate through F56; no proof that tests were run. |


## MSDS migration and readiness

This is a reference, historical trace or engineering guidance record, not an additional implementation authority. Its existing content and boundaries are preserved; do not manufacture component requirements or test obligations merely to fill a template. No implementation maturity is claimed.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This traceability-record is a supporting document, not an independent implementation owner. The original record is retained verbatim; no artificial source target, requirements or acceptance cases are introduced. Its original references were checked against the cumulative archive.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
