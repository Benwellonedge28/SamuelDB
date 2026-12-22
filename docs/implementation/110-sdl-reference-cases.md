---
document_id: "SDB-DOC-11E738DF0A23F0390FEA"
title: "SDL-0 reference cases and interface parity"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 5
package_revision: 169
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/110-sdl-reference-cases"
contract_level: 3
design_path: "docs/implementation/110-sdl-reference-cases.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-11E738DF0A23F0390FEA-R167-01","REQ-11E738DF0A23F0390FEA-R168-01","REQ-11E738DF0A23F0390FEA-R169-01","REQ-11E738DF0A23F0390FEA-R169-02"]
test_ids: ["TEST-11E738DF0A23F0390FEA-R167-01","TEST-11E738DF0A23F0390FEA-R168-01","TEST-11E738DF0A23F0390FEA-R169-01","TEST-11E738DF0A23F0390FEA-R169-02"]
referenced_requirement_ids: []
prior_document_sha256: "5c20e0105acbcb61c7ca4abca221f9afb4ff2e3f98b0e05a6dd6235a64bf5a7e"
source_revision: "Rev145"
coverage_status: "R169 SDL-Q0 scoped handoff and independent SQL-J1 boundaries; actual runtime NotRun"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "db2069987cd48975e2d7479b530694ef3e0e080ab3e6693a77c1fa6cbae8f11a"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["requirements","dependency","verification"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-11E738DF0A23F0390FEA-R167-01","test":"TEST-11E738DF0A23F0390FEA-R167-01","status":"NotRun"},{"requirement":"REQ-11E738DF0A23F0390FEA-R168-01","test":"TEST-11E738DF0A23F0390FEA-R168-01","status":"NotRun"},{"requirement":"REQ-11E738DF0A23F0390FEA-R169-01","test":"TEST-11E738DF0A23F0390FEA-R169-01","status":"NotRun"},{"requirement":"REQ-11E738DF0A23F0390FEA-R169-02","test":"TEST-11E738DF0A23F0390FEA-R169-02","status":"NotRun"}]
---

# SDL-0 reference cases and interface parity

**Design fixture data.** Reuse the typed `items` rows from the [SQL0 oracle](100-sql0-goldens-and-conformance.md) through the embedded host. The following results cover the overlapping relational subset. Check using an independently derived evaluator for expected typed rows; never re-use only the production frontend/codec as its own oracle. Runtime tests must compare status, ordered output, canonical types, exact values, scope and snapshot, not merely displayed strings.

| Case | SDL-0 source, optional host arguments | Exact selected IDs |
|---|---|---|
| S01 | `FROM items SELECT id` | `[-1, 2, 256, 9007199254740993]` |
| S02 | `FROM items WHERE price = DEC "12.30" SELECT id` | `[-1, 9007199254740993]` |
| S03 | `FROM items WHERE price IS NULL SELECT id` | `[2]` |
| S04 | `FROM items WHERE ratio = RAT "2/6" SELECT id` | `[-1, 9007199254740993]` |
| S05 | `FROM items WHERE id = $k SELECT id ($k typed Integer: 9007199254740993)` | `[9007199254740993]` |
| S06 | `FROM items WHERE label = "é" SELECT id` | `[9007199254740993]` |
| S07 | `FROM items WHERE NOT price = DEC "12.3" SELECT id` | `[256]` |
| S08 | `FROM items WHERE price IS NOT NULL SELECT id ORDER BY id LIMIT 2` | `[-1, 256]` |
| S09 | `FROM items WHERE price = NULL SELECT id` | `[]` |
| S10 | `FROM items WHERE NULL IS NULL SELECT id LIMIT 0` | `[]` |

## Required refusals and transition cases

| Case | Source/setup | Required assertion |
|---|---|---|
| S-N01 | `FROM items WHERE price = INT "12" SELECT id` | TypeMismatch; no Decimal coercion. |
| S-N02 | `FROM items WHERE ratio = RAT "1/0" SELECT id` | InvalidValue during literal validation before any scan. |
| S-N03 | `FROM items WHERE id = $k SELECT id`, missing k or extra args | InvalidParameters; no execution of a frontend-interpolated string. |
| S-N04 | Case-colliding or differently quoted names, unsupported DROP after a semicolon | Follow exact identifier rules and reject batch before execution; no valid prefix run. |
| S-N05 | Wrong language edition sent to same endpoint, or auto-fallback attempted into another language | UnsupportedVersion/UnsupportedLanguage; auth/profile remain unchanged. |
| S-N06 | Explicit ORDER BY on unqualified comparator, denied projection or denied filter in WHERE with LIMIT 0 | Refuse before scan; denied binding reveals no protected catalog existence. |
| S-N07 | Valid parse and binding then epoch/scope revoked before result delivery | StaleScope/Denied, no partial ordinary data. |
| S-N08 | Future `CREATE COLLECTION`, `MATCH`, `TRANSACTION`, `SUBSCRIBE`, or unqualified stored procedure | UnsupportedCapability; typed owner ports not invoked. |
| S-N09 | Character/recursion/size exhaustion in lexer/parser or spill attempt | ResourceExhausted; no commit, released buffers, no unsafe stack/path bypass. |
| S-N10 | SQL0 reads the same synthetic snapshot without SDL compiled | Equivalent typed result for supported overlapping predicates; SQL0 capability unaffected. |

Parity cases must verify that SQL’s separate lexical conventions remain intact, that missing or unbound are not accidentally accepted as typical relational Null, and that requesting exact output cannot select approximate vector/scientific behavior. Future adapters require separate conformance, not merely an ability to parse an example.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L3: literal candidate | Review context |
| Ownership | L3: literal candidate | Review context |
| Does not own | L3: literal candidate | Review context |
| Requirements | L3: literal candidate | Review context |
| Invariants | L3: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L1: SDL-0 reference cases and interface parity | Review section |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L3: literal candidate | Review context |
| Scalability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Determinism | L3: literal candidate | Review context |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L3: literal candidate | Review context |
| Errors | L18: Required refusals and transition cases | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L3: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Testing | L3: literal candidate | Review context |
| Acceptance criteria | L3: literal candidate | Review context |
| Traceability | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Implementation readiness | MSDS coverage and readiness | Metadata recorded; not D4 |

No local requirement or test group was independently indexed; review actual scope and relevant parent clauses before qualification.

**Readiness:** migration and identity are checked; substantive dependency, interface, invariant and requirement-to-test review remains open. D4 is not granted by this migration. Existing release and runtime statuses remain unchanged; proposed tests remain NotRun.

**Revision history:** MSDS schema 1.0.0 introduced in package Revision 146. The complete Revision 145 body remains intact; existing requirement identifiers and links retain their meaning.


## Revision 152 — source-backed contract review

This review records exact evidence locations from the preserved Revision 151 body (line 1 is the first body line, excluding YAML front matter). A located section or phrase is a candidate for owner review, not completion or semantic compatibility proof. MSDS applies all relevant and additional component-specific obligations without a fixed heading/topic list.

Declared controlling/parent reference: [docs/ARCHITECTURE.md](../ARCHITECTURE.md). Existing parent precedence and qualification remain controlling.

| Review focus | Exact preserved-body evidence | Review disposition |
|---|---|---|
| Scope/interface | L2–18, SDL-0 reference cases and interface parity; L4: **Design fixture data.** Reuse the typed `items` rows from the [SQL0 oracle](100-sql0-goldens-and-conformance.md) through the embedded host. The following results cover the overlapping relational subset. Check using an independently derived evaluator for expected typed rows; never re-use only the production frontend/codec as its own oracle. Runtime tests must compare status, ordered output, canonical types, exact values, scope and snapshot, not merely displayed strings. | Review applicability and completeness |
| Required behaviour | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Ownership/dependency | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |
| Failure/recovery | L19–36, Required refusals and transition cases; L21: &#124; Case &#124; Source/setup &#124; Required assertion &#124; | Review applicability and completeness |
| Acceptance evidence | No evidence independently located by this review | Inspect owner contract, inherit exact clause, justify inapplicability or specify missing behaviour |

Open evidence-location review: requirements, dependency, verification. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Proposed subset parity tests preserve all earlier SDL reference cases. Assert exact native type, order, refusal phase and complete owner transfer independently.

Controlling design references: [100-sql0-goldens-and-conformance.md](100-sql0-goldens-and-conformance.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md).

**REQ-11E738DF0A23F0390FEA-R167-01.** Overlap tests MUST compare to typed Q0 at same authorized snapshot, independently of parser shape.

**TEST-11E738DF0A23F0390FEA-R167-01 (NotRun; verifies REQ-11E738DF0A23F0390FEA-R167-01).** NotRun: FROM items WHERE id = $x SELECT id versus direct exact Integer binding. Add extra name, then valid LIMIT: distinct refusals, no execution.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 168 — Narrow SQL0-Q0 adapter and independent SDL boundaries

First-read oracle is independent from original fuller SDL0 examples. Compare precise scope, lifecycle/error phase, row/field order, exact types, Null and immutable slot association to typed Q0. Existing wider fixture rows remain preserved and unrun.

Controlling design references: [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md) · [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md).

**REQ-11E738DF0A23F0390FEA-R168-01.** Candidate acceptance MUST verify absence of new owner effects and identical complete success versus direct Q0 after owning publication boundary.

**TEST-11E738DF0A23F0390FEA-R168-01 (NotRun; verifies REQ-11E738DF0A23F0390FEA-R168-01).** NotRun: Use old items read with FROM items WHERE id = $id SELECT id and original slot, then cancel parent before final release; no public prefix. Repeat with valid LIMIT and reject before scan, keeping legacy fixture expectations.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 169 — Narrow SDL-Q0 design and independent SQL-J1 boundaries

Prospective separately opted-in SDL-Q0 only over the existing qualified volatile Q0 borrowed Read. Preserve older SDL-0, SQL0-Q0, native Q0 and all published vectors, authority, graphs and byte formats; no implementation or runtime evidence. Keep S01–S10 and S-N01–S-N10 untouched as historical SDL-0 prospective rows. The distinct SDL-Q0 fixtures below use the four independently defined items rows, with one already preauthorized base relation descriptor attached to the exact original pinned ReadTxn. No name-based discovery outside that descriptor. Input offsets are zero-based UTF-8 byte half-open intervals [start,end), measured over the exact shown source, no added newline. AST below is independent semantic notation, not an ABI. Test no public span echoes protected input values.

| ID | Exact source and separate input | Independently expected observation |
|---|---|---|
| SQ-SDL01 | FROM items WHERE label = "é" SELECT id, label; | 47 bytes, relation [5,10), predicate field [17,22), string token [25,29) (payload [26,28)), projected fields [37,39), [41,46), terminator [46,47), EOF at 47. Read(items, Eq(Name(label),Text(é)), [id,label]); one row (Integer(9007199254740993), Text(é)), in projection order, no normalization to É. |
| SQ-SDL02 | FROM items WHERE id = $Key OR id = $key OR id = $Key SELECT id | 62 bytes; references $Key [22,26), $key [35,39), $Key [48,52). First lexical byte occurrence gives Key→1, key→2, Key→1. Supply argument declarations in reverse order: key=Integer(2), Key=Integer(9007199254740993). Left-associated OR, no case fold or reassociation. Exact ordered IDs [2,9007199254740993]; repeat never adds a slot. |
| SQ-SDL03 | FROM items WHERE price = DEC "12.30" SELECT id, price | Typed Decimal canonical equality, exact IDs [-1,9007199254740993] each paired with Decimal(12.3); no source display-scale preservation required. |
| SQ-SDL04 | FROM items WHERE ratio = RAT "2/6" SELECT id | Exact Rational normalized 1/3; IDs [-1,9007199254740993]. Companion tagged integer control FROM items WHERE id = INT "9007199254740993" SELECT id gives only that exact wide Integer, without double coercion. |
| SQ-SDL05 | FROM items WHERE price = NULL SELECT id | Contextual Decimal NULL, WHERE UNKNOWN rejects every row; a complete typed empty batch needs genuine Q0 Exhausted/Drained, live final scope and one funded transfer. NULL = NULL without type context is binding UnresolvedType, not empty success. |
| SQ-SDLS | FROM items WHERE label = "é SELECT id | Unclosed literal starts at byte 25, input EOF at 38: malformed syntax, bounded sanitized diagnostic paired with that token/input extent per parser contract; no typed bind/dispatch. Do not read beyond actual bytes. |
| SQ-SDLU | FROM items WHERE label = "é" SELECT id ORDER BY id (51 bytes, ORDER [40,45)); independent variant FROM items WHERE label = "é" SELECT id LIMIT 0 (47 bytes, LIMIT [40,45)). | Both known legacy forms unsupported in SDL-Q0; no legacy dispatch or prefix result. Also published example controls: star, second statement/future graph/write/subscription forms, wrong language/edition; none admitted or fallback. |
| SQ-SDLB | FROM items WHERE price = INT "12" SELECT id; and SQ-SDL02 with missing Key or duplicate key declaration. | First is syntactically inert valid AST then exact TypeMismatch at bind; variants reject invalid named arguments before typed Scan. No SQL-style cross-profile positional guessing. RAT "1/0" is invalid literal value, separate from syntax and comparator failure. |
| SQ-SDLN | FROM other SELECT id; or FROM items SELECT `é` against the qualified items descriptor, without that field admitted. | Refuse on preauthorized descriptor/field scope with nondisclosing outward result and no lookup of another relation. Quoted identifier source span [18,22) for exact input without semicolon; do not infer acceptance from its successful tokenization. |
| SQ-SDLF | Fully qualified text/plan and matching pinned snapshot but scope fence wins, approved drain evidence is missing, or result budget insufficient. | No visible prefix/receipt and no second Read. Use same Q0 final guarded ownership and typed refusal; observe exact original outstanding charge/drain and disposition separately. |

Use independent manually authored expected AST, spans, named association, typed rows and ordered owner/effect observations. Where separately eligible compare same logical typed subset with native Q0 and SQL0-Q0 using independent expected rows, not AST equality or mixed frontend activation; byte spans and named versus positional rules remain frontend-specific. Unsupported edition before parsing, malformed text, invalid literal value, bind/authorization, owner completion and caller-observed transfer are separate results. Missing sanctioned observation means Blocked/NotRun, not proof of zero effects.

Controlling design references: [106-sdl0-grammar-and-type-rules.md](106-sdl0-grammar-and-type-rules.md) · [107-sdl-universal-ir-and-authority.md](107-sdl-universal-ir-and-authority.md) · [07-query-runtime-and-indexes.md](07-query-runtime-and-indexes.md) · [100-sql0-goldens-and-conformance.md](100-sql0-goldens-and-conformance.md) · [sdl_conformance.contract.md](../../tests/integration/sdl_conformance.contract.md) · [fixtures.contract.md](../../crates/samueldb-testkit/src/fixtures.contract.md) · [database.contract.md](../../crates/samueldb-core/src/database.contract.md) · [transaction.contract.md](../../crates/samueldb-transaction/src/transaction.contract.md).

**REQ-11E738DF0A23F0390FEA-R169-01.** MUST independently compare bounded UTF-8 token spans, named slot first-use/case/reuse rules, exact typed output and error phase without changing legacy SDL-0 fixtures.

**TEST-11E738DF0A23F0390FEA-R169-01 (NotRun; verifies REQ-11E738DF0A23F0390FEA-R169-01).** Proposed NotRun: SQ-SDL01/02 observe exact byte spans, AST and ordered typed rows; compare malformed SQ-SDLS and recognized unsupported SQ-SDLU plus bind failure SQ-SDLB independently, with no typed dispatch in refusals.

**REQ-11E738DF0A23F0390FEA-R169-02.** MUST require exact original scoped Q0 completion and independent observation of no prefix/extra Read across frontend and transfer failure.

**TEST-11E738DF0A23F0390FEA-R169-02 (NotRun; verifies REQ-11E738DF0A23F0390FEA-R169-02).** Proposed NotRun: SQ-SDL05 empty success uses verified owner Last/Drain and one ticket move, SQ-SDLF lacks drain or scope; verify only positive case completes with one charged result and the refusal retains only actually owed cleanup.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.
