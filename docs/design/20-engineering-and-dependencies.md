---
document_id: "SDB-DOC-DB7861E6B512F5F0AE73"
title: "Engineering conventions, dependency candidates and CI gates"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/design/20-engineering-and-dependencies"
contract_level: 1
design_path: "docs/design/20-engineering-and-dependencies.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "0f8b4b9015bcd9847770ec3bdb9dd763cca1af9b74d8c8537595d6773225ffe3"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "165f20de86552f2281d4d3258d3592ce801c22489bb35839198a2c167c2e4cda"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Engineering conventions, dependency candidates and CI gates

> **Revision 009 — [Safe Rust only](../implementation/52-safe-rust-and-contract-governance.md).** Fail closed across workspace, build scripts, generated code, macros, native linking, normal/dev/build dependencies and every qualified target/feature combination; no exception or baseline allowlist that admits unsafe.

**Status: proposed.** This is a design-only workspace plan. Library names below are illustrative candidates to review, not installed dependencies, selected versions or support claims.

| Surface | Candidate approach | Procurement/review gate |
|---|---|---|
| Numeric reference | Compare Rust bigint/rational candidates against an independent arbitrary-precision oracle; native numeric contract owns semantics. | Check resource hooks, determinism, unsafe footprint, exact conversions and test independence; no hidden C dependency in default core. |
| Async/network | Blocking minimal embedded path; optional feature-activated async runtime in transports and service hosts. | Measure cancellation, memory and fairness. Core must not require one networking runtime. |
| Codec/checksums | Owned canonical codec with frozen vectors, a small reviewed checksum implementation and independent cross-target tests. | Secure framing/API review; no generic serializer becomes the durable protocol by accident. |
| Crypto/TLS | Narrow reviewed crypto provider interfaces using vetted implementations and secure entropy. | Review license, maintenance, FIPS/residency needs if advertised, nonce ownership and key custody; no bespoke primitives. |
| Metrics/tracing | Structured and bounded native diagnostics; optional exporters. | Demonstrate privacy/redaction and air-gapped operation, no mandatory cloud collector. |
| Safe Rust | Forbid unsafe code in every first-party Rust target and require compliant dependency closure; no native adapter exception. | Inspect project dependency graphs, build/macro expansion, link inputs and trusted standard platform boundary before qualification. |
| Testing | Property testing, differential oracles, fuzzing, deterministic scheduler and bounded state models outside production graph. | Publish source/profile/seed/setup and separate skip, failure and success. |
 
## Build order
Initialize a native Rust workspace only in future implementation. Freeze authority/dependency edges and explicitly declare target members as each becomes real. Prefer typed contracts, checked conversion, fallible budget-aware allocation patterns and small audited adapters. Add a tested cargo lock/toolchain and reproducibility controls before a support claim. Verify ordinary developer builds do not silently load network, crypto, plugin or GPU surfaces that are disabled in the profile.
 
## CI architecture
Check dependency direction and permitted unsafe surface, formatting/linting, deterministic source and documentation links, unit/property tests, snapshot and golden bytes, dedicated native crash/fault runners, network/cluster schedule tests and restore evidence. Run unknown-format and old-to-new migration matrices. Audit dependency graph and licenses, produce per-artifact SBOM, attest actions/build provenance, pin runner actions/inputs and use scoped signing keys. Release workflow requires immutable artifact/source digest and must report unsupported profiles, skipped checks and published guarantees; never promote from a skipped lane.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L3: literal candidate | Review context |
| Ownership | L18: literal candidate | Review context |
| Does not own | L21: literal candidate | Review context |
| Requirements | L21: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L3: literal candidate | Review context |
| Invariants | L21: literal candidate | Review context |
| Architecture | L20: CI architecture | Review section |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L1: Engineering conventions, dependency candidates and CI gates | Review section |
| Data model | L18: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L18: literal candidate | Review context |
| Scalability | L18: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L21: literal candidate | Review context |
| Resource safety | L18: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L21: literal candidate | Review context |
| Reliability | L21: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L21: literal candidate | Review context |
| Compatibility | L18: literal candidate | Review context |
| Extensibility | L18: literal candidate | Review context |
| Configuration | L18: literal candidate | Review context |
| Observability | L21: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L3: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation plan | L17: Build order | Review section |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L21: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L3: literal candidate | Review context |
| Open issues | L21: literal candidate | Review context |
| References | L3: literal candidate | Review context |
| Revision history | L3: literal candidate | Review context |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, requirements, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
