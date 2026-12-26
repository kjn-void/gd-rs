# C++ `gd` issues

Confirmed defects in the C++ GD library, each with a short program that triggers it. They
matter to the port because every C++ quirk must either become a tested compatibility
requirement or be rejected explicitly. [`compatibility.md`](compatibility.md) records
those decisions, and [`porting-plan.md`](porting-plan.md) covers scope and design.

All findings apply to GD `99f5ec6f608f9ccda93f07b1ea1a583e25ba20c9`, the pinned
submodule. File and line references are relative to `external/gd/source`. GD has no
checked-in unit tests, so it is a behavioral reference and not a trusted specification.
Paths that are not listed here have not been proved correct. The ODBC driver has been read but not
run, so it has no entries.

## Summary

**Memory** means an invalid read, write, or free. **Race** means unsynchronized access from
two threads. **Wrong result** means that GD returns or stores incorrect data without an error.

A checked box in the last column means that safe Rust cannot express the unsafe part: the
out-of-bounds or dangling access, the uninitialized read, or the data race. It does not mean
that safe Rust prevents the surrounding logic error. Checked indexing can still panic, and
incorrect parsing still compiles.

| Nr | ID | Finding | Kind | Safe Rust blocks it |
|---:|---|---|---|:---:|
| 1 | [DB-1](#db-1-copying-a-connection-closes-the-original) | Copying or move-assigning a SQLite connection closes the original | Memory | ☑ |
| 2 | [DB-2](#db-2-copied-and-moved-cursors-contain-uninitialized-pointers) | Copied and moved cursors contain uninitialized pointers | Memory | ☑ |
| 3 | [DB-3](#db-3-bound-text-must-outlive-the-bind-call-but-nothing-says-so) | Bound text and blobs are read after they are freed | Memory | ☑ |
| 4 | [DB-4](#db-4-text-longer-than-its-declared-varcharn-overflows-the-heap) | Text longer than its declared `VARCHAR(n)` overflows the heap | Memory | ☑ |
| 5 | [DB-5](#db-5-execute-ignores-the-length-of-its-string_view) | `execute` runs SQL outside the `string_view` it was given | Memory, wrong result | ☑ |
| 6 | [DB-6](#db-6-executing-on-a-closed-connection-crashes) | Executing on a closed connection crashes | Memory | ☑ |
| 7 | [DB-7](#db-7-one-failed-execute-breaks-a-prepared-statement) | One failed `execute` breaks a prepared statement | Wrong result | ☐ |
| 8 | [DB-8](#db-8-column-types-are-guessed-from-a-few-letters-of-the-declaration) | `BLOB`, `DOUBLE`, `NCHAR`, and other columns get the wrong type | Wrong result | ☐ |
| 9 | [DB-9](#db-9-the-name-of-an-unnamed-parameter-is-a-null-pointer) | The name of an unnamed parameter is a null pointer | Memory | ☑ |
| 10 | [DB-10](#db-10-close-leaves-the-connection-marked-open-and-can-leak-it) | `close` leaves the connection marked open and can leak it | Wrong result | ☐ |
| 11 | [DB-11](#db-11-record-buffers-are-allocated-as-arrays-and-freed-as-single-bytes) | Record buffers are allocated as arrays and freed as single bytes | Memory | ☑ |
| 12 | [DB-12](#db-12-interface-reference-counts-are-not-atomic) | SQLite interface reference counts are not atomic | Race | ☑ |
| 13 | [DB-13](#db-13-a-failed-row-makes-to_table-loop-forever) | A failed row makes `to_table` loop forever | Hang | ☐ |
| 14 | [VAL-1](#val-1-text-passed-as-string_view-is-read-one-byte-past-its-end) | Text passed as `string_view` is read one byte past its end | Memory | ☑ |
| 15 | [VAL-2](#val-2-assigning-a-variant-to-itself-destroys-its-value) | Assigning a variant to itself destroys its value | Memory, wrong result | ☑ |
| 16 | [VAL-3](#val-3-a-variant-built-from-binary-stores-the-wrong-bytes) | A variant built from `binary` stores the wrong bytes | Memory, wrong result | ☑ |
| 17 | [VAL-4](#val-4-operator-is-not-a-valid-ordering) | `variant_view::operator<` is not a valid ordering | Memory, wrong result | ☑ |
| 18 | [VAL-5](#val-5-converting-a-double-to-text-loses-its-value) | Converting a `double` to text loses its value | Wrong result | ☐ |
| 19 | [VAL-6](#val-6-new_uuid_s-is-not-safe-to-call-from-two-threads) | `new_uuid_s` shares one unsynchronized random engine | Race | ☑ |
| 20 | [VAL-7](#val-7-parsing-an-invalid-uuid-reads-outside-the-lookup-table) | Parsing an invalid UUID reads outside the lookup table | Memory, wrong result | ☑ |
| 21 | [VAL-8](#val-8-reading-a-float-or-double-returns-a-different-number) | Reading a binary `float` or `double` returns a different number | Wrong result | ☐ |
| 22 | [VAL-9](#val-9-reading-past-the-end-is-not-reported) | Reading binary data past the end is not reported | Wrong result | ☐ |
| 23 | [VAL-10](#val-10-hex-decoding-accepts-characters-that-are-not-hex) | Hex decoding accepts characters that are not hex | Wrong result | ☐ |
| 24 | [VAL-11](#val-11-converting-text-to-a-number-ignores-failure) | Converting text to a number ignores failure | Undefined behavior | ☑ |
| 25 | [VAL-12](#val-12-uuid_generate_g-does-not-produce-version-4-uuids) | `uuid_generate_g` does not produce version 4 UUIDs | Wrong result | ☐ |
| 26 | [VAL-13](#val-13---and--are-detected-as-numbers) | `-` and `.` are detected as numbers | Wrong result | ☐ |
| 27 | [ARG-1](#arg-1-moving-sharedarguments-deletes-a-static-object) | Moving `shared::arguments` deletes a static object | Memory | ☑ |
| 28 | [ARG-2](#arg-2-self-assignment-of-sharedarguments-uses-freed-memory) | Self-assignment of `shared::arguments` uses freed memory | Memory | ☑ |
| 29 | [ARG-3](#arg-3-constructing-from-a-const-container-overwrites-the-container) | Constructing `shared::arguments` from a `const` container overwrites it | Memory | ☑ |
| 30 | [ARG-4](#arg-4-the-shared-reference-count-is-not-atomic) | The `shared::arguments` reference count is not atomic | Race | ☑ |
| 31 | [ARG-5](#arg-5-self-assignment-of-arguments-empties-it) | Self-assignment of `arguments` empties it | Wrong result | ☑ |
| 32 | [ARG-6](#arg-6-a-name-longer-than-255-bytes-corrupts-the-list) | An argument name longer than 255 bytes corrupts the list | Wrong result | ☐ |
| 33 | [ARG-7](#arg-7-appending-one-of-the-lists-own-values-uses-freed-memory) | Appending one of the list's own values uses freed memory | Memory | ☑ |
| 34 | [ARG-8](#arg-8-uri-output-repeats-earlier-fields) | URI output repeats earlier fields | Wrong result | ☐ |
| 35 | [ARG-9](#arg-9-json-output-does-not-escape-names-and-repeats-wide-strings) | JSON output does not escape names and repeats wide strings | Wrong result | ☐ |
| 36 | [ARG-10](#arg-10-yaml-output-changes-the-type-of-strings) | YAML output changes the type of strings | Wrong result | ☐ |
| 37 | [ARG-11](#arg-11-storing-a-string-in-sharedarguments-copies-bytes-after-its-end) | Storing a string in `shared::arguments` copies bytes after its end | Memory | ☑ |
| 38 | [ARG-12](#arg-12--on-arg-and-arg_view-is-inverted) | `==` on `arg` and `arg_view` is inverted | Wrong result | ☐ |
| 39 | [MEM-1](#mem-1-arenaclear-leaks-every-block-except-the-first) | `arena::clear` leaks every block except the first | Leak | ☑ |
| 40 | [MEM-2](#mem-2-an-aligned-arena-allocation-can-return-null) | An aligned `arena` allocation can return null | Memory | ☑ |
| 41 | [MEM-3](#mem-3-borrowarena-aligns-the-offset-not-the-address) | `borrow::arena` aligns the offset, not the address | Undefined behavior | ☑ |
| 42 | [MEM-4](#mem-4-borrowarena-reports-success-when-it-has-no-room) | `borrow::arena` reports success when it has no room | Memory | ☑ |
| 43 | [MEM-5](#mem-5-moving-a-small-stackvector-into-a-large-one-overflows-the-stack) | Moving a small `stack::vector` into a large one overflows the stack | Memory | ☑ |
| 44 | [MEM-6](#mem-6-vectorpush_back-and-insert-with-an-element-of-the-same-vector-go-wrong) | `vector::push_back` and `insert` with an element of the same vector go wrong | Memory, wrong result | ☑ |
| 45 | [TAB-1](#tab-1-copying-a-table-frees-the-columns-of-the-original) | Copying a `table` or `arguments::table` frees the original's columns | Memory | ☑ |
| 46 | [TAB-2](#tab-2-sharing-columns-between-threads-corrupts-their-reference-count) | Sharing columns between threads corrupts their reference count | Race | ☑ |
| 47 | [TAB-3](#tab-3-new-rows-in-a-null-enabled-table-are-neither-null-nor-initialized) | New rows in a null-enabled table are neither null nor initialized | Memory, wrong result | ☑ |
| 48 | [TAB-4](#tab-4-text-that-does-not-fit-a-fixed-size-column-is-dropped-silently) | Text that does not fit a fixed-size column is dropped silently | Memory, wrong result | ☑ |
| 49 | [TAB-5](#tab-5-sorting-an-empty-table-reads-out-of-bounds) | Sorting an empty table reads out of bounds | Memory | ☑ |
| 50 | [TAB-6](#tab-6-tag_sort_index-does-not-sort-columns-with-nulls) | `tag_sort_index` does not sort columns with nulls | Wrong result | ☐ |
| 51 | [TAB-7](#tab-7-tag_sort_index-takes-quadratic-time-on-nearly-sorted-data) | `tag_sort_index` takes quadratic time on nearly sorted data | Slow | ☐ |
| 52 | [TAB-8](#tab-8-ascending-bubble-sort-ignores-part-of-a-sub-range) | Ascending bubble sort ignores part of a sub-range | Wrong result | ☐ |
| 53 | [TAB-9](#tab-9-the-selection-sort-range-check-tests-the-wrong-sum) | The selection-sort range check tests the wrong sum | Wrong check | ☐ |
| 54 | [TAB-10](#tab-10-searching-an-index-for-a-missing-key-reports-a-match) | Searching an index for a missing key reports a match | Wrong result | ☐ |
| 55 | [TAB-11](#tab-11-index_string-keeps-views-into-table-storage) | `index_string` keeps views into table storage | Memory | ☑ |
| 56 | [TAB-12](#tab-12-ordinary-tables-use-misaligned-integers) | Ordinary tables use misaligned integers | Memory | ☑ |
| 57 | [TAB-13](#tab-13-null-flags-wrap-around-after-column-31) | Null flags wrap around after column 31 | Wrong result | ☑ |
| 58 | [TAB-14](#tab-14-reading-a-serialized-table-trusts-every-size-in-the-buffer) | Reading a serialized table trusts every size in the buffer | Memory | ☑ |
| 59 | [TAB-15](#tab-15-loading-a-serialized-table-changes-its-values) | Loading a serialized table changes its values | Wrong result | ☐ |
| 60 | [TAB-16](#tab-16-copying-a-table-with-per-row-arguments-shares-them-without-counting) | Copying a table with per-row arguments shares them without counting | Memory | ☑ |
| 61 | [TAB-17](#tab-17-averages-variances-and-percentiles-cannot-be-computed) | Averages, variances, and percentiles cannot be computed | Build, hang, wrong result | ☐ |
| 62 | [SIMD-1](#simd-1-every-cell-reads-as-the-first-cell) | Every cell of a SIMD table reads as the first cell | Wrong result | ☐ |
| 63 | [SIMD-2](#simd-2-null-flags-are-written-outside-the-table) | Null flags of a SIMD table are written outside the table | Memory | ☑ |
| 64 | [SIMD-3](#simd-3-reference-strings-are-not-stored) | A SIMD table does not store reference strings | Wrong result | ☐ |
| 65 | [SIMD-4](#simd-4-declared-functions-are-missing) | Declared SIMD table functions are missing | Build | ☐ |
| 66 | [SIMD-5](#simd-5-destroying-a-table-leaks-its-columns) | Destroying a SIMD table leaks its columns | Leak | ☑ |
| 67 | [SIMD-6](#simd-6-a-partly-filled-pack-cannot-be-read-as-a-span) | A partly filled SIMD pack cannot be read as a span | Memory | ☑ |
| 68 | [TIO-1](#tio-1-table-json-is-not-a-json-document) | Table JSON has no enclosing array and does not escape quotes | Wrong result | ☐ |
| 69 | [TIO-2](#tio-2-table-json-with-column-names-loses-columns-or-names) | Table JSON with column names loses columns or names | Wrong result | ☐ |
| 70 | [TIO-3](#tio-3-csv-output-has-an-extra-comma-after-every-row) | CSV output has an extra comma after every row | Wrong result | ☐ |
| 71 | [TIO-4](#tio-4-csv-input-returns-wrong-cells-and-reports-success) | CSV input returns wrong cells and reports success | Memory, wrong result | ☑ |
| 72 | [TIO-5](#tio-5-generated-insert-statements-change-values) | Generated `INSERT` statements change values | Wrong result | ☐ |
| 73 | [TIO-6](#tio-6-a-card-layout-narrower-than-three-columns-pads-each-line-to-4-gb) | A card layout narrower than three columns pads each line to 4 GB | Hang | ☐ |
| 74 | [TXT-1](#txt-1-splitting-on-a-multi-character-separator-returns-wrong-text) | Splitting on a multi-character separator returns wrong text | Memory, wrong result | ☑ |
| 75 | [TXT-2](#txt-2-trim_left-removes-a-character-that-is-not-a-space) | `trim_left` removes a character that is not a space | Memory, wrong result | ☑ |
| 76 | [TXT-3](#txt-3-move-assigning-a-gdutf8string-frees-its-buffer-twice) | Move-assigning a `gd::utf8::string` frees its buffer twice | Memory | ☑ |
| 77 | [TXT-4](#txt-4-assign-reports-the-wrong-length) | `gd::utf8::string::assign` reports the wrong length | Wrong result | ☐ |
| 78 | [TXT-5](#txt-5-changing-a-copy-of-a-gdutf8string-changes-the-original) | Changing a copy of a `gd::utf8::string` changes the original | Memory, wrong result | ☑ |
| 79 | [TXT-6](#txt-6-appending-a-gdutf8string-to-itself-uses-freed-memory) | Appending a `gd::utf8::string` to itself uses freed memory | Memory | ☑ |
| 80 | [TXT-7](#txt-7-copies-of-a-gdutf8string-are-not-independent-across-threads) | Copies of a `gd::utf8::string` race on their reference count | Race | ☑ |
| 81 | [TXT-8](#txt-8-string_transport-never-uses-the-buffer-it-borrows) | `string_transport` never uses the buffer it borrows | Wrong check | ☐ |
| 82 | [TXT-9](#txt-9-assigning-or-appending-a-string_transport-to-itself-uses-freed-memory) | Assigning or appending a `string_transport` to itself uses freed memory | Memory | ☑ |
| 83 | [TXT-10](#txt-10-string_transportinsert-into-an-empty-string-omits-the-terminator) | `string_transport::insert` into an empty string omits the terminator | Memory | ☑ |
| 84 | [TXT-11](#txt-11-a-truncated--escape-hangs-or-crashes-the-uri-decoder) | A truncated `%` escape hangs or crashes the URI decoder | Memory, hang | ☑ |
| 85 | [TXT-12](#txt-12-validation-rejects-text-that-ends-in-a-multi-byte-character) | UTF-8 validation rejects text that ends in a multi-byte character | Wrong result | ☐ |
| 86 | [TXT-13](#txt-13-find-misses-a-match-at-the-end) | `gd::utf8::string::find` misses a match at the end | Wrong result | ☐ |
| 87 | [TXT-14](#txt-14-count-hangs-or-overruns-on-invalid-utf-8) | `gd::utf8::count` hangs or overruns on invalid UTF-8 | Memory, hang | ☑ |
| 88 | [TXT-15](#txt-15-c-string-overloads-cut-off-text-with-multi-byte-characters) | C-string overloads cut off text with multi-byte characters | Wrong result | ☐ |
| 89 | [TXT-16](#txt-16-json-escaping-produces-invalid-or-different-text) | JSON escaping produces invalid or different text | Wrong result | ☐ |
| 90 | [TXT-17](#txt-17-the-json-parser-rejects-valid-values-and-decodes-emoji-wrongly) | The JSON parser rejects valid values and decodes emoji wrongly | Wrong result | ☐ |
| 91 | [TXT-18](#txt-18-decoding-base64-returns-the-wrong-text-and-length) | Decoding Base64 returns the wrong text and length | Memory, wrong result | ☑ |
| 92 | [TXT-19](#txt-19-a-query-parameter-without-a-name-hangs-the-uri-parser) | A query parameter without a name hangs the URI parser | Hang | ☐ |
| 93 | [TXT-20](#txt-20-an-unclosed--in-an-sql-template-reads-past-its-end) | An unclosed `{` in an SQL template reads past its end | Memory | ☑ |
| 94 | [TXT-21](#txt-21-a-borrowed-gdborrowstring-writes-to-the-text-it-borrowed) | A borrowed `gd::borrow::string` writes to the text it borrowed | Memory, wrong result | ☑ |
| 95 | [TXT-22](#txt-22-c_str-on-a-borrowed-gdborrowstring-returns-too-much-text) | `c_str` on a borrowed `gd::borrow::string` returns too much text | Memory, wrong result | ☑ |
| 96 | [TXT-23](#txt-23-changing-a-gdborrowstring-with-its-own-text-goes-wrong) | Changing a `gd::borrow::string` with its own text goes wrong | Memory, wrong result | ☑ |
| 97 | [TXT-24](#txt-24-assigning-strings32-leaks-and-self-assignment-destroys-it) | Assigning `strings32` leaks, and self-assignment destroys it | Leak, memory | ☑ |
| 98 | [TXT-25](#txt-25-appending-an-entry-of-strings32-to-the-same-list-uses-freed-memory) | Appending an entry of `strings32` to the same list uses freed memory | Memory | ☑ |
| 99 | [TXT-26](#txt-26-pointerstrings-loses-entries-in-its-constructor-and-keeps-old-ones-on-assignment) | `pointer::strings` loses entries in its constructor and keeps old ones on assignment | Memory, wrong result | ☑ |
| 100 | [PRS-1](#prs-1-parsestrstr-checks-only-the-first-of-two-characters) | `parse::strstr` checks only the first of two characters | Wrong result | ☐ |
| 101 | [PRS-2](#prs-2-parsers-read-past-the-end-of-a-string_view) | Parsers read past the end of a `string_view` | Memory | ☑ |
| 102 | [PRS-3](#prs-3-format_string-does-not-unescape-) | `format_string` does not unescape `}}` | Wrong result | ☐ |
| 103 | [PRS-4](#prs-4-windowline-finds-data-that-is-no-longer-there-and-ignores-the-offset) | `window::line` finds data that is no longer there and ignores the offset | Wrong result | ☐ |
| 104 | [PRS-5](#prs-5-copying-an-expression-state-loses-its-rules) | Copying an expression `state` loses its rules | Wrong result, memory | ☐ |
| 105 | [MTH-1](#mth-1-invalid-ip-addresses-are-accepted) | Invalid IP addresses are accepted | Wrong result | ☐ |
| 106 | [MTH-2](#mth-2-hex-decoding-accepts-characters-that-are-not-hex) | Hex decoding accepts characters that are not hex | Wrong result | ☐ |
| 107 | [MTH-3](#mth-3-find_all_word-skips-text-between-two-quoted-strings) | `find_all_word` skips text between two quoted strings | Wrong result | ☐ |
| 108 | [MTH-4](#mth-4-is_utf8-and-is_complex-accept-invalid-text) | `is_utf8` and `is_complex` accept invalid text | Wrong result | ☐ |
| 109 | [EXP-1](#exp-1-unary-minus-in-parentheses-or-arguments-crashes) | Unary minus in parentheses or arguments crashes | Memory | ☑ |
| 110 | [EXP-2](#exp-2-an-unknown-function-name-calls-another-function) | An unknown function name calls another function | Wrong result | ☐ |
| 111 | [EXP-3](#exp-3-a-runtime-without-methods-crashes-on-any-call) | A runtime without methods crashes on any call | Memory | ☑ |
| 112 | [EXP-4](#exp-4-some-formulas-never-finish) | Some formulas never finish | Hang | ☐ |
| 113 | [EXP-5](#exp-5-calling-a-function-with-too-few-arguments-crashes) | Calling a function with too few arguments crashes | Memory | ☑ |
| 114 | [EXP-6](#exp-6-integer-arithmetic-is-unchecked) | Integer arithmetic is unchecked | Undefined behavior | ☑ |
| 115 | [EXP-7](#exp-7-malformed-formulas-return-a-value) | Malformed formulas return a value | Wrong result | ☐ |
| 116 | [EXP-8](#exp-8-functions-are-called-through-void) | Functions are called through `void*` | Undefined behavior | ☑ |
| 117 | [EXP-9](#exp-9-assignment-binds-tighter-than-comparison-and-logical-operators) | Assignment binds tighter than comparison and logical operators | Memory, wrong result | ☑ |
| 118 | [EXP-10](#exp-10--and-the-other-compound-assignments-do-not-assign) | `+=` and the other compound assignments do not assign | Wrong result | ☐ |
| 119 | [EXP-11](#exp-11---and--crash-and--is-ignored) | `<<`, `>>`, and `++` crash, and `~` is ignored | Memory, wrong result | ☑ |
| 120 | [EXP-12](#exp-12-function-parameters-become-variables-of-the-caller) | Function parameters become variables of the caller | Wrong result | ☐ |
| 121 | [EXP-13](#exp-13-compile_lua-does-not-accept-common-lua) | `compile_lua` does not accept common Lua | Unsupported syntax | ☐ |
| 122 | [EXP-14](#exp-14-names-with-digits-and--comments-are-rejected) | Names with digits and `#` comments are rejected | Unsupported syntax | ☐ |
| 123 | [FIL-1](#fil-1-file-reads-and-writes-report-success-when-they-fail) | File reads and writes report success when they fail | Wrong result | ☐ |
| 124 | [FIL-2](#fil-2-delete_file_g-reports-the-wrong-error) | `delete_file_g` reports the wrong error | Wrong result | ☐ |
| 125 | [FIL-3](#fil-3-file_absolute_g-leaves-the-result-unset-for-absolute-paths) | `file_absolute_g` leaves the result unset for absolute paths | Wrong result | ☐ |
| 126 | [FIL-4](#fil-4-the-extension-filter-returns-files-with-short-names) | The extension filter returns files with short names | Wrong result | ☐ |
| 127 | [FIL-5](#fil-5-pathadd-builds-wrong-paths) | `path::add` builds wrong paths | Memory, wrong result | ☑ |
| 128 | [FIL-6](#fil-6-get_known_folder_wpath_g-always-fails-outside-windows) | `get_known_folder_wpath_g` always fails outside Windows | Missing | ☐ |
| 129 | [FIL-7](#fil-7-log-backups-get-wrong-names-and-numbers) | Log backups get wrong names and numbers | Wrong result | ☐ |
| 130 | [FIL-8](#fil-8-stashing-a-log-ignores-errors-and-aborts-the-second-time) | Stashing a log ignores errors and aborts the second time | Wrong result, missing | ☐ |
| 131 | [ARC-1](#arc-1-reading-past-the-end-of-an-archive-gives-an-uninitialized-size) | Reading past the end of an archive gives an uninitialized size | Memory | ☑ |
| 132 | [ARC-2](#arc-2-an-archive-stores-pointers-for-vectors-and-no-length-for-literals) | An archive stores pointers for vectors and no length for literals | Memory, wrong result | ☑ |
| 133 | [ARC-3](#arc-3-reading-a-repository-file-into-a-buffer-returns-the-wrong-bytes) | Reading a repository file into a buffer returns the wrong bytes | Wrong result | ☐ |
| 134 | [ARC-4](#arc-4-a-removed-repository-file-can-still-be-found-and-read) | A removed repository file can still be found and read | Wrong result | ☐ |
| 135 | [ARC-5](#arc-5-a-repository-returns-wrong-content-after-expand-or-without-flush) | A repository returns wrong content after `expand` or without `flush` | Wrong result | ☐ |
| 136 | [ARC-6](#arc-6-assigning-a-repository-leaks-its-open-file) | Assigning a repository leaks its open file | Leak | ☑ |
| 137 | [SQL-1](#sql-1-copying-a-query-loses-its-dialect-limit-and-distinct) | Copying a query loses its dialect, limit, and `DISTINCT` | Wrong result | ☐ |
| 138 | [SQL-2](#sql-2-is-null-conditions-produce-invalid-sql) | `IS NULL` conditions produce invalid SQL | Wrong result | ☐ |
| 139 | [SQL-3](#sql-3-or_-not_-and-in-are-ignored) | `or_`, `not_`, and `in` are ignored | Wrong result | ☐ |
| 140 | [SQL-4](#sql-4-combining-queries-and-ordering-by-a-field-crash) | Combining queries and ordering by a field crash | Memory | ☑ |
| 141 | [SQL-5](#sql-5-asc-orderby-and-returning-give-wrong-sql) | `asc`, `orderby`, and `returning` give wrong SQL | Wrong result | ☐ |
| 142 | [SQL-6](#sql-6-update-on-a-table-with-an-alias-omits-the-table) | `UPDATE` on a table with an alias omits the table | Wrong result | ☐ |
| 143 | [SQL-7](#sql-7-values-are-formatted-wrongly-for-sql) | Values are formatted wrongly for SQL | Wrong result, memory | ☑ |
| 144 | [COM-1](#com-1-adding-two-arguments-with-the-same-priority-writes-past-the-end) | Adding two arguments with the same priority writes past the end | Memory | ☑ |
| 145 | [COM-2](#com-2-selected-values-and-commands-point-to-destroyed-copies) | Selected values and commands point to destroyed copies | Memory | ☑ |
| 146 | [CON-1](#con-1-rendering-many-colors-overflows-the-row-buffer) | Rendering many colors overflows the row buffer | Memory | ☑ |
| 147 | [CON-2](#con-2-colors-spread-to-text-without-a-color) | Colors spread to text without a color | Wrong result | ☐ |
| 148 | [CON-3](#con-3-copying-a-console-device-leaks-its-buffers) | Copying a console device leaks its buffers | Leak, memory | ☑ |
| 149 | [CON-4](#con-4-lines-are-drawn-and-moved-wrongly) | Lines are drawn and moved wrongly | Wrong result | ☐ |
| 150 | [CON-5](#con-5-text-that-ends-in-the-last-cell-stops-debug-builds) | Text that ends in the last cell stops debug builds | Wrong check | ☐ |
| 151 | [CON-6](#con-6-color_g-returns-the-wrong-color-for-blue3) | `color_g` returns the wrong color for `blue3` | Wrong result | ☐ |
| 152 | [CLI-1](#cli-1-starting-a-program-without-arguments-stops-debug-builds) | Starting a program without arguments stops debug builds | Wrong check | ☐ |
| 153 | [CLI-2](#cli-2-dense-documentation-crashes-for-long-command-names) | Dense documentation crashes for long command names | Memory | ☑ |
| 154 | [CLI-3](#cli-3-copying-options-loses-aliases-and-flags-that-are-off-are-written-as-on) | Copying options loses aliases, and flags that are off are written as on | Wrong result | ☐ |
| 155 | [PLT-1](#plt-1-gd_cli_optionscpp-does-not-compile) | `gd_cli_options.cpp` does not compile | Build | ☐ |
| 156 | [PLT-2](#plt-2-gd_comh-depends-on-names-it-does-not-include) | `gd_com.h` depends on names it does not include | Build | ☐ |
| 157 | [PLT-3](#plt-3-the-logger-is-not-thread-safe) | The logger is not thread-safe | Race | ☑ |
| 158 | [PLT-4](#plt-4-reading-the-console-buffer-is-not-implemented-on-posix) | Reading the console buffer is not implemented on POSIX | Missing | ☐ |
| 159 | [PLT-5](#plt-5-input-checks-disappear-in-release-builds) | Input checks disappear in release builds | Memory | ☑ |
| 160 | [PLT-6](#plt-6-flushing-l2-has-no-effect-on-apple-silicon) | Flushing L2 has no effect on Apple Silicon | Wrong result | ☐ |
| 161 | [PLT-7](#plt-7-gd_benchmarkcpp-does-not-compile-on-macos) | `gd_benchmark.cpp` does not compile on macOS | Build | ☐ |
| 162 | [PLT-8](#plt-8-the-cache-flusher-accepts-invalid-settings) | The cache flusher accepts invalid settings | Memory, undefined behavior | ☑ |
| 163 | [LOG-1](#log-1-messageprintf-prints-garbage-on-x86-64) | `message::printf` prints garbage on x86-64 | Memory, wrong result | ☑ |
| 164 | [LOG-2](#log-2-severity-filters-for-lists-and-printers-work-backwards) | Severity filters for lists and printers work backwards | Wrong result | ☐ |
| 165 | [LOG-3](#log-3-log-messages-read-past-the-end-of-a-string_view) | Log messages read past the end of a `string_view` | Memory, wrong result | ☑ |
| 166 | [LOG-4](#log-4-streaming-a-non-ascii-character-into-a-message-encodes-it-twice) | Streaming a non-ASCII character into a message encodes it twice | Memory, wrong result | ☑ |
| 167 | [LOG-5](#log-5-copying-a-file-printer-closes-the-file-of-the-original) | Copying a file printer closes the file of the original | Memory | ☑ |
| 168 | [LOG-6](#log-6-asciikeep-drops-the-digits-5-and-6) | `ascii::keep` drops the digits 5 and 6 | Wrong result | ☐ |

## Running the examples

Every example is the body of `main` in a program that starts with this preamble. Each code
block is a separate program.

```cpp preamble
#include <array>
#include <cstdio>
#include <cstring>
#include <iostream>
#include <memory>
#include <optional>
#include <string>
#include <thread>
#include <vector>
#include "gd_arguments.h"
#include "gd_arguments_io.h"
#include "gd_arguments_shared.h"
#include "gd_binary.h"
#include "gd_database_sqlite.h"
#include "gd_parse.h"
#include "gd_string_transport.h"
#include "gd_table_arguments.h"
#include "gd_table_column-buffer.h"
#include "gd_table_index.h"
#include "gd_table_io.h"
#include "gd_table_table.h"
#include "gd_utf8.h"
#include "gd_utf8_2.h"
#include "gd_utf8_string.h"
#include "gd_uuid.h"
#include "gd_variant.h"
#include "gd_variant_view.h"
#include "expression/gd_expression.h"
#include "expression/gd_expression_method_01.h"
#include "expression/gd_expression_runtime.h"
#include "expression/gd_expression_token.h"
#include "expression/gd_expression_value.h"
#include "parse/gd_parse_json.h"
#include "parse/gd_parse_uri.h"

using namespace std::literals;
using namespace gd::table;
namespace sqlite = gd::database::sqlite;

// Text in a heap block of exactly its own length. A std::string_view does not promise a
// terminating NUL, and AddressSanitizer reports any read past this block.
struct exact {
   std::unique_ptr<char[]> data;
   std::size_t length;
   explicit exact(std::string_view text) : data(new char[text.size()]), length(text.size()) {
      std::memcpy(data.get(), text.data(), length);
   }
   std::string_view view() const { return {data.get(), length}; }
};

// Null-enabled table with one int32 column. std::nullopt is stored as null.
dto::table ints(const std::vector<std::optional<int>>& values) {
   dto::table table(table_column_buffer::eTableFlagNull32, {{"int32", 0, "k"}}, tag_prepare{});
   for(const auto& value : values) {
      table.row_add();
      const auto row = table.get_row_count() - 1;
      if(value) table.cell_set(row, 0u, *value);
      else table.cell_set_null(row, 0u);
   }
   return table;
}

// Prints every row as [cell][cell].
template <class TABLE>
void show(const TABLE& table) {
   for(std::uint64_t row = 0; row < table.get_row_count(); row++) {
      for(unsigned column = 0; column < table.get_column_count(); column++) {
         const auto value = table.cell_get_variant_view(row, column);
         std::cout << '[' << (value.is_null() ? "null" : value.as_string()) << ']';
      }
      std::cout << ' ';
   }
   std::cout << std::endl;
}

// Evaluates one formula and prints the result.
void calculate(std::string_view formula) {
   const auto result = gd::expression::token::calculate_s(formula);
   std::cout << formula << " = " << (result.is_null() ? "null" : result.as_string()) << std::endl;
}
```

Build with C++20, `-DGD_DATABASE_SQLITE_USE`, `external/gd/source` on the include path, the
GD sources the example uses, and `-lsqlite3`. The results below come from Apple Clang 21 on
macOS ARM64:

- **ASan** is `-O1 -fsanitize=address,undefined -DNDEBUG`.
- **TSan** is `-O1 -fsanitize=thread -DNDEBUG`.
- **Release** is `-O2 -DNDEBUG`. Its result is stated only where it shows more than the
  sanitizer report. Undefined behavior can look different on another compiler or CPU.
- **Debug** is a build with assertions enabled.

## SQLite

The SQLite wrapper is `gd_database_sqlite.{h,cpp}` with its record buffers in
`gd_database_record.{h,cpp}`. The ODBC driver is outside the port and has
not been tested.

### DB-1: Copying a connection closes the original

```cpp
sqlite::database a;
a.open(":memory:");
{
   sqlite::database b(a);   // copies the handle and the owner flag
}                           // closes the connection that a still uses
std::cout << "open: " << a.is_open() << std::endl;
a.execute("SELECT 1");
```

**Result:** prints `open: 1`, then crashes with SIGSEGV in ASan and release builds.

**Cause:** `common_construct(const database&)` copies `m_psqlite3` and `m_uFlags`
(`gd_database_sqlite.h:186`), so two objects own one handle. `b = std::move(a)` has the same
defect because move assignment calls the copy overload (`gd_database_sqlite.h:180`):

```cpp
sqlite::database a, b;
a.open(":memory:");
b = std::move(a);
std::cout << "same handle: " << (a.get_sqlite3() == b.get_sqlite3())
          << ", both own it: " << (a.is_owner() && b.is_owner()) << std::endl;
```

**Result:** prints `same handle: 1, both own it: 1`. Both destructors then close it.

### DB-2: Copied and moved cursors contain uninitialized pointers

```cpp
sqlite::database db;
db.open(":memory:");
sqlite::cursor query(&db);
query.open("SELECT 1");
std::vector<sqlite::cursor> cursors;
cursors.push_back(std::move(query));
```

**Result:** ASan reports a SEGV in `sqlite3_finalize`, called from `~cursor`.

**Cause:** the copy and move constructors call empty `common_construct` overloads and leave
`m_uState`, `m_pstmt`, and `m_pdatabase` uninitialized (`gd_database_sqlite.h:292-293`).
The destructor finalizes whatever the memory held. Assignment is a silent no-op: after
`b = a`, `b.is_open()` is still false.

### DB-3: Bound text must outlive the bind call, but nothing says so

```cpp
sqlite::database db;
db.open(":memory:");
db.execute("CREATE TABLE t(a TEXT)");
sqlite::cursor query(&db);
query.prepare("INSERT INTO t VALUES(?)");
{
   std::string text = "text long enough to live in a heap allocation";
   query.bind_parameter(1, gd::variant_view(text));
}
query.execute();
```

**Result:** ASan reports a heap-use-after-free inside `sqlite3_step`. A release build stores
empty or corrupt text without an error.

**Cause:** `bind_parameter` passes a null destructor, which means `SQLITE_STATIC`
(`gd_database_sqlite.cpp:710`, `715`, `724`). Wide strings are always wrong, even when the
caller keeps the source alive, because line 715 binds a local converted `std::string` that is
destroyed before the function returns. `SQLITE_TRANSIENT` fixes all three calls.

### DB-4: Text longer than its declared `VARCHAR(n)` overflows the heap

```cpp
sqlite::database db;
db.open(":memory:");
db.execute("CREATE TABLE t(name VARCHAR(10))");
db.execute("INSERT INTO t VALUES(hex(zeroblob(4000)))");   // 8,000 characters
sqlite::cursor query(&db);
query.open("SELECT name FROM t");
```

**Result:** ASan reports a heap-buffer-overflow write of 8,000 bytes. A release build crashes.

**Cause:** SQLite does not enforce declared lengths. `cursor::update` allocates the declared
size and copies `sqlite3_column_bytes` bytes without comparing them
(`gd_database_sqlite.cpp:840`; `862` for binary values). Overruns that stay inside the
buffer's 128-byte growth step overwrite neighbouring columns instead of crashing. The data
in the database is enough to trigger this; no API misuse is involved.

### DB-5: `execute` ignores the length of its `string_view`

```cpp
sqlite::database db;
db.open(":memory:");
db.execute("CREATE TABLE t(a INT)");
const std::string sql = "DELETE FROM t; DROP TABLE t";
db.execute(std::string_view(sql).substr(0, 13));   // "DELETE FROM t"
std::cout << db.execute("SELECT * FROM t").second << std::endl;
```

**Result:** prints `no such table: t`. The `DROP TABLE` outside the view was executed.

**Cause:** `sqlite3_exec` receives `stringQuery.data()`, which it reads up to a NUL
(`gd_database_sqlite.cpp:215`, `407`). `open_s` treats the file name the same way (`:387`).

### DB-6: Executing on a closed connection crashes

```cpp
sqlite::database db;   // never opened
db.execute("SELECT 1");
```

**Result:** SIGSEGV in ASan and release builds; an assertion failure in debug builds.

**Cause:** `sqlite3_exec` fails without setting an error message, and the wrapper then
constructs `std::string` from the null `pbszError` (`gd_database_sqlite.cpp:410`).

### DB-7: One failed `execute` breaks a prepared statement

```cpp
sqlite::database db;
db.open(":memory:");
db.execute("CREATE TABLE t(a INTEGER PRIMARY KEY)");
sqlite::cursor query(&db);
query.prepare("INSERT INTO t VALUES(?)");
for(int key : {1, 1, 2}) {
   query.bind_parameter({gd::variant_view(key)});
   std::cout << key << ": " << query.execute().second << std::endl;
}
gd::variant count;
db.ask("SELECT count(*) FROM t", &count);
std::cout << "rows: " << count.as_string() << std::endl;
```

**Result:** the duplicate key fails as expected, but key 2 also fails with
`bad parameter or other API misuse`, and the table holds 1 row instead of 2.

**Cause:** `cursor::execute` returns on error before `sqlite3_reset`
(`gd_database_sqlite.cpp:754-758`), so later binds hit a statement that is still active.

### DB-8: Column types are guessed from a few letters of the declaration

```cpp
sqlite::database db;
db.open(":memory:");
db.execute("CREATE TABLE t(a BLOB, b DOUBLE, c NCHAR(4), d Varchar, e BINARY)");
db.execute("INSERT INTO t VALUES(x'01020304', 1.5, 'abcd', 'bob', x'0a0b')");
sqlite::cursor query(&db);
query.open("SELECT a, b, c, d, e, count(*) FROM t");
for(unsigned column = 0; column < query.get_column_count(); column++) {
   const auto value = query[column];
   std::cout << gd::types::type_name_g(value.type_number()) << " [" << value.as_string() << "]\n";
}
```

**Result:**

| Declaration | Stored value | GD returns |
|---|---|---|
| `BLOB` | `x'01020304'` | `int64` 0 |
| `DOUBLE` | 1.5 | the text `1.5` |
| `NCHAR(4)` | `'abcd'` | `double` 0 |
| `Varchar` | `'bob'` | null |
| `BINARY` | `x'0a0b'` | null |
| none (`count(*)`) | 1 | the text `1` |

**Cause:** `cursor::get_column_type_s` looks at one or two characters of the declared type
(`gd_database_sqlite.cpp:1086`). `BLOB` falls into the `BIT`/`BIGINT` branch, `DOUBLE` into
`DATE`, and `NCHAR` into `NUMERIC`. Only declarations that begin with a lowercase letter are
converted to uppercase, so `Varchar` is not recognized. Expression columns are typed before
the first `sqlite3_step`, when SQLite does not yet know their type.

`Varchar` and `BINARY` become binary columns, and the cursor's value accessors have no case
for binary: debug builds assert and release builds return null
(`gd_database_sqlite.cpp:1013`). Reading through `get_record()` returns a binary value of
length 0, because `update` never stores the length of a binary column that has no declared
size.

### DB-9: The name of an unnamed parameter is a null pointer

```cpp
sqlite::database db;
db.open(":memory:");
sqlite::cursor query(&db);
query.prepare("SELECT ?");
std::cout << query.get_parameter_name(1).size() << std::endl;
```

**Result:** SIGSEGV in `strlen`. SQLite returns null for a plain `?`, and
`gd_database_sqlite.h:415` converts that to `std::string_view`.

### DB-10: `close` leaves the connection marked open and can leak it

```cpp
sqlite::database db;
db.open(":memory:");
sqlite::cursor query(&db);
query.open("SELECT 1 UNION SELECT 2");
db.close();
std::cout << "open: " << db.is_open() << ", next row: " << query.next().first << std::endl;
```

**Result:** prints `open: 1, next row: 1`.

**Cause:** `sqlite3_close` refuses to close while a statement is active. The wrapper ignores
that result (`gd_database_sqlite.cpp:457`) and drops the handle, so nothing can close the
connection later. The open flag is never cleared.

### DB-11: Record buffers are allocated as arrays and freed as single bytes

```cpp
sqlite::database db;
db.open(":memory:");
db.execute("CREATE TABLE t(a TEXT)");
db.execute("INSERT INTO t VALUES('x')");
sqlite::cursor query(&db);
query.open("SELECT a FROM t");
```

**Result:** ASan with `ASAN_OPTIONS=alloc_dealloc_mismatch=1` reports
`operator new [] vs operator delete`. The check is off by default on macOS and on by default
on Linux.

**Cause:** `std::unique_ptr<uint8_t>` owns memory from `new uint8_t[...]`
(`gd_database_record.h:137`, `gd_database_record.cpp:114`, `163`).

### DB-12: Interface reference counts are not atomic

```cpp
auto* database = new sqlite::database_i("name");
auto use = [database] {
   for(int i = 0; i < 20000; i++) { database->add_reference(); database->release(); }
};
std::thread first(use), second(use);
first.join();
second.join();
```

**Result:** TSan reports a data race in `add_reference` (`gd_database_sqlite.h:623`; the
cursor interface has the same counter at `:524`). A lost update can leak the object or
delete it while it is in use.

### DB-13: A failed row makes `to_table` loop forever

This example also needs `#include "database/gd_database_io.h"`.

```cpp todb
sqlite::database_i database;
database.open(":memory:");
database.execute("CREATE TABLE t(x INTEGER); INSERT INTO t VALUES (1), (-9223372036854775808), (3);");
gd::database::cursor_i* cursor = nullptr;
database.get_cursor(&cursor);
cursor->open("SELECT abs(x) AS x FROM t");   // abs() of the second row is an integer overflow
dto::table table;
gd::database::to_table(cursor, &table);
```

**Result:** the call never returns. It appends the first row again and again until memory runs out.

**Cause:** the loop ignores the error that `next()` returns, and the cursor stays on the last good
row (`database/gd_database_io.cpp:67`, `76`).

## Values, UUIDs, and binary data

### VAL-1: Text passed as `string_view` is read one byte past its end

```cpp
exact text("id");
gd::variant value(text.view());
```

```cpp
exact text("id");
gd::argument::arguments arguments;
arguments.append("key", text.view());
```

```cpp
exact name("id");
table_column_buffer table;
table.column_add(std::vector<std::tuple<std::string_view, unsigned, std::string_view>>{
   {"int64", 0, name.view()}}, tag_type_name{});
table.prepare();
```

```cpp
exact uri("host/p");
gd::argument::arguments parts;
gd::parse::uri::parse(uri.view(), parts);
```

**Result:** ASan reports a heap-buffer-overflow read of one byte past the text in all four
programs.

**Cause:** each path copies `length + 1` bytes and assumes the extra byte is a NUL:
`gd_variant.h:307`, `gd_arguments.h:1102` and `1132`, and `gd_table.cpp:66`. The URI parser
passes views into its input to `arguments`. When the byte after the view is not a NUL, the
stored copy is also not terminated. The maintained
[`name-view` probe](../../benches/cpp-reference/order_workflow/probes.cpp) covers the column
name.

### VAL-2: Assigning a variant to itself destroys its value

```cpp
gd::variant value("hello");
gd::variant& same = value;
value = same;
std::cout << "[" << value.as_string() << "]" << std::endl;
```

**Result:** prints `[]`.

```cpp
gd::variant value("hello");
value = value.as_string_view().data();
```

**Result:** ASan reports a heap-use-after-free.

**Cause:** every assignment operator calls `clear()` before it reads its source
(`gd_variant.h:322`, `340`).

### VAL-3: A variant built from `binary` stores the wrong bytes

```cpp
const std::uint8_t bytes[4] = {1, 2, 3, 4};
gd::variant value(gd::types::binary(bytes, 4));
std::cout << value.as_string() << std::endl;
```

**Result:** prints the first bytes of a pointer, for example `705F356B`, instead of
`01020304`. A 64-byte value makes ASan report a stack-buffer-overflow read.

**Cause:** `gd_variant.h:304` calls `memcpy( m_V.pb, &v, m_uSize )`, which copies from the
`binary` wrapper and not from the data it points to. `variant_view` is not affected.

### VAL-4: `operator<` is not a valid ordering

```cpp
exact longer("abcd"), shorter("ab");
gd::variant_view a(longer.view()), b(shorter.view());
std::cout << (a < b) << std::endl;
```

**Result:** ASan reports a heap-buffer-overflow read of 4 bytes from the 2-byte text.

```cpp
const std::uint8_t bytes[2] = {1, 2};
std::cout << "null < null: " << (gd::variant_view() < gd::variant_view())
          << "\nL\"ab\" < L\"abc\": " << (gd::variant_view(L"ab") < gd::variant_view(L"abc"))
          << "\n{1} < {1,2}: "
          << (gd::variant_view(gd::types::binary(bytes, 1)) < gd::variant_view(gd::types::binary(bytes, 2)))
          << "\nint32 1 < int64 2: " << (gd::variant_view(std::int32_t(1)) < gd::variant_view(std::int64_t(2)))
          << "\nint32 1 == int64 1: " << (gd::variant_view(std::int32_t(1)) == gd::variant_view(std::int64_t(1)))
          << std::endl;
```

**Result:** prints 1, 0, 0, 0, 0. The first line must be 0 for any ordering, and the next two
must be 1.

**Cause:** `variant_view::less` compares `m_uSize` bytes of the left value without checking
the right value's length, returns true for two nulls, ignores length for wide and binary
values, and returns false for every pair of different types (`gd_variant_view.cpp:760`).
`std::sort` and `std::stable_sort` have undefined behavior with such a comparison;
[TAB-6](#tab-6-tag_sort_index-does-not-sort-columns-with-nulls) shows one effect.

### VAL-5: Converting a `double` to text loses its value

```cpp
std::cout << gd::variant_view(1e-12).as_string() << ' '
          << gd::variant_view(1.0 / 3).as_string() << ' '
          << gd::variant_view(0.1 + 0.2).as_string() << std::endl;
```

**Result:** prints `0 0.333333333 0.3`.

**Cause:** the conversion keeps nine decimals. The JSON, CSV, URI, and YAML writers all use
it, so small numbers are written as 0 and most doubles do not survive a round trip.

### VAL-6: `new_uuid_s` is not safe to call from two threads

```cpp
auto generate = [] { for(int i = 0; i < 100000; i++) (void)gd::uuid::new_uuid_s(); };
std::thread first(generate), second(generate);
first.join();
second.join();
```

**Result:** TSan reports a data race on the shared `std::mt19937_64`
(`gd_uuid.h:422-434`). Two threads can read the same state and produce the same UUID.
`gd::types::uuid_generate_g` uses a `thread_local` engine and does not have this problem, but see
[VAL-12](#val-12-uuid_generate_g-does-not-produce-version-4-uuids).

### VAL-7: Parsing an invalid UUID reads outside the lookup table

```cpp
gd::uuid value("not-a-uuid-not-a-uuid-not-a-uuid"sv);
std::cout << value.to_string() << std::endl;
```

**Result:** UBSan reports index 116 out of bounds for a 112-entry table. The result is an
arbitrary UUID and no error.

**Cause:** the constructor indexes `m_pHexValue_s` with input bytes and validates them only
with assertions (`gd_uuid.h:466-467`, `483-484`).

### VAL-8: Reading a `float` or `double` returns a different number

```cpp
std::vector<std::uint8_t> bytes(4);
gd::binary::write_le writer(bytes);
writer << 1.5f;
gd::binary::read_le reader(bytes);
float value = 0;
reader >> value;
std::cout << std::fixed << value << std::endl;
```

**Result:** prints `1069547520.000000`.

**Cause:** the reader decodes the integer `0x3FC00000` and converts it numerically instead of
copying its bits (`gd_binary.h:414`). The writer is correct.

### VAL-9: Reading past the end is not reported

```cpp
std::vector<std::uint8_t> bytes(2);
gd::binary::read_le reader(bytes);
std::uint32_t value = 7;
reader >> value;
std::cout << "value " << value << ", error " << reader.error() << std::endl;
```

**Result:** prints `value 0, error 0`.

**Cause:** the reader clamps its position to the end, and `error()` tests whether the position
is beyond the end (`gd_binary.h:233`; the writer has the same test at `:324`), so it is never
true.

### VAL-10: Hex decoding accepts characters that are not hex

```cpp
std::uint8_t bytes[1] = {9};
const auto count = gd::binary_copy_hex_g(bytes, sizeof bytes, "zz");
std::cout << "count " << count << ", byte " << int(bytes[0]) << std::endl;
```

**Result:** prints `count 1, byte 0`. Invalid input becomes zero bytes and is counted as
decoded (`gd_binary.cpp:234`).

### VAL-11: Converting text to a number ignores failure

```cpp
gd::variant number;
const bool ok = gd::variant_view("not-a-number").convert_to(gd::types::eTypeNumberInt32, number);
std::cout << ok << " " << number.as_string() << std::endl;
gd::variant_view("1234x").convert_to(gd::types::eTypeNumberInt32, number);
std::cout << number.as_string() << std::endl;
gd::variant_view(std::int64_t(-1)).convert_to(gd::types::eTypeNumberUInt32, number);
std::cout << number.as_string() << std::endl;
```

**Result:** the first line prints `1`, meaning success, and an arbitrary number that differs
between builds. The other lines print `1234` and `4294967295`. Text that is out of range for
the type also produces an arbitrary number.

**Cause:** `convert_to_s` declares the number without a value, ignores what `std::from_chars`
returns, and assigns the number anyway (`gd_variant.cpp:1261` to `1303`). Loading database
rows into an existing table converts with this function, so one bad `TEXT` value stores an
undefined number.

### VAL-12: `uuid_generate_g` does not produce version 4 UUIDs

```cpp
int valid = 0;
for(int i = 0; i < 1000; i++) {
   const auto id = gd::types::uuid_generate_g();
   if(id.m_puData[6] >> 4 == 4 && id.m_puData[8] >> 6 == 2) valid++;
}
std::cout << valid << " of 1000" << std::endl;
```

**Result:** prints about `15 of 1000`, which is what random bits give. It should print
`1000 of 1000`.

**Cause:** the version and variant are set in two 64-bit integers that are then copied to the UUID
with `memcpy` (`gd_types.cpp:194`). On a little-endian CPU, that is every CPU GD runs on, the
version ends up in byte 1 instead of byte 6 and the variant in byte 15 instead of byte 8.

### VAL-13: `-` and `.` are detected as numbers

```cpp
for(auto text : {"-"sv, "."sv, "-."sv}) {
   const auto group = gd::types::detect_ctypegroup_g(
      reinterpret_cast<const std::uint8_t*>(text.data()), unsigned(text.size()));
   std::cout << text << (group == gd::types::eTypeGroupInteger ? " integer"
                       : group == gd::types::eTypeGroupDecimal ? " decimal" : " string") << std::endl;
}
```

**Result:** prints `- integer`, `. decimal`, and `-. decimal`. None of them contains a digit. The
function sets the type from the first character and never checks that a digit follows
(`gd_types.cpp:121` to `130`).

## Arguments

### ARG-1: Moving `shared::arguments` deletes a static object

```cpp
gd::argument::shared::arguments a;
a.append("id", 1);
gd::argument::shared::arguments b(std::move(a));
```

**Result:** debug builds stop at `assert( this != &m_buffer_s )`; ASan and release builds
abort in `delete[]`.

**Cause:** a new object points at the process-wide static `m_buffer_s`, and the move overload
of `common_construct` releases it unconditionally (`gd_arguments_shared.h:1008`). A growing
`std::vector<shared::arguments>` moves its elements, so `push_back` is enough:

```cpp
std::vector<gd::argument::shared::arguments> list;
for(int i = 0; i < 3; i++) {
   gd::argument::shared::arguments a;
   a.append("id", i);
   list.push_back(a);
}
```

**Result:** the same abort.

### ARG-2: Self-assignment of `shared::arguments` uses freed memory

```cpp
gd::argument::shared::arguments a;
a.append("id", 1);
gd::argument::shared::arguments& same = a;
a = same;
```

**Result:** ASan reports a heap-use-after-free. `common_construct` releases the current buffer
before it retains the source (`gd_arguments_shared.h:994-998`).

### ARG-3: Constructing from a `const` container overwrites the container

```cpp
const std::vector<std::uint8_t> data(64, 0x11);
gd::argument::shared::arguments a(data);
std::cout << int(data[0]) << std::endl;
```

**Result:** prints `0` instead of `17`. The constructor casts away `const` and writes its
24-byte header into the caller's memory (`gd_arguments_shared.h:964`).

```cpp
const std::vector<int> data(4, 7);   // 16 bytes, smaller than the header
gd::argument::shared::arguments a(data);
```

**Result:** ASan reports a heap-buffer-overflow write.

### ARG-4: The shared reference count is not atomic

```cpp
gd::argument::shared::arguments a;
a.append("id", 1);
auto copy = [&a] { for(int i = 0; i < 20000; i++) gd::argument::shared::arguments b(a); };
std::thread first(copy), second(copy);
first.join();
second.join();
```

**Result:** TSan reports a data race in `add_reference` (`gd_arguments_shared.h:366`).

### ARG-5: Self-assignment of `arguments` empties it

```cpp
gd::argument::arguments a;
a.append("a", 1);
gd::argument::arguments& same = a;
a = same;
std::cout << a.size() << std::endl;
```

**Result:** prints `0`. `operator=` clears before it copies (`gd_arguments.h:958`).

### ARG-6: A name longer than 255 bytes corrupts the list

```cpp
gd::argument::arguments a;
a.append(std::string(300, 'n'), 1);
a.append("z", 2);
std::cout << "size " << a.size() << ", z [" << a["z"].as_string() << "]" << std::endl;
```

**Result:** prints `size 1, z []`. The length is stored in 8 bits
(`gd_arguments.cpp:1272`) while all 300 bytes are written, so every later entry is decoded
from the wrong offset. Debug builds assert.

### ARG-7: Appending one of the list's own values uses freed memory

```cpp
gd::argument::arguments a;
a.append("id", "a value of some length");
for(int i = 0; i < 20; i++) a.append("copy", a["id"].as_string_view());
```

**Result:** ASan reports a heap-use-after-free. `append` reallocates and then copies from the
old buffer (`gd_arguments.cpp:1268`, `1291`).

### ARG-8: URI output repeats earlier fields

```cpp
gd::argument::arguments a;
a.append("first", "a b");
a.append("second", "c d");
std::string text;
to_string(a, text, gd::argument::tag_io_uri{});
std::cout << text << std::endl;
```

**Result:** prints `first=firsta%20b&firsta%20bsecond=firsta%20bsecondc%20d`. The expected
text is `first=a%20b&second=c%20d`.

**Cause:** the escape buffer `stringEscaped` is appended to and never cleared
(`gd_arguments_io.cpp:93-116`). Lines 108 and 116 also pass it as both input and output.

### ARG-9: JSON output does not escape names and repeats wide strings

```cpp
gd::argument::arguments a;
a.append("a\"b", 1);
a.append("x", "first");
a.append_argument("y", gd::variant_view(L"second"));
a.append("z", 1.0 / 0.0);
std::string text;
to_string(a, text, gd::argument::tag_io_json{});
std::cout << text << std::endl;
```

**Result:** the name is written as `"a"b"`, `y` gets the value of `x`, and `z` is written as
`inf`. None of this is valid JSON (`gd_arguments_io.cpp:15-75`).

### ARG-10: YAML output changes the type of strings

```cpp
gd::argument::arguments a;
a.append("a", "123");
a.append("b", "true");
a.append("c", "yes: no");
std::string text;
to_string(a, text, gd::argument::tag_io_yaml{});
std::cout << text << std::endl;
```

**Result:** the strings are written without quotes. A YAML reader returns a number for `a`, a
boolean for `b`, and a syntax error for `c` (`gd_arguments_io.cpp:132`).

### ARG-11: Storing a string in `shared::arguments` copies bytes after its end

```cpp
gd::argument::shared::arguments list;
const exact text("forty characters of text, plus a few more");
list.set("name", gd::variant_view(text.view()));
```

**Result:** ASan reports a heap-buffer-overflow read in `append`
(`gd_arguments_shared.cpp:1276`). The value reads back correctly, but the buffer now also
contains bytes from outside the string.

**Cause:** `append` adds four bytes for the length field to `uLength`, rounds it up, and then
copies that many bytes from the caller. It reads four to seven bytes too many for every string
or binary value. `gd::argument::arguments` is not affected.

### ARG-12: `==` on `arg` and `arg_view` is inverted

This example also needs `#include "gd_variant_arg.h"`.

```cpp memory
const gd::arg_view one("k", 1), same("k", 1), two("k", 2);
std::cout << (one == same) << (one == two) << std::endl;
const gd::arg a("k", 1), b("k", 1), c("k", 2);
std::cout << (a == b) << (a == c) << std::endl;
```

**Result:** both lines print `01`. Equal arguments compare as different, and different values
compare as equal. `args` and `args_view` compare their elements with the same operator.

**Cause:** the operators test `compare(…) == 0`, but `variant::compare` and
`variant_view::compare` return `true` for equal values (`gd_variant_arg.h:125` to `132`, `191` to
`198`).

## Memory and containers

The examples in this section also need `#include "gd_arena.h"`, `"gd_arena_borrow.h"`, and
`"gd_vector.h"`.

### MEM-1: `arena::clear` leaks every block except the first

```cpp memory
static int blocks = 0;
struct counting {
   using value_type = std::byte;
   std::byte* allocate(std::size_t size) { blocks++; return std::allocator<std::byte>().allocate(size); }
   void deallocate(std::byte* data, std::size_t size) { blocks--; std::allocator<std::byte>().deallocate(data, size); }
};
{
   gd::memory::arena<counting> arena(256);
   for(int round = 0; round < 10; round++) {
      for(int i = 0; i < 4; i++) (void)arena.allocate(200);
      arena.clear();
   }
}
std::cout << blocks << " blocks not freed" << std::endl;
```

**Result:** prints `27 blocks not freed`.

**Cause:** `clear` keeps all blocks and makes the first one current (`gd_arena.h:812`). When that
block is full, `allocate` creates a new block and overwrites the link to the kept ones
(`gd_arena.h:598`).

### MEM-2: An aligned `arena` allocation can return null

```cpp memory
int failed = 0;
for(int i = 0; i < 100; i++) {
   gd::memory::arena<> arena(16);
   if(arena.allocate_aligned(1000 + i, 64) == nullptr) failed++;
}
std::cout << failed << " of 100 failed" << std::endl;
```

**Result:** some of the calls return null, `26 of 100` in one run. A debug build stops at an
assertion. The new block has room for one header, the data, and one alignment gap
(`gd_arena.h:592`), but the header itself also has to be aligned.

### MEM-3: `borrow::arena` aligns the offset, not the address

```cpp memory
alignas(64) std::byte memory[256];
gd::arena::borrow::arena arena(memory + 1, 255);
auto* value = arena.allocate_objects<double>(1);
std::cout << reinterpret_cast<std::uintptr_t>(value) % alignof(double) << std::endl;
*value = 1.5;
```

**Result:** prints `1`, and UBSan reports a store to a misaligned address. The offset into the buffer
is rounded up without looking at where the buffer starts (`gd_arena_borrow.h:273`).

### MEM-4: `borrow::arena` reports success when it has no room

```cpp memory
std::byte memory[64];
gd::arena::borrow::arena arena(memory, sizeof memory);
const auto values = arena.allocate_span<int>(1000);
std::cout << values.size() << ' ' << (values.data() == nullptr) << std::endl;
```

**Result:** prints `1000 1`: a span with 1000 elements and no memory (`gd_arena_borrow.h:304`).

```cpp memory
std::byte memory[64];
gd::arena::borrow::arena arena(memory, sizeof memory);
(void)arena.allocate(16);
const bool found = arena.allocate(SIZE_MAX - 8) != nullptr;
std::cout << found << ' ' << arena.used() << std::endl;
```

**Result:** prints `1 7`. The size check overflows (`gd_arena_borrow.h:277`), and the next allocation
overlaps the first. `allocate_objects` multiplies the count by the element size without a check
(`gd_arena_borrow.h:295`).

### MEM-5: Moving a small `stack::vector` into a large one overflows the stack

```cpp memory
gd::stack::vector<int, 2> list, small;
for(int i = 0; i < 100; i++) list.push_back(i);
small.push_back(7);
list = std::move(small);
std::cout << list.capacity() << std::endl;
for(int i = 0; i < 50; i++) list.push_back(i);
```

**Result:** prints `141`, then ASan reports a stack-buffer-overflow. After the move, the list uses its
own buffer for two elements but keeps the capacity of the freed heap block (`gd_vector.h:336`).

### MEM-6: `vector::push_back` and `insert` with an element of the same vector go wrong

```cpp memory
gd::borrow::vector<std::string> list;
list.push_back(std::string(40, 'a'));
for(int i = 0; i < 10; i++) list.push_back(list[0]);
for(const auto& text : list) std::cout << text.size() << ' ';
std::cout << std::endl;
```

**Result:** prints `40 0 0 40 0 40 40 40 0 40 40`: some copies are empty. Growing frees the element
before it is copied, and with `-fno-sanitize-recover=undefined` added, ASan reports the
heap-use-after-free (`gd_vector.h:1117`). `emplace_back` and `resize` do the same. `stack::vector`
stores an empty string instead (`gd_vector.h:160`).

```cpp memory
gd::borrow::vector<int> list;
list.reserve(10);
for(int i = 1; i <= 4; i++) list.push_back(i);
list.insert(list.begin(), list[2]);
for(int value : list) std::cout << value << ' ';
std::cout << std::endl;
```

**Result:** prints `2 1 2 3 4` instead of `3 1 2 3 4`. The elements are moved before the argument is
read (`gd_vector.h:1215`). `std::vector` handles all of these cases.

## Tables

GD has three table classes with separate code: `dto::table` (`table_column_buffer`),
`gd::table::table`, and `gd::table::arguments::table`.

### TAB-1: Copying a table frees the columns of the original

```cpp
gd::table::table a;
a.column_prepare();
a.column_add("int32", 0, "k");
a.prepare();
a.row_add();
{
   gd::table::table b(a);
}
std::cout << a.get_column_count() << std::endl;
```

**Result:** ASan reports a heap-use-after-free. A release build prints a garbage count.

**Cause:** `common_construct(const table&)` copies `m_pcolumns` without `add_reference()`
(`gd_table_table.cpp:272`). The two other `common_construct` overloads that copy columns do
add a reference. `arguments::table` has the same omission (`gd_table_arguments.cpp:261`):

```cpp
gd::table::arguments::table a;
a.column_prepare();
a.column_add("int32", 0, "k");
a.prepare();
a.row_add();
{
   gd::table::arguments::table b(a);
}
std::cout << a.get_column_count() << std::endl;
```

**Result:** the same heap-use-after-free. `dto::table` owns its columns and is not affected.

### TAB-2: Sharing columns between threads corrupts their reference count

GD documents shared columns as suitable for threaded use. Every table below belongs to one
thread; only the `detail::columns` object is shared, attached as in GD's own example. The
main thread keeps its reference for the whole run.

```cpp
auto* columns = gd::table::table::new_columns_s();   // count 1
auto attach = [columns] {
   for(int i = 0; i < 20000; i++) {
      gd::table::table owned;
      owned = columns;                               // add_reference()
   }                                                 // ~table: release()
};
std::thread first(attach), second(attach);
first.join();
second.join();
std::cout << columns->get_reference() << std::endl;  // should be 1
```

**Result:** TSan reports a data race between `add_reference()` and `release()`
(`gd_table_column.h:308`, `350`). Without a sanitizer the outcome depends on the compiler:

| Platform and build | Threads × iterations | Runs | Correct | Count too high (leak) | Freed-memory value | Crash |
|---|---|---:|---:|---:|---:|---:|
| ARM64, Apple Clang `-O3` | 4 × 200,000 | 440 | 216 | 209 | 0 | 15 |
| x86_64, GCC `-O3` | 4 × 200,000 | 440 | 439 | 1 | 0 | 0 |
| x86_64, GCC `-O3` | 4 × 20,000,000 | 40 | 31 | 9 | 0 | 0 |
| x86_64, GCC `-O3` | 14 × 20,000,000 | 40 | 20 | 20 | 0 | 0 |
| x86_64, Clang `-O3` | 4 × 200,000 | 400 | 1 | 178 | 0 | 221 |
| x86_64, GCC `-O1` | 4 × 200,000 | 400 | 10 | 79 | 15 | 296 |
| x86_64, GCC `-O1` | 4 × 20,000,000 | 40 | 0 | 0 | 0 | 40 |
| x86_64, GCC `-O1` | 14 × 20,000,000 | 40 | 0 | 0 | 0 | 40 |

Measured on 2026-12-26 on an Apple M3 Max with Apple Clang 21 and an Intel Core Ultra 5 225H
with GCC 13.3 and Clang 18.1. Crashes were segmentation faults, bus errors, and allocator
aborts. A "freed-memory value" is a final count read after the columns object had already been
deleted.

- **Holding a reference does not prevent early deletion.** A lost increment lets the count
  reach zero while the owner still uses the object.
- **x86 is not safe either.** Its memory ordering does not make `++` and `--` on a plain
  `int` atomic.
- **The failure follows code generation.** Separate load, modify, and store steps let the
  count reach zero and crash. GCC `-O3` merges the two updates, so the count can only drift
  upward and leak.
- **Short runs hide it.** The 200,000-iteration GCC `-O3` run takes about 6 ms, so its
  threads barely overlap.

`set_locked()` avoids the race, because `add_reference()` and `release()` then only read a
sentinel value. The owner must call `delete_locked()` after the last table is gone. No GD
code calls `set_locked()`. The workflow report lists [what an application must enforce for
concurrent GD use](../high-level/order-workflow.md#what-the-application-must-enforce-for-concurrent-gd-use).

### TAB-3: New rows in a null-enabled table are neither null nor initialized

```cpp
dto::table table(table_column_buffer::eTableFlagNull32, {{"int32", 0, "k"}}, tag_prepare{});
table.row_add();
std::cout << "null " << table.cell_is_null(0, 0) << ", value "
          << table.cell_get_variant_view(0, 0u).as_string() << std::endl;
```

**Result:** prints `null 0` and whatever the allocation contained. ASan fills new memory with
`0xBE`, which prints as `-1094795586`. The caller must set or null every cell after
`row_add()`.

### TAB-4: Text that does not fit a fixed-size column is dropped silently

```cpp
dto::table table(table_column_buffer::eTableFlagNull32, {{"string", 10, "name"}}, tag_prepare{});
table.row_add({"short"});
table.cell_set(0, 0u, "a value longer than ten");
show(table);
```

**Result:** prints `[short]`. The assignment has no effect and reports nothing; debug builds
assert.

```cpp
dto::table table(table_column_buffer::eTableFlagNull32, {{"string", 10, "name"}}, tag_prepare{});
table.row_add({"a value longer than ten"});
show(table);
```

**Result:** ASan reports a heap-buffer-overflow read of about 3 GB.

**Cause:** `cell_set` skips the copy when the value is too long but still marks the cell as
not null (`gd_table_column-buffer.cpp:2361-2397`). In a new row the length field is
uninitialized, and the next read uses it.

### TAB-5: Sorting an empty table reads out of bounds

```cpp
auto table = ints({});
table.sort(0u, true);
```

**Result:** ASan reports a heap-buffer-overflow; a release build crashes. The last row is
computed as `uFrom + uCount - 1`, which wraps around for zero rows
(`gd_table_column-buffer.cpp:4285`).

### TAB-6: `tag_sort_index` does not sort columns with nulls

```cpp
auto table = ints({5, std::nullopt, 4, std::nullopt, 3, 2, 1});
table.sort(0u, true, tag_sort_index{});
show(table);
```

**Result:** prints `[5] [null] [4] [null] [1] [2] [3]`.

**Cause:** the comparison uses `variant_view::operator<`
(`gd_table_column-buffer.cpp:4178`). A null compares as neither less nor greater than a
number, so the elements have no consistent order. See
[VAL-4](#val-4-operator-is-not-a-valid-ordering).

### TAB-7: `tag_sort_index` takes quadratic time on nearly sorted data

```cpp
std::vector<std::optional<int>> keys;
for(int i = 1; i < 20000; i++) keys.push_back(i);
keys.push_back(0);   // the smallest key is last
auto table = ints(keys);
table.sort(0u, true, tag_sort_index{});
```

**Result:** doubling the row count multiplies the time by roughly seven to eight. One release run on
an Apple M3 Max:

| Rows | Smallest key last | Shuffled |
|---:|---:|---:|
| 20,000 | 63 ms | 4.5 ms |
| 40,000 | 420 ms | 7.2 ms |
| 80,000 | 3,359 ms | 20 ms |

**Cause:** the sort itself is `O(r log r)`, but moving the rows into place follows chains of
already moved rows (`gd_table_column-buffer.cpp:4186`). When the permutation is one long
cycle, the chains grow with the row number and the total is `O(r²)`.

### TAB-8: Ascending bubble sort ignores part of a sub-range

```cpp
auto table = ints({9, 8, 3, 2, 1});
table.sort(0u, true, 2, 3, tag_sort_bubble{});   // rows 2 to 4
show(table);
```

**Result:** prints `[9] [8] [3] [2] [1]`. The rows are not sorted.

**Cause:** the inner loop ends at `uRowEnd - uRow - 1` without adding `uFrom`
(`gd_table_column-buffer.cpp:4356`; `sort_null` has the same line at `:4446`). Sorting the
whole table, sorting descending, and `tag_sort_selection` work.

### TAB-9: The selection-sort range check tests the wrong sum

```cpp
gd::table::table table;
table.column_prepare();
table.column_add("int32", 0, "k");
table.prepare();
for(int i = 0; i < 4; i++) { table.row_add(); table.cell_set(i, 0u, 4 - i); }
table.sort(0u, true, 3, 1, tag_sort_selection{});   // the last row, a valid range
```

**Result:** debug builds abort with `(uFrom + uFrom) <= get_row_count()`. The check should
be `uFrom + uCount`, so it also lets invalid ranges through (`gd_table_table.cpp:3727`,
`gd_table_arguments.cpp:4096`). `dto::table` has the correct check.

### TAB-10: Searching an index for a missing key reports a match

```cpp
index_int64 index;
index.add(gd::variant_view(std::int64_t(10)), 0);
index.add(gd::variant_view(std::int64_t(30)), 1);
index.sort();
const auto [found, row] = index.find(20);
std::cout << "found " << found << ", row " << row << std::endl;
```

**Result:** prints `found 1, row 1`, which is the row of key 30.

**Cause:** `index_int64` and `index_string` accept any `lower_bound` result that is not the
end and never compare the key (`gd_table_index.cpp:42`, `111`). `index_composite` compares
correctly. The maintained
[`index-miss` probe](../../benches/cpp-reference/order_workflow/probes.cpp) covers this.

### TAB-11: `index_string` keeps views into table storage

```cpp
index_string index;
{
   dto::table table(0u, {{"rstring", 0, "name"}}, tag_prepare{});
   table.row_add({"a name stored on the heap"});
   index.add(table.cell_get_variant_view(0, 0u), 0);
}
index.find("a name stored on the heap");
```

**Result:** ASan reports a heap-use-after-free. Keys are `std::string_view`
(`gd_table_index.h:156`). Changing or growing the table invalidates them as well, and the
index has no way to detect it.

### TAB-12: Ordinary tables use misaligned integers

```cpp
dto::table table(0u, {{"int32", 0, "id"}, {"rstring", 0, "name"}}, tag_prepare{});
table.row_add({1, "x"});
show(table);
```

**Result:** UBSan reports a misaligned `uint16_t` store at `gd_table.cpp:63`, a misaligned
`uint16_t` load at `gd_table.h:1008`, and a misaligned `uint64_t` load at
`gd_table_column-buffer.cpp:2122`.

**Cause:** column names and packed rows are read and written through cast pointers. This is
undefined behavior that current x86 and ARM64 hardware usually tolerates. SQLite records
use the same code pattern (`gd_database_record.cpp:46`, `gd_database_record.h:77`).

### TAB-13: Null flags wrap around after column 31

```cpp
dto::table table(1, table_column_buffer::eTableFlagNull32);
for(int i = 0; i < 33; i++) table.column_add("int32", 0, "c" + std::to_string(i));
table.prepare();
table.row_add();
for(unsigned i = 0; i < 33; i++) table.cell_set(0, i, int(i));
volatile unsigned last = 32;
table.cell_set_null(0, last);
std::cout << table.cell_is_null(0, 0u) << std::endl;
```

**Result:** prints `1`: marking column 32 as null marks column 0 instead. ASan builds report
`shift exponent 32 is too large for 32-bit type`. With `eTableFlagNull64` the same happens at
column 64.

**Cause:** the flag is `1 << uColumn` in a 32-bit or 64-bit mask, and nothing compares the
number of columns with the mask (`gd_table_column-buffer.h:1697`, `1729`).

### TAB-14: Reading a serialized table trusts every size in the buffer

```cpp
auto source = ints({1, 2, 3});
std::vector<std::byte> bytes(source.serialize_size());
source.serialize(bytes.data(), true);
bytes.resize(bytes.size() / 2);   // a truncated file
bytes.shrink_to_fit();
dto::table copy;
copy.serialize(bytes.data(), false);
```

**Result:** ASan reports a heap-buffer-overflow read in `read_s`
(`gd_table_column-buffer.cpp:5077`). Debug builds already assert when the table is saved, because
of [TAB-15](#tab-15-loading-a-serialized-table-changes-its-values).

**Cause:** `serialize` takes a pointer without a length, so it cannot check the counts and
sizes that it reads.

### TAB-15: Loading a serialized table changes its values

```cpp
dto::table table(1, 0u);
for(int i = 0; i < 5; i++) table.column_add("int32", 0, "c" + std::to_string(i));
table.prepare();
table.row_add(2);
for(int row = 0; row < 2; row++) {
   for(unsigned i = 0; i < 5; i++) table.cell_set(row, i, int(row * 10 + i));
}
show(table);
std::vector<std::byte> bytes(table.serialize_size());
table.serialize(bytes.data(), true);
dto::table copy;
copy.serialize(bytes.data(), false);
show(copy);
```

**Result:** the copy differs from the original. Debug builds assert when the table is saved.

```text
[0][1][2][3][4] [10][11][12][13][14]
[0][1][2][3][null] [4][10][11][12][null]
```

**Cause:** the code saves and loads 32 bytes per column, `sizeof(detail::columns)`, but a
`column` is 40 bytes (`gd_table_column-buffer.cpp:4770`, `4795`). The last fifth of the column
descriptions is missing. With five or more columns, whole descriptions are lost.

### TAB-16: Copying a table with per-row arguments shares them without counting

```cpp
using arguments_table = gd::table::arguments::table;
arguments_table a(10u, unsigned(arguments_table::eTableFlagAll));
a.column_prepare();
a.column_add("int32", 0, "k");
a.prepare();
a.row_add();
a.cell_set_argument(0, "note", 7);
a.get_columns()->add_reference();   // rules out TAB-1
{
   arguments_table b(a);
}
std::cout << (*a.row_get_arguments_pointer(0))["note"].as_string() << std::endl;
```

**Result:** ASan reports a heap-use-after-free in the last line. A release build prints an
empty line instead of `7`.

**Cause:** each row of this table holds a pointer to a counted argument buffer. The copy
duplicates those pointers with `memcpy` (`gd_table_arguments.cpp:276`, `332`) and does not
count the new references. Destroying `b` frees the buffers that `a` still uses.

### TAB-17: Averages, variances, and percentiles cannot be computed

This example also needs `#include "gd_table_aggregate.h"`. That header includes
`gd/gd_table.h`, so a directory named `gd` that points at the sources must be on the include
path too.

```cpp aggregate
dto::table table(10u, {{"int64", 0, "k"}}, tag_prepare{});
for(std::int64_t value : {1, 2, 3}) {
   table.row_add();
   table.cell_set(table.get_row_count() - 1, 0u, value);
}
gd::table::aggregate<dto::table> numbers(&table);
std::cout << "count " << numbers.count(0u, 10, 5) << std::endl;
std::cout << "variance " << numbers.variance<std::int64_t>(0u) << std::endl;
```

**Result:** the count of rows 10 to 14 in a three-row table is `18446744073709551609`, because
the subtraction wraps around. `variance` never returns; in a release build, the endless call is
undefined behavior and the program aborts in unrelated code.

| Function | Result | Source |
|---|---|---|
| `average` | Does not link: it is declared but never defined | `gd_table_aggregate.h:118` |
| `variance` | Calls itself without end | `gd_table_aggregate.h:605` |
| `std_deviation` | Does not compile: it calls `variance` without its type argument | `gd_table_aggregate.h:628` |
| `percentile` | Does not compile: `type_number_g` is not declared in that scope | `gd_table_aggregate.h:720` |

## SIMD table

`gd::table::simd::table` stores rows in packs of eight (`gd_table_simd.{h,cpp}`). Build these
examples with `gd_table_simd.cpp` and add `#include "gd_table_simd.h"` to the preamble. The
maintained [benchmark adapter](../../benches/cpp-reference/order_workflow/simd_table.hpp)
works around all of these defects.

### SIMD-1: Every cell reads as the first cell

```cpp simd
simd::table_8_8 table(1, 0u);
table.column_prepare();
table.column_add("int64", 0, "a");
table.column_add("int64", 0, "b");
table.prepare();
table.row_add(3);
for(int row = 0; row < 3; row++) {
   table.cell_set(row, 0u, std::int64_t(10 + row));
   table.cell_set(row, 1u, std::int64_t(20 + row));
}
show(table);
std::cout << table.cell_get_value64(2, 1) << std::endl;
```

**Result:** prints `[10][10] [10][10] [10][10]`, then `22`. The values are stored correctly
and `cell_get_value64` reads them.

**Cause:** `cell_get_variant_view` adds `column.position()` to the start of the pack
(`gd_table_simd.cpp:1234`). `prepare` never sets the position, and the row's place within the
pack is ignored.

### SIMD-2: Null flags are written outside the table

```cpp simd
simd::table_8_8 table(2, unsigned(simd::table_8_8::eTableFlagNull64));   // 16 rows
table.column_prepare();
table.column_add("int64", 0, "a");
table.prepare();
table.row_add(16);
for(int row = 0; row < 16; row++) table.cell_set(row, 0u, std::int64_t(row));
```

**Result:** ASan reports a heap-buffer-overflow in `cell_set_not_null`
(`gd_table_simd.h:735`), which then also writes to that address.

**Cause:** `prepare` allocates one null bitmap for each pack of eight rows
(`gd_table_simd.cpp:586`), but rows address one bitmap each.

### SIMD-3: Reference strings are not stored

```cpp simd
simd::table_8_8 table(1, 0u);
table.column_prepare();
table.column_add("rstring", 0, "a");
table.prepare();
table.row_add(1);
table.cell_set(0, 0u, "text");
std::cout << "[" << table.cell_get_variant_view(0, 0u).as_string() << "]" << std::endl;
```

**Result:** prints `[]`. `prepare` does not mark the column as a reference column, so
`cell_set` stores no string. Debug builds assert.

### SIMD-4: Declared functions are missing

```cpp simd-link
simd::table_8_8 a(1, 0u);
simd::table_8_8 b(std::move(a));
```

**Result:** the program does not link, because `common_construct(table_base&&)` is declared
(`gd_table_simd.h:271`) and never defined. The `column_add` overload that takes a
`std::vector` of type, size, and name has the same problem (`:387`).

### SIMD-5: Destroying a table leaks its columns

```cpp simd
gd::table::detail::columns* columns = nullptr;
{
   simd::table_8_8 table(1, 0u);
   table.column_prepare();
   table.column_add("int64", 0, "a");
   columns = table.get_columns();
   columns->add_reference();
}
std::cout << columns->get_reference() << std::endl;
```

**Result:** prints `2`; only the reference added here should remain. `clear`, which the
destructor calls, never releases the columns (`gd_table_simd.cpp:1613`).

### SIMD-6: A partly filled pack cannot be read as a span

```cpp simd
simd::table_8_8 table(1, 0u);
table.column_prepare();
table.column_add("int64", 0, "a");
table.prepare();
table.row_add(3);
std::cout << table.pack_harvest_span<std::int64_t>(0, 0).size() << std::endl;
```

**Result:** debug builds assert because 3 is not a multiple of 8. Release builds print `8`,
and the last five values are uninitialized (`gd_table_simd.h:845`).

## Table input and output

### TIO-1: Table JSON is not a JSON document

```cpp
dto::table table(0u, {{"rstring", 0, "text"}}, tag_prepare{});
table.row_add({"say \"hi\""});
table.row_add({"b"});
std::cout << to_string(table, tag_io_json{}) << std::endl;
```

**Result:** prints

```text
["say "hi""],
["b"]
```

There is no enclosing array, and quotes are not escaped. The `format` option `escape` enables
escaping for this writer. `tag_io_object` ignores that option and never escapes. Infinite
values are written as `inf`.

### TIO-2: Table JSON with column names loses columns or names

```cpp
dto::table table(0u, {{"int32", 0, "a"}, {"int32", 0, "b"}, {"int32", 0, "c"}}, tag_prepare{});
table.row_add({1, 2, 3});
table.row_add({4, 5, 6});
std::string text;
to_string(table, 0, 2, gd::argument::arguments(), nullptr, text, tag_io_json{}, tag_io_name{});
std::cout << text << "---\n" << to_string(table, tag_io_json{}, tag_io_name{}) << std::endl;
```

**Result:** the two overloads print different things, and neither is right:

```text
{"a": 1,"c": 3},
{"a": 4,"c": 6}
---
["a","b","c"],
[1,2,3],
[4,5,6]
```

**Cause:** the first writer increments `uColumn` in the loop header and again in the body
(`gd_table_io.cpp:822`), which skips every second column. The shorter overloads forward to
the header-and-arrays writer instead of the object writer (`gd_table_io.h:203`).

### TIO-3: CSV output has an extra comma after every row

```cpp
dto::table table(0u, {{"int32", 0, "a\"b"}, {"rstring", 0, "c"}}, tag_prepare{});
table.row_add({1, "x"});
table.row_add({2, "line1\nline2"});
std::cout << to_string(table, tag_io_header{}, tag_io_csv{}) << std::endl;
```

**Result:** every row except the last ends in `,`, which adds an empty field. The newline in
the text is written as a backslash followed by a newline, which CSV does not define, and the
quote in the first header name is not doubled (`gd_table_io.cpp:92-154`).

### TIO-4: CSV input returns wrong cells and reports success

```cpp
dto::table table(table_column_buffer::eTableFlagNull32,
   {{"int32", 0, "id"}, {"rstring", 0, "name"}, {"int32", 0, "n"}}, tag_prepare{});
const std::string csv = "1,\"a\"\"b\",3\noops,x,3\n4,y\n";
std::cout << "ok " << read_g(table, csv, ',', '\n', tag_io_csv{}).first << std::endl;
show(table);
```

**Result:** prints `ok 1`. In the first row, `"a""b"` is read as `a""b` instead of `a"b`. In
the second, the text that is not a number moves the following fields one column to the right.
In the third, the missing last field becomes a cell that is not null and holds uninitialized
memory.

```cpp
dto::table table(table_column_buffer::eTableFlagNull32, {{"int32", 0, "a"}, {"int32", 0, "b"}}, tag_prepare{});
exact csv("1,2");
read_g(table, csv.view(), ',', '\n', tag_io_csv{});
```

**Result:** ASan reports a heap-buffer-overflow read. The parser expects a NUL after the input
(`gd_parse.cpp:1513`).

### TIO-5: Generated `INSERT` statements change values

```cpp
dto::table table(10u, {{"rbinary", 0, "b"}, {"float", 0, "f"}, {"rstring", 0, "s"}}, tag_prepare{});
const std::uint8_t bytes[] = {0xDE, 0xAD, 0xBE, 0xEF};
table.row_add();
table.cell_set(0, 0u, gd::variant_view(gd::types::binary(bytes, 4)));
table.cell_set(0, 1u, 1e-7f);
table.cell_set(0, 2u, gd::variant_view("caf\xC3\xA9"));   // café
std::string sql;
write_insert_g("t", table, sql, tag_io_sql{});
std::cout << sql << std::endl;
```

**Result:** all three values are wrong:

```text
INSERT INTO t ( b, f, s )
VALUES(DEADBEEF, 0.000000, 'cafÃ©' )
```

**Cause:** `append_g` in `gd_sql_value.cpp` formats each value.

- Binary data is written without quotes or a prefix. SQLite reads `DEADBEEF` as a column name
  and rejects the statement.
- A `float` is written with `%f`, which keeps six decimals.
- Bytes above 127 in a `string` are treated as Latin-1 and encoded as UTF-8 a second time
  (`gd_sql_value.cpp:86`).

### TIO-6: A card layout narrower than three columns pads each line to 4 GB

This example also needs `#include "table/gd_table_formater.h"`.

```cpp format
dto::table table(10u, {{"rstring", 0, "name"}}, tag_prepare{});
table.row_add();
table.cell_set(0, 0u, gd::variant_view("alpha"));
std::cout << gd::table::format::to_string(table, std::vector<unsigned>{0}, 2, 40, gd::types::tag_card{});
```

**Result:** the call does not return in any reasonable time. The first line alone allocates
4294967304 bytes. A width of 3 prints `...` as expected.

**Cause:** text that is too long is cut to `width - 3` characters and gets `...` at the end. For a
width below 3, the subtraction wraps around and nothing is cut. The text is then longer than the box,
so the padding, `width - length`, wraps around as well (`table/gd_table_formater.cpp:149`, `154`,
`157`). The option `max-value-width` has the same effect.

## Text

### TXT-1: Splitting on a multi-character separator returns wrong text

```cpp
std::vector<std::string> parts;
gd::utf8::split("ab,,cd"sv, ",,"sv, parts);
for(const auto& part : parts) std::cout << '[' << part << "] ";
std::cout << std::endl;
```

**Result:** prints one part, `[ab,,cdb,,cd]`, instead of `[ab] [cd]`.

```cpp
exact text("abX");
std::vector<std::string> parts;
gd::utf8::split(text.view(), "XYZ"sv, parts);
```

**Result:** ASan reports a heap-buffer-overflow read.

**Cause:** for every character that is not a separator, the function appends the whole rest of
the text instead of one byte, up to the next NUL. It also compares the full separator without
checking that enough input remains (`gd_utf8.cpp:2952`). Without a separator in the text, time
and output are quadratic.

### TXT-2: `trim_left` removes a character that is not a space

```cpp
auto text = [](std::pair<const std::uint8_t*, const std::uint8_t*> range) {
   return std::string(range.first, range.second);
};
std::cout << "[" << text(gd::utf8::trim_left("abc"sv)) << "] "
          << "[" << text(gd::utf8::trim_right("   "sv)) << "] "
          << "[" << gd::utf8::trim_left_to_string(" a "sv) << "]" << std::endl;
```

**Result:** prints `[bc] [ ] [a]`. The correct results are `[abc] [] [a ]`.

```cpp
exact blank("  ");
gd::utf8::trim_left(blank.view());
```

**Result:** ASan reports a heap-buffer-overflow read.

**Cause:** `trim_left` advances before it tests and has no end check (`gd_utf8.h:805`).
`trim_right` never tests the first byte (`:828`), and the `*_to_string` helpers trim both
sides (`:852`, `:860`).

### TXT-3: Move-assigning a `gd::utf8::string` frees its buffer twice

```cpp
gd::utf8::string a("first value");
gd::utf8::string b("second value");
b = std::move(a);
```

**Result:** ASan reports a heap-use-after-free when the strings are destroyed.

**Cause:** the operator copies the buffer pointer without adding a reference, and
`set_null_buffer` changes only its own parameter, so `a` keeps the buffer too
(`gd_utf8_string.h:315-317`, `550`). The old buffer of `b` leaks.

### TXT-4: `assign` reports the wrong length

```cpp
gd::utf8::string text("hello");
text.assign("bye");
std::cout << text.c_str() << ", size " << text.size() << std::endl;
```

**Result:** prints `bye, size 8`. The new length is added to the old one
(`gd_utf8_string.cpp:95`). `operator=(const char*)` does the same. The overload that takes a
byte count and a character count is correct.

### TXT-5: Changing a copy of a `gd::utf8::string` changes the original

```cpp
gd::utf8::string a("ab"), b = a;
b.assign("cd");
std::cout << a.c_str() << std::endl;
```

```cpp
gd::utf8::string a("xy"), b = a;
b.replace(b.cbegin(), b.cbegin() + 1, "Q");
std::cout << a.c_str() << std::endl;
```

**Result:** print `cd` and `Qy`; `a` was never touched. Copies share one buffer, and `assign`,
`replace`, and `erase` do not make a private copy first. `append` and `insert` do.

`erase` also moves the remaining text with `memcpy` although the ranges overlap
(`gd_utf8_string.cpp:552`):

```cpp
gd::utf8::string text("abcdefgh");
text.erase(text.begin(), text.begin() + 1, true);
```

**Result:** ASan reports `memcpy-param-overlap`.

### TXT-6: Appending a `gd::utf8::string` to itself uses freed memory

```cpp
gd::utf8::string text("hello");
for(int i = 0; i < 3; i++) text.append(text.c_str());
```

**Result:** ASan reports a heap-use-after-free. The buffer is replaced before the source is
read (`gd_utf8_string.cpp:168`).

### TXT-7: Copies of a `gd::utf8::string` are not independent across threads

```cpp
gd::utf8::string text("hello");
auto copy = [text] { for(int i = 0; i < 100000; i++) auto other = text; };
std::thread first(copy), second(copy);
first.join();
second.join();
```

**Result:** TSan reports a data race on the reference count (`gd_utf8_string.h:547`, `560`).
Each thread has its own copy, but the copies share one buffer with an ordinary `int32_t`
counter. Source comments recommend `storage::unique` for threaded code, but sharing is the
default and the type gives no warning.

### TXT-8: `string_transport` never uses the buffer it borrows

```cpp
std::array<char, 150> buffer{};
gd::string_transport text(buffer);
text.append("12345");
std::cout << "borrowed " << text.is_borrowed() << std::endl;
```

**Result:** prints `borrowed 0`: five characters did not fit into 150 bytes, so the class
allocated heap memory. Debug builds abort in the constructor with
`assert( uLength < size() )`.

**Cause:** `size()` returns the text length, but `allocate` and `set_length` use it as the
buffer's capacity (`gd_string_transport.cpp:131`, `gd_string_transport.h:403`). The text is
correct; the purpose of the class, avoiding the allocation, is lost.

### TXT-9: Assigning or appending a `string_transport` to itself uses freed memory

```cpp
gd::string_transport text("hello world, this is long enough");
text += text.view();
```

```cpp
gd::string_transport text("hello world, this is long enough");
text = text.view().substr(6);
```

**Result:** ASan reports a heap-use-after-free in both. A release build produces corrupted
text. The old buffer is freed before the source is copied
(`gd_string_transport.cpp:43-44`, `57-58`).

### TXT-10: `string_transport::insert` into an empty string omits the terminator

```cpp
gd::string_transport text;
text.insert(0, "abc");
std::puts(text.c_str());
```

**Result:** ASan reports a heap-buffer-overflow read in `puts`, because the text has no
terminating NUL. After the allocation, `memmove` copies an uninitialized byte over the
terminator (`gd_string_transport.cpp:81`).

### TXT-11: A truncated `%` escape hangs or crashes the URI decoder

```cpp
exact text("%4");
std::string decoded;
gd::utf8::uri::convert_uri_to_uf8(text.view(), decoded);
```

**Result:** ASan reports a heap-buffer-overflow read past the input; a release build crashes.
With a NUL after the `%4`, the release build does not return. Any input that ends in an
incomplete escape triggers one or the other (`gd_utf8.cpp:2314`, `2393`).

Valid input also breaks a container rule:

```cpp
std::string decoded;
gd::utf8::uri::convert_uri_to_uf8("%41%42"sv, decoded);
```

**Result:** ASan reports a container-overflow. The decoder writes into a `std::vector` after
`reserve` without `resize` (`gd_utf8.cpp:2474-2503`). The release result `AB` is correct.

### TXT-12: Validation rejects text that ends in a multi-byte character

```cpp
const auto* text = reinterpret_cast<const std::uint8_t*>("\xC3\xA5");   // å
std::cout << gd::utf8::validate(text, text + 2).first << std::endl;
```

**Result:** prints `0`. The check requires more bytes than the character needs
(`gd_utf8.cpp:374`), so the answer depends on what follows the text.

### TXT-13: `find` misses a match at the end

```cpp
gd::utf8::string text("hello");
const auto* tail = reinterpret_cast<const std::uint8_t*>("lo");
std::cout << (text.find(tail, 2u) != text.cend()) << std::endl;
```

**Result:** prints `0`. The search stops at `position < end - size` instead of `<=`
(`gd_utf8.cpp:1666`).

### TXT-14: `count` hangs or overruns on invalid UTF-8

```cpp
gd::utf8::count(reinterpret_cast<const std::uint8_t*>("\x80"));   // does not return
```

**Result:** never returns. A continuation byte has width 0 in the length table, so the
position does not advance.

```cpp
exact text("\xE2\0"sv);   // first byte of a three-byte character, then NUL
gd::utf8::count(reinterpret_cast<const std::uint8_t*>(text.data.get()));
```

**Result:** ASan reports a heap-buffer-overflow read. The position jumps over the terminating
NUL (`gd_utf8.cpp:266`). Other traversal functions trust the first byte in the same way.

### TXT-15: C-string overloads cut off text with multi-byte characters

```cpp
std::string from_pointer, from_view;
gd::utf8::uri::convert_utf8_to_uri("\xC3\xA5\xC3\xA5" "abc", from_pointer);
gd::utf8::uri::convert_utf8_to_uri("\xC3\xA5\xC3\xA5" "abc"sv, from_view);
std::cout << from_pointer << ' ' << from_view << std::endl;
```

**Result:** prints `%C3%A5%C3%A5a %C3%A5%C3%A5abc`. The first result has lost `bc`.

**Cause:** inside `gd::utf8`, the unqualified call `strlen` finds `gd::utf8::strlen`, which
counts characters and not bytes. The JSON overload has the same defect.

### TXT-16: JSON escaping produces invalid or different text

```cpp
std::cout << gd::utf8::json::convert_utf8_to_json("\xF0\x9F\x98\x80"sv) << std::endl;   // U+1F600
std::cout << gd::utf8::json::convert_utf8_to_json("a\x01"sv).size() << std::endl;
```

**Result:** prints `\uF600`, a different character, and `2`: the control character is copied
without the escape that JSON requires. Code points above U+FFFF need two `\u` escapes.

### TXT-17: The JSON parser rejects valid values and decodes emoji wrongly

```cpp
for(auto json : {R"({"a":1e3})"sv, R"({"a":[1,2]})"sv, R"({"a":{"b":1}})"sv, R"({"a":1)"sv, R"({"a":1} x)"sv}) {
   gd::argument::arguments a;
   std::cout << json << " -> " << gd::parse::json::parse_shallow_object_g(json, a).first << std::endl;
}
```

**Result:** the first three print `0` although they are valid JSON, and the function's own
documentation uses a nested object as its example (`parse/gd_parse_json.cpp:20`, `220`). The
last two print `1` although the closing brace is missing or text follows it.

```cpp
gd::argument::arguments a;
gd::parse::json::parse_shallow_object_g(R"({"a":"\ud83d\ude00"})"sv, a);
const auto text = a["a"].as_string();
// The range includes the NUL because of TXT-12.
std::cout << gd::utf8::validate(reinterpret_cast<const std::uint8_t*>(text.c_str()),
   reinterpret_cast<const std::uint8_t*>(text.c_str()) + text.size() + 1).first << std::endl;
```

**Result:** prints `0`. The two escapes for U+1F600 are decoded separately, so the stored
text is not valid UTF-8.

### TXT-18: Decoding Base64 returns the wrong text and length

This example also needs `#include "gd_translate.h"`.

```cpp base64
using namespace gd::translate;
const std::string text = base64_decode_g("aGVsbG8=", 8, tag_string{});   // hello
std::cout << "size " << text.size() << ", equal " << (text == "hello") << std::endl;
std::vector<std::uint8_t> bytes;
std::cout << "returned " << base64_decode_g("aGVsbG8=", 8, bytes)
          << ", vector " << bytes.size() << std::endl;
```

**Result:** prints `size 12, equal 0`, then an arbitrary returned length and `vector 13`. The
caller cannot find out how long the decoded data is.

**Cause:** the output is sized with the formula for encoding and never shortened. The returned
length subtracts a pointer to the input from a pointer to the output
(`gd_translate.cpp:315`).

```cpp base64
exact text("aGVsb");
gd::translate::base64_decode_g(text.data.get(), text.length, gd::translate::tag_string{});
```

**Result:** ASan reports a heap-buffer-overflow read. The decoder reads four characters for the
last group without checking that they exist (`gd_translate.cpp:302`). Empty input reads the byte
before the buffer (`gd_translate.cpp:274`).

### TXT-19: A query parameter without a name hangs the URI parser

```cpp
gd::argument::arguments parameters;
gd::parse::uri::parse_query("a=1&=x", parameters);
```

**Result:** the call never returns, in every build. When a parameter starts with `=`, the parser
reads an empty name, skips only `&`, and stays at the `=`
(`parse/gd_parse_uri.cpp`, `parse_query_implementation`).

### TXT-20: An unclosed `{` in an SQL template reads past its end

This example also needs `#include "gd_sql_value.h"`.

```cpp sql
gd::argument::arguments values;
values.append("n", "x");
exact text("n={n");
std::cout << gd::sql::replace_g(text.view(), values, gd::sql::tag_brace{}) << std::endl;
```

**Result:** ASan reports a heap-buffer-overflow read. A release build crashes. The search for the
closing `}` reads each character before it checks for the end of the text
(`gd_sql_value.cpp:1020`).

### TXT-21: A borrowed `gd::borrow::string` writes to the text it borrowed

The examples in TXT-21 to TXT-23 also need `#include "gd_string.h"`, and TXT-24 to TXT-26 need
`#include "gd_strings.h"`.

```cpp memory
const std::string source = "hello world";
gd::borrow::string text;
text.borrow(source.c_str());
text.erase(0, 6);
std::cout << source << std::endl;
```

**Result:** prints `world world`. Changing the borrowing string changed a `const` string.

```cpp memory
gd::borrow::string text;
text.borrow("hello world");
text.clear();
text.append("bye");
std::cout << text.c_str() << std::endl;
```

**Result:** ASan and debug builds crash with SIGBUS, because the call writes to a string literal. A
release build prints `hello world`.

**Cause:** `borrow` records the length of the text as capacity, so `append` finds enough room and
writes in place (`gd_string.h:609`). `erase` moves the characters without first making a copy
(`gd_string.h:701`).

### TXT-22: `c_str` on a borrowed `gd::borrow::string` returns too much text

```cpp memory
gd::borrow::string text;
text.borrow("hello world");
text.resize(5);
std::cout << text.size() << ' ' << text.c_str() << std::endl;
```

**Result:** prints `5 hello world`. `resize`, `pop_back`, and `clear` shorten a borrowed string
without a terminator (`gd_string.h:577`, `593`, `740`), and `c_str` returns the borrowed pointer.

```cpp memory
const exact source("hello");
gd::borrow::string text;
text.borrow(source.data.get(), source.length);
std::cout << std::strlen(text.c_str()) << std::endl;
```

**Result:** ASan reports a heap-buffer-overflow read. Text borrowed with a length has no terminator
either.

### TXT-23: Changing a `gd::borrow::string` with its own text goes wrong

```cpp memory
gd::borrow::string text("abcdefghijklmnopqrstuvwxyz0123456789");
text.append(text);
```

```cpp memory
gd::borrow::string text("abcdefghijklmnopqrstuvwxyz0123456789");
text = text.c_str() + 10;
```

**Result:** ASan reports a heap-use-after-free in both. The old buffer is freed before the source is
copied (`gd_string.h:403`, `609`).

```cpp memory
gd::borrow::string text("abcdef");
text.reserve(100);
text.insert(0, text.c_str() + 3);
std::cout << text.c_str() << std::endl;
```

**Result:** prints `abcabcdef` instead of `defabcdef`. The existing text is moved before the source
is read (`gd_string.h:685`).

### TXT-24: Assigning `strings32` leaks, and self-assignment destroys it

```cpp memory
gd::strings32 list, other;
other.append(std::string(1000, 'x'));
const auto* before = list.m_puBuffer;
list = other;
const auto* first = list.m_puBuffer;
list = other;
std::cout << (before != first) << (first != list.m_puBuffer) << std::endl;
list = list;
std::cout << (list[0] == std::string(1000, 'x')) << std::endl;
```

**Result:** the first line prints `11`: every assignment allocates a new buffer. The old one is never
freed. The last line prints `0`, because `list = list` copies from its own new buffer.

**Cause:** `common_construct` was written for construction and is also used for assignment. It
replaces the buffer pointer without looking at the old one (`gd_strings.h:204`, `381`).

### TXT-25: Appending an entry of `strings32` to the same list uses freed memory

```cpp memory
gd::strings32 list;
for(int i = 0; i < 8; i++) list.append("0123"sv);
list.append(list[0]);
```

**Result:** ASan reports a heap-use-after-free. The buffer grows, which frees the text that the
argument points to, before the text is copied (`gd_strings.cpp:57`). `replace` has the same order
(`gd_strings.cpp:225`).

```cpp memory
gd::strings32 list;
std::cout << '[' << list.join(",") << ']' << std::endl;
```

**Result:** `join` on an empty list crashes. It steps to the second entry before it checks that there
is a first (`gd_strings.h:486`).

### TXT-26: `pointer::strings` loses entries in its constructor and keeps old ones on assignment

```cpp memory
const char* names[] = {"one", "two"};
gd::pointer::strings list(names, 2);
std::cout << list.size() << std::endl;
```

**Result:** ASan and debug builds crash on a null pointer, and a release build prints `0`. The
constructor writes the pointers into a vector that it never resized (`gd_strings.h:651`).

```cpp memory
gd::pointer::strings list(gd::types::tag_owner{}), other(gd::types::tag_owner{});
list.append("one");
other.append("two");
list = other;
std::cout << list.size() << ' ' << list[0] << std::endl;
```

**Result:** prints `2 one` instead of `1 two`. Assignment appends to the existing entries
(`gd_strings.h:736`).

## Parsing

The examples in this section also need the headers `gd_parse_formats.h`,
`gd_parse_match_pattern.h`, `gd_parse_window_line.h`, and `gd_parse_format_string.h` from `parse/`,
and `expression/gd_expression_parse_state.h`.

### PRS-1: `parse::strstr` checks only the first of two characters

```cpp parse
const auto text = "a=b => c"sv;
const char* found = gd::parse::strstr(text, "=>", gd::parse::code(), false);
std::cout << found - text.data() << std::endl;
```

**Result:** prints `1`, the position of `=b`. The match is at 4. The search subtracts the first
character from the length and then treats a length of 1 as "nothing left to compare"
(`parse/gd_parse_formats.cpp:275`).

### PRS-2: Parsers read past the end of a `string_view`

```cpp parse
const exact text("\"");
(void)gd::parse::code().read_value(text.view());
```

```cpp parse
const exact text("int");
gd::parse::patterns words;
words.add("int"sv);
words.set_word(true);
words.prepare();
(void)words.find_pattern(text.view());
```

**Result:** ASan reports a heap-buffer-overflow read in both. `skip_quoted` and `read_value` read a
character before they compare the position with the end (`parse/gd_parse_formats.cpp:54`, `192`). The
whole-word test always reads the character after the match
(`parse/gd_parse_match_pattern.cpp:181`).

```cpp parse
const auto text = "integer"sv.substr(0, 3);
gd::parse::patterns words;
words.add("int"sv);
words.set_word(true);
words.prepare();
std::cout << words.find_pattern(text) << std::endl;
```

**Result:** prints `-1`. The text is exactly `int`, but the parser also sees the `e` after it.

### PRS-3: `format_string` does not unescape `}}`

```cpp parse
gd::argument::arguments values;
values.append("name", "Ann");
for(auto format : {"{{not a placeholder}}"sv, "{name}}"sv, "{{{name}}}"sv})
   std::cout << gd::parse::format::format_string(format, values) << std::endl;
```

**Result:** prints `{not a placeholder}}`, `{name}}`, and `{{name}}}`. The first line is the example
from the function's own comment, which promises `{not a placeholder}`. The other two should be `Ann}`
and `{Ann}`. A placeholder followed by `}` is never replaced
(`parse/gd_parse_format_string.cpp:83`).

### PRS-4: `window::line` finds data that is no longer there and ignores the offset

```cpp parse
gd::parse::window::line line(64, gd::types::tag_create{});
line.write(reinterpret_cast<const std::uint8_t*>("abcdefghij"), 10);
line.reset();
line.write(reinterpret_cast<const std::uint8_t*>("xyzd"), 4);
std::cout << line.find("defg"sv) << std::endl;
```

**Result:** prints `3`. The buffer holds `xyzd`, and the rest of the match comes from the text before
`reset`. `find` compares the full length at every position (`parse/gd_parse_window_line.cpp:214`), so
a match near the end of the buffer also reads outside it.

```cpp parse
gd::parse::window::line line(64, gd::types::tag_create{});
line.write(reinterpret_cast<const std::uint8_t*>("one\ntwo\n"), 8);
std::string_view text;
line.getline(text, 4);
std::cout << text << std::endl;
```

**Result:** prints `one` instead of `two`. `getline` checks the offset but searches from the start
(`parse/gd_parse_window_line.cpp:363`).

### PRS-5: Copying an expression `state` loses its rules

```cpp parse
gd::expression::parse::state rules;
rules.add("LINECOMMENT"sv, "#"sv, "\n"sv);
const gd::expression::parse::state copy = rules;
std::cout << rules.size() << ' ' << copy.size() << std::endl;
```

**Result:** prints `1 0`. The functions that copy and move the state are empty
(`expression/gd_expression_parse_state.h:325`). They also leave the lookup table for
start characters uninitialized.

```cpp parse
gd::expression::parse::state rules;
for(auto text : {"abc 5"sv, "\xC3\xA5r"sv})   // år
   std::cout << '[' << rules.read_first(text.data(), text.size()).second << "] ";
std::cout << std::endl;
```

**Result:** prints `[abc 5] [r]`. `read_first` should stop at whitespace, according to its comment,
but only stops at a rule. It also skips the `å`, because it compares signed characters
(`expression/gd_expression_parse_state.cpp:111`, `138`).

## Math and text checks

The examples in this section also need `#include "math/gd_math_string.h"` and
`"math/gd_math_type.h"`.

### MTH-1: Invalid IP addresses are accepted

```cpp math
for(auto text : {"1.2.3.4.", "1:2:3:4:5:6:7:8:", "::1:"})
   std::cout << gd::math::string::ip_validate(text);
std::cout << std::endl;
```

**Result:** prints `111`. A trailing separator is accepted, and `ip_format` then formats the address
(`math/gd_math_string.cpp:1948`).

### MTH-2: Hex decoding accepts characters that are not hex

```cpp math
for(auto text : {"4g", " 4", "-1", "0x"})
   std::cout << int(static_cast<unsigned char>(gd::math::string::convert_hex_to_ascii(text)[0])) << ' ';
std::cout << std::endl;
```

**Result:** prints `4 4 255 0`. Each pair goes to `std::stoi`, which accepts spaces, signs, and a
prefix, and stops at the first character that does not fit (`math/gd_math_string.cpp:1793`).
[VAL-10](#val-10-hex-decoding-accepts-characters-that-are-not-hex) is the same defect in another
function.

### MTH-3: `find_all_word` skips text between two quoted strings

```cpp math
std::array<std::uint8_t, 256> skip{};
skip['"'] = 1;
const auto text = R"(select "a", total, "b")"sv;
std::cout << gd::math::string::find_all_word(text, "total", skip).size()
          << gd::math::string::find_all_word(text, std::vector<std::string_view>{"total"}, skip).size()
          << std::endl;
```

**Result:** prints `01`. The overload for one word treats the closing quote of `"a"` as the start of
a new quoted string (`math/gd_math_string.cpp:542`). The overload for several words is right.

### MTH-4: `is_utf8` and `is_complex` accept invalid text

```cpp math
for(auto text : {"\xC0\x80"sv, "\xED\xA0\x80"sv, "\xF5\x80\x80\x80"sv})
   std::cout << gd::math::type::is_utf8(text);
std::cout << ' ';
for(auto text : {"1.2.3i"sv, "+"sv, "."sv})
   std::cout << gd::math::type::is_complex(text);
std::cout << std::endl;
```

**Result:** prints `111 111`. `is_utf8` accepts an overlong encoding, a surrogate, and a value above
U+10FFFF (`math/gd_math_type.cpp:740`). `is_complex` checks which characters occur, not that they
form a number (`math/gd_math_type.cpp:807`).

## Expressions

### EXP-1: Unary minus in parentheses or arguments crashes

```cpp
calculate("2 * (-3)");
```

```cpp
calculate("max(-3, 2)");
```

```cpp
calculate("1 +");
```

**Result:** ASan reports a stack-buffer-overflow, and a release build crashes.

**Cause:** after `(` or `,` the tokenizer reads `-` as a binary operator. The evaluator then
checks for one value on the stack and pops two (`expression/gd_expression_token.cpp:1560`).
The compiler accepts all three formulas. `-x` and `1 + -x` throw
`stoll: no conversion` instead.

### EXP-2: An unknown function name calls another function

```cpp
calculate("abc(3)");
```

**Result:** prints `abc(3) = 3`. There is no `abc`; `abs` was called. Debug builds assert.

**Cause:** `runtime::find_method` returns the `lower_bound` result without comparing the name
(`expression/gd_expression_runtime.cpp:21`, `60`). The namespace test at line 54 also reads
past names shorter than the namespace.

### EXP-3: A runtime without methods crashes on any call

```cpp
std::vector<gd::expression::token> tokens, postfix;
gd::expression::token::parse_s("abs(3)", tokens, gd::expression::tag_formula{});
gd::expression::token::compile_s(tokens, postfix, gd::expression::tag_postfix{});
gd::expression::runtime runtime;
gd::expression::value result;
gd::expression::token::calculate_s(postfix, &result, runtime);
```

**Result:** SIGSEGV. `find_method` reads `m_vectorMethod[0]` from an empty vector
(`expression/gd_expression_runtime.cpp:18`).

### EXP-4: Some formulas never finish

```cpp
calculate("'it''s'");
```

```cpp
calculate("str::count('abc','')");
```

**Result:** ASan builds hang on both. Release builds hang on the second and return `it` for the
first, which is undefined behavior.

**Cause:** `read_string_s` does not advance past two adjacent quotes
(`expression/gd_expression_token.cpp:204`), and `count_g` advances by the length of an empty
search text (`expression/gd_expression_method_01.cpp:508`).

### EXP-5: Calling a function with too few arguments crashes

```cpp
calculate("floor()");
```

**Result:** SIGSEGV. The argument count is checked only when the runtime is in debug mode.

### EXP-6: Integer arithmetic is unchecked

```cpp
calculate("1 / 0");
```

```cpp
calculate("9223372036854775807 + 1");
```

**Result:** UBSan reports division by zero and signed overflow. On ARM64 the division returns
0. An x86 integer division by zero raises SIGFPE, which ends the process. `1 % 0` has the same
defect.

### EXP-7: Malformed formulas return a value

```cpp
calculate("(1 + 2");
calculate("1 + 2)");
calculate("1 2");
```

**Result:** prints 3, 3, and 1. Unbalanced parentheses and missing operators are not reported.

### EXP-8: Functions are called through `void*`

Every built-in function pointer is stored as `void*` and cast back to a type chosen from
numeric metadata (`expression/gd_expression_method_01.cpp`,
`expression/gd_expression_runtime.cpp`). Standard C++ does not guarantee this conversion,
and one wrong argument count in the table calls a function through the wrong type. This
finding comes from reading the source; no entry with wrong metadata is known.

### EXP-9: Assignment binds tighter than comparison and logical operators

The remaining entries use the script engine, `gd::expression::code`. Their examples need
`#include "expression/gd_expression_code.h"` and this helper in front of `main`:

```cpp script-helper
// Compiles and runs one script, then prints its errors and variables.
void script(const std::string& source, bool lua = false) {
   using namespace gd::expression;
   runtime runtime_;
   runtime_.add({(unsigned)uMethodDefaultSize_g, pmethodDefault_g, ""});
   runtime_.add("x", std::int64_t(0));
   runtime_.add("y", std::int64_t(0));
   code code_;
   auto result = lua ? code_.compile_lua(source, runtime_) : code_.compile(source, runtime_);
   if(result.first) {
      value last;
      result = code_.execute(runtime_, &last);
   }
   std::cout << (result.first ? "ok" : result.second);
   for(auto& [name, variable] : runtime_.m_vectorVariable) {
      std::cout << "  " << name << " = " << value(variable).as_string();
   }
   std::cout << std::endl;
}
```

```cpp script
script("x = 1 < 2");
```

```cpp script
script("x = 1 && 1");
```

```cpp script
calculate("(1 || 0 | 2)");
```

**Result:** the first two crash with SIGSEGV; ASan reports a stack-buffer-overflow. They are
compiled as `(x = 1) < 2` and `(x = 1) && 1`, and the outer operator has only one operand.
`x = (1 < 2)` works. The third is evaluated as `(1 || 0) | 2` and prints `null`; C reads it as
`1 || (0 | 2)`, which is true.

**Cause:** the precedence table gives `=` the same level as `<` and a higher level than `&`,
`|`, `&&`, and `||` (`expression/gd_expression.cpp:75`).

### EXP-10: `+=` and the other compound assignments do not assign

```cpp script
script("x = 1\nx += 5");
```

```cpp script
script("x = 0\nif x = 5\n  y = 1\nend");
```

**Result:** the first prints `x = 1` instead of 6, without an error. `-=`, `*=`, and the others
behave the same. The second assigns 5 to `x` in the condition and then skips the branch, so it
prints `x = 5  y = 0`.

**Cause:** `evaluate_operator_g` looks only at the first character, so `+=` computes a sum and
leaves it on the stack. An assignment leaves nothing on the stack, which the condition treats as
false.

### EXP-11: `<<`, `>>`, and `++` crash, and `~` is ignored

```cpp script
script("x = (1 << 4)");
```

```cpp script
script("x = 1 ++ 2");
```

```cpp script
script("x = ~5");
```

**Result:** the first two crash with SIGSEGV. The tokenizer produces two one-character operators
(`expression/gd_expression_token.cpp:531`, `557`), and the second one has too few operands. The
third prints `x = 5` instead of -6 or an error.

### EXP-12: Function parameters become variables of the caller

```cpp script
script("function f( a )\n  x = a\nend\nf( 3 )\ny = a");
```

```cpp script
script("function f( a, a )\n  x = a\nend\nf( 1, 2 )");
```

**Result:** in the first script, `a` does not exist outside `f`, but `y = a` succeeds and gives
null. In the second, a duplicate parameter name is accepted, and the variable `a = 1` remains
after the call.

**Cause:** when a call returns, a parameter that did not exist before is set to null instead of
being removed (`expression/gd_expression_code.cpp:1819`).

### EXP-13: `compile_lua` does not accept common Lua

```cpp script
script("x = 1\nif x ~= 2 then\n  y = 5\nend", true);
```

```cpp script
script("for i = 1, 3 do\n  x = x + i\nend", true);
```

```cpp script
script("x = 1 -- comment", true);
```

**Result:** `~=` fails with `No variable name for assignment`, the numeric `for` with
`'for' needs 'init, condition, step'`, and the comment throws `stoll: no conversion`.
`lua_translate_operators_s`, which rewrites `~=` to `!=`, exists, but every call to it is
commented out (`expression/gd_expression_code.cpp:1421`). `compile_lua` also keeps the functions
of an earlier `compile` call on the same `code` object.

### EXP-14: Names with digits and `#` comments are rejected

```cpp script
script("i1 = 5");
```

```cpp script
script("# comment\nx = 1");
```

**Result:** `Variable not found: i` and `Variable not found: comment`. A comment in `compile`
says that lines starting with `#` are skipped (`expression/gd_expression_code.cpp:603`), but the
code tests only for blank lines.

The [script-engine report](../../benches/expression_lua/BUGS.md) has further cases and the
expected results in Lua.

## Files

The examples in this section also need `#include "gd_file.h"`, `"gd_file_rotate.h"`,
`<filesystem>`, and `<fstream>`. They create files in the current folder.

### FIL-1: File reads and writes report success when they fail

```cpp files
const auto [written, error] = gd::file::write_file_g("no-such-folder/out.txt", "important");
std::cout << written << " [" << error << ']' << std::endl;
```

**Result:** prints `1 []`, and no file exists. `write_file_g` skips the write when the file does not
open and returns success (`gd_file.cpp:65`). It does not check the write either, so a full disk is
also reported as success.

```cpp files
gd::file::write_file_g("secret.txt", "important");
std::filesystem::permissions("secret.txt", std::filesystem::perms::none);
std::string text;
const auto [read, error] = gd::file::read_file_g("secret.txt", text);
std::cout << read << ' ' << text.size() << ' ' << int(text[0]) << std::endl;
std::filesystem::permissions("secret.txt", std::filesystem::perms::owner_all);
```

**Result:** prints `1 9 0` for a user who is not root: success, and nine NUL bytes instead of the
content (`gd_file.cpp:54`).

### FIL-2: `delete_file_g` reports the wrong error

```cpp files
std::filesystem::create_directories("full/inner");
std::cout << gd::file::delete_file_g("full").second << std::endl;
```

**Result:** prints `Unknown error: -1` instead of `Directory not empty`. It passes the return value of
`remove` to `strerror` instead of `errno` (`gd_file.cpp:90`).

### FIL-3: `file_absolute_g` leaves the result unset for absolute paths

```cpp files
std::string path = "old";
const bool ok = gd::file::file_absolute_g("/tmp/a", path).first;
std::cout << ok << ' ' << path << std::endl;
```

**Result:** prints `1 old`. The output is written only for relative paths (`gd_file.cpp:543`). The
comment also promises a normalized path with symbolic links resolved, but `a/../b` keeps its `..`.

### FIL-4: The extension filter returns files with short names

```cpp files
std::filesystem::create_directories("list");
for(auto name : {"a", "ab", "data.txt", "data.json"}) std::ofstream("list/"s + name);
for(const auto& file : gd::file::list_files_g("list", {{"extension", ".json"}})) std::cout << file << ' ';
std::cout << std::endl;
```

**Result:** prints `a` and `ab` in addition to `data.json`. A name that is shorter than the extension
counts as a match (`gd_file.cpp:501`).

### FIL-5: `path::add` builds wrong paths

```cpp files
gd::file::path path;
path.add("app");
std::cout << path.string() << std::endl;
```

**Result:** prints `/app` instead of `app`, and ASan reports a read before the start of the string:
the check for a separator looks at the last character of an empty path (`gd_file.cpp:818`). Adding
`/app` to `/var/log/` gives `/var/log//app`.

### FIL-6: `get_known_folder_wpath_g` always fails outside Windows

```cpp files
std::cout << gd::file::get_known_folder_path_g("documents").first
          << gd::file::get_known_folder_wpath_g("documents").first << std::endl;
```

**Result:** prints `10`, and a debug build stops at an assertion. The wide version reads `HOME`, does
nothing with it, and falls through to the error case (`gd_file.cpp:255`).

### FIL-7: Log backups get wrong names and numbers

```cpp files
using history = gd::file::rotate::backup_history;
gd::file::write_file_g("app.log", "line");
for(auto name : {"server.log", "application-server.log"})
   std::cout << history::file_backup_log_s("app.log", name, 1).second << std::endl;
std::cout << history::find_max_index({{"", "app2026000001.log"}}) << std::endl;
```

**Result:** prints `server000001.log`, `application-server.log000001.txt`, and `2026000001`.

**Cause:** the search for the extension starts at most 12 characters into the name
(`gd_file_rotate.cpp:361`), so a longer name keeps its extension in the middle and gets `.txt`. The
number of a backup is every digit before the extension (`gd_file_rotate.cpp:291`), so a name that ends
in a digit, such as a year, changes the number.

### FIL-8: Stashing a log ignores errors and aborts the second time

```cpp files
using history = gd::file::rotate::backup_history;
std::cout << history::file_stash_log_s("history.txt", "missing.log", "backup.log", 3).first << std::endl;
gd::file::write_file_g("app.log", "line");
history::file_stash_log_s("history.txt", "app.log", "backup.log", 3);
history::file_stash_log_s("history.txt", "app.log", "backup.log", 3);
```

**Result:** the first call prints `1`, although the log file does not exist. The last call stops at an
assertion in debug builds. It wants to back up the history file first, and that function is empty
except with Visual C++ (`gd_file_rotate.cpp:213`). A release build continues without the backup.

## Archive and repository

The examples in this section also need `#include "io/gd_io_archive_stream.h"`,
`"io/gd_io_repository_stream.h"`, and `<filesystem>`. They create files in the current folder.

### ARC-1: Reading past the end of an archive gives an uninitialized size

```cpp io
using gd::io::stream::archive;
{
   archive out("a.bin", gd::io::tag_io_write{});
   out << std::string("only one");
}
archive in("a.bin", gd::io::tag_io_read{});
std::string first, second;
in.read(first);
in.read(second);
std::cout << second.size() << std::endl;
```

**Result:** prints an arbitrary number. Here it is `8`, left over from the first read; in other
programs it was `6874506244`, which allocates 7 GB. The size is declared without a value, the read
fails, and the string is resized anyway (`io/gd_io_archive_stream.cpp:9`). `read_block32` and `read_block64` do the same.

### ARC-2: An archive stores pointers for vectors and no length for literals

```cpp io
using gd::io::stream::archive;
{
   archive out("a.bin", gd::io::tag_io_write{});
   out << std::vector<int>{1, 2, 3};
}
std::cout << std::filesystem::file_size("a.bin") << std::endl;
archive in("a.bin", gd::io::tag_io_read{});
std::vector<int> values;
in >> values;
for(int value : values) std::cout << value << ' ';
```

**Result:** the file has 24 bytes, the three pointers inside `std::vector`. ASan reports a
heap-use-after-free when the values are read back, and other builds crash when the vector is
destroyed. The operators copy any type byte by byte without requiring that it is trivially copyable
(`io/gd_io_archive_stream.h:192`, `213`).

```cpp io
using gd::io::stream::archive;
{
   archive out("a.bin", gd::io::tag_io_write{});
   out << "abc";
}
std::cout << std::filesystem::file_size("a.bin") << std::endl;
```

**Result:** prints `4`. A literal is written as a `char[4]` without its length, so reading it into a
`std::string` takes the characters as the length.

### ARC-3: Reading a repository file into a buffer returns the wrong bytes

```cpp io
gd::io::stream::repository files(10);
files.create("a.repo");
files.add("hello.txt", "Hello", 5);
char buffer[6] = {};
std::cout << files.read("hello.txt", buffer, 5, nullptr).first << (buffer == "Hello"sv);
std::string text;
files.read("hello.txt", text);
std::cout << (text == "Hello") << std::endl;
```

**Result:** prints `101`: success, but the buffer holds bytes from the file header. The stored offset
is relative to the start of the content, and this overload uses it as a position in the file
(`io/gd_io_repository_stream.cpp:365`). The overload for `std::string` is right.

### ARC-4: A removed repository file can still be found and read

```cpp io
gd::io::stream::repository files(10);
files.create("a.repo");
files.add("hello.txt", "Hello", 5);
files.remove("hello.txt");
std::string text;
std::cout << files.exists("hello.txt") << files.list().size() << files.read("hello.txt", text).first
          << std::endl;
```

**Result:** prints `111`. `remove` sets a deleted flag, but lookups test only the valid flag, which
stays set (`io/gd_io_repository_stream.h:180`, `185`). The file disappears first when
`remove_entry_from_file` runs.

### ARC-5: A repository returns wrong content after `expand` or without `flush`

```cpp io
gd::io::stream::repository files(1);
files.create("a.repo");
files.expand(20, 65536);
files.add("one", "11111", 5);
files.flush();
std::string text;
const bool ok = files.read("one", text).first;
std::cout << ok << (text == "11111") << std::endl;
```

```cpp io
{
   gd::io::stream::repository files(10);
   files.create("a.repo");
   files.add("lost", "00000", 5);
}                                  // closed without flush
gd::io::stream::repository files("a.repo");
files.open();
files.add("one", "11111", 5);
std::string text;
files.read("one", text);
std::cout << text << std::endl;
```

**Result:** the first program prints `10`: the read succeeds with the wrong content. The second prints
`00000`, the content of the file that was lost. Debug builds stop at an assertion in both.

**Cause:** `add` writes at the end of the file but records the position that follows from the list of
entries (`io/gd_io_repository_stream.cpp:146` to `159`). The two differ when an empty repository has
been expanded, or when content was written without its entry.

### ARC-6: Assigning a repository leaks its open file

```cpp io
std::FILE* handles[2];
{
   gd::io::stream::repository files(1), other(1);
   files.create("a.repo");
   other.create("b.repo");
   handles[0] = files.m_pFile;
   files = std::move(other);
   handles[1] = files.m_pFile;
}
std::cout << (handles[0] != handles[1]) << (fcntl(fileno(handles[0]), F_GETFD) != -1) << std::endl;
```

**Result:** prints `11`: the first file is still open after both repositories are gone. Assignment
replaces the file pointer without closing it (`io/gd_io_repository_stream.h:212`). The example also
needs `<fcntl.h>`.

## SQL queries

The examples in this section also need `#include "gd_sql_query_builder.h"`. They call `prepare`
before `sql_get`, because the builder does not record which parts it adds: without it, the example at
the top of `gd_sql_query_builder.h` stops at an assertion in debug builds, and release builds leave
out `ORDER BY` and `RETURNING`.

### SQL-1: Copying a query loses its dialect, limit, and `DISTINCT`

```cpp query
using namespace gd::sql;
query original(eSqlDialectSqlServer, 0);
original.table_add("users");
original.field_add("name");
original.limit(5);
original.distinct(true);
const query copy = original;
std::cout << original.sql_get(eSqlSelect) << "\n\n" << copy.sql_get(eSqlSelect) << std::endl;
```

**Result:** the copy selects every row:

```text
SELECT DISTINCT name
FROM [users]
OFFSET 0 ROWS FETCH NEXT 5 ROWS ONLY

SELECT name
FROM "users"
```

**Cause:** `common_construct` copies neither the dialect, the attributes, nor the list of added parts
(`gd_sql_query.cpp:64`, `73`). The dialect of the copy is uninitialized, and so are the dialect and
format options of a query created with `query()` (`gd_sql_query.h:377`).

### SQL-2: `IS NULL` conditions produce invalid SQL

```cpp query
using namespace gd::sql;
query select(eSqlDialectSqlite, 0);
select << table_g("users") << field_g("name").select() << condition_g("email").is_null();
select.prepare();
std::cout << select.sql_get(eSqlSelect) << std::endl;
```

**Result:** the condition is `WHERE email IS NULL  ()`, which is a syntax error. `IS NOT NULL` is the
same. The code that adds a subquery for `EXISTS` also runs for these operators
(`gd_sql_query.cpp:1203`).

### SQL-3: `or_`, `not_`, and `in` are ignored

```cpp query
using namespace gd::sql;
query select(eSqlDialectSqlite, 0);
select << table_g("users") << field_g("name").select()
       << condition_g("age").value(18).lt() << condition_g("admin").value(1).eq().or_();
select.prepare();
std::cout << select.sql_get(eSqlSelect) << std::endl;
```

**Result:** the condition is `WHERE age < 18 AND admin = 1`. The builder stores `or_`, `and_`, and
`not_` in a `logical` argument that nothing reads, so `OR` becomes `AND` and `NOT` disappears.

```cpp query
using namespace gd::sql;
query select(eSqlDialectSqlite, 0);
select << table_g("users") << field_g("name").select() << condition_g("id").value(1).in();
select.prepare();
std::cout << select.sql_get(eSqlSelect) << std::endl;
```

**Result:** the condition is `WHERE id IN ` with no list. The case for `IN` is empty
(`gd_sql_query.cpp:1209`).

### SQL-4: Combining queries and ordering by a field crash

```cpp query
using namespace gd::sql;
query select(eSqlDialectSqlite, 0), more(eSqlDialectSqlite, 0);
select.table_add("users");
select.field_add("name");
more.table_add("users");
more.field_add("email");
select += more;
```

```cpp query
gd::sql::query select(gd::sql::eSqlDialectSqlite, 0);
select.table_add("users");
select.field_add("name");
select.field_add_as_orderby("name");
```

**Result:** both crash with a null pointer in ASan and release builds and stop at an assertion in
debug builds. The comment of `add_s` has an example like the
first one.

**Cause:** both look up the table with key 0 (`gd_sql_query.cpp:2786`, `gd_sql_query.h:477`), but keys
start at 1. `condition_add` with a list has the same defect. A table whose parent does not exist also
crashes when the query is generated (`gd_sql_query.cpp:804`).

### SQL-5: `asc`, `orderby`, and `returning` give wrong SQL

```cpp query
using namespace gd::sql;
auto print = [](auto&& order) {
   query select(eSqlDialectSqlite, 0);
   select << table_g("users") << field_g("name").select() << std::move(order);
   select.prepare();
   std::cout << select.sql_get(eSqlSelect) << "\n\n";
};
print(field_g("age").asc());
print(field_g("age").orderby().asc());
query insert(eSqlDialectSqlite, 0);
insert << table_g("users") << field_g("name").value("Ann").insert() << field_g("id").returning();
insert.prepare();
std::cout << insert.sql_get(eSqlInsert) << std::endl;
```

**Result:**

```text
SELECT name, age
FROM "users"

SELECT name
FROM "users"
ORDER BY  1 ASC

INSERT INTO "users" ("name")
VALUES( 'Ann')"id"
```

- `asc()` does not mark the field for `ORDER BY`, although `desc()` does
  (`gd_sql_query_builder.h:647`), so the rows are not sorted.
- `ORDER BY 1` sorts by `name`, not by `age`. The number is the last selected field, and `age` is not
  selected (`gd_sql_query.cpp:1474`, `1490`).
- The keyword `RETURNING` is missing (`gd_sql_query.cpp:1714`). `set_returning("id")` has no effect
  at all unless a returning field was also added.

### SQL-6: `UPDATE` on a table with an alias omits the table

```cpp query
using namespace gd::sql;
query update(eSqlDialectSqlite, 0);
update << table_g("users").as("u") << field_g("name").value("Ann").update()
       << condition_g("id").value(1).eq();
update.prepare();
std::cout << update.sql_get(eSqlUpdate) << std::endl;
```

**Result:** prints `UPDATE u`, `SET u.name = 'Ann'`, and `WHERE "u".id = 1`. The name `users` is
missing, so the database looks for a table called `u` (`gd_sql_query.cpp:1280`).

### SQL-7: Values are formatted wrongly for SQL

```cpp query
gd::variant_view text("Ann");
std::cout << gd::sql::query::value_get_s(text).second << std::endl;
```

**Result:** prints `''Ann''`, which is not a valid SQL string. The function adds quotes around text
that `append_g` has already quoted (`gd_sql_query.cpp:2554`).

```cpp query
using namespace gd::sql;
query insert(eSqlDialectSqlite, 0);
insert << table_g("users") << field_g("age").value(42).insert();
std::string sql;
insert.sql_format("UPDATE users SET age = {age}", sql);
std::cout << (sql == "UPDATE users SET age = 42") << std::endl;
gd::argument::arguments values;
values.append("users.city", "Oslo");
std::cout << insert.sql_format("city = {users.city}", &values) << std::endl;
```

**Result:** a debug build stops at an assertion, and ASan reports an invalid read. A release build
prints `0` and `city = ''`.

- `field_get_value` returns every value as text without converting it, so the number 42 becomes an
  invalid `string_view` (`gd_sql_query.cpp:530`).
- The test for a missing field is inverted for names with a table, so the arguments are never searched
  (`gd_sql_query.cpp:2222`).

## COM server

The examples in this section also need `#include "com/gd_com_server.h"`.

### COM-1: Adding two arguments with the same priority writes past the end

```cpp com
gd::com::server::router::command command;
gd::argument::arguments values;
values.append("a", 1);
command.add_command("key", "run", &values);
command.add_arguments("stack", &values);
```

**Result:** ASan reports a heap-buffer-overflow, and release builds crash. The code inserts at
`it.base() + 1`, one position after the end when the last argument has the same or a lower priority
(`com/gd_com_server.cpp:95`). `it.base()` is already the position after the match.

### COM-2: Selected values and commands point to destroyed copies

```cpp com
gd::com::server::router::command command;
gd::argument::arguments values;
values.append("name", "a value that is stored on the heap"sv);
command.add_command("key", "run", &values);
command.append(gd::com::server::ePriorityStack, values);
const gd::variant_view value = command.query_select("name");
std::cout << value.as_string() << std::endl;
```

```cpp com
gd::com::server::router::command command;
gd::argument::arguments values;
command.add_command("key", "run", &values);
void* found = nullptr;
command.get_command("key"sv, &found);
std::cout << (found == static_cast<void*>(&command[0])) << std::endl;
```

**Result:** ASan reports a heap-use-after-free in the first program, and a release build prints blanks.
The second prints `0`.

**Cause:** the loops use `for( auto it : … )`, which copies each element, and return a view or a
pointer into the copy (`com/gd_com_server.cpp:755`, `777`, `857`, `903`).

## Console

The examples in this section also need `#include "console/gd_console_print.h"` and
`"console/gd_console_style.h"`.

### CON-1: Rendering many colors overflows the row buffer

```cpp console
gd::console::device screen(1, 80);
screen.create();
for(unsigned column = 0; column < 80; column++) screen.print(0, column, 'x', 100 + column % 2);
std::string text;
screen.render(text);
```

**Result:** ASan reports a heap-buffer-overflow write. The buffer for one row has 10 bytes per column,
but a color code with three digits and its character take 12 (`console/gd_console_print.h:374`,
`console/gd_console_print.cpp:203`).

### CON-2: Colors spread to text without a color

```cpp console
gd::console::device screen(1, 2);
screen.create();
screen.print(0, 0, 'a', 200);
screen.print(0, 1, 'b');
std::string text;
screen.render(text);
for(char c : text) std::cout << (c == '\033' ? "ESC"s : std::string(1, c));
```

**Result:** prints `ESC[0mESC[38;5;200mab`. The `b` has no color but gets the color of the `a`, and so
does everything the program prints afterwards. `render` never writes a reset
(`console/gd_console_print.cpp:198`).

### CON-3: Copying a console device leaks its buffers

```cpp console
gd::console::device screen(2, 2), other(2, 2);
screen.create();
other.create();
const auto* before = screen.m_puDrawBuffer;
screen = other;
std::cout << (before != screen.m_puDrawBuffer) << std::endl;
screen.print(0, 0, 'x');
screen = screen;
std::cout << (screen.at(0, 0) == 'x') << std::endl;
```

**Result:** prints `1` and `0`. Assignment allocates new buffers without freeing the old ones, about
21 KB for a device of 100 × 100. Assigning a device to itself replaces its content with uninitialized
memory (`console/gd_console_print.h:174`).

### CON-4: Lines are drawn and moved wrongly

```cpp console
gd::console::device screen(4, 4);
screen.create();
gd::console::draw::line(3, 0, 0, 3).print(&screen, '*');   // from bottom left to top right
for(unsigned row = 0; row < 4; row++) {
   for(unsigned column = 0; column < 4; column++) std::cout << (screen.at(row, column) == '*' ? '*' : '.');
   std::cout << std::endl;
}
gd::console::draw::line line(0, 5, 0, 9);
line.move_right();
std::cout << line.c1() << '-' << line.c2() << std::endl;
```

**Result:** the line goes from top left to bottom right instead:

```text
*...
.*..
..*.
....
7-9
```

- `print` sorts the rows and the columns separately, which turns a rising line into a falling one
  (`console/gd_console_print.cpp:384`, `425`).
- After `move_right`, the columns should be `6-10`. `move_right` and `move_left` change the first
  column twice and the second never (`console/gd_console_print.h:533`).

### CON-5: Text that ends in the last cell stops debug builds

```cpp console
gd::console::device screen(2, 5);
screen.create();
screen.print(1, 0, "hello");
```

**Result:** an assertion failure in debug builds. The text fits, but the check requires one more free
cell (`console/gd_console_print.h:359`).

### CON-6: `color_g` returns the wrong color for `blue3`

```cpp console
using namespace gd::console;
std::cout << int(color_g("blue3")) << ' ' << int(enumColor::eColorBlue3) << std::endl;
std::cout << int(color_g("blue1")) << int(color_g("aquamarine3")) << int(color_g("cadetblue")) << std::endl;
```

**Result:** prints `21 19` and `000`. `blue3` is listed twice, first with the value of `blue1`, and
`aquamarine1` is listed twice in the same way (`console/gd_console_style.h:263` to `267`). Names that are
missing from the list give 0 instead of an error.

## Command line

The examples in this section also need `#include "gd_cli_options.h"`. With Clang and GCC, the source
file must first be corrected as described in
[PLT-1](#plt-1-gd_cli_optionscpp-does-not-compile).

### CLI-1: Starting a program without arguments stops debug builds

```cpp cli
gd::cli::options options;
options.add({"verbose", 'v', "Print more"});
const char* arguments[] = {"program"};
std::cout << options.parse(1, arguments).first << std::endl;
```

**Result:** an assertion failure in debug builds, which require at least one argument
(`gd_cli_options.cpp:135`). Release builds print `1`.

### CLI-2: Dense documentation crashes for long command names

```cpp cli
gd::cli::options options("a-command-with-a-long-name");
std::string text;
options.print_documentation(text, gd::cli::options::tag_documentation_dense{});
```

**Result:** a crash in every build. The name is padded to 25 characters with `25 - length`, which wraps
around for names longer than 22 characters (`gd_cli_options.cpp:955`).

### CLI-3: Copying options loses aliases, and flags that are off are written as on

```cpp cli
gd::cli::options options;
options.alias_add("ls", gd::argument::arguments());
const gd::cli::options copy = options;
std::cout << options.alias_size() << copy.alias_size() << std::endl;
gd::argument::arguments values;
values.append("verbose", false);
std::cout << gd::cli::options::to_string_s(values) << std::endl;
```

**Result:** prints `10` and `-verbose`.

- `common_construct` leaves out the aliases (`gd_cli_options.h:232`).
- `to_string_s` tests whether a value is a boolean, not whether it is true. The comment at that line
  says that only true flags are added (`gd_cli_options.cpp:1226`).

## Build, platform, and logging

### PLT-1: `gd_cli_options.cpp` does not compile

```bash
clang++ -std=c++20 -fsyntax-only -Iexternal/gd/source external/gd/source/gd_cli_options.cpp
```

**Result:** Apple Clang 21 and GCC 16 report that the definitions of `sub_exists`,
`sub_is_active`, and `sub_find` match no declaration (`gd_cli_options.cpp:1103`, `1113`,
`1155`). The header declares them with `std::string_view` and the source defines them with
`const std::string_view&`.

### PLT-2: `gd_com.h` depends on names it does not include

```bash
g++-16 -std=c++20 -fsyntax-only external/gd/source/gd_com.h
```

**Result:** GCC 16 reports that `function` in namespace `std` does not name a template type.
The header uses `std::function` without `<functional>` (`gd_com.h:115`). It also uses an
unqualified `nullptr_t` (`:110`), which breaks the SQLite wrapper with Clang 18 and
libstdc++ 13 on Ubuntu 24.04.

### PLT-3: The logger is not thread-safe

```cpp logger
auto* logger = gd::log::get_s();
auto change = [logger] {
   for(int i = 0; i < 1000; i++) logger->set_severity(gd::log::eSeverityError);
};
std::thread first(change), second(change);
first.join();
second.join();
```

**Result:** TSan reports a data race. The example also needs `#include "gd_log_logger.h"`.

- `gd::log::get_s()` returns `logger<0>`, whose `bThread` parameter defaults to `false`, so it
  never locks.
- With `bThread = true`, only `print` and `print_always` lock (`gd_log_logger.h:1321`,
  `1343`). `append`, `clear`, `set_severity`, and `error_pop` do not.
- `printer_get_mutex_g()` is defined and never called (`gd_log_logger_printer.cpp:54`), and
  the file printer has `TODO: lock this` comments (`:496`, `:520`).
- Timestamps use `localtime`, which returns a pointer to shared static storage
  (`gd_log_logger.cpp:771`, `785`; `gd_file_rotate.cpp:431-490`).

### PLT-4: Reading the console buffer is not implemented on POSIX

The function asserts in debug builds and returns `{ false, "" }`, with no error text, in
release builds (`console/gd_console_console.cpp:570`).

### PLT-5: Input checks disappear in release builds

GD checks most public inputs, such as row and column numbers, types, name lengths, and parser
states, with `assert` only. With `NDEBUG` the same calls continue with invalid indexes. DB-6,
VAL-7, ARG-6, and TAB-4 are examples:

```cpp
auto table = ints({1});
std::cout << table.cell_get_variant_view(1000000, 0u).as_string() << std::endl;
```

**Result:** an assertion failure in debug builds; ASan reports an invalid read.

### PLT-6: Flushing L2 has no effect on Apple Silicon

The entries for `gd::benchmark` need `#include "gd_benchmark.h"`, C++23, and the workaround in
PLT-7 on macOS.

```cpp benchmark
std::cout << gd::benchmark::flusher::cache_size_s(2) << std::endl;
```

```bash
sysctl hw.perflevel0.l2cachesize
```

**Result:** on an Apple M3 Max, GD prints 4194304 (4 MiB), but the L2 cache of the performance
cores is 16777216 bytes (16 MiB). `flush_settings::l2_s()` therefore walks 8.1 MiB, which fits in
L2 and evicts nothing. A "cold" benchmark then measures warm data. Median time per dependent
load over 4 MiB:

| Preparation | ns per load |
|---|---:|
| Warm, no flusher | 7.4 |
| `l2_s()` | 7.4 |
| `l2_s()` with `m_uL1Size` and `m_uL2Size` set to the real sizes | 22 |
| `all_s()` | 32 |

**Cause:** `cache_size_s` reads `hw.l1dcachesize` and `hw.l2cachesize`, which describe the
efficiency cores (`gd_benchmark.cpp:140`). The comment above that line names the correct key,
`hw.perflevel0.l2cachesize`. `all_s()` works because the L3 fallback adds 32 MiB.

### PLT-7: `gd_benchmark.cpp` does not compile on macOS

```bash
clang++ -std=c++23 -fsyntax-only -Iexternal/gd/source external/gd/source/gd_benchmark.cpp
```

**Result:** `call to member function 'append' is ambiguous` (`gd_benchmark.cpp:45`, `58`). On
macOS, `size_t` is `unsigned long` and `uint64_t` is `unsigned long long`, so no
`arguments::append` overload matches exactly. Casting the argument to `uint64_t` fixes it.

### PLT-8: The cache flusher accepts invalid settings

```cpp benchmark
auto settings = gd::benchmark::flush_settings::partial_s(
   gd::benchmark::enumCacheLevel::l3, std::numeric_limits<double>::quiet_NaN());
gd::benchmark::flusher(settings).flush();
```

**Result:** with `-fsanitize=float-cast-overflow`, UBSan reports that NaN is outside the range of
`unsigned long` (`gd_benchmark.cpp:219`). Negative fractions reach the same conversion.

An empty range is also not ignored on x86 and ARM64 Linux. `flush_range_s(p, 0)` flushes the line
that contains `p` when `p` is not aligned to 64 bytes (`gd_benchmark.cpp:183`, `192`), and it
crashes if that memory is not mapped. The
[flusher review](../../benches/index_sort/CACHE_FLUSH_REVIEW.md) has a reproducer; on an Intel
Core Ultra 5 225H it ends with SIGSEGV.

### LOG-1: `message::printf` prints garbage on x86-64

The LOG examples also need `#include "gd_log_logger.h"` and `"gd_log_logger_printer.h"`.

```cpp logger
gd::log::message message(gd::log::eSeverityError);
message.printf("%s-%d-%s", "one", 2, "three");
std::cout << message.get_text() << std::endl;
```

**Result:** built for x86-64 macOS, the text is different in every run, for example
`(-40375560-`. ARM64 macOS prints `one-2-three`.

**Cause:** the same `va_list` is used twice, first to measure the text and then to write it
(`gd_log_logger.cpp:821`, `830`). On x86-64 the first call consumes the arguments. The second needs a
copy made with `va_copy`.

### LOG-2: Severity filters for lists and printers work backwards

```cpp logger
using namespace gd::log;
struct printer : i_printer {
   bool print(const message& text) override { std::cout << text.get_text() << ' '; return true; }
};
logger<1> log;
log.append(std::make_unique<printer>());
log.set_severity(eSeverityWarning);
log.print({message(eSeverityError, "error")});
log.print({message(eSeverityDebug, "debug")});
std::cout << std::endl;
log.set_severity(eSeverityVerbose);
log.get(0)->set_severity(eSeverityError);
for(auto [severity, name] : {std::pair{eSeverityFatal, "fatal"}, {eSeverityError, "error"}, {eSeverityDebug, "debug"}})
   log.print(message(severity, name));
std::cout << std::endl;
```

**Result:** prints `debug` and then `error debug`. A logger set to warnings drops the error and prints
the debug message when they are sent as a list. A printer set to errors drops the fatal message and
prints the debug message.

**Cause:** both ask whether the filter passes the message's severity instead of the other way around
(`gd_log_logger.h:1363`, `1457`). `print` with a single message has the right order
(`gd_log_logger.h:1316`).

### LOG-3: Log messages read past the end of a `string_view`

```cpp logger
gd::log::message message(gd::log::eSeverityError);
message.append("one two three"sv.substr(0, 3));
std::cout << message.get_text() << std::endl;
```

**Result:** prints `one two three`. `append` and `set_text` pass only the pointer on
(`gd_log_logger.cpp:184`, `213`).

```cpp logger
gd::log::logger<2> log;
log.tag_add("other");
const exact text("#tag\0"sv);
(void)log.tag_exists(text.data.get());
```

**Result:** ASan reports a heap-buffer-overflow read. When a message ends with a tag, the search steps
over its terminator and continues (`gd_log_logger.h:1528`).

### LOG-4: Streaming a non-ASCII character into a message encodes it twice

```cpp logger
gd::log::message streamed(gd::log::eSeverityError), appended(gd::log::eSeverityError);
streamed << "\xE5";          // å in Latin-1
appended.append("\xE5"sv);
for(const auto* message : {&streamed, &appended}) {
   for(const char* c = message->get_text(); *c != '\0'; c++) std::printf("%02x ", *c & 0xFF);
   std::puts("");
}
std::fflush(stdout);
```

**Result:** prints `c3 83 c2 a5` and then `c3 a5`. The message with `<<` shows `Ã¥` instead of `å`.
The operator converts the text to UTF-8 and then calls `append`, which converts it again
(`gd_log_logger.h:880`). ASan also reports a global-buffer-overflow read, because the operator first
measures the Latin-1 text as if it were UTF-8 (`gd_log_logger.h:867`).

### LOG-5: Copying a file printer closes the file of the original

```cpp logger
using namespace gd::log;
printer_file original(std::string_view("log.txt"));
std::cout << original.print(message(eSeverityError, "one"));
{ printer_file copy(original); }
std::cout << original.print(message(eSeverityError, "two")) << std::endl;
```

**Result:** prints `10`, and a debug build stops at an assertion. The copy has the same file handle and
closes it (`gd_log_logger_printer.h:295`). If the program opens another file in between, the log text
goes to that file.

### LOG-6: `ascii::keep` drops the digits 5 and 6

```cpp logger
gd::log::ascii text(std::string("1 2 3 4 5 6 7 8 9 0"));
std::cout << text.keep(gd::log::ascii::eGroupDigit).get_string() << std::endl;
```

**Result:** prints `12347890`. The character table has 0 for `5` and `6` (`gd_log_logger.cpp:117`). The
input is the example from the comment of the function.

## Limits that are not bugs

These properties shaped the Rust design but are not defects.

- **Tables store rows, not columns.** A value is at `data + row * row_size`
  (`gd_table_column-buffer.h`). Reading whole rows is cache-friendly; scanning one column
  steps over the full row width. Rust stores typed column vectors.
- **Name lookup is linear.** Finding a column by name costs `O(c)` for `c` columns, and
  finding an argument costs `O(n)` for `n` entries. Rust builds a map when a schema is
  finalized and offers an optional `ArgumentIndex`.
- **Default sorts are quadratic.** Selection and bubble sort need `O(r²)` comparisons and
  move whole rows. `tag_sort_index` avoids that except in
  [TAB-7](#tab-7-tag_sort_index-takes-quadratic-time-on-nearly-sorted-data).
- **Expression variables are searched linearly.** Rhai's scope, which gd-rs uses, has the same
  worst case.
- **Parallel implementations.** GD has three table classes, four argument containers
  (`arguments`, `shared::arguments`, `args`, `args_view`), and several UTF-8 and escaping
  helpers. Several defects above exist in one copy and are fixed in another.
- **Types are numbers with flags.** Group, width, and ownership are encoded in one integer, so
  inconsistent combinations can be represented. `variant` and `variant_view` also rely on
  having the same memory layout.
- **C++23 parts need a compiler with full C++23 support.** GCC 13 supports C++23 only
  experimentally: it has no `<print>` header, which `gd_benchmark.h` includes, and it defines
  `__cplusplus` as `202100L`, below the value that enables `table[row, column]`.
- **Tables need external synchronization.** Conflicting access to one table must be
  synchronized by the application, as for standard containers.
