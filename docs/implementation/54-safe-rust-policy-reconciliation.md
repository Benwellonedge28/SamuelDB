---
document_id: "SDB-DOC-8D6DA4D44179F79F88FD"
title: "Safe Rust policy reconciliation of earlier revisions"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/54-safe-rust-policy-reconciliation"
contract_level: 3
design_path: "docs/implementation/54-safe-rust-policy-reconciliation.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F22","F24","F50","F54","F56","F63","F79","F81","F82"]
prior_document_sha256: "543c123dad6c37eec2ed1348ec02722e3d433a3ace0ff0bccf459ceb8655ac81"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1760b93b5d5e638d0db57c4825eacad5d9b75000d554a233370acde4a456bd62"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Safe Rust policy reconciliation of earlier revisions

The [normative policy](52-safe-rust-and-contract-governance.md) controls every source/profile. Some earlier candidate passages are historical and have a current directive at the top of their documents. No exception for third-party unsafe/native linkage inside a qualified project profile. C interoperability means wire only. When compliance cannot be proved, mark feature unsupported.

| Document | Superseded or ambiguous idea | Current decision |
|---|---|---|
| [19-implementation-decisions](19-implementation-decisions.md) | Optional isolated backends can ship after unsafe or transitive FFI review. | Remove the exception. First-party modules and every dependency of a selected release profile must be Safe Rust; disable features that cannot meet the evidence gate. |
| [12-interfaces-extensions](../design/12-interfaces-extensions.md) | Roadmap promises a stable C ABI and separately reviewed unavoidable FFI or OS shim. | C compatibility means versioned network or local IPC wire only. No native linkage, raw pointers, native allocator boundary or internal FFI exemption. |
| [10-wire-sdk-and-studio](10-wire-sdk-and-studio.md) | C ABI promises opaque native handles, caller allocators and optional reviewed FFI shim. | Use the same versioned exact typed wire/IPC surface as other clients; server issues logical session tokens and owns lifecycle. Never ship a native ABI or FFI bridge. |
| [F54](features/F54.md) | Native ABI descriptor, buffer/free contracts and language wrappers remain explicitly allowed outside embedded core. | Replace native ABI with public wire conformance and external-language process clients; exact numeric representation and cancel/retry preserved. No native bridge in SamuelDB. |
| [F81](features/F81.md) | Generated release docs include C allocation/free and unwind compatibility tests. | Document C-compatible wire-only frame schema, scoped session tokens and exact-value/cancel tests; reference tool remains Safe Rust, no native wrapper release. |
| [46-developer-contracts-and-doc-generation](46-developer-contracts-and-doc-generation.md) | C ABI release expects native handles, allocator/free and unwind behavior. | Generate C-readable wire protocol docs and typed examples, not linkable ABI, native callbacks or generated FFI. Test process-boundary compatibility. |
| [FEATURE-REGISTER](FEATURE-REGISTER.md) | F54 title, description and acceptance point at C ABI; F79 can appear to promise mapped providers without a source-safety gate. | Retitle F54 C-compatible wire and non-Rust interoperability; make F79 mapping/persistence capability conditional on Safe Rust evidence, with explicit Unsupported. |
| [README](features/README.md) | F54 and F79 directory entries carry old native ABI and unconditional mapped capability descriptions. | List C-compatible wire only and evidence-gated storage/media optionality so users cannot read the old promise as active. |
| [48-user-capability-coverage-audit](48-user-capability-coverage-audit.md) | Checklist 8.01's designed C API can be read as native ABI through revision links; 7.07 maps to shims. | Keep checklist stable but qualify C via wire-only and alternate memory providers as unavailable unless Safe Rust and durability qualify. |
| [50-detailed-checklist-traceability](50-detailed-checklist-traceability.md) | Historical C API/provider mappings link to permissive F54/F79 wording. | Make active traceability explicitly use wire-only and safe buffered I/O; note candidate mapped/PMEM capability is not promised. |
| [17-hardware-and-deployment-automation](17-hardware-and-deployment-automation.md) | Isolated FFI/shims are admitted if reviewed. | Use safe approved host APIs and bounded read/write I/O only. No first-party unsafe/FFI fallback; unsupported device/OS capability remains unavailable. |
| [14-storage-provider-qualification](14-storage-provider-qualification.md) | Memory-map/PMEM table tolerates separately reviewed host shim and warns only against hiding unsafe in core. | Use qualified standard safe buffered read/write/sync interfaces; disable mapping, direct PMEM or OS feature whenever a Safe Rust implementation is unavailable. |
| [44-memory-and-storage-media](44-memory-and-storage-media.md) | Mapped writes and PMEM may qualify with reviewed host-specific shim or unsafe dependency. | Use owned bounded buffers and staged publication for active safe profile. No internal unsafe shim; optional hardware remains unsupported without end-to-end Safe Rust and physical persistence proof. |
| [F79](features/F79.md) | Qualified read-only and writable maps proposed, with explicit safe host API or isolated reviewed shim. | Offer owned bounded buffers/positional I/O and authorized spill now; no mapping shim, direct device flush or permissive fallback; keep optional media disabled if either source-safety or durability proof is missing. |
| [F50](features/F50.md) | Accepts separately reviewed unsafe/FFI host and accelerator shims on some builds. | Use Safe Rust CPU reference, audited dependency/target graph and only separately qualified wire-connected optional device service when authorized. No embedded unsafe/FFI; report unavailable. |
| [07-deployment-platform](../design/07-deployment-platform.md) | Optional acceleration, memory mapping and PMEM are presented as qualify-by-media alone. | Treat all as unavailable unless Safe Rust provider qualification and semantics/durability evidence pass; default CPU and safe bounded I/O. |
| [04-formats-storage](../design/04-formats-storage.md) | Mapping and PMEM require durability proof but no safe implementation restriction. | Make mapped media optional and gated on both Safe Rust and actual qualified flush/ordering; standard safe buffered/positional I/O remains baseline. |
| [29-storage-tiers-and-large-values](../design/29-storage-tiers-and-large-values.md) | Persistent-memory/mmap provider eligibility discussed as separate media durability proof only. | Require Safe Rust provenance & transitive build gating as well as media proof before advertising; disable when unsupported. |
| [18-coverage-and-open-decisions](../design/18-coverage-and-open-decisions.md) | Leaving unavoidable FFI in isolated opt-in package is listed as open decision. | Close as explicitly prohibited, including optional/development/test features; record absence as unsupported and use qualified safe or wire-only substitute. |
| [16-roadmap-compatibility](../design/16-roadmap-compatibility.md) | G0 FFI review wording could approve FFI exceptions; G6 accelerator does not inherit explicit source gate. | Freeze no-FFI policy at G0; validate every admitted target/dependency/build path before claiming later feature qualification. |
| [20-engineering-and-dependencies](../design/20-engineering-and-dependencies.md) | Safety policy applies only to core public crates and permits adapter/dependency exceptions and permitted-unsafe CI surface. | Fail closed across workspace, build scripts, generated code, macros, native linking, normal/dev/build dependencies and every qualified target/feature combination; no exception or baseline allowlist that admits unsafe. |
| [15-quality-release](../design/15-quality-release.md) | Dependency admission merely reviews unsafe/FFI footprint instead of treating it as disqualifying. | Record absence across effective release/test/build closure; reject unsafe/FFI or unknown/unverified scope, gate on validated manifests and artifact evidence. |
| [DEPENDENCY_POLICY](../../security/DEPENDENCY_POLICY.md) | Review unsafe/FFI surface and isolate unavoidable platform shims. | Reject unsafe/FFI/shims and transitive native libraries regardless of isolation; standard safe platform API is a distinct trust boundary, not custom shim approval. |
| [47-security-assurance-and-foundation-gates](47-security-assurance-and-foundation-gates.md) | Extension defense allows isolated unsafe host shims as a release control. | Use verified Safe Rust host, signed policy manifests and denied native extensions; absence of qualifying runtime disables feature, sandbox alone grants no exception. |
| [F82](features/F82.md) | Provenance enumerates reviewed unsafe/FFI edges as acceptable release evidence. | Provenance and fail-closed admission cover build/dev/target/generated/tooling/macro/link/optional dependency paths; verified absence of unsafe and FFI required, not a reviewed exception. |
| [F56](features/F56.md) | Evidence schema 'declared exceptions' and lock/provenance matrix do not explicitly exclude safety exceptions or track macro/build expansion. | Limit exceptions to documented non-safety policy only; capture target/features, source/expanded-code and build/proc-macro/native linker inventories, fail closed on unknown closure. |
| [09-security-and-crypto-profile](09-security-and-crypto-profile.md) | Vetting cipher/provider and key custody does not preclude unsafe or FFI crypto/TLS backends. | Require independently reviewed Safe Rust-only cryptographic/TLS dependency path for enabled profile; disable if no qualified provider, never downgrade transport/storage security. |
| [F24](features/F24.md) | G3 native TLS selection validates profile without excluding unsafe or foreign provider paths. | Require independently qualified Safe Rust transport and crypto closure; TLS profile unavailable if absent, never fall back silently to plaintext. |
| [F22](features/F22.md) | P1 vetted crypto/custodian does not explicitly exclude unsafe/FFI provider implementations. | Admission requires qualified Safe Rust crypto path separately from custodian and algorithm qualification. If unavailable P1 refuses protected open/write; no insecure fallback. |
| [F63](features/F63.md) | Alternate accelerators and sandbox may be qualified only for exact semantics/trust without explicit host source policy. | Require Safe Rust runtime and trusted dependency/build evidence, or keep feature disabled; separately approved wire-only external service cannot load/link in-process native code. |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L3: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L1: Safe Rust policy reconciliation of earlier revisions | Review section |
| Errors | L3: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L3: literal candidate | Review context |
| Compatibility | L3: literal candidate | Review context |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L3: literal candidate | Review context |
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
