// Tests for the bug fixes in the gd-expression copy (external/gd-opt).
//
// - One TEST_CASE per fixed defect in ../BUGS.md, with the exact expected result.
// - Lua as an oracle: random programs are generated in gd syntax and in Lua syntax
//   from the same random decisions; gd (compile and compile_lua) and Lua 5.4.9 must
//   end with the same x, y and z.
//
// Built only against the fixed copy (GD_EXPRESSION_FIXED).
#include <catch2/catch_test_macros.hpp>

#include <cstdint>
#include <memory>
#include <random>
#include <string>
#include <vector>

#include "expression/gd_expression_code.h"
#include "expression/gd_expression_method_01.h"
#include "expression/gd_expression_runtime.h"
#include "expression/gd_expression_value.h"

extern "C" {
#include "lua/lauxlib.h"
#include "lua/lua.h"
#include "lua/lualib.h"
}

using gd::expression::code;
using gd::expression::runtime;
using gd::expression::value;

namespace {

struct result {
    bool m_bCompile = false;
    bool m_bExecute = false;
    std::string m_stringError;
    runtime m_runtime;
};

void register_s(runtime& runtime_) {
    runtime_.add(
        {(unsigned)gd::expression::uMethodDefaultSize_g, gd::expression::pmethodDefault_g, ""});
    runtime_.add(
        {(unsigned)gd::expression::uMethodStringSize_g, gd::expression::pmethodString_g, "str"});
    runtime_.add("x", int64_t(0));
    runtime_.add("y", int64_t(0));
    runtime_.add("z", int64_t(0));
}

std::unique_ptr<result> run_s(const std::string& stringSource, bool bLua = false) {
    auto presult = std::make_unique<result>();
    register_s(presult->m_runtime);
    code code_;
    auto [bCompile, stringCompileError] = bLua ? code_.compile_lua(stringSource, presult->m_runtime)
                                               : code_.compile(stringSource, presult->m_runtime);
    presult->m_bCompile = bCompile;
    presult->m_stringError = stringCompileError;
    if (bCompile == false) {
        return presult;
    }

    value valueLast;
    auto [bExecute, stringExecuteError] = code_.execute(presult->m_runtime, &valueLast);
    presult->m_bExecute = bExecute;
    presult->m_stringError = stringExecuteError;
    return presult;
}

value variable_s(const result& result_, std::string_view stringName) {
    return value(result_.m_runtime.get_variable(stringName));
}

bool has_variable_s(const result& result_, std::string_view stringName) {
    return result_.m_runtime.find_variable(stringName) >= 0;
}

bool contains_s(const std::string& string_, std::string_view stringPart) {
    return string_.find(stringPart) != std::string::npos;
}

} // namespace

TEST_CASE("fixed 1: assignment binds looser than comparison and logical operators", "[fixed]") {
    auto presult = run_s("x = 1 < 2\ny = 1 == 2\nz = 1 && 0\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "x").as_string() == "true");
    CHECK(variable_s(*presult, "y").as_string() == "false");
    CHECK(variable_s(*presult, "z").as_string() == "false");

    presult = run_s("x = 3 & 5 | 8\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "x").as_integer() == 9);
}

TEST_CASE("fixed 2: unary minus works everywhere", "[fixed]") {
    auto presult =
        run_s("y = 4\nx = -y\nz = 2 * -y\nw = -(1 + 2)\nv = abs(-5)\nu = max(1, -9)\nt = - 3\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "x").as_integer() == -4);
    CHECK(variable_s(*presult, "z").as_integer() == -8);
    CHECK(variable_s(*presult, "w").as_integer() == -3);
    CHECK(variable_s(*presult, "v").as_integer() == 5);
    CHECK(variable_s(*presult, "u").as_double() == 1.0);
    CHECK(variable_s(*presult, "t").as_integer() == -3);

    presult = run_s("x = 5 - -2\ny = -2 * 3 + 1\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "x").as_integer() == 7);
    CHECK(variable_s(*presult, "y").as_integer() == -5);
}

TEST_CASE("fixed 3: shifts", "[fixed]") {
    auto presult = run_s("x = 1 << 4\ny = 256 >> 2\nz = -1 >> 63\nw = 1 << 64\nv = 16 << -2\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "x").as_integer() == 16);
    CHECK(variable_s(*presult, "y").as_integer() == 64);
    CHECK(variable_s(*presult, "z").as_integer() == 1); // logical shift, as in Lua
    CHECK(variable_s(*presult, "w").as_integer() == 0);
    CHECK(variable_s(*presult, "v").as_integer() == 4);
}

TEST_CASE("fixed 4: ++ and -- are rejected at compile time", "[fixed]") {
    auto presult = run_s("x = 1 ++ 2\n");
    CHECK(presult->m_bCompile == false);
    CHECK(contains_s(presult->m_stringError, "'++' is not supported"));
    presult = run_s("x = 1 -- 2\n");
    CHECK(presult->m_bCompile == false);
}

TEST_CASE("fixed 5: compound assignment assigns", "[fixed]") {
    auto presult = run_s("x = 1\nx += 5\ny = 10\ny -= 3\nz = 3\nz *= 2 + 1\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "x").as_integer() == 6);
    CHECK(variable_s(*presult, "y").as_integer() == 7);
    CHECK(variable_s(*presult, "z").as_integer() == 9); // z = z * (2 + 1)

    presult = run_s("x = 1\nx <<= 3\ny = 7\ny %= 4\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "x").as_integer() == 8);
    CHECK(variable_s(*presult, "y").as_integer() == 3);

    presult = run_s("x = 1\ny = (x += 1)\n"); // only a whole statement can be a compound assignment
    CHECK(presult->m_bCompile == false);
}

TEST_CASE("fixed 6: unknown method names are not dispatched to a neighbour", "[fixed]") {
    for (const char* pbszSource :
        {"x = aaa(5)\n", "x = abz(5)\n", "x = str::lengthx('a')\n", "x = st::length('a')\n"}) {
        auto presult = run_s(pbszSource);
        INFO(pbszSource);
        REQUIRE(presult->m_bCompile);
        CHECK(presult->m_bExecute == false);
        CHECK(contains_s(presult->m_stringError, "Method not found"));
    }
    auto presult = run_s("x = abs(0 - 5)\ny = str::length('abc')\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "x").as_integer() == 5);
    CHECK(variable_s(*presult, "y").as_integer() == 3);
}

TEST_CASE("fixed 7: assignment in a condition is a compile error", "[fixed]") {
    for (const char* pbszSource : {"if x = 5\n  y = 1\nend\n", "while x = 1\n  x = 0\nend\n",
             "for i = 0, i = 3, 1\n  y = 1\nend\n"}) {
        auto presult = run_s(pbszSource);
        INFO(pbszSource);
        CHECK(presult->m_bCompile == false);
        CHECK(contains_s(presult->m_stringError, "assignment in condition"));
    }
}

TEST_CASE("fixed 8: identifiers may contain digits", "[fixed]") {
    auto presult = run_s("i1 = 5\nstep_2 = i1 * 2\ny = step_2\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "y").as_integer() == 10);
}

TEST_CASE("fixed 9: parameters do not leak, duplicates are rejected", "[fixed]") {
    auto presult = run_s("function f( a )\n  x = a\nend\nf( 3 )\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "x").as_integer() == 3);
    CHECK(has_variable_s(*presult, "a") == false);

    presult = run_s("a = 9\nfunction f( a )\n  x = a\nend\nf( 3 )\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "a").as_integer() == 9); // an existing variable is restored

    presult = run_s("function h( a, a )\n  z = a\nend\nh( 1, 2 )\n");
    CHECK(presult->m_bCompile == false);
    CHECK(contains_s(presult->m_stringError, "duplicate function parameter"));
}

TEST_CASE("fixed 10: operators are supported or rejected at compile time", "[fixed]") {
    auto presult = run_s("x = 2 ^ 10\ny = 2 ^ 3 ^ 2\nz = -2 ^ 2\nw = !0\nv = ~5\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "x").as_double() == 1024.0);
    CHECK(variable_s(*presult, "y").as_double() == 512.0); // right associative
    CHECK(variable_s(*presult, "z").as_double() == -4.0);  // -(2 ^ 2), as in Lua
    CHECK(variable_s(*presult, "w").as_string() == "true");
    CHECK(variable_s(*presult, "v").as_integer() == -6);

    for (const char* pbszSource : {"x = 1 ~ 2\n", "x = 1 ! 2\n", "x = (1 + )\n", "1 = x\n"}) {
        auto presultError = run_s(pbszSource);
        INFO(pbszSource);
        CHECK(presultError->m_bCompile == false);
    }
}

TEST_CASE("fixed 11: integer division and modulo by zero are errors", "[fixed]") {
    auto presult = run_s("x = 7 / 0\ny = 7 % 0\nz = 7 / 2\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "x").is_null());
    CHECK(variable_s(*presult, "y").is_null());
    CHECK(variable_s(*presult, "z").as_integer() == 3);
    REQUIRE(presult->m_runtime.m_stringError.size() == 2);
    CHECK(contains_s(presult->m_runtime.m_stringError[0], "division by zero"));
    CHECK(contains_s(presult->m_runtime.m_stringError[1], "modulo by zero"));

    presult = run_s("x = -9223372036854775807 - 1\ny = x / -1\nz = x % -1\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "y").as_integer() == INT64_MIN); // wraps, as in Lua
    CHECK(variable_s(*presult, "z").as_integer() == 0);
}

TEST_CASE("fixed 12: integer overflow wraps", "[fixed]") {
    auto presult = run_s("x = 9223372036854775807 + 1\ny = 4611686018427387904 * 4\nz = -x\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "x").as_integer() == INT64_MIN);
    CHECK(variable_s(*presult, "y").as_integer() == 0);
    CHECK(variable_s(*presult, "z").as_integer() == INT64_MIN);
}

TEST_CASE("fixed 13-15: Lua dialect", "[fixed]") {
    auto presult = run_s("x = 1\nif x ~= 2 then\n  y = 5\nend\nz = 'a~=b'\n", true);
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "y").as_integer() == 5);
    CHECK(variable_s(*presult, "z").as_string() == "a~=b"); // strings are not rewritten

    presult = run_s(
        "x = 0\nfor i = 1, 3 do\n  x = x + i\nend\nfor j = 10, 1, -3 do\n  y = y + j\nend\n", true);
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "x").as_integer() == 6);
    CHECK(variable_s(*presult, "y").as_integer() == 22); // 10 + 7 + 4 + 1

    presult = run_s("for i = 1, 3, 0 do\n  x = 1\nend\n", true);
    CHECK(presult->m_bCompile == false);

    runtime runtime_;
    register_s(runtime_);
    code code_;
    REQUIRE(code_.compile(std::string("function f( a )\n  x = a\nend\n"), runtime_).first);
    REQUIRE(code_.compile_lua(std::string("x = 1\n"), runtime_).first);
    CHECK(code_.m_vectorFunction.empty());
}

TEST_CASE("fixed 16: comments", "[fixed]") {
    auto presult = run_s("# comment\nx = 1 # trailing; y = 9\ny = '#not a comment'\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "x").as_integer() == 1);
    CHECK(variable_s(*presult, "y").as_string() == "#not a comment");

    presult = run_s("-- comment\nx = 1 -- trailing\ny = '--x'\n", true);
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "x").as_integer() == 1);
    CHECK(variable_s(*presult, "y").as_string() == "--x");
}

TEST_CASE("fixed 17: boolean literals", "[fixed]") {
    auto presult = run_s("x = true\ny = false\nif x\n  z = 1\nend\n");
    REQUIRE(presult->m_bExecute);
    CHECK(variable_s(*presult, "x").as_string() == "true");
    CHECK(variable_s(*presult, "y").as_string() == "false");
    CHECK(variable_s(*presult, "z").as_integer() == 1);
}

TEST_CASE("fixed 18: an empty argument list has no arguments", "[fixed]") {
    auto presult = run_s("x = 5 + sum()\n");
    REQUIRE(presult->m_bCompile);
    CHECK(presult->m_bExecute == false);
    CHECK(contains_s(presult->m_stringError, "sum"));
}

// ## Lua as oracle ---------------------------------------------------------------

namespace {

/// Generates one program twice: gd syntax and Lua syntax, from the same decisions.
/// Only constructs with identical meaning in both languages are used: integer
/// + - * & | << >> unary - and ~, comparisons with parenthesized sides (Lua binds
/// comparisons looser than & and |), if/else, while, numeric for with literal
/// bounds, and (gd syntax only) functions whose parameters are private to them.
class oracle_script {
public:
    oracle_script(uint32_t uSeed, bool bLuaDialect)
        : m_generator(uSeed), m_bLuaDialect(bLuaDialect) {
    }

    void generate() {
        emit("x = 0", "x = 0");
        emit("y = 0", "y = 0");
        emit("z = 0", "z = 0");
        if (m_bLuaDialect == false) {
            unsigned uFunctionCount = pick(0, 3);
            for (unsigned u = 0; u < uFunctionCount; ++u) {
                function(u);
            }
            m_uCallable = uFunctionCount;
        }
        block(0, pick(4, 12));
    }

    std::string m_stringGd;
    std::string m_stringLua;

private:
    unsigned pick(unsigned uLow, unsigned uHigh) {
        return uLow + static_cast<unsigned>(m_generator() % (uHigh - uLow + 1));
    }

    void emit(const std::string& stringGd, const std::string& stringLua) {
        std::string stringIndent(m_uIndent * 2, ' ');
        m_stringGd += stringIndent + stringGd + "\n";
        m_stringLua += stringIndent + stringLua + "\n";
    }

    std::string name() {
        std::vector<std::string> vectorName = {"x", "y", "z"};
        for (const auto& stringLoop : m_vectorReadOnly) {
            vectorName.push_back(stringLoop);
        }
        for (const auto& stringParameter : m_vectorParameter) {
            vectorName.push_back(stringParameter);
        }
        return vectorName[pick(0, static_cast<unsigned>(vectorName.size()) - 1)];
    }

    std::string writable() {
        static const char* ppbszName[] = {"x", "y", "z"};
        if (m_vectorParameter.empty() == false && pick(0, 2) == 0) {
            return m_vectorParameter[pick(0, static_cast<unsigned>(m_vectorParameter.size()) - 1)];
        }
        return ppbszName[pick(0, 2)];
    }

    std::string operand(unsigned uDepth) {
        switch (pick(0, uDepth > 2 ? 1 : 5)) {
        case 0:
            return name();
        case 1:
            return pick(0, 4) == 0 ? "-" + std::to_string(pick(1, 9)) : std::to_string(pick(0, 99));
        case 2:
            return "(" + expression(uDepth + 1) + ")";
        case 3:
            return "- " +
                   operand(uDepth + 1); // the space keeps `- -5` from becoming `--` (a Lua comment)
        case 4:
            return "~" + operand(uDepth + 1);
        default:
            return name();
        }
    }

    std::string expression(unsigned uDepth) {
        static const char* ppbszOperator[] = {"+", "-", "*", "&", "|", "<<", ">>", "+", "-", "*"};
        std::string stringExpression = operand(uDepth);
        unsigned uCount = pick(0, 3);
        for (unsigned u = 0; u < uCount; ++u) {
            std::string stringOperator = ppbszOperator[pick(0, 9)];
            stringExpression += " " + stringOperator + " " + operand(uDepth);
        }
        return stringExpression;
    }

    std::pair<std::string, std::string> condition() {
        static const char* ppbszCompare[] = {"<", "<=", ">", ">=", "==", "!="};
        auto compare_ = [&]() -> std::pair<std::string, std::string> {
            std::string stringLeft = "(" + expression(1) + ")";
            std::string stringRight = "(" + expression(1) + ")";
            std::string stringOperator = ppbszCompare[pick(0, 5)];
            std::string stringLuaOperator = stringOperator == "!=" ? "~=" : stringOperator;
            return {stringLeft + " " + stringOperator + " " + stringRight,
                stringLeft + " " + stringLuaOperator + " " + stringRight};
        };
        auto [stringGd, stringLua] = compare_();
        if (m_bLuaDialect == false && pick(0, 3) == 0) { // compile_lua has no `and` / `or`
            auto [stringGd2, stringLua2] = compare_();
            bool bAnd = pick(0, 1) == 0;
            stringGd = "(" + stringGd + ") " + (bAnd ? "&&" : "||") + " (" + stringGd2 + ")";
            stringLua = "(" + stringLua + ") " + (bAnd ? "and" : "or") + " (" + stringLua2 + ")";
        }
        return {stringGd, stringLua};
    }

    std::string loop_name(const char* pbszPrefix) {
        unsigned uSerial = m_uSerial++;
        return std::string(pbszPrefix) + char('a' + uSerial % 26) + std::to_string(uSerial / 26);
    }

    void function(unsigned uFunction) {
        std::vector<std::string> vectorParameter;
        unsigned uCount = pick(0, 2);
        std::string stringParameter;
        for (unsigned u = 0; u < uCount; ++u) {
            vectorParameter.push_back("p" + std::to_string(uFunction) + "_" + std::to_string(u));
            stringParameter += (u == 0 ? "" : ", ") + vectorParameter.back();
        }
        m_vectorParameterCount.push_back(uCount);
        emit("function f" + std::to_string(uFunction) + "( " + stringParameter + " )",
            "function f" + std::to_string(uFunction) + "(" + stringParameter + ")");
        m_vectorParameter = vectorParameter;
        m_uCallable = uFunction; // earlier functions only, no recursion
        ++m_uIndent;
        block(1, pick(1, 4));
        --m_uIndent;
        emit("end", "end");
        m_vectorParameter.clear();
    }

    void block(unsigned uDepth, unsigned uCount) {
        for (unsigned u = 0; u < uCount; ++u) {
            unsigned uKind = pick(0, uDepth >= 3 ? 3 : 10);
            if (uKind <= 2) {
                std::string stringTarget = writable();
                std::string stringExpression = expression(0);
                emit(stringTarget + " = " + stringExpression,
                    stringTarget + " = " + stringExpression);
            } else if (uKind == 3) {
                static const char* ppbszCompound[] = {"+", "-", "*", "&", "|"};
                std::string stringTarget = writable();
                std::string stringOperator = ppbszCompound[pick(0, 4)];
                std::string stringExpression = expression(0);
                if (m_bLuaDialect) { // compile_lua shares the expression compiler, but Lua has no
                                     // `+=`
                    emit(stringTarget + " = " + stringTarget + " " + stringOperator + " (" +
                             stringExpression + ")",
                        stringTarget + " = " + stringTarget + " " + stringOperator + " (" +
                            stringExpression + ")");
                } else {
                    emit(stringTarget + " " + stringOperator + "= " + stringExpression,
                        stringTarget + " = " + stringTarget + " " + stringOperator + " (" +
                            stringExpression + ")");
                }
            } else if (uKind <= 5) {
                auto [stringGd, stringLua] = condition();
                emit("if " + stringGd, "if " + stringLua + " then");
                ++m_uIndent;
                block(uDepth + 1, pick(1, 3));
                --m_uIndent;
                if (pick(0, 1)) {
                    emit("else", "else");
                    ++m_uIndent;
                    block(uDepth + 1, pick(1, 3));
                    --m_uIndent;
                }
                emit("end", "end");
            } else if (uKind == 6) {
                std::string stringCounter = loop_name("k");
                unsigned uLimit = pick(1, 5);
                emit(stringCounter + " = 0", stringCounter + " = 0");
                emit("while " + stringCounter + " < " + std::to_string(uLimit),
                    "while " + stringCounter + " < " + std::to_string(uLimit) + " do");
                ++m_uIndent;
                emit(stringCounter + " = " + stringCounter + " + 1",
                    stringCounter + " = " + stringCounter + " + 1");
                m_vectorReadOnly.push_back(stringCounter);
                block(uDepth + 1, pick(1, 3));
                m_vectorReadOnly.pop_back();
                --m_uIndent;
                emit("end", "end");
            } else if (uKind == 7) {
                std::string stringVariable = loop_name("i");
                int iFirst = static_cast<int>(pick(0, 6)) - 2;
                int iLast = static_cast<int>(pick(0, 6)) - 2;
                bool bDown = pick(0, 2) == 0;
                std::string stringStep = bDown ? "-1" : "1";
                std::string stringGd = "for " + stringVariable + " = " + std::to_string(iFirst) +
                                       ", " + stringVariable + (bDown ? " >= " : " <= ") +
                                       std::to_string(iLast) + ", " + stringStep;
                std::string stringLua = "for " + stringVariable + " = " + std::to_string(iFirst) +
                                        ", " + std::to_string(iLast) +
                                        (bDown ? ", -1" : (pick(0, 1) ? ", 1" : "")) + " do";
                if (m_bLuaDialect) {
                    stringGd = stringLua;
                }
                emit(stringGd, stringLua);
                ++m_uIndent;
                m_vectorReadOnly.push_back(stringVariable);
                block(uDepth + 1, pick(1, 3));
                m_vectorReadOnly.pop_back();
                --m_uIndent;
                emit("end", "end");
            } else if (uKind == 8 && m_uCallable > 0) {
                unsigned uFunction = pick(0, m_uCallable - 1);
                std::string stringArgument;
                for (unsigned uArgument = 0; uArgument < m_vectorParameterCount[uFunction];
                    ++uArgument) {
                    stringArgument += (uArgument == 0 ? "" : ", ") + expression(1);
                }
                emit("f" + std::to_string(uFunction) + "( " + stringArgument + " )",
                    "f" + std::to_string(uFunction) + "(" + stringArgument + ")");
            } else if (uKind == 9) {
                emit("# note " + std::to_string(pick(0, 9)),
                    "-- note " + std::to_string(pick(0, 9)));
            } else {
                std::string stringTarget = writable();
                std::string stringExpression = expression(0);
                emit(stringTarget + " = " + stringExpression,
                    stringTarget + " = " + stringExpression);
            }
        }
    }

    std::mt19937 m_generator;
    bool m_bLuaDialect;
    unsigned m_uIndent = 0;
    unsigned m_uSerial = 0;
    unsigned m_uCallable = 0;
    std::vector<unsigned> m_vectorParameterCount;
    std::vector<std::string> m_vectorParameter;
    std::vector<std::string> m_vectorReadOnly;
};

bool lua_run_s(const std::string& stringSource, int64_t* piValue, std::string& stringError) {
    std::unique_ptr<lua_State, decltype(&lua_close)> pState(luaL_newstate(), &lua_close);
    lua_State* pLua = pState.get();
    if (luaL_loadbuffer(pLua, stringSource.data(), stringSource.size(), "oracle") != LUA_OK ||
        lua_pcall(pLua, 0, 0, 0) != LUA_OK) {
        stringError = lua_tostring(pLua, -1);
        return false;
    }
    const char* const ppbszName[] = {"x", "y", "z"};
    for (int i = 0; i < 3; ++i) {
        lua_getglobal(pLua, ppbszName[i]);
        int iInteger = 0;
        piValue[i] = static_cast<int64_t>(lua_tointegerx(pLua, -1, &iInteger));
        lua_pop(pLua, 1);
        if (iInteger == 0) {
            stringError = std::string(ppbszName[i]) + " is not an integer in Lua";
            return false;
        }
    }
    return true;
}

void oracle_s(bool bLuaDialect, unsigned uCount, uint32_t uSeedBase) {
    unsigned uChecked = 0;
    for (unsigned u = 0; u < uCount; ++u) {
        oracle_script script_(uSeedBase + u, bLuaDialect);
        script_.generate();

        int64_t piLua[3] = {};
        std::string stringLuaError;
        bool bLua = lua_run_s(script_.m_stringLua, piLua, stringLuaError);
        INFO("seed " << (uSeedBase + u) << "\n--- gd ---\n"
                     << script_.m_stringGd << "--- lua ---\n"
                     << script_.m_stringLua);
        INFO("lua: " << stringLuaError);
        REQUIRE(bLua);

        auto presult = run_s(bLuaDialect ? script_.m_stringLua : script_.m_stringGd, bLuaDialect);
        INFO("gd: " << presult->m_stringError);
        REQUIRE(presult->m_bCompile);
        REQUIRE(presult->m_bExecute);
        const char* const ppbszName[] = {"x", "y", "z"};
        for (int i = 0; i < 3; ++i) {
            value value_ = variable_s(*presult, ppbszName[i]);
            INFO(ppbszName[i]);
            REQUIRE(value_.is_integer());
            REQUIRE(value_.get_integer() == piLua[i]);
        }
        ++uChecked;
    }
    CHECK(uChecked == uCount);
}

} // namespace

TEST_CASE("oracle: gd syntax matches Lua", "[oracle]") {
    oracle_s(false, 3000, 7000u);
}

TEST_CASE("oracle: compile_lua matches Lua", "[oracle]") {
    oracle_s(true, 3000, 91000u);
}
