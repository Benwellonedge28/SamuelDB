---
document_id: "SDB-DOC-C0CD71BDB2E1E2502BF5"
title: "Independent archive reader, portable verification and import"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 10
package_revision: 194
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/25-independent-archive-reader"
contract_level: 3
design_path: "docs/implementation/25-independent-archive-reader.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: ["REQ-C0CD71BDB2E1E2502BF5-R162-01","REQ-C0CD71BDB2E1E2502BF5-R167-01","REQ-C0CD71BDB2E1E2502BF5-R173-01","REQ-C0CD71BDB2E1E2502BF5-R173-02","REQ-C0CD71BDB2E1E2502BF5-R174-01","REQ-C0CD71BDB2E1E2502BF5-R175-01","REQ-C0CD71BDB2E1E2502BF5-R176-01","REQ-C0CD71BDB2E1E2502BF5-R184-01","REQ-C0CD71BDB2E1E2502BF5-R194-01"]
test_ids: ["TEST-C0CD71BDB2E1E2502BF5-R162-01","TEST-C0CD71BDB2E1E2502BF5-R167-01","TEST-C0CD71BDB2E1E2502BF5-R173-01","TEST-C0CD71BDB2E1E2502BF5-R173-02","TEST-C0CD71BDB2E1E2502BF5-R174-01","TEST-C0CD71BDB2E1E2502BF5-R175-01","TEST-C0CD71BDB2E1E2502BF5-R176-01","TEST-C0CD71BDB2E1E2502BF5-R184-01","TEST-C0CD71BDB2E1E2502BF5-R194-01"]
referenced_requirement_ids: ["F64"]
prior_document_sha256: "da2c359a2d12e17a666da232f53ddfba9c277dff6bc246c7d6340003ff3bc4de"
source_revision: "Rev145"
coverage_status: "R194 bounded design closure candidate; approval and runtime separate"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "0f9a3a8f3111f4301f0e753a3dcc74f8c5b8dd4d413fee130b76a69872495731"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
paired_requirement_tests: [{"requirement":"REQ-C0CD71BDB2E1E2502BF5-R162-01","test":"TEST-C0CD71BDB2E1E2502BF5-R162-01","status":"NotRun"},{"requirement":"REQ-C0CD71BDB2E1E2502BF5-R167-01","test":"TEST-C0CD71BDB2E1E2502BF5-R167-01","status":"NotRun"},{"requirement":"REQ-C0CD71BDB2E1E2502BF5-R173-01","test":"TEST-C0CD71BDB2E1E2502BF5-R173-01","status":"NotRun"},{"requirement":"REQ-C0CD71BDB2E1E2502BF5-R173-02","test":"TEST-C0CD71BDB2E1E2502BF5-R173-02","status":"NotRun"},{"requirement":"REQ-C0CD71BDB2E1E2502BF5-R174-01","test":"TEST-C0CD71BDB2E1E2502BF5-R174-01","status":"NotRun"},{"requirement":"REQ-C0CD71BDB2E1E2502BF5-R175-01","test":"TEST-C0CD71BDB2E1E2502BF5-R175-01","status":"NotRun"},{"requirement":"REQ-C0CD71BDB2E1E2502BF5-R176-01","test":"TEST-C0CD71BDB2E1E2502BF5-R176-01","status":"NotRun"},{"requirement":"REQ-C0CD71BDB2E1E2502BF5-R184-01","test":"TEST-C0CD71BDB2E1E2502BF5-R184-01","status":"NotRun"},{"requirement":"REQ-C0CD71BDB2E1E2502BF5-R194-01","test":"TEST-C0CD71BDB2E1E2502BF5-R194-01","status":"NotRun"}]
r194_review: {"disposition":"U1-F narrow design candidate — approval pending; no runtime qualification","remaining_gate":"Exact private U1-F design candidate; full owner scope approval pending (Rev179 approved only digest edge). Actual source/build/host/acceptance qualification separately NotRun."}
---

# Independent archive reader, portable verification and import

**Revision 055:** [Scoped design refinement](374-r055-recovery-and-movement-handoff.md); applies only to the named candidate profiles.

**Revision 016 boundary:** [archive-format](crates/archive-format.md) is a proposed first-party AP1 codec. The offline reference verifier retains an independent decoder and must not share the production parser as its only oracle.
**Feature F64. Gate G3 for verified portable snapshot; extended history/protected transfers are separate qualified capabilities.** The archive is logical, not a physical backup, renderer, or WAL replay format. Design of an offline, read-only tool that does not call a running SamuelDB instance or link its runtime/service/transaction implementation. One independent reference decoder rederives canonical value and archive validation from published specs, with its own fixtures. No application code or executable reader is included in this ZIP.

## Portable archive profile AP1
A logical directory or transport container has top-level manifest.cv1, signature.cv1 when signed mode required, and objects/<lowercase hex 64> for immutable member content addressed by SHA-256 over the exact stored bytes in v1. Only those names, no path traversal, symlinks, hard links, executables, post-extraction hooks or processing instructions. Compression/container is transport, not trust; a reader lists and checks regular members and budgets before extraction/decompression and never overwrites existing paths. Refuse unknown mandatory feature bits, duplicate normalized/case names, invalid UTF-8 metadata, unexpected files, unsupported links, object length or count overflow and trailing bytes. Default reader can stream Verify without extracting; explicit ExportLogical can output permitted data to a separate directory.

Canonical manifest CV1 map required keys: profile (SDB-AP1), critical features and exact codec versions, scope descriptor, origin ID, immutable snapshot cut, schema/object/field identity table, data and relation member array, declared audit/receipt coverage, policy/retention classification, parent provenance if known, digest algorithms/signature suite and explicit digest rules. Member entry fields: kind (rows, schema, relationship, receipt, event, companion), declared logical scope, ordinal, u64 stored length, SHA-256 member digest, content schema, framing/version. Sorted member order scope→kind→ordinal, each unique, lengths/counts checked. Canonical data stream contains length-delimited CV1 frames with stable object/field IDs, typed keys and values, explicitly pinned schema revisions. Include logical root over scope, schema, declared captured frontiers, hashed member identities, exact canonical logical rows/relations/receipts rendered in verified stable order, and equivalence version; define hash input outside the root field (canonical preimage does not include derived root/signature). Byte membership verifies transport; typed equivalence verifies semantics and recognizes implementation policy gaps. Specify manifest trust binding root, not a checksum-only purity claim.

Signature envelope canonical map: archive/profile identity, signer ID, algorithm, manifest digest and signature. Approved initial suite Ed25519 as in [RFC 8032](https://www.rfc-editor.org/rfc/rfc8032), message = ASCII SDB-AP1-MANIFEST + zero octet + exact manifest bytes. Trust key comes through separate authorized channel; key named in archive alone is never trusted. Use SHA-256 digest of exact manifest bytes for identity. Signature valid under local offline trust and cut claim is distinct from signer status/recency if revocation data unavailable offline. Unsigned archives can verify structural integrity but are never treated as authenticated. Protected archives require explicitly qualified envelope/key custody outside AP1 base; use separate approved per-object authentication/encryption/nonce profile, no ad hoc password archive scheme, no reliance on HTTPS or ZIP CRC. No unencrypted staging of protected content.

## History and restoration semantics
Archive reports snapshot-only, authorized history interval, receipt coverage and omissions/redactions, each per scope. It must include enough metadata to reconstruct archived authorized relationships and versioned values or explicitly refuse strict equality. An origin transaction receipt references immutable original domain+commit coordinate, operation evidence and digest, not a promise that the receiving DB executed that transaction. Import retains origin coordinates/provenance alongside new runtime namespace/positions; it cannot manufacture source history or mint source receipts, and must never re-emit external effects. Reauthorization sets destination privileges without inheriting external roles/secrets. Keep restrictions/identity equivalence mapping on cross-namespace import. Manifest/certificate verdicts distinct: Invalid, Unsupported, StructurallyValidUnauthenticated, SignatureVerified, LogicalScopeVerified and ImportedWithVerifiedEquivalence; verdict records omissions and authoritative source claims it cannot independently establish. Revocation freshness and origin signature trust have explicit policy.

**Acceptance U-64:** export a scoped synthetic Vimbai Book plus a known receipt/history interval, copy to a second offline machine, independently verify without server, restore to new namespace and compare typed values/scale, constraints, relations and authorized receipts. Corrupt object, strip historical segment, rename payload to path escape, substitute key/scope, duplicate member, wrong version, extend archive beyond budget and replay import after connection loss. All failed cases refuse strict provenance/equivalence and never mutate source. Archive itself does not prove that unexported records existed.


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L6: literal candidate | Review context |
| Ownership | L6: literal candidate | Review context |
| Does not own | L9: literal candidate | Review context |
| Requirements | L9: literal candidate | Review context |
| Invariants | L9: literal candidate | Review context |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L6: literal candidate | Review context |
| Interfaces | L1: Independent archive reader, portable verification and import | Review section |
| Behaviour | L16: literal candidate | Review context |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | L6: literal candidate | Review context |
| Scalability | L18: literal candidate | Review context |
| Determinism | L6: literal candidate | Review context |
| Resource safety | L18: literal candidate | Review context |
| Security | L11: literal candidate | Review context |
| Errors | L9: literal candidate | Review context |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L6: literal candidate | Review context |
| Compatibility | L9: literal candidate | Review context |
| Observability | L11: literal candidate | Review context |
| Testing | L1: Independent archive reader, portable verification and import | Review section |
| Acceptance criteria | L18: literal candidate | Review context |
| Traceability | L16: literal candidate | Review context |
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
| Acceptance evidence | L2–8, Independent archive reader, portable verification and import; L7: **Feature F64. Gate G3 for verified portable snapshot; extended history/protected transfers are separate qualified capabilities.** The archive is logical, not a physical backup, renderer, or WAL replay format. Design of an offline, read-only tool that does not call a running SamuelDB instance or link its runtime/service/transaction implementation. One independent reference decoder rederives canonical value and archive validation from published specs, with its own fixtures. No application code or […] | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.


## Revision 162 — B1-ID1/H1-ID1 exact read-only archive reconciliation

Independent AP1 reader and B1-ID1/H1-ID1 evidence are separate traditions. 1.1 flags are candidate archive variant identification within their own magics, not AP1 enablement or a universal archive version.

Controlling design references: [77-d1c-b1-archive-byte-format.md](77-d1c-b1-archive-byte-format.md) · [94-d1c-h1-binary-extent.md](94-d1c-h1-binary-extent.md).

**REQ-C0CD71BDB2E1E2502BF5-R162-01.** An AP1-only reader MUST reject B1-ID1 and H1-ID1 as unsupported, not parse them under AP1, dispatch a provider, or promote a writer.

**TEST-C0CD71BDB2E1E2502BF5-R162-01 (NotRun; verifies REQ-C0CD71BDB2E1E2502BF5-R162-01).** NotRun: Present a structurally valid B1-ID1 bundle to AP1-only entry point; unsupported with no member exposure, staging/publish action or AP1 qualification.

This amendment is limited to the proposed synthetic mode3 B1-ID1/H1-ID1 archive-id1 design. Rev158 G1-V, separate D1C-ID1 and all existing mode1/2 assignments and bytes remain unchanged. It neither activates a profile nor asserts runtime conformance or stable public format approval.


## Revision 167 — Q0 design handoff and adjacent owner boundaries

Design-only existing AP1 logical verification boundary. AP1 Verify MUST have no source writes or runtime opens and report exact read-only phase verdicts scoped to independently supplied expectations; ExportLogical and import stay separate. No compatibility/profile extension, runtime activation or format change.

Controlling design references: [archive-format.md](crates/archive-format.md) · [27-portability-conformance-and-vectors.md](27-portability-conformance-and-vectors.md).

**REQ-C0CD71BDB2E1E2502BF5-R167-01.** AP1 Verify MUST have no source writes or runtime opens and report exact read-only phase verdicts scoped to independently supplied expectations; ExportLogical and import stay separate.

**TEST-C0CD71BDB2E1E2502BF5-R167-01 (NotRun; verifies REQ-C0CD71BDB2E1E2502BF5-R167-01).** Run eligible offline logical verify on a synthetic archive with source path read-only and no runtime. Then fail one scoped source-cut expectation; no overwrite, import, success receipt for latest data, or output export.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 173 — Portable archive structural verification

No new AP1 field, label, encoding, feature bit, digest domain, trust algorithm, graph edge, import activation or profile claim. Existing immutable source and unsigned structural boundary remain read-only; unavailable evidence stays explicit.

Unsigned AP1 wire structural qualification remains pending exact registry. This independent owner-level verification example compares concrete declared membership with an immutable bounded byte source; it deliberately has no serialized AP1 map, header, certificate, container or logical decoder. Immutable synthetic resource: ASCII abcxyz123, length9; selected test registry order is exactly the two rows below. These strings, kinds and positions are synthetic witness values, not new wire assignments; no authority/trust or freshness decision follows. Digest is the existing standard SHA-256 over each exact stored extent and only a structural comparison here.

| Scope | Synthetic role | Ordinal | Byte extent (half-open) | SHA-256 of stored extent |
|---|---|---:|---|---|
| A | schema | 0 | [0,3) | ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad |
| A | rows | 1 | [3,9) | f0a72890897acefdb2c6c8c06134339a73cc6205833ca38dba6f9fdc94b60596 |

Require matching expected scoped role, exact extent closure and independently pinned source throughout. Equal count, duplicate occurrence, or matching payload digest in a different scope never replaces membership. This contiguous extent witness is the injected source of the synthetic test, not a requirement that portable directory files share a physically contiguous layout. Success is only a private CompleteDeclaredCoverage observation for these explicit records. Independent mutations: truncate last byte, append one byte, change expected position [0,3) to [0,2) and try borrowing one byte into next, switch second descriptor scope to B with identical bytes, or replace c by d. Each refuses complete observation. No historical equivalence, signed verdict, archive call, extraction or runtime adoption. Keep legacy AP1 name/container and exact digest authorities unmodified; standalone wire decode stays unsupported when the authoritative exact registry/profile is absent.

Controlling design references: [27-portability-conformance-and-vectors.md](27-portability-conformance-and-vectors.md) · [manifest.contract.md](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md) · [member.contract.md](../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [coverage.contract.md](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [418-r087-portability-operations-implementation-handoff.md](418-r087-portability-operations-implementation-handoff.md).

**REQ-C0CD71BDB2E1E2502BF5-R173-01.** Where the exact AP1 registry, profile and independently supplied expected scope cannot all be resolved, verification MUST refuse qualified manifest/member semantics rather than parse prose labels, assign missing feature bits, repair aliases or try another archive format. Report any allowed outer-envelope inspection as structurally unqualified; unsigned inspection MUST NOT emit signature, scope or import authority.

**TEST-C0CD71BDB2E1E2502BF5-R173-01 (NotRun; verifies REQ-C0CD71BDB2E1E2502BF5-R173-01).** NotRun: Present two synthetic readable manifests differing only in an unassigned coverage key spelling with equal member counts and no completed registry. Do not choose a winner or expose a qualified member catalogue. Independent outer recognition alone, if allowed, remains unqualified.

**REQ-C0CD71BDB2E1E2502BF5-R173-02.** Structural coverage MUST require complete checked scoped participation and exact stored bytes from the original immutable snapshot; synthetic fixture success is not an AP1 wire or trust verdict.

**TEST-C0CD71BDB2E1E2502BF5-R173-02 (NotRun; verifies REQ-C0CD71BDB2E1E2502BF5-R173-02).** NotRun: independently feed the declared two-member immutable partition, then each negative mutation. Only exact source yields Clear/CompleteDeclaredCoverage to private fixture; public standalone AP1 qualification remains Unsupported.

This refinement is limited to the named owner and stated proposed scope. No feature activation, runtime qualification, protected provider selection or existing format change.


## Revision 174 — Unsigned AP1 structural draft U1

Select explicit U1 only against an already admitted immutable logical directory and the independently expected scope/role set. Full public AP1 remains held; a positive U1 private fixture neither validates typed portability nor changes any existing AP1 proposal. Its scope excludes even ordinary directory traversal: no path-based acquisitions are implied.

Controlling design references: [manifest.contract.md](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md) · [member.contract.md](../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [coverage.contract.md](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [27-portability-conformance-and-vectors.md](27-portability-conformance-and-vectors.md) · [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md).

**REQ-C0CD71BDB2E1E2502BF5-R174-01.** The reader MUST NOT dispatch to U1 based on attacker-controlled bytes or family label alone; it MUST require independently selected U1 and admitted immutable source before opening members.

**TEST-C0CD71BDB2E1E2502BF5-R174-01 (NotRun; verifies REQ-C0CD71BDB2E1E2502BF5-R174-01).** Present the exact golden U1 manifest with no explicit U1 choice, and again with explicit choice but no stable source. Neither can open an object or return structural success.


## Revision 175 — Immutable source admission for U1-F

R175 names U1-F as a private fixture source class within R174 U1; it does not modify the wire proposal. Owner-local exact frozen inventory and finite original bytes are required in the synthetic class. A truly missing member in an entirely checked fixture is different from an inconclusive acquisition. No full AP1 compatibility grant or runtime validity specified.

Controlling design references: [reader.contract.md](../../apps/samueldb-archive-verify/src/reader.contract.md) · [coverage.contract.md](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [27-portability-conformance-and-vectors.md](27-portability-conformance-and-vectors.md) · [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md).

**REQ-C0CD71BDB2E1E2502BF5-R175-01.** For U1-F the reader MUST NOT derive completeness of a live archive from a sequence of individually intact members.

**TEST-C0CD71BDB2E1E2502BF5-R175-01 (NotRun; verifies REQ-C0CD71BDB2E1E2502BF5-R175-01).** Review intact manifest and object byte strings captured at unrelated points with no atomic ownership proof. Cannot qualify real-host namespace closure.


## Revision 176 — Real-source qualification boundary for U1-H

U1-H documents future qualification for one already-admitted immutable namespace-and-bytes view. It neither chooses a provider nor declares any general local filesystem path usable. Views and handles must be drained and the exact source sealed before positive structural qualification. The existing U1 grammar, U1-F boundary, signer requirements, root design, typed comparison and public AP1 scope retain their existing separate status.

Controlling design references: [reader.contract.md](../../apps/samueldb-archive-verify/src/reader.contract.md) · [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [coverage.contract.md](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [27-portability-conformance-and-vectors.md](27-portability-conformance-and-vectors.md).

**REQ-C0CD71BDB2E1E2502BF5-R176-01.** Portable U1 host verification MUST NOT infer directory-wide closure from checksum success or read-only permissions.

**TEST-C0CD71BDB2E1E2502BF5-R176-01 (NotRun; verifies REQ-C0CD71BDB2E1E2502BF5-R176-01).** A fully readable source exposes intact members without retained directory closure across them. Result remains Indeterminate, not structurally valid.


## Revision 184 — U1-F terminal arbitration and cleanup evidence

### Terminal barrier for the private synthetic invocation

The reader's phase decision is a candidate until the application grants the one terminal move. Finding invalid or unsupported bytes is not itself publication; facts observed before cancellation do not authorize a caller-visible result. This local U1-F design does not extend to public AP1 or U1-H.

1. Compose with one original invocation identity and admit the independent bounded result slot before starting the reader. A refusal before admission is an invocation control fact; do not construct an archive verdict or assume a report slot exists.
2. The reader prepares one redacted candidate. Before final selection, end all input views, dispose original backing and confirm source cleanup. A queued release is not confirmation. An unconfirmed discharge leaves the original obligation tracked and must not yield a settled structural result. Sink state cannot confirm cleanup.
3. Serialize accepted cancellation and terminal selection under one invocation-local authority. Sending a request to a worker is not acceptance. If cancellation is accepted before selection, discard the candidate and publish only the admitted cancellation observation after safe cleanup. If selection wins, move the already prepared result once; a late request cannot revoke it. Duplicate notices acquire no new result slot. The gate does no allocation, callback, I/O, disposal, parsing, hashing, or fallible resource transition.
4. Attempt delivery at most once, outside the terminal gate, to the bounded synthetic sink. Delivery refusal does not rewrite the selected result. The sink has neither cancel nor verification authority. An absent sink entry does not prove either rejection or successful delivery. Do not retry the reader.

Use controlled ordering at the authority rather than timestamps or thread wake order. Rev183 still controls the structural candidate. This amendment adds no public result type, status code, wire encoding, CLI, build or activation authority.

Controlling design references: [main.contract.md](../../apps/samueldb-archive-verify/src/main.contract.md) · [reader.contract.md](../../apps/samueldb-archive-verify/src/reader.contract.md) · [reservation.contract.md](../../crates/samueldb-resource/src/reservation.contract.md) · [diagnostic.contract.md](../../crates/samueldb-error/src/diagnostic.contract.md) · [27-portability-conformance-and-vectors.md](27-portability-conformance-and-vectors.md).

**REQ-C0CD71BDB2E1E2502BF5-R184-01.** U1-F MUST arbitrate accepted cancellation and one prepared terminal move after confirmed cleanup, independently of delivery.

**TEST-C0CD71BDB2E1E2502BF5-R184-01 (NotRun; verifies REQ-C0CD71BDB2E1E2502BF5-R184-01).** T-01 and T-02: control the winning order; observe exact release and at most one result.


## Revision 194 — Scoped design closure

### Exact private U1-F review
R174 private grammar, Rev175 sealed synthetic source, Rev183 phase precedence and Rev184 terminal owner unchanged. R193/R194 reader completes checked deterministic inventory, outer shallow framing, full selected descriptor rescans, exact independently admitted role/namespace closure and same-original member digest/framing; measured original input/expectations and fixed scratch S/result R backing separately held. No variable verification backing or fallback. Terminal selection requires confirmed actual custody release; cancel-first suppresses archive-derived result, sink separate. Positive StructurallyValidUnauthenticated means only exact original private fixture structural rules; no public AP1 registry, typed data coverage, authenticity/freshness, encryption, real host directory, import/restore, writable root or disclosure. Actual allocator/host, source/lock/compiler units and acceptance remain distinct execution requirements. Owner review of this private cell remains pending; no D4 promotion until exact scope approval/crosswalk. Ordinary command only refusal. All public AP1/U1-H gates outside.

Controlling design references: [ARCHITECTURE.md](../ARCHITECTURE.md) · [reader.contract.md](../../apps/samueldb-archive-verify/src/reader.contract.md) · [main.contract.md](../../apps/samueldb-archive-verify/src/main.contract.md) · [Cargo.toml.contract.md](../../apps/samueldb-archive-verify/Cargo.toml.contract.md) · [manifest.contract.md](../../crates/samueldb-archive-format/src/ap1/manifest.contract.md) · [member.contract.md](../../crates/samueldb-archive-format/src/ap1/member.contract.md) · [coverage.contract.md](../../crates/samueldb-archive-format/src/ap1/verify/coverage.contract.md) · [27-portability-conformance-and-vectors.md](27-portability-conformance-and-vectors.md).

**REQ-C0CD71BDB2E1E2502BF5-R194-01.** Private U1-F design review MUST distinguish exact complete structural/custody candidate from public/live archive capability and action authorization.

**TEST-C0CD71BDB2E1E2502BF5-R194-01 (NotRun; verifies REQ-C0CD71BDB2E1E2502BF5-R194-01).** U-194-11: same bytes offered through unqualified live source, public AP1 and exact synthetic source; only last eligible for private structural verdict after future qualification. No typed/provenance/write result in any case. NotRun.

**Design handoff disposition:** U1-F narrow design candidate — approval pending; no runtime qualification.

**Remaining gate:** Exact private U1-F design candidate; full owner scope approval pending (Rev179 approved only digest edge). Actual source/build/host/acceptance qualification separately NotRun..

No runtime, build, actual source, manifest or deployment authorization follows from this design-only amendment. Preserve earlier approved profile scopes and precedence.
