# Defects in the original gd-expression engine

Found while reproducing [SweClockers post 21324387](https://www.sweclockers.com/forum/post/21324387),
and while optimizing and fixing a copy of the engine. Every
defect is in GD [`99f5ec6`](https://github.com/codemopper/gd/tree/99f5ec6), built
with CMake Release (`-O3 -DNDEBUG`).

`external/gd` contains all of these defects. The fixes are in a separate copy, `external/gd-opt`,
which is [not part of this repository](README.md#the-engine-copy). The last column says how the
copy fixes each one. The [GD bug list](../../docs/port/cpp-gd-issues.md#expressions) has a short
program for the main defects.

The [reproducer](cpp/expression_bugs.cpp) runs each case in a child process. Every
runtime starts with `x`, `y` and `z` set to `0`, and the default and `str` method
tables registered.

```sh
cd benches/expression_lua/cpp
cmake --preset release && cmake --build --preset release            # original
../../../target/expression-lua/release/gd_expression_bugs
# With the fixed copy at external/gd-opt:
cmake --preset release-opt && cmake --build --preset release-opt
../../../target/expression-lua/release-opt/gd_expression_bugs
../../../target/expression-lua/release-opt/gd_expression_fixes_test
```

[`expression_fixes_test.cpp`](cpp/expression_fixes_test.cpp) checks the fixed
copy. It has one test per fix, with exact expected values and errors. It also uses
Lua 5.4.9 as an oracle for 6,000 generated programs: half through `compile` in gd
syntax, half through `compile_lua` in Lua syntax. GD and Lua must end with the same
`x`, `y` and `z`.

## Crashes and aborts

`token::calculate_s` guards binary operators with `stackValue.size() < 1`
instead of `< 2`, and nothing validates operand counts at compile time. In a
Release build, a malformed postfix sequence pops an empty `stack_local`. That is
undefined behaviour; on Apple Silicon it ends in `SIGSEGV`.

| # | Input | Original result | Fixed copy |
|---|---|---|---|
| 1 | `x = 1 < 2` (also `==`, `!=`, `&&`, `\|\|`, `&`, `\|`) | postfix `x 1 = 2 <`, crash | `x = true` |
| 2 | `x = (-3)`, `x = abs(-5)` | postfix `x 3 - =`, crash | `-3`, `5` |
| 2 | `y = 4`, `x = -y`; `x = -(1 + 2)` | `std::invalid_argument` (`stoll` on `"-"`), the process aborts | `-4`, `-3` |
| 3 | `x = (1 << 4)` | lexed as `<` `<`, crash | `16` |
| 4 | `x = 1 ++ 2` | lexed as `+` `+`, crash | compile error |
| 18 | `x = 5 + sum()` | `sum()` counted as one argument and takes the `5`, crash | runtime error: too few arguments |
| 20 | Lua `x = 1 -- comment` | `--` reaches the unary-minus bug, the process aborts | comment |

1. **Wrong operator precedence.** In the table `compile_s` uses, `=` has the same
   precedence as `<`, `>` and `==`, and a higher one than `&`, `|`, `&&` and `||`.
   Any assignment whose unparenthesized right-hand side uses these operators
   crashes. The table is also inconsistent elsewhere:
   - `1 || 0 | 2` parses as `(1 || 0) | 2`, and `1 && 0 | 2` as `(1 && 0) | 2`;
     C reads both as `a || (b | c)`.
   - `&`, `|` and `&&` share one level, and `==` shares one with `<`.

   **Fixed:** C precedence with assignment lowest:
   `=` < `||` < `&&` < `|` < `&` < `== !=` < `< <= > >=` < `<< >>` < `+ -`
   < `* / %` < unary < `^` (right associative). `operator_precedence_g` takes a
   `string_view`; the old overload read past non-null-terminated tokens.
2. **Unary minus is only recognized directly before a number after `=` or an
   operator.** After `(`, `,` or a function name it becomes a binary minus with
   one operand. Before anything other than an attached number literal, the lexer
   emits a value token with the text `-`. `max(1, -9)` silently returns `-8.0`.
   **Fixed:** a prefix `-` folds into an attached number literal. Otherwise, and
   always before `^`, it becomes the unary operator `u-`. Unary `+` is the
   identity.
3. **`<<` and `>>` are lexed as two comparison operators.** `evaluate_operator_g`
   dispatches on the first character, so it would run `less` even for a single
   token. **Fixed:** `<<`, `>>`, `<<=` and `>>=` are single tokens, and shifts are
   logical with Lua semantics: a negative count shifts the other way, and a count
   of 64 or more gives 0.
4. **`++` and `--` are lexed as two operators.** **Fixed:** compile error.
   The copy rejects malformed expressions in general: `compile_expression_s`
   checks every operator's operand count, and `calculate_s` checks for two values
   before a binary operator.
18. **An empty argument list counts as one argument.** `compile_s` stamps every
    call with at least 1. **Fixed:** `f()` is stamped with 0.
20. **Lua comments are not supported.** **Fixed:** `--` comments, outside
    strings, in `compile_lua`.

## Wrong results without an error

5. **Compound assignment does not assign.** `x += 5`, `x -= 3`, and the other
   compound forms reach `evaluate_operator_g`, which dispatches `+=` to `add`. The
   sum is left on the stack and `x` keeps its value. The forum's small script
   depends on this, which is why its check expects `x == 11` from GD and `12` from
   Lua. **Fixed:** a statement of the form `x op= rest` compiles as
   `x = x op (rest)`, for `+ - * / % & | ^ << >>`. A compound operator anywhere
   else is a compile error. The forum test expects `12` when built with
   `GD_EXPRESSION_FIXED`.
6. **An unknown method name calls a neighbouring method.** `runtime::find_method`
   returns the `std::lower_bound` position without comparing names; the check is
   an `assert`. `x = aaa(5)` runs `abs` and gives `5`. `x = abz(5)` gives `true`.
   The namespaced lookup compares the prefix without checking lengths or `::`.
   **Fixed:** exact name match, an exact `namespace::` prefix, and empty method
   tables are handled.
7. **`if x = 5` assigns.** The condition stores `5` in `x`, leaves the stack empty,
   and the branch is treated as false. **Fixed:** an assignment in an `if`,
   `elseif`, `while`, `until` or `for` condition is a compile error.
8. **Identifiers cannot contain digits.** `i1 = 5` fails with "Variable not found:
   i". **Fixed:** digits are allowed after the first character.
9. **Function parameters leak into the caller.** A parameter that did not exist
   before the call is restored as a null variable: after `f( 3 )`, `y = a` gives
   null instead of "Variable not found". Duplicate parameter names are accepted.
   **Fixed:** such parameters are removed on return, and duplicates are a compile
   error. `runtime::remove_variable` was added for this.
19. **`~` is silently ignored.** It is lexed as a special character, which the
    evaluator skips: `x = ~5` gives `5`. **Fixed:** prefix bitwise not gives `-6`;
    binary `~` is a compile error.

## Errors that escape or are not checked

10. **Unsupported operators throw.** `x = (1 ^ 3)` throws `std::invalid_argument`
    out of `code::execute`. `x = !1` reports "Not enough values on stack for
    operator: =". **Fixed:** `^` is exponentiation (a double, right associative,
    as in Lua), and `!` is logical not. Any other operator is rejected at compile
    time.
11. **No division-by-zero check.** Integer `/` and `%` by zero are undefined
    behaviour. On Apple Silicon `7 / 0` gives `0` and `7 % 0` gives `7`; on
    x86-64 they raise `SIGFPE`. `INT64_MIN / -1` also traps on x86-64.
    **Fixed:** division or modulo by zero logs a runtime error and gives null,
    like other failed operations. `INT64_MIN / -1` wraps and `% -1` gives `0`, as
    in Lua.
12. **No overflow check.** `9223372036854775807 + 1` is signed overflow
    (undefined behaviour). **Fixed:** `+`, `-`, `*` and unary minus wrap in two's
    complement, as Lua 5.4 integers do.

## Lua dialect (`compile_lua`)

13. **`~=` is not translated.** `lua_translate_operators_s` exists, but every call
    site is commented out. A translated copy would leave the tokens' `string_view`s
    pointing into a temporary. `if x ~= 2 then` fails. **Fixed:** `~=` is
    rewritten to `!=` in the owned source buffer, which keeps the same length;
    strings and comments are left alone.
14. **The Lua numeric `for` is rejected.** `for i = 1, 3 do` needs gd's
    `init, condition, step` form. **Fixed:** `for v = start, limit[, step] do` is
    supported. The step must be a non-zero number literal (default 1). The
    condition is `v <= limit`, or `v >= limit` for a negative step. Unlike Lua, the
    limit is evaluated on every iteration and the loop variable is global.
15. **`compile_lua` keeps functions from an earlier `compile`.** **Fixed:** it
    clears `m_vectorFunction`.

## Smaller gaps

16. **`#` comments are documented but not implemented.** **Fixed:** `#` outside
    strings starts a comment, both on its own line and after code.
17. **There are no boolean literals.** `true` and `false` are variable lookups.
    **Fixed:** literals.

## Behaviour differences in the fixed copy

The fixed copy matches the original wherever no defect is involved. The
[differential checker](cpp/expression_diff.cpp) runs 6,082 scripts against both
builds. All 1,200 forum-style and 4,800 random scripts produce byte-identical
results, error text and runtime error logs. The random generator avoids only the
shapes listed here.

The 22 hand-written edge cases that differ are each one of the defects above:
`+=` (5), the `true` literal (17), parameter leaks and duplicates (9), `++` (4),
an incomplete `x = ` (a compile error in the copy), shifts (3), `^` and `!` (10), the Lua
`for` (14) and `~=` (13).

## Build dependency

From `99f5ec6`, `gd_expression_method_01.cpp` (`crypt`) calls the base64 helpers
in `gd_translate.cpp`. Any build that compiles the expression engine must also
compile `gd_translate.cpp`. The [GD build recipe](../cpp-reference/cmake/GdCore.cmake)
does.
