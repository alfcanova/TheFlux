/* ==============================================================================
 * TheFlux Native Compiler Runtime: Hardware, OS & Extended ISA Probe
 * Source: runtime/src/sys/hw_probe.c
 * ============================================================================== */

#include "flux/hw.h"
#include "flux/sys.h"
#include "flux/intrinsics.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

extern int64_t flux_std_os_cpu_count(void);
extern char *flux_std_os_arch(void);
extern char *flux_std_os_family(void);

#if defined(_WIN32)
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#include <winsock2.h>
#include <windows.h>
#else
#include <unistd.h>
#include <dirent.h>
#include <sys/statvfs.h>
#if defined(__linux__)
#include <sys/sysinfo.h>
#include <sys/auxv.h>
#include <dlfcn.h>
#endif
#if defined(__APPLE__)
#include <sys/sysctl.h>
#endif
#endif

/* Dynamic string builder helper */
typedef struct {
    char *buf;
    size_t len;
    size_t cap;
} HwStrBuf;

static void _sb_init(HwStrBuf *sb) {
    sb->cap = 512;
    sb->len = 0;
    sb->buf = (char *)malloc(sb->cap);
    if (sb->buf) sb->buf[0] = '\0';
}

static void _sb_append_n(HwStrBuf *sb, const char *s, size_t n) {
    if (!sb->buf || !s || n == 0) return;
    if (sb->len + n + 1 > sb->cap) {
        size_t ncap = sb->cap * 2;
        while (ncap < sb->len + n + 1) ncap *= 2;
        char *nb = (char *)realloc(sb->buf, ncap);
        if (!nb) return;
        sb->buf = nb;
        sb->cap = ncap;
    }
    memcpy(sb->buf + sb->len, s, n);
    sb->len += n;
    sb->buf[sb->len] = '\0';
}

static void _sb_append(HwStrBuf *sb, const char *s) {
    if (s) _sb_append_n(sb, s, strlen(s));
}

static void _sb_append_sep(HwStrBuf *sb, const char *sep, const char *item) {
    if (!item || !*item) return;
    if (sb->len > 0) _sb_append(sb, sep);
    _sb_append(sb, item);
}

static char *_sb_finish(HwStrBuf *sb, const char *fallback) {
    if (!sb->buf) return strdup(fallback ? fallback : "");
    if (sb->len == 0 && fallback) {
        free(sb->buf);
        return strdup(fallback);
    }
    return sb->buf;
}

static void _trim_in_place(char *s) {
    if (!s) return;
    size_t n = strlen(s);
    while (n > 0 && (s[n - 1] == ' ' || s[n - 1] == '\t' || s[n - 1] == '\r' || s[n - 1] == '\n')) {
        s[--n] = '\0';
    }
    char *p = s;
    while (*p == ' ' || *p == '\t' || *p == '\r' || *p == '\n') p++;
    if (p != s) memmove(s, p, strlen(p) + 1);
}

/* =========================================================================
 * Detailed OS Identification (Windows 11/10/8/7 + Service Pack / Linux / macOS)
 * ========================================================================= */

char *flux_std_hw_os_info(void) {
    char *arch = flux_std_os_arch();
    char *fam = flux_std_os_family();
    int log_c = (int)flux_std_os_cpu_count();
    char out[512];

#if defined(_WIN32)
    typedef struct _RTL_OSVERSIONINFOEXW_FLUX {
        ULONG dwOSVersionInfoSize;
        ULONG dwMajorVersion;
        ULONG dwMinorVersion;
        ULONG dwBuildNumber;
        ULONG dwPlatformId;
        WCHAR szCSDVersion[128];
        USHORT wServicePackMajor;
        USHORT wServicePackMinor;
        USHORT wSuiteMask;
        BYTE wProductType;
        BYTE wReserved;
    } RTL_OSVERSIONINFOEXW_FLUX;
    typedef LONG (WINAPI *PFN_RtlGetVersion)(RTL_OSVERSIONINFOEXW_FLUX*);

    ULONG maj = 0, min = 0, bld = 0;
    USHORT sp_maj = 0;
    BYTE prod_type = 1;
    char sp_str[128] = {0};

    HMODULE hNt = GetModuleHandleA("ntdll.dll");
    if (hNt) {
        PFN_RtlGetVersion pRtlGetVer = (PFN_RtlGetVersion)GetProcAddress(hNt, "RtlGetVersion");
        if (pRtlGetVer) {
            RTL_OSVERSIONINFOEXW_FLUX vi;
            memset(&vi, 0, sizeof(vi));
            vi.dwOSVersionInfoSize = sizeof(vi);
            if (pRtlGetVer(&vi) == 0) {
                maj = vi.dwMajorVersion;
                min = vi.dwMinorVersion;
                bld = vi.dwBuildNumber;
                sp_maj = vi.wServicePackMajor;
                prod_type = vi.wProductType;
                if (vi.szCSDVersion[0]) {
                    WideCharToMultiByte(CP_UTF8, 0, vi.szCSDVersion, -1, sp_str, sizeof(sp_str) - 1, NULL, NULL);
                }
            }
        }
    }

    char edition[64] = {0};
    char disp_ver[64] = {0};
    HKEY hKey = NULL;
    if (RegOpenKeyExA(HKEY_LOCAL_MACHINE, "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", 0, KEY_READ, &hKey) == ERROR_SUCCESS) {
        DWORD sz = sizeof(edition) - 1;
        RegQueryValueExA(hKey, "EditionID", NULL, NULL, (LPBYTE)edition, &sz);
        sz = sizeof(disp_ver) - 1;
        if (RegQueryValueExA(hKey, "DisplayVersion", NULL, NULL, (LPBYTE)disp_ver, &sz) != ERROR_SUCCESS || !disp_ver[0]) {
            sz = sizeof(disp_ver) - 1;
            RegQueryValueExA(hKey, "ReleaseId", NULL, NULL, (LPBYTE)disp_ver, &sz);
        }
        if (bld == 0) {
            char bbuf[32] = {0};
            sz = sizeof(bbuf) - 1;
            if (RegQueryValueExA(hKey, "CurrentBuildNumber", NULL, NULL, (LPBYTE)bbuf, &sz) == ERROR_SUCCESS) {
                bld = (ULONG)atoi(bbuf);
            }
        }
        RegCloseKey(hKey);
    }

    const char *win_name = "Windows";
    if (maj == 10) {
        if (prod_type != 1) {
            win_name = (bld >= 26100) ? "Windows Server 2025" : (bld >= 20348) ? "Windows Server 2022" : (bld >= 17763) ? "Windows Server 2019" : "Windows Server 2016";
        } else {
            win_name = (bld >= 22000) ? "Windows 11" : "Windows 10";
        }
    } else if (maj == 6 && min == 3) {
        win_name = (prod_type == 1) ? "Windows 8.1" : "Windows Server 2012 R2";
    } else if (maj == 6 && min == 2) {
        win_name = (prod_type == 1) ? "Windows 8" : "Windows Server 2012";
    } else if (maj == 6 && min == 1) {
        win_name = (prod_type == 1) ? "Windows 7" : "Windows Server 2008 R2";
    } else if (maj == 6 && min == 0) {
        win_name = (prod_type == 1) ? "Windows Vista" : "Windows Server 2008";
    } else if (maj == 5 && (min == 1 || min == 2)) {
        win_name = "Windows XP";
    }

    char sp_final[128];
    if (sp_str[0]) {
        snprintf(sp_final, sizeof(sp_final), "%s", sp_str);
    } else if (sp_maj > 0) {
        snprintf(sp_final, sizeof(sp_final), "Service Pack %u", (unsigned)sp_maj);
    } else {
        snprintf(sp_final, sizeof(sp_final), "Nenhum");
    }

    snprintf(
        out,
        sizeof(out),
        "Sistema=%s%s%s | Versao=%s (Build %lu) | ServicePack=%s | Arquitetura=%s | Familia=%s | CPUsLogicas=%d",
        win_name,
        edition[0] ? " " : "",
        edition,
        disp_ver[0] ? disp_ver : "N/A",
        (unsigned long)bld,
        sp_final,
        arch ? arch : "unknown",
        fam ? fam : "windows",
        log_c
    );
#elif defined(__linux__)
    char pretty[128] = "Linux";
    FILE *f = fopen("/etc/os-release", "r");
    if (f) {
        char line[256];
        while (fgets(line, sizeof(line), f)) {
            if (strncmp(line, "PRETTY_NAME=", 12) == 0) {
                char *v = line + 12;
                _trim_in_place(v);
                if (v[0] == '"') {
                    v++;
                    size_t ln = strlen(v);
                    if (ln > 0 && v[ln - 1] == '"') v[ln - 1] = '\0';
                }
                snprintf(pretty, sizeof(pretty), "%s", v);
                break;
            }
        }
        fclose(f);
    }
    snprintf(
        out,
        sizeof(out),
        "Sistema=%s | ServicePack=N/A | Arquitetura=%s | Familia=%s | CPUsLogicas=%d",
        pretty,
        arch ? arch : "unknown",
        fam ? fam : "posix",
        log_c
    );
#else
    snprintf(
        out,
        sizeof(out),
        "Sistema=macOS/Darwin | ServicePack=N/A | Arquitetura=%s | Familia=%s | CPUsLogicas=%d",
        arch ? arch : "unknown",
        fam ? fam : "posix",
        log_c
    );
#endif
    if (arch) free(arch);
    if (fam) free(fam);
    return strdup(out);
}

/* =========================================================================
 * CPU / ISA Detection (Delegated to runtime/src/sys/arch/<arch>/cpu_*.c)
 * ========================================================================= */

extern void flux_arch_probe_cpu(
    char *vendor, size_t vendor_sz,
    char *brand, size_t brand_sz,
    int *out_family, int *out_model, int *out_stepping,
    int *out_mhz,
    char *isa_buf, size_t isa_sz
);

static void _get_core_counts(int *out_phys, int *out_log) {
    int phys = 0;
    int log_c = (int)flux_std_os_cpu_count();
#if defined(_WIN32)
    DWORD len = 0;
    GetLogicalProcessorInformationEx(RelationProcessorCore, NULL, &len);
    if (len > 0) {
        uint8_t *buf = (uint8_t *)malloc(len);
        if (buf) {
            if (GetLogicalProcessorInformationEx(RelationProcessorCore, (PSYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX)buf, &len)) {
                DWORD off = 0;
                while (off < len) {
                    PSYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX info =
                        (PSYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX)(buf + off);
                    if (info->Relationship == RelationProcessorCore) phys++;
                    if (info->Size == 0) break;
                    off += info->Size;
                }
            }
            free(buf);
        }
    }
#elif defined(__linux__)
    FILE *f = fopen("/proc/cpuinfo", "r");
    if (f) {
        char line[256];
        int cpu_cores = 0;
        while (fgets(line, sizeof(line), f)) {
            if (strncmp(line, "cpu cores", 9) == 0) {
                char *col = strchr(line, ':');
                if (col) {
                    cpu_cores = atoi(col + 1);
                    if (cpu_cores > 0) break;
                }
            }
        }
        fclose(f);
        if (cpu_cores > 0) phys = cpu_cores;
    }
#endif
    if (phys <= 0) phys = log_c;
    *out_phys = phys;
    *out_log = log_c;
}

static int _get_fallback_mhz(void) {
#if defined(_WIN32)
    HKEY hKey = NULL;
    if (RegOpenKeyExA(HKEY_LOCAL_MACHINE, "HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0", 0, KEY_READ, &hKey) == ERROR_SUCCESS) {
        DWORD mhz = 0;
        DWORD sz = sizeof(mhz);
        DWORD tp = 0;
        LONG rc = RegQueryValueExA(hKey, "~MHz", NULL, &tp, (LPBYTE)&mhz, &sz);
        RegCloseKey(hKey);
        if (rc == ERROR_SUCCESS && mhz > 0) return (int)mhz;
    }
#elif defined(__linux__)
    FILE *f = fopen("/proc/cpuinfo", "r");
    if (f) {
        char line[256];
        while (fgets(line, sizeof(line), f)) {
            if (strncmp(line, "cpu MHz", 7) == 0) {
                char *col = strchr(line, ':');
                if (col) {
                    int m = (int)atof(col + 1);
                    fclose(f);
                    return m;
                }
            }
        }
        fclose(f);
    }
#endif
    return 0;
}

char *flux_std_hw_cpu_isa(void) {
    char vendor[64] = {0};
    char brand[128] = {0};
    char isa_buf[512] = {0};
    int fam = 0, mod = 0, step = 0, mhz = 0;
    flux_arch_probe_cpu(vendor, sizeof(vendor), brand, sizeof(brand), &fam, &mod, &step, &mhz, isa_buf, sizeof(isa_buf));
    return strdup(isa_buf[0] ? isa_buf : "unknown");
}

char *flux_std_hw_cpu_info(void) {
    char *arch = flux_std_os_arch();
    int phys = 0, log_c = 0;
    _get_core_counts(&phys, &log_c);

    char vendor[64] = "Unknown";
    char brand[128] = "Unknown CPU";
    char isa_buf[512] = {0};
    int fam = 0, mod = 0, step = 0, mhz = 0;

    flux_arch_probe_cpu(vendor, sizeof(vendor), brand, sizeof(brand), &fam, &mod, &step, &mhz, isa_buf, sizeof(isa_buf));
    if (mhz <= 0) mhz = _get_fallback_mhz();

    char out[1024];
    snprintf(
        out,
        sizeof(out),
        "Vendor=%s | Model=%s | Arch=%s | Family=%d | ModelId=%d | Stepping=%d | ClockMHz=%d | Cores=%d | Threads=%d | ISA=[%s]",
        vendor,
        brand,
        arch ? arch : "unknown",
        fam,
        mod,
        step,
        mhz,
        phys,
        log_c,
        isa_buf[0] ? isa_buf : "base"
    );
    if (arch) free(arch);
    return strdup(out);
}

/* =========================================================================
 * Memory Detection
 * ========================================================================= */

char *flux_std_hw_mem_info(void) {
#if defined(_WIN32)
    MEMORYSTATUSEX ms;
    ms.dwLength = sizeof(ms);
    if (GlobalMemoryStatusEx(&ms)) {
        double tot_gb = (double)ms.ullTotalPhys / (1024.0 * 1024.0 * 1024.0);
        double free_gb = (double)ms.ullAvailPhys / (1024.0 * 1024.0 * 1024.0);
        char buf[160];
        snprintf(buf, sizeof(buf), "Total=%.2f GB | Available=%.2f GB | Load=%lu%%", tot_gb, free_gb, (unsigned long)ms.dwMemoryLoad);
        return strdup(buf);
    }
#elif defined(__linux__)
    struct sysinfo si;
    if (sysinfo(&si) == 0) {
        double tot_gb = ((double)si.totalram * si.mem_unit) / (1024.0 * 1024.0 * 1024.0);
        double free_gb = ((double)si.freeram * si.mem_unit) / (1024.0 * 1024.0 * 1024.0);
        char buf[160];
        snprintf(buf, sizeof(buf), "Total=%.2f GB | Free=%.2f GB", tot_gb, free_gb);
        return strdup(buf);
    }
#elif defined(__APPLE__)
    uint64_t mem_bytes = 0;
    size_t sz = sizeof(mem_bytes);
    if (sysctlbyname("hw.memsize", &mem_bytes, &sz, NULL, 0) == 0) {
        double tot_gb = (double)mem_bytes / (1024.0 * 1024.0 * 1024.0);
        char buf[128];
        snprintf(buf, sizeof(buf), "Total=%.2f GB", tot_gb);
        return strdup(buf);
    }
#endif
    return strdup("Unknown");
}

/* =========================================================================
 * Disks / Volumes Detection
 * ========================================================================= */

char *flux_std_hw_disks(void) {
    HwStrBuf sb;
    _sb_init(&sb);
#if defined(_WIN32)
    char drives[512];
    DWORD len = GetLogicalDriveStringsA(sizeof(drives) - 1, drives);
    if (len > 0 && len < sizeof(drives)) {
        for (char *d = drives; *d; d += strlen(d) + 1) {
            UINT dtype = GetDriveTypeA(d);
            if (dtype == DRIVE_NO_ROOT_DIR) continue;
            ULARGE_INTEGER free_avail, total_bytes, total_free;
            if (GetDiskFreeSpaceExA(d, &free_avail, &total_bytes, &total_free)) {
                char fs_name[32] = "Unknown";
                GetVolumeInformationA(d, NULL, 0, NULL, NULL, NULL, fs_name, sizeof(fs_name));
                double tot_gb = (double)total_bytes.QuadPart / (1024.0 * 1024.0 * 1024.0);
                double free_gb = (double)free_avail.QuadPart / (1024.0 * 1024.0 * 1024.0);
                const char *kind = (dtype == DRIVE_REMOVABLE) ? "Removable" :
                                   (dtype == DRIVE_REMOTE) ? "Network" :
                                   (dtype == DRIVE_CDROM) ? "Optical" : "Fixed";
                char item[160];
                snprintf(item, sizeof(item), "%s (%s/%s, Total=%.1f GB, Free=%.1f GB)", d, kind, fs_name, tot_gb, free_gb);
                _sb_append_sep(&sb, " | ", item);
            }
        }
    }
#else
    struct statvfs vfs;
    if (statvfs("/", &vfs) == 0) {
        double tot_gb = ((double)vfs.f_blocks * vfs.f_frsize) / (1024.0 * 1024.0 * 1024.0);
        double free_gb = ((double)vfs.f_bavail * vfs.f_frsize) / (1024.0 * 1024.0 * 1024.0);
        char item[128];
        snprintf(item, sizeof(item), "/ (Total=%.1f GB, Free=%.1f GB)", tot_gb, free_gb);
        _sb_append_sep(&sb, " | ", item);
    }
#endif
    return _sb_finish(&sb, "None");
}

/* =========================================================================
 * USB Devices Detection (Dynamic LoadLibrary on Windows -> Zero extra link)
 * ========================================================================= */

char *flux_std_hw_usb_devices(void) {
    HwStrBuf sb;
    _sb_init(&sb);
#if defined(_WIN32)
    typedef void *HDEVINFO_FLUX;
    typedef struct {
        DWORD cbSize;
        GUID ClassGuid;
        DWORD DevInst;
        ULONG_PTR Reserved;
    } SP_DEVINFO_DATA_FLUX;
    typedef HDEVINFO_FLUX (WINAPI *PFN_SetupDiGetClassDevsA)(const GUID*, PCSTR, HWND, DWORD);
    typedef BOOL (WINAPI *PFN_SetupDiEnumDeviceInfo)(HDEVINFO_FLUX, DWORD, SP_DEVINFO_DATA_FLUX*);
    typedef BOOL (WINAPI *PFN_SetupDiGetDeviceRegistryPropertyA)(HDEVINFO_FLUX, SP_DEVINFO_DATA_FLUX*, DWORD, PDWORD, PBYTE, DWORD, PDWORD);
    typedef BOOL (WINAPI *PFN_SetupDiDestroyDeviceInfoList)(HDEVINFO_FLUX);

    HMODULE hSetup = LoadLibraryA("setupapi.dll");
    if (hSetup) {
        PFN_SetupDiGetClassDevsA pGetDevs = (PFN_SetupDiGetClassDevsA)GetProcAddress(hSetup, "SetupDiGetClassDevsA");
        PFN_SetupDiEnumDeviceInfo pEnum = (PFN_SetupDiEnumDeviceInfo)GetProcAddress(hSetup, "SetupDiEnumDeviceInfo");
        PFN_SetupDiGetDeviceRegistryPropertyA pGetProp = (PFN_SetupDiGetDeviceRegistryPropertyA)GetProcAddress(hSetup, "SetupDiGetDeviceRegistryPropertyA");
        PFN_SetupDiDestroyDeviceInfoList pDestroy = (PFN_SetupDiDestroyDeviceInfoList)GetProcAddress(hSetup, "SetupDiDestroyDeviceInfoList");

        if (pGetDevs && pEnum && pGetProp && pDestroy) {
            /* DIGCF_PRESENT (0x2) | DIGCF_ALLCLASSES (0x4) = 0x6 */
            HDEVINFO_FLUX devs = pGetDevs(NULL, "USB", NULL, 0x6);
            if (devs && devs != INVALID_HANDLE_VALUE) {
                SP_DEVINFO_DATA_FLUX did;
                did.cbSize = sizeof(did);
                for (DWORD i = 0; pEnum(devs, i, &did); i++) {
                    char desc[256] = {0};
                    /* SPDRP_FRIENDLYNAME = 12, SPDRP_DEVICEDESC = 0 */
                    if (!pGetProp(devs, &did, 12, NULL, (PBYTE)desc, sizeof(desc) - 1, NULL)) {
                        pGetProp(devs, &did, 0, NULL, (PBYTE)desc, sizeof(desc) - 1, NULL);
                    }
                    _trim_in_place(desc);
                    if (desc[0] && strstr(sb.buf ? sb.buf : "", desc) == NULL) {
                        _sb_append_sep(&sb, " | ", desc);
                    }
                }
                pDestroy(devs);
            }
        }
        FreeLibrary(hSetup);
    }
#elif defined(__linux__)
    DIR *dir = opendir("/sys/bus/usb/devices");
    if (dir) {
        struct dirent *ent;
        while ((ent = readdir(dir)) != NULL) {
            if (ent->d_name[0] == '.') continue;
            char ppath[512];
            snprintf(ppath, sizeof(ppath), "/sys/bus/usb/devices/%s/product", ent->d_name);
            FILE *f = fopen(ppath, "r");
            if (f) {
                char prod[192] = {0};
                if (fgets(prod, sizeof(prod), f)) {
                    _trim_in_place(prod);
                    if (prod[0]) _sb_append_sep(&sb, " | ", prod);
                }
                fclose(f);
            }
        }
        closedir(dir);
    }
#endif
    return _sb_finish(&sb, "None");
}

/* =========================================================================
 * Network & Wi-Fi Adapters Detection
 * ========================================================================= */

char *flux_std_hw_net_adapters(void) {
    HwStrBuf sb;
    _sb_init(&sb);
#if defined(_WIN32)
    typedef ULONG (WINAPI *PFN_GetAdaptersAddresses)(ULONG, ULONG, PVOID, PVOID, PULONG);
    typedef struct _FLUX_ADAPTER_HDR {
        union { ULONGLONG Alignment; struct { ULONG Length; DWORD IfIndex; }; };
        struct _FLUX_ADAPTER_HDR *Next;
        PCHAR AdapterName;
        PVOID FirstUnicastAddress;
        PVOID FirstAnycastAddress;
        PVOID FirstMulticastAddress;
        PVOID FirstDnsServerAddress;
        PWCHAR DnsSuffix;
        PWCHAR Description;
        PWCHAR FriendlyName;
        BYTE PhysicalAddress[8];
        DWORD PhysicalAddressLength;
        DWORD Flags;
        DWORD Mtu;
        DWORD IfType;
        int OperStatus;
    } FLUX_ADAPTER_HDR;

    HMODULE hIp = LoadLibraryA("iphlpapi.dll");
    if (hIp) {
        PFN_GetAdaptersAddresses pGetAA = (PFN_GetAdaptersAddresses)GetProcAddress(hIp, "GetAdaptersAddresses");
        if (pGetAA) {
            ULONG out_sz = 16384;
            BYTE *buf = (BYTE *)malloc(out_sz);
            if (buf) {
                ULONG rc = pGetAA(0, 0x0010, NULL, buf, &out_sz);
                if (rc == ERROR_BUFFER_OVERFLOW) {
                    free(buf);
                    buf = (BYTE *)malloc(out_sz);
                    if (buf) rc = pGetAA(0, 0x0010, NULL, buf, &out_sz);
                }
                if (rc == NO_ERROR && buf) {
                    for (FLUX_ADAPTER_HDR *a = (FLUX_ADAPTER_HDR *)buf; a; a = a->Next) {
                        if (a->IfType == 24) continue; /* skip loopback */
                        char desc[192] = {0};
                        char fname[128] = {0};
                        if (a->Description) WideCharToMultiByte(CP_UTF8, 0, a->Description, -1, desc, sizeof(desc) - 1, NULL, NULL);
                        if (a->FriendlyName) WideCharToMultiByte(CP_UTF8, 0, a->FriendlyName, -1, fname, sizeof(fname) - 1, NULL, NULL);
                        const char *kind = (a->IfType == 71) ? "Wi-Fi" : (a->IfType == 6) ? "Ethernet" : "Net";
                        const char *st = (a->OperStatus == 1) ? "Up" : "Down";
                        char item[384];
                        snprintf(item, sizeof(item), "[%s/%s] %s (%s)", kind, st, fname[0] ? fname : "Adapter", desc[0] ? desc : "N/A");
                        _sb_append_sep(&sb, " | ", item);
                    }
                }
                if (buf) free(buf);
            }
        }
        FreeLibrary(hIp);
    }
#elif defined(__linux__)
    DIR *dir = opendir("/sys/class/net");
    if (dir) {
        struct dirent *ent;
        while ((ent = readdir(dir)) != NULL) {
            if (ent->d_name[0] == '.' || strcmp(ent->d_name, "lo") == 0) continue;
            char wpath[512];
            snprintf(wpath, sizeof(wpath), "/sys/class/net/%s/wireless", ent->d_name);
            int is_wifi = (access(wpath, F_OK) == 0);
            char item[256];
            snprintf(item, sizeof(item), "[%s] %s", is_wifi ? "Wi-Fi" : "Net", ent->d_name);
            _sb_append_sep(&sb, " | ", item);
        }
        closedir(dir);
    }
#endif
    return _sb_finish(&sb, "None");
}

/* =========================================================================
 * GPU / Video Adapters Detection (with 64-bit VRAM & Shared Memory)
 * ========================================================================= */

static void _fmt_vram_size(uint64_t bytes, char *buf, size_t sz) {
    if (bytes >= (1024ULL * 1024ULL * 1024ULL)) {
        double gb = (double)bytes / (1024.0 * 1024.0 * 1024.0);
        snprintf(buf, sz, "%.2f GB", gb);
    } else if (bytes >= (1024ULL * 1024ULL)) {
        double mb = (double)bytes / (1024.0 * 1024.0);
        snprintf(buf, sz, "%.0f MB", mb);
    } else if (bytes > 0) {
        snprintf(buf, sz, "%llu KB", (unsigned long long)(bytes / 1024ULL));
    } else {
        snprintf(buf, sz, "0 MB");
    }
}

char *flux_std_hw_gpu_devices(void) {
    HwStrBuf sb;
    _sb_init(&sb);
#if defined(_WIN32)
    /* Primary: DXGI 1.1 via dynamic LoadLibraryA("dxgi.dll") for 64-bit VRAM & Shared memory */
    typedef struct {
        uint32_t Data1;
        uint16_t Data2;
        uint16_t Data3;
        uint8_t  Data4[8];
    } FLUX_DXGI_GUID;

    typedef struct {
        WCHAR  Description[128];
        UINT   VendorId;
        UINT   DeviceId;
        UINT   SubSysId;
        UINT   Revision;
        SIZE_T DedicatedVideoMemory;
        SIZE_T DedicatedSystemMemory;
        SIZE_T SharedSystemMemory;
        DWORD  AdapterLuidLow;
        LONG   AdapterLuidHigh;
        UINT   Flags;
    } FLUX_DXGI_ADAPTER_DESC1;

    typedef HRESULT (WINAPI *PFN_CreateDXGIFactory1)(const FLUX_DXGI_GUID *, void **);
    typedef ULONG   (WINAPI *PFN_IUnknown_Release)(void *);
    typedef HRESULT (WINAPI *PFN_IDXGIFactory1_EnumAdapters1)(void *, UINT, void **);
    typedef HRESULT (WINAPI *PFN_IDXGIAdapter1_GetDesc1)(void *, FLUX_DXGI_ADAPTER_DESC1 *);

    static const FLUX_DXGI_GUID FLUX_IID_IDXGIFactory1 = {
        0x770aae78u, 0xf26fu, 0x4dbau,
        { 0xa8, 0x29, 0x25, 0x3c, 0x83, 0xd1, 0xb3, 0x87 }
    };

    int dxgi_found = 0;
    HMODULE hDxgi = LoadLibraryA("dxgi.dll");
    if (hDxgi) {
        PFN_CreateDXGIFactory1 pCreateFactory1 =
            (PFN_CreateDXGIFactory1)GetProcAddress(hDxgi, "CreateDXGIFactory1");
        if (pCreateFactory1) {
            void *factory = NULL;
            if (SUCCEEDED(pCreateFactory1(&FLUX_IID_IDXGIFactory1, &factory)) && factory) {
                void **f_vtbl = *(void ***)factory;
                PFN_IUnknown_Release f_release = (PFN_IUnknown_Release)f_vtbl[2];
                PFN_IDXGIFactory1_EnumAdapters1 f_enum = (PFN_IDXGIFactory1_EnumAdapters1)f_vtbl[12];

                DWORD seen_low[16];
                LONG  seen_high[16];
                int   seen_cnt = 0;

                for (UINT idx = 0; idx < 32; idx++) {
                    void *adapter = NULL;
                    HRESULT hr = f_enum(factory, idx, &adapter);
                    if (FAILED(hr) || !adapter) break;

                    void **a_vtbl = *(void ***)adapter;
                    PFN_IUnknown_Release a_release = (PFN_IUnknown_Release)a_vtbl[2];
                    PFN_IDXGIAdapter1_GetDesc1 a_desc1 = (PFN_IDXGIAdapter1_GetDesc1)a_vtbl[10];

                    FLUX_DXGI_ADAPTER_DESC1 desc;
                    memset(&desc, 0, sizeof(desc));
                    if (SUCCEEDED(a_desc1(adapter, &desc))) {
                        /* Skip software adapters (e.g. Microsoft Basic Render Driver, DXGI_ADAPTER_FLAG_SOFTWARE = 2) */
                        if ((desc.Flags & 2u) == 0u) {
                            int dup = 0;
                            for (int k = 0; k < seen_cnt; k++) {
                                if (seen_low[k] == desc.AdapterLuidLow && seen_high[k] == desc.AdapterLuidHigh) {
                                    dup = 1;
                                    break;
                                }
                            }
                            if (!dup) {
                                if (seen_cnt < 16) {
                                    seen_low[seen_cnt] = desc.AdapterLuidLow;
                                    seen_high[seen_cnt] = desc.AdapterLuidHigh;
                                    seen_cnt++;
                                }
                                char name[256] = {0};
                                WideCharToMultiByte(CP_UTF8, 0, desc.Description, -1, name, (int)(sizeof(name) - 1), NULL, NULL);
                                _trim_in_place(name);
                                if (name[0]) {
                                    uint64_t vram = (uint64_t)desc.DedicatedVideoMemory;
                                    if (vram == 0 && desc.DedicatedSystemMemory > 0) {
                                        vram = (uint64_t)desc.DedicatedSystemMemory;
                                    }
                                    uint64_t shared = (uint64_t)desc.SharedSystemMemory;
                                    char vbuf[32], sbuf[32], item[384];
                                    _fmt_vram_size(vram, vbuf, sizeof(vbuf));
                                    if (shared > 0) {
                                        _fmt_vram_size(shared, sbuf, sizeof(sbuf));
                                        snprintf(item, sizeof(item), "%s (VRAM=%s, Shared=%s)", name, vbuf, sbuf);
                                    } else if (vram > 0) {
                                        snprintf(item, sizeof(item), "%s (VRAM=%s)", name, vbuf);
                                    } else {
                                        snprintf(item, sizeof(item), "%s", name);
                                    }
                                    _sb_append_sep(&sb, " | ", item);
                                    dxgi_found++;
                                }
                            }
                        }
                    }
                    a_release(adapter);
                }
                f_release(factory);
            }
        }
        FreeLibrary(hDxgi);
    }

    /* Fallback: EnumDisplayDevicesA if DXGI yielded no hardware adapters */
    if (dxgi_found == 0) {
        typedef BOOL (WINAPI *PFN_EnumDisplayDevicesA)(LPCSTR, DWORD, PDISPLAY_DEVICEA, DWORD);
        HMODULE hU32 = LoadLibraryA("user32.dll");
        if (hU32) {
            PFN_EnumDisplayDevicesA pEnumDisp = (PFN_EnumDisplayDevicesA)GetProcAddress(hU32, "EnumDisplayDevicesA");
            if (pEnumDisp) {
                DISPLAY_DEVICEA dd;
                memset(&dd, 0, sizeof(dd));
                dd.cb = sizeof(dd);
                for (DWORD i = 0; pEnumDisp(NULL, i, &dd, 0); i++) {
                    _trim_in_place(dd.DeviceString);
                    if (dd.DeviceString[0] && strstr(sb.buf ? sb.buf : "", dd.DeviceString) == NULL) {
                        _sb_append_sep(&sb, " | ", dd.DeviceString);
                    }
                    memset(&dd, 0, sizeof(dd));
                    dd.cb = sizeof(dd);
                }
            }
            FreeLibrary(hU32);
        }
    }
#elif defined(__linux__)
    /* 1. Try NVIDIA Management Library (NVML) dynamically via dlopen (Linux native & WSL2) */
    int nvml_found = 0;
    void *hNvml = dlopen("libnvidia-ml.so.1", RTLD_LAZY);
    if (!hNvml) {
        hNvml = dlopen("/usr/lib/wsl/lib/libnvidia-ml.so.1", RTLD_LAZY);
    }
    if (hNvml) {
        typedef int (*PFN_nvmlInit)(void);
        typedef int (*PFN_nvmlShutdown)(void);
        typedef int (*PFN_nvmlDeviceGetCount)(unsigned int *);
        typedef int (*PFN_nvmlDeviceGetHandle)(unsigned int, void **);
        typedef int (*PFN_nvmlDeviceGetName)(void *, char *, unsigned int);
        typedef struct {
            unsigned long long total;
            unsigned long long free;
            unsigned long long used;
        } FluxNvmlMemory;
        typedef int (*PFN_nvmlDeviceGetMemoryInfo)(void *, FluxNvmlMemory *);

        PFN_nvmlInit pInit = NULL;
        PFN_nvmlShutdown pShutdown = NULL;
        PFN_nvmlDeviceGetCount pGetCount = NULL;
        PFN_nvmlDeviceGetHandle pGetHandle = NULL;
        PFN_nvmlDeviceGetName pGetName = NULL;
        PFN_nvmlDeviceGetMemoryInfo pGetMem = NULL;

        void *sym;
        sym = dlsym(hNvml, "nvmlInit_v2");
        if (!sym) sym = dlsym(hNvml, "nvmlInit");
        if (sym) memcpy(&pInit, &sym, sizeof(pInit));

        sym = dlsym(hNvml, "nvmlShutdown");
        if (sym) memcpy(&pShutdown, &sym, sizeof(pShutdown));

        sym = dlsym(hNvml, "nvmlDeviceGetCount_v2");
        if (!sym) sym = dlsym(hNvml, "nvmlDeviceGetCount");
        if (sym) memcpy(&pGetCount, &sym, sizeof(pGetCount));

        sym = dlsym(hNvml, "nvmlDeviceGetHandleByIndex_v2");
        if (!sym) sym = dlsym(hNvml, "nvmlDeviceGetHandleByIndex");
        if (sym) memcpy(&pGetHandle, &sym, sizeof(pGetHandle));

        sym = dlsym(hNvml, "nvmlDeviceGetName");
        if (sym) memcpy(&pGetName, &sym, sizeof(pGetName));

        sym = dlsym(hNvml, "nvmlDeviceGetMemoryInfo");
        if (sym) memcpy(&pGetMem, &sym, sizeof(pGetMem));

        if (pInit && pShutdown && pGetCount && pGetHandle && pGetName && pGetMem) {
            if (pInit() == 0) {
                unsigned int count = 0;
                if (pGetCount(&count) == 0 && count > 0) {
                    for (unsigned int i = 0; i < count && i < 32; i++) {
                        void *dev = NULL;
                        if (pGetHandle(i, &dev) == 0 && dev) {
                            char name[128] = {0};
                            if (pGetName(dev, name, (unsigned int)(sizeof(name) - 1)) != 0 || !name[0]) {
                                snprintf(name, sizeof(name), "NVIDIA GPU %u", i);
                            }
                            _trim_in_place(name);
                            FluxNvmlMemory mem;
                            memset(&mem, 0, sizeof(mem));
                            char item[256];
                            if (pGetMem(dev, &mem) == 0 && mem.total > 0) {
                                char tbuf[32], fbuf[32];
                                _fmt_vram_size((uint64_t)mem.total, tbuf, sizeof(tbuf));
                                _fmt_vram_size((uint64_t)mem.free, fbuf, sizeof(fbuf));
                                snprintf(item, sizeof(item), "%s (VRAM=%s, Free=%s)", name, tbuf, fbuf);
                            } else {
                                snprintf(item, sizeof(item), "%s", name);
                            }
                            _sb_append_sep(&sb, " | ", item);
                            nvml_found++;
                        }
                    }
                }
                pShutdown();
            }
        }
        dlclose(hNvml);
    }

    /* 2. Scan Linux DRM sysfs (/sys/class/drm/card*) for AMD, Intel & other GPUs */
    DIR *dir = opendir("/sys/class/drm");
    if (dir) {
        struct dirent *ent;
        while ((ent = readdir(dir)) != NULL) {
            if (strncmp(ent->d_name, "card", 4) != 0 || strchr(ent->d_name, '-') != NULL) continue;
            char vpath[512], dpath[512];
            snprintf(vpath, sizeof(vpath), "/sys/class/drm/%s/device/vendor", ent->d_name);
            snprintf(dpath, sizeof(dpath), "/sys/class/drm/%s/device/device", ent->d_name);
            FILE *fv = fopen(vpath, "r");
            FILE *fd = fopen(dpath, "r");
            if (fv && fd) {
                char ven[32] = {0}, dev[32] = {0};
                if (fgets(ven, sizeof(ven), fv) && fgets(dev, sizeof(dev), fd)) {
                    _trim_in_place(ven);
                    _trim_in_place(dev);
                    int is_nvidia = (strcmp(ven, "0x10de") == 0 || strcmp(ven, "0x10DE") == 0);
                    if (!(nvml_found > 0 && is_nvidia)) {
                        const char *vname = NULL;
                        if (strcmp(ven, "0x1002") == 0) vname = "AMD";
                        else if (is_nvidia) vname = "NVIDIA";
                        else if (strcmp(ven, "0x8086") == 0) vname = "Intel";
                        else if (strcmp(ven, "0x1af4") == 0 || strcmp(ven, "0x1AF4") == 0) vname = "VirtIO";
                        else if (strcmp(ven, "0x15ad") == 0 || strcmp(ven, "0x15AD") == 0) vname = "VMware";
                        else if (strcmp(ven, "0x1414") == 0) vname = "Microsoft";

                        uint64_t vram_bytes = 0, gtt_bytes = 0;
                        char mpath[512];
                        snprintf(mpath, sizeof(mpath), "/sys/class/drm/%s/device/mem_info_vram_total", ent->d_name);
                        FILE *fm = fopen(mpath, "r");
                        if (fm) {
                            unsigned long long v = 0;
                            if (fscanf(fm, "%llu", &v) == 1) vram_bytes = (uint64_t)v;
                            fclose(fm);
                        }
                        snprintf(mpath, sizeof(mpath), "/sys/class/drm/%s/device/mem_info_gtt_total", ent->d_name);
                        FILE *fg = fopen(mpath, "r");
                        if (fg) {
                            unsigned long long g = 0;
                            if (fscanf(fg, "%llu", &g) == 1) gtt_bytes = (uint64_t)g;
                            fclose(fg);
                        }

                        char label[320];
                        if (vname) snprintf(label, sizeof(label), "%s GPU (%s)", vname, ent->d_name);
                        else snprintf(label, sizeof(label), "%s", ent->d_name);

                        char item[512];
                        if (vram_bytes > 0 && gtt_bytes > 0) {
                            char vb[32], gb[32];
                            _fmt_vram_size(vram_bytes, vb, sizeof(vb));
                            _fmt_vram_size(gtt_bytes, gb, sizeof(gb));
                            snprintf(item, sizeof(item), "%s (vendor=%s, device=%s, VRAM=%s, Shared=%s)", label, ven, dev, vb, gb);
                        } else if (vram_bytes > 0) {
                            char vb[32];
                            _fmt_vram_size(vram_bytes, vb, sizeof(vb));
                            snprintf(item, sizeof(item), "%s (vendor=%s, device=%s, VRAM=%s)", label, ven, dev, vb);
                        } else if (gtt_bytes > 0) {
                            char gb[32];
                            _fmt_vram_size(gtt_bytes, gb, sizeof(gb));
                            snprintf(item, sizeof(item), "%s (vendor=%s, device=%s, Shared=%s)", label, ven, dev, gb);
                        } else {
                            snprintf(item, sizeof(item), "%s (vendor=%s, device=%s)", label, ven, dev);
                        }
                        _sb_append_sep(&sb, " | ", item);
                    }
                }
            }
            if (fv) fclose(fv);
            if (fd) fclose(fd);
        }
        closedir(dir);
    }
#endif
    return _sb_finish(&sb, "None");
}

/* =========================================================================
 * Optimization Flags Recommendation ("portable" vs "native")
 * ========================================================================= */

char *flux_std_hw_opt_flags(const char *mode) {
    char *arch = flux_std_os_arch();
    int is_native = (mode && (strcmp(mode, "native") == 0 || strcmp(mode, "host") == 0 || strcmp(mode, "max") == 0));
    char out[256];

    if (arch && strcmp(arch, "x86_64") == 0) {
        if (is_native) {
            char *isa = flux_std_hw_cpu_isa();
            int has_avx512 = (isa && strstr(isa, "AVX512F") != NULL);
            int has_avx2 = (isa && strstr(isa, "AVX2") != NULL);
            int has_fma = (isa && strstr(isa, "FMA") != NULL);
            if (isa) free(isa);
            if (has_avx512) {
                snprintf(out, sizeof(out), "-O3 -march=native -mtune=native -mavx512f -mavx2 -mfma");
            } else if (has_avx2 && has_fma) {
                snprintf(out, sizeof(out), "-O3 -march=native -mtune=native -mavx2 -mfma");
            } else {
                snprintf(out, sizeof(out), "-O3 -march=native -mtune=native");
            }
        } else {
            snprintf(out, sizeof(out), "-O2 -march=x86-64-v2");
        }
    } else if (arch && (strcmp(arch, "arm64") == 0 || strcmp(arch, "aarch64") == 0)) {
        if (is_native) {
            snprintf(out, sizeof(out), "-O3 -mcpu=native");
        } else {
            snprintf(out, sizeof(out), "-O2 -march=armv8-a");
        }
    } else if (arch && strcmp(arch, "riscv64") == 0) {
        if (is_native) {
            snprintf(out, sizeof(out), "-O3 -mcpu=native");
        } else {
            snprintf(out, sizeof(out), "-O2 -march=rv64gc -mabi=lp64d");
        }
    } else {
        snprintf(out, sizeof(out), "%s", is_native ? "-O3" : "-O2");
    }

    if (arch) free(arch);
    return strdup(out);
}
