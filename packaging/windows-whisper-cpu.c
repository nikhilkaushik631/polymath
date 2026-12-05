/* Probe the requirements of MSVC /arch:AVX2 from a baseline x64 binary. */
#include <immintrin.h>
#include <intrin.h>
#include <stdio.h>

static int supports_whisper_avx2(void) {
    int registers[4];
    const unsigned leaf1_ecx =
        (1u << 0) | (1u << 9) | (1u << 12) | (1u << 19) | (1u << 20) |
        (1u << 22) | (1u << 23) | (1u << 26) | (1u << 27) | (1u << 28) | (1u << 29);
    const unsigned leaf7_ebx = (1u << 3) | (1u << 5) | (1u << 8);

    __cpuid(registers, 0);
    if ((unsigned)registers[0] < 7u) return 0;

    /* SSE3, SSSE3, FMA3, SSE4.1/4.2, MOVBE, POPCNT, XSAVE/OSXSAVE, AVX, F16C. */
    __cpuid(registers, 1);
    if (((unsigned)registers[2] & leaf1_ecx) != leaf1_ecx) return 0;
    /* XGETBV is valid after the XSAVE and OSXSAVE tests above. */
    if ((_xgetbv(0) & 6u) != 6u) return 0; /* OS saves both XMM and YMM state. */

    __cpuidex(registers, 7, 0);
    if (((unsigned)registers[1] & leaf7_ebx) != leaf7_ebx) return 0; /* BMI1, AVX2, BMI2. */

    __cpuid(registers, (int)0x80000000u);
    if ((unsigned)registers[0] < 0x80000001u) return 0;
    __cpuid(registers, (int)0x80000001u);
    return ((unsigned)registers[2] & (1u << 5)) != 0; /* LZCNT. */
}

int main(void) {
    const int supported = supports_whisper_avx2();
    puts(supported ? "polymath-whisper-avx2-ok" : "polymath-whisper-avx2-unavailable");
    return supported ? 0 : 1;
}
