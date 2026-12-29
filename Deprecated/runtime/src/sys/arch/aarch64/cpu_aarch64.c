/* ==============================================================================
 * TheFlux Runtime: AArch64 (ARM64) CPU & Extended ISA Probe
 * Source: runtime/src/sys/arch/aarch64/cpu_aarch64.c
 * ============================================================================== */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#if defined(__linux__)
#include <sys/auxv.h>
#endif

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
    if (vendor && vendor_sz > 0) snprintf(vendor, vendor_sz, "ARM/AArch64");
    if (brand && brand_sz > 0) snprintf(brand, brand_sz, "AArch64 Processor");
    *out_family = 8;
    *out_model = 0;
    *out_stepping = 0;
    *out_mhz = 0;
    if (isa_buf && isa_sz > 0) isa_buf[0] = '\0';

    _append_isa(isa_buf, isa_sz, "AArch64");
    _append_isa(isa_buf, isa_sz, "NEON/ASIMD");

#if defined(__linux__)
    unsigned long hwcap = getauxval(AT_HWCAP);
    unsigned long hwcap2 = getauxval(AT_HWCAP2);
    if (hwcap & (1UL << 3))  _append_isa(isa_buf, isa_sz, "AES");
    if (hwcap & (1UL << 6))  _append_isa(isa_buf, isa_sz, "SHA2");
    if (hwcap & (1UL << 7))  _append_isa(isa_buf, isa_sz, "CRC32");
    if (hwcap & (1UL << 8))  _append_isa(isa_buf, isa_sz, "ATOMICS/LSE");
    if (hwcap & (1UL << 20)) _append_isa(isa_buf, isa_sz, "DOTPROD");
    if (hwcap & (1UL << 22)) _append_isa(isa_buf, isa_sz, "SVE");
    if (hwcap2 & (1UL << 1)) _append_isa(isa_buf, isa_sz, "SVE2");

    FILE *f = fopen("/proc/cpuinfo", "r");
    if (f) {
        char line[256];
        while (fgets(line, sizeof(line), f)) {
            if (strncmp(line, "CPU implementer", 15) == 0) {
                char *col = strchr(line, ':');
                if (col) {
                    int imp = (int)strtol(col + 1, NULL, 0);
                    if (imp == 0x41) snprintf(vendor, vendor_sz, "ARM Ltd");
                    else if (imp == 0x61) snprintf(vendor, vendor_sz, "Apple");
                    else if (imp == 0x51) snprintf(vendor, vendor_sz, "Qualcomm");
                    else if (imp == 0xc0) snprintf(vendor, vendor_sz, "Ampere");
                }
            } else if (strncmp(line, "CPU architecture", 16) == 0) {
                char *col = strchr(line, ':');
                if (col) *out_family = atoi(col + 1);
            } else if (strncmp(line, "CPU part", 8) == 0) {
                char *col = strchr(line, ':');
                if (col) *out_model = (int)strtol(col + 1, NULL, 0);
            } else if (strncmp(line, "CPU revision", 12) == 0) {
                char *col = strchr(line, ':');
                if (col) *out_stepping = atoi(col + 1);
            }
        }
        fclose(f);
    }
#endif
}
