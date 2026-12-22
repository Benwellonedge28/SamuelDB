---
document_id: "SDB-DOC-99BB761FACBA68381D9E"
title: "Build closure and Safe Rust acceptance cases"
document_type: "subsystem-contract"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/ci-cd/BUILD-CASES"
contract_level: 1
design_path: "docs/ci-cd/BUILD-CASES.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: ["BLD-001","BLD-002","BLD-003","BLD-004","BLD-005","BLD-006","BLD-007","BLD-008","BLD-009","BLD-010","BLD-011","BLD-012","BLD-013","BLD-014","BLD-015","BLD-016","BLD-017","BLD-018","BLD-019","BLD-020","BLD-021","BLD-022"]
prior_document_sha256: "84d909cb65ced3f06481bfb945b14e4cd3afed37011bf8c21eb5b1cfad8563c5"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "a81c664d7ca4f45789f3fd22c1a893855ea6a1edd5c0aa695e864711befd5c5c"
coverage_review: {"role":"subsystem-contract","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# Build closure and Safe Rust acceptance cases

**Revision 137 · design only · NotRun.** One documentary acceptance case for each original control. Paired controls use synthetic state and do not involve an actual GitHub run, target, publish channel or credential. Read [evidence custody and inter-workflow cases](ACCEPTANCE.md).

## CASE-BLD-001

[Controlling requirement BLD-001](BUILD.md#bld-001). **NotRun.**

- **Paired fixture:** Freeze synthetic cell G as source S, lock L, approved compiler C, exact packages, mode, default-feature setting, host H, target T and all selected kinds; in control retain all except leave C's pinned digest absent
- **Expected observations:** Independent cell-key reconstruction accepts fully specified G for evidence collection only; the altered G is blocked before resolution, not inferred from executable name
- **Reviewer evidence:** Retain canonical frozen tuple and missing-field refusal, actual source/profile status and zero compiler invocations in rejected preflight; NotRun.

## CASE-BLD-002

[Controlling requirement BLD-002](BUILD.md#bld-002). **NotRun.**

- **Paired fixture:** List minimal G1-V cell and independently declared optional profile cell O with complete evidence obligations; control replace O's independent entry with a single all-features result while O remains required
- **Expected observations:** Independent support-set comparison finds both exact cells in positive matrix; control leaves O unverified and cannot count all-features as proof of O's distinct closure
- **Reviewer evidence:** Retain approval-derived supported combinations, required-versus-present cell identities and precise missing-O reason; no profile or target activated; NotRun.

## CASE-BLD-003

[Controlling requirement BLD-003](BUILD.md#bld-003). **NotRun.**

- **Paired fixture:** Synthetic graph lists source-scoped target unit U with descriptors, features and dependency kind, plus host build unit H corroborated by actual unit evidence; control removes H from declared resolve while it remains actually consumed
- **Expected observations:** Independent set intersection/difference detects exact accounted roles in baseline and undeclared executed H in control. Package display names alone are insufficient
- **Reviewer evidence:** Retain resolved source/checksum/role/features and emitted unit manifest, mismatch of H and nonpassing cell; no inferred source review from compilation; NotRun.

## CASE-BLD-004

[Controlling requirement BLD-004](BUILD.md#bld-004). **NotRun.**

- **Paired fixture:** A synthetic required test target consumes dev helper D whose exact source/closure is reviewed separately from normal library L; control changes D to unresolved/unreviewed source with same ordinary L build proof
- **Expected observations:** Independent target-kind ledger accepts only the qualified normal and reviewed test closures; affected test stage blocks while unchanged ordinary proof cannot rescue it
- **Reviewer evidence:** Retain target-kind list including separately selected fuzz/tool roles if declared, dev edge identity and no passing test disposition from library compilation; NotRun.

## CASE-BLD-005

[Controlling requirement BLD-005](BUILD.md#bld-005). **NotRun.**

- **Paired fixture:** Host H and target T select different source branches; baseline admits reviewed cfg branch safe_target and separately reviewed host branch. Control switches just a build-emitted cfg so T selects previously excluded native_path requiring forbidden proof
- **Expected observations:** Independent predicate evaluation and actual input audit map each selected program branch to correct role; control includes unqualified selected branch even with old hosts/toolchain same
- **Reviewer evidence:** Retain exact cfg/target properties and resolved source/input inventory with explicit uncovered path reason; no newly supported target or alternate selection; NotRun.

## CASE-BLD-006

[Controlling requirement BLD-006](BUILD.md#bld-006). **NotRun.**

- **Paired fixture:** Resolve approved minimal profile alone and approved composed profile separately; baseline optional provider feature appears only for composition. Control modify only a default feature edge to pull optional provider into minimal resolve
- **Expected observations:** Independent feature-cause trace shows reviewed opt-in separately and detects forbidden widening of default. A passing composition build cannot rescue default
- **Reviewer evidence:** Retain per-cell features and provenance path, explicit baseline rejection without silently editing feature selection; NotRun.

## CASE-BLD-007

[Controlling requirement BLD-007](BUILD.md#bld-007). **NotRun.**

- **Paired fixture:** Freeze exact synthetic lock with source and checksum for crate K, then run pinned resolution using unchanged lock. Control same display name/version but different checksum or source expected under locked resolution policy
- **Expected observations:** Independent lock substance digest confirms baseline stable and control changed effective identity; no regeneration/implicit fix qualifies review
- **Reviewer evidence:** Retain lock digest before/after, source mismatch and no persisted lock rewrite in blocked trial; NotRun.

## CASE-BLD-008

[Controlling requirement BLD-008](BUILD.md#bld-008). **NotRun.**

- **Paired fixture:** Opaque-looking safe method derives from individually reviewed dependency source and exact active branches in baseline; control introduces a safe-looking wrapper around a deliberately unavailable unreviewed helper source
- **Expected observations:** Independent closure reviewer follows enabled actual source transitively and finds baseline fully inspectable versus opaque required edge; compilation by itself isn't closure proof
- **Reviewer evidence:** Retain provenance/source and branch review, unresolved helper identity and no qualification result for its cell; NotRun.

## CASE-BLD-009

[Controlling requirement BLD-009](BUILD.md#bld-009). **NotRun.**

- **Paired fixture:** For synthetic cell select library, example and build-script roots each with effective crate-root forbid unsafe_code; control keeps library unchanged but omits effective forbid from selected example root
- **Expected observations:** Independent root inventory and effective lint assertions expect matching protection for each selected root and block example omission despite library passing
- **Reviewer evidence:** Retain root paths, inheritance/lint evidence and per-target evidence gaps; textual grep does not count, no profile proof from partial lint; NotRun.

## CASE-BLD-010

[Controlling requirement BLD-010](BUILD.md#bld-010). **NotRun.**

- **Paired fixture:** An approved host macro emits only reviewed safe generated Rust for target; control same macro invocation changes one expansion fixture to contain forbidden unsafe or native glue
- **Expected observations:** Independent source/expansion and compiler-lint review checks actual consumed expansion; changed expansion blocks even if authored target source identical
- **Reviewer evidence:** Retain macro role, exact host closure, input/output hashes and expanded refusal location. No compiled success from the target's clean authored source; NotRun.

## CASE-BLD-011

[Controlling requirement BLD-011](BUILD.md#bld-011). **NotRun.**

- **Paired fixture:** Reviewed build script emits declared cfg plus no unexpected link inputs. Control alter only emitted directives to reference an unqualified fixture native object
- **Expected observations:** Independent actual directive/linked-input audit confirms authorized baseline and rejects changed linkage, even though same Rust root compiles on another cell
- **Reviewer evidence:** Retain build script source/host identity, emitted directives and object provenance or refusal; no launch of unapproved native components; NotRun.

## CASE-BLD-012

[Controlling requirement BLD-012](BUILD.md#bld-012). **NotRun.**

- **Paired fixture:** Synthetic template generates reviewed Rust R that is consumed via approved include and logged with producer digest. Control actual target adds one consumed generated Rust input absent from declared inventory
- **Expected observations:** Independent source-consumer graph matches all baseline outputs; control unresolved consumed file blocks despite generated status and lack of check-in
- **Reviewer evidence:** Retain consumed-output list with exact digests and source-owner role; separately verify companion policy where planned paths apply, no exception from temporary status; NotRun.

## CASE-BLD-013

[Controlling requirement BLD-013](BUILD.md#bld-013). **NotRun.**

- **Paired fixture:** Artifact's link trace contains pinned trusted platform inputs and reviewed Rust project dependencies. Control introduce one native wrapper/archive from a project dependency under otherwise identical artifact type
- **Expected observations:** Independent provenance map classifies platform vs project inputs, allows admitted baseline and refuses unqualified native object. Symbol count alone is inconclusive
- **Reviewer evidence:** Retain host/target link material, trusted-boundary justification and actual refused project input with no qualification or entry deployment; NotRun.

## CASE-BLD-014

[Controlling requirement BLD-014](BUILD.md#bld-014). **NotRun.**

- **Paired fixture:** In independent negative-gate fixture suite use review-qualified safe source-generated-link baseline, then add prohibited source construct, expanded unsafe or unreviewed linker edge in separate unchanged-model variants
- **Expected observations:** Independent check maps each variant to the corresponding real gate, baseline passes this selected check only, each negative must refuse and be attributed correctly. Rejection before a designated gate is not evidence that the exercised check works
- **Reviewer evidence:** Retain test case/control mapping, applicable diagnostics and independent review of checked paths; no unsafe contender admitted and harness itself remains NotRun.

## CASE-BLD-015

[Controlling requirement BLD-015](BUILD.md#bld-015). **NotRun.**

- **Paired fixture:** Use pinned standard-library/OS calling boundary through allowed safe APIs; control wrap an unqualified in-process FFI helper in a public safe Rust interface and call it claimed platform
- **Expected observations:** Independent trust classification retains platform exclusion in baseline and rejects helper as project closure, not permitted out-of-process boundary. No zero-unsafe-machine-code conclusion follows
- **Reviewer evidence:** Retain exact trusted toolchain/platform scope, helper classification and refusal, no new authority or approved external service inferred; NotRun.

## CASE-BLD-016

[Controlling requirement BLD-016](BUILD.md#bld-016). **NotRun.**

- **Paired fixture:** Pre-provision exact pinned compiler/targets and locked vendor package sources, disable network and resolve/build only from reviewed evidence inputs. Control remove one required target/build helper's prepared source
- **Expected observations:** Independent required-input set predicts offline positive has closure and missing-helper control blocks without download. Online retry not accepted as offline qualification
- **Reviewer evidence:** Retain provisioned checksum list, actual no-network evidence and missing helper failure, no network access or silent lock change on negative; NotRun.

## CASE-BLD-017

[Controlling requirement BLD-017](BUILD.md#bld-017). **NotRun.**

- **Paired fixture:** Repeat selected build with identical compiler/Cargo/components/external qualified tool identities, then change one selected target component digest with version display unchanged
- **Expected observations:** Independent identity oracle matches baseline repeat and rejects changed component as different basis. Runtime/compile output similarity cannot replace toolchain equality record
- **Reviewer evidence:** Retain component/toolchain digests, original fixture selection and exact mismatch; no previous proof inherited by modified toolchain; NotRun.

## CASE-BLD-018

[Controlling requirement BLD-018](BUILD.md#bld-018). **NotRun.**

- **Paired fixture:** Two independently started cells with identical frozen inputs produce matching declared graph/link/build artifacts after explicitly admitted metadata normalization. Control change only generated semantic input while keeping executable filename fixed
- **Expected observations:** Independent comparison expects equal baselines and detects meaningful diff despite same name. Report exact divergence instead of extending metadata exclusion after observing it
- **Reviewer evidence:** Retain repeated-run identities, prepared normalization rules, raw and accepted digests plus control difference; no runtime equivalence or consumer release implied; NotRun.

## CASE-BLD-019

[Controlling requirement BLD-019](BUILD.md#bld-019). **NotRun.**

- **Paired fixture:** Explicit G1-V minimal cell includes typed local volatile prerequisites only. Control same request/build identity except feature drift includes durable/WAL or a frontend port by default
- **Expected observations:** Independent profile capability matrix accepts narrow vector of prerequisites and rejects unauthorized default drift. No SQL/SDL/wire/durability or LV1–LV8 behavior proof from compile-only cell
- **Reviewer evidence:** Retain actual selected dependency closure, absence checks and refused widening, with no durable open or default activation; NotRun.

## CASE-BLD-020

[Controlling requirement BLD-020](BUILD.md#bld-020). **NotRun.**

- **Paired fixture:** Freeze separately qualified later optional-profile and G1-V cells; control provide only G1-V positive build result for later cell while omitting its host/target closure
- **Expected observations:** Independent profile map treats later evidence as missing, not automatically inherited. Default typed proof stays scoped; optional unavailable remains disabled
- **Reviewer evidence:** Retain per-profile matrix labels/digests and no later capability enabled, using safe Unsupported rather than weaker provider fallback; NotRun.

## CASE-BLD-021

[Controlling requirement BLD-021](BUILD.md#bld-021). **NotRun.**

- **Paired fixture:** Submit a complete accurately labeled synthetic evidence packet with resolution/compile versus runtime status separate. Control replace an absent runtime result with a design-worksheet or ZIP verification labeled as passing runtime
- **Expected observations:** Independent evidence parser/oracle accepts accurate scope labeling only; refuses fabricated passing behavior status. A design check never certifies compilation either
- **Reviewer evidence:** Retain source type, exact cell and status distinctions; no runtime or trusted proof minted from documentary fixtures; NotRun.

## CASE-BLD-022

[Controlling requirement BLD-022](BUILD.md#bld-022). **NotRun.**

- **Paired fixture:** Update one reviewed host macro dependency only in cell A, while cell B independent resolved units and generated inputs remain unchanged. Control carry old A attestation forward despite changed macro digest
- **Expected observations:** Independent affected-cell graph invalidates A, retaining B only when its equivalence is established from evidence; changed or uncertain common impact blocks affected proof
- **Reviewer evidence:** Retain old/new resolved/input identities and invalidation reason, no reuse of prior compile result as proof for changed scope; NotRun.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L123: literal candidate | Review context |
| Scope | L11: literal candidate | Review context |
| Ownership | L99: literal candidate | Review context |
| Does not own | L18: literal candidate | Review context |
| Requirements | L7: literal candidate | Review context |
| Definitions | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Design principles | L121: literal candidate | Review context |
| Invariants | L170: literal candidate | Review context |
| Architecture | L49: literal candidate | Review context |
| File structure | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | L25: literal candidate | Review context |
| Data model | L11: literal candidate | Review context |
| Interfaces | L42: literal candidate | Review context |
| Behaviour | L99: literal candidate | Review context |
| Algorithms | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| State management | L34: literal candidate | Review context |
| Integration | L97: literal candidate | Review context |
| Concurrency | L9: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Performance | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L11: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L1: Build closure and Safe Rust acceptance cases | Review section |
| Privacy | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Errors | L11: literal candidate | Review context |
| Reliability | L130: literal candidate | Review context |
| Recovery | L130: literal candidate | Review context |
| Persistence | L153: literal candidate | Review context |
| Serialization | L154: literal candidate | Review context |
| Compatibility | L11: literal candidate | Review context |
| Extensibility | L17: literal candidate | Review context |
| Configuration | L9: literal candidate | Review context |
| Observability | L10: literal candidate | Review context |
| Interoperability | L123: literal candidate | Review context |
| Compliance | L57: literal candidate | Review context |
| Testing | L1: Build closure and Safe Rust acceptance cases | Review section |
| Implementation plan | L7: literal candidate | Review context |
| Acceptance criteria | L1: Build closure and Safe Rust acceptance cases | Review section |
| Traceability | L7: literal candidate | Review context |
| Design decisions | L35: literal candidate | Review context |
| Risks | L81: literal candidate | Review context |
| Open issues | L7: literal candidate | Review context |
| References | L7: literal candidate | Review context |
| Revision history | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |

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
