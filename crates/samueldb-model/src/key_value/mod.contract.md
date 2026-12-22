---
document_id: "SDB-DOC-30B1BC8E12EFDDE88616"
title: "Rust contract: crates/samueldb-model/src/key_value/mod.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 5
package_revision: 194
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-model/src/key_value/mod.rs"
contract_level: 4
design_path: "crates/samueldb-model/src/key_value/mod.contract.md"
implementation_path: "crates/samueldb-model/src/key_value/mod.rs"
parent_contract: "docs/implementation/crates/model.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-30B1BC8E12EFDDE88616-813FFB0E44","REQ-30B1BC8E12EFDDE88616-6D2BA34116","REQ-30B1BC8E12EFDDE88616-R153-01","REQ-30B1BC8E12EFDDE88616-R153-02","REQ-30B1BC8E12EFDDE88616-R194-01"]
test_ids: ["TEST-30B1BC8E12EFDDE88616-A2E94225D0","TEST-30B1BC8E12EFDDE88616-1559B87472","TEST-30B1BC8E12EFDDE88616-462CB555EF","TEST-30B1BC8E12EFDDE88616-R153-01","TEST-30B1BC8E12EFDDE88616-R153-02","TEST-30B1BC8E12EFDDE88616-R194-01"]
referenced_requirement_ids: ["F15","F16","F38","F39","P099"]
prior_document_sha256: "361dedb36941d442f4e00460a84e6799d31c53112a81f751ece6c455d962944e"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "50b07211d96fd62b671951f5fbcb14e05fe8b072e4a3a90a28e80b58559d211a"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-30B1BC8E12EFDDE88616-813FFB0E44","REQ-30B1BC8E12EFDDE88616-6D2BA34116"],"dependency":["TEST-30B1BC8E12EFDDE88616-462CB555EF"],"verification":["TEST-30B1BC8E12EFDDE88616-462CB555EF"]}}
paired_requirement_tests: [{"requirement":"REQ-30B1BC8E12EFDDE88616-R153-01","test":"TEST-30B1BC8E12EFDDE88616-R153-01","status":"NotRun"},{"requirement":"REQ-30B1BC8E12EFDDE88616-R153-02","test":"TEST-30B1BC8E12EFDDE88616-R153-02","status":"NotRun"},{"requirement":"REQ-30B1BC8E12EFDDE88616-R194-01","test":"TEST-30B1BC8E12EFDDE88616-R194-01","status":"NotRun"}]
r194_review: {"disposition":"SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure","remaining_gate":"Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence."}
---

# Rust contract: crates/samueldb-model/src/key_value/mod.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-model/src/key_value/mod.rs` · **Owner:** [model authority](../../../../docs/implementation/crates/model.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F15](../../../../docs/implementation/features/F15.md), [F16](../../../../docs/implementation/features/F16.md), [F38](../../../../docs/implementation/features/F38.md), [F39](../../../../docs/implementation/features/F39.md). [Inventory](../../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Consume owning crate configuration, typed module outputs and feature flags → documented Rust façade or namespace; no runtime side effects on import.

This file operates inside the model boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Expose only owned stable surface for model; bind declared sibling modules (entry, namespace), keep private validators and providers out of public re-exports; use allowlisted feature configuration.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Unknown/unqualified feature reports Unsupported; no foreign ABI, hidden I/O, broad re-export or implicit runtime capability.

**Safe Rust only:** enforce [P-SAFE](../../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** Compile minimal and eligible feature sets, verify intended exports against contract, and ensure unsupported providers do not become live by importing façade.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Model façade, authority and relational binding (R082)

Make bound exact lookup, independently qualified pinned range iteration, and staged CAS distinct capabilities. Lookup support never implies range snapshot retention or mutation permission. Do not turn an unbound/resumed range into a fresh lookup or latest scan; expired range cut refuses with no substituted rows.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M09-035](../../../../docs/implementation/414-r083-master-clause-contract-audit.md#m09-035).

Range admission separately requires order comparator, exact snapshot cut, bounds and resumable coverage support. A half-open [a,c) stops before c under the registered comparator and can use a verified empty completion witness. If a continuation's cut is pruned, refuse instead of returning a latest-range result or claiming complete emptiness from missing storage.

## Implementation handoff R087

[Build order and qualification evidence](../../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#model). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

ProjectPointLookup takes an already-qualified SDL-K1 intent and authoritative scoped MVCC result; confirm matching namespace/snapshot and current outcome visibility, then expose Found(value,visible version) or verified NotFound. A tombstone can support NotFound only at that cut and cannot certify absent history. Fixture missing key yields NotFound, but unsupported nullable KV or expired access does not return an empty value or success.

## Paired interface R090 · A10

[Integration rule A10](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md#a10) · [Counterpart](../../../../crates/samueldb-model/src/key_value/namespace.contract.md).

A10 ← crates/samueldb-model/src/key_value/namespace.contract.md. ClosePointRead checks returned row/tombstone/absence evidence against original typed scoped key and validates result visibility before assembling Found or NotFound. Fixture an authorized empty Bytes value is Found(empty Bytes), distinct from proven absent; source timeout, unavailable proof or nonadmitted Null cannot become NotFound.

## Implementation acceptance R096-MODEL-04

[Evidence protocol and card register](../../../../docs/implementation/427-r096-negative-controls-and-acceptance.md#model). This card is proposed; implementation and runtime observation remain unverified.

In SDL-K1 over qualified KV, Found(Bytes(empty),v8), verified NotFound at pinned cut, and scope/coverage refusal are three distinct outcomes. Simulate source failing after key validation but before authoritative evidence: no NotFound and no value. On allowed case trace exactly one point read and transfer only complete result ownership; cancel releases the lookup's private buffers with no write or receipt.

## End-to-end schedule R100-N05-3

[Implementation schedule N05](../../../../docs/implementation/431-r100-end-to-end-schedules-round-three.md#n05) · [Step 1](../../../../crates/samueldb-model/src/key_value/namespace.contract.md#end-to-end-schedule-r100-n05-1) · [Step 2](../../../../crates/samueldb-model/src/key_value/entry.contract.md#end-to-end-schedule-r100-n05-2). Documentary acceptance only; not executed.

N05 role 3/3 · At authorized new pinned SDL-K1 read cut, exact key [0x7A] yields Found(Bytes(empty), committed version). Prior verified missing at older cut is not proof of missing now; unavailable scoped MVCC proof gives no NotFound. Drop staging output before publication on revocation, do not infer write acknowledgement from a read alone.

## Implementation sign-off evidence R106

[Evidence collection and review](../../../../docs/implementation/437-r106-implementation-signoff-evidence-wave-four.md#keep-the-oracle-independent). Design only; NotRun.

On qualified R100-N05 SDL-K1 read, observe Found(Bytes(empty), committed visible version) for key [7A] at new authorized cut and separately prove absence at prior cut. Independent namespace/cut evidence distinguishes Found from NotFound and timeout. Revoke before result release or withhold MVCC coverage: zero successful value/absence response and private result reclaimed. Any inference of durable write receipt from point read blocks signoff.

## Build prerequisites and handoff R111

[Module dependency and integration rules](../../../../docs/implementation/442-r111-module-prerequisites-and-build-handoffs-round-four.md#build-in-dependency-order). Design only; NotRun.

Given explicit qualified point-read or mutation route and scoped namespace descriptor, bind type and snapshot through the owning KV operation before exposing Found/NotFound or provisional effect. Absence is authorized positive evidence at one cut, never fallback for unavailable proof or denied scope. Caller owns storage and terminal mutation; non-qualified Null and a read-to-write escalation remain blockers.

## Failure decisions R116

[Failure decisions and implementation gate](../../../../docs/implementation/447-r116-complete-failure-decision-register.md#decide-from-evidence). Design only; NotRun.

Scoped Found(Bytes(empty)) is a live value, whereas verified NotFound requires authoritative evidence at the pinned cut. Wrong key domain, denied rights or unavailable MVCC coverage cannot be translated into NotFound. Discard pending read result and release request grant; retry with complete current scope and eligible cut. A successful read cannot resolve a write independently of the authoritative original operation evidence.

## Master clause reconciliation R118 M09-035

[Pinned master clause M09-035](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L402-L402) · [Reconciliation register](../../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m09-035). Reviewed-partial; design only, runtime NotRun.

Keep SDL-K1 point-read separate from separately qualified namespace range access. A range-capable path binds one exact Integer/Text/Bytes comparator plus inclusive lower and exclusive upper bound at one authorized snapshot; equal bounds can yield verified empty but reversed bounds refuse, and missing provider/cut authority is not empty range. A continuation cannot change bound type/scope or silently switch to a later writer-overlay generation.

## Release qualification relevance R125

[Named release boundaries](../../../../docs/implementation/456-r125-profile-blockers-and-release-evidence-round-four.md#named-release-boundaries). Design only; runtime NotRun.

Later SDL-K1 exact point lookup over a separately qualified typed namespace/cut: verify exact key/value domain and evidence distinguishing Found(empty Bytes), tombstone/authorized absence and unavailable/denied read. Scope failure cannot become NotFound or try another namespace. Exit with independent exact presence/type oracle and cut/rights refusal controls in [138 sdl k1 exact key value lookup](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md); this adds no writer or scan rights.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use declared model dependencies for typed namespace/role qualification before scoped KV observation or logical effect. Storage, index and transaction owners supply authoritative visibility/decision through existing callers rather than direct model dependency or presence inference. A proven absence is distinct from missing evidence; absent provider qualification or scope denies output, not a fabricated NotFound or unsupported CAS.

## Implementation evidence packet R134

[Evidence and remaining work](../../../../docs/implementation/465-r134-owner-workbook-coverage.md#review-and-acceptance). Planned validation: **NotRun**.

V134-K1-PRESENCE: qualified SDL-K1 returns Found(Bytes([00]),v6) for exact authorized Bytes key with immutable version; verified miss distinct from unavailable MVCC proof. Independently count one lookup and no writes, verify scope loss before release produces zero successful value/absence. Preserve exact typed result and owner read proof, not a commit receipt.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L27: Model façade, authority and relational binding (R082) | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R111 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R116 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R125 | Review section |
| Observability | L61: Implementation sign-off evidence R106 | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L31: P099 · Contract-level requirement audit (R083) | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-30B1BC8E12EFDDE88616-813FFB0E44 | 12 | requirement_group |
| REQ-30B1BC8E12EFDDE88616-6D2BA34116 | 17 | requirement_group |
| TEST-30B1BC8E12EFDDE88616-A2E94225D0 | 22 | evidence_group |
| TEST-30B1BC8E12EFDDE88616-1559B87472 | 61 | evidence_group |
| TEST-30B1BC8E12EFDDE88616-462CB555EF | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/model.md](../../../../docs/implementation/crates/model.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: ProjectPointLookup takes an already-qualified SDL-K1 intent and authoritative scoped MVCC result; confirm matching namespace/snapshot and current outcome visibility, then expose Found(value,visible version) or verified NotFound. A tombstone can support NotFound only at that cut and cannot certify absent history. Fixture missing key yields NotFound, but unsupported nullable KV or expired access does not return an empty value or success. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Expose only owned stable surface for model; bind declared sibling modules (entry, namespace), keep private validators and providers out of public re-exports; use allowlisted feature configuration.; existing IDs REQ-30B1BC8E12EFDDE88616-813FFB0E44, REQ-30B1BC8E12EFDDE88616-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: Use declared model dependencies for typed namespace/role qualification before scoped KV observation or logical effect. Storage, index and transaction owners supply authoritative visibility/decision through existing callers rather than direct model dependency or presence inference. A proven absence is distinct from missing evidence; absent provider qualification or scope denies output, not a fabricated NotFound or unsupported CAS.; existing IDs TEST-30B1BC8E12EFDDE88616-462CB555EF | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R116; L78: Scoped Found(Bytes(empty)) is a live value, whereas verified NotFound requires authoritative evidence at the pinned cut. Wrong key domain, denied rights or unavailable MVCC coverage cannot be translated into NotFound. Discard pending read result and release request grant; retry with complete current scope and eligible cut. A successful read cannot resolve a write independently of the authoritative original operation evidence. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R134; L102: V134-K1-PRESENCE: qualified SDL-K1 returns Found(Bytes([00]),v6) for exact authorized Bytes key with immutable version; verified miss distinct from unavailable MVCC proof. Independently count one lookup and no writes, verify scope loss before release produces zero successful value/absence. Preserve exact typed result and owner read proof, not a commit receipt.; existing IDs TEST-30B1BC8E12EFDDE88616-462CB555EF | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-30B1BC8E12EFDDE88616-813FFB0E44, REQ-30B1BC8E12EFDDE88616-6D2BA34116 and existing verification identifiers TEST-30B1BC8E12EFDDE88616-462CB555EF are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Point-read namespace façade with distinct eligible value/intent routes. This is a design boundary, not an existing Rust ABI.

Controlling and related design paths: [model.md](../../../../docs/implementation/crates/model.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [421-r090-paired-interface-boundary-review.md](../../../../docs/implementation/421-r090-paired-interface-boundary-review.md) · [460-r129-module-dependency-and-authority-round-four.md](../../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md) · [namespace.contract.md](namespace.contract.md).

### Normative behaviour and paired acceptance

**REQ-30B1BC8E12EFDDE88616-R153-01.** MUST separate typed read from writer permission

**TEST-30B1BC8E12EFDDE88616-R153-01 (NotRun; verifies REQ-30B1BC8E12EFDDE88616-R153-01).** Admitted SDL-K1 lookup returns Bytes(empty); following put absent write route must refuse, no provider mutation. (NotRun).

**REQ-30B1BC8E12EFDDE88616-R153-02.** MUST reject unsupported key type at admission without fallback coercion

**TEST-30B1BC8E12EFDDE88616-R153-02 (NotRun; verifies REQ-30B1BC8E12EFDDE88616-R153-02).** Namespace permits Text keys; Bytes(0x61) must not be recast as "a" to retrieve result. (NotRun).

### Applicability and remaining decisions

Later SDL-K1 and qualified D1C. Existing capability and owner gates remain controlling.

**Open before D4:** Exact paired acceptance, qualified caller/profile evidence and source conformance remain unverified. Implementation must establish point-read namespace façade with distinct eligible value/intent routes under the existing owner contract; fixtures remain NotRun.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 158 — G1-V semantic reconciliation

### Explicit first-profile logical KV facade
Under the selected G1-V library cell, expose only the logical exact typed KV descriptor and named admitted point/scan/Put/Delete intent routes from the model carrier, through the existing qualified caller and owner transaction. Entry and namespace contracts determine complete non-null scalar, exact key type, and private overlay semantics; a checked read does not authorize writer access or new namespace. Wrong type, foreign object role or unsupported mode refuses before delegation. No SQL/SDL, CAS, nullable KV or durable/provider initialization follows from the module being included. Existing independent key_value/namespace and entry G1-V cases provide the acceptance evidence; no duplicated runtime fixture.

Controlling design references: [namespace.contract.md](namespace.contract.md) · [entry.contract.md](entry.contract.md) · [model.contract.md](../model.contract.md) · [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md).

This amendment is limited to the stated first-build candidate. It neither authorizes later profiles nor asserts runtime conformance.


## Revision 194 — Scoped design closure

Existing three KV roles only; no new module or feature, no nullable/CAS scope or automatic provider call.

Controlling design references: [model.md](../../../../docs/implementation/crates/model.md) · [138-sdl-k1-exact-key-value-lookup.md](../../../../docs/implementation/138-sdl-k1-exact-key-value-lookup.md) · [85-g1v-embedded-api-and-snapshots.md](../../../../docs/implementation/85-g1v-embedded-api-and-snapshots.md) · [namespace.contract.md](namespace.contract.md) · [entry.contract.md](entry.contract.md) · [database.contract.md](../../../samueldb-core/src/database.contract.md) · [transaction.contract.md](../../../samueldb-transaction/src/transaction.contract.md) · [Cargo.toml.contract.md](../../Cargo.toml.contract.md).

**REQ-30B1BC8E12EFDDE88616-R194-01.** The selected K1 role MUST enforce the stated boundary without authorizing wider execution or duplicate owner release.

**TEST-30B1BC8E12EFDDE88616-R194-01 (NotRun; verifies REQ-30B1BC8E12EFDDE88616-R194-01).** Selected graph unchanged and no language parser/model dependency.

**Design handoff disposition:** SDL-K1-local D4 candidate pending owner scope approval and cross-owner closure.

**Remaining gate:** Owner approval of exact proposed SDL-K1-local scope and matched Core/Transaction point-attempt, host graph and final native Get release. No actual compiled graph or runtime evidence..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
