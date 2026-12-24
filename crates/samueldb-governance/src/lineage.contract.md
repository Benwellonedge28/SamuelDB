---
document_id: "SDB-DOC-036AE82D7A28EC582175"
title: "Rust contract: crates/samueldb-governance/src/lineage.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 9
package_revision: 234
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-governance/src/lineage.rs"
contract_level: 4
design_path: "crates/samueldb-governance/src/lineage.contract.md"
implementation_path: "crates/samueldb-governance/src/lineage.rs"
parent_contract: "docs/implementation/crates/governance.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-036AE82D7A28EC582175-9E73E878F3","REQ-036AE82D7A28EC582175-53D0C7ED15","REQ-036AE82D7A28EC582175-R153-01","REQ-036AE82D7A28EC582175-R153-02","REQ-036AE82D7A28EC582175-R162-01","REQ-036AE82D7A28EC582175-R173-01","REQ-036AE82D7A28EC582175-R193-01","REQ-036AE82D7A28EC582175-R195-01","REQ-036AE82D7A28EC582175-R196-01","REQ-036AE82D7A28EC582175-R234-01"]
test_ids: ["TEST-036AE82D7A28EC582175-2B1D6194EB","TEST-036AE82D7A28EC582175-DC9504B2F7","TEST-036AE82D7A28EC582175-E7C1DD2897","TEST-036AE82D7A28EC582175-R153-01","TEST-036AE82D7A28EC582175-R153-02","TEST-036AE82D7A28EC582175-R162-01","TEST-036AE82D7A28EC582175-R173-01","TEST-036AE82D7A28EC582175-R193-01","TEST-036AE82D7A28EC582175-R195-01","TEST-036AE82D7A28EC582175-R196-01","TEST-036AE82D7A28EC582175-R234-01"]
referenced_requirement_ids: ["F28","F51","F70","F71","P047","P099"]
prior_document_sha256: "54c4fc0b91e16952d4733c9d9e27209a745541a306ce7f81847305201d15fb2e"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "62b239708602d9ca112fe5ff6acc852af4f21a8f52a8d00e1309c2d88261dd62"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-036AE82D7A28EC582175-9E73E878F3","REQ-036AE82D7A28EC582175-53D0C7ED15"],"dependency":["TEST-036AE82D7A28EC582175-E7C1DD2897"],"verification":["TEST-036AE82D7A28EC582175-E7C1DD2897"]}}
paired_requirement_tests: [{"requirement":"REQ-036AE82D7A28EC582175-R153-01","test":"TEST-036AE82D7A28EC582175-R153-01","status":"NotRun"},{"requirement":"REQ-036AE82D7A28EC582175-R153-02","test":"TEST-036AE82D7A28EC582175-R153-02","status":"NotRun"},{"requirement":"REQ-036AE82D7A28EC582175-R162-01","test":"TEST-036AE82D7A28EC582175-R162-01","status":"NotRun"},{"requirement":"REQ-036AE82D7A28EC582175-R173-01","test":"TEST-036AE82D7A28EC582175-R173-01","status":"NotRun"},{"requirement":"REQ-036AE82D7A28EC582175-R193-01","test":"TEST-036AE82D7A28EC582175-R193-01","status":"NotRun"},{"requirement":"REQ-036AE82D7A28EC582175-R195-01","test":"TEST-036AE82D7A28EC582175-R195-01","status":"NotRun"},{"requirement":"REQ-036AE82D7A28EC582175-R196-01","test":"TEST-036AE82D7A28EC582175-R196-01","status":"NotRun"},{"requirement":"REQ-036AE82D7A28EC582175-R234-01","test":"TEST-036AE82D7A28EC582175-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact occurrence/edge and authenticated pagination representations, source-cut proof."}
r195_review: {"disposition":"GOV0-EVIDENCE scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
approved_design_scopes: ["GOV0-EVIDENCE: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-governance/src/lineage.rs

**Revision 045 P047:** [Candidate refinement](../../../docs/implementation/285-p047-logical-erasure-evidence.md). Existing authority remains controlling.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-governance/src/lineage.rs` · **Owner:** [governance authority](../../../docs/implementation/crates/governance.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F28](../../../docs/implementation/features/F28.md), [F51](../../../docs/implementation/features/F51.md), [F70](../../../docs/implementation/features/F70.md), [F71](../../../docs/implementation/features/F71.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Covered immutable origin IDs, versioned transforms and actor/app scope → typed lineage graph and authorized traversal receipt

This file operates inside the governance boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind each edge to source/target revision and approved operation receipt, honor access at all vertices and redact unknown/hidden predecessors; lineage tracks evidence, does not authorize replay or assert causality without proof.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
LineageUnavailable; ScopeDenied; ProvenanceUnverified.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Two versions of same logical source distinguish predecessor edges; hidden predecessor leaks no count/identity, and missing producer receipt is marked unknown.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Current governance at restore publication (R067)

Verify exact source-member/version to immutable target locator mapping and explicit omissions or rebuilt dependencies against sealed inventory. Unclassified derivatives are not eligible for query, indexing, CDC or export. A matching artifact digest alone does not establish complete lineage or visibility.

## Redacted signed evidence without private linkage (R077)

Any bridge from opaque projection receipt to private evidence is sealed and separately reauthorized under current audience and scope permissions. Possession is not permission; foreign or inaccessible references cannot reveal evidence existence. Private audit proof is not replaced by public projection proof.

## Derived export custody and destination proof (R078)

Bind exported rows to immutable source and review revision plus inherited custody class privately. Only authorized projection references reach recipient; unnecessary or forbidden original IDs and locators must not backdoor the derivative boundary.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M04-002](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m04-002), [M06-013](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m06-013), [M57-016](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-016), [M57-048](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m57-048).

Record source and derivation identities as scoped logical provenance, not provider path strings. Two independent model adapters may cite the same authorized record without duplicating storage ownership or conflating source and derived rights. Matching output bytes under different policy lineage do not make a derived export interchangeable.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#governance). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**WalkScopedLineage(origin identity, immutable graph cut, disclosure scope, visited-node budget) → governed traversal result or explicit incomplete/refusal.** Verify visibility before following an edge into an externally observable output. Traversal budget reaching zero while a permitted frontier remains cannot label the result complete, and hidden parents produce no leaked count unless approved.

## Paired interface R091 · K09

[Integration rule K09](../../../docs/implementation/422-r091-paired-failure-and-release-review.md#k09) · [Counterpart](../../../crates/samueldb-governance/src/provenance.contract.md).

**K09 consumer ← Governance Provenance (crates/samueldb-governance/src/provenance.rs).** Traverse only OriginFacts supported by visible scope and pinned graph cut; unverified source assertion cannot prove verified lineage completeness. Budget exhaustion closes traversal pins and yields incomplete/refusal without exposing hidden edge counts.

## Implementation acceptance R095-OPS-16

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**OPS-B16.** Authorized lineage traversal first fixture visits two nodes with frontier exhausted at its declared cut. In second, same work allowance leaves a required reachable vertex unvisited; return incomplete/refusal rather than a two-node complete path. Count no hidden vertices in the public report and release graph/snapshot pins.

## End-to-end schedule R099-O03-2

[Implementation schedule O03](../../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#o03) · [Step 1](../../../crates/samueldb-governance/src/provenance.contract.md#end-to-end-schedule-r099-o03-1) · [Step 3](../../../crates/samueldb-governance/src/evidence_scope.contract.md#end-to-end-schedule-r099-o03-3). Documentary acceptance only; not executed.

**O03 · Follow authorized graph.** Traverse pinned cut using only matching scoped provenance evidence. Positive branch finishes two permitted edges before quota exhaustion. Variant includes an unresolved provenance edge: emit approved incomplete status instead of counting or authenticating the hidden segment. Release graph pins.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

**Lineage coverage sign-off.** Capture exact traversal cut, authorized frontier and observed edge witness from engine; compare independently to finite fixture graph. Drop a permitted required witness to force explicit incomplete/refusal even when visible prefix looks valid; hidden edges never enter disclosed count unless approved. Verify release of graph pins and no mutation.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

**Build handoff:** Bind immutable origin and transform provenance at pinned graph cut; check security scope and traversal budget before visiting/publishing. Return only governed visible lineage and qualified completeness evidence to the query consumer. Missing required evidence or exhaustion stops exact closure, not hidden-edge leakage or summary fabrication; release graph leases independently.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Missing evidence before a traversal prevents exact lineage admission; release graph-cut handles. If budget or provenance falls short after partial visit, report only qualified incomplete/refusal without hidden-node count and retire pins. Any retry must explicitly choose a compatible authorized cut and allowance; do not continue at latest or manufacture full coverage from the visible prefix.

## Master clause reconciliation R117 M21-003

[Pinned master clause M21-003](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L1082-L1082) · [Reconciliation register](../../../docs/implementation/448-r117-pinned-master-clause-reconciliation.md#m21-003). Reviewed-partial; design only, runtime NotRun.

A lineage traversal shall distinguish an explicitly requested bounded depth from a planner/resource cap on a request for closure. The former can complete for that depth on its authorized cut; the latter returns incomplete/refusal if a permitted frontier still needs exploration. Bind edge revision and source cut to the returned evidence; graph cycles cannot justify emitting duplicate facts or leaking hidden frontier sizes.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** Governed historical/derivative lineage over retained immutable cuts is optional, not proven by volatile snapshot acceptance. Need actual source provenance, visible edge scope and closure-or-incomplete fixtures at the admitted cut. Missing dependencies disables exact closure without exposing hidden edges/counts; requalify separately on provenance scheme, source generation and publication policy.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency guard:** Treat lineage edges as scoped immutable facts supplied through allowed core/types/security seams, not direct model/query/storage dependency to enumerate hidden graph or force traversal. Unproved origin/cut or insufficient visibility means explicitly incomplete/refused, and lineage inspection never mints relation authority or a new witnessed effect.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

**Lineage worksheet.** At pinned authorized cut, independent finite graph oracle has two visible edges and exhausted frontier. Positive scoped traversal confirms complete permitted shape. Omit mandatory provenance or exhaust work before second visible edge in separate controls; return incomplete/refusal, not prefix closure or hidden counts. Record immutable cut, proof gaps and private pin release.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-MED-016 · GovernedLineageEdge](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-med-016)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L9: Inputs, outputs and ownership | Review section |
| Ownership | L9: Inputs, outputs and ownership | Review section |
| Does not own | L101: Dependency and authority boundary R128 | Review section |
| Requirements | L14: Behavior and invariants | Review section |
| Invariants | L14: Behavior and invariants | Review section |
| Dependencies | L77: Build prerequisites and handoff R111 | Review section |
| Data model | L10: literal candidate | Review context |
| Interfaces | L9: Inputs, outputs and ownership | Review section |
| Behaviour | L14: Behavior and invariants | Review section |
| Integration | L47: Implementation handoff R086 | Review section |
| Concurrency | L12: literal candidate | Review context |
| Scalability | L51: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L19: Failure and safety | Review section |
| Security | L19: Failure and safety | Review section |
| Errors | L19: Failure and safety | Review section |
| Recovery | L83: Failure decisions R113 | Review section |
| Serialization | L115: literal candidate | Review context |
| Compatibility | L95: Release qualification relevance R125 | Review section |
| Observability | L33: Redacted signed evidence without private linkage (R077) | Review section |
| Testing | L24: Observable acceptance | Review section |
| Acceptance criteria | L24: Observable acceptance | Review section |
| Traceability | L41: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-036AE82D7A28EC582175-9E73E878F3 | 14 | requirement_group |
| REQ-036AE82D7A28EC582175-53D0C7ED15 | 19 | requirement_group |
| TEST-036AE82D7A28EC582175-2B1D6194EB | 24 | evidence_group |
| TEST-036AE82D7A28EC582175-DC9504B2F7 | 71 | evidence_group |
| TEST-036AE82D7A28EC582175-E7C1DD2897 | 107 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/governance.md](../../../docs/implementation/crates/governance.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L48–53, Implementation handoff R086; L52: **WalkScopedLineage(origin identity, immutable graph cut, disclosure scope, visited-node budget) → governed traversal result or explicit incomplete/refusal.** Verify visibility before following an edge into an externally observable output. Traversal budget reaching zero while a permitted frontier remains cannot label the result complete, and hidden parents produce no leaked count unless approved. | Review applicability and completeness |
| Required behaviour | L15–19, Behavior and invariants; L16: Bind each edge to source/target revision and approved operation receipt, honor access at all vertices and redact unknown/hidden predecessors; lineage tracks evidence, does not authorize replay or assert causality without proof.; existing IDs REQ-036AE82D7A28EC582175-9E73E878F3, REQ-036AE82D7A28EC582175-53D0C7ED15 | Review applicability and completeness |
| Ownership/dependency | L102–107, Dependency and authority boundary R128; L106: **Dependency guard:** Treat lineage edges as scoped immutable facts supplied through allowed core/types/security seams, not direct model/query/storage dependency to enumerate hidden graph or force traversal. Unproved origin/cut or insufficient visibility means explicitly incomplete/refused, and lineage inspection never mints relation authority or a new witnessed effect.; existing IDs TEST-036AE82D7A28EC582175-E7C1DD2897 | Review applicability and completeness |
| Failure/recovery | L84–89, Failure decisions R113; L88: **Failure decisions:** Missing evidence before a traversal prevents exact lineage admission; release graph-cut handles. If budget or provenance falls short after partial visit, report only qualified incomplete/refusal without hidden-node count and retire pins. Any retry must explicitly choose a compatible authorized cut and allowance; do not continue at latest or manufacture full coverage from the visible prefix. | Review applicability and completeness |
| Acceptance evidence | L108–113, Implementation evidence packet R133; L112: **Lineage worksheet.** At pinned authorized cut, independent finite graph oracle has two visible edges and exhausted frontier. Positive scoped traversal confirms complete permitted shape. Omit mandatory provenance or exhaust work before second visible edge in separate controls; return incomplete/refusal, not prefix closure or hidden counts. Record immutable cut, proof gaps and private pin release.; existing IDs TEST-036AE82D7A28EC582175-E7C1DD2897 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-036AE82D7A28EC582175-9E73E878F3, REQ-036AE82D7A28EC582175-53D0C7ED15 and existing verification identifiers TEST-036AE82D7A28EC582175-E7C1DD2897 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

WalkScopedLineage consumes immutable graph cut, authorized origin, disclosure scope and bounded node budget.

Controlling and related design paths: [provenance.contract.md](provenance.contract.md) · [evidence_scope.contract.md](evidence_scope.contract.md).

### Normative behaviour and paired acceptance

**REQ-036AE82D7A28EC582175-R153-01.** Exhausted traversal budget with visible frontier MUST return incomplete rather than complete result.

**TEST-036AE82D7A28EC582175-R153-01 (NotRun; verifies REQ-036AE82D7A28EC582175-R153-01).** NotRun: Create visible chain A→B→C with budget two visited nodes; assert incomplete, not closed ancestry.

**REQ-036AE82D7A28EC582175-R153-02.** Hidden lineage parents MUST NOT appear as counts or identifiers without separate scope approval.

**TEST-036AE82D7A28EC582175-R153-02 (NotRun; verifies REQ-036AE82D7A28EC582175-R153-02).** NotRun: Compare two authorized descendants differing only in number of hidden ancestors; assert allowed projection cannot disclose count, identity or direction of hidden edges.

### Applicability and remaining decisions

Traversal evidence is scoped and does not own transformation execution.

**Open before D4:** Actual graph cut consistency and pagination representation need validation.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Rev162 synthetic B1-ID1/H1-ID1 inspection only. Lineage MUST bind result to original StoreID, selected logical cut, H, allocation digest and last included physical coordinate without implying that the original writer or epoch is renewed. No existing profile bytes, runtime selection or public format freeze change.

Controlling design references: [79-d1c-restore-and-promotion.md](../../../docs/implementation/79-d1c-restore-and-promotion.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md) · [409-r067-restore-governance-barrier.md](../../../docs/implementation/409-r067-restore-governance-barrier.md).

**REQ-036AE82D7A28EC582175-R162-01.** Lineage MUST bind result to original StoreID, selected logical cut, H, allocation digest and last included physical coordinate without implying that the original writer or epoch is renewed.

**TEST-036AE82D7A28EC582175-R162-01 (NotRun; verifies REQ-036AE82D7A28EC582175-R162-01).** Two results share logical cut and StoreID; one includes reserve 02 and the other does not. Distinguish their read-only evidence without creating either writer.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 173 — Portable archive structural verification

AP1 structural candidate only. Existing typed D1C, B1/H1, protected custody and independent logical mapping profiles remain unchanged and separately qualified. No new format, implementation edge, or crypto operation.

Controlling design references: [25-independent-archive-reader.md](../../../docs/implementation/25-independent-archive-reader.md) · [coverage.contract.md](../../samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [evidence_scope.contract.md](evidence_scope.contract.md).

**REQ-036AE82D7A28EC582175-R173-01.** MUST distinguish independently proven original logical cut and mappings from AP1 transport structure. Omissions cannot be treated as zero records or source absence; a projected archive proves no broader lineage or destination activation.

**TEST-036AE82D7A28EC582175-R173-01 (NotRun; verifies REQ-036AE82D7A28EC582175-R173-01).** NotRun: Transport lists all projected objects for one region; required logical relation/source contract omits details for other region. Outward report does not certify unrestricted lineage, zero hidden records, or writer release.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Keep each lineage occurrence bound to exact source object, version, cut and declared transformation identity. Preserve multiple occurrences with equal output digest as distinct unless an authoritative mapping proves identity; omit unverified origins rather than create invented links.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [evidence_scope.contract.md](evidence_scope.contract.md) · [provenance.contract.md](provenance.contract.md).

**REQ-036AE82D7A28EC582175-R193-01.** Lineage traversal cannot deduplicate different origins by content hash.

**TEST-036AE82D7A28EC582175-R193-01 (NotRun; verifies REQ-036AE82D7A28EC582175-R193-01).** Two same-byte artifacts derive from sources A and B; authorized view for A shows only A lineage. A private combined view preserves both distinct edges rather than one inferred origin.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact occurrence/edge and authenticated pagination representations, source-cut proof..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### GOV0-EVIDENCE selected local contract

Own closed direct lineage occurrence inventory for exact cut. Input complete flag and borrowed edges (origin:u64, transform:u64, occurrence:u64, basis). Precharge checked n+n*(n-1)/2 visits, validate all bases then compare every unordered pair by occurrence ID; duplicate occurrence ⇒ DuplicateOccurrence, never deduplicate by matching source or result. Count distinct edges with checked u64, no graph recursion or public traversal; complete flag false ⇒ partial known count and completeness false, not source absence.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [15-adaptive-governance-and-integrity.md](../../../docs/implementation/15-adaptive-governance-and-integrity.md) · [284-p046-retention-and-hold.md](../../../docs/implementation/284-p046-retention-and-hold.md) · [276-p029-geo-placement-enforcement.md](../../../docs/implementation/276-p029-geo-placement-enforcement.md) · [309-governance-publication-fence-reconciliation.md](../../../docs/implementation/309-governance-publication-fence-reconciliation.md) · [classification.contract.md](classification.contract.md) · [evidence_scope.contract.md](evidence_scope.contract.md) · [provenance.contract.md](provenance.contract.md) · [quality.contract.md](quality.contract.md) · [residency.contract.md](residency.contract.md) · [retention.contract.md](retention.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-036AE82D7A28EC582175-R195-01.** Count MUST represent observed distinct occurrences, not equal transform collapse, and require external closure for completeness.

**TEST-036AE82D7A28EC582175-R195-01 (NotRun; verifies REQ-036AE82D7A28EC582175-R195-01).** Edges (A=1,T=9,O=10),(B=2,T=9,O=11) ⇒ count 2; duplicate O=10 rejects. Complete false retains observed count but no closed-lineage claim. One-short work allowance refuses prior to reads.

**Design handoff disposition:** GOV0-EVIDENCE scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-governance/src/lineage.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): GOV0-EVIDENCE. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [governance.md](../../../docs/implementation/crates/governance.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-036AE82D7A28EC582175-R196-01.** Preserve exact approved role crates/samueldb-governance/src/lineage.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-036AE82D7A28EC582175-R196-01 (NotRun; verifies REQ-036AE82D7A28EC582175-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-governance/src/lineage.contract.md membership and scope GOV0-EVIDENCE with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 234 — Direct distinct occurrence counting

**REQ-036AE82D7A28EC582175-R234-01.** Precharge checked n plus all unordered pair comparisons before reading edges; validate all bases before duplicate occurrence check. Return observed count and external completeness separately. No dedup by transform or graph traversal.

**TEST-036AE82D7A28EC582175-R234-01 (NotRun; verifies REQ-036AE82D7A28EC582175-R234-01).** Two distinct same-transform occurrences count2, duplicate rejects, insufficient work refuses unchanged before scan.

Source candidate and selected local test evidence are distinct from production qualification. Prior body is preserved; no root Cargo/lock or existing Security selector activation in this overlay.
