---
document_id: "SDB-DOC-3D357623B8AB4EEB3917"
title: "SamuelDB · Large exact-number implementation contracts"
document_type: "scoped-design-refinement"
schema_version: "1.0.0"
revision: 2
package_revision: 152
status: "draft"
implementation_status: "not-assessed"
component: "docs/implementation/471-r140-large-exact-number-implementation-contracts"
contract_level: 3
design_path: "docs/implementation/471-r140-large-exact-number-implementation-contracts.md"
implementation_path: null
parent_contract: "docs/ARCHITECTURE.md"
parent_basis: "design hierarchy"
dependencies: []
dependency_status: "no independently approved direct dependency list asserted"
requirement_ids: []
test_ids: []
referenced_requirement_ids: []
prior_document_sha256: "fa1dbdcc4d88aabba48a6fe0e0b69f92eb244bb86d25cf7676d3aba158a157fd"
source_revision: "Rev145"
coverage_status: "R152 specific-evidence-gaps-owner-review-pending"
maturity: "unassessed"
runtime_evidence: "NotRun"
prior_msds_document_sha256: "5632268777d5c2b89cd660db9fbac1ab0d870157c0c81b1929727e6f06cd3e5b"
coverage_review: {"role":"scoped-design-refinement","source":"Rev151 exact body","disposition":"specific-evidence-gaps-owner-review-pending","evidence_locator_gaps":["interface","requirements","dependency","failure"],"unresolved_local_document_links":[],"semantic_certification":"pending","existing_id_locations":{}}
---

# SamuelDB · Large exact-number implementation contracts

**Revision 140 · design only.** 141 scoped contracts cover 126 planned Rust files. The goal is to preserve exact large values or return a typed refusal. This design neither promises a particular digit throughput nor claims a build or benchmark has run. G1-V is a volatile, explicitly admitted local typed profile. D1C, query-language, framed and external SDK paths have separate gates.

## Ready-to-implement reference path

1. **Own the representation.** Integer has normalized sign and magnitude; Decimal is a normalized exact coefficient and signed exponent; Rational is a reduced fraction with positive denominator. A physically representable exponent can be huge without constructing its power of ten. Do not use host floating point, locale formats, narrowing conversions, decimal presentation scale, or serialized byte sort as an exact numeric oracle. Keep Integer/Decimal/Rational distinct where type identity matters.
2. **Check and reserve before work.** Inspect scope first, then checked length/envelope and resource limits, then value/domain validity. Treat parsing, exponent alignment, cross multiplication, canonical encode, staging and retained roots as distinct charge owners. An unaffordable operation does not establish invalid numeric meaning; no partial value, replacement approximation or implied receipt may escape. Scope/validation/resource errors follow their owning contracts.
3. **Preserve exact results through reads and persistence boundaries.** Typed relational puts require complete canonical rows; nullable fields need explicit Null where permitted. Native G1-V readers bind a single intact root/epoch/frontier, even if a successor contains a larger value. Numeric ordering uses the applicable published comparator. Later D1C qualification requires exact format and durable-provider proof and does not inherit success from a volatile path. No support for mixed implicit casts or a formatter that silently limits precision.
4. **Keep the supported boundary visible.** SQL/SDL or SDK routes require specific editions and lossless representation. Explicit named rounding where allowed is separate from an exact result. Out-of-process or network features cannot be enabled through this packet. Exactness and time/memory costs are different observations; measure with fixed case, target, grant and resident-state conditions before publishing a capacity figure.

Controlling documents: [G1-V numeric algorithms](86-g1v-exact-numeric-kernels.md), [budget, errors and CV1](87-g1v-resources-errors-and-cv1.md), [typed row/key rules](73-d1c-rows-keys-and-reads.md), [first-build release order](88-g1v-acceptance-and-release-order.md), and [the evidence index](466-r135-complete-implementation-evidence-index.md#all-active-file-evidence-worksheets). The current pinned repository baseline and CI/CD design are unchanged.

## Independent arithmetic anchors

The following math facts were checked against an independent integer/fraction reference. They are not SamuelDB execution results and do not establish a passing capacity bound.

| Fixture | Exact observations to prove where admitted |
|---|---|
| n = 10^1000 | n and n+1 have 1001 digits and differ by 1. Modulo 10 gives 0 and 1. Negative adjacent values reverse order. |
| 2^4096 − 1 plus 1 | Adds to 2^4096, requiring 513 significant magnitude bytes if written unsigned big-endian; that length alone is not a CV1 frame. |
| (10^1000 + 1) divided by 3 | Quotient/remainder recombine exactly and the positive remainder is 2. |
| 1/2^64 and 5/3 | The former has exact finite decimal coefficient 5^64 at exponent −64; the latter has no terminating decimal. If budget prevents establishing the result, report only resource refusal. |

## Contract index

### Resource, errors and transaction publication (12)

| Contract | Planned source file |
|---|---|
| [LN-RES-001: parent plus child budget](../../crates/samueldb-resource/src/admission.contract.md#ln-res-001) | `crates/samueldb-resource/src/admission.rs` |
| [LN-RES-002: finite counter no wrap](../../crates/samueldb-resource/src/budget.contract.md#ln-res-002) | `crates/samueldb-resource/src/budget.rs` |
| [LN-RES-003: measure then charge](../../crates/samueldb-resource/src/estimate.contract.md#ln-res-003) | `crates/samueldb-resource/src/estimate.rs` |
| [LN-RES-004: scratch cancel cleanup](../../crates/samueldb-resource/src/reservation.contract.md#ln-res-004) | `crates/samueldb-resource/src/reservation.rs` |
| [LN-RES-005: isolated tenant accounting](../../crates/samueldb-resource/src/accounting.contract.md#ln-res-005) | `crates/samueldb-resource/src/accounting.rs` |
| [LN-RES-006: retained vs scratch](../../crates/samueldb-resource/src/usage.contract.md#ln-res-006) | `crates/samueldb-resource/src/usage.rs` |
| [LN-RES-007: no quota bypass](../../crates/samueldb-resource/src/priority.contract.md#ln-res-007) | `crates/samueldb-resource/src/priority.rs` |
| [LN-RES-008: bounded backpressure](../../crates/samueldb-resource/src/backpressure.contract.md#ln-res-008) | `crates/samueldb-resource/src/backpressure.rs` |
| [LN-RES-009: scalar stage error order](../../crates/samueldb-error/src/error_code.contract.md#ln-res-009) | `crates/samueldb-error/src/error_code.rs` |
| [LN-RES-010: exact output never partial](../../crates/samueldb-error/src/result.contract.md#ln-res-010) | `crates/samueldb-error/src/result.rs` |
| [LN-RES-011: wide value snapshot root](../../crates/samueldb-mvcc/src/snapshot.contract.md#ln-res-011) | `crates/samueldb-mvcc/src/snapshot.rs` |
| [LN-RES-012: numeric cancel before publication](../../crates/samueldb-transaction/src/commit.contract.md#ln-res-012) | `crates/samueldb-transaction/src/commit.rs` |

### Integer, Decimal and Rational reference kernels (24)

| Contract | Planned source file |
|---|---|
| [LN-NUM-001: carry three limbs](../../crates/samueldb-numeric/src/limb.contract.md#ln-num-001) | `crates/samueldb-numeric/src/limb.rs` |
| [LN-NUM-002: borrow through zero](../../crates/samueldb-numeric/src/limb.contract.md#ln-num-002) | `crates/samueldb-numeric/src/limb.rs` |
| [LN-NUM-003: max product slot](../../crates/samueldb-numeric/src/bigint.contract.md#ln-num-003) | `crates/samueldb-numeric/src/bigint.rs` |
| [LN-NUM-004: opposite sign cancellation](../../crates/samueldb-numeric/src/sign.contract.md#ln-num-004) | `crates/samueldb-numeric/src/sign.rs` |
| [LN-NUM-005: opposite sign small residual](../../crates/samueldb-numeric/src/arithmetic.contract.md#ln-num-005) | `crates/samueldb-numeric/src/arithmetic.rs` |
| [LN-NUM-006: integer division negative divisor](../../crates/samueldb-numeric/src/bigint.contract.md#ln-num-006) | `crates/samueldb-numeric/src/bigint.rs` |
| [LN-NUM-007: integer division two negatives](../../crates/samueldb-numeric/src/bigint.contract.md#ln-num-007) | `crates/samueldb-numeric/src/bigint.rs` |
| [LN-NUM-008: integer division small dividend](../../crates/samueldb-numeric/src/arithmetic.contract.md#ln-num-008) | `crates/samueldb-numeric/src/arithmetic.rs` |
| [LN-NUM-009: decimal normalize wide exponent](../../crates/samueldb-numeric/src/bigdecimal.contract.md#ln-num-009) | `crates/samueldb-numeric/src/bigdecimal.rs` |
| [LN-NUM-010: decimal zero exponent discard](../../crates/samueldb-numeric/src/bigdecimal.contract.md#ln-num-010) | `crates/samueldb-numeric/src/bigdecimal.rs` |
| [LN-NUM-011: decimal adjusted exp order](../../crates/samueldb-numeric/src/comparison.contract.md#ln-num-011) | `crates/samueldb-numeric/src/comparison.rs` |
| [LN-NUM-012: decimal negative order](../../crates/samueldb-numeric/src/comparison.contract.md#ln-num-012) | `crates/samueldb-numeric/src/comparison.rs` |
| [LN-NUM-013: decimal alignment cancel](../../crates/samueldb-numeric/src/bigdecimal.contract.md#ln-num-013) | `crates/samueldb-numeric/src/bigdecimal.rs` |
| [LN-NUM-014: decimal alignment refusal](../../crates/samueldb-numeric/src/bigdecimal.contract.md#ln-num-014) | `crates/samueldb-numeric/src/bigdecimal.rs` |
| [LN-NUM-015: decimal product no alignment](../../crates/samueldb-numeric/src/bigdecimal.contract.md#ln-num-015) | `crates/samueldb-numeric/src/bigdecimal.rs` |
| [LN-NUM-016: rational negative denominator](../../crates/samueldb-numeric/src/bigrational.contract.md#ln-num-016) | `crates/samueldb-numeric/src/bigrational.rs` |
| [LN-NUM-017: rational zero after sum](../../crates/samueldb-numeric/src/bigrational.contract.md#ln-num-017) | `crates/samueldb-numeric/src/bigrational.rs` |
| [LN-NUM-018: rational cross cancel product](../../crates/samueldb-numeric/src/bigrational.contract.md#ln-num-018) | `crates/samueldb-numeric/src/bigrational.rs` |
| [LN-NUM-019: rational division sign](../../crates/samueldb-numeric/src/bigrational.contract.md#ln-num-019) | `crates/samueldb-numeric/src/bigrational.rs` |
| [LN-NUM-020: rational compare cross product](../../crates/samueldb-numeric/src/comparison.contract.md#ln-num-020) | `crates/samueldb-numeric/src/comparison.rs` |
| [LN-NUM-021: terminating wide rational](../../crates/samueldb-numeric/src/conversion.contract.md#ln-num-021) | `crates/samueldb-numeric/src/conversion.rs` |
| [LN-NUM-022: nonterminating after proof](../../crates/samueldb-numeric/src/conversion.contract.md#ln-num-022) | `crates/samueldb-numeric/src/conversion.rs` |
| [LN-NUM-023: quantize wide tie even](../../crates/samueldb-numeric/src/rounding.contract.md#ln-num-023) | `crates/samueldb-numeric/src/rounding.rs` |
| [LN-NUM-024: quantize no double round](../../crates/samueldb-numeric/src/rounding.contract.md#ln-num-024) | `crates/samueldb-numeric/src/rounding.rs` |

### Canonical bytes and durable storage boundaries (22)

| Contract | Planned source file |
|---|---|
| [LN-ENC-001: integer canonical sign](../../crates/samueldb-encoding/src/canonical.contract.md#ln-enc-001) | `crates/samueldb-encoding/src/canonical.rs` |
| [LN-ENC-002: large power encode roundtrip](../../crates/samueldb-encoding/src/encoder.contract.md#ln-enc-002) | `crates/samueldb-encoding/src/encoder.rs` |
| [LN-ENC-003: leb length boundary](../../crates/samueldb-encoding/src/decoder.contract.md#ln-enc-003) | `crates/samueldb-encoding/src/decoder.rs` |
| [LN-ENC-004: extreme decimal without expansion](../../crates/samueldb-encoding/src/numeric_encoding.contract.md#ln-enc-004) | `crates/samueldb-encoding/src/numeric_encoding.rs` |
| [LN-ENC-005: rational child boundaries](../../crates/samueldb-encoding/src/composite_encoding.contract.md#ln-enc-005) | `crates/samueldb-encoding/src/composite_encoding.rs` |
| [LN-ENC-006: declared type key refusal](../../crates/samueldb-encoding/src/type_encoding.contract.md#ln-enc-006) | `crates/samueldb-encoding/src/type_encoding.rs` |
| [LN-ENC-007: bootstrap before values](../../crates/samueldb-encoding/src/format_version.contract.md#ln-enc-007) | `crates/samueldb-encoding/src/format_version.rs` |
| [LN-ENC-008: malformed inner exceeded grant](../../crates/samueldb-encoding/src/validation.contract.md#ln-enc-008) | `crates/samueldb-encoding/src/validation.rs` |
| [LN-ENC-009: crc versus value proof](../../crates/samueldb-encoding/src/checksum.contract.md#ln-enc-009) | `crates/samueldb-encoding/src/checksum.rs` |
| [LN-ENC-010: version compatibility no cross type](../../crates/samueldb-encoding/src/compatibility.contract.md#ln-enc-010) | `crates/samueldb-encoding/src/compatibility.rs` |
| [LN-ENC-011: ap1 logical coverage](../../crates/samueldb-encoding/src/interchange.contract.md#ln-enc-011) | `crates/samueldb-encoding/src/interchange.rs` |
| [LN-ENC-012: public decoder typed scope](../../crates/samueldb-encoding/src/lib.contract.md#ln-enc-012) | `crates/samueldb-encoding/src/lib.rs` |
| [LN-ENC-013: d1c typed scan numeric not bytes](../../crates/samueldb-storage-api/src/iterator.contract.md#ln-enc-013) | `crates/samueldb-storage-api/src/iterator.rs` |
| [LN-ENC-014: volatile exact pair](../../crates/samueldb-storage-memory/src/store.contract.md#ln-enc-014) | `crates/samueldb-storage-memory/src/store.rs` |
| [LN-ENC-015: optional btree key comparator](../../crates/samueldb-storage-btree/src/cursor.contract.md#ln-enc-015) | `crates/samueldb-storage-btree/src/cursor.rs` |
| [LN-ENC-016: physical page extent](../../crates/samueldb-storage-native/src/page.contract.md#ln-enc-016) | `crates/samueldb-storage-native/src/page.rs` |
| [LN-ENC-017: d1c row key canonical match](../../crates/samueldb-storage-native/src/segment.contract.md#ln-enc-017) | `crates/samueldb-storage-native/src/segment.rs` |
| [LN-ENC-018: mutation type and batch preimage](../../crates/samueldb-wal/src/record.contract.md#ln-enc-018) | `crates/samueldb-wal/src/record.rs` |
| [LN-ENC-019: wal large prefix tail stop](../../crates/samueldb-wal/src/reader.contract.md#ln-enc-019) | `crates/samueldb-wal/src/reader.rs` |
| [LN-ENC-020: checkpoint live version exactness](../../crates/samueldb-checkpoint/src/validation.contract.md#ln-enc-020) | `crates/samueldb-checkpoint/src/validation.rs` |
| [LN-ENC-021: replay exact adjacent integers](../../crates/samueldb-recovery/src/replay.contract.md#ln-enc-021) | `crates/samueldb-recovery/src/replay.rs` |
| [LN-ENC-022: b1 large value inspection](../../crates/samueldb-backup/src/verification.contract.md#ln-enc-022) | `crates/samueldb-backup/src/verification.rs` |

### Typed keys, schemas and execution (21)

| Contract | Planned source file |
|---|---|
| [LN-QRY-001: wide key typed descriptor](../../crates/samueldb-catalog/src/object.contract.md#ln-qry-001) | `crates/samueldb-catalog/src/object.rs` |
| [LN-QRY-002: separate catalog and data coordinates](../../crates/samueldb-catalog/src/version.contract.md#ln-qry-002) | `crates/samueldb-catalog/src/version.rs` |
| [LN-QRY-003: typed full row null not omitted](../../crates/samueldb-schema/src/field.contract.md#ln-qry-003) | `crates/samueldb-schema/src/field.rs` |
| [LN-QRY-004: canonical key slot agreement](../../crates/samueldb-schema/src/validation.contract.md#ln-qry-004) | `crates/samueldb-schema/src/validation.rs` |
| [LN-QRY-005: sparse decimal no type upgrade](../../crates/samueldb-schema/src/schema.contract.md#ln-qry-005) | `crates/samueldb-schema/src/schema.rs` |
| [LN-QRY-006: descriptor alter not needed for size](../../crates/samueldb-schema/src/compatibility.contract.md#ln-qry-006) | `crates/samueldb-schema/src/compatibility.rs` |
| [LN-QRY-007: typed primary range ordered oracle](../../crates/samueldb-index-api/src/index_key.contract.md#ln-qry-007) | `crates/samueldb-index-api/src/index_key.rs` |
| [LN-QRY-008: typed text order not integer conversion](../../crates/samueldb-index-api/src/index_scan.contract.md#ln-qry-008) | `crates/samueldb-index-api/src/index_scan.rs` |
| [LN-QRY-009: exact hash collision separated](../../crates/samueldb-index-hash/src/lib.contract.md#ln-qry-009) | `crates/samueldb-index-hash/src/lib.rs` |
| [LN-QRY-010: canonical decimal set role](../../crates/samueldb-index-api/src/index_descriptor.contract.md#ln-qry-010) | `crates/samueldb-index-api/src/index_descriptor.rs` |
| [LN-QRY-011: sql0 parameter integer sign width](../../crates/samueldb-query/src/parameter.contract.md#ln-qry-011) | `crates/samueldb-query/src/parameter.rs` |
| [LN-QRY-012: sparse decimal comparison query](../../crates/samueldb-query/src/expression.contract.md#ln-qry-012) | `crates/samueldb-query/src/expression.rs` |
| [LN-QRY-013: sql0 bind no cast shortcut](../../crates/samueldb-query/src/validation.contract.md#ln-qry-013) | `crates/samueldb-query/src/validation.rs` |
| [LN-QRY-014: signed integer reference order](../../crates/samueldb-query/src/execution/executor.contract.md#ln-qry-014) | `crates/samueldb-query/src/execution/executor.rs` |
| [LN-QRY-015: later grp cancellation exact](../../crates/samueldb-query/src/execution/aggregation.contract.md#ln-qry-015) | `crates/samueldb-query/src/execution/aggregation.rs` |
| [LN-QRY-016: join wide exact key dedup guard](../../crates/samueldb-query/src/execution/join.contract.md#ln-qry-016) | `crates/samueldb-query/src/execution/join.rs` |
| [LN-QRY-017: large bound sort count](../../crates/samueldb-query/src/execution/sort.contract.md#ln-qry-017) | `crates/samueldb-query/src/execution/sort.rs` |
| [LN-QRY-018: bag reproducibility wide](../../crates/samueldb-query/src/reproducibility.contract.md#ln-qry-018) | `crates/samueldb-query/src/reproducibility.rs` |
| [LN-QRY-019: time origin wide negative floor](../../crates/samueldb-query/src/execution/time_buckets.contract.md#ln-qry-019) | `crates/samueldb-query/src/execution/time_buckets.rs` |
| [LN-QRY-020: exact indexless candidate safety](../../crates/samueldb-index-api/src/index.contract.md#ln-qry-020) | `crates/samueldb-index-api/src/index.rs` |
| [LN-QRY-021: plan fingerprint wide scope](../../crates/samueldb-query/src/logical_plan.contract.md#ln-qry-021) | `crates/samueldb-query/src/logical_plan.rs` |

### Separately qualified SQL and SDL frontends (21)

| Contract | Planned source file |
|---|---|
| [LN-LNG-001: sdl literal span](../../crates/languages/samueldb-sdl/src/lexer/scanner.contract.md#ln-lng-001) | `crates/languages/samueldb-sdl/src/lexer/scanner.rs` |
| [LN-LNG-002: sdl complete token handoff](../../crates/languages/samueldb-sdl/src/lexer/mod.contract.md#ln-lng-002) | `crates/languages/samueldb-sdl/src/lexer/mod.rs` |
| [LN-LNG-003: sdl typed literal tree](../../crates/languages/samueldb-sdl/src/ast/mod.contract.md#ln-lng-003) | `crates/languages/samueldb-sdl/src/ast/mod.rs` |
| [LN-LNG-004: sdl scale bearing statement](../../crates/languages/samueldb-sdl/src/ast/statement.contract.md#ln-lng-004) | `crates/languages/samueldb-sdl/src/ast/statement.rs` |
| [LN-LNG-005: sdl exact format roundtrip](../../crates/languages/samueldb-sdl/src/formatter.contract.md#ln-lng-005) | `crates/languages/samueldb-sdl/src/formatter.rs` |
| [LN-LNG-006: sdl rational operands](../../crates/languages/samueldb-sdl/src/parser/expression.contract.md#ln-lng-006) | `crates/languages/samueldb-sdl/src/parser/expression.rs` |
| [LN-LNG-007: sdl no cross type coercion](../../crates/languages/samueldb-language-api/src/surface/expression.contract.md#ln-lng-007) | `crates/languages/samueldb-language-api/src/surface/expression.rs` |
| [LN-LNG-008: sdl count width](../../crates/languages/samueldb-sdl/src/parser/statement.contract.md#ln-lng-008) | `crates/languages/samueldb-sdl/src/parser/statement.rs` |
| [LN-LNG-009: sdl denominator zero](../../crates/languages/samueldb-sdl/src/lowering.contract.md#ln-lng-009) | `crates/languages/samueldb-sdl/src/lowering.rs` |
| [LN-LNG-010: sdl write large delta](../../crates/languages/samueldb-sdl/src/lowering/write.contract.md#ln-lng-010) | `crates/languages/samueldb-sdl/src/lowering/write.rs` |
| [LN-LNG-011: sdl key adjacent integers](../../crates/languages/samueldb-language-api/src/surface/lookup.contract.md#ln-lng-011) | `crates/languages/samueldb-language-api/src/surface/lookup.rs` |
| [LN-LNG-012: sdl temporal fixed position](../../crates/languages/samueldb-sdl/src/parser/temporal.contract.md#ln-lng-012) | `crates/languages/samueldb-sdl/src/parser/temporal.rs` |
| [LN-LNG-013: sdl media endpoint width](../../crates/languages/samueldb-sdl/src/parser/media_read.contract.md#ln-lng-013) | `crates/languages/samueldb-sdl/src/parser/media_read.rs` |
| [LN-LNG-014: sdl tensor stride budget](../../crates/languages/samueldb-sdl/src/parser/tensor_slice.contract.md#ln-lng-014) | `crates/languages/samueldb-sdl/src/parser/tensor_slice.rs` |
| [LN-LNG-015: sdl series exact ticks](../../crates/samueldb-query/src/language/timeseries/mod.contract.md#ln-lng-015) | `crates/samueldb-query/src/language/timeseries/mod.rs` |
| [LN-LNG-016: sdl vector exact distance](../../crates/samueldb-query/src/language/vector/mod.contract.md#ln-lng-016) | `crates/samueldb-query/src/language/vector/mod.rs` |
| [LN-LNG-017: sdl vector cap not width](../../crates/languages/samueldb-sdl/src/parser/vector_search.contract.md#ln-lng-017) | `crates/languages/samueldb-sdl/src/parser/vector_search.rs` |
| [LN-LNG-018: sdl bounded opaque diagnostic](../../crates/languages/samueldb-language-api/src/diagnostics.contract.md#ln-lng-018) | `crates/languages/samueldb-language-api/src/diagnostics.rs` |
| [LN-LNG-019: sql adjacent int lexing](../../crates/samueldb-query/src/language/sql/lexer.contract.md#ln-lng-019) | `crates/samueldb-query/src/language/sql/lexer.rs` |
| [LN-LNG-020: sql exact typed bind](../../crates/samueldb-query/src/language/sql/validation.contract.md#ln-lng-020) | `crates/samueldb-query/src/language/sql/validation.rs` |
| [LN-LNG-021: sql join post width](../../crates/samueldb-query/src/language/sql/parser.contract.md#ln-lng-021) | `crates/samueldb-query/src/language/sql/parser.rs` |

### Independent verification and benchmark design (21)

| Contract | Planned source file |
|---|---|
| [LN-VER-001: int limb carry](../../crates/samueldb-testkit/src/fixtures.contract.md#ln-ver-001) | `crates/samueldb-testkit/src/fixtures.rs` |
| [LN-VER-002: int product high term](../../crates/samueldb-testkit/src/property.contract.md#ln-ver-002) | `crates/samueldb-testkit/src/property.rs` |
| [LN-VER-003: signed division wide](../../tests/integration/numeric_roundtrip.contract.md#ln-ver-003) | `tests/integration/numeric_roundtrip.rs` |
| [LN-VER-004: gcd and rational cancel](../../examples/arbitrary_precision/src/main.contract.md#ln-ver-004) | `examples/arbitrary_precision/src/main.rs` |
| [LN-VER-005: strict decimal digits](../../fuzz/fuzz_targets/numeric_parse.contract.md#ln-ver-005) | `fuzz/fuzz_targets/numeric_parse.rs` |
| [LN-VER-006: signed zero encoding](../../fuzz/fuzz_targets/encoding_decode.contract.md#ln-ver-006) | `fuzz/fuzz_targets/encoding_decode.rs` |
| [LN-VER-007: decimal exponent metadata](../../tests/integration/resource_isolation.contract.md#ln-ver-007) | `tests/integration/resource_isolation.rs` |
| [LN-VER-008: decimal scale equality](../../tests/integration/sdk_compatibility.contract.md#ln-ver-008) | `tests/integration/sdk_compatibility.rs` |
| [LN-VER-009: exact finite convert](../../tests/integration/exact_units_and_comparison.contract.md#ln-ver-009) | `tests/integration/exact_units_and_comparison.rs` |
| [LN-VER-010: decimal alignment divergent](../../tests/integration/numeric_extended_profiles.contract.md#ln-ver-010) | `tests/integration/numeric_extended_profiles.rs` |
| [LN-VER-011: rational denominator other prime](../../tests/integration/sdl_conformance.contract.md#ln-ver-011) | `tests/integration/sdl_conformance.rs` |
| [LN-VER-012: wide key order](../../examples/relational/src/main.contract.md#ln-ver-012) | `examples/relational/src/main.rs` |
| [LN-VER-013: wide row atomic](../../tests/integration/transaction_atomicity.contract.md#ln-ver-013) | `tests/integration/transaction_atomicity.rs` |
| [LN-VER-014: large value staging](../../crates/samueldb-testkit/src/transactions.contract.md#ln-ver-014) | `crates/samueldb-testkit/src/transactions.rs` |
| [LN-VER-015: scale retention](../../crates/samueldb-testkit/src/storage.contract.md#ln-ver-015) | `crates/samueldb-testkit/src/storage.rs` |
| [LN-VER-016: qcontext rounding wide](../../tests/integration/rounded_symbolic_and_ad.contract.md#ln-ver-016) | `tests/integration/rounded_symbolic_and_ad.rs` |
| [LN-VER-017: interval tiny endpoints](../../tests/integration/exact_intervals_and_units.contract.md#ln-ver-017) | `tests/integration/exact_intervals_and_units.rs` |
| [LN-VER-018: vector wide exact score](../../examples/vector/src/main.contract.md#ln-ver-018) | `examples/vector/src/main.rs` |
| [LN-VER-019: same typed wide join](../../tests/integration/model_interoperability.contract.md#ln-ver-019) | `tests/integration/model_interoperability.rs` |
| [LN-VER-020: large sum advisory](../../tests/integration/forecast_explain_rebuild.contract.md#ln-ver-020) | `tests/integration/forecast_explain_rebuild.rs` |
| [LN-VER-021: time memory evidence join](../../crates/samueldb-testkit/src/safe_rust_gate.contract.md#ln-ver-021) | `crates/samueldb-testkit/src/safe_rust_gate.rs` |

### Typed consumers, adapters and interchange (20)

| Contract | Planned source file |
|---|---|
| [LN-API-001: sdk g1 big](../../sdks/rust/src/lib.contract.md#ln-api-001) | `sdks/rust/src/lib.rs` |
| [LN-API-002: sdk g1 rational](../../crates/samueldb-client/src/client.contract.md#ln-api-002) | `crates/samueldb-client/src/client.rs` |
| [LN-API-003: sdk g1 normal dec](../../crates/samueldb-client/src/lib.contract.md#ln-api-003) | `crates/samueldb-client/src/lib.rs` |
| [LN-API-004: w1 int exact](../../crates/samueldb-protocol/src/codec.contract.md#ln-api-004) | `crates/samueldb-protocol/src/codec.rs` |
| [LN-API-005: w1 frame bound](../../crates/samueldb-protocol/src/framing.contract.md#ln-api-005) | `crates/samueldb-protocol/src/framing.rs` |
| [LN-API-006: w1 tuple exact](../../crates/samueldb-protocol/src/negotiation.contract.md#ln-api-006) | `crates/samueldb-protocol/src/negotiation.rs` |
| [LN-API-007: w1 portable version](../../crates/samueldb-protocol/src/version.contract.md#ln-api-007) | `crates/samueldb-protocol/src/version.rs` |
| [LN-API-008: w1 rational credit](../../crates/samueldb-protocol/src/message.contract.md#ln-api-008) | `crates/samueldb-protocol/src/message.rs` |
| [LN-API-009: sdk o1 key scope](../../crates/samueldb-client/src/transaction.contract.md#ln-api-009) | `crates/samueldb-client/src/transaction.rs` |
| [LN-API-010: sdk w1 result link](../../crates/samueldb-client/src/connection.contract.md#ln-api-010) | `crates/samueldb-client/src/connection.rs` |
| [LN-API-011: client nonlossy error](../../crates/samueldb-client/src/error.contract.md#ln-api-011) | `crates/samueldb-client/src/error.rs` |
| [LN-API-012: server exact admission](../../crates/samueldb-server/src/admission.contract.md#ln-api-012) | `crates/samueldb-server/src/admission.rs` |
| [LN-API-013: server exact release](../../crates/samueldb-server/src/request.contract.md#ln-api-013) | `crates/samueldb-server/src/request.rs` |
| [LN-API-014: cli machine typed](../../crates/samueldb-cli/src/output.contract.md#ln-api-014) | `crates/samueldb-cli/src/output.rs` |
| [LN-API-015: cli input bound](../../crates/samueldb-cli/src/main.contract.md#ln-api-015) | `crates/samueldb-cli/src/main.rs` |
| [LN-API-016: cli query numeric](../../crates/samueldb-cli/src/commands/query.contract.md#ln-api-016) | `crates/samueldb-cli/src/commands/query.rs` |
| [LN-API-017: cli outcome identity](../../crates/samueldb-cli/src/commands/status.contract.md#ln-api-017) | `crates/samueldb-cli/src/commands/status.rs` |
| [LN-API-018: obs typed redaction](../../crates/samueldb-observability/src/redaction.contract.md#ln-api-018) | `crates/samueldb-observability/src/redaction.rs` |
| [LN-API-019: gov numeric evidence](../../crates/samueldb-governance/src/evidence_scope.contract.md#ln-api-019) | `crates/samueldb-governance/src/evidence_scope.rs` |
| [LN-API-020: foreign numeric projection](../../crates/samueldb-client/src/foreign_source.contract.md#ln-api-020) | `crates/samueldb-client/src/foreign_source.rs` |


## MSDS migration and readiness

The original contract below the metadata is preserved without rewriting its clauses. These are candidate evidence locations in the preserved Revision 145 body (line numbers start at its first line), not coverage certification. A heading or literal term alone does not establish a guarantee. Parent references retain their existing scope; no approval or precedence is inferred.

| Coverage area | Existing evidence location | Review state |
|---|---|---|
| Metadata | yaml front matter | Metadata recorded; not D4 |
| Purpose | L7: literal candidate | Review context |
| Ownership | L7: literal candidate | Review context |
| Does not own | L10: literal candidate | Review context |
| Requirements | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Invariants | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Dependencies | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Data model | L100: Typed keys, schemas and execution (21) | Review section |
| Interfaces | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Behaviour | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Integration | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Concurrency | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Scalability | L12: literal candidate | Review context |
| Determinism | L8: literal candidate | Review context |
| Resource safety | L27: Resource, errors and transaction publication (12) | Review section |
| Security | L8: literal candidate | Review context |
| Errors | L27: Resource, errors and transaction publication (12) | Review section |
| Recovery | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Serialization | L8: literal candidate | Review context |
| Compatibility | No independently located evidence for applicability review | Resolve, inherit explicitly or justify N/A |
| Observability | L8: literal candidate | Review context |
| Testing | L152: Independent verification and benchmark design (21) | Review section |
| Acceptance criteria | L12: literal candidate | Review context |
| Traceability | L25: Contract index | Review section |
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
| Acceptance evidence | L153–178, Independent verification and benchmark design (21); L155: &#124; Contract &#124; Planned source file &#124; | Review applicability and completeness |

Open evidence-location review: interface, requirements, dependency, failure. A missing indexed location is not proof of absent requirements.

Independent source review remains required to close exact interface types, lifecycle, cross-owner obligations, failure cases and acceptance criteria applicable to this file. Runtime tests remain NotRun. D4 not certified.

**Revision history:** R152 indexed source-backed evidence, preserved earlier clauses and identities, and recorded specific review blockers. No runtime or design maturity promotion.
