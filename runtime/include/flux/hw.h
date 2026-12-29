/* ==============================================================================
 * TheFlux Native Compiler Runtime: Hardware & ISA Probe Intrinsics
 * Header: runtime/include/flux/hw.h
 * ============================================================================== */

#ifndef FLUX_HW_H
#define FLUX_HW_H

#ifdef __cplusplus
extern "C" {
#endif

char *flux_std_hw_os_info(void);
char *flux_std_hw_cpu_info(void);
char *flux_std_hw_cpu_isa(void);
char *flux_std_hw_mem_info(void);
char *flux_std_hw_disks(void);
char *flux_std_hw_usb_devices(void);
char *flux_std_hw_net_adapters(void);
char *flux_std_hw_gpu_devices(void);
char *flux_std_hw_opt_flags(const char *mode);

#ifdef __cplusplus
}
#endif

#endif /* FLUX_HW_H */
