# Unprotected state in `table_column_buffer`

These reproducers belong to the discussion in
[SweClockers post 21337057](https://www.sweclockers.com/forum/post/21337057). The post
claims three things about GD's tables:

- They have no state that changes their logic.
- Their configuration is fixed up front and can't change while running.
- Raw data such as row counts does not affect the logic.

Each case below uses only public `table_column_buffer` members, as any caller could.
Every case is a memory error, and none of them trips a GD `assert`.

The cases run against GD [`99f5ec6`](https://github.com/codemopper/gd/tree/99f5ec6).
`external/gd` is unchanged.

```sh
cd benches/table_state/cpp
cmake --preset asan && cmake --build --preset asan          # AddressSanitizer, asserts enabled (-O1 -g)
cmake --preset release && cmake --build --preset release    # -O3 -DNDEBUG
../../../target/table-state/asan/gd_table_state_repro       # all cases, each in a child process
../../../target/table-state/asan/gd_table_state_repro row-pointer-after-grow   # one case
../../../target/table-state/release/gd_table_state_repro
```

[`table_state_repro.cpp`](cpp/table_state_repro.cpp) also asserts at compile time that
`row_get()`, a `const` member function, returns a mutable `uint8_t*`. A `const` table can
therefore be written through it.

## Results

Measured on an Apple M3 Max, macOS 27.2.1, Apple clang 21.0.0.

| Case | Public calls | AddressSanitizer (asserts on) | Release (`-O3 -DNDEBUG`) |
|---|---|---|---|
| `flags-after-prepare-write` | `set_flags(Null64)` on a `Null32` table after `prepare()`, then `row_add_one()` | heap-buffer-overflow, WRITE of size 8 in `row_set_null` ([h:1605](https://github.com/codemopper/gd/blob/99f5ec6/source/gd_table_column-buffer.h#L1605)) | Finishes silently |
| `flags-after-prepare-grow` | Same flag change, then a `row_add_one()` that grows the table | heap-buffer-overflow, READ of size 80 in `row_reserve_add` ([cpp:1932](https://github.com/codemopper/gd/blob/99f5ec6/source/gd_table_column-buffer.cpp#L1932)) | Finishes silently |
| `reserved-count-overflow` | `set_reserved_row_count(20)` on a 10-row buffer, `row_add(11)`, `cell_set(10, …)` | heap-buffer-overflow, WRITE of size 8 in `cell_set` | Finishes silently and writes past the buffer |
| `row-pointer-after-grow` | `row_get(0)` on a `const&`, then `row_add(20)` | heap-use-after-free; freed by `row_reserve_add` ([cpp:1941](https://github.com/codemopper/gd/blob/99f5ec6/source/gd_table_column-buffer.cpp#L1941)) | Reads `4` where the table holds `7` |
| `column-pointer-after-add` | `column_get(0, tag_pointer)`, then 63 more `column_add` | heap-use-after-free; freed by `std::vector` growth in `column_add` | Reads ctype `131121` where the table holds `527112` |

## Why each case fails

- **Flags after `prepare()`.** `prepare()` stores the metadata stride in
  `m_uRowMetaSize` ([cpp:1304](https://github.com/codemopper/gd/blob/99f5ec6/source/gd_table_column-buffer.cpp#L1304)).
  `size_row_meta()` and the null and state helpers read the *current* flags instead.
  `set_flags()` is public and `noexcept`, and it doesn't check whether the table is
  prepared ([h:598](https://github.com/codemopper/gd/blob/99f5ec6/source/gd_table_column-buffer.h#L598)).
  After the change, `row_set_null()` writes 8 bytes at a 4-byte stride.
  `row_reserve_add()` copies `8 × reserved` bytes out of a `4 × reserved` block.
- **Reserved count.** `set_reserved_row_count()` asserts only that the new value covers the
  row count ([h:613](https://github.com/codemopper/gd/blob/99f5ec6/source/gd_table_column-buffer.h#L613)).
  It doesn't check the allocation. `row_add()` trusts the value and skips reallocation.
- **Row pointer.** `row_get()` returns a pointer into `m_puData` ([h:794](https://github.com/codemopper/gd/blob/99f5ec6/source/gd_table_column-buffer.h#L794)).
  Whether `row_add()` reallocates depends on the row count versus the reserved count.
  When it does reallocate, the old buffer is deleted.
- **Column pointer.** `column_get(i, tag_pointer)` returns a pointer into
  `std::vector<column>` ([h:767](https://github.com/codemopper/gd/blob/99f5ec6/source/gd_table_column-buffer.h#L767)).
  `column_add` then `push_back`s into the same vector ([h:655](https://github.com/codemopper/gd/blob/99f5ec6/source/gd_table_column-buffer.h#L655)).

## Notes

- `flags-after-prepare-write` reserves 9 rows instead of the default 10. With 10 rows, the
  same overflow happens, but the 8-byte write starts at an address that is 4 mod 8. ASan
  checks the shadow of one 8-byte access by its first granule, so it misses an unaligned
  access that crosses into the redzone. With 9 rows the access is aligned and ASan
  reports it.
- These cases do not cover the data race in the in-place key sort
  ([cpp:4252](https://github.com/codemopper/gd/blob/99f5ec6/source/gd_table_column-buffer.cpp#L4252)),
  which would need a ThreadSanitizer build with a concurrent reader.
