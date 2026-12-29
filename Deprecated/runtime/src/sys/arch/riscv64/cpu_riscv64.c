/* ==============================================================================
 * TheFlux Runtime: RISC-V 64 (RV64GC / RVV) CPU & Extended ISA Probe
 * Source: runtime/src/sys/arch/riscv64/cpu_riscv64.c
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
    if (vendor && vendor_sz > 0) snprintf(vendor, vendor_sz, "RISC-V");
    if (brand && brand_sz > 0) snprintf(brand, brand_sz, "RISC-V 64-bit Processor");
    *out_family = 64;
    *out_model = 0;
    *out_stepping = 0;
    *out_mhz = 0;
    if (isa_buf && isa_sz > 0) isa_buf[0] = '\0';

    _append_isa(isa_buf, isa_sz, "RV64GC");

#if defined(__linux__)
    unsigned long hwcap = getauxval(AT_HWCAP);
    if (hwcap & (1UL << ('V' - 'A'))) _append_isa(isa_buf, isa_sz, "RVV");

    FILE *f = fopen("/proc/cpuinfo", "r");
    if (f) {
        char line[256];
        while (fgets(line, sizeof(line), f)) {
            if (strncmp(line, "uarch", 5) == 0) {
                char *col = strchr(line, ':');
                if (col) {
                    col++;
                    while (*col == ' ' || *col == '\t') col++;
                    size_t ln = strlen(col);
                    while (ln > 0 && (col[ln - 1] == '\n' || col[ln - 1] == '\r')) col[--ln] = '\0';
                    if (col[0]) snprintf(brand, brand_sz, "%s", col);
                }
            } else if (strncmp(line, "isa", 3) == 0 && (line[3] == ' ' || line[3] == '\t' || line[3] == ':')) {
                char *col = strchr(line, ':');
                if (col) {
                    if (strstr(col, "_zba")) _append_isa(isa_buf, isa_sz, "Zba");
                    if (strstr(col, "_zbb")) _append_isa(isa_buf, isa_sz, "Zbb");
                    if (strstr(col, "_zbc")) _append_isa(isa_buf, isa_sz, "Zbc");
                    if (strstr(col, "_zbs")) _append_isa(isa_buf, isa_sz, "Zbs");
                }
            }
        }
        fclose(f);
    }
#endif
}
