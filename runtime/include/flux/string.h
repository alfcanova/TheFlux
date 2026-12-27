/* ==============================================================================
 * TheFlux Native Runtime: String & UTF-8 Primitives
 * Header: runtime/include/flux/string.h
 * ============================================================================== */

#ifndef FLUX_STRING_H
#define FLUX_STRING_H

#include "types.h"

#ifdef __cplusplus
extern "C" {
#endif

typedef struct {
    size_t length;
    uint32_t hash;
    char *data;
} FluxString;

/* String contract summary (all NUL-terminated C strings):
 *   flux_str_len                 : byte length (strlen)
 *   flux_std_string_byte_length  : byte length (strlen)
 *   flux_str_char_len            : UTF-8 codepoint count (cached only for immortal ptrs)
 *   flux_str_utf8_len            : UTF-8 codepoint count (uncached, utf8.c)
 *   flux_rt_str_slice            : 0-based half-open [start, end) BYTE slice
 *   flux_str_slice               : 1-based inclusive [start, end] UTF-8 CODEPOINT slice
 */
char *flux_str_concat(const char *a, const char *b);
char *flux_str_concat3(const char *a, const char *b, const char *c);
char *flux_str_concat4(const char *a, const char *b, const char *c, const char *d);
char *flux_rt_str_slice(const char *s, int64_t start, int64_t end);
char *flux_str_slice(const char *p, int64_t s, int64_t e);
char *flux_str_join(void *list_ptr, const char *sep);
int64_t flux_str_len(const char *s);
int64_t flux_std_string_byte_length(const char *s);
int64_t flux_str_char_len(const char *s);
int64_t flux_str_utf8_len(const char *s);
int flux_str_compare(const char *a, const char *b);
bool flux_str_equals(const char *a, const char *b);
uint32_t flux_str_hash(const char *s);

#ifdef __cplusplus
}
#endif

#endif /* FLUX_STRING_H */
