// Reproducers for table_column_buffer state that the class does not protect (GD 99f5ec6).
// Written for the discussion in https://www.sweclockers.com/forum/post/21337057.
//
// Each case runs in a child process, so a crash or sanitizer report ends that case only.
// Build with the `asan` preset to get AddressSanitizer reports (asserts stay enabled), or
// with the `release` preset to see what a normal -O3 -DNDEBUG build does.
// See ../README.md for what each case shows and the measured output.
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <string>
#include <string_view>
#include <type_traits>
#include <utility>

#include <sys/wait.h>
#include <unistd.h>

#include "gd_table_column-buffer.h"

using gd::table::dto::table;

// row_get() is a const member function, yet it returns a mutable pointer into the row
// buffer: a const table can be written through it.
static_assert(std::is_same_v<decltype(std::declval<const table&>().row_get(0)), uint8_t*>,
              "row_get() on a const table returns uint8_t*");

namespace {

void print_table(const table& table_)
{
   std::printf("  rows %llu, reserved %llu, flags 0x%x, meta bytes per row (live) %u\n",
               (unsigned long long)table_.get_row_count(),
               (unsigned long long)table_.get_reserved_row_count(), table_.get_flags(),
               table_.size_row_meta());
}

/// set_flags() after prepare(), then fill the last reserved row.
/// prepare() fixed the metadata stride at 4 bytes per row (Null32). After the switch to
/// Null64, row_add_one() calls row_set_null(), which writes 8 bytes at that 4-byte stride.
/// With 9 reserved rows, row 8 starts at metadata byte 32 of a 36-byte block: the write ends
/// 4 bytes past the 108-byte allocation.
/// (The default 10 reserved rows overflow the same way, but there the 8-byte write starts at
/// an address that is 4 mod 8, and ASan's shadow check for one 8-byte access misses an
/// unaligned access that crosses into the redzone. 9 rows makes the access aligned.)
void flags_after_prepare_write()
{
   table table_(9u, table::eTableFlagNull32);                                  // 9 rows reserved
   table_.column_add("int64", 0, "id");
   table_.prepare();
   for( int i = 0; i < 8; ++i ) { table_.row_add_one(); }
   print_table(table_);
   table_.set_flags(table::eTableFlagNull64);                                  // public, noexcept, no check
   print_table(table_);
   table_.row_add_one();                                                       // row 9: row_set_null() writes 8 bytes
   print_table(table_);
}

/// set_flags() after prepare(), then grow the table.
/// row_reserve_add() sizes the old metadata block from the live flags (8 bytes per row)
/// although the block was allocated with 4 bytes per row: memcpy reads 40 bytes past it.
void flags_after_prepare_grow()
{
   table table_(table::eTableFlagNull32, { { "int64", 0, "id" } }, gd::table::tag_prepare{});
   for( int i = 0; i < 10; ++i ) { table_.row_add_one(); }
   print_table(table_);
   table_.set_flags(table::eTableFlagNull64);
   table_.row_add_one();                                                       // row 10 forces row_reserve_add()
   print_table(table_);
}

/// set_reserved_row_count() only checks that the new capacity covers the row count, not
/// that the buffer is that large. row_add() then trusts it and never reallocates.
void reserved_count_overflow()
{
   table table_(0u, { { "int64", 0, "id" } }, gd::table::tag_prepare{});        // 10 rows, 80 bytes
   print_table(table_);
   table_.set_reserved_row_count(20);                                          // assert( 20 >= row count ) passes
   table_.row_add(11);                                                         // 11 <= 20: no reallocation
   print_table(table_);
   table_.cell_set(10, 0u, int64_t(42));                                       // bytes 80..87 of an 80-byte buffer
   std::printf("  wrote 42 to row 10\n");
}

/// A pointer from row_get() on a const reference, then row_add() grows the table.
/// row_reserve_add() deletes the old buffer; the pointer still points into it.
void row_pointer_after_grow()
{
   table table_(0u, { { "int64", 0, "id" } }, gd::table::tag_prepare{});
   table_.row_add_one();
   table_.cell_set(0, 0u, int64_t(7));
   const table& tableConst = table_;
   uint8_t* puRow = tableConst.row_get(0);                                     // const table, mutable pointer
   table_.row_add(20);                                                         // reallocates, delete [] m_puData
   int64_t iValue = 0;
   std::memcpy(&iValue, puRow, sizeof(iValue));                               // reads freed memory
   std::printf("  value read through the old row pointer: %lld (table now has %lld)\n",
               (long long)iValue, (long long)table_.cell_get_variant_view(0, 0u).as_int64());
}

/// column_get(index, tag_pointer) returns a pointer into std::vector<column>; column_add()
/// push_backs into the same vector.
void column_pointer_after_add()
{
   table table_;
   table_.column_add("int64", 0, "c0");
   const auto* pcolumn = table_.column_get(0, gd::table::tag_pointer{});
   for( int i = 1; i < 64; ++i )
   {
      std::string stringName = "c" + std::to_string(i);
      table_.column_add("int64", 0, stringName);
   }
   std::printf("  ctype read through the old column pointer: %u (table says %u)\n",
               pcolumn->ctype(), table_.column_get(0).ctype());
}

struct test_case { const char* m_pbszName; void (*m_prun)(); };

constexpr test_case ptestcase_g[] = {
   { "flags-after-prepare-write", flags_after_prepare_write },
   { "flags-after-prepare-grow",  flags_after_prepare_grow },
   { "reserved-count-overflow",   reserved_count_overflow },
   { "row-pointer-after-grow",    row_pointer_after_grow },
   { "column-pointer-after-add",  column_pointer_after_add },
};

void run_in_child(const test_case& testcase)
{
   std::printf("### %s\n", testcase.m_pbszName);
   std::fflush(stdout);
   pid_t iPid = fork();
   if( iPid == 0 )
   {
      testcase.m_prun();
      std::printf("  finished without any error report\n");
      std::fflush(stdout);
      _exit(0);
   }
   int iStatus = 0;
   waitpid(iPid, &iStatus, 0);
   if( WIFSIGNALED(iStatus) ) { std::printf("  CRASHED with signal %d (%s)\n", WTERMSIG(iStatus), strsignal(WTERMSIG(iStatus))); }
   else if( WEXITSTATUS(iStatus) != 0 ) { std::printf("  exited with status %d (sanitizer report on stderr)\n", WEXITSTATUS(iStatus)); }
   std::printf("\n");
   std::fflush(stdout);
}

}

int main(int iArgumentCount, char** ppbszArgument)
{
   if( iArgumentCount == 2 )                                                   // run one case in this process
   {
      std::string_view stringName = ppbszArgument[1];
      for( const auto& testcase : ptestcase_g )
      {
         if( stringName == testcase.m_pbszName ) { testcase.m_prun(); return 0; }
      }
      std::fprintf(stderr, "unknown case: %s\n", ppbszArgument[1]);
      return 2;
   }

   for( const auto& testcase : ptestcase_g ) { run_in_child(testcase); }
   return 0;
}
