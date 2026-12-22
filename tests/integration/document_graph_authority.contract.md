---
document_id: "SDB-DOC-24EFA39FFA147AF2A209"
title: "Contract: tests/integration/document_graph_authority.rs"
document_type: "verification-contract"
schema_version: "1.0.0"
revision: 3
package_revision: 153
status: "draft"
implementation_status: "not-started"
component: "tests/integration/document_graph_authority.rs"
contract_level: 5
design_path: "tests/integration/document_graph_authority.contract.md"
implementation_path: "tests/integration/document_graph_authority.rs"
parent_contract: "docs/implementation/crates/testkit.md"
parent_basis: "verification owner"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-24EFA39FFA147AF2A209-R153-01","REQ-24EFA39FFA147AF2A209-R153-02"]
test_ids: ["TEST-24EFA39FFA147AF2A209-440AC05233","TEST-24EFA39FFA147AF2A209-F00A41343C","TEST-24EFA39FFA147AF2A209-3F958F8C0E","TEST-24EFA39FFA147AF2A209-R153-01","TEST-24EFA39FFA147AF2A209-R153-02"]
referenced_requirement_ids: ["P033","P034","P035"]
prior_document_sha256: "15693e030d3b118e0bcc39aa6ea7ca4c2d76fe380deb541e3612b6fdd0c97159"
source_revision: "Rev145"
coverage_status: "R153 scoped substantive semantic reconciliation; D4 review pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0cc7e58f19ed025b8de88693162fd6339eefe6590c2ce85fe59bc3021a0a7e64"
coverage_review: {"role":"verification-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"dependency":["TEST-24EFA39FFA147AF2A209-3F958F8C0E"],"verification":["TEST-24EFA39FFA147AF2A209-3F958F8C0E"]}}
paired_requirement_tests: [{"requirement":"REQ-24EFA39FFA147AF2A209-R153-01","test":"TEST-24EFA39FFA147AF2A209-R153-01","status":"NotRun"},{"requirement":"REQ-24EFA39FFA147AF2A209-R153-02","test":"TEST-24EFA39FFA147AF2A209-R153-02","status":"NotRun"}]
---

# Contract: tests/integration/document_graph_authority.rs

**Proposed test source, design only.** Owner: testkit. [P033](../../docs/implementation/217-p033-document-schema-evolution.md) · [P034](../../docs/implementation/218-p034-exact-multi-hop-paths.md) · [P035](../../docs/implementation/219-p035-relationship-integrity.md) · [Safe Rust](../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Required evidence
Independently exercise each linked profile using its positive, negative and fault fixtures, including an integrated assertion that no weaker profile is silently substituted when any prerequisite fails. Scope inputs and observable outcomes to the same admitted authority and verify that no partial publication crosses a failed gate. Tests must separate reference examples from runtime/provider qualification.

## Exact recursive graph reachability (R074)

Use A→B,C; B/C→D plus a parallel B→D; D→A. Authorized closure returns A at 0, B/C at 1, D at 2 once each. Within-depth 1 contains A/B/C only; resource stop at 1 for requested closure fails instead. Missing verified adjacency at C cannot yield a completed answer, even when D is reachable via B.

## Independent integration oracles (R082)

Pin graph edge A→B under old snapshot. Current authorization withdraws B while A stays readable; path query must not reveal B or its degree through A. On separately authorized delete under restrictive relationship policy, compare unchanged original row and edge after refused effect; test permitted coordinated removal independently.

## Implementation handoff R086

[Build order and qualification evidence](../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#tests). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Under exact closure, construct A→B,A→C,B→D,C→D with a second distinct C→D edge. Independently enumerate minimum depths A:0,B/C:1,D:2 and verify one D in closure; this is not a path-multiplicity result. Remove both edges to D in the visible view and verify D absent. Replace a required adjacency witness with unknown coverage in another run and refuse completion, not absence.

## Paired interface R090 · E10

[Integration rule E10](../../docs/implementation/421-r090-paired-interface-boundary-review.md#e10) · [Counterpart](../../examples/graph/src/main.contract.md).

E10 logical half paired with examples/graph/src/main: qualified closure root A, A→B,A→C,B→D,C→D. Independently enumerate depths A0,B/C1,D2 and verify duplicates suppressed in node closure only. Remove C from authorized view yielding A0,B1,D2 via B; do not report hidden branch count. Delete verified adjacency witness for B in separate control and refuse complete result rather than claim D absent.

## Implementation acceptance R096-TESTS-09

[Evidence protocol and card register](../../docs/implementation/427-r096-negative-controls-and-acceptance.md#tests). This card is proposed; implementation and runtime observation remain unverified.

C09 fixture: exact closure A→B→C with back-edge C→A. Positive authorized minimum depths A0,B1,C2. Before release remove verified adjacency proof for B while keeping cached C projection; no successful complete closure from a known prefix/cached tail. Refuse or await proof according to profile, then clean private traversal stage. Emit depth, visited count only where authorized, and exact proof completeness.

## End-to-end schedule R099-V04-2

[Implementation schedule V04](../../docs/implementation/430-r099-end-to-end-schedules-round-two.md#v04) · [Step 1](../../examples/graph/src/main.contract.md#end-to-end-schedule-r099-v04-1) · [Step 3](../../tests/integration/model_interoperability.contract.md#end-to-end-schedule-r099-v04-3). Documentary acceptance only; not executed.

V04 fault hook: under bound full closure remove verified authorized adjacency coverage for B after A/B staging. Unknown coverage must not silently prune, return A/B as complete or expose inferred C. Discard staged ordinary result and release traversal ownership after children drain. Control exact depth-1 deliberately does not require B expansion under its admitted cutoff.

## Implementation sign-off evidence R105

[Evidence collection and review](../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

R099-V04-2 sign-off use same graph-profile target and independent finite adjacency inventory, with exact event withholding B's verified coverage after staging A/B. Observe zero successful full closure and no inferred C on fault; explicit depth-1 control is separately admitted and measured. Missing coverage/egress or owned traversal-drain observer yields Incomplete, not equivalence from equal prefixes.

## Build prerequisites and handoff R109

[Module dependency and integration rules](../../docs/implementation/440-r109-module-prerequisites-and-build-handoffs-round-two.md#build-in-dependency-order). Design only; NotRun.

Wire only with separately admitted samueldb-model/src/graph/traversal.rs identities and samueldb-query/src/execution/graph_match.rs or qualified closure path for exact witness coverage. Load independent authorized graph/adjacency proof and declared cutoff before traversal. Graph example and policy tests consume typed reachability and completeness separately; missing cutoff/authorized coverage observation blocks full-closure claim rather than assuming hidden adjacency absent.

## Failure decisions R115

[Effect, cleanup and retry rules](../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

R099-V04-2: missing necessary authorized B adjacency must prevent ordinary full exact closure; emitting valid depth-one A/B as if complete full closure is Fail. Unreached evidence-withdrawal or missing egress count leaves Incomplete; unavailable graph profile is Unsupported. Freeze input graph, cutoff and loss point, drain only owned traversal state, then rerun matching finite proof and current scope separately from bounded-depth control.

## Local profile reconciliation R121

[Controlling local design](../../docs/implementation/218-p034-exact-multi-hop-paths.md) · [Per-file source and profile register](../../docs/implementation/452-r121-complete-per-file-source-and-profile-register.md#locally-governed-contracts). Local profile decision; not attributed to a pinned master clause. Design only, runtime NotRun.

Distinguish tests for bounded path enumeration from later unique-node closure by assigning explicit edge identities to A→B twice and B→C once. Under an admitted path profile, two exact matching path occurrences can share reached endpoints; path identity must not be inferred from a deduplicated node list. Proof scopes include authorized edge and vertex visibility and finite requested bound; missing verified traversal evidence cannot be treated as an empty completed pattern.

## Release qualification relevance R125

[Named release boundaries](../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later exact graph path/closure capability, not baseline typed embedding. Graph/query owners prove authorized adjacency, depth semantics and exact completion under same frontier; unsupported trajectory never returns a successful shorter prefix. Requalify descriptor, relation semantics and current rights after change, with both full and explicit depth-limited controls rather than relabelling an incomplete full traversal as a qualified depth-limited request.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Model traversal via samueldb-model/src/graph/traversal.rs requires authorized exact adjacency and executor gates through samueldb-query/src/execution/graph_match.rs or the qualified closure counterpart. Test graph fixture supplies small independent oracle, not additional edges or direct model authorization. Missing coverage or current endpoint policy refuses ordinary full result; don't salvage using cached adjacency, test-controlled global depth or hidden direct graph walk.

## Implementation evidence packet R134

[Evidence and remaining work](../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

WR04 fixture: independently registered A→B→D,A→C→D and parallel B→D yields one D at min depth 2 in node closure, but distinct occurrences under separately requested path profile. Remove required B adjacency proof after provisional candidate collects D via C; no qualified full closure. Retain graph cut, authorized traversal witness and result completeness scope separately from returned node count. NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L1: Contract: tests/integration/document_graph_authority.rs | Review section |
| Does not own | L1: Contract: tests/integration/document_graph_authority.rs | Review section |
| Requirements | L6: literal candidate | Review context |
| Invariants | L14: literal candidate | Review context |
| Dependencies | L46: Build prerequisites and handoff R109 | Review section |
| Data model | L3: literal candidate | Review context |
| Interfaces | L16: Implementation handoff R086 | Review section |
| Behaviour | L32: literal candidate | Review context |
| Integration | L1: Contract: tests/integration/document_graph_authority.rs | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L56: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L10: literal candidate | Review context |
| Security | L3: literal candidate | Review context |
| Errors | L52: Failure decisions R115 | Review section |
| Recovery | L52: Failure decisions R115 | Review section |
| Serialization | L50: literal candidate | Review context |
| Compatibility | L64: Release qualification relevance R125 | Review section |
| Observability | L5: Required evidence | Review section |
| Testing | L1: Contract: tests/integration/document_graph_authority.rs | Review section |
| Acceptance criteria | L5: Required evidence | Review section |
| Traceability | L3: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| TEST-24EFA39FFA147AF2A209-440AC05233 | 5 | evidence_group |
| TEST-24EFA39FFA147AF2A209-F00A41343C | 40 | evidence_group |
| TEST-24EFA39FFA147AF2A209-3F958F8C0E | 76 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/testkit.md](../../docs/implementation/crates/testkit.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L17–22, Implementation handoff R086; L21: Under exact closure, construct A→B,A→C,B→D,C→D with a second distinct C→D edge. Independently enumerate minimum depths A:0,B/C:1,D:2 and verify one D in closure; this is not a path-multiplicity result. Remove both edges to D in the visible view and verify D absent. Replace a required adjacency witness with unknown coverage in another run and refuse completion, not absence. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | L71–76, Dependency and authority boundary R128; L75: Model traversal via samueldb-model/src/graph/traversal.rs requires authorized exact adjacency and executor gates through samueldb-query/src/execution/graph_match.rs or the qualified closure counterpart. Test graph fixture supplies small independent oracle, not additional edges or direct model authorization. Missing coverage or current endpoint policy refuses ordinary full result; don't salvage using cached adjacency, test-controlled global depth or hidden direct graph walk.; existing IDs TEST-24EFA39FFA147AF2A209-3F958F8C0E | Review applicability and completeness |
| Failure/recovery | L53–58, Failure decisions R115; L57: R099-V04-2: missing necessary authorized B adjacency must prevent ordinary full exact closure; emitting valid depth-one A/B as if complete full closure is Fail. Unreached evidence-withdrawal or missing egress count leaves Incomplete; unavailable graph profile is Unsupported. Freeze input graph, cutoff and loss point, drain only owned traversal state, then rerun matching finite proof and current scope separately from bounded-depth control. | Review applicability and completeness |
| Acceptance evidence | L77–83, Implementation evidence packet R134; L81: WR04 fixture: independently registered A→B→D,A→C→D and parallel B→D yields one D at min depth 2 in node closure, but distinct occurrences under separately requested path profile. Remove required B adjacency proof after provisional candidate collects D via C; no qualified full closure. Retain graph cut, authorized traversal witness and result completeness scope separately from returned node count. NotRun.; existing IDs TEST-24EFA39FFA147AF2A209-3F958F8C0E | Review applicability and completeness |

Open evidence-location review: requirements. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Testkit verifies qualified document/graph logical operations at one pinned authorized cut; compares exact graph identities, node vs occurrence/path multiplicity, complete adjacency coverage and resource/policy proof against independent expected relation.

Controlling and related design paths: [120-sdl-g1-property-graph-profile.md](../../docs/implementation/120-sdl-g1-property-graph-profile.md) · [206-p032-exact-document-patch.md](../../docs/implementation/206-p032-exact-document-patch.md) · [model.md](../../docs/implementation/crates/model.md).

### Normative behaviour and paired acceptance

**REQ-24EFA39FFA147AF2A209-R153-01.** MUST distinguish node closure from paths/edge occurrences; complete graph traversal requires authorized scope and complete required adjacency evidence, deterministic ordering and exact edge IDs. A node reached through one path cannot conceal missing evidence on another.

**TEST-24EFA39FFA147AF2A209-R153-01 (NotRun; verifies REQ-24EFA39FFA147AF2A209-R153-01).** Graph A→B→D, A→C→D plus parallel B→D edge. Node closure contains D once at minimum depth 2; separately requested qualified occurrence/path mode retains distinct admitted occurrences. Remove required B adjacency proof after finding D via C; no complete closure, not success with same node count.

**REQ-24EFA39FFA147AF2A209-R153-02.** MUST validate document/graph identity and pinned revision across all admitted dependencies before effects or result publication; conflicting object/path kinds or unauthorized edge cannot be inferred/retagged from display names.

**TEST-24EFA39FFA147AF2A209-R153-02 (NotRun; verifies REQ-24EFA39FFA147AF2A209-R153-02).** With same text label D in two different graph scopes, request A scoped closure with one cross-scope edge; deny/omit only under explicitly qualified policy and no foreign existence disclosure. Change required edge generation after pinned traversal starts; keep original complete old cut or refuse stale proof, never splice a newer edge.

### Applicability and remaining decisions

No graph or document mutation authority from traversal test; each profile opt-in outside baseline G1-V.

**Open before D4:** Graph profile exact supported traversal, independent complete adjacency oracle and actual registry/snapshot/resource tests NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.
