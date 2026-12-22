---
document_id: "SDB-DOC-03BCF22FE8439099628D"
title: "Revision 016 workspace expansion overlay"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/81-workspace-expansion-overlay"
contract_level: 3
design_path: "docs/implementation/81-workspace-expansion-overlay.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "3de1ac3524295c23fda2b61c1589e7979cb68b515df8fcc61af2c7f8f7b66034"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "6f5b2624b7f7a4c81496ec334f97fbf448b54fda019d2b4f79c803c1166ec7ab"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Revision 016 workspace expansion overlay

**Revision 048:** [Scoped design refinement](327-r048-workspace-activation-and-authority.md); this takes precedence for its named first profiles only.

**Design only.** The [original path register](PATH-REGISTER.md) remains the historical 902-path baseline. This overlay adds two candidate crates, 16 planned Rust paths and their dedicated Markdown companions, and two planned Cargo manifests. Nothing creates Cargo members or Rust source in this ZIP. The [full architecture tree](../ARCHITECTURE.md) puts the historical blueprint, overlays and supplied Markdown side by side.

| Proposed addition | Why it deserves a separate boundary | What it must not absorb |
|---|---|---|
| [samueldb-composition](crates/composition.md) | Embedding hosts, server startup and controlled admin workloads need the same profile assembly and readiness checks without importing each other. | Core lifecycle authority, transaction decisions, policies, native providers or listener/authentication ownership. |
| [samueldb-archive-format](crates/archive-format.md) | First-party interchange and migration need reusable AP1 parsing, bounded verification and evidence types without depending on an application or database runtime. | Native B1 backup or F1 storage recovery, migration publication, or the independent AP1 reference verifier’s separate decoder. |

## File-level obligations

| Proposed path | Owner | Role and verification entry |
|---|---|---|
| `crates/samueldb-composition/Cargo.toml` | composition | Planned workspace manifest. Only the approved candidate crate edges; explicit qualification features; no native FFI/build shim. |
| `crates/samueldb-archive-format/Cargo.toml` | archive-format | Planned workspace manifest. Only the approved candidate crate edges; explicit qualification features; no native FFI/build shim. |
| `crates/samueldb-composition/src/lib.rs` | composition | ProfileRequest and AssembledEngine façade. [Sibling contract](../../crates/samueldb-composition/src/lib.contract.md). |
| `crates/samueldb-composition/src/builder.rs` | composition | consume AssemblyPlan and injected engine factory. [Sibling contract](../../crates/samueldb-composition/src/builder.contract.md). |
| `crates/samueldb-composition/src/readiness.rs` | composition | verify readiness receipts. [Sibling contract](../../crates/samueldb-composition/src/readiness.contract.md). |
| `crates/samueldb-composition/src/ports/mod.rs` | composition | private port adapter namespace. [Sibling contract](../../crates/samueldb-composition/src/ports/mod.contract.md). |
| `crates/samueldb-composition/src/ports/provider_set.rs` | composition | BoundProviderSet. [Sibling contract](../../crates/samueldb-composition/src/ports/provider_set.contract.md). |
| `crates/samueldb-composition/src/profile/mod.rs` | composition | profile policy facade. [Sibling contract](../../crates/samueldb-composition/src/profile/mod.contract.md). |
| `crates/samueldb-composition/src/profile/negotiation.rs` | composition | plan(ProfileRequest, approved registry snapshot, BoundProviderSet). [Sibling contract](../../crates/samueldb-composition/src/profile/negotiation.contract.md). |
| `crates/samueldb-archive-format/src/lib.rs` | archive-format | ManifestView and ArchiveVerdict façade. [Sibling contract](../../crates/samueldb-archive-format/src/lib.contract.md). |
| `crates/samueldb-archive-format/src/error.rs` | archive-format | scoped sanitized verifier failure. [Sibling contract](../../crates/samueldb-archive-format/src/error.contract.md). |
| `crates/samueldb-archive-format/src/ap1/mod.rs` | archive-format | AP1 operation and result partition. [Sibling contract](../../crates/samueldb-archive-format/src/ap1/mod.contract.md). |
| `crates/samueldb-archive-format/src/ap1/manifest.rs` | archive-format | CV1 bytes to ManifestView. [Sibling contract](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md). |
| `crates/samueldb-archive-format/src/ap1/member.rs` | archive-format | stream one declared MemberSpec. [Sibling contract](../../crates/samueldb-archive-format/src/ap1/member.contract.md). |
| `crates/samueldb-archive-format/src/ap1/verify/mod.rs` | archive-format | verify without importing. [Sibling contract](../../crates/samueldb-archive-format/src/ap1/verify/mod.contract.md). |
| `crates/samueldb-archive-format/src/ap1/verify/coverage.rs` | archive-format | declared cut to CoverageReport. [Sibling contract](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md). |
| `tests/integration/composition_profiles.rs` | testkit | profile boundary schedules. [Sibling contract](../../tests/integration/composition_profiles.contract.md). |
| `tests/integration/archive_format_parity.rs` | testkit | independent AP1 parity harness. [Sibling contract](../../tests/integration/archive_format_parity.contract.md). |

## Adoption order

1. Review compile-time boundaries. The candidate library graph must remain acyclic. No normal runtime edge to testkit. Keep the [Safe Rust policy](52-safe-rust-and-contract-governance.md) and sibling contracts mandatory for all Rust source/build/test targets.
2. Implement only when a profile or first-party caller needs the port. For composition, start with synthetic volatile negotiation and fail closed for unqualified durable providers. For archive-format, qualify the unsigned structural AP1 subset before any trusted-signature/protected claim.
3. When a caller adopts a crate, update that caller’s explicit dependency contract: the server may depend on composition for profile assembly; migration may depend on archive-format for first-party AP1 bytes. No other reverse or transitive edge is granted. Keep the independent verifier app’s reference decode logically independent of production parser and writer; compare via published vectors.
4. Do not promote readiness on a structural match, deadline elapsed, or resource limit conflict. Qualification evidence must be captured independently. This adds workspace structure and feature ownership, not capability IDs or implementation claims.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L37: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L39: literal candidate | Review context |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | L38: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L38: literal candidate | Review context |
| Concurrency | L39: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L40: literal candidate | Review context |
| Security | L37: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L38: literal candidate | Review context |
| Compatibility | L38: literal candidate | Review context |
| Observability | L40: literal candidate | Review context |
| Testing | L37: literal candidate | Review context |
| Acceptance criteria | L38: literal candidate | Review context |
| Traceability | L5: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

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
