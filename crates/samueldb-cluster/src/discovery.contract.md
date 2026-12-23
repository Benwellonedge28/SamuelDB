---
document_id: "SDB-DOC-6A66A5BCE633092D216F"
title: "Rust contract: crates/samueldb-cluster/src/discovery.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 196
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-cluster/src/discovery.rs"
contract_level: 4
design_path: "crates/samueldb-cluster/src/discovery.contract.md"
implementation_path: "crates/samueldb-cluster/src/discovery.rs"
parent_contract: "docs/implementation/crates/cluster.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6A66A5BCE633092D216F-813FFB0E44","REQ-6A66A5BCE633092D216F-6D2BA34116","REQ-6A66A5BCE633092D216F-R154-01","REQ-6A66A5BCE633092D216F-R154-02","REQ-6A66A5BCE633092D216F-R193-01","REQ-6A66A5BCE633092D216F-R195-01","REQ-6A66A5BCE633092D216F-R196-01"]
test_ids: ["TEST-6A66A5BCE633092D216F-A2E94225D0","TEST-6A66A5BCE633092D216F-E3641F06A0","TEST-6A66A5BCE633092D216F-83E15902D6","TEST-6A66A5BCE633092D216F-R154-01","TEST-6A66A5BCE633092D216F-R154-02","TEST-6A66A5BCE633092D216F-R193-01","TEST-6A66A5BCE633092D216F-R195-01","TEST-6A66A5BCE633092D216F-R196-01"]
referenced_requirement_ids: ["F29","F30","F32"]
prior_document_sha256: "168aad08d7c38cdfca90f380b9c2901fd53add4b073c685b7a5c424ada9f649a"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "fd917baa923f7ecbbfa3f184f1685effb9ed14331275fd7b3e12b8ccae2e2b4e"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-6A66A5BCE633092D216F-813FFB0E44","REQ-6A66A5BCE633092D216F-6D2BA34116"],"dependency":["TEST-6A66A5BCE633092D216F-83E15902D6"],"verification":["TEST-6A66A5BCE633092D216F-83E15902D6"]}}
paired_requirement_tests: [{"requirement":"REQ-6A66A5BCE633092D216F-R154-01","test":"TEST-6A66A5BCE633092D216F-R154-01","status":"NotRun"},{"requirement":"REQ-6A66A5BCE633092D216F-R154-02","test":"TEST-6A66A5BCE633092D216F-R154-02","status":"NotRun"},{"requirement":"REQ-6A66A5BCE633092D216F-R193-01","test":"TEST-6A66A5BCE633092D216F-R193-01","status":"NotRun"},{"requirement":"REQ-6A66A5BCE633092D216F-R195-01","test":"TEST-6A66A5BCE633092D216F-R195-01","status":"NotRun"},{"requirement":"REQ-6A66A5BCE633092D216F-R196-01","test":"TEST-6A66A5BCE633092D216F-R196-01","status":"NotRun"}]
r193_review: {"disposition":"Refined; outside approved D4 scopes; NotRun","remaining_gate":"Exact discovery provider and authenticated node enrollment interface remain open."}
r195_review: {"disposition":"Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit","remaining_gate":"Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun."}
approved_design_scopes: ["PLACE-FIX0: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cluster/src/discovery.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cluster/src/discovery.rs` · **Owner:** [cluster authority](../../../docs/implementation/crates/cluster.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F29](../../../docs/implementation/features/F29.md), [F30](../../../docs/implementation/features/F30.md), [F32](../../../docs/implementation/features/F32.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Bounded discovery observations and approved node registry → candidate endpoints with trust status.

This file operates inside the cluster boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Treat observations as hints, verify scoped identity and incarnation, and separate approval from voting membership.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
UntrustedPeer reports no credentials or effective membership and grants zero election authority.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Feed discovery an unknown endpoint advertising an eligible group and verify it gets no voting privileges or trusted handle.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Reconfiguration identity and vote qualification (R078)

Discovery candidates have zero quorum weight. Rediscovery under same hostname and transport identity requires current scoped membership and process proof before accepting acknowledgments; a retired member cannot meet voter/matcher thresholds.

## Implementation handoff R086

[Build order and qualification evidence](../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#distributed). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input bounded authenticated or unauthenticated discovery observations with source classification; output candidate addresses for qualified handshake, never member status. Rate and scope candidates before dialing, reject unsolicited claims outside configured trust, expire only discovery observations and release connection credits after drain. A discovered peer advertising a familiar logical node ID obtains no current incarnation or vote.

## Paired interface R092 · R09

[Integration rule R09](../../../docs/implementation/423-r092-paired-admission-and-retirement-review.md#r09) · [Counterpart](../../../crates/samueldb-cluster/src/node.contract.md).

R09 producer for cluster/src/node: provide bounded inert observation with address, verified provenance where available and observation generation. Report stale/unverified independently, never grant votes or placement. Fixture observed address reused by a different peer cannot serve as proof of original incarnation.

## Implementation acceptance R097-STORAGE-01

[Evidence protocol and card register](../../../docs/implementation/428-r097-complete-acceptance-inventory.md#storage). This card is proposed; implementation and runtime observation remain unverified.

Gate DISCOVERY-CHURN: observe the same candidate endpoint twice across consecutive refreshes, then expire only the first observation while a scoped authenticated handshake from the second is in flight. Close only its owned obsolete observation resources; the newer handshake must have its own admissible identity and finish without inheriting trust from the stale advertisement. If handshake proves a different incarnation than expected, no member or vote admission follows.

## End-to-end schedule R100-T05-1

[Implementation schedule T05](../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#t05) · [Step 2](../../../crates/samueldb-cluster/src/placement.contract.md#end-to-end-schedule-r100-t05-2) · [Step 3](../../../crates/samueldb-cluster/src/topology.contract.md#end-to-end-schedule-r100-t05-3). Documentary acceptance only; not executed.

T05 · Step 1 of 3. In the optional qualified cluster fixture, nodes J and K advertise support and related region names. Only exact known incarnations become candidate endpoints; discovery neither grants votes nor starts copies. Repeat with J replaced by an unknown incarnation and ensure a cached identity cannot promote it.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

In R100-T05 compare observed endpoint claims against the independently approved current incarnation and group registry. Replace J with an unknown incarnation at the same endpoint and inspect trusted handles, votes and copy attempts separately. Advertised capability must remain a hint, and reporting a candidate may not create usable current membership or permissions.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Accept endpoint observations only as hints. Require the authentication and membership owners' current node incarnation and exact group binding before passing a qualified candidate to placement or topology review. Unknown incarnation at a reused endpoint stops the trusted-handle path; discovery cannot issue votes, membership, storage authority or copying rights.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

A registered exact peer may be returned as a candidate, never as a new member. A live endpoint from another scope or an unknown replacement incarnation is untrusted and must not yield grants, votes or private registry data. End only the discovery borrow; repeating discovery may refresh hints but cannot repair missing authoritative membership.

## Master clause reconciliation R118 M19-004

[Pinned master clause M19-004](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L973-L973) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m19-004). Reviewed-partial; design only, runtime NotRun.

Separate returned discovery candidate from approved committed topology in both storage and diagnostic views. Treat liveness and same endpoint labels as hints that require intact identity and scope checks. Unknown incarnation cannot receive usable registry handle, vote or scoped write path; repeated discovery may refresh hints only, never qualify the peer.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later cluster capability only. Verify discovery hints and actual registered peer incarnation independently; false eligibility at an endpoint reused by an untrusted peer blocks trusted discovery handoff. Leave promotion, votes and writes disabled for unverified observations. A control may return a candidate scoped reference with no consensus authority.

## Dependency and authority boundary R130

[Complete boundary register](../../../docs/implementation/461-r130-complete-dependency-and-authority-register.md#what-to-check-when-implementing). Design only; runtime NotRun.

Use the approved core, platform, protocol, security, resource and error paths to obtain bounded peer observations. Discovery cannot import replication or distributed coordination to self-promote a candidate into authoritative membership or exchange votes. If identity/incarnation proof does not match the current registry handle, report only the scoped refused or untrusted finding.

## Implementation evidence packet R134

[Evidence and remaining work](../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

Publish a fixture registry with authorized J incarnation 2 at endpoint E; observe a well-formed advert claiming J incarnation 3 at E before registration. Discovery may retain a bounded untrusted observation but issue no trusted membership, vote, copy grant or authenticated handle. Retain independent roster fingerprint, claimed/actual incarnation and zero downstream call counters.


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
| Data model | L10: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L31: Implementation handoff R086 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L8: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L67: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L79: Release qualification relevance R124 | Review section |
| Observability | L55: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L4: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-6A66A5BCE633092D216F-813FFB0E44 | 12 | requirement_group |
| REQ-6A66A5BCE633092D216F-6D2BA34116 | 17 | requirement_group |
| TEST-6A66A5BCE633092D216F-A2E94225D0 | 22 | evidence_group |
| TEST-6A66A5BCE633092D216F-E3641F06A0 | 55 | evidence_group |
| TEST-6A66A5BCE633092D216F-83E15902D6 | 91 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cluster.md](../../../docs/implementation/crates/cluster.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L32–37, Implementation handoff R086; L36: Input bounded authenticated or unauthenticated discovery observations with source classification; output candidate addresses for qualified handshake, never member status. Rate and scope candidates before dialing, reject unsolicited claims outside configured trust, expire only discovery observations and release connection credits after drain. A discovered peer advertising a familiar logical node ID obtains no current incarnation or vote. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Treat observations as hints, verify scoped identity and incarnation, and separate approval from voting membership.; existing IDs REQ-6A66A5BCE633092D216F-813FFB0E44, REQ-6A66A5BCE633092D216F-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L86–91, Dependency and authority boundary R130; L90: Use the approved core, platform, protocol, security, resource and error paths to obtain bounded peer observations. Discovery cannot import replication or distributed coordination to self-promote a candidate into authoritative membership or exchange votes. If identity/incarnation proof does not match the current registry handle, report only the scoped refused or untrusted finding.; existing IDs TEST-6A66A5BCE633092D216F-83E15902D6 | Review applicability and completeness |
| Failure/recovery | L68–73, Failure decisions R115; L72: A registered exact peer may be returned as a candidate, never as a new member. A live endpoint from another scope or an unknown replacement incarnation is untrusted and must not yield grants, votes or private registry data. End only the discovery borrow; repeating discovery may refresh hints but cannot repair missing authoritative membership. | Review applicability and completeness |
| Acceptance evidence | L92–98, Implementation evidence packet R134; L96: Publish a fixture registry with authorized J incarnation 2 at endpoint E; observe a well-formed advert claiming J incarnation 3 at E before registration. Discovery may retain a bounded untrusted observation but issue no trusted membership, vote, copy grant or authenticated handle. Retain independent roster fingerprint, claimed/actual incarnation and zero downstream call counters.; existing IDs TEST-6A66A5BCE633092D216F-83E15902D6 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-6A66A5BCE633092D216F-813FFB0E44, REQ-6A66A5BCE633092D216F-6D2BA34116 and existing verification identifiers TEST-6A66A5BCE633092D216F-83E15902D6 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 154 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Bounded endpoint observations plus approved registry to candidate scoped trust status.

Controlling and related design paths: [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [cluster.md](../../../docs/implementation/crates/cluster.md) · [node.contract.md](node.contract.md) · [membership.contract.md](membership.contract.md).

### Normative behaviour and paired acceptance

**REQ-6A66A5BCE633092D216F-R154-01.** Discovery MUST NOT assign trusted peer roles from endpoint self-assertions.

**TEST-6A66A5BCE633092D216F-R154-01 (NotRun; verifies REQ-6A66A5BCE633092D216F-R154-01).** NotRun — Unknown endpoint X advertises group G and voter role; candidate remains untrusted, no vote.

**REQ-6A66A5BCE633092D216F-R154-02.** Discovery MUST NOT replace registry incarnation from unverified duplicate address.

**TEST-6A66A5BCE633092D216F-R154-02 (NotRun; verifies REQ-6A66A5BCE633092D216F-R154-02).** NotRun — Two endpoints claim N, one approved incarnation 4 and other unverified 5; registry stays 4.

### Applicability and remaining decisions

Only the named separately qualified candidate profile and current authorization apply; no implicit activation or expanded authority.

**Open before D4:** Concrete source interface, approved activation, and independent runtime evidence remain to be established. No maturity claim.

**Revision history:** R154 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

Treat discovery results as address candidates, not membership. Maintain provenance to authenticated registered PeerIdentity and node incarnation; if endpoint A is reused by another incarnation require fresh peer and current membership evidence rather than carrying prior vote/placement status.

Readiness: targeted design refinement only. Exact discovery provider and authenticated node enrollment interface remain open. No activation or implementation conformance is claimed.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [216-p023-prepared-membership-takeover.md](../../../docs/implementation/216-p023-prepared-membership-takeover.md).

**REQ-6A66A5BCE633092D216F-R193-01.** Discovery MUST not promote an address observation to membership or authenticated binding.

**TEST-6A66A5BCE633092D216F-R193-01 (NotRun; verifies REQ-6A66A5BCE633092D216F-R193-01).** Discover endpoint x for node N/inc1 then reused by N/inc2; replay old discovery response under new connection. No old binding, vote or serving authority transfers.

**Design handoff disposition:** Refined; outside approved D4 scopes; NotRun.

**Remaining qualification gate:** Exact discovery provider and authenticated node enrollment interface remain open..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

Compare observed fixture descriptor exact identity/incarnation/topology and expected endpoint label; changed incarnation is replacement, no role promotion.

Scoped only to PLACE-FIX0; refer to anchor for exact interface/validation, role closure and input restrictions. No real owner permission or implementation evidence.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [276-p029-geo-placement-enforcement.md](../../../docs/implementation/276-p029-geo-placement-enforcement.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [12-replication-and-placement.md](../../../docs/implementation/12-replication-and-placement.md) · [334-r049-replication-recovery-evidence.md](../../../docs/implementation/334-r049-replication-recovery-evidence.md).

**REQ-6A66A5BCE633092D216F-R195-01.** Discovery model MUST not transfer prior membership because address labels match.

**TEST-6A66A5BCE633092D216F-R195-01 (NotRun; verifies REQ-6A66A5BCE633092D216F-R195-01).** PF0-02 same endpoint with new incarnation -> replacement only.

**Design handoff disposition:** Candidate scoped D4 design pending owner approval; NotRun; no broader readiness credit.

**Remaining gate:** Owner approval of this exact inert reference design scope only; all broader live owner authority, runtime interfaces, provider/signature/transport/consensus/durable proof and actual operation remain excluded. Actual selected unit graph, Safe Rust build and fixtures NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cluster/src/discovery.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): PLACE-FIX0. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cluster.md](../../../docs/implementation/crates/cluster.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-6A66A5BCE633092D216F-R196-01.** Preserve exact approved role crates/samueldb-cluster/src/discovery.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-6A66A5BCE633092D216F-R196-01 (NotRun; verifies REQ-6A66A5BCE633092D216F-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cluster/src/discovery.contract.md membership and scope PLACE-FIX0 with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Rev234 — isolated registered Cluster reference

**REQ-6A66A5BCE633092D216F-R234-01.** Synthetic authenticated fixture identity comparisons with exact epoch/incarnation/endpoint and replacement classification, no real lookup or credential. Checked Resource work and stop before observations, no allocation or actual authority.

**TEST-6A66A5BCE633092D216F-R234-01 (NotRun in design; verifies REQ-6A66A5BCE633092D216F-R234-01).** Selected isolated fixture positive and negative work/identity controls; actual local execution evidence separately recorded. No hosted/runtime/consensus qualification.
