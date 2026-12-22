---
document_id: "SDB-DOC-07314F57A6A1426563D3"
title: "SDL-W1 synthetic atomic writes, checked fixtures and file plan"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/115-sdl-w1-acceptance-and-paths"
contract_level: 3
design_path: "docs/implementation/115-sdl-w1-acceptance-and-paths.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "2792ad62a3e82c358b2bf51238c2a1b7b900ad23409cf43dd658fac72c78d2af"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "e8e5abff9e9e316f46f2e800653f098c2acba3687ee77035c1fb536acf6e593b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SDL-W1 synthetic atomic writes, checked fixtures and file plan

**Design only.** The following operations are synthetic database changes, not financial operations. A qualified implementation must compare the exact typed results, atomic publication and original retry evidence independently of the adapter itself.

## Example under qualified SDL-W1

```text
CREATE COLLECTION accounts AS RELATION {
  id INTEGER PRIMARY KEY,
  balance DECIMAL NOT NULL
}
```

After separately committing typed seed rows as authorized, run the bounded block:

```text
TRANSACTION {
  UPDATE accounts SET balance = balance - DEC "100.00"
    WHERE id = $source AND (balance >= DEC "100.00");
  UPDATE accounts SET balance = balance + DEC "100.00"
    WHERE id = $target;
}
```

Fixture pins distinct Integer parameter values 1 and 2 (the business caller chose distinct keys), StoreID 01…10 hex used also as the mode-2 fixture TenantID, accounts logical ID zero-padded hex 11, old row positions 7 and 8, catalogue epoch 1, and starting committed frontier 8. Use the D1C request vocabulary and exact CV1 row shape. For the failure variant omit destination row; verify prior source row and epoch/frontier stay unchanged (source-stage success alone is not commit). Deferred same-key business restrictions are not database invariants.

| Checked design fixture | Expected value |
|---|---|
| Old values | `120.3, 40.2` |
| New exact values | `20.3, 140.2` |
| Invariant total for this synthetic fixture | `160.5` |
| Resulting frontier / unchanged catalog epoch | `9 / 1` |
| Source row CV1 | `080e030201010408030201cb03020201` |
| Destination row CV1 | `080f030201020409030301057a03020201` |
| Canonical frozen effect request | `08a60106054431432e3107100102030405060708090a0b0c0d0e0f1007100102030405060708090a0b0c0d0e0f10030201010875083807100000000000000000000000000000001103020101070403020101020003020107030201010710080e030201010408030201cb03020201083907100000000000000000000000000000001103020101070403020102020003020108030201010711080f030201020409030301057a03020201` |
| Frozen request digest | `3bfa27be852fa7e134e0f51bc0383f5418a1bfa0876c06bdf64e8ac958de379a` |
| Changed-base digest (source version 6) | `f434b9fa1d9c6e0094e0fc2b8ac8b677f23e94538a48d0d6da6b5dc914251dbc` |

## Identity, failures and schedule

| Case | Setup | Required assertion |
|---|---|---|
| W01 | Valid DDL and accepted write block, one prior reader still pinned | DDL increments catalog epoch once; write advances position once. Prior reader sees the complete old pair, new reads the complete new pair. |
| W02 | Source guard false or unknown | Fail before durable Apply; both balances unchanged; no known abort receipt invented. |
| W03 | Stage debit then missing destination causes failure | No partial write or commit-position advance. |
| W04 | Duplicate INSERT within one block, or try to write primary key | Validate via existing overlay/binder and reject entire block; no upsert or key rewrite. |
| W05 | Stage changes then encounter numeric work limit or invalid exact type | Whole unpublished block discarded. Resource/type error is not a silent rounded mutation. |
| W06 | Mix CREATE into a block, nested block, script suffix, or attempt a range predicate | Reject before preparation; no prefix effects. |
| W07 | Revoke scope after Prepare, or cancel before decision | Prepared token is unusable; no execution on a newly evaluated snapshot. |
| W08 | Terminal bytes written but persistence uncertain, then reopen | Unknown until qualified authoritative resolve under original identity/digest. No source replay with a fresh identity. |
| W09 | Commit known then receipt delivery lost | Resolve original receipt and verify pair applied once; canceled wait cannot create durable abort. |
| W10 | Retry using changed frozen row old version or changed request digest | Not the same request. Reject conflict or return the appropriate unknown according to scoped evidence; never execute/recompute silently. |
| W11 | SQL0/SQL-J1 or SDL-0 request contains W1 tokens | Capability refusal without DML/DDL side effects and without fallback into another dialect. |
| W12 | Takeover with fresh WriterID; use pre-restart prepared token or key sequence wrap | Old token invalid, no collision, no wrap: prior key may only be resolved with verified authority and scope. |

## Additional planned file paths

| Source path | Owner | Required seam |
|---|---|---|
| `crates/languages/samueldb-language-api/src/surface/write.rs` | language-api | [File contract](../../crates/languages/samueldb-language-api/src/surface/write.contract.md). Carry unbound CreateCollection and atomic block nodes with source spans, declared profile and no provider/handle authority. |
| `crates/languages/samueldb-sdl/src/parser/write.rs` | sdl | [File contract](../../crates/languages/samueldb-sdl/src/parser/write.contract.md). Parse the complete opted-in SDL-W1 grammar, restricted arithmetic and key-targeted guards, with exact EOF. |
| `crates/languages/samueldb-sdl/src/ast/write.rs` | sdl | [File contract](../../crates/languages/samueldb-sdl/src/ast/write.contract.md). Represent exact field declarations and ordered atomic operations with guarded keys. Preserve source locations and lexical literals; leave types and keys unresolved. |
| `crates/languages/samueldb-sdl/src/lowering/write.rs` | sdl | [File contract](../../crates/languages/samueldb-sdl/src/lowering/write.contract.md). Lower syntax to neutral unbound write request; pass all guards and scope references for later binding. Never freeze effects in parser or mint retry identity. |

No new crate, SQL files or native storage format. Existing [SDL conformance integration](../../tests/integration/sdl_conformance.contract.md), [transaction atomicity](../../tests/integration/transaction_atomicity.contract.md) and [commit companion](../../crates/samueldb-transaction/src/commit.contract.md) are required seams. Use synthetic G1-V acceptance first, then separately qualify D1C’s fenced provider and recoverable outcome tests. A modeled expected outcome or hash check does not qualify a running engine.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Ownership | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Does not own | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Requirements | L3: literal candidate | Review context |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L3: literal candidate | Review context |
| Interfaces | L25: literal candidate | Review context |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | L25: literal candidate | Review context |
| Concurrency | L3: literal candidate | Review context |
| Scalability | L14: literal candidate | Review context |
| Determinism | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Resource safety | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Security | L14: literal candidate | Review context |
| Errors | L39: Identity, failures and schedule | Review section |
| Recovery | L3: literal candidate | Review context |
| Serialization | L65: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L3: literal candidate | Review context |
| Testing | L1: SDL-W1 synthetic atomic writes, checked fixtures and file plan | Review section |
| Acceptance criteria | L65: literal candidate | Review context |
| Traceability | L3: literal candidate | Review context |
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
| Failure/recovery | L40–56, Identity, failures and schedule; L42: &#124; Case &#124; Setup &#124; Required assertion &#124; | Review applicability and completeness |
| Acceptance evidence | L2–5, SDL-W1 synthetic atomic writes, checked fixtures and file plan; L4: **Design only.** The following operations are synthetic database changes, not financial operations. A qualified implementation must compare the exact typed results, atomic publication and original retry evidence independently of the adapter itself. | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
