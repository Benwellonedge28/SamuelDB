---
document_id: "SDB-DOC-AF9BCB3AFD953B64D5AB"
title: "SDL-STREAM1 exact change evidence and membership transitions"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/125-sdl-stream1-change-semantics"
contract_level: 3
design_path: "docs/implementation/125-sdl-stream1-change-semantics.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "fcb6968eb2d34dc7712825324859e5578dfa9a04a247a5832a3fd72a6de13011"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "60da709de8d9c4aea8acb57829d89e2972f9e0fb86a71fbe667fcb2bfd968145"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-STREAM1 exact change evidence and membership transitions

**Revision 058:** [Scoped design refinement](391-r058-subscription-depth-contract.md); applies only to the named candidate profiles.

**Design only.** Project committed logical row effects, not WAL frames. The [transaction coordinator](../../crates/samueldb-transaction/src/commit.contract.md) is authoritative for terminal decisions; [CDC](../../crates/samueldb-cdc/src/change_feed.contract.md) verifies and exposes scoped committed effects; SDL evaluates the authorized filter and projection. A file sequence, read of current data, abort receipt, client timeout or in-flight mutation does not prove a change exists.

## Derive eligible changes

1. Use a verified, coherent source lineage and committed transaction batches in logical commit position order; one writer in this first profile. Resolve the exact old live version visible before the transaction and final post-commit row for each affected key. Input records must be same object/tenant/descriptor scope. A real insert/delete sentinel is distinct from Null fields and from missing required image evidence. The preceding MVCC version or an equivalent independently verified typed snapshot evidence must be pinned; if an update/delete lacks required preimage, no guessed event.
2. Coalesce logical mutations to **one original-before/final-after event per canonical key per committed transaction** according to D1C. Intermediate writes and unpublished staged overlays are not visible in CDC. Record checked source order and required coverage; key iteration within a transaction follows D1C deterministic canonical key order for the single admitted object, not host map iteration. Nonmatch does not generate a synthetic abort, row or commit.
3. Evaluate the exact typed WHERE against each authorized present image under the pinned descriptor and parameter scope. Only TRUE is a member; FALSE and UNKNOWN are not. An absent image is nonmember, not a NULL row. NULL in a present row follows SDL-0 three-valued comparison; malformed/damaged data is failure, not a nonmember.
4. Emit transitions below, with operation state and authorized result images. Audit/evidence relating to raw input stays in authorized internal scopes. Split before/after image types from stored row nullability.

| Before membership | After membership | Public event | Images |
|---|---|---|---|
| false | false | none | no projection, heartbeat payload or hidden count |
| false | true | Enter | authorized projected after only |
| true | false | Exit | authorized projected before only |
| true | true | Update | authorized projected before and after, even when projected fields are byte-identical |

Exit means **no longer matches**, not necessarily deleted; Enter can be a new row or an existing row newly matching. Do not add a field that discloses operation class or nonmember image unless a separately authorized profile explicitly supports it. A denied/out-of-scope row is not secretly classified as before=false/after=false if doing so fabricates transitions: compare only the authoritative authorized view, and refuse configurations which cannot safely establish admissible semantics. Data batches include only matched events; no unfiltered row counts, raw WAL positions, hidden keys or old value metadata. Where granted, ordering/evidence handles remain opaque; visibility metadata that can leak unrelated activity needs separate authorization. No claim of side-channel resistance from omitting fields alone.

Each emitted unit is one complete authorized transaction batch of transitions. A failure before the batch is publication-eligible reveals no subset of that batch; previously delivered, authorized batches are not retracted. An empty verified batch advances **internal** scan coverage without emitting a public batch/ack receipt. A schema epoch or current policy change invalidates the lease conservatively in this profile; no producer silently rebinding filters, applying archived policy, or emitting mixed-generation values.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: literal candidate | Review context |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | L21: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L9: literal candidate | Review context |
| Interfaces | L9: literal candidate | Review context |
| Behaviour | L12: literal candidate | Review context |
| Integration | L23: literal candidate | Review context |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L10: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L5: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L9: literal candidate | Review context |
| Observability | L1: SDL-STREAM1 exact change evidence and membership transitions | Review section |
| Testing | L1: SDL-STREAM1 exact change evidence and membership transitions | Review section |
| Acceptance criteria | L1: SDL-STREAM1 exact change evidence and membership transitions | Review section |
| Traceability | L9: literal candidate | Review context |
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
