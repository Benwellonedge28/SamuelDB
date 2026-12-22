---
document_id: "SDB-DOC-4361B23AE894EFBA157E"
title: "P052: SDL bounded pure procedure profile"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/207-p052-bounded-sdl-pure-procedures"
contract_level: 3
design_path: "docs/implementation/207-p052-bounded-sdl-pure-procedures.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["F83","P052"]
prior_document_sha256: "25a00b0fd71e7368cd0309c04beafabc6ee9a0c3ddcb751cbd5f0ff38b62a6b8"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "7f123bc866d9c04b0cda62d980eb717e7a9b1871156f8c8e3e916a883a0252ae"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# P052: SDL bounded pure procedure profile

**Design-only F83 over qualified PEX1.** No transactions, DDL, policy expressions, plugins with host rights, background actions or network. Registration is an authorized catalog operation; parsing alone is inert.

```text
procedure = PROCEDURE qualified "(" [formal {"," formal}] ")" RETURNS type
            PURE "{" {LET ident "=" expr ";"} RETURN expr ";" "}" EOF
formal = ident ":" type
```

Use admitted SDL lexical patterns and exact type IDs. The restricted expression surface is typed literals, parameters, lexically earlier local values, admitted field access, registered pure exact operators, conditional and PEX1 bounded fold. A static CALL may refer to a program at one pinned dependency revision; the compiler must inline its pure region into admitted PEX1 graph and prove acyclicity and bound under normalized expansion. No recursive CALL, ambiguous shadowing, dynamic resolution, general loops, nested folds outside PEX1, arbitrary decimals without a declared context or host collection iteration. If exact lowering is unsupported, reject the candidate. Calls do not gain privileges, even when declared by a privileged putative owner.

Registration binds stable IDs, signatures, artifact and dependency digests, numeric context and PEX1 accounting profile; equivalent comment/formatting changes are not operational identity. Acquire current scoped EXECUTE entitlement separately from registration authority. Bind typed caller-authorized data, validate the pinned dependency generation and interpreter grant before entry. Never rebind to latest on changed/unavailable dependency. Explicit per-invocation admission bounds inlined expansion, input/output bytes, limb work, fuel and allocated typed values; no child grant amplification. Cancellation and stale authority before publication discard privately buffered data; always release scoped reservations exactly once. A successful typed return is not a receipt or durable side effect.

Fixtures: exact rational replay across equivalent dependency versions only if explicitly rebound and qualified; deny dependency cycles, stale digest, cross-tenant invocation and ambient effects; bound expansion before execution; cancel after computed value but before publication and observe no emitted result or state change.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | L11: literal candidate | Review context |
| Does not own | L13: literal candidate | Review context |
| Requirements | L11: literal candidate | Review context |
| Invariants | L13: literal candidate | Review context |
| Dependencies | L11: literal candidate | Review context |
| Data model | L6: literal candidate | Review context |
| Interfaces | L13: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | L13: literal candidate | Review context |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L11: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L15: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L11: literal candidate | Review context |
| Recovery | L15: literal candidate | Review context |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L11: literal candidate | Review context |
| Observability | L13: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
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
