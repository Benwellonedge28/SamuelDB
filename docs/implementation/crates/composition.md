---
document_id: "SDB-DOC-7DA5B367130E0FDBA05D"
title: "Implementation contract: samueldb-composition"
document_type: "crate-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-assessed"
component: "composition"
contract_level: 2
design_path: "docs/implementation/crates/composition.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "hierarchy"
dependencies: ["core","config","registry","platform","storage-api","index-api","security","resource","error"]
dependency_status: "candidate ceiling; exact activated edges, kinds and features require review"
requirement_ids: ["REQ-7DA5B367130E0FDBA05D-R153-01","REQ-7DA5B367130E0FDBA05D-R153-02"]
test_ids: ["TEST-7DA5B367130E0FDBA05D-R153-01","TEST-7DA5B367130E0FDBA05D-R153-02"]
referenced_requirement_ids: ["F01","F02","F03","F20","F55"]
prior_document_sha256: "3cb19703082ede8d83eadc1d71199e53ec7ba60e680f02c1f8339663c1dabe89"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "3cf80d7bf8aef1e9c0082d140028b503013d9204fbbe1fb66ad93e7f1b5274a0"
coverage_review: {"role":"crate-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-7DA5B367130E0FDBA05D-R153-01","test":"TEST-7DA5B367130E0FDBA05D-R153-01","status":"NotRun"},{"requirement":"REQ-7DA5B367130E0FDBA05D-R153-02","test":"TEST-7DA5B367130E0FDBA05D-R153-02","status":"NotRun"}]
---

# Implementation contract: samueldb-composition

**Revision 050:** [Scoped design refinement](../342-r050-deployment-profile-transitions.md); this takes precedence for its named first profiles only.

**Revision 016 proposal.** Gate G1 for synthetic volatile construction; G2+ durable/remote profiles only under their own provider and recovery gates. No source shipped. This factors reusable wiring out of hosts; it introduces no second capability registry, transaction coordinator or engine lifecycle owner.

## Inputs, outputs and ownership

**Export surfaces:** ProfileRequest, BoundProviderSet, AssemblyPlan, ReadinessEvidence, AssembledEngine.
**Allowed direct internal dependencies:** [core](core.md), [config](config.md), [registry](registry.md), [platform](platform.md), [storage-api](storage-api.md), [index-api](index-api.md), [security](security.md), [resource](resource.md), [error](error.md).
**Feature work:** [F01](../features/F01.md), [F02](../features/F02.md), [F03](../features/F03.md), [F20](../features/F20.md), [F55](../features/F55.md). Consumer role for provider qualification and security; does not alter those features’ authorities.

A host supplies typed provider handles, qualified capability evidence, an engine factory implementing the core port, required/optional capabilities and scoped access/budget. Freeze a consistent effective config/registry epoch pair before negotiation. Validate evidence/profile/scope and dependency group closure, then issue a plan that contains opaque handles and sanitized effective capability decisions. Deterministic selection is by registry priority and unique provider identity; if registry cannot select a unique matching provider, return AmbiguousProvider rather than depend on discovery order. A plan cannot be reused across scopes or epochs. Reject stale plan before construction; release reservations and provisional handles on cancellation/refusal.

Construction consumes the plan once. Platform and provider truth remains with their own ports. Bind policy and budgets before allowing handle use. For volatile profile only record volatile readiness; for durable opening, the injected engine must return matching recovery-ready evidence and current exclusive writer proof where writes are requested. A server may start an administrative health surface earlier but must not accept ordinary requests. Lost proof fences future admission; a commit in flight resolves through transaction authority, not a composition retry. No profile change silently reuses previous proof: drain and re-negotiate through core lifecycle.

## Boundary and acceptance

No concrete provider dependency; no catalog edits, crypto, listener, direct filesystem handling or post-commit effect dispatch. The existing server keeps its listener/session and server-specific assembly responsibilities; core remains the façade and lifecycle authority. An embedding application or host executable is the root of concrete provider selection. Require cases for missing durable barrier, wrong StoreID evidence, mixed epoch, duplicate candidates, cancel during open, and remote readiness before recovery. Demonstrate embedded and server wiring give the same fail-closed result for equivalent scoped requests before adopting the optional server edge. See the [file overlay](../81-workspace-expansion-overlay.md) and [Safe Rust gate](../52-safe-rust-and-contract-governance.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Scope | L17: Boundary and acceptance | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L17: Boundary and acceptance | Review section |
| Requirements | L13: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L19: literal candidate | Review context |
| Invariants | L15: literal candidate | Review context |
| Architecture | L1: Implementation contract: samueldb-composition | Review section |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L10: literal candidate | Review context |
| Data model | L13: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L13: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L15: literal candidate | Review context |
| Integration | L11: literal candidate | Review context |
| Concurrency | L15: literal candidate | Review context |
| Scalability | L13: literal candidate | Review context |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L13: literal candidate | Review context |
| Resource safety | L10: literal candidate | Review context |
| Security | L10: literal candidate | Review context |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L10: literal candidate | Review context |
| Reliability | L15: literal candidate | Review context |
| Recovery | L15: literal candidate | Review context |
| Persistence | L10: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L13: literal candidate | Review context |
| Extensibility | L11: literal candidate | Review context |
| Configuration | L10: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Interoperability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compliance | L15: literal candidate | Review context |
| Testing | L17: Boundary and acceptance | Review section |
| Implementation plan | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | L17: Boundary and acceptance | Review section |
| Traceability | L13: literal candidate | Review context |
| Design decisions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Risks | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Open issues | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| References | L10: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

Declared candidate dependency ceiling: `core`, `config`, `registry`, `platform`, `storage-api`, `index-api`, `security`, `resource`, `error`. An active edge needs exact target/feature/kind approval; an allowance is not activation.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L8–17, Inputs, outputs and ownership; L10: **Export surfaces:** ProfileRequest, BoundProviderSet, AssemblyPlan, ReadinessEvidence, AssembledEngine. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L8–17, Inputs, outputs and ownership; L10: **Export surfaces:** ProfileRequest, BoundProviderSet, AssemblyPlan, ReadinessEvidence, AssembledEngine. | Review applicability and completeness |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | L18–22, Boundary and acceptance; L20: No concrete provider dependency; no catalog edits, crypto, listener, direct filesystem handling or post-commit effect dispatch. The existing server keeps its listener/session and server-specific assembly responsibilities; core remains the façade and lifecycle authority. An embedding application or host executable is the root of concrete provider selection. Require cases for missing durable barrier, wrong StoreID evidence, mixed epoch, duplicate candidates, cancel during open, and remote readines […] | Review applicability and completeness |

Open evidence-location review: requirements, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Host supplies exact typed handles and coherent config/registry selection plus core factory -> inert assembly and qualified readiness observation.

Controlling and related design paths: [lib.contract.md](../../../crates/samueldb-composition/src/lib.contract.md) · [Cargo.toml.contract.md](../../../crates/samueldb-composition/Cargo.toml.contract.md) · [readiness.contract.md](../../../crates/samueldb-composition/src/readiness.contract.md).

### Normative behaviour and paired acceptance

**REQ-7DA5B367130E0FDBA05D-R153-01.** The crate MUST preserve coherent same-generation roles from plan to construction; platform qualification and core activation remain separately evidenced.

**TEST-7DA5B367130E0FDBA05D-R153-01 (NotRun; verifies REQ-7DA5B367130E0FDBA05D-R153-01).** NotRun: Stage a plan at config 21 and registry 12 then change config only before construction; refuse mixed tuple despite unchanged selected provider.

**REQ-7DA5B367130E0FDBA05D-R153-02.** The crate MUST use identical fail-closed assembly semantics for equivalent embedded/server scoped requests without taking listener authority.

**TEST-7DA5B367130E0FDBA05D-R153-02 (NotRun; verifies REQ-7DA5B367130E0FDBA05D-R153-02).** NotRun: Present both hosts a required missing durability barrier and matching provider dossier; both deny ordinary assembly; listener readiness does not imply storage readiness.

### Applicability and remaining decisions

Reusable wiring owner, not concrete host selection, storage, crypto or server listener.

**Open before D4:** Embedded/server parity, runtime proof, approved feature activation remain pending.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
