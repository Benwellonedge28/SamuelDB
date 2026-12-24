---
document_id: "SDB-DOC-DC1725DAF4F86240C57C"
title: "Contract: crates/languages/samueldb-language-api/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 10
package_revision: 237
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/languages/samueldb-language-api/src/lib.rs"
contract_level: 4
design_path: "crates/languages/samueldb-language-api/src/lib.contract.md"
implementation_path: "crates/languages/samueldb-language-api/src/lib.rs"
parent_contract: "docs/implementation/crates/language-api.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-DC1725DAF4F86240C57C-7F3E86DD5E","REQ-DC1725DAF4F86240C57C-R153-01","REQ-DC1725DAF4F86240C57C-R153-02","REQ-DC1725DAF4F86240C57C-R168-01","REQ-DC1725DAF4F86240C57C-R169-01","REQ-DC1725DAF4F86240C57C-R194-01","REQ-DC1725DAF4F86240C57C-R219-01","REQ-DC1725DAF4F86240C57C-R221-01","REQ-DC1725DAF4F86240C57C-R236-01","REQ-DC1725DAF4F86240C57C-R237-01"]
test_ids: ["TEST-DC1725DAF4F86240C57C-822A5B4516","TEST-DC1725DAF4F86240C57C-E2D51FA9E8","TEST-DC1725DAF4F86240C57C-9F9797D6C9","TEST-DC1725DAF4F86240C57C-R153-01","TEST-DC1725DAF4F86240C57C-R153-02","TEST-DC1725DAF4F86240C57C-R168-01","TEST-DC1725DAF4F86240C57C-R169-01","TEST-DC1725DAF4F86240C57C-R194-01","TEST-DC1725DAF4F86240C57C-R219-01","TEST-DC1725DAF4F86240C57C-R221-01","TEST-DC1725DAF4F86240C57C-R236-01","TEST-DC1725DAF4F86240C57C-R237-01"]
referenced_requirement_ids: []
prior_document_sha256: "2f17bae4ec93206d114966f0a6ee7f5a665cd716973935232661e0e12e73e73e"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "1747e6eca277850968e33d5c5edf314bf88e9c66c5e1256779c59acb8dc1ce6a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-DC1725DAF4F86240C57C-7F3E86DD5E","TEST-DC1725DAF4F86240C57C-822A5B4516"],"dependency":["TEST-DC1725DAF4F86240C57C-9F9797D6C9"],"verification":["TEST-DC1725DAF4F86240C57C-9F9797D6C9"]}}
paired_requirement_tests: [{"requirement":"REQ-DC1725DAF4F86240C57C-R153-01","test":"TEST-DC1725DAF4F86240C57C-R153-01","status":"NotRun"},{"requirement":"REQ-DC1725DAF4F86240C57C-R153-02","test":"TEST-DC1725DAF4F86240C57C-R153-02","status":"NotRun"},{"requirement":"REQ-DC1725DAF4F86240C57C-R168-01","test":"TEST-DC1725DAF4F86240C57C-R168-01","status":"NotRun"},{"requirement":"REQ-DC1725DAF4F86240C57C-R169-01","test":"TEST-DC1725DAF4F86240C57C-R169-01","status":"NotRun"},{"requirement":"REQ-DC1725DAF4F86240C57C-R194-01","test":"TEST-DC1725DAF4F86240C57C-R194-01","status":"NotRun"},{"requirement":"REQ-DC1725DAF4F86240C57C-R219-01","test":"TEST-DC1725DAF4F86240C57C-R219-01","status":"Pass"},{"requirement":"REQ-DC1725DAF4F86240C57C-R221-01","test":"TEST-DC1725DAF4F86240C57C-R221-01","status":"NotRun"},{"requirement":"REQ-DC1725DAF4F86240C57C-R236-01","test":"TEST-DC1725DAF4F86240C57C-R236-01","status":"NotRun"},{"requirement":"REQ-DC1725DAF4F86240C57C-R237-01","test":"TEST-DC1725DAF4F86240C57C-R237-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
---

# Contract: crates/languages/samueldb-language-api/src/lib.rs

**Revision 023 · proposed Safe Rust source; no implementation.** Owner: language-api. [Parent contract](../../../../docs/implementation/crates/language-api.md) · [Safe Rust](../../../../docs/implementation/52-safe-rust-and-contract-governance.md).

## Scope
Neutral façade.

## Behavior and authority
Expose bounded frontend contracts and diagnostics only; do not export executable IR or authority tokens.

## Acceptance
Compile boundary contains no engine, policy, storage or SDL dependency.

## Explicit SDL registry and inert syntax (R079)

Surface records carry logical meaning but no physical plan, mutation receipt or index eligibility. Identical fingerprints across frontends do not let denied caller borrow another scoped execution.

## Implementation handoff R086

[Build order and qualification evidence](../../../../docs/implementation/417-r086-optional-profile-implementation-handoff.md#language). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input versioned AST/front-end requests handed to the authoritative binder; output inert, scoped bound request or structured refusal. No public constructor grants bound authority from an already parsed payload. In a fixture compare inert SDL and alternative frontend requests for the same authorized typed behavior; only exact semantic parity may share execution, and an unsupported frontend must not auto-convert.

## Paired interface R093 · Q02

[Integration rule Q02](../../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q02) · [Counterpart](../../../../crates/languages/samueldb-language-api/src/surface/mod.contract.md).

Q02 controlling owner of the neutral inert API façade. Export only unbound syntax requests, frozen edition metadata and safe diagnostics; selecting the registry does not read catalog or execute a callback that does so. Fixture: available SDL syntax roles may be discovered; an unknown effect profile does not expose a command entry point.

## Implementation acceptance R097-LANGUAGE-02

[Evidence protocol and card register](../../../../docs/implementation/428-r097-complete-acceptance-inventory.md#language). This card is proposed; implementation and runtime observation remain unverified.

Discover an installed SDL 0.1 read registration and assert only its inert parser entry point, edition metadata and diagnostic façade are accessible. Query the same registration for an unregistered effect capability: assert no callable route, no executable handle and zero catalog reads.

## End-to-end schedule R102-L01-1

[Implementation schedule L01](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md#l01) · [Step 2](../../../../crates/languages/samueldb-sdl/src/lib.contract.md#end-to-end-schedule-r102-l01-2) · [Step 3](../../../../crates/samueldb-query/src/language/mod.contract.md#end-to-end-schedule-r102-l01-3). Documentary acceptance only; not executed.

L01 · Step 1 of 3. Freeze two host registries at the same SDL 0.1 edition: A exposes SDL-0 read only and B exposes SDL-0 plus SDL-TS1. Discover their inert registrations, then mutate the caller's requested features in an A request after selection. Assert the original A capability snapshot remains read-only, neither discovery returns a catalog handle, and the later feature claim cannot install SDL-TS1.

## Implementation sign-off evidence R104

[Evidence collection and review](../../../../docs/implementation/435-r104-implementation-signoff-evidence-wave-two.md#keep-the-oracle-independent). Design only; NotRun.

Use immutable expected registration lists as the oracle for SDL 0.1 registries A and B: A lists only SDL-0 and B lists SDL-0 plus SDL-TS1. The API owner must record before/after A registry identity and its discovered roles after mutating the body claim, independently of B's legitimate discovery. Block sign-off for capability drift, a newly callable TS1 route on A or any catalogue handle returned.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

Agree the façade export list and frozen edition metadata with the host composition owner before wiring any handler. Expose unbound syntax types, safe diagnostics and selected registration metadata to the neutral surface and consuming host; do not include catalog access or effect ports. Without a registered capability and exact edition, expose no callable route for that profile.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

An exact installed dispatch profile may be advertised with its frozen edition and inert registration metadata; an unknown or unregistered profile exposes no callable route and no private catalogue details. Discovery creates no privileged lease. Discard the failed selection; repeat discovery only against a fresh host registry if the caller has explicitly requested an independently registered profile.

## Master clause reconciliation R118 M15-001

[Pinned master clause M15-001](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L789-L789) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m15-001). Reviewed-partial; design only, runtime NotRun.

Expose only versioned unbound surface roles and registered frontend metadata at the multi-interface façade. SQL and native SDL may share logical binding only for exactly representable operations; identical request shapes cannot bypass edition or profile proof or move query, catalog or authorization authority into the language façade.

## Release qualification relevance R122

[Named release boundaries](../../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

The language API may remain inert for G1-V; advertising SDL-0 in release metadata requires the actual registered edition, safe diagnostics and checked unbound request path. No generic registration implies SDL-W1, SQL0 or additional profiles. If the public façade can mint a catalog or effect handle, stop release of that route and expose only independently verified interfaces.

## Dependency and authority boundary R127

[Allowed edges and authority checks](../../../../docs/implementation/458-r127-module-dependency-and-authority-round-two.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Represent frozen frontend registrations and inert shapes at the neutral façade; the only direct internal dependency remains error. Query, SDL and host composition may consume these contracts, not the reverse. An absent registered profile exposes no callable route and cannot be filled by importing its implementation or minting an owner handle from discovery metadata.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

Compare two frozen SDL 0.1 registries: A has SDL-0 and B adds SDL-TS1. A body claim for TS1 may not alter A; qualified B discovery exposes only inert TS1 roles. Retain expected/actual registry metadata and no catalogue or privileged-handle activity independently of list success.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L5: Scope | Review section |
| Ownership | L8: Behavior and authority | Review section |
| Does not own | L8: Behavior and authority | Review section |
| Requirements | L8: Behavior and authority | Review section |
| Invariants | L22: literal candidate | Review context |
| Dependencies | L48: Build prerequisites and handoff R108 | Review section |
| Data model | L22: literal candidate | Review context |
| Interfaces | L1: Contract: crates/languages/samueldb-language-api/src/lib.rs | Review section |
| Behaviour | L8: Behavior and authority | Review section |
| Integration | L18: Implementation handoff R086 | Review section |
| Concurrency | L40: literal candidate | Review context |
| Scalability | L9: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L56: literal candidate | Review context |
| Security | L16: literal candidate | Review context |
| Errors | L54: Failure decisions R113 | Review section |
| Recovery | L54: Failure decisions R113 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L66: Release qualification relevance R122 | Review section |
| Observability | L42: Implementation sign-off evidence R104 | Review section |
| Testing | L11: Acceptance | Review section |
| Acceptance criteria | L11: Acceptance | Review section |
| Traceability | L20: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-DC1725DAF4F86240C57C-7F3E86DD5E | 8 | requirement_group |
| TEST-DC1725DAF4F86240C57C-822A5B4516 | 11 | evidence_group |
| TEST-DC1725DAF4F86240C57C-E2D51FA9E8 | 42 | evidence_group |
| TEST-DC1725DAF4F86240C57C-9F9797D6C9 | 78 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/language-api.md](../../../../docs/implementation/crates/language-api.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L19–24, Implementation handoff R086; L23: Input versioned AST/front-end requests handed to the authoritative binder; output inert, scoped bound request or structured refusal. No public constructor grants bound authority from an already parsed payload. In a fixture compare inert SDL and alternative frontend requests for the same authorized typed behavior; only exact semantic parity may share execution, and an unsupported frontend must not auto-convert. | Review applicability and completeness |
| Required behaviour | L9–11, Behavior and authority; L10: Expose bounded frontend contracts and diagnostics only; do not export executable IR or authority tokens.; existing IDs REQ-DC1725DAF4F86240C57C-7F3E86DD5E, TEST-DC1725DAF4F86240C57C-822A5B4516 | Review applicability and completeness |
| Ownership/dependency | L73–78, Dependency and authority boundary R127; L77: Represent frozen frontend registrations and inert shapes at the neutral façade; the only direct internal dependency remains error. Query, SDL and host composition may consume these contracts, not the reverse. An absent registered profile exposes no callable route and cannot be filled by importing its implementation or minting an owner handle from discovery metadata.; existing IDs TEST-DC1725DAF4F86240C57C-9F9797D6C9 | Review applicability and completeness |
| Failure/recovery | L55–60, Failure decisions R113; L59: An exact installed dispatch profile may be advertised with its frozen edition and inert registration metadata; an unknown or unregistered profile exposes no callable route and no private catalogue details. Discovery creates no privileged lease. Discard the failed selection; repeat discovery only against a fresh host registry if the caller has explicitly requested an independently registered profile. | Review applicability and completeness |
| Acceptance evidence | L79–85, Implementation evidence packet R132; L83: Compare two frozen SDL 0.1 registries: A has SDL-0 and B adds SDL-TS1. A body claim for TS1 may not alter A; qualified B discovery exposes only inert TS1 roles. Retain expected/actual registry metadata and no catalogue or privileged-handle activity independently of list success.; existing IDs TEST-DC1725DAF4F86240C57C-9F9797D6C9 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-DC1725DAF4F86240C57C-7F3E86DD5E, TEST-DC1725DAF4F86240C57C-822A5B4516 and existing verification identifiers TEST-DC1725DAF4F86240C57C-9F9797D6C9 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Neutral port and diagnostics façade; no runtime, provider, binder or authority exports.

Controlling and related design paths: [language-api.md](../../../../docs/implementation/crates/language-api.md) · [mod.contract.md](surface/mod.contract.md) · [433-r102-complete-end-to-end-coverage-and-first-build.md](../../../../docs/implementation/433-r102-complete-end-to-end-coverage-and-first-build.md).

### Normative behaviour and paired acceptance

**REQ-DC1725DAF4F86240C57C-R153-01.** MUST prevent public constructors from converting a parsed or fingerprinted request into authorized execution

**TEST-DC1725DAF4F86240C57C-R153-01 (NotRun; verifies REQ-DC1725DAF4F86240C57C-R153-01).** NotRun: submit identical inert payload fingerprints under two separate caller scopes and ensure neither can mint a bound plan

**REQ-DC1725DAF4F86240C57C-R153-02.** MUST keep unsupported required variants separate from ordinary admitted neutral surface records

**TEST-DC1725DAF4F86240C57C-R153-02 (NotRun; verifies REQ-DC1725DAF4F86240C57C-R153-02).** NotRun: attempt creation with an unregistered surface variant and inspect no empty generic read dispatched

### Applicability and remaining decisions

Restricted to the existing language-api owner contract and its selected admitted profile; no capability or execution authority added.

**Open before D4:** Actual Safe Rust implementation, qualified build and execution evidence remain unavailable; no new public type or ABI is selected.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

Proposed optional frontend-neutral handoff over existing typed Q0 only. No new language, provider, format or dependency allowance, no default build or runtime activation; existing dialect semantics remain distinct.

Controlling design references: [105-sdl-foundation-and-workspace.md](../../../../docs/implementation/105-sdl-foundation-and-workspace.md) · [111-sdl-path-overlay.md](../../../../docs/implementation/111-sdl-path-overlay.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [database.contract.md](../../../samueldb-core/src/database.contract.md).

**REQ-DC1725DAF4F86240C57C-R168-01.** Neutral facade MUST export only unbound request shapes/edition/diagnostics. The historical phrase scoped bound request means no executable state here; only Query binds semantics against owner Read, and only the existing owning gate issues authority. No UIR, raw ReadToken, owner grant, cursor or Q0 Attempt constructor is exported.

**TEST-DC1725DAF4F86240C57C-R168-01 (NotRun; verifies REQ-DC1725DAF4F86240C57C-R168-01).** NotRun: Compile-negative fixture: neutral read packet and copied span cannot construct bound plan, operation permit or Q0 Attempt; no catalog/transaction/SDL dependency is introduced.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Proposed SDL-neutral local read composition over existing typed Q0, design only. No new public values, syntax, engine authority, dependency ceiling, wire format, activation or runtime evidence. This clarification does not change existing standalone SDL or SQL dialects.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](../../../../docs/implementation/106-sdl0-grammar-and-type-rules.md) · [111-sdl-path-overlay.md](../../../../docs/implementation/111-sdl-path-overlay.md) · [07-query-runtime-and-indexes.md](../../../../docs/implementation/07-query-runtime-and-indexes.md) · [107-sdl-universal-ir-and-authority.md](../../../../docs/implementation/107-sdl-universal-ir-and-authority.md) · [Cargo.toml.contract.md](../../samueldb-sdl/Cargo.toml.contract.md) · [Cargo.toml.contract.md](../../../samueldb-query/Cargo.toml.contract.md).

**REQ-DC1725DAF4F86240C57C-R169-01.** Neutral facade MUST expose only the exact bounded source/view and inert local read/operator/literal/parameter syntax types plus safe diagnostics and explicit edition; not model Value, typed args, bound identifiers, Q0 handles, live grants or semantic decoding authority. Unsupported optional variants remain outside this cell even if declaration companions exist.

**TEST-DC1725DAF4F86240C57C-R169-01 (NotRun; verifies REQ-DC1725DAF4F86240C57C-R169-01).** NotRun: Compile-negative consumer attempts to import canonical Value, typed argument box and AST-to-Q0 authority constructor through language-api; none exists. Known inert local read and sanitized diagnostic remain exposed only for nominated cell.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 194 — Scoped design closure

Expose inert point request and diagnostics/accessors only; no model dependency, authority constructors or broader surface activation.

Controlling design references: [language-api.md](../../../../docs/implementation/crates/language-api.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [lookup.contract.md](surface/lookup.contract.md) · [key_lookup.contract.md](../../samueldb-sdl/src/parser/key_lookup.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md).

**REQ-DC1725DAF4F86240C57C-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-DC1725DAF4F86240C57C-R194-01 (NotRun; verifies REQ-DC1725DAF4F86240C57C-R194-01).** K1-only neutral graph cannot invoke unqualified document path or import native provider.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.


## Revision 219 candidate — isolated SDL-neutral syntax lane

**REQ-DC1725DAF4F86240C57C-R219-01.** The local selected syntax module MUST preserve its owner boundary and the stated scoped behaviour. Only selected inert source, edition, range, diagnostic, local-read and expression types reexported. Selected local check and Clippy passed; no typed values or owner tokens.

**TEST-DC1725DAF4F86240C57C-R219-01 (Pass; verifies REQ-DC1725DAF4F86240C57C-R219-01, isolated syntax/graph only).** Exact two-crate selected/off local x86_64-unknown-linux-gnu Rust 1.97.1 checks, six targeted unit tests and selected all-target Clippy passed. No host, Query, transaction, provider, authorization or runtime result qualification.

Existing parent contracts and historical statuses remain unchanged. Public inert construction never creates parser provenance or permission; full SDL0-Q0 ingress remains held. No protected CI or repository publication.


## Revision 221 — exact local SDL-K1 source candidate

**REQ-DC1725DAF4F86240C57C-R221-01.** Expose LocalLookup only in the separate neutral-sdl-k1-local profile, retaining common redacted Diagnostic, Source/SourceRange and syntax atoms and keeping LocalRead SDL0-only. No model/provider or owner result authority.

**TEST-DC1725DAF4F86240C57C-R221-01 (NotRun for full acceptance; executed scoped evidence recorded separately).** Exact fixed local K1 source checks, independent original SDL0 regression and selected host point outcome tests are individually recorded in separate evidence. No hosted CI, broader grammar, runtime profile or unobserved point-failure claims.


## Revision 236 independently selected syntax-only candidate

REQ-DC1725DAF4F86240C57C-R236-01: This role MUST preserve one selected profile public surface, compile-time exclusion of mixed selectors, no runtime, typed binding, model, storage or authority. It MUST use the approved syntax-only selector, exact source identity and existing owner boundaries; no semantic model resolution, execution, provider, persistence or host authority follows from this candidate. Resource and error obligations remain unchanged.

TEST-DC1725DAF4F86240C57C-R236-01: Independently select the relevant syntax cell and verify the exact registered source graph, native positive/negative syntax fixture, original-source spans, foreign-grant refusal, resource-exhaustion refusal and settled custody. Prior SDL0 and K1 must remain isolated and unchanged in observable behaviour; mixed new selectors must refuse at compile time. Actual run results belong in the external evidence register; contract evidence remains NotRun until independently reconciled.


## Revision 237 — scoped native candidate

REQ-DC1725DAF4F86240C57C-R237-01: This role MUST preserve selected inert grammar exports and mutual-exclusion checks; PROC0 remains private and no lowering module in that selected cell. It MUST remain within the exact approved syntax selector and preexisting owner obligations. The output is inert and cannot establish query, model, storage, transaction, security or provider authority. Keep checked, grant-backed custody and preserve original UTF-8 spans and explicit errors.

TEST-DC1725DAF4F86240C57C-R237-01: Run the exact independently selected native fixture for the role, including the governing complete-source positive and applicable malformed/trailing or unbound negative controls. Verify selected ordinary and test source membership, default-off isolation, original lexemes and settled resource custody; existing prior profiles must continue to pass. Actual evidence is collected separately; this documentary obligation remains NotRun.
