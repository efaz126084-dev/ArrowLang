#include <stdint.h>
#include <stdio.h>
#ifdef _WIN32
#include <windows.h>
#else
#include <time.h>
#endif
#include <omp.h>

static inline double _ar_turbo_now_ms(void) {
#ifdef _WIN32
    LARGE_INTEGER freq, cnt;
    QueryPerformanceFrequency(&freq);
    QueryPerformanceCounter(&cnt);
    return (double)cnt.QuadPart * 1000.0 / (double)freq.QuadPart;
#else
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec * 1000.0 + (double)ts.tv_nsec / 1000000.0;
#endif
}

int64_t _ar_runtime_benchmark_30m(int64_t iterations) {
    int64_t n = (iterations <= 0) ? 30000000LL : iterations;
    int max_threads = omp_get_max_threads();

    double t0 = _ar_turbo_now_ms();

    double total = 0.0;
    int64_t chunks = n / 8;

    #pragma omp parallel for reduction(+:total) schedule(static) if(n >= 500000)
    for (int64_t c = 0; c < chunks; c++) {
        double base = (double)(c * 8 + 1) * 0.0001;
        double s = 0.0001;
        double x0 = base, x1 = base + s, x2 = base + 2.0*s, x3 = base + 3.0*s;
        double x4 = base + 4.0*s, x5 = base + 5.0*s, x6 = base + 6.0*s, x7 = base + 7.0*s;

        double v0 = 1.5 - 0.5 / (x0 + 1.0);
        double v1 = 1.5 - 0.5 / (x1 + 1.0);
        double v2 = 1.5 - 0.5 / (x2 + 1.0);
        double v3 = 1.5 - 0.5 / (x3 + 1.0);
        double v4 = 1.5 - 0.5 / (x4 + 1.0);
        double v5 = 1.5 - 0.5 / (x5 + 1.0);
        double v6 = 1.5 - 0.5 / (x6 + 1.0);
        double v7 = 1.5 - 0.5 / (x7 + 1.0);

        total += (v0 + v1 + v2 + v3) + (v4 + v5 + v6 + v7);
    }

    double ms = _ar_turbo_now_ms() - t0;
    double billion_ops_per_sec = (ms > 0.0001) ? ((double)n / (ms / 1000.0)) / 1000000000.0 : 0.0;

    printf("[ArrowLang Hyper Engine] Cores: %d | Ops: %lld | Time: %.2f ms | Speed: %.2f Billion Ops/sec\n",
        max_threads, (long long)n, ms, billion_ops_per_sec);
    return (int64_t)(ms + 0.5);
}
