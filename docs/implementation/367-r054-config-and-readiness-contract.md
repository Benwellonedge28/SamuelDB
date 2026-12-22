---
document_id: "SDB-DOC-6125697CDDA7822E369C"
title: "Effective configuration provenance and initial-open readiness"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 3
package_revision: 194
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/367-r054-config-and-readiness-contract"
contract_level: 3
design_path: "docs/implementation/367-r054-config-and-readiness-contract.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-6125697CDDA7822E369C-R194-01"]
test_ids: ["TEST-6125697CDDA7822E369C-R194-01"]
referenced_requirement_ids: ["F01","F02","F20","F26","F56"]
prior_document_sha256: "29c4e4d3d5df892e21833fd4f13ddc76687786b1d9947cdeb2771ff02d2fcc2d"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "f43b22bbcf277807b6c0e989d38a4ad3e28675152fd67ed4c448d2b6ae087b36"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-6125697CDDA7822E369C-R194-01","test":"TEST-6125697CDDA7822E369C-R194-01","status":"NotRun"}]
r194_review: {"disposition":"CFG0-BUDGET-INSPECT D4 design candidate, owner approval pending; NotRun","remaining_gate":"Owner approval of CFG0-BUDGET-INSPECT design-only scope; actual source/build/runtime evidence NotRun."}
---

# Effective configuration provenance and initial-open readiness

**Revision 054 candidate · F01/F02/F20/F26/F56.** Refines [profile defaults](01-profiles-and-defaults.md), [workspace activation](327-r048-workspace-activation-and-authority.md), [config owner](../../crates/samueldb-config/src/config.contract.md), and [builder](../../crates/samueldb-core/src/database_builder.contract.md).

## Layer identity is independent of file syntax

Normalize registered field identity before merge across structured and TOML input. Within one layer reject any duplicate including aliases of the same canonical field; input order never wins. Across layers record selected field origin, inheritance, and independent host caps; no narrower scope may increase rights or capacity. Distinguish absent from explicit zero; zero means no grant for tunables supporting disable, and invalid otherwise. Emit stable diagnostic order by field ID and layer rank without original credential/literal values. A failed overlay leaves existing epoch unchanged. Fixture deployment memory 32, host cap 24 and session 16 give effective 16 and origin session with host cap recorded; accepted explicit zero is not inferred as default 32.

## Ready has a current initial-open witness

At plan construction freeze validated OpenContext including config epoch, deployment scope, incarnation/profile and admitted prerequisites. Stage factory output privately under that context. At Ready publication serialize against config authority and compare still-current epoch and required evidence. A stale/canceled attempt closes provisional handles, releases grants once and publishes no public handle. If startup already produced owned durable evidence, resolve through that authority without deleting it as cleanup. Reopening creates a new explicit plan. Fixture attempt at 9 sees config 10 win before factory completion: no Ready and provisional credit returned, new attempt at 10 required. This treats initial open only; running generation transitions and migration are separate.

An administrative Open never creates an absent store. Explicit Create uses same qualified context plus the independently admitted [CreateAttempt identity](346-r051-wal-checkpoint-contract.md); a lost or stale creation response remains resolvable even when no original builder handle was published. Test absent Open with no mutation, and Create that reaches genesis before config/Ready arbitration: retirement of its provisional handle must not erase durable genesis evidence.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L11: literal candidate | Review context |
| Does not own | L7: literal candidate | Review context |
| Requirements | L11: literal candidate | Review context |
| Invariants | L7: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L7: literal candidate | Review context |
| Interfaces | L7: literal candidate | Review context |
| Behaviour | L7: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L7: literal candidate | Review context |
| Resource safety | L11: literal candidate | Review context |
| Security | L7: literal candidate | Review context |
| Errors | L7: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L11: literal candidate | Review context |
| Compatibility | L11: literal candidate | Review context |
| Observability | L7: literal candidate | Review context |
| Testing | L7: literal candidate | Review context |
| Acceptance criteria | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Traceability | L11: literal candidate | Review context |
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


## Revision 194 — Scoped design closure

### CFG0-BUDGET-INSPECT — scoped inert inspection candidate

Uses the structured-builder, embedded-dev defaults and memory-cap fixture already documented in Doc01 and this document's layer identity rule. It implements only synthetic non-secret in-memory inspection of two resource configuration fields. Not full EffectiveProfile, ConfigEpoch, OpenContext, host readiness, current authorization, resource grant, provider qualification or activation. Cannot be converted to any of those. No live configuration store; inert budget observation is sole output.

**Registry CFG0BudgetR1:** profile EmbeddedDev; revision 1 is the local inspection registry, NOT a deployment registry revision. Fields in declared private order DataMemoryBytes, ActiveOperationMemoryBytes. Values exact u64 unsigned byte counts. Seed 64*1048576 = 67108864 and 16*1048576 = 16777216 from Doc01. Both accept explicit zero as no requested budget; does not admit an operation at zero. No unit string, fractions, aliases, rounding, negative values or semantic resource ceiling introduced. Wider profiles/registry fields remain outside scope.

**Typed interface (design labels; no ABI):** ProfileSelector = EmbeddedDev | Unsupported. RegistrySelector = CFG0BudgetR1 | Unsupported. FieldSelector = DataMemoryBytes | ActiveOperationMemoryBytes | Unsupported. Entry = (FieldSelector,u64). Layers are ordered borrowed slices of zero to two entries: deployment, session, operation. HostCaps = {data: Option<u64>, operation: Option<u64>}, both required, hypothetical observations. Projection = Neither | DataOnly | OperationOnly | Both. Request borrows these typed inputs; no strings, secrets, path, callback, credentials or ambient time. Unknown selectors are single Unsupported marker never raw unknown text. An entry represents an inert hypothetical setting not an authority claim. Report is fixed scalar values by copy, with no owner handles. External parsing, rich deployment settings and actual secret scope negotiation excluded.

**Algorithm:** (1) Check exact profile and registry selectors before inspecting layers; UnsupportedSelector first. (2) Shape-check all layers in deployment/session/operation order: length>2 ⇒ LayerShape (no entry visit); otherwise UnsupportedField precedes DuplicateField. Record unsupported and duplicate flags in one pass of at most two entries per layer, reject that layer if flag set; absent and explicit zero distinct in fixed slots. (3) Require both host-cap observations; missing either ⇒ MissingHostCap. (4) Apply deployment overrides against seed: explicit value must be <= seed of that field (narrowing-only scope, broader deployment policy remains held). Explicit equal still changes source label. After both fields require active-operation <= data memory; violation ⇒ RelationRejected. (5) Apply independent min of each deployment-effective field and supplied host cap; source label stays unchanged, separately record cap and host_limited true iff strict reduction at host phase. Then check active<=data. (6) Apply session then operation restrictions; explicit value <= previous effective amount; larger value ⇒ WideningRejected, even if within original deployment. Check data before operation within each layer; relation check follows both. No implicit paired correction or salvage. Earlier failure determines category. Structural checks are performed before any value checks and host presence before composition. Entry order cannot change output/category.

**Output:** each BudgetFact contains final effective bytes, latest explicit source Seed | Deployment | Session | Operation, independent supplied host cap, host_limited boolean describing strict reduction at host phase (historical constraint observation, not a claim that host is the only final limiting factor). Later restrictions preserve cap and captured host flag; equal explicit restriction changes source. Accepted(report) includes only requested fields: unselected None, selected Some(fact); None is not zero. Rejected carries local category only: UnsupportedSelector, LayerShape, UnsupportedField, DuplicateField, MissingHostCap, WideningRejected, RelationRejected. These are private domain dispositions, not newly registered Error codes or cross-package errors. An internal diagnostic may track stage and field, but outward refusal contains no field identities, partial facts, raw values or exception text. All values synthetic; this is not a live config redactor. Validate all input even for Neither.

**Safety/cost:** exactly three slice-length reads on valid shapes, <=6 entry visits, three pairs of field updates, two host comparisons, four relation checks, fixed slots/facts; failure can stop at first earlier phase. No heap allocation, I/O, lock, callback, persistence, clock, environment, discovery, secrets or external dependencies. Compare uint64 values; no dynamic multiplication, sums, usize conversion, wrap, unsafe indexing or panic. u64::MAX cap compares exactly without creating actual grant. A request exceeding scoped seed refuses, not truncates. Explicit zero paired with zero compatible op remains zero. No arbitrary total config size cap: two fields is this registry's selected semantics; duplicate or extra entry cannot be valid. Work storage and return shape fixed. Concurrent calls read immutable inputs, no global state. Cleanup consists only of local scalars. Async cancellation, recovery, persistence, wire serialization, external interoperability do not apply to this fixed synchronous typed computation. No stable Rust memory layout or output codec promised.

**Exact source and graph closure proposed:** four existing positions in this crate only: src/lib.rs, src/defaults.rs, src/config.rs, src/validation.rs. No loader/reload, core, resource, registry, error or other package units, external deps, dev/build dependencies, proc macro, binary, host adapter, new path or edge. Private local refusal does not supersede Error owner for actual cross-package faults. Separate named default-off cfg0-budget-inspect library feature and same-source private tests; no workspace-wide feature union or earlier scope mutation. Native x86_64-unknown-linux-gnu host/target, edition2021 resolver2, proposed Rust/Cargo 1.97.1 following existing native qualification pattern. Zero direct edges within existing ceiling. Runtime owners remain necessary for separately qualified real admission, not scalar fixture. Owner approval pending; after approval selected four roles D4 scoped only. Actual source, Cargo unit graph, toolchain/lock and P-SAFE qualification and tests NotRun.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [01-profiles-and-defaults.md](01-profiles-and-defaults.md) · [config.md](crates/config.md) · [Cargo.toml.contract.md](../../crates/samueldb-config/Cargo.toml.contract.md) · [config.contract.md](../../crates/samueldb-config/src/config.contract.md) · [defaults.contract.md](../../crates/samueldb-config/src/defaults.contract.md) · [validation.contract.md](../../crates/samueldb-config/src/validation.contract.md) · [lib.contract.md](../../crates/samueldb-config/src/lib.contract.md) · [327-r048-workspace-activation-and-authority.md](327-r048-workspace-activation-and-authority.md).

**REQ-6125697CDDA7822E369C-R194-01.** The narrow inspection MUST return solely deterministic projected inert budget observations for exact registry and layered rules, with no authority or partial facts.

**TEST-6125697CDDA7822E369C-R194-01 (NotRun; verifies REQ-6125697CDDA7822E369C-R194-01).** CFG0-H01 (proposed): deployment data=33554432, host data=25165824 and op=16777216, session data=16777216, operation absent. Both returns data 16777216 source Session cap 25165824 host_limited true; op 16777216 source Seed cap 16777216 host_limited false. DataOnly omits op; Neither omits both. Unsupported selector, missing cap or invalid restriction returns refusal and no facts; zero provider activity or grant.

**Design handoff disposition:** CFG0-BUDGET-INSPECT D4 design candidate, owner approval pending; NotRun.

**Remaining gate:** Owner approval of CFG0-BUDGET-INSPECT design-only scope; actual source/build/runtime evidence NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
