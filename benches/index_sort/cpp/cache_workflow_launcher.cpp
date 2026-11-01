// Give C++ and Rust identical scheduling without unsafe Rust or private APIs.
#include <cstdio>
#include <cstdlib>
#include <unistd.h>
#if defined(__linux__)
#include <sched.h>
#endif

int main(int argc, char** argv) {
    if (argc < 3) return 2;
#if defined(__APPLE__)
    std::puts("# affinity=none qos=inherited");
#else
    const auto cpu = std::strtoul(argv[1], nullptr, 10);
    if (cpu >= CPU_SETSIZE) return 2;
    cpu_set_t mask;
    CPU_ZERO(&mask);
    CPU_SET(cpu, &mask);
    if (sched_setaffinity(0, sizeof(mask), &mask) != 0) return 1;
    std::printf("# cpu=%lu\n", cpu);
#endif
    std::fflush(stdout);
    execvp(argv[2], argv + 2);
    return 1;
}
