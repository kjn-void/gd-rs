// Minimal reproducers for defects in gd::expression::code (GD 99f5ec6).
// Each case runs in a child process, so a crash is reported instead of ending the run.
// See ../BUGS.md for the analysis of every case.
#include <csignal>
#include <cstring>
#include <iostream>
#include <sys/wait.h>
#include <unistd.h>
#include "expression/gd_expression_code.h"
#include "expression/gd_expression_method_01.h"
using namespace gd::expression;

static void run(const char* name, const std::string& src, bool lua = false) {
    std::cout << "### " << name << "\n"
              << src << (src.back() == '\n' ? "" : "\n") << "---\n"
              << std::flush;
    pid_t p = fork();
    if (p == 0) {
        alarm(3);
        runtime r;
        r.add({(unsigned)uMethodDefaultSize_g, pmethodDefault_g, ""});
        r.add({(unsigned)uMethodStringSize_g, pmethodString_g, "str"});
        r.add("x", int64_t(0));
        r.add("y", int64_t(0));
        r.add("z", int64_t(0));
        code c;
        try {
            auto [ok, err] = lua ? c.compile_lua(src, r) : c.compile(src, r);
            std::cout << "compile: " << ok << " " << err << "\n";
            if (ok) {
                value v;
                auto e = c.execute(r, &v);
                std::cout << "execute: " << e.first << " " << e.second << " last=" << v.index()
                          << ":" << v.as_string() << "\n";
            }
        } catch (const std::exception& e) {
            std::cout << "EXCEPTION: " << e.what() << "\n";
        }
        for (auto& [n, v] : r.m_vectorVariable) {
            std::cout << "  " << n << " = " << v.index() << ":" << value(v).as_string() << "\n";
        }
        for (auto& e : r.m_stringError) {
            std::cout << "  error: " << e << "\n";
        }
        std::cout << std::flush;
        _exit(0);
    }
    int st = 0;
    waitpid(p, &st, 0);
    if (WIFSIGNALED(st)) {
        std::cout << "CRASHED with signal " << WTERMSIG(st) << " (" << strsignal(WTERMSIG(st))
                  << ")\n";
    }
    std::cout << "\n";
}

int main() {
    run("assign-precedence-less", "x = 1 < 2");
    run("assign-precedence-equal", "x = 1 == 1");
    run("assign-precedence-and", "x = 1 && 1");
    run("assign-precedence-parens-ok", "x = (1 < 2)");
    run("unary-minus-after-paren", "x = (-3)");
    run("unary-minus-method-arg", "x = abs(-5)");
    run("unary-minus-second-arg", "x = max(1, -9)");
    run("unary-minus-after-op-ok", "x = 1 - -2");
    run("unary-minus-on-variable", "y = 4\nx = -y\n");
    run("unary-minus-on-parenthesis", "x = -(1 + 2)\n");
    run("logical-or-before-bitwise-or", "x = (1 || 0 | 2)\n");
    run("tilde-ignored", "x = ~5\n");
    run("empty-call-steals-operand", "x = 5 + sum()\n");
    run("lua-line-comment", "x = 1 -- comment\ny = 2\n", true);
    run("plus-plus", "x = 1 ++ 2");
    run("add-assign-noop", "x = 1\nx += 5\n");
    run("minus-assign-noop", "x = 10\nx -= 3\n");
    run("shift-left-is-less", "x = (1 << 4)");
    run("shift-right-is-greater", "x = (8 >> 1)");
    run("xor-throws", "x = (1 ^ 3)");
    run("not-throws", "x = !1");
    run("unknown-method-calls-neighbour", "x = abz(5)");
    run("unknown-method-before-all", "x = aaa(5)");
    run("identifier-digits", "i1 = 5\ny = i1\n");
    run("true-is-variable", "x = true\n");
    run("division-by-zero", "x = 7 / 0\n");
    run("modulo-by-zero", "x = 7 % 0\n");
    run("int-overflow", "x = 9223372036854775807 + 1\n");
    run("param-leaks-as-null", "function f( a )\n  x = a\nend\nf( 3 )\ny = a\n");
    run("duplicate-params", "function h( a, a )\n  z = a\nend\nh( 1, 2 )\n");
    run("hash-comment", "# comment\nx = 1\n");
    run("assign-in-condition", "x = 0\nif x = 5\n  y = 1\nend\n");
    {
        // compile() with a function, then compile_lua() on the same code object
        std::cout << "### compile-lua-keeps-old-functions\n---\n";
        runtime r;
        r.add({(unsigned)uMethodDefaultSize_g, pmethodDefault_g, ""});
        r.add("x", int64_t(0));
        code c;
        c.compile(std::string("function f( a )\n  x = a\nend\n"), r);
        size_t uBefore = c.m_vectorFunction.size();
        auto [ok, err] = c.compile_lua(std::string("x = 1\n"), r);
        std::cout << "functions after compile(): " << uBefore
                  << ", after compile_lua(): " << c.m_vectorFunction.size() << " (ok=" << ok
                  << ")\n\n";
    }
    run("lua-not-equal", "x = 1\nif x ~= 2 then\n  y = 5\nend\n", true);
    run("lua-for", "x = 0\nfor i = 1, 3 do\n  x = x + i\nend\n", true);
}
