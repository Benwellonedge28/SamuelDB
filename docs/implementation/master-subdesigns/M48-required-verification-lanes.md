---
document_id: "SDB-DOC-00FBEB319DD140AEAA2C"
title: "Required verification lanes and reproducibility contract"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/master-subdesigns/M48-required-verification-lanes"
contract_level: 1
design_path: "docs/implementation/master-subdesigns/M48-required-verification-lanes.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F56"]
prior_document_sha256: "af099d90eb3be36fdd513b3e3eebd80a7f0ea97a6d32ec884d355de177a4d478"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "8e2e8f8313c1ef0837da6e5dc059bd883aba5191e1a8c8ab22769de6f4bd7a4e"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Required verification lanes and reproducibility contract

**Revision 047:** [Scoped design refinement](../319-r047-formal-evidence-binding.md); this takes precedence for its named first profiles only.

**Design only.** Reconciles umbrella M48/M49 command and CI constraints with [engineering gates](../../design/20-engineering-and-dependencies.md), [compatibility evidence](../features/F56.md), [release checks](../../design/39-release-readiness-traceability.md) and the binding [Safe Rust policy](../52-safe-rust-and-contract-governance.md). The checked repository has no implementation workspace to compile. Commands are future verification labels, not executed or evidence of availability. No new source paths are proposed.

| Lane | Named check and acceptance |
|---|---|
| Format | cargo fmt --all -- --check; reject differences instead of rewriting reviewed sources. |
| Compile | cargo check --workspace --all-targets followed by each supported architecture, feature and target combination; host default is insufficient. |
| Unit, integration and release | cargo test --workspace --all-targets and cargo test --workspace --all-targets --release, distinct debug/release and runtime profiles, named oracle outputs and skips. |
| Lint | cargo clippy --workspace --all-targets -- -D warnings; inherit forbid-unsafe and check actual expanded/generated Rust, build/link inputs, test/build/dev dependencies and optional targets for qualified profiles. |
| Dependency evidence | Pin reviewed tools/versions (baseline cargo audit and cargo deny check), inspect resolved graph (cargo tree --workspace plus target/profile variants), verify advisory coverage and freshness. Missing qualification is blocked/unreviewed, not pass. |
| Fuzz and compatibility | Bounded reproducible fuzz smoke via approved safe harnesses; no unsafe/native engine dependency added for testing. Replay seeds across old/new codec, wire, storage, binding and restore fixtures; qualify each lane separately. |
| Docs and packaging | Validate public API docs, digest-pinned examples and exact source companion coverage. Verify expected artifact manifest, SBOM, provenance, signer trust and offline scope; docs success cannot qualify runtime. |

Start only after approved implementation targets, independently verified pinned compiler/lock and qualified dependency graph exist. Edition 2021 and a Rust 1.97-or-later compiler target are proposals until verified; no toolchain availability or dependency safety claimed here. Record commands, env/lock/target digests, trust inputs, test seeds, result, evidence and reviewed exceptions. Unknown dependency or generated source blocks. Report unattempted verification explicitly. Never manufacture an empty CI workflow or qualify a target through forbidden native/unsafe code.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scope | L17: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L17: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L5: literal candidate | Review context |
| Invariants | L17: literal candidate | Review context |
| Architecture | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L5: literal candidate | Review context |
| Data model | L17: literal candidate | Review context |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L17: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L1: Required verification lanes and reproducibility contract | Review section |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L5: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Reliability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Persistence | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L5: literal candidate | Review context |
| Extensibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Configuration | L5: literal candidate | Review context |
| Observability | L5: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L5: literal candidate | Review context |
| Testing | L1: Required verification lanes and reproducibility contract | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L17: literal candidate | Review context |
| Traceability | L5: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | L17: literal candidate | Review context |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L5: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L2–20, Required verification lanes and reproducibility contract; L6: **Design only.** Reconciles umbrella M48/M49 command and CI constraints with [engineering gates](../../design/20-engineering-and-dependencies.md), [compatibility evidence](../features/F56.md), [release checks](../../design/39-release-readiness-traceability.md) and the binding [Safe Rust policy](../52-safe-rust-and-contract-governance.md). The checked repository has no implementation workspace to compile. Commands are future verification labels, not executed or evidence of availability. No new so […] | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
