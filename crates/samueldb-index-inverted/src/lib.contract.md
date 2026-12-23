---
document_id: "SDB-DOC-555072D1DC05EC931E9C"
title: "Rust contract: crates/samueldb-index-inverted/src/lib.rs"
document_type: "implementation-contract"
schema_version: "1.0.0"
revision: 7
package_revision: 234
status: "draft"
implementation_status: "not-started"
component: "crates/samueldb-index-inverted/src/lib.rs"
contract_level: 4
design_path: "crates/samueldb-index-inverted/src/lib.contract.md"
implementation_path: "crates/samueldb-index-inverted/src/lib.rs"
parent_contract: "docs/implementation/crates/index-inverted.md"
parent_basis: "owner crate"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-555072D1DC05EC931E9C-813FFB0E44","REQ-555072D1DC05EC931E9C-6D2BA34116","REQ-555072D1DC05EC931E9C-R153-01","REQ-555072D1DC05EC931E9C-R153-02","REQ-555072D1DC05EC931E9C-R193-01","REQ-555072D1DC05EC931E9C-R196-01","REQ-555072D1DC05EC931E9C-R197-01","REQ-555072D1DC05EC931E9C-R234-01"]
test_ids: ["TEST-555072D1DC05EC931E9C-A2E94225D0","TEST-555072D1DC05EC931E9C-054E306228","TEST-555072D1DC05EC931E9C-65BCA1FC25","TEST-555072D1DC05EC931E9C-R153-01","TEST-555072D1DC05EC931E9C-R153-02","TEST-555072D1DC05EC931E9C-R193-01","TEST-555072D1DC05EC931E9C-R196-01","TEST-555072D1DC05EC931E9C-R197-01","TEST-555072D1DC05EC931E9C-R234-01"]
referenced_requirement_ids: ["F46","P099"]
prior_document_sha256: "efb0b9484c25d43bfa568722f249058fb275d0d72e443ce15653f923ce072f5c"
source_revision: "Rev145"
coverage_status: "R197 approved prior scope and/or scoped design candidate; actual evidence separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "ddaa814c7be4cbbbcf120b982c5bda337fbc4b7cfe7c3cc7aea12d2ec582ddca"
coverage_review: {"role":"implementation-contract","source":"Rev151 exact body","disposition":"local-evidence-indexed-owner-review-pending","evidence_locator_gaps":[],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{"requirements":["REQ-555072D1DC05EC931E9C-813FFB0E44","REQ-555072D1DC05EC931E9C-6D2BA34116"],"dependency":["TEST-555072D1DC05EC931E9C-65BCA1FC25"],"verification":["TEST-555072D1DC05EC931E9C-65BCA1FC25"]}}
paired_requirement_tests: [{"requirement":"REQ-555072D1DC05EC931E9C-R153-01","test":"TEST-555072D1DC05EC931E9C-R153-01","status":"NotRun"},{"requirement":"REQ-555072D1DC05EC931E9C-R153-02","test":"TEST-555072D1DC05EC931E9C-R153-02","status":"NotRun"},{"requirement":"REQ-555072D1DC05EC931E9C-R193-01","test":"TEST-555072D1DC05EC931E9C-R193-01","status":"NotRun"},{"requirement":"REQ-555072D1DC05EC931E9C-R196-01","test":"TEST-555072D1DC05EC931E9C-R196-01","status":"NotRun"},{"requirement":"REQ-555072D1DC05EC931E9C-R197-01","test":"TEST-555072D1DC05EC931E9C-R197-01","status":"NotRun"},{"requirement":"REQ-555072D1DC05EC931E9C-R234-01","test":"TEST-555072D1DC05EC931E9C-R234-01","status":"NotRun"}]
r193_review: {"disposition":"Substantive design amendment; scoped D4 pending","remaining_gate":"Approve tokenizer/analyzer registry, posting format, positions and visibility policy before activation."}
r196_review: {"disposition":"D4 candidate private exact fixture scope; owner approval pending","remaining_gate":"Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun."}
approved_design_scopes: ["IX-INVERTED-F1: D4 scoped; runtime NotRun"]
---

# Rust contract: crates/samueldb-index-inverted/src/lib.rs

**Status:** proposed design; source not included. **Target type:** Owned internal module or façade.  
**Source:** `crates/samueldb-index-inverted/src/lib.rs` · **Owner:** [index-inverted authority](../../../docs/implementation/crates/index-inverted.md) · **Origin:** Pinned blueprint.  
**Feature obligations:** [F46](../../../docs/implementation/features/F46.md). [Inventory](../../../docs/implementation/RUST-CONTRACT-INDEX.md).

## Inputs, outputs and ownership
Authorized field, analyzer revision and token query → posting candidates with exact refinement obligations.

This file operates inside the index-inverted boundary and does not create a parallel type, transaction, storage or policy authority. Public exposure must stay within the nominated feature and qualified profile; keep intermediate handles private. Dependencies are constrained to the owning crate/target contract. Do not infer runtime support from this file plan.

## Behavior and invariants
Bind tokenization and analyzer revision at build and seek, applying tenant/field scope before public counts or metadata.

Pin applicable scope/version/resource grants at admission; use checked ownership and explicit fallibility at the boundary. If this file represents a harness, assertion evidence applies to the official feature interface rather than duplicating implementation in test code.

## Failure and safety
Analyzer mismatch or uncertain visibility disables the index rather than silently switching vocabulary or exposing terms.

**Safe Rust only:** enforce [P-SAFE](../../../docs/implementation/52-safe-rust-and-contract-governance.md) for this file, its actual build target and dependency closure. No unsafe Rust, no native FFI or hidden linkage workaround. Use safe buffers, checked resource/size accounting and scope-safe outcomes. Profile remains disabled if requisite safety or runtime evidence is missing.

## Observable acceptance
- **Feature-specific:** After changing analyzer version, old postings are ineligible for the new language profile until qualified rebuild activates.
- **Boundary:** validate invalid input or scope, or a declared unsupported capability, before effects. Assert the documented typed failure and no unacknowledged mutation or leaked resource/pin on the real caller path.
- **Coverage:** tracked source and this companion appear together under the exact paths; build profile passes the Safe Rust gate and separately records runtime test evidence. If not yet implemented, do not present the design as passed.

## Derived index keys, candidate evidence and provider dispatch (R082)

Partition postings by field and analyzer revision, and retain positions only where the chosen query semantics require and govern them. A query requiring phrase positions cannot be certified from presence-only postings. Same display analyzer name under a new revision is incompatible until rebuilt or requalified; do not mix token generations.

## P099 · Contract-level requirement audit (R083)

Master clauses: [M16-005](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m16-005), [M16-006](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m16-006), [M39-144](../../../docs/implementation/414-r083-master-clause-contract-audit.md#m39-144).

Index only the admitted versioned tokenizer/analyzer and field-position schema; require qualified query-token parity plus authoritative visibility and residual checks. If a tokenizer stops indexing token t after a version change, absence in a new-generation posting cannot suppress t under an old exact plan. Refuse phrase/full-text equality beyond registered analyzer/position semantics.

## Implementation handoff R087

[Build order and qualification evidence](../../../docs/implementation/418-r087-portability-operations-implementation-handoff.md#query). Interface names below are abstract design labels, not existing Rust symbols, encodings, or public ABI.

Input QualifiedAnalyzerRevision, TermQuery and authorized source generation; output scoped posting candidates with exact declared token/position semantics only. Match analyzer and coverage, preserve role duplicates, then refine policy and required original predicate. Close leased postings on failure. Fixture: same approved token role may narrow candidates; analyzer that strips t cannot suppress t under a different pinned analyzer.

## Paired interface R093 · Q14

[Integration rule Q14](../../../docs/implementation/424-r093-complete-cross-module-handoff.md#q14) · [Counterpart](../../../crates/samueldb-query/src/optimizer/rules.contract.md).

Q14 producer for optimizer rule qualification. Supply versioned analyzer, posting/position semantics and conservative cover proof only from the exact indexed generation. Fixture: matching analyzer may nominate scoped candidates; different token-normalization revision cannot justify omission even when posting hashes are valid.

## Implementation acceptance R094-QUERY-09

[Evidence protocol and card register](../../../docs/implementation/425-r094-implementation-acceptance-cards.md#query). This card is proposed; implementation and runtime observation remain unverified.

Q-A09 definite analyzer negative. In qualified analyzer generation a1, fixture word X is indexed and a1 request obtains complete posting and independently refines authorization. Generation a2's fixture deliberately omits X under documented token rules; never use a2 absence as proof for a1. Retain exact analyzer/projection/cover identity in internal acceptance evidence, never expose denied term counts.

## End-to-end schedule R101-Q06-1

[Implementation schedule Q06](../../../docs/implementation/432-r101-end-to-end-schedules-round-four.md#q06) · [Step 2](../../../crates/samueldb-query/src/optimizer/rules.contract.md#end-to-end-schedule-r101-q06-2) · [Step 3](../../../crates/samueldb-query/src/execution/executor.contract.md#end-to-end-schedule-r101-q06-3). Documentary acceptance only; not executed.

Q06 role 1. On optional qualified text rewrite use declared analyzer A1, scoped postings and exact same authorized cut. Candidate cover contains both occurrence IDs for term t under A1. Control analyzer A2 omits t by different registered policy; cannot certify A1 absent by valid A2 postings. Retain exact analyzer/lane proof and close stale provider lease.

## Implementation sign-off evidence R105

[Evidence collection and review](../../../docs/implementation/436-r105-implementation-signoff-evidence-wave-three.md#keep-the-oracle-independent). Design only; NotRun.

Collect analyzer/version, exact scoped occurrence IDs, term/position proof and matching snapshot for A1 text candidate fixture. Independent A1 tokenizer/reference predicate enumerates both authorized occurrences of t regardless of equal projection. A2 omission without exact same-cut qualifier must not suppress candidates; absence accepted as exact proof or leaked denied term count invalidates qualification.

## Build prerequisites and handoff R110

[Module dependency and integration rules](../../../docs/implementation/441-r110-module-prerequisites-and-build-handoffs-round-three.md#build-in-dependency-order). Design only; NotRun.

Bind authorized analyzer/version, field roles and token/position semantics under qualified scope before emitting bounded posting candidates through index-api. Keep candidates provisional until query validates authoritative residual and policy; provider does not own tokenizer negotiation outside registered qualification. Unavailable proof or mismatched analyzer refuses suppression; absence under another analyzer cannot masquerade as an exact zero result.

## Failure decisions R115

[Effect, cleanup and retry rules](../../../docs/implementation/446-r115-failure-decisions-round-four.md#decide-from-evidence). Design only; NotRun.

Matched A1 analyzer and qualified posting coverage may retain all authorized term occurrences for residual. A2 token omission or stale position schema cannot certify A1 emptiness, so release leased postings and report ineligible proof. Retry only approved same-cut reference or separately qualified analyzer context; do not read additional unapproved dictionary/fields or upgrade from sample completeness.

## Master clause reconciliation R118 M16-005

[Pinned master clause M16-005](https://github.com/Benwellonedge28/SamuelDB/blob/7f3fa81720bb4f64adade9c1f4fef7de55958b6e/SAMUELDB-DESIGN.md#L879-L879) · [Reconciliation register](../../../docs/implementation/449-r118-pinned-master-clause-reconciliation-round-two.md#m16-005). Reviewed-partial; design only, runtime NotRun.

Posting identity for the qualified analyzer includes authorized source occurrence and exact declared field/token-role identity, not just analyzer text digest. Keep repeated positions separate where profile observes them and distinguish a fully verified empty posting from an omitted segment. If analyzer/version or cover changes, return provisional/ineligible candidates to query before any predicate suppression, not an ordinary no-hit result.

## Release qualification relevance R124

[Named release boundaries](../../../docs/implementation/455-r124-profile-blockers-and-release-evidence-round-three.md#named-release-boundaries). Design only; runtime NotRun.

Later optional inverted/text access only under separately qualified analyzer and candidate semantics, not implicit in SQL0 or G1-V. Require scoped analyzer/position version, complete candidates and independent authoritative residual parity, including alternate-analyzer omission control. During gating no posting or absence authority; retain separately admitted reference where available or explicit unsupported.

## Dependency and authority boundary R129

[Allowed edges and authority checks](../../../docs/implementation/460-r129-module-dependency-and-authority-round-four.md#review-the-edge-not-the-label). Design only; runtime NotRun.

Use permitted index-api/types/resource/error descriptor and explicitly qualified analyzer semantics, not an ambient language engine or query-parser dependency. Postings/positions remain candidates tied to exact scoped generation; query owner composes predicate and authoritative refinement. Unknown analyzer or missing immutable cover refuses exact pruning, rather than installing an analyzer fallback or indexing protected ungranted fields.

## Implementation evidence packet R132

[Optional profile review and evidence](../../../docs/implementation/463-r132-optional-profile-evidence-packets.md#review-and-acceptance). Planned validation: **NotRun**.

For optional admitted text-candidate rewrite, analyzer A1 indexes t with two authorized occurrences; independent token/position oracle and same-cut residual returns both. Analyzer A2 omits t by different approved rules; valid A2 zero postings cannot certify an A1 query. Reviewer retains analyzer generations, role-qualified posting cover and optimizer's exact refusal/reference choice, no term counts through unauthorized disclosure.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: Inputs, outputs and ownership | Review section |
| Ownership | L7: Inputs, outputs and ownership | Review section |
| Does not own | L91: Dependency and authority boundary R129 | Review section |
| Requirements | L12: Behavior and invariants | Review section |
| Invariants | L12: Behavior and invariants | Review section |
| Dependencies | L67: Build prerequisites and handoff R110 | Review section |
| Data model | L8: literal candidate | Review context |
| Interfaces | L7: Inputs, outputs and ownership | Review section |
| Behaviour | L12: Behavior and invariants | Review section |
| Integration | L37: Implementation handoff R087 | Review section |
| Concurrency | L10: literal candidate | Review context |
| Scalability | L29: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | L17: Failure and safety | Review section |
| Security | L17: Failure and safety | Review section |
| Errors | L17: Failure and safety | Review section |
| Recovery | L73: Failure decisions R115 | Review section |
| Serialization | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Compatibility | L85: Release qualification relevance R124 | Review section |
| Observability | L27: Derived index keys, candidate evidence and provider dispatch (R082) | Review section |
| Testing | L22: Observable acceptance | Review section |
| Acceptance criteria | L22: Observable acceptance | Review section |
| Traceability | L1: Rust contract: crates/samueldb-index-inverted/src/lib.rs | Review section |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

### Stable trace identifiers

These are initial stable identifiers for existing requirement groups, normative lines and test/evidence groups. The IDs identify the existing text, not newly invented semantics. A requirement-to-test mapping is **not certified** until the named owner verifies exact fixtures and negative controls. Preserve IDs on later renames or edits; allocate a fresh ID only for a genuinely new clause.

| ID | Original body line | Kind |
|---|---:|---|
| REQ-555072D1DC05EC931E9C-813FFB0E44 | 12 | requirement_group |
| REQ-555072D1DC05EC931E9C-6D2BA34116 | 17 | requirement_group |
| TEST-555072D1DC05EC931E9C-A2E94225D0 | 22 | evidence_group |
| TEST-555072D1DC05EC931E9C-054E306228 | 61 | evidence_group |
| TEST-555072D1DC05EC931E9C-65BCA1FC25 | 97 | evidence_group |

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/implementation/crates/index-inverted.md](../../../docs/implementation/crates/index-inverted.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L38–43, Implementation handoff R087; L42: Input QualifiedAnalyzerRevision, TermQuery and authorized source generation; output scoped posting candidates with exact declared token/position semantics only. Match analyzer and coverage, preserve role duplicates, then refine policy and required original predicate. Close leased postings on failure. Fixture: same approved token role may narrow candidates; analyzer that strips t cannot suppress t under a different pinned analyzer. | Review applicability and completeness |
| Required behaviour | L13–17, Behavior and invariants; L14: Bind tokenization and analyzer revision at build and seek, applying tenant/field scope before public counts or metadata.; existing IDs REQ-555072D1DC05EC931E9C-813FFB0E44, REQ-555072D1DC05EC931E9C-6D2BA34116 | Review applicability and completeness |
| Ownership/dependency | L92–97, Dependency and authority boundary R129; L96: Use permitted index-api/types/resource/error descriptor and explicitly qualified analyzer semantics, not an ambient language engine or query-parser dependency. Postings/positions remain candidates tied to exact scoped generation; query owner composes predicate and authoritative refinement. Unknown analyzer or missing immutable cover refuses exact pruning, rather than installing an analyzer fallback or indexing protected ungranted fields.; existing IDs TEST-555072D1DC05EC931E9C-65BCA1FC25 | Review applicability and completeness |
| Failure/recovery | L74–79, Failure decisions R115; L78: Matched A1 analyzer and qualified posting coverage may retain all authorized term occurrences for residual. A2 token omission or stale position schema cannot certify A1 emptiness, so release leased postings and report ineligible proof. Retry only approved same-cut reference or separately qualified analyzer context; do not read additional unapproved dictionary/fields or upgrade from sample completeness. | Review applicability and completeness |
| Acceptance evidence | L98–104, Implementation evidence packet R132; L102: For optional admitted text-candidate rewrite, analyzer A1 indexes t with two authorized occurrences; independent token/position oracle and same-cut residual returns both. Analyzer A2 omits t by different approved rules; valid A2 zero postings cannot certify an A1 query. Reviewer retains analyzer generations, role-qualified posting cover and optimizer's exact refusal/reference choice, no term counts through unauthorized disclosure.; existing IDs TEST-555072D1DC05EC931E9C-65BCA1FC25 | Review applicability and completeness |

Candidate trace relationship: existing requirement identifiers REQ-555072D1DC05EC931E9C-813FFB0E44, REQ-555072D1DC05EC931E9C-6D2BA34116 and existing verification identifiers TEST-555072D1DC05EC931E9C-65BCA1FC25 are located in the named sections. This is an evidence relationship for reviewer assessment, not a claim that every requirement is covered by those tests.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 153 — substantive design reconciliation

This owner-specific review adds explicit implementer requirements and independent acceptance obligations to the original contract. Previous clauses, existing identifiers, profile gates and exact paths remain in force. No capability is activated; MSDS requires all applicable coverage, not a predetermined heading count. Interfaces below are semantic boundaries, not a frozen Rust ABI.

### Interface and authority

Versioned authorized analyzer and field to private posting candidates and refinement obligation.

Controlling and related design paths: [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [index-inverted.md](../../../docs/implementation/crates/index-inverted.md).

### Normative behaviour and paired acceptance

**REQ-555072D1DC05EC931E9C-R153-01.** Posting search MUST bind the exact analyzer and field-position schema at pinned cut.

**TEST-555072D1DC05EC931E9C-R153-01 (NotRun; verifies REQ-555072D1DC05EC931E9C-R153-01).** NotRun — A1 emits term café, A2 removes accents; request A1 with A2 postings and refuse pruning.

**REQ-555072D1DC05EC931E9C-R153-02.** Provider MUST scope field visibility before exposing term metadata.

**TEST-555072D1DC05EC931E9C-R153-02 (NotRun; verifies REQ-555072D1DC05EC931E9C-R153-02).** NotRun — Identical term in authorized field F and protected field G; F search discloses no G count or position.

### Applicability and remaining decisions

Qualified existing candidate profile only; candidate evidence is not authoritative query result or commit proof.

**Open before D4:** Exact source interfaces, dependency activation, codec/format qualification, and runtime evidence remain unimplemented or unverified; this does not activate the profile.

**Revision history:** R153 adds two scoped mandatory requirements and their paired future acceptance cases. No runtime or design maturity promotion.


## Revision 193 — Remaining source-companion contract reconciliation

The candidate producer consumes a qualified analyzer/version, indexed field identity, term-position semantics and original coverage cut. Preserve repeated occurrences when positional semantics require them, with stable row identity; analyzer changes demand separate build coverage. Existence or term frequency is not publicly exposed by candidate generation; query owner refines authorized candidates.

Controlling design references: [index-inverted.md](../../../docs/implementation/crates/index-inverted.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md).

**REQ-555072D1DC05EC931E9C-R193-01.** Inverted candidate evidence MUST bind analyzer edition and occurrence/position semantics without substituting a different normalization.

**TEST-555072D1DC05EC931E9C-R193-01 (NotRun; verifies REQ-555072D1DC05EC931E9C-R193-01).** Under identity tokenizer, doc D contains tokens [a,b,a] at positions 0,1,2. Positional feature must retain both a occurrences; an analyzer revision merging a with A cannot reuse prior postings as if same. No unauthorized document count.

**Design handoff disposition:** Substantive design amendment; scoped D4 pending.

**Remaining qualification gate:** Approve tokenizer/analyzer registry, posting format, positions and visibility policy before activation..

This amendment is a design obligation, not actual source, build, activation, test or scoped D4 approval. Preserve all earlier approved scopes and precedence.


## Revision 196 — Candidate design closure

Immutable exact token postings: valid UTF8 Text split solely at ASCII whitespace bytes 09,0A,0B,0C,0D,20, no empty tokens, normalization, folding or stemming. ASCII delimiter never splits multibyte UTF8. Token ordinal zero-based checked native extent then physical u64, no semantic cap. Build sorted tuple (checked Text token,row ID,ordinal), exact raw byte comparison then row ID then position via charged stable insertion. Preserve repeated terms. Single exact term predicate nonempty Text with no delimiter; seek closed equal-key postings, all matched authorized row IDs/positions in order. No language guessing, phrase semantics, term counts outside admitted fixture or persistent postings.

IX-*-F1 synthetic immutable candidate profiles: actual typed candidate index construction/retrieval on complete admitted in-memory original fixture source; no live provider, persistence, transaction maintenance, catalog activation, public query release or policy implementation. Each family independently selected. Scope=(source identity,tenant,relation,catalog/descriptor epoch,policy scope,original cut,generation), each identity exact owner-supplied fixture witness. Row identity nonzero private 16-byte identity separate from logical key. Expected complete row ID inventory separately supplied before family stage, exact comparison of independently supplied identities against complete observed records; reject duplicates/missing/additions after charged original enumeration, never infer empty from incomplete. Private IndexStage retains exact descriptor/generation and origin source borrow tied to lifetime; no new live lease. Current fixture policy/scope checked at admission and final candidate transfer; no live authority claim. Candidate result = complete private ordered list of row IDs, optionally positions/scores as named family plus exact origin/descriptor/cut witness. Candidate completeness only relative to declared fixture predicate; not public result, public row truth or actual database coverage. No fallback, automatic provider installation or cursor migration.

Use existing RequestGrant, immutable borrowed inputs and measured retained tickets/charged backing. Exact same-domain Types comparators when admitted; Rational math only through a selected permitted Numeric edge. Checked extent/work, fallible measured capacity, no unchecked code or infallible allocating Clone. Validate scope/selector/cut/generation/descriptor and current stop before payload. Invalid semantic evidence only after charged complete observation; unsupported operation distinct from incomplete/corrupt proof; uninspected data gives only actual scoped refusal. Stage all private row IDs/keys/scores/positions separately charged; final whole result after origin proof and current grant; no partial prefix. Dispose each backing before refund, retain unresolved custody on uncertain cleanup. Stable exact comparisons, no fixed logical limit or host float. No live provider/cutover qualification.

Graph: existing x86_64-unknown-linux-gnu edition2021 lib targets, default-off independent family selector ix-btree-f1/ix-hash-f1/ix-inverted-f1/ix-spatial-f1/ix-vector-f1 selects index-api local-fixture selector and existing g1-v default-off dependencies. Index API exact seven roles index,index_descriptor,index_error,index_key,index_provider,index_scan,lib; API→Types,Core,Resource,Error. Family one existing lib.rs; family→API,Types,Resource,Error; additional Encoding for B-tree/Hash and Numeric for Spatial/Vector only. Inherited closure Types→Core,Numeric,Registry,Error; Core→Error,Resource,Registry; Registry→Error,Resource; Numeric→Resource,Error; Resource→Error; Error→none. If Encoding selected Encoding→Types,Numeric,Resource,Platform,Error; Platform→Error,Resource. Existing G1-V roles Types9, Numeric13, Core11, Registry7, Resource8, Error7; B-tree/Hash add Encoding10,Platform6. API+family+55 dependencies=63, B-tree/Hash add16=79. No other role, source, dependency, proc-macro/dev/build/external edge or target. Private fixtures inside existing lib; no actual manifest or source, no build or runtime evidence.

Controlling design references: [index-inverted.md](../../../docs/implementation/crates/index-inverted.md) · [index-api.md](../../../docs/implementation/crates/index-api.md) · [07-query-runtime-and-indexes.md](../../../docs/implementation/07-query-runtime-and-indexes.md) · [322-r048-query-index-contract.md](../../../docs/implementation/322-r048-query-index-contract.md) · [413-r070-online-index-deltas-and-reader-handoff.md](../../../docs/implementation/413-r070-online-index-deltas-and-reader-handoff.md) · [type_descriptor.contract.md](../../samueldb-types/src/type_descriptor.contract.md) · [reservation.contract.md](../../samueldb-resource/src/reservation.contract.md) · [Cargo.toml.contract.md](../Cargo.toml.contract.md) · [index.contract.md](../../samueldb-index-api/src/index.contract.md).

**REQ-555072D1DC05EC931E9C-R196-01.** IX-INVERTED-F1 MUST build and retrieve actual complete original-fixture candidates under its named exact algorithm, no live effect.

**TEST-555072D1DC05EC931E9C-R196-01 (NotRun; verifies REQ-555072D1DC05EC931E9C-R196-01).** II01 Text a b a yields a positions0,2, b1; uppercase A distinct; foreign analyzer refused. Rust NotRun.

**Design handoff disposition:** D4 candidate private exact fixture scope; owner approval pending.

**Remaining gate:** Owner approval of exact private original-fixture candidate. Live provider, persistence, maintenance/cutover and public query release separately gated; actual graph and Rust acceptance NotRun..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 197 — Approved Rev196 design scope

Source companion crates/samueldb-index-inverted/src/lib.contract.md is owner-approved as scoped D4 only for the exact Rev196 cell(s): IX-INVERTED-F1. Apply the existing Rev196 role-specific contract, positive algorithm/interface obligations, selected graph and acceptance evidence. Scope approval does not create actual implementation status, runtime capability, build evidence, release, or a broader feature/architecture authorization. All previous excluded behaviors remain excluded.

Controlling design references: [index-inverted.md](../../../docs/implementation/crates/index-inverted.md) · [343-r050-file-contract-readiness-gate.md](../../../docs/implementation/343-r050-file-contract-readiness-gate.md) · [327-r048-workspace-activation-and-authority.md](../../../docs/implementation/327-r048-workspace-activation-and-authority.md).

**REQ-555072D1DC05EC931E9C-R197-01.** Preserve exact approved role crates/samueldb-index-inverted/src/lib.contract.md and its listed narrow scopes; reject scope substitution or invented conformance.

**TEST-555072D1DC05EC931E9C-R197-01 (NotRun; verifies REQ-555072D1DC05EC931E9C-R197-01).** RV197-APPROVAL: compare exact crates/samueldb-index-inverted/src/lib.contract.md membership and scope IX-INVERTED-F1 with pinned Rev196 role register; assert no new scope, runtime evidence or activation follows.

**Design handoff disposition:** Owner-approved Rev196 scoped design-only handoff; actual evidence NotRun.

**Remaining gate:** Actual source, selected build units, P-SAFE and runtime verification remain NotRun; wider scopes independently held..

Design only: no source, build, deployment or runtime authority. Preserve previous approved scopes and precedence.


## Revision 234 selected immutable fixture source candidate

REQ-555072D1DC05EC931E9C-R234-01: ASCII whitespace-only exact positional postings, complete charged token enumeration and stable token/row/position sort; exact term query, preserve case and duplicate occurrences.

TEST-555072D1DC05EC931E9C-R234-01: II01 a b a A exact repeated positions, empty term results, foreign analyzer, stop and cleanup. Local independently selected build evidence is separate. No live provider, public query result, new external dependency, workspace activation, persistence or cutover claim.
