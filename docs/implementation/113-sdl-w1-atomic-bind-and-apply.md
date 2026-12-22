---
document_id: "SDB-DOC-6FB22A9D726AA35ED4E4"
title: "SDL-W1: guarded write evaluation and atomic publication"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/113-sdl-w1-atomic-bind-and-apply"
contract_level: 3
design_path: "docs/implementation/113-sdl-w1-atomic-bind-and-apply.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6FB22A9D726AA35ED4E4-F4ED85D248"]
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "9f1692231d813fe5fda67989208b889d98ba2bdd057a04db65b14408cb96dabb"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "d5d6150b52a9b6fd70b582292f754d6fbc06e6d88ee3e84ab44c3b6bceb00f3d"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-6FB22A9D726AA35ED4E4-F4ED85D248"]}}
---

# SDL-W1: guarded write evaluation and atomic publication

The [native grammar](112-sdl-w1-write-grammar-and-catalog.md) produces unbound write requests. Query/shared binder performs type and authorization checks; catalog owns descriptor validation; transaction owns the only terminal outcome. An exact arithmetic kernel never decides whether an update committed.

| Phase | Must happen | Observable boundary |
|---|---|---|
| Before writer | Parse full request, validate capability/profile, budgets and syntactic form. | No transaction effect, no generated durable success if refused. |
| Stage with writable pin | Take the one writer under D1C/G1-V. Reauthorize fields, guards and descriptor scoped to a single snapshot. Evaluate mutations serially into private overlay and each statement’s assignments simultaneously. | Stage counts and validated proposals are tentative; no rows or catalog updates yet visible to other readers. |
| Freeze | Coalesce by object ID and canonical key; preserve original live row version from base, not staged intermediate versions. INSERT followed by DELETE of an originally absent key has no final effect; checked duplicate INSERT while present fails. If final batch is empty, refuse rather than advance frontier. | Frozen typed effects and expected epoch carry authoritative operation scope. SDL names and source text do not become WAL framing or an execution authority. |
| Apply | Validate plan still pinned to allowed scope, policy, writer proof and catalogue epoch. Check deadline/cancel at the existing decision boundary. Use existing G1-V root switch or D1C typed WAL path. | Success is one complete volatile or durable result; resource or late I/O failure follows existing qualified outcome rules. |
| Discard or resolve | Pre-publication validation/guard/cancel discards every unpublished effect. After any possible durable terminal attempt, use original scoped receipt identity or report unknown; never auto-run new source. | A failure returned for a guard is not a durable-abort receipt unless a durable record exists. A known commit cannot become abort due to cancellation or parser error. |

## Invariants

With exact Decimal source/destination values, a synthetic block can do a guarded debit and a credit in one transaction. Both use explicit exact operands. Caller sets policy such as nonnegative balance or disallowing equal source and destination, or chooses a prepared business workflow. SDL-W1 has no finance assumptions, fees, account semantics or implicit external transfer. A later mutation can target the same row deliberately and sees the block’s staged state; it cannot surprise the original base-version assertion because final effects lower using that recorded base. A row changed and then restored to the same live value can still be an explicit Put per the base profile; only a net insertion/deletion of an originally absent key necessarily cancels. Do not use output counts or row equality as evidence of durability.

Publish catalog+frontier, or all data mutations+frontier, atomically through the existing coordinator. Existing readers continue their pinned snapshot; a newer reader gets all accepted effects or none. When a scope becomes stale after preparation, never rerun or rebind without new explicit authorization; expire the token and release resources. Require entire block reservations and bounded Safe Rust evaluation; no partial publication on decimal budget exhaustion. SDL write grammar disabled leaves SQL0/SQL-J1 read paths untouched.

Reference [G1-V publication](85-g1v-embedded-api-and-snapshots.md), [D1C transaction](72-d1c-transaction-execution.md) and [native commit order](90-d1c-genesis-rotation-and-ack.md).


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | L3: literal candidate | Review context |
| Requirements | L13: Invariants | Review section |
| Invariants | L13: Invariants | Review section |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L15: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L15: literal candidate | Review context |
| Concurrency | L17: literal candidate | Review context |
| Scalability | L17: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L15: literal candidate | Review context |
| Observability | L15: literal candidate | Review context |
| Testing | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L15: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-6FB22A9D726AA35ED4E4-F4ED85D248 | 13 | requirement_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Required behaviour | L14–22, Invariants; L16: With exact Decimal source/destination values, a synthetic block can do a guarded debit and a credit in one transaction. Both use explicit exact operands. Caller sets policy such as nonnegative balance or disallowing equal source and destination, or chooses a prepared business workflow. SDL-W1 has no finance assumptions, fees, account semantics or implicit external transfer. A later mutation can target the same row deliberately and sees the block’s staged state; it cannot surprise the original ba […]; existing IDs REQ-6FB22A9D726AA35ED4E4-F4ED85D248 | Review applicability and completeness |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: interface, dependency, failure, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
