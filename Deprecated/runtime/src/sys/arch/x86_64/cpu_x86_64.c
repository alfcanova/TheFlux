/* ==============================================================================
 * TheFlux Runtime: x86_64 CPU & Extended ISA Probe (CPUID / XGETBV)
 * Source: runtime/src/sys/arch/x86_64/cpu_x86_64.c
 * ============================================================================== */

#include <stdio.h>
#include <string.h>
#include <stdint.h>

#if defined(_WIN32) && defined(_MSC_VER)
#include <intrin.h>
#else
#include <cpuid.h>
#endif

static void _x86_cpuid(uint32_t leaf, uint32_t subleaf, uint32_t out[4]) {
#if defined(_WIN32) && defined(_MSC_VER)
    int regs[4] = {0, 0, 0, 0};
    __cpuidex(regs, (int)leaf, (int)subleaf);
    out[0] = (uint32_t)regs[0];
    out[1] = (uint32_t)regs[1];
    out[2] = (uint32_t)regs[2];
    out[3] = (uint32_t)regs[3];
#else
    uint32_t a = 0, b = 0, c = 0, d = 0;
    __cpuid_count(leaf, subleaf, a, b, c, d);
    out[0] = a; out[1] = b; out[2] = c; out[3] = d;
#endif
}

static uint64_t _x86_xgetbv0(void) {
#if defined(_WIN32) && defined(_MSC_VER)
    return _xgetbv(0);
#else
    uint32_t eax = 0, edx = 0;
    __asm__ volatile("xgetbv" : "=a"(eax), "=d"(edx) : "c"(0));
    return ((uint64_t)edx << 32) | eax;
#endif
}

static void _append_isa(char *dst, size_t dst_sz, const char *feat) {
    if (!dst || !feat || !*feat || dst_sz == 0) return;
    size_t cur = strlen(dst);
    size_t flen = strlen(feat);
    if (cur > 0) {
        if (cur + 2 + flen + 1 >= dst_sz) return;
        strcat(dst, ", ");
    } else {
        if (flen + 1 >= dst_sz) return;
    }
    strcat(dst, feat);
}

void flux_arch_probe_cpu(
    char *vendor, size_t vendor_sz,
    char *brand, size_t brand_sz,
    int *out_family, int *out_model, int *out_stepping,
    int *out_mhz,
    char *isa_buf, size_t isa_sz
) {
    if (isa_buf && isa_sz > 0) isa_buf[0] = '\0';

    uint32_t r[4] = {0, 0, 0, 0};
    _x86_cpuid(0, 0, r);
    uint32_t max_leaf = r[0];

    if (vendor && vendor_sz >= 13) {
        memcpy(vendor + 0, &r[1], 4);
        memcpy(vendor + 4, &r[3], 4);
        memcpy(vendor + 8, &r[2], 4);
        vendor[12] = '\0';
    }

    int fam = 0, mod = 0, step = 0, has_osxsave = 0;
    uint32_t l1_ecx = 0, l1_edx = 0;
    if (max_leaf >= 1) {
        _x86_cpuid(1, 0, r);
        uint32_t eax = r[0];
        l1_ecx = r[2];
        l1_edx = r[3];
        step = (int)(eax & 0xFu);
        int base_mod = (int)((eax >> 4) & 0xFu);
        int base_fam = (int)((eax >> 8) & 0xFu);
        int ext_mod = (int)((eax >> 16) & 0xFu);
        int ext_fam = (int)((eax >> 20) & 0xFFu);
        fam = (base_fam == 0xF) ? (base_fam + ext_fam) : base_fam;
        mod = (base_fam == 0x6 || base_fam == 0xF) ? ((ext_mod << 4) | base_mod) : base_mod;
        has_osxsave = (l1_ecx & (1u << 27)) ? 1 : 0;
    }
    *out_family = fam;
    *out_model = mod;
    *out_stepping = step;

    int mhz = 0;
    if (max_leaf >= 0x16) {
        _x86_cpuid(0x16, 0, r);
        mhz = (int)(r[0] & 0xFFFFu);
    }
    *out_mhz = mhz;

    uint32_t ext_r[4] = {0, 0, 0, 0};
    _x86_cpuid(0x80000000u, 0, ext_r);
    if (ext_r[0] >= 0x80000004u && brand && brand_sz >= 49) {
        for (uint32_t i = 0; i < 3; i++) {
            _x86_cpuid(0x80000002u + i, 0, r);
            memcpy(brand + i * 16, r, 16);
        }
        brand[48] = '\0';
        size_t blen = strlen(brand);
        while (blen > 0 && brand[blen - 1] == ' ') brand[--blen] = '\0';
        char *bp = brand;
        while (*bp == ' ') bp++;
        if (bp != brand) memmove(brand, bp, strlen(bp) + 1);
    } else if (brand && brand_sz > 0) {
        snprintf(brand, brand_sz, "%s", (vendor && vendor[0]) ? vendor : "x86_64 CPU");
    }

    uint64_t xcr0 = has_osxsave ? _x86_xgetbv0() : 0;
    int os_avx = has_osxsave && ((xcr0 & 0x6u) == 0x6u);
    int os_avx512 = os_avx && ((xcr0 & 0xE0u) == 0xE0u);

    if (l1_edx & (1u << 25)) _append_isa(isa_buf, isa_sz, "SSE");
    if (l1_edx & (1u << 26)) _append_isa(isa_buf, isa_sz, "SSE2");
    if (l1_ecx & (1u << 0))  _append_isa(isa_buf, isa_sz, "SSE3");
    if (l1_ecx & (1u << 9))  _append_isa(isa_buf, isa_sz, "SSSE3");
    if (l1_ecx & (1u << 19)) _append_isa(isa_buf, isa_sz, "SSE4.1");
    if (l1_ecx & (1u << 20)) _append_isa(isa_buf, isa_sz, "SSE4.2");
    if (l1_ecx & (1u << 23)) _append_isa(isa_buf, isa_sz, "POPCNT");
    if (l1_ecx & (1u << 25)) _append_isa(isa_buf, isa_sz, "AES");

    if (os_avx && (l1_ecx & (1u << 28))) _append_isa(isa_buf, isa_sz, "AVX");
    if (os_avx && (l1_ecx & (1u << 12))) _append_isa(isa_buf, isa_sz, "FMA");
    if (os_avx && (l1_ecx & (1u << 29))) _append_isa(isa_buf, isa_sz, "F16C");

    if (max_leaf >= 7) {
        _x86_cpuid(7, 0, r);
        uint32_t l7_ebx = r[1];
        uint32_t l7_ecx = r[2];
        if (l7_ebx & (1u << 3))  _append_isa(isa_buf, isa_sz, "BMI1");
        if (l7_ebx & (1u << 8))  _append_isa(isa_buf, isa_sz, "BMI2");
        if (os_avx && (l7_ebx & (1u << 5))) _append_isa(isa_buf, isa_sz, "AVX2");
        if (l7_ebx & (1u << 29)) _append_isa(isa_buf, isa_sz, "SHA");
        if (os_avx512 && (l7_ebx & (1u << 16))) _append_isa(isa_buf, isa_sz, "AVX512F");
        if (os_avx512 && (l7_ebx & (1u << 17))) _append_isa(isa_buf, isa_sz, "AVX512DQ");
        if (os_avx512 && (l7_ebx & (1u << 30))) _append_isa(isa_buf, isa_sz, "AVX512BW");
        if (os_avx512 && (l7_ebx & (1u << 31))) _append_isa(isa_buf, isa_sz, "AVX512VL");
        if (os_avx512 && (l7_ecx & (1u << 11))) _append_isa(isa_buf, isa_sz, "AVX512_VNNI");
    }
}
