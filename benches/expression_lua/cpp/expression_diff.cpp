// Differential checker for gd::expression::code.
//
// Builds a deterministic corpus of scripts and prints everything observable about
// each run: compile result, execute result, the last value, every runtime
// variable (name, variant index, text) and the runtime error list. The same
// source is built against the original GD (external/gd) and the optimized copy
// (external/gd-opt); the two outputs must be byte-identical.
//
// Usage: gd_expression_diff [case-count-per-generator]
#include <cstdint>
#include <cstdio>
#include <iostream>
#include <numeric>
#include <random>
#include <sstream>
#include <string>
#include <vector>

#include <csignal>
#include <sys/wait.h>
#include <unistd.h>

#include "expression/gd_expression_code.h"
#include "expression/gd_expression_method_01.h"
#include "expression/gd_expression_runtime.h"
#include "expression/gd_expression_value.h"

using gd::expression::code;
using gd::expression::method;
using gd::expression::runtime;
using gd::expression::value;

namespace {

// ## runtime methods that touch the runtime, to exercise cache invalidation ----

// t::add_var(name) adds a new variable `name` = 7 and returns 1
std::pair<bool, std::string> add_var_g(
    runtime* pruntime, const std::vector<value>& vectorArgument, value* pvalueResult) {
    std::string stringName =
        vectorArgument.empty() ? std::string("added") : vectorArgument[0].as_string();
    pruntime->add(stringName, int64_t(7));
    *pvalueResult = int64_t(1);
    return {true, ""};
}

// t::reverse_vars() reverses the runtime variable order and returns the count
std::pair<bool, std::string> reverse_vars_g(
    runtime* pruntime, const std::vector<value>& vectorArgument, value* pvalueResult) {
    (void)vectorArgument;
    auto vectorVariable = pruntime->get_all_variables();
    std::vector<std::pair<std::string, value::variant_t>> vectorReversed(
        vectorVariable.rbegin(), vectorVariable.rend());
    pruntime->set_all_variables(std::move(vectorReversed));
    *pvalueResult = static_cast<int64_t>(vectorVariable.size());
    return {true, ""};
}

// t::set_x(v) sets x = v through the runtime
std::pair<bool, std::string> set_x_g(
    runtime* pruntime, const std::vector<value>& vectorArgument, value* pvalueResult) {
    value::variant_t variant_ =
        vectorArgument.empty() ? value::variant_t(nullptr) : vectorArgument[0].m_value;
    pruntime->set_variable("x", variant_);
    *pvalueResult = int64_t(0);
    return {true, ""};
}

// sorted by name, find_method uses lower_bound
const method pmethodTouch_g[] = {
    {(void*)&add_var_g, "add_var", 1, 1, method::eFlagRuntime},
    {(void*)&reverse_vars_g, "reverse_vars", 0, 1, method::eFlagRuntime},
    {(void*)&set_x_g, "set_x", 1, 1, method::eFlagRuntime},
};

void register_runtime_s(runtime& runtime_) {
    runtime_.add(
        {(unsigned)gd::expression::uMethodDefaultSize_g, gd::expression::pmethodDefault_g, ""});
    runtime_.add(
        {(unsigned)gd::expression::uMethodStringSize_g, gd::expression::pmethodString_g, "str"});
    runtime_.add({3u, pmethodTouch_g, "t"});
    runtime_.add("x", int64_t(0));
    runtime_.add("y", int64_t(0));
    runtime_.add("z", int64_t(0));
}

std::string describe_s(const value::variant_t& variant_) {
    std::string stringResult = std::to_string(variant_.index()) + ":";
    stringResult += value(variant_).as_string();
    return stringResult;
}

std::string escape_s(std::string_view string_) {
    std::string stringResult;
    for (char c : string_) {
        if (c == '\n') {
            stringResult += "\\n";
        } else {
            stringResult += c;
        }
    }
    return stringResult;
}

void report_runtime_s(std::ostream& out_, const runtime& runtime_) {
    out_ << "  vars:";
    for (const auto& [stringName, variant_] : runtime_.m_vectorVariable) {
        out_ << ' ' << stringName << '=' << describe_s(variant_);
    }
    out_ << "\n  errors(" << runtime_.m_stringError.size() << "):";
    size_t uFrom = runtime_.m_stringError.size() > 4 ? runtime_.m_stringError.size() - 4 : 0;
    for (size_t u = uFrom; u < runtime_.m_stringError.size(); ++u) {
        out_ << " [" << runtime_.m_stringError[u] << ']';
    }
    out_ << '\n';
}

enum class enumDialect { eGd, eLua };

void run_case_s(std::ostream& out_, const std::string& stringName, const std::string& stringSource,
    enumDialect eDialect, bool bCallback) {
    out_ << "== " << stringName << " (" << stringSource.size() << " bytes)\n";

    runtime runtime_;
    register_runtime_s(runtime_);
    if (bCallback) {
        runtime_.m_functionFind = [](const std::string_view& stringVariable,
                                      value::variant_t* pvariant_) {
            if (stringVariable.size() >= 3 && stringVariable.substr(0, 3) == "ext") {
                *pvariant_ = static_cast<int64_t>(stringVariable.size() * 11);
                return true;
            }
            return false;
        };
    }

    code code_;
    std::pair<bool, std::string> pairCompile;
    try {
        pairCompile = eDialect == enumDialect::eLua ? code_.compile_lua(stringSource, runtime_)
                                                    : code_.compile(stringSource, runtime_);
    } catch (const std::exception& e) {
        out_ << "  compile threw: " << e.what() << '\n';
        return;
    }
    out_ << "  compile: " << pairCompile.first << ' ' << pairCompile.second
         << " statements=" << code_.statement_count() << '\n';
    if (pairCompile.first == false) {
        return;
    }

    // Run twice on the same runtime, then once more on a copy of the code.
    for (int iRun = 0; iRun < 3; ++iRun) {
        const code codeCopy = code_;
        const code& codeRun = iRun == 2 ? codeCopy : code_;
        value valueLast;
        try {
            auto pairExecute = codeRun.execute(runtime_, &valueLast);
            out_ << "  run" << iRun << ": " << pairExecute.first << ' ' << pairExecute.second
                 << " last=" << describe_s(valueLast.m_value) << '\n';
        } catch (const std::exception& e) {
            out_ << "  run" << iRun << " threw: " << e.what() << '\n';
        }
        report_runtime_s(out_, runtime_);
    }
}

// Original GD has inputs that pop an empty evaluation stack (undefined behaviour).
// Each case runs in a child process so a crash is recorded as output instead of
// ending the whole corpus.
void run_isolated_s(std::ostream& out_, const std::string& stringName,
    const std::string& stringSource, enumDialect eDialect, bool bCallback) {
    out_.flush();
    pid_t iChild = fork();
    if (iChild == 0) {
        alarm(3); // a runaway loop is reported as signal 14
        run_case_s(out_, stringName, stringSource, eDialect, bCallback);
        out_.flush();
        _exit(0);
    }
    int iStatus = 0;
    waitpid(iChild, &iStatus, 0);
    if (WIFSIGNALED(iStatus)) {
        // SIGSEGV and SIGBUS are the same undefined behaviour (an empty-stack pop)
        // landing on different memory, so they are reported alike.
        int iSignal = WTERMSIG(iStatus);
        out_ << (iSignal == SIGALRM ? "  timeout\n"
                 : (iSignal == SIGSEGV || iSignal == SIGBUS)
                     ? "  crashed\n"
                     : "  signal " + std::to_string(iSignal) + "\n");
    }
}

// ## generator 1: the forum benchmark generator, with varied shapes ------------

struct script_options {
    uint32_t m_uSeed = 3423384420u;
    unsigned m_uFunctionCount = 20;
    unsigned m_uStatementCount = 8;
    unsigned m_uOuterIterations = 50;
};

std::string generate_forum_script_s(const script_options& options_) {
    std::mt19937 generatorRandom(options_.m_uSeed);
    auto random_ = [&generatorRandom](unsigned uLow, unsigned uHigh) -> unsigned {
        return uLow + static_cast<unsigned>(generatorRandom() % (uHigh - uLow + 1));
    };
    auto simple_ = [&]() -> std::string {
        const std::string stringConstant = std::to_string(random_(1, 9));
        switch (random_(0, 3)) {
        case 0:
            return "x = x + delta * " + stringConstant + ";";
        case 1:
            return "y = y + " + stringConstant + ";";
        case 2:
            return "z = z + x - y;";
        default:
            return "x = x - " + stringConstant + ";";
        }
    };
    // `delta` exists before the calls: the original leaves a new parameter behind as null
    std::string stringScript = "delta = 0\n";
    for (unsigned uFunction = 0; uFunction < options_.m_uFunctionCount; uFunction++) {
        stringScript += "function step_" + std::to_string(uFunction) + "( delta )\n";
        for (unsigned uStatement = 0; uStatement < options_.m_uStatementCount; uStatement++) {
            if (random_(0, 5) >= 4) {
                const unsigned uThreshold = random_(1, options_.m_uOuterIterations);
                stringScript += "   if delta < " + std::to_string(uThreshold) + "\n";
                stringScript +=
                    "      " + simple_() + "\n   else\n      " + simple_() + "\n   end\n";
            } else {
                stringScript += "   " + simple_() + "\n";
            }
        }
        stringScript += "end\n\n";
    }
    std::vector<unsigned> vectorOrder(options_.m_uFunctionCount);
    std::iota(vectorOrder.begin(), vectorOrder.end(), 0u);
    for (unsigned u = options_.m_uFunctionCount; u > 1; u--) {
        std::swap(vectorOrder[u - 1], vectorOrder[random_(0, u - 1)]);
    }
    stringScript += "x = 0;\ny = 0;\nz = 0;\n\n";
    stringScript += "for i = 1, i < " + std::to_string(options_.m_uOuterIterations + 1) + ", 1\n";
    for (unsigned uFunction : vectorOrder) {
        stringScript += "   step_" + std::to_string(uFunction) + "( i );\n";
    }
    stringScript += "   for j = 1, j < 11, 1\n      z = z + j;\n   end\n";
    stringScript += "   if x < 1000000\n      x = x + 1;\n   else\n      y = y + 1;\n   end\nend\n";
    return stringScript;
}

// ## generator 2: wide random coverage of the gd dialect -----------------------

class random_script {
public:
    explicit random_script(uint32_t uSeed) : m_generator(uSeed) {
    }

    std::string generate() {
        // parameters only shadow existing variables: the original leaves a new parameter
        // behind as null after the call, the fixed copy removes it
        std::string stringScript = "w = 3\ns = 'txt'\na = 1\nb = 2\nc = 3\ndelta = 4\n";
        m_uFunctionCount = pick(0, 4);
        for (unsigned uFunction = 0; uFunction < m_uFunctionCount; ++uFunction) {
            m_vectorParameter.clear();
            unsigned uParameterCount = pick(0, 3);
            static const char* ppbszParameter[] = {"a", "b", "x", "delta", "c"};
            std::string stringParameter;
            unsigned uFirstParameter = pick(0, 4);
            for (unsigned u = 0; u < uParameterCount; ++u) {
                std::string stringName =
                    ppbszParameter[(uFirstParameter + u) % 5]; // distinct names
                m_vectorParameter.push_back(stringName);
                stringParameter += (u == 0 ? "" : ", ") + stringName;
            }
            m_vectorParameterCount.push_back(uParameterCount);
            m_uCallableFunctionCount = uFunction; // only earlier functions, no recursion
            stringScript +=
                "function f" + std::to_string(uFunction) + "( " + stringParameter + " )\n";
            block(stringScript, 1, pick(1, 6), false);
            stringScript += "end\n";
        }
        m_vectorParameter.clear();
        m_uCallableFunctionCount = m_uFunctionCount;
        block(stringScript, 0, pick(3, 14), false);
        return stringScript;
    }

private:
    unsigned pick(unsigned uLow, unsigned uHigh) {
        return uLow + static_cast<unsigned>(m_generator() % (uHigh - uLow + 1));
    }

    // GD identifiers stop at digits, so serial numbers are spelled with letters
    std::string unique_name(const char* pbszPrefix) {
        unsigned uSerial = m_uLoopSerial++;
        return std::string(pbszPrefix) + char('a' + uSerial % 26) + char('a' + (uSerial / 26) % 26);
    }

    std::string variable() {
        static const char* ppbszVariable[] = {"x", "y", "z", "w", "s", "x", "y"};
        if (m_vectorParameter.empty() == false && pick(0, 2) == 0) {
            return m_vectorParameter[pick(0, static_cast<unsigned>(m_vectorParameter.size()) - 1)];
        }
        if (m_vectorLoopVariable.empty() == false && pick(0, 3) == 0) {
            return m_vectorLoopVariable.back();
        }
        if (pick(0, 600) == 0) {
            return "undefined_name";
        }
        if (pick(0, 200) == 0) {
            return "ext_value";
        }
        return ppbszVariable[pick(0, 6)];
    }

    std::string constant() {
        switch (pick(0, 9)) {
        case 0:
            return std::to_string(pick(0, 3)) + "." + std::to_string(pick(0, 99));
        case 1:
            // GD parses `-N` after `(` or `,` as a binary minus with no left operand
            // (stack underflow, UB), so negative constants are spelled `(0 - N)`.
            return "(0 - " + std::to_string(pick(1, 9)) + ")";
        case 2:
            return pick(0, 1) ? "'ab'" : "\"q\"";
        case 3:
            return "1"; // `true` is a variable in the original and a literal in the fixed copy
        default:
            return std::to_string(pick(0, 20));
        }
    }

    std::string operand(unsigned uDepth) {
        unsigned uKind = pick(0, uDepth > 1 ? 1 : 5);
        if (uKind == 0) {
            return variable();
        }
        if (uKind == 1) {
            return constant();
        }
        if (uKind == 2) {
            return "(" + expression(uDepth + 1) + ")";
        }
        if (uKind == 3) {
            static const char* ppbszMethod[] = {"abs", "min", "max", "sum", "str::length",
                "str::toupper", "coalesce", "is_null", "t::add_var", "t::set_x"};
            unsigned uMethod = pick(0, 9);
            if (uMethod == 8) {
                return "t::add_var('n" + std::to_string(pick(0, 3)) + "')";
            }
            if (uMethod == 9) {
                return "t::set_x(" + operand(uDepth + 1) + ")";
            }
            if (uMethod == 4 || uMethod == 5) {
                return std::string(ppbszMethod[uMethod]) + "(s)";
            }
            std::string stringCall = std::string(ppbszMethod[uMethod]) + "(" + operand(uDepth + 1);
            if (uMethod >= 1 && uMethod <= 3) {
                stringCall += ", " + operand(uDepth + 1);
            }
            return stringCall + ")";
        }
        if (uKind == 4 && pick(0, 6) == 0) {
            return "t::reverse_vars()";
        }
        return variable();
    }

    std::string expression(unsigned uDepth) {
        // no `+=` inside expressions: the original evaluates it as `+`, the fixed copy rejects it
        static const char* ppbszOperator[] = {"+", "-", "*", "/", "%", "<", "<=", ">",
            ">=", "==", "!=", "&&", "||", "&", "|", "+", "-", "+", "<", "-"};
        std::string stringExpression = operand(uDepth);
        unsigned uCount = pick(0, 3);
        unsigned uMultiplyCount = 0;
        // The fixed copy uses C precedence: & above |, both above && and ||, and
        // relational above equality. The original ranks & | && equally, binds || at
        // least as tight as | when it comes first, and ranks == with <. One chain never
        // mixes operators whose relative order changed, so both read it alike.
        std::string stringBitwise;
        bool bEquality = false;
        bool bRelational = false;
        for (unsigned u = 0; u < uCount; ++u) {
            std::string stringOperator = ppbszOperator[pick(0, 19)];
            std::string stringRight = operand(uDepth);
            if (stringOperator == "*") {
                if (++uMultiplyCount > 1) {
                    stringOperator = "+";
                }
            }
            if (stringOperator == "&" || stringOperator == "|" || stringOperator == "&&" ||
                stringOperator == "||") {
                if (stringBitwise.empty() == false && stringBitwise != stringOperator) {
                    stringOperator = "+";
                } else {
                    stringBitwise = stringOperator;
                }
            }
            const bool bIsEquality = stringOperator == "==" || stringOperator == "!=";
            const bool bIsRelational = stringOperator == "<" || stringOperator == "<=" ||
                                       stringOperator == ">" || stringOperator == ">=";
            if ((bIsEquality && bRelational) || (bIsRelational && bEquality)) {
                stringOperator = "-";
            } else {
                bEquality = bEquality || bIsEquality;
                bRelational = bRelational || bIsRelational;
            }
            if (stringOperator == "/" || stringOperator == "%") {
                stringRight = std::to_string(pick(1, 9)); // never divide by zero
            }
            stringExpression += " " + stringOperator + " " + stringRight;
        }
        return stringExpression;
    }

    // Keep integer values bounded so nothing overflows (signed overflow is UB).
    // The right-hand side is always parenthesized: GD's shunting-yard gives `=`
    // higher precedence than comparison, logical and bitwise operators, so
    // `x = 1 < 2` compiles to `x 1 = 2 <` and pops an empty stack (UB, crashes).
    std::string assignment() {
        std::string stringTarget = variable();
        bool bLoopVariable = false;
        for (const auto& stringLoop : m_vectorLoopVariable) {
            bLoopVariable = bLoopVariable || stringLoop == stringTarget;
        }
        if (stringTarget == "ext_value" || bLoopVariable) {
            stringTarget = "w"; // reassigning a loop variable could loop forever
        }
        if (pick(0, 4) == 0) {
            return stringTarget + " = (" + expression(0) + ")";
        }
        return stringTarget + " = (" + expression(0) + ") % 100003";
    }

    void block(std::string& stringScript, unsigned uDepth, unsigned uCount, bool bInLoop) {
        std::string stringIndent(uDepth * 3 + 3, ' ');
        for (unsigned u = 0; u < uCount; ++u) {
            unsigned uKind = pick(0, uDepth >= 3 ? 3 : 11);
            if (uKind <= 3) {
                stringScript += stringIndent + assignment() + "\n";
            } else if (uKind == 4) {
                stringScript +=
                    stringIndent + expression(0) + "\n"; // bare expression, sets the last value
            } else if (uKind == 5 || uKind == 6) {
                stringScript += stringIndent + "if " + expression(0) + "\n";
                block(stringScript, uDepth + 1, pick(1, 3), bInLoop);
                if (pick(0, 1)) {
                    stringScript += stringIndent + "else\n";
                    block(stringScript, uDepth + 1, pick(1, 3), bInLoop);
                }
                stringScript += stringIndent + "end\n";
            } else if (uKind == 7) {
                std::string stringVariable = unique_name("i"); // all variables are global
                m_vectorLoopVariable.push_back(stringVariable);
                std::string stringStep =
                    pick(0, 1) ? "1" : stringVariable + " = " + stringVariable + " + 2";
                stringScript += stringIndent + "for " + stringVariable + " = " +
                                std::to_string(pick(0, 2)) + ", " + stringVariable + " < " +
                                std::to_string(pick(1, 7)) + ", " + stringStep + "\n";
                block(stringScript, uDepth + 1, pick(1, 4), true);
                stringScript += stringIndent + "end\n";
                m_vectorLoopVariable.pop_back();
            } else if (uKind == 8) {
                std::string stringCounter = unique_name("k");
                stringScript += stringIndent + stringCounter + " = 0\n";
                stringScript += stringIndent + "while " + stringCounter + " < " +
                                std::to_string(pick(1, 6)) + "\n";
                stringScript +=
                    stringIndent + "   " + stringCounter + " = " + stringCounter + " + 1\n";
                block(stringScript, uDepth + 1, pick(1, 3), true);
                stringScript += stringIndent + "end\n";
            } else if (uKind == 9 && bInLoop) {
                stringScript += stringIndent + "if " + expression(0) + "\n";
                stringScript += stringIndent + (pick(0, 1) ? "   break\n" : "   continue\n");
                stringScript += stringIndent + "end\n";
            } else if (uKind == 10 && m_uCallableFunctionCount > 0) {
                unsigned uFunction = pick(0, m_uCallableFunctionCount - 1);
                std::string stringArgument;
                for (unsigned uArgument = 0; uArgument < m_vectorParameterCount[uFunction];
                    ++uArgument) {
                    stringArgument += (uArgument == 0 ? "" : ", ") + expression(1);
                }
                stringScript +=
                    stringIndent + "f" + std::to_string(uFunction) + "( " + stringArgument + " )\n";
            } else {
                stringScript += stringIndent + assignment() + "\n";
            }
        }
    }

    std::mt19937 m_generator;
    unsigned m_uFunctionCount = 0;
    unsigned m_uLoopSerial = 0;
    unsigned m_uCallableFunctionCount = 0;
    std::vector<unsigned> m_vectorParameterCount;
    std::vector<std::string> m_vectorParameter;
    std::vector<std::string> m_vectorLoopVariable;
};

// ## hand-written edge cases ---------------------------------------------------

const char* const ppbszEdgeCase_g[] = {
    "x = 1\nx += 1\n",
    "x = 1; y = 2; z = x + y",
    "q = 5\nq = q * 2\n",
    "x = undefined_name + 1\n",
    "x = ext_abc + 1\n",
    "x = 'a' + 1\ny = 1 + 'b'\nz = 1.5 + 2\n",
    "x = 10 / 4\ny = 10.0 / 4\nz = 10 % 3\nw = 7.5 % 2\n",
    "x = (1 < 2)\ny = ('a' < 'b')\nz = (true && false)\nw = (1 || 0)\n",
    "x = (3 & 5)\ny = (3 | 5)\nz = (1 == 1.0)\nw = null\n",
    "x = 5\nif x\n  y = 1\nend\nif 0\n  y = 2\nelse\n  y = 3\nend\n",
    "if x == 0\nbegin\n  y = 9\nend\nelse\n  y = 8\nend\n",
    "x = 0\nwhile x < 10\n  x = x + 1\n  if x == 3\n    continue\n  end\n  if x == 7\n    break\n  "
    "end\n  y = y + x\nend\n",
    "for i = 0, i < 5, i = i + 1\n  for j = 0, j < 3, 1\n    z = z + i * j\n  end\nend\n",
    "function f( a, b )\n  x = a + b\n  return\n  x = 99\nend\nf( 2, 3 )\ny = a\n",
    "function g( x )\n  x = x * 10\n  y = x\nend\nx = 4\ng( x + 1 )\n",
    "function h( a, a )\n  z = a\nend\nh( 1, 2 )\n",
    "function k()\n  x = x + 1\nend\nk()\nk()\nk()\n",
    "function m( a )\n  a = a + 1\n  n( a )\nend\nfunction n( b )\n  y = b\nend\nm( 5 )\n",
    "x = abs(0 - 5) + max(1, 9) + min(3, 4) + sum(1, 2, 3)\ny = str::length('hello')\nz = "
    "str::toupper('ab')\n",
    "x = t::add_var('fresh')\nfresh = fresh + 1\ny = fresh\n",
    "x = 5\ny = 6\nz = t::reverse_vars()\nx = x + 1\ny = y + 2\n",
    "x = t::set_x(42)\ny = x\n",
    "x = (1 + 2) * (3 + 4) - -2\ny = 2 * -3 + 1 - -4\n",
    "x = 1 ++ 2\n",
    "x = \n",
    "if\n",
    "end\n",
    "x = 9223372036854775807\ny = 99999999999999999999\n",
    "x = 1;; ;\n\n  ; y = 2\n",
    "x = 'multi; part'\ny = \"semi;colon\"\n",
    "x = 1\nx = x << 2\ny = 8 >> 1\n",
    "x = 1 ^ 3\n",
    "x = !1\n",
    "s = 'a'\nfor i = 0, i < 4, 1\n  s = s + 'b'\nend\n",
    "x = 2\nx = x + 1, y = 3\n",
    "unknown_function( 1 )\n",
    "x = if(1, 2, 3)\n",
};

const char* const ppbszLuaCase_g[] = {
    "x = 1\nif x < 2 then\n  x = x + 1\nelse\n  x = x + 2\nend\n",
    "x = 0\nfor i = 1, 10 do\n  x = x + i\nend\n",
    "x = 0\nwhile x < 5 do\n  x = x + 1\nend\n",
    "x = 0\nrepeat\n  x = x + 2\nuntil x > 7\n",
    "x = 3\nif x == 1 then\n  y = 1\nelseif x == 3 then\n  y = 3\nelse\n  y = 9\nend\n",
    "x = 1\nif x ~= 2 then\n  y = 5\nend\n",
};

} // namespace

int main(int argc, char** argv) {
    unsigned uCaseCount = argc > 1 ? static_cast<unsigned>(std::stoul(argv[1])) : 400;
    std::ostream& out_ = std::cout;
    out_ << std::unitbuf; // a crash must not hide the case that caused it

    unsigned uEdge = 0;
    for (const char* pbszCase : ppbszEdgeCase_g) {
        run_isolated_s(out_, "edge " + std::to_string(uEdge), pbszCase, enumDialect::eGd, false);
        run_isolated_s(
            out_, "edge+callback " + std::to_string(uEdge), pbszCase, enumDialect::eGd, true);
        ++uEdge;
    }
    unsigned uLua = 0;
    for (const char* pbszCase : ppbszLuaCase_g) {
        run_isolated_s(out_, "lua " + std::to_string(uLua++), pbszCase, enumDialect::eLua, false);
    }

    {
        script_options options_;
        run_isolated_s(
            out_, "forum large", generate_forum_script_s(options_), enumDialect::eGd, false);
        script_options optionsTiny;
        optionsTiny.m_uFunctionCount = 1;
        optionsTiny.m_uStatementCount = 2;
        optionsTiny.m_uOuterIterations = 10;
        run_isolated_s(
            out_, "forum tiny", generate_forum_script_s(optionsTiny), enumDialect::eGd, false);
    }

    std::mt19937 generatorShape(12345u);
    for (unsigned u = 0; u < uCaseCount / 4; ++u) {
        script_options options_;
        options_.m_uSeed = generatorShape();
        options_.m_uFunctionCount = 1 + generatorShape() % 12;
        options_.m_uStatementCount = 1 + generatorShape() % 10;
        options_.m_uOuterIterations = 1 + generatorShape() % 30;
        run_isolated_s(out_, "forum " + std::to_string(u), generate_forum_script_s(options_),
            enumDialect::eGd, false);
    }

    for (unsigned u = 0; u < uCaseCount; ++u) {
        random_script script_(1000u + u);
        std::string stringScript = script_.generate();
        run_isolated_s(out_, "random " + std::to_string(u) + "\n" + escape_s(stringScript),
            stringScript, enumDialect::eGd, (u % 3) == 0);
    }

    return 0;
}
