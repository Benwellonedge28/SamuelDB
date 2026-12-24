---
document_id: "SDB-DOC-C44728A2C4B1D22B1E0D"
title: "Rust contract: crates/samueldb-cli/src/output.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 235
status: "draft"
implementation_status: "local-scoped-candidate"
component: "crates/samueldb-cli/src/output.rs"
contract_level: 4
design_path: "crates/samueldb-cli/src/output.contract.md"
implementation_path: "crates/samueldb-cli/src/output.rs"
parent_contract: "docs/implementation/crates/cli.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C44728A2C4B1D22B1E0D-C6867AC191","REQ-C44728A2C4B1D22B1E0D-7DB322AFFE","REQ-C44728A2C4B1D22B1E0D-R152-01","REQ-C44728A2C4B1D22B1E0D-R152-02","REQ-C44728A2C4B1D22B1E0D-R165-01","REQ-C44728A2C4B1D22B1E0D-R193-01","REQ-C44728A2C4B1D22B1E0D-R195-01","REQ-C44728A2C4B1D22B1E0D-R196-01","REQ-C44728A2C4B1D22B1E0D-R196-02","REQ-C44728A2C4B1D22B1E0D-R235-01"]
test_ids: ["TEST-C44728A2C4B1D22B1E0D-1190F25CA0","TEST-C44728A2C4B1D22B1E0D-A430D5F66D","TEST-C44728A2C4B1D22B1E0D-96E7C47316","TEST-C44728A2C4B1D22B1E0D-R152-01","TEST-C44728A2C4B1D22B1E0D-R152-02","TEST-C44728A2C4B1D22B1E0D-R165-01","TEST-C44728A2C4B1D22B1E0D-R193-01","TEST-C44728A2C4B1D22B1E0D-R195-01","TEST-C44728A2C4B1D22B1E0D-R196-01","TEST-C44728A2C4B1D22B1E0D-R196-02","TEST-C44728A2C4B1D22B1E0D-R235-01"]
referenced_requirement_ids: ["F20","F26","F55","F58","P067"]
prior_document_sha256: "b5009040a7ec0d3811b0319f0dbf43c8c70bea458d33560a597643e55b8f3a47"
source_revision: "Rev145"
coverage_status: "R196 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "cd54b451d19eef48b3216226c0d2c3907bb337d2713941985694b2f862618ac8"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-C44728A2C4B1D22B1E0D-C6867AC191","REQ-C44728A2C4B1D22B1E0D-7DB322AFFE"],"dependency":["TEST-C44728A2C4B1D22B1E0D-96E7C47316"],"verification":["TEST-C44728A2C4B1D22B1E0D-96E7C47316"]}}
paired_requirement_tests: [{"requirement":"REQ-C44728A2C4B1D22B1E0D-R152-01","test":"TEST-C44728A2C4B1D22B1E0D-R152-01","status":"NotRun"},{"requirement":"REQ-C44728A2C4B1D22B1E0D-R152-02","test":"TEST-C44728A2C4B1D22B1E0D-R152-02","status":"NotRun"},{"requirement":"REQ-C44728A2C4B1D22B1E0D-R165-01","test":"TEST-C44728A2C4B1D22B1E0D-R165-01","status":"NotRun"},{"requirement":"REQ-C44728A2C4B1D22B1E0D-R193-01","test":"TEST-C44728A2C4B1D22B1E0D-R193-01","status":"NotRun"},{"requirement":"REQ-C44728A2C4B1D22B1E0D-R195-01","test":"TEST-C44728A2C4B1D22B1E0D-R195-01","status":"NotRun"},{"requirement":"REQ-C44728A2C4B1D22B1E0D-R196-01","test":"TEST-C44728A2C4B1D22B1E0D-R196-01","status":"NotRun"},{"requirement":"REQ-C44728A2C4B1D22B1E0D-R196-02","test":"TEST-C44728A2C4B1D22B1E0D-R196-02","status":"NotRun"},{"requirement":"REQ-C44728A2C4B1D22B1E0D-R235-01","test":"TEST-C44728A2C4B1D22B1E0D-R235-01","status":"NotRun"}]
r193_review: {"disposition":"Owner-specific design refinement; D4 held; NotRun","remaining_gate":"Exact selected output formats, buffer accounting, exit mappings and host sink adapter."}
r195_review: {"disposition":"CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun."}
r196_review: {"disposition":"CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun","remaining_gate":"Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun."}
approved_design_scopes: ["CLI0-CATALOG: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-cli/src/output.rs

**Revision 045 P067:** [Candidate refinement](../../../docs/implementation/295-p067-cli-machine-output.md). Existing authority remains controlling.

**Revision 040 controlling candidate:** [Profile](../../../docs/implementation/197-scope-preserving-cli-rest.md) extends the existing contract without changing crate authority.

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-cli/src/output.rs` · **Owner:** [cli authority](../../../docs/implementation/crates/cli.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F20](../../../docs/implementation/features/F20.md), [F26](../../../docs/implementation/features/F26.md), [F55](../../../docs/implementation/features/F55.md), [F58](../../../docs/implementation/features/F58.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Typed operation result/status, requested format and access/redaction policy → stable exact formatted output and exit disposition

This file operates inside the cli boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Separate progress from terminal status, preserve numeric exactness and unknown/denied classifications in machine output, mask before display/logging, no success exit for partial or missing required evidence.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
FormatUnsupported; OutputScopeDenied; Incomplete; OutcomeUnknown.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Exact 12.30 renders with scale; failed confirmation after lost response returns resolvable unknown, not zero exit or leaked input.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Exact carrier projection and advisory metadata (R077)

In exact machine output preserve required typed qualifiers such as decimal scale 4 independently of optional label metadata. Unexpected required unit/version or unsupported union projection refuses; do not strip qualifier, print approximate number or choose receipt-only mode on behalf of the caller.

## Operational command admission and evidence (R080)

CLI-MACHINE1 emits one final result or error envelope for a finite command with terminating LF; progress stays on stderr. A sink failure after closing brace but before flush prevents process success without rewriting the authoritative operation disposition.

## Implementation handoff R085

[Build order and qualification evidence](../../../docs/implementation/416-r085-first-implementation-handoff.md#ops). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

**FinalizeFinite(checked outcome, selected projection, byte budget, sink) → output completion or local failure.** Encode the one complete finite envelope privately under quota, write and flush explicitly; any partial write remains local delivery failure. A complete exact decimal coefficient/scale pair produces one LF-terminated envelope. Failure after a short write cannot change owner disposition or add a second envelope.

## Paired interface R089 · O04

[Integration rule O04](../../../docs/implementation/420-r089-paired-interface-consistency-review.md#o04) · [Counterpart](../../../crates/samueldb-cli/src/main.contract.md).

**O04 consumer ← CLI Main (crates/samueldb-cli/src/main.rs).** Build a single versioned finite projection privately, attempt one delivery and report complete only on successful write and flush. Fixture: exact coefficient and declared scale survive formatted success; short write returns output failure to main, never a synthesized abort or a second success envelope. Dispose projection reservation.

## Implementation acceptance R094-OPS-05

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#ops). This card is proposed; implementation and runtime observation remain unverified.

**CLI-A02.** A finite authorized result with exact decimal coefficient 123450 and scale 4 emits one tagged envelope plus one LF under CLI-MACHINE1. Inject sink failure immediately before final flush: output owner reports failed local delivery and emits no second envelope, while authority's verified result and operation identity remain unchanged.

## End-to-end schedule R098-O05-2

[Implementation schedule O05](../../../docs/implementation/429-r098-end-to-end-implementation-schedules.md#o05) · [Step 1](../../../crates/samueldb-cli/src/main.contract.md#end-to-end-schedule-r098-o05-1) · [Step 3](../../../crates/samueldb-error/src/error.contract.md#end-to-end-schedule-r098-o05-3). Documentary acceptance only; not executed.

**O05 · Deliver.** Format one complete CLI-MACHINE1 envelope for exact decimal coefficient 123450 and scale 4, then write and flush. Inject failure after prefix and before verified completion: no successful output and no second envelope. Release formatting buffer while leaving result authority unchanged.

## Implementation sign-off evidence R103

[Evidence review rules](../../../docs/implementation/434-r103-implementation-signoff-evidence.md#how-to-sign-off). Design only; NotRun.

**Finite-output signoff.** Capture raw emitted bytes, successful flush marker and independent owner disposition for a safe test result with exact decimal coefficient/scale. Force short write or flush failure and verify no second envelope, non-success delivery classification and unchanged owner commit. A successful process exit is not sole proof of complete lossless output.

## Build prerequisites and handoff R108

[Module dependency and integration rules](../../../docs/implementation/439-r108-module-prerequisites-and-build-handoffs.md#build-in-dependency-order). Design only; NotRun.

**Build cut:** Receive checked CLI status/operation receipt through existing core/client routes and versioned exact value representation, then apply allowed projection and bounded render before sink delivery. Renderer has no transaction mutation or retry authority. An unrepresentable exact value or failed flush cannot yield a successful finite result and cannot relabel a committed operation as aborted.

## Failure decisions R113

[Effect, cleanup and retry rules](../../../docs/implementation/444-r113-failure-decisions-round-two.md#decide-from-evidence). Design only; NotRun.

**Failure decisions:** Unsupported required output format refuses before dispatch via CLI, with no owner effect. After a known committed response, a short write or failed flush is local delivery failure, not rollback; release formatting quota with no second envelope. When the disposition is unknown, response rendering cannot resolve it: consult original authorized owner lookup, never re-execute to obtain prettier output.

## Master clause reconciliation R120 M51-005

[Pinned master clause M51-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L3009-L3009) · [Reconciliation register](../../../docs/implementation/451-r120-pinned-master-clause-reconciliation-round-four.md#m51-005). Reviewed-partial; design only, runtime NotRun.

Versioned CLI machine interface shall preserve exact typed values, owner dispositions and delivery failure distinctions across compatible revisions. Additive optional diagnostics must remain distinguishable from required fields; an older incompatible projection refuses rather than rounding, stripping required qualifiers or replacing unresolved with abort. A parser reading finite prefix is not evidence of complete compatible output.

## Release qualification relevance R122

[Named release boundaries](../../../docs/implementation/453-r122-master-dispositions-and-qualified-release-gates.md#named-release-boundaries). Design only; runtime NotRun.

**Release relevance:** CLI-MACHINE1 finite machine output is its own adapter qualification and not a prerequisite for direct Rust G1-V. Need exact typed output and exit-state evidence, e.g. preserved scale in the admitted carrier and short-flush failure independent of owner result. Unsupported profile refuses before owner work where applicable; no downgrade, no success on partial output, and no false owner abort.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

**Dependency/authority guard:** CLI receives checked exact owner result over existing core/client path and bounded projection state, not transaction or WAL internals to fill missing dispositions. Preserve representation and output status separately; unsupported finite encoding refuses without rounding or causing a new owner invocation after sink loss.

## Implementation evidence packet R131

[Packet instructions and review order](../../../docs/implementation/462-r131-first-build-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

**First-build evidence:** CLI-MACHINE1 is separate optional adapter. If G1-V value fixture surfaces through a later admitted CLI path, compare primary typed value and complete tagged finite output bytes separately against independent oracle; never assume host DEC scale presentation is in canonical CV1 when profile excludes it. Record failing sink with owner result retained. Until independently qualified leave CLI profile unrun/unsupported.

## Large exact-number implementation contracts R140

[Wide-number scope and evidence](../../../docs/implementation/471-r140-large-exact-number-implementation-contracts.md#ready-to-implement-reference-path). These are design obligations; target execution **NotRun**.

### LN-API-014

**Cli machine typed.**

- **Input and exact expected result:** In separately qualified CLI-MACHINE1/SDK-O1 exact carrier fixture, tagged Decimal coefficient 123450 and scale 4 stays 123450/4 in one complete UTF-8 envelope plus LF. Rational 1/3 remains reduced numerator/positive denominator, never float.
- **Scope, failure and reviewer evidence:** Insufficient output bound or failed flush is an explicit local failure and no complete successful terminal output; already decided owner work unchanged. Capture raw safe fixture envelope, flush state and owner evidence separately.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L11: Inputs, outputs and ownership | Review section |
| Ownership | L11: Inputs, outputs and ownership | Review section |
| Does not own | L93: Dependency and authority boundary R129 | Review section |
| Requirements | L16: Behavior and invariants | Review section |
| Invariants | L16: Behavior and invariants | Review section |
| Dependencies | L69: Build prerequisites and handoff R108 | Review section |
| Data model | L12: literal candidate | Review context |
| Interfaces | L11: Inputs, outputs and ownership | Review section |
| Behaviour | L16: Behavior and invariants | Review section |
| Integration | L39: Implementation handoff R085 | Review section |
| Concurrency | L14: literal candidate | Review context |
| Scalability | L43: literal candidate | Review context |
| Determinism | L103: literal candidate | Review context |
| Resource safety | L21: Failure and safety | Review section |
| Security | L21: Failure and safety | Review section |
| Errors | L21: Failure and safety | Review section |
| Recovery | L75: Failure decisions R113 | Review section |
| Serialization | L12: literal candidate | Review context |
| Compatibility | L87: Release qualification relevance R122 | Review section |
| Observability | L35: Operational command admission and evidence (R080) | Review section |
| Testing | L26: Observable acceptance | Review section |
| Acceptance criteria | L26: Observable acceptance | Review section |
| Traceability | L8: literal candidate | Review context |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-C44728A2C4B1D22B1E0D-C6867AC191 | 16 | requirement_group |
| REQ-C44728A2C4B1D22B1E0D-7DB322AFFE | 21 | requirement_group |
| TEST-C44728A2C4B1D22B1E0D-1190F25CA0 | 26 | evidence_group |
| TEST-C44728A2C4B1D22B1E0D-A430D5F66D | 63 | evidence_group |
| TEST-C44728A2C4B1D22B1E0D-96E7C47316 | 99 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/cli.md](../../../docs/implementation/crates/cli.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L40–45, Implementation handoff R085; L44: **FinalizeFinite(checked outcome, selected projection, byte budget, sink) → output completion or local failure.** Encode the one complete finite envelope privately under quota, write and flush explicitly; any partial write remains local delivery failure. A complete exact decimal coefficient/scale pair produces one LF-terminated envelope. Failure after a short write cannot change owner disposition or add a second envelope. | Review applicability and completeness |
| Required behaviour | L17–21, Behavior and invariants; L18: Separate progress from terminal status, preserve numeric exactness and unknown/denied classifications in machine output, mask before display/logging, no success exit for partial or missing required evidence.; existing IDs REQ-C44728A2C4B1D22B1E0D-C6867AC191, REQ-C44728A2C4B1D22B1E0D-7DB322AFFE | Review applicability and completeness |
| Ownership/dependency | L94–99, Dependency and authority boundary R129; L98: **Dependency/authority guard:** CLI receives checked exact owner result over existing core/client path and bounded projection state, not transaction or WAL internals to fill missing dispositions. Preserve representation and output status separately; unsupported finite encoding refuses without rounding or causing a new owner invocation after sink loss.; existing IDs TEST-C44728A2C4B1D22B1E0D-96E7C47316 | Review applicability and completeness |
| Failure/recovery | L76–81, Failure decisions R113; L80: **Failure decisions:** Unsupported required output format refuses before dispatch via CLI, with no owner effect. After a known committed response, a short write or failed flush is local delivery failure, not rollback; release formatting quota with no second envelope. When the disposition is unknown, response rendering cannot resolve it: consult original authorized owner lookup, never re-execute to obtain prettier output. | Review applicability and completeness |
| Acceptance evidence | L100–105, Implementation evidence packet R131; L104: **First-build evidence:** CLI-MACHINE1 is separate optional adapter. If G1-V value fixture surfaces through a later admitted CLI path, compare primary typed value and complete tagged finite output bytes separately against independent oracle; never assume host DEC scale presentation is in canonical CV1 when profile excludes it. Record failing sink with owner result retained. Until independently qualified leave CLI profile unrun/unsupported.; existing IDs TEST-C44728A2C4B1D22B1E0D-96E7C47316 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-C44728A2C4B1D22B1E0D-C6867AC191, REQ-C44728A2C4B1D22B1E0D-7DB322AFFE and existing verification identifiers TEST-C44728A2C4B1D22B1E0D-96E7C47316 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

### Independently reconciled authority clarification

For a finite CLI-MACHINE1 result, project the authoritative typed result or failure into the existing versioned single-object output envelope and separate diagnostic stream, without turning an adapter status into proof of authority.

Related controlling paths: [295-p067-cli-machine-output.md](../../../docs/implementation/295-p067-cli-machine-output.md) · [197-scope-preserving-cli-rest.md](../../../docs/implementation/197-scope-preserving-cli-rest.md) · [196-sdk-opaque-operation-and-reconnect.md](../../../docs/implementation/196-sdk-opaque-operation-and-reconnect.md).


**REQ-C44728A2C4B1D22B1E0D-R152-01.** MUST keep typed lexical decimal coefficient and scale through machine output while confining diagnostics to stderr and emitting the one terminal JSON object with its LF delimiter.

**TEST-C44728A2C4B1D22B1E0D-R152-01 (NotRun; verifies REQ-C44728A2C4B1D22B1E0D-R152-01).** NotRun: supply exact coefficient 1234500 and scale 4 plus a progress warning; assert one UTF-8 object with the same typed fields, LF, and warning only on stderr.

**REQ-C44728A2C4B1D22B1E0D-R152-02.** MUST report a failed terminal flush as local output failure, preserving the committed operation state rather than advertising a database rollback or a new mutation retry.

**TEST-C44728A2C4B1D22B1E0D-R152-02 (NotRun; verifies REQ-C44728A2C4B1D22B1E0D-R152-02).** NotRun: obtain a committed receipt then inject stdout flush failure; assert output failure handling and resolver recovery using the original key with one committed effect.

**Applicability:** Finite --output=typed-json-v1 profile only; interactive and streaming formats must rely on their own separately defined contracts.

**Open before D4:** Operating-system stdout and stderr behavior, exact exit mapping in the activated adapter, and wire authority integration still need independent execution evidence.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 165 — Parallel owner-contract reconciliation

Conditional presentation/test contract only. Existing G1-V, D1C-ID1, archive-id1 and protected/remote gates remain unchanged; no new CLI/server/SDK/test selection. Encode typed exact result metadata without replacing numeric scale or unknown evidence with zero. Output a qualified read-only inspection distinctly from current serving Ready and verified durable terminal; report failed delivery separately from owner outcome. No actual serialization version or wire tags assigned.

Controlling design references: [status.contract.md](commands/status.contract.md) · [restore.contract.md](commands/restore.contract.md) · [95-d1c-h1-exact-target-restore.md](../../../docs/implementation/95-d1c-h1-exact-target-restore.md).

**REQ-C44728A2C4B1D22B1E0D-R165-01.** MUST preserve typed status and exact values through presentation without inferring success from rendering.

**TEST-C44728A2C4B1D22B1E0D-R165-01 (NotRun; verifies REQ-C44728A2C4B1D22B1E0D-R165-01).** Proposed NotRun: render 12.30 with UnknownOutcome and separately read-only target F/H; keep exact scale and distinct states, no success exit from unknown.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 193 — Remaining source-companion contract reconciliation

Keep the typed terminal record immutable once projected; bound the output encoder by actual permitted values and retain its own progress independent of database outcome. On partial sink write, terminate local delivery without appending a contradictory success marker or retrying the effect. Numeric values remain their admitted exact type, not floating approximations.

Controlling design references: [cli.md](../../../docs/implementation/crates/cli.md) · [status.contract.md](commands/status.contract.md) · [query.contract.md](commands/query.contract.md).

**REQ-C44728A2C4B1D22B1E0D-R193-01.** Partial output must never assert successful complete delivery or reclassify the owner result.

**TEST-C44728A2C4B1D22B1E0D-R193-01 (NotRun; verifies REQ-C44728A2C4B1D22B1E0D-R193-01).** Owner result contains integer 9007199254740993; failing sink after first chunk must retain exact encoded prefix and local delivery failure with owner completion unchanged, no second database dispatch.

**Design handoff disposition:** Owner-specific design refinement; D4 held; NotRun.

**Remaining qualification gate:** Exact selected output formats, buffer accounting, exit mappings and host sink adapter..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 195 — Candidate design closure

### CLI0-CATALOG selected local contract

Own fixed typed presentation descriptor with group, capability category, ordered list of known future operation mode enum values and executable=false, or bounded parse disposition WrongArity/UnknownGroup/UnsupportedVerb. Copy only declared enum data (static mode storage may be borrowed); no caller token echo, actual receipts, diagnostics, JSON serializer, sink or terminal effect. Distinguish catalogue success from operational outcome by separate types.

Controlling design references: [cli.md](../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [197-scope-preserving-cli-rest.md](../../../docs/implementation/197-scope-preserving-cli-rest.md) · [295-p067-cli-machine-output.md](../../../docs/implementation/295-p067-cli-machine-output.md) · [backup.contract.md](commands/backup.contract.md) · [cluster.contract.md](commands/cluster.contract.md) · [database.contract.md](commands/database.contract.md) · [diagnostics.contract.md](commands/diagnostics.contract.md) · [query.contract.md](commands/query.contract.md) · [restore.contract.md](commands/restore.contract.md) · [schema.contract.md](commands/schema.contract.md) · [status.contract.md](commands/status.contract.md) · [user.contract.md](commands/user.contract.md) · [mod.contract.md](commands/mod.contract.md) · [lib.contract.md](lib.contract.md).

**REQ-C44728A2C4B1D22B1E0D-R195-01.** Presentation MUST not reclassify a catalog shape as actual execution or leak raw tokens.

**TEST-C44728A2C4B1D22B1E0D-R195-01 (NotRun; verifies REQ-C44728A2C4B1D22B1E0D-R195-01).** Valid restore describe returns static descriptor with executable=false and mode order Inspect/Stage/Promote/Resolve, no stage IDs. Invalid long secret-like token returns UnknownGroup without echo or raw count.

**Design handoff disposition:** CLI0-CATALOG scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Approve this exact design-only candidate; actual source, graph, runtime and tests remain NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved scope and precedence.


## Revision 196 — Approved Rev195 design scope

Source companion crates/samueldb-cli/src/output.contract.md is owner-approved as scoped D4 only for the exact Rev195 cell(s): CLI0-CATALOG. Apply the existing Rev195 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [cli.md](../../../docs/implementation/crates/cli.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-C44728A2C4B1D22B1E0D-R196-01.** Preserve exact approved role crates/samueldb-cli/src/output.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-C44728A2C4B1D22B1E0D-R196-01 (NotRun; verifies REQ-C44728A2C4B1D22B1E0D-R196-01).** RV196-APPROVAL: compare exact crates/samueldb-cli/src/output.contract.md membership and scope CLI0-CATALOG with pinned Rev195 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev195 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 196 — Candidate design closure

CLI1 output owns mapping exact accepted static descriptor to ordered ASCII fragments catalog-v1/group/category/modes/executable=false/LF. Sink progress and process code remain main responsibility. No dynamic caller-token serialization or use of operational typed-json-v1. Fixed literals and comma separators, no heap output buffer.

Controlling design references: [cli.md](../../../docs/implementation/crates/cli.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [lib.contract.md](lib.contract.md) · [mod.contract.md](commands/mod.contract.md) · [backup.contract.md](commands/backup.contract.md) · [cluster.contract.md](commands/cluster.contract.md) · [database.contract.md](commands/database.contract.md) · [diagnostics.contract.md](commands/diagnostics.contract.md) · [query.contract.md](commands/query.contract.md) · [restore.contract.md](commands/restore.contract.md) · [schema.contract.md](commands/schema.contract.md) · [status.contract.md](commands/status.contract.md) · [user.contract.md](commands/user.contract.md) · [main.contract.md](main.contract.md) · [295-p067-cli-machine-output.md](../../../docs/implementation/295-p067-cli-machine-output.md) · [197-scope-preserving-cli-rest.md](../../../docs/implementation/197-scope-preserving-cli-rest.md).

**REQ-C44728A2C4B1D22B1E0D-R196-02.** CLI1 inherited output role MUST preserve its CLI0 catalog-only authority and exact output boundary.

**TEST-C44728A2C4B1D22B1E0D-R196-02 (NotRun; verifies REQ-C44728A2C4B1D22B1E0D-R196-02).** CLI1-INHERIT-output: compare this exact role result against original CLI0 descriptor/parse behavior; native caller cannot widen it or turn metadata into a dispatch; unchanged selected library alone remains valid.

**Design handoff disposition:** CLI1-CATALOG-BIN scoped D4 design candidate; approval pending; NotRun.

**Remaining gate:** Owner approval of exact selected design-only scope; separate actual source, toolchain/graph/Safe Rust and acceptance evidence NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.

## Revision 235 — Typed catalogue metadata only

**REQ-C44728A2C4B1D22B1E0D-R235-01.** Describe returns private-field immutable CommandShape group, category, static mode slice and executable=false by construction. Refusal exact typed local enum no raw token echo, DB status or receipt.

**TEST-C44728A2C4B1D22B1E0D-R235-01 (NotRun; verifies REQ-C44728A2C4B1D22B1E0D-R235-01).** Restore descriptor exact ordered modes and invalid token bounded refusal.

Historical design body is preserved. Actual scoped local compilation/tests and repository integration evidence are separate from live readiness and production qualification.
