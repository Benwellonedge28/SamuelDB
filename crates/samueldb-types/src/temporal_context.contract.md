---
document_id: "SDB-DOC-B3812DDFFFA60B9DDF4E"
title: "Rust contract: crates/samueldb-types/src/temporal_context.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 6
package_revision: 235
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-types/src/temporal_context.rs"
contract_level: 4
design_path: "crates/samueldb-types/src/temporal_context.contract.md"
implementation_path: "crates/samueldb-types/src/temporal_context.rs"
parent_contract: "docs/implementation/crates/types.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-B3812DDFFFA60B9DDF4E-813FFB0E44","REQ-B3812DDFFFA60B9DDF4E-6D2BA34116","REQ-B3812DDFFFA60B9DDF4E-R148-01","REQ-B3812DDFFFA60B9DDF4E-R148-02","REQ-B3812DDFFFA60B9DDF4E-R193-01","REQ-B3812DDFFFA60B9DDF4E-R196-01","REQ-B3812DDFFFA60B9DDF4E-R197-01","REQ-B3812DDFFFA60B9DDF4E-R235-01"]
test_ids: ["TEST-B3812DDFFFA60B9DDF4E-A2E94225D0","TEST-B3812DDFFFA60B9DDF4E-E3C1872F0A","TEST-B3812DDFFFA60B9DDF4E-D7459C4D65","TEST-B3812DDFFFA60B9DDF4E-R148-01","TEST-B3812DDFFFA60B9DDF4E-R148-02","TEST-B3812DDFFFA60B9DDF4E-R193-01","TEST-B3812DDFFFA60B9DDF4E-R196-01","TEST-B3812DDFFFA60B9DDF4E-R197-01","TEST-B3812DDFFFA60B9DDF4E-R235-01"]
referenced_requirement_ids: ["F68","P099"]
prior_document_sha256: "0cf179096813d4d31a16c51dbe7f8b76cc27b3f85feee750d8d82b7597c2209a"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "439d6da8297a26c9c390c9f870ed154a32db265d7e37fb803542443ebe227d9c"
paired_requirement_tests: [{"requirement":"REQ-B3812DDFFFA60B9DDF4E-R148-01","test":"TEST-B3812DDFFFA60B9DDF4E-R148-01","status":"NotRun"},{"requirement":"REQ-B3812DDFFFA60B9DDF4E-R148-02","test":"TEST-B3812DDFFFA60B9DDF4E-R148-02","status":"NotRun"},{"requirement":"REQ-B3812DDFFFA60B9DDF4E-R193-01","test":"TEST-B3812DDFFFA60B9DDF4E-R193-01","status":"NotRun"},{"requirement":"REQ-B3812DDFFFA60B9DDF4E-R196-01","test":"TEST-B3812DDFFFA60B9DDF4E-R196-01","status":"NotRun"},{"requirement":"REQ-B3812DDFFFA60B9DDF4E-R197-01","test":"TEST-B3812DDFFFA60B9DDF4E-R197-01","status":"NotRun"},{"requirement":"REQ-B3812DDFFFA60B9DDF4E-R235-01","test":"TEST-B3812DDFFFA60B9DDF4E-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Approve exact calendar/zone rule identities, fold/gap selection policy, coordinate representation and temporal codec."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["TIME-RESOLVE1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-types/src/temporal_context.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-types/src/temporal_context.rs` · **Owner:** [types authority](../../../docs/implementation/crates/types.md) · **Origin:** [35-advanced-features-work-packages](../../../docs/implementation/35-advanced-features-work-packages.md).  
**Feature obligations:** [F68](../../../docs/implementation/features/F68.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Trusted or typed local/recorded time values with rule/version context → validated coordinate

This file operates inside the types boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate event/observed/frontier domains; choose named DST and precision rules, no ambient time guessing

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
AmbiguousTime/UnsupportedContext when no explicit mapping

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Fall-back duplicate civil values need explicit fold; compare only same declared domain
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Endpoint-version temporal range joins (R073)

TJOIN-RANGE1 requires one exact valid-time basis and an independently pinned recorded cut. Validate both contexts and permissions before considering an empty well-typed finite half-open window; reject reversed or incompatible endpoints. Do not substitute wall-clock time or a latest snapshot.

## Scientific axis alignment and lineage (R078)

Time-axis conversion binds tick period, origin and temporal descriptor generation and requires exact integer output ticks. Source tick 3 at 1/2 s maps to tick 6 at 1/4 s, not to an integral tick at 1 s. Never substitute ingestion for physical event axis.

## P099 · Contract-level requirement audit (R084)

Master clauses: [M08-011](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-011), [M08-012](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-012), [M08-013](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-013), [M08-014](../../../docs/implementation/415-r084-master-authority-and-boundary-audit.md#m08-014).

Bind local Gregorian date, civil time, epoch instant and elapsed duration as distinct exact domains. Require explicit rules edition and fold for ambiguous zoned civil-time conversion; nonexistent wall time and unsupported :60 refuse rather than shifting. Treat a calendar-relative day as a separate applied span, not 24 elapsed hours across a zone transition. Fixture repeated 01:30 with distinct folds yields two scoped instants and raw civil time alone yields neither.

## Implementation handoff R088

[Build order and qualification evidence](../../../docs/implementation/419-r088-complete-file-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ResolveCivilInstant takes local civil date/time, versioned qualified zone rules, optional fold choice and resource grant. Determine admissible candidate offsets under the exact rule revision; if two candidates exist require explicit matching fold, if none refuse gap and do not slide the time. Fixture two folds of repeated 01:30 yield distinct instants; absence of fold, or old token refreshed against another rule version without request, cannot pick a default.

## Paired interface R089 · N08

[Integration rule N08](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#n08) · [Counterpart](../../../crates/samueldb-model/src/timeseries/timestamp.contract.md).

N08 → crates/samueldb-model/src/timeseries/timestamp.contract.md. ResolveAxisContext(inputDomain,registeredRuleEdition,declaredMapping) verifies the precise resolved temporal identity; civil input needs explicit ambiguity handling and no guessed endpoint resolution. Return immutable context and mapping evidence when supported, never an event tick from the current host timezone.

## Implementation acceptance R095-MODEL-12

[Evidence protocol and card register](../../../docs/implementation/426-r095-implementation-acceptance-evidence-round-two.md#model). This card is proposed; implementation and runtime observation remain unverified.

Under an approved synthetic rules edition, local 01:15 during fallback with supplied UTC offsets +02 or +01 resolves to unique UTC times one hour apart (23:15 preceding day versus 00:15 same day). No fold choice means AmbiguousTime under that profile; bounds-proof refusal returns no instant. Keep civil row precision/context intact and do not reuse a later rule edition as fallback.

## End-to-end schedule R101-N02-1

[Implementation schedule N02](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#n02) · [Step 2](../../../crates/samueldb-model/src/temporal_relationship.contract.md#end-to-end-schedule-r101-n02-2) · [Step 3](../../../crates/samueldb-model/src/graph/path.contract.md#end-to-end-schedule-r101-n02-3). Documentary acceptance only; not executed.

N02 role 1/3 · Freeze distinct valid-time and recorded domains at recorded cut R12 with exact integer epoch ticks in valid domain; recorded R12 is not a valid time bound. Deny another axis/rule edition or a context-free civil tick before relation inspection. Return scoped temporal basis, not active edge or historical coverage.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Freeze R101-N02 exact valid-time axis and separate recorded cut R12; observe distinct identity of each returned coordinate and no ambient civil resolution. Test a context-free local coordinate or later rule edition against the pinned scope, requiring refusal before downstream temporal proof; never substitute R12 as a valid-time bound. Evidence must show no leaked endpoint probe/owned time output after denial.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Receive explicit supported clock domain and versioned rules from the authorized registry/context owner plus caller's disambiguation and target precision. Establish exact applicable domain and rule version before conversion, hand tagged coordinate evidence to model without claiming event ordering or a commit frontier. Ambiguous/gap civil time, incompatible mapping or missing rule proof refuses rather than substituting a workstation zone.

## Failure decisions R114

[Effect, cleanup and retry rules](../../../docs/implementation/445-r114-failure-decisions-round-three.md#decide-from-evidence). Design only; NotRun.

An unambiguous civil time or authorized explicit fold may resolve under the exact pinned rules; repeated local time without its required choice is AmbiguousTime and an unsupported rules/axis mapping refuses independently. No verified instant or ordered event evidence is retained after refusal. Retry only with qualified version and explicit disambiguation, not by choosing the host timezone, sliding a gap or silently updating rules.

## Master clause reconciliation R120 M08-013

[Pinned master clause M08-013](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L300-L300) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m08-013). Reviewed-partial; design only, runtime NotRun.

For timestamp metadata distinguish a resolved instant from a civil timestamp awaiting binding and from recorded transaction coordinate. Preserve approved tick epoch/precision and chronology in semantic provenance, while a civil DST fold requires an explicit choice under exact rule edition. The same displayed clock string with different folds maps to distinct instants; writing a zone-independent instant never fabricates the original zone or its release rights.

## Release qualification relevance R125

[Named release boundaries](../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later G6 qualified temporal context and authorized civil conversion: explicit rule edition, accepted fold and exact clock role must agree before yielding an instant. Ambiguous or invalid wall time refuses rather than selecting runtime timezone or arrival time. Exit with pinned edition, gap/fold and exact-clock conversion controls under [31 temporal and measurement contexts](../../../docs/implementation/31-temporal-and-measurement-contexts.md), without extending in-process frontier into civil time.

## Dependency and authority boundary R128

[Allowed edges and authority checks](../../../docs/implementation/459-r128-module-dependency-and-authority-round-three.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use typed registry edition/core context and qualified numeric operations when needed, receiving external zone/rule evidence from its owning caller rather than taking new platform/clock/storage dependency. Check exact axis, fold and precision before resolved coordinate handoff. Missing admitted rule mapping, ambiguous civil time or incompatible context prevents output; do not infer host timezone or recorded commit from civil timing.

## Implementation evidence packet R133

[Evidence and remaining work](../../../docs/implementation/464-r133-evidence-coverage-and-remaining-work.md#review-and-acceptance). Planned validation: **NotRun**.

V133-CIVIL-FOLD: in synthetic pinned rule edition with local 02:20 observed twice at UTC+02 then +01, explicit folds resolve to 00:20 and 01:20 UTC respectively. Independent offset arithmetic establishes distinct instants; no fold gives AmbiguousTime under this profile. Retain rule edition, precise domain and refused unchosen-fold candidate; no ambient zone or recorded commit semantics.

## Universal type catalog links R141

Entries below add scoped representation, validation and semantic obligations in the [type catalog](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md); no new wire tags or runtime gating changes. Target **NotRun**.

- [TYPE-TIM-001 · Instant](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-001)
- [TYPE-TIM-002 · CivilDate](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-002)
- [TYPE-TIM-003 · OrdinalDate](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-003)
- [TYPE-TIM-004 · CivilTime](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-004)
- [TYPE-TIM-005 · ZonedCivilDateTime](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-005)
- [TYPE-TIM-006 · ElapsedDuration](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-006)
- [TYPE-TIM-007 · CalendarRelativeSpan](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-007)
- [TYPE-TIM-008 · CalendarRuleContext](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-008)
- [TYPE-TIM-009 · RecurrenceOccurrence](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-009)
- [TYPE-TIM-013 · RecordedCommitCoordinate](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md#type-tim-013)


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L95: Dependency and authority boundary R128 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L71: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L41: Implementation handoff R088 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L75: literal candidate | Review context |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L77: Failure decisions R114 | Review section |
| Serialization | L109: literal candidate | Review context |
| Compatibility | L27: Endpoint-version temporal range joins (R073) | Review section |
| Observability | L65: Implementation sign-off evidence R105 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L35: P099 · Contract-level requirement audit (R084) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-B3812DDFFFA60B9DDF4E-813FFB0E44 | 12 | requirement_group |
| REQ-B3812DDFFFA60B9DDF4E-6D2BA34116 | 17 | requirement_group |
| TEST-B3812DDFFFA60B9DDF4E-A2E94225D0 | 22 | evidence_group |
| TEST-B3812DDFFFA60B9DDF4E-E3C1872F0A | 65 | evidence_group |
| TEST-B3812DDFFFA60B9DDF4E-D7459C4D65 | 101 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 148 — exact-value contract reconciliation

This owner-local refinement preserves the previous contract and MSDS coverage audit. It adds scoped obligations without activating a new profile or issuing new format IDs. Interfaces below are semantic handoffs, not a frozen Rust ABI.

### Interface and authority

Consume explicitly scoped temporal axis, precision, rule edition and caller-supplied calendar/zone data; produce exact resolved coordinate or typed refusal. Never fetch clock/host locale or use wall time as recorded transaction frontier.

Controlling and related design paths: [types.md](../../../docs/implementation/crates/types.md) · [85-g1v-embedded-api-and-snapshots.md](../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [M08-composite-and-temporal-types.md](../../../docs/implementation/master-subdesigns/M08-composite-and-temporal-types.md) · [472-r141-universal-data-type-catalog-and-contracts.md](../../../docs/implementation/472-r141-universal-data-type-catalog-and-contracts.md) · [31-temporal-and-measurement-contexts.md](../../../docs/implementation/31-temporal-and-measurement-contexts.md) · [type_id.contract.md](type_id.contract.md) · [type_version.contract.md](type_version.contract.md).

### Normative behaviour and paired verification

**REQ-B3812DDFFFA60B9DDF4E-R148-01.** MUST keep event, observed, recorded frontier, civil and elapsed domains separate; compare only same qualified axis under context. For local zoned time use explicit pinned rules and fold; ambiguity/gap refuse under stated profile rather than defaulting.

**TEST-B3812DDFFFA60B9DDF4E-R148-01 (NotRun; verifies REQ-B3812DDFFFA60B9DDF4E-R148-01).** Under synthetic pinned transition 03:15 local occurs at UTC+02 and +01; explicit fold selects UTC 01:15 or 02:15 respectively. Omitted fold refuses AmbiguousTime; same observed wall time and recorded frontier 9 remain incomparable.

**REQ-B3812DDFFFA60B9DDF4E-R148-02.** MUST preserve exact source precision, rule edition and elapsed/calendar-relative semantics, never silently recompute committed coordinates on rules update. Missing required rule context or unsupported precision/conversion refuses.

**TEST-B3812DDFFFA60B9DDF4E-R148-02 (NotRun; verifies REQ-B3812DDFFFA60B9DDF4E-R148-02).** Under synthetic 23-hour calendar day transition, elapsed 24h from local midnight and next calendar midnight differ by 1h. Change rule edition: stored resolved coordinate unchanged; missing old edition refuses semantic replay, no ambient zone fallback.

### Applicability and open decisions

Temporal context feature F68/G6 independently gated; G1-V first scalar slice does not activate temporal comparison. No clock acquisition, registry installation or transaction commit ownership.

**Open before D4:** Pinned rule identity, qualified calendar conversions and precise temporal codec/oracles across supported profiles require review and runtime evidence.

**Revision history:** R148 adds two scoped mandatory requirements and their paired future acceptance cases. Previous IDs, content and all paths are retained.


## Revision 193 — Remaining source-companion contract reconciliation

Consume a pinned rule/version, local coordinate, explicit resolution policy and coordinate kind. For a local time whose offset candidates yield multiple instants, preserve ambiguity until a separately qualified choice selects one; a gap with zero candidates must not silently adjust. Instant and calendar-relative arithmetic are distinct and depend on explicit resolution/edition; do not consult current clock/zone implicitly. Preserve chosen offset and original context in provenance.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [31-temporal-and-measurement-contexts.md](../../../docs/implementation/31-temporal-and-measurement-contexts.md) · [118-sdl-bitemporal-and-clock-boundary.md](../../../docs/implementation/118-sdl-bitemporal-and-clock-boundary.md) · [87-g1v-resources-errors-and-cv1.md](../../../docs/implementation/87-g1v-resources-errors-and-cv1.md).

**REQ-B3812DDFFFA60B9DDF4E-R193-01.** Temporal admission MUST distinguish zero, one and multiple valid local-to-instant mappings and never silently pick a fold branch.

**TEST-B3812DDFFFA60B9DDF4E-R193-01 (NotRun; verifies REQ-B3812DDFFFA60B9DDF4E-R193-01).** Synthetic local 01:30 with two valid offsets +02:00 and +01:00 yields preceding-day 23:30Z or 00:30Z respectively; no choice gives ambiguity. A gap with zero offsets gives refusal. With explicit qualified choice, preserve selected offset/edition on replay.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Approve exact calendar/zone rule identities, fold/gap selection policy, coordinate representation and temporal codec..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

TIME-RESOLVE1 proposes selector types-time-resolve1. Private exact local epoch-coordinate resolver over provided immutable qualified synthetic offset rule table. L exact signed BigInt seconds and named synthetic chronology/epoch/precision, exact rule edition/zone. Rows [uStart,uEnd) exact BigInt UTC, start<end, contiguous sorted complete expected rule rows, offset exact signed seconds. Independently supplied min/max offset bound for this complete fixture source, validate every row within. Query possible inclusive UTC envelope [L−max,L−min]; require wholly within original verified interval, right endpoint strictly before exclusive final upper. Missing coverage returns private IncompleteRules, not gap. For every complete row solve U=L−offset by existing exact Integer operations; candidate iff start≤U<end, collect and sort distinct exact U. No candidate after complete proof → Gap/no adjustment; one resolves, supplied mismatch invalid; more than one Ambiguous unless explicit chosen exact U from candidates. No cap at two; actual table/grant only. Return complete owned original L/U/offset/precision, rule/zone/chronology edition and selected candidate evidence. No ambient clock/zone, civil parser, leap second, recurrence, actual tzdb import or public Instant codec. Exact replay only original edition, no relabel.

Independent default-off Types local cell selects g1-v baseline nine roles lib,optional,record,scalar,type_descriptor,type_id,type_version,validation,value plus exact named one leaf. No DOC1-TYPED or collection-local1 selector co-selection, no public Value variant. Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none; inherited 46 roles, Types10=56 exact source roles. Native existing x86_64-unknown-linux-gnu edition2021 lib, no dev/build/proc-macro/external/target additions. Independently admitted immutable local synthetic fixture source/registration via Core/Registry; no live registry or public format. Existing original Resource grant via Core reexport, checked measured fallible backing and charged owned copy; scope/profile/stop/current grant before inspection, final complete local transfer recheck. Keep source unchanged, cleanup before refund, unresolved custody retained. No unsafe or mathematical cap; runtime and actual graph NotRun.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [type_descriptor.contract.md](type_descriptor.contract.md) · [31-temporal-and-measurement-contexts.md](../../../docs/implementation/31-temporal-and-measurement-contexts.md).

**REQ-B3812DDFFFA60B9DDF4E-R196-01.** TIME-RESOLVE1 MUST distinguish complete gap, multiple candidate ambiguity and incomplete origin coverage using exact coordinate math.

**TEST-B3812DDFFFA60B9DDF4E-R196-01 (NotRun; verifies REQ-B3812DDFFFA60B9DDF4E-R196-01).** TT01 rows [0,7200) offset3600,[7200,14400) offset0, L8000→4400 or8000. No choice Ambiguous, choose8000 offset0. Reversed offsets 0/3600 give L8000 Gap. L1000 possible outside coverage→IncompleteRules. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-types/src/temporal_context.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): TIME-RESOLVE1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [types.md](../../../docs/implementation/crates/types.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-B3812DDFFFA60B9DDF4E-R197-01.** Preserve exact approved role crates/samueldb-types/src/temporal_context.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-B3812DDFFFA60B9DDF4E-R197-01 (NotRun; verifies REQ-B3812DDFFFA60B9DDF4E-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-types/src/temporal_context.contract.md membership and scope TIME-RESOLVE1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## R235 actual selected local owner integration

Implement private exact synthetic rule-table resolution; validate expected source/zone/chronology/epoch/precision/edition, complete contiguous sorted observed rows and independent min/max offset bounds before candidate interpretation. Exact inclusive envelope must lie within verified half-open original coverage, otherwise IncompleteRules; no candidates only after coverage proof gives Gap. Compute L−offset per row, candidate iff in exact row interval; disjoint ordered UTC rows guarantee strict distinct candidate order. One candidate or explicit matching choice transfers original L, exact U/offset and original rule/edition plus retained complete candidates; multiple without choice returns Ambiguous candidates. No ambient timezone or public temporal format. Isolated TT01 verifies 4400/8000 ambiguity, selected 8000 offset0 and full witness, gap and missing coverage; no live provider activation.

REQ-B3812DDFFFA60B9DDF4E-R235-01 / TEST-B3812DDFFFA60B9DDF4E-R235-01 — runtime observation remains separate from this contract.
