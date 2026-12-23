---
document_id: "SDB-DOC-EAD2A9C44A2EBF5EF3BB"
title: "Rust contract: crates/samueldb-cluster/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cluster/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-cluster/src/lib.contract.md"
implementation_path: "crates/samueldb-cluster/src/lib.rs"
parent_contract: "docs/implementation/crates/cluster.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-EAD2A9C44A2EBF5EF3BB-813FFB0E44","REQ-EAD2A9C44A2EBF5EF3BB-6D2BA34116","REQ-EAD2A9C44A2EBF5EF3BB-R154-01","REQ-EAD2A9C44A2EBF5EF3BB-R154-02","REQ-EAD2A9C44A2EBF5EF3BB-R193-01","REQ-EAD2A9C44A2EBF5EF3BB-R195-01","REQ-EAD2A9C44A2EBF5EF3BB-R196-01","REQ-EAD2A9C44A2EBF5EF3BB-R196-02"]
test_ids: ["TEST-EAD2A9C44A2EBF5EF3BB-A2E94225D0","TEST-EAD2A9C44A2EBF5EF3BB-55116AEEF9","TEST-EAD2A9C44A2EBF5EF3BB-83E15902D6","TEST-EAD2A9C44A2EBF5EF3BB-R154-01","TEST-EAD2A9C44A2EBF5EF3BB-R154-02","TEST-EAD2A9C44A2EBF5EF3BB-R193-01","TEST-EAD2A9C44A2EBF5EF3BB-R195-01","TEST-EAD2A9C44A2EBF5EF3BB-R196-01","TEST-EAD2A9C44A2EBF5EF3BB-R196-02"]
referenced_requirement_ids: ["F29","F30","F32"]
prior_document_sha256: "4a160f12341c116c64042b7c9f0cd329c13af66f0094da7f31e9d75587005d2d"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "9145f2ff0fe0abe4aabd9d421a5399e2051fb0e2f23d66445b934f332de2221f"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-EAD2A9C44A2EBF5EF3BB-813FFB0E44","REQ-EAD2A9C44A2EBF5EF3BB-6D2BA34116"],"dependency":["TEST-EAD2A9C44A2EBF5EF3BB-83E15902D6"],"verification":["TEST-EAD2A9C44A2EBF5EF3BB-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-EAD2A9C44A2EBF5EF3BB-R154-01","test":"TEST-EAD2A9C44A2EBF5EF3BB-R154-01","status":"NotRun"},{"requirement":"REQ-EAD2A9C44A2EBF5EF3BB-R154-02","test":"TEST-EAD2A9C44A2EBF5EF3BB-R154-02","status":"NotRun"},{"requirement":"REQ-EAD2A9C44A2EBF5EF3BB-R193-01","test":"TEST-EAD2A9C44A2EBF5EF3BB-R193-01","status":"NotRun"},{"requirement":"REQ-EAD2A9C44A2EBF5EF3BB-R195-01","test":"TEST-EAD2A9C44A2EBF5EF3BB-R195-01","status":"NotRun"},{"requirement":"REQ-EAD2A9C44A2EBF5EF3BB-R196-01","test":"TEST-EAD2A9C44A2EBF5EF3BB-R196-01","status":"NotRun"},{"requirement":"REQ-EAD2A9C44A2EBF5EF3BB-R196-02","test":"TEST-EAD2A9C44A2EBF5EF3BB-R196-02","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact opaque Rust types and feature/authority closure remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
r196_review: {"disposition":"New verification-only source attachment proposal; separate approval pending","remaining_gate":"Explicit test source attachment approval; actual graph and test evidence NotRun."}
approved_design_scopes: ["JOINT-COUNT0: D4 scoped; runtime NotRun","PLACE-FIX0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cluster/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cluster/src/lib.rs` · **Owner:** [cluster authority](../../../docs/implementation/crates/cluster.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../../docs/implementation/features/F29.md), [F30](../../../docs/implementation/features/F30.md), [F32](../../../docs/implementation/features/F32.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the cluster boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for cluster; bind declared sibling modules (discovery, health, membership, node, placement, rebalancing, topology), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact ownership through movement and replication (R081)

Report observed topology, pending plan and committed authority as separate types. The public façade may request inspection or hand off a proposal, not treat a discovery callback as membership activation. A provider compiled without qualified membership cannot return a voting handle.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#topology). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

OpenClusterInspection takes explicit qualified cluster support, scoped operator context and selected topology snapshot. Return vetted immutable observations, keeping discovered peers, committed members and pending placement proposals in distinct variants. There is no topology service startup on import. Fixture same display label for pending and admitted nodes returns differentiated evidence without treating the pending node as a voter or exposing a new leader handle.

## Paired interface R093 · P02

[Integration rule P02](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#p02) · [Counterpart](../../../crates/samueldb-cluster/src/membership.contract.md).

P02 consumer boundary for cluster/src/membership: expose GroupId, NodeDescriptor, MembershipConfig and PeerIdentity without letting raw descriptor creation imply trusted membership. Admit only the generation and role actually proven under the named configuration transition; keep discovery and placement proposals separate. Drain temporary connection or negotiation credits on refusal. Fixture known authorized learner may be represented as learner but cannot gain voter capability from caught-up state alone.

## Implementation acceptance R097-STORAGE-03

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate PUBLIC-DESCRIPTOR-NOT-MEMBERSHIP: as public caller construct or decode a plausible NodeDescriptor and proposed MembershipConfig; neither public projection qualifies a trusted member handle. Verified current identity and applicable committed configuration produce the expected scoped façade evidence while raw descriptors remain inspectable. Failed qualification unwinds only its candidate connection leases, and must not displace an existing committed membership.

## End-to-end schedule R102-T03-1

[Implementation schedule T03](../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#t03) · [Step 2](../../../crates/samueldb-replication/src/lib.contract.md#end-to-end-schedule-r102-t03-2) · [Step 3](../../../crates/samueldb-distributed/src/lib.contract.md#end-to-end-schedule-r102-t03-3). Documentary acceptance only; not executed.

T03 · Step 1 of 3. In an explicitly qualified distributed fixture freeze committed roster for group G at generation 4. Discovery of reachable peer B in group H is not membership, so a request using B in G returns no qualifying handle. Control B authenticated for exact current G may supply scoped evidence, not election authority.

## Implementation sign-off evidence R107

[Evidence review and implementation order](../../../docs/implementation/438-r107-complete-signoff-evidence-register.md#implementation-order). Design only; NotRun.

For R102-T03 collect the actual authenticated group lookup and committed roster fingerprint for G at generation 4. The negative presents a live H endpoint with a similarly named role. Independently count admitted handles and downstream request starts for G; other scope or stale topology must not get a trusted handle. Positive G lookup provides eligible scope only, never leadership proof.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Start with authenticated group lookup and the membership owner's committed roster fingerprint at the exact generation. Issue a scoped group handle to distributed coordination only after checking requested group and node incarnation against that roster. A different group's live endpoint or stale topology stops delegation; an eligible handle alone is not leadership.

## Failure decisions R116

[Failure decisions and implementation gate](../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

An authenticated matching incarnation and currently committed roster can yield only its documented scoped handle or group view. A different group's member, discovery-only endpoint or outdated view must be refused at the façade before a trusted handle, copy or vote becomes possible. Close only attempt-private discovery resources and rebind against authoritative current membership; no direct transport shortcut repairs missing proof.

## Master clause reconciliation R120 M18-006

[Pinned master clause M18-006](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L961-L961) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m18-006). Reviewed-partial; design only, runtime NotRun.

In a separately qualified multi-region deployment resolve group and committed topology before cross-region work and apply authorized residency at each owner. Region reachability or an endpoint label is insufficient proof of role; incomplete scope prevents dispatch without weakening consistency or opening an alternative region. Local and regional fixtures remain separate qualification.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Only a later scoped cluster deployment qualifies this facade. Verify committed group/incarnation, nominated capability and actual role admission against a reachable peer of another group. No handle may be reused under visually matching topology. Keep dispatch disabled until actual ownership—not health or name parity—is independently observed.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Export existing bounded node/topology/health interfaces under the documented core/platform/protocol/security/resource/error allowlist. Do not add replica, distributed or concrete storage dependencies to decide consensus or publication from the facade. Qualified hints are not votes, routable owners or committed epoch; unknown authority refuses without a trusted group handle.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Present a committed roster for group G at generation 4 and an individually live node from H with identical display labels. Positive scoped G lookup may return an eligible handle, not leadership; the injected H claim yields no handle or work start for G. Keep actual committed membership, scoped lookup result and delegation counters, not a topology-description screenshot.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L85: Dependency and authority boundary R130 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L61: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L89: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R116 | Review section |
| Serialization | L47: literal candidate | Review context |
| Compatibility | L79: Release qualification relevance R125 | Review section |
| Observability | L55: Implementation sign-off evidence R107 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-EAD2A9C44A2EBF5EF3BB-813FFB0E44 | 12 | requirement_group |
| REQ-EAD2A9C44A2EBF5EF3BB-6D2BA34116 | 17 | requirement_group |
| TEST-EAD2A9C44A2EBF5EF3BB-A2E94225D0 | 22 | evidence_group |
| TEST-EAD2A9C44A2EBF5EF3BB-55116AEEF9 | 55 | evidence_group |
| TEST-EAD2A9C44A2EBF5EF3BB-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cluster.md](../../../docs/implementation/crates/cluster.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R088; L36: OpenClusterInspection takes explicit qualified cluster support, scoped operator context and selected topology snapshot. Return vetted immutable observations, keeping discovered peers, committed members and pending placement proposals in distinct variants. There is no topology service startup on import. Fixture same display label for pending and admitted nodes returns differentiated evidence without treating the pending node as a voter or exposing a new leader handle. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for cluster; bind declared sibling modules (discovery, health, membership, node, placement, rebalancing, topology), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-EAD2A9C44A2EBF5EF3BB-813FFB0E44, REQ-EAD2A9C44A2EBF5EF3BB-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Export existing bounded node/topology/health interfaces under the documented core/platform/protocol/security/resource/error allowlist. Do not add replica, distributed or concrete storage dependencies to decide consensus or publication from the facade. Qualified hints are not votes, routable owners or committed epoch; unknown authority refuses without a trusted group handle.; existing IDs TEST-EAD2A9C44A2EBF5EF3BB-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R116; L72: An authenticated matching incarnation and currently committed roster can yield only its documented scoped handle or group view. A different group's member, discovery-only endpoint or outdated view must be refused at the façade before a trusted handle, copy or vote becomes possible. Close only attempt-private discovery resources and rebind against authoritative current membership; no direct transport shortcut repairs missing proof. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Present a committed roster for group G at generation 4 and an individually live node from H with identical display labels. Positive scoped G lookup may return an eligible handle, not leadership; the injected H claim yields no handle or work start for G. Keep actual committed membership, scoped lookup result and delegation counters, not a topology-description screenshot.; existing IDs TEST-EAD2A9C44A2EBF5EF3BB-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-EAD2A9C44A2EBF5EF3BB-813FFB0E44, REQ-EAD2A9C44A2EBF5EF3BB-6D2BA34116 and existing verification identifiers TEST-EAD2A9C44A2EBF5EF3BB-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Side-effect-free declared cluster membership and topology façade.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [cluster.md](../../../docs/implementation/crates/cluster.md) · [membership.contract.md](membership.contract.md) · [node.contract.md](node.contract.md).

### Normative behaviour and paired acceptance

**REQ-EAD2A9C44A2EBF5EF3BB-R154-01.** Import MUST NOT grant membership or start discovery.

**TEST-EAD2A9C44A2EBF5EF3BB-R154-01 (NotRun; verifies REQ-EAD2A9C44A2EBF5EF3BB-R154-01).** NotRun — Compile minimal cluster façade with no registered peer; import performs no network call or vote.

**REQ-EAD2A9C44A2EBF5EF3BB-R154-02.** Façade MUST keep durable replication transitions outside cluster ownership.

**TEST-EAD2A9C44A2EBF5EF3BB-R154-02 (NotRun; verifies REQ-EAD2A9C44A2EBF5EF3BB-R154-02).** NotRun — Attempt to use membership handle alone to produce log-persist ACK; no such authority.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Public cluster façade returns advisory descriptors, committed membership views and placement proposals as distinct families. Raw discovered peers cannot be converted into vote-capable peers; topology staging has no side effects until membership and distributed decisions qualify separately.

Readiness: targeted design refinement only. Exact opaque Rust types and feature/authority closure remain open. No activation or implementation conformance is claimed.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [216-p023-prepared-membership-takeover.md](../../../docs/implementation/216-p023-prepared-membership-takeover.md).

**REQ-EAD2A9C44A2EBF5EF3BB-R193-01.** Cluster export boundary MUST forbid constructing voting/current-writer capability from descriptors or staging proposals.

**TEST-EAD2A9C44A2EBF5EF3BB-R193-01 (NotRun; verifies REQ-EAD2A9C44A2EBF5EF3BB-R193-01).** Supply discovered node descriptor and valid placement plan but no committed membership evidence. Facade offers no voting or writer path; unsupported profile dispatches no factory.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact opaque Rust types and feature/authority closure remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Expose only the pure joint-count and fixture topology/identity comparison results; no live voter grant or membership mutation.

Scoped only to JOINT-COUNT0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Expose pure placement candidate count/ordinal, descriptor/health observations and rebalance advisory transition; no binding, placement authority or topology mutation.

Scoped only to PLACE-FIX0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [216-p023-prepared-membership-takeover.md](../../../docs/implementation/216-p023-prepared-membership-takeover.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [376-r056-follower-depth-contract.md](../../../docs/implementation/376-r056-follower-depth-contract.md) · [276-p029-geo-placement-enforcement.md](../../../docs/implementation/276-p029-geo-placement-enforcement.md) · [334-r049-replication-recovery-evidence.md](../../../docs/implementation/334-r049-replication-recovery-evidence.md).

**REQ-EAD2A9C44A2EBF5EF3BB-R195-01.** Fixture facade MUST not treat arithmetic quorum result as authenticated consensus. Additionally: Placement facade MUST not issue real copies or roles from fixture eligibility.

**TEST-EAD2A9C44A2EBF5EF3BB-R195-01 (NotRun; verifies REQ-EAD2A9C44A2EBF5EF3BB-R195-01).** JC-01 both=true cannot construct actual vote or publish topology. Additionally: PF0-01 proposed A,C remains proposal.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun. Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cluster/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): JOINT-COUNT0; PLACE-FIX0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-EAD2A9C44A2EBF5EF3BB-R196-01.** Preserve exact approved role crates/samueldb-cluster/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-EAD2A9C44A2EBF5EF3BB-R196-01 (NotRun; verifies REQ-EAD2A9C44A2EBF5EF3BB-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cluster/src/lib.contract.md membership and scope JOINT-COUNT0; PLACE-FIX0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

New private unit fixture source attachment proposal, existing approved library/application semantic profiles remain unchanged. Only selected exact feature plus cfg(test) may attach the named existing repository path as a private child of this existing leaf; actual path-resolution must be independently observed during future authorized compilation. Existing inline fixtures preserved; no ordinary module or public re-export; no separate Cargo integration target, dependency or source relocation. joint-count0-reference -> tests/fault/network_partition.rs (relative ../../../tests/fault/network_partition.rs).

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [network_partition.contract.md](../../../tests/fault/network_partition.contract.md).

**REQ-EAD2A9C44A2EBF5EF3BB-R196-02.** crates/samueldb-cluster/src/lib.contract.md test graph MUST include only the explicitly named private verification child for its selected exact profile, not ordinary build or additional source role.

**TEST-EAD2A9C44A2EBF5EF3BB-R196-02 (NotRun; verifies REQ-EAD2A9C44A2EBF5EF3BB-R196-02).** NotRun: separately inspect this leaf source graph under normal and selected unit compilation; exact private paths tests/fault/network_partition.contract.md appear only in matching approved test selector; an accidental normal path or duplicate target is a failed graph admission.

**Design handoff disposition:** New verification-only source attachment proposal; separate approval pending.

**Remaining gate:** Explicit test source attachment approval; actual graph and test evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered Cluster reference

**REQ-EAD2A9C44A2EBF5EF3BB-R234-01.** Independent default-off selected Cluster pure reference cells, union refusal, no live membership/placement authority. Exact Resource/Error graph only. Checked Resource work and stop before observations, no allocation or actual authority.

**TEST-EAD2A9C44A2EBF5EF3BB-R234-01 (NotRun in design; verifies REQ-EAD2A9C44A2EBF5EF3BB-R234-01).** Selected isolated fixture positive and negative work/identity controls; actual local execution evidence separately recorded. No hosted/runtime/consensus qualification.


## Revision 237 — Selected local implementation evidence

Under exact joint-count0-reference test-only compilation attach existing registered ../../../tests/fault/network_partition.rs; no ordinary source or dependency change. Actual 3 selected tests and strict Clippy pass.
