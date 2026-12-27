#include "flux/collections.h"
#include "flux/memory.h"
#include "flux/string.h"
#include "flux/types.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

extern int64_t flux_list_get_val(void *list, int64_t index);
extern int64_t flux_list_get_val_fast(void *list, int64_t index);
extern int64_t flux_map_get(void *p, const char *key);
extern bool flux_map_contains_key(void *p, const char *key);
extern void *flux_list_build(int64_t n, int64_t tag);
extern void *flux_map_build(int64_t cap);
extern void *flux_map_set(void *p, const char *key, int64_t vtag, int64_t vval);
extern void *flux_list_to_map(void *list);
extern int64_t flux_str_char_len(const char *s);
extern char *flux_str_slice(const char *p, int64_t s, int64_t e);
extern void flux_set_add_tagged(void *set, int64_t tag, int64_t val);
extern void flux_set_last_tag(int64_t tag, int64_t val);
extern int64_t flux_get_last_tag(int64_t val);
extern int64_t flux_infer_tag(int64_t tag, int64_t val);

static double now_ms(void) {
    struct timespec ts;
    timespec_get(&ts, TIME_UTC);
    return (double)ts.tv_sec * 1000.0 + (double)ts.tv_nsec / 1000000.0;
}

static void test_correctness(void) {
    /* 1. List 1-based read/write/grow */
    void *lst = flux_list_build(0, 2);
    assert(lst != NULL);
    assert(flux_collection_len(lst) == 0);
    for (int64_t i = 1; i <= 1024; i++) {
        flux_list_set_tagged(lst, i, 2, i * 10);
    }
    assert(flux_collection_len(lst) == 1024);
    assert(flux_list_len_fast(lst) == 1024);
    for (int64_t i = 1; i <= 1024; i++) {
        assert(flux_list_get_val(lst, i) == i * 10);
        assert(flux_list_get_val_fast(lst, i) == i * 10);
    }
    /* Out-of-bounds returns 0 cleanly */
    assert(flux_list_get_val(lst, 2000) == 0);

    /* 2. Map set/get/contains/rehash/key_at */
    void *m = flux_map_build(4);
    assert(m != NULL);
    assert(flux_collection_len(m) == 0);
    char kbuf[32];
    for (int i = 0; i < 64; i++) {
        snprintf(kbuf, sizeof(kbuf), "key_%d", i);
        flux_map_set(m, kbuf, 2, (int64_t)(i + 100));
    }
    assert(flux_collection_len(m) == 64);
    for (int i = 0; i < 64; i++) {
        snprintf(kbuf, sizeof(kbuf), "key_%d", i);
        assert(flux_map_contains_key(m, kbuf));
        assert(flux_map_get(m, kbuf) == (int64_t)(i + 100));
    }
    assert(!flux_map_contains_key(m, "missing_key"));
    assert(flux_map_key_at(m, 1) != NULL);

    /* 3. Set (malloc-backed FluxSet) */
    FluxSet *s = flux_set_create(4);
    assert(s != NULL);
    for (int i = 0; i < 32; i++) {
        snprintf(kbuf, sizeof(kbuf), "item_%d", i);
        flux_set_add(s, kbuf);
    }
    assert(flux_set_len(s) == 32);
    assert(flux_set_has(s, "item_0"));
    assert(flux_set_has(s, "item_31"));
    assert(!flux_set_has(s, "item_99"));
    flux_set_free(s);

    /* 4. Strings: bytes vs codepoints */
    const char *ascii = "hello world";
    assert(flux_collection_len(ascii) == 11);
    assert(flux_str_char_len(ascii) == 11);
    assert(strcmp(flux_str_slice(ascii, 1, 5), "hello") == 0);

    const char *utf8 = "Mod\xC3\xBCl"; /* "Modül": 6 bytes, 5 codepoints */
    assert(flux_str_len(utf8) == 6);
    assert(flux_collection_len(utf8) == 6);
    assert(flux_str_char_len(utf8) == 5);
    assert(strcmp(flux_str_slice(utf8, 4, 4), "\xC3\xBC") == 0);

    /* 5. flux_is_readable_ptr sanity */
    assert(!flux_is_readable_ptr(NULL, 1));
    assert(!flux_is_readable_ptr((const void *)(uintptr_t)42, 1));
    assert(flux_is_readable_ptr(ascii, 1));
    assert(flux_is_readable_ptr(lst, sizeof(flux_simd_list_t)));
    void *hp = malloc(64);
    assert(hp != NULL);
    assert(flux_is_readable_ptr(hp, 64));
    free(hp);

    /* 6. Pressure > 512 immortal regions (arena/image cache stress) */
    for (int i = 0; i < 600; i++) {
        void *tmp = flux_list_build(2, 2);
        flux_list_set_tagged(tmp, 1, 2, i);
        assert(flux_list_get_val(tmp, 1) == i);
    }

    /* 7. Trusted typed i64 accessors */
    void *tl = flux_list_build(16, 2);
    for (int64_t i = 1; i <= 16; i++) {
        flux_list_set_i64_trusted(tl, i, i * 3);
    }
    for (int64_t i = 1; i <= 16; i++) {
        assert(flux_list_get_i64_trusted(tl, i) == i * 3);
    }
    assert(flux_list_get_i64_trusted(tl, 99) == 0);

    /* 8. flux_map_keys & zero-strdup flux_list_to_map */
    void *keys_lst = flux_map_keys(m);
    assert(flux_collection_len(keys_lst) == 64);
    assert(flux_list_get_val(keys_lst, 1) != 0);
    assert(strcmp((const char *)(uintptr_t)flux_list_get_val(keys_lst, 1), "key_0") == 0);
    void *pairs = flux_list_build(0, 5);
    void *pair1 = flux_list_build(0, 2);
    flux_list_set_tagged(pair1, 1, 4, (int64_t)(uintptr_t)"alpha");
    flux_list_set_tagged(pair1, 2, 2, 42);
    flux_list_set_tagged(pairs, 1, 5, (int64_t)(uintptr_t)pair1);
    void *m2 = flux_list_to_map(pairs);
    assert(flux_map_contains_key(m2, "alpha"));
    assert(flux_map_get(m2, "alpha") == 42);

    /* 9. flux_set_free ignores non-FluxSetObj (safety guard) */
    flux_set_free((FluxSet *)lst);
    assert(flux_collection_len(lst) == 1024);

    /* 10. Tag ring & flux_infer_tag edge cases */
    double fd = 3.141592653589793;
    int64_t fbits = 0;
    memcpy(&fbits, &fd, sizeof(double));
    flux_set_last_tag(3, fbits);
    assert(flux_get_last_tag(fbits) == 3);
    assert(flux_infer_tag(0, fbits) == 3);
    flux_set_last_tag(2, fbits);
    assert(flux_get_last_tag(fbits) == 2);
    flux_set_last_tag(1, 1);
    assert(flux_infer_tag(0, 1) == 1);
    flux_set_last_tag(4, (int64_t)(uintptr_t)ascii);
    assert(flux_infer_tag(0, 7) == 2);
    assert(flux_infer_tag(0, -42) == 2);
    assert(flux_infer_tag(0, (int64_t)(uintptr_t)lst) == 5);
    assert(flux_infer_tag(0, (int64_t)(uintptr_t)m) == 6);
    assert(flux_infer_tag(0, (int64_t)(uintptr_t)ascii) == 4);

    /* 11. Extended UTF-8 slicing edge cases & immortal cursor safety */
    assert(strcmp(flux_str_slice(ascii, 0, 0), "") == 0);
    assert(strcmp(flux_str_slice(ascii, 5, 2), "") == 0);
    assert(strcmp(flux_str_slice(ascii, 0, 5), "hello") == 0);
    assert(strcmp(flux_str_slice(ascii, 7, 0), "world") == 0);
    assert(strcmp(flux_str_slice(ascii, 7, 99), "world") == 0);
    assert(strcmp(flux_str_slice(utf8, 1, 0), utf8) == 0);
    assert(strcmp(flux_str_slice(utf8, 4, 5), "\xC3\xBCl") == 0);
    assert(strcmp(flux_str_slice(utf8, 6, 9), "") == 0);
    assert(strcmp(flux_str_slice("a\xC3\xBCz", 1, 2), "a\xC3\xBC") == 0);
    assert(strcmp(flux_str_slice("a\xC3\xBCz", 3, 3), "z") == 0);

    /* Heap buffer > 64 bytes must never be treated as immortal or cached in UTF-8 cursor */
    char *heap_s = (char *)malloc(128);
    assert(heap_s != NULL);
    memset(heap_s, 'A', 100);
    heap_s[100] = '\0';
    assert(!flux_is_immortal_ptr(heap_s, 1));
    assert(flux_str_char_len(heap_s) == 100);
    assert(strcmp(flux_str_slice(heap_s, 70, 74), "AAAAA") == 0);
    free(heap_s);

    /* Immortal long string > 64 bytes uses cursor cache cleanly */
    char *imm_s = (char *)flux_tls_str_alloc(128);
    memset(imm_s, 'B', 90);
    imm_s[90] = '\0';
    assert(flux_is_immortal_ptr(imm_s, 1));
    assert(flux_str_char_len(imm_s) == 90);
    assert(strcmp(flux_str_slice(imm_s, 70, 74), "BBBBB") == 0);

    /* Regression: s,e <= 64 on ASCII/mixed strings > 64 bytes (e <= i prefix) */
    const char *long_ascii = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    assert(strcmp(flux_str_slice(long_ascii, 1, 5), "01234") == 0);
    assert(strcmp(flux_str_slice(long_ascii, 1, 1), "0") == 0);
    assert(strcmp(flux_str_slice(long_ascii, 11, 14), "abcd") == 0);
    assert(strcmp(flux_str_slice(long_ascii, 60, 64), "XYZ01") == 0);
    assert(strcmp(flux_str_slice(long_ascii, 60, 0), "XYZ0123456789") == 0);
    const char *long_mixed = "abcdefghij\xC3\xBClmnopqrstuvwxyz";
    assert(strcmp(flux_str_slice(long_mixed, 1, 3), "abc") == 0);
    assert(strcmp(flux_str_slice(long_mixed, 10, 12), "j\xC3\xBCl") == 0);

    /* Regression: O(N) cursor caching on large malloc-backed UTF-8 strings (e.g. file reads/transforms) */
    char *big_heap = (char *)malloc(20001);
    assert(big_heap != NULL);
    memset(big_heap, 'X', 20000);
    big_heap[100] = (char)0xC3;
    big_heap[101] = (char)0xBC;
    big_heap[19999] = 'Z';
    big_heap[20000] = '\0';
    for (int64_t pos = 1; pos <= 19999; pos += 13) {
        char *ch = flux_str_slice(big_heap, pos, pos);
        assert(ch != NULL && ch[0] != '\0');
    }
    assert(strcmp(flux_str_slice(big_heap, 19999, 19999), "Z") == 0);
    free(big_heap);

    /* Regression: flux_std_io_read_file returns immortal arena pointer */
    extern char *flux_std_io_read_file(const char *path);
    char *readme = flux_std_io_read_file("runtime/tests/repro_map_and_len.flux");
    assert(readme != NULL && strlen(readme) > 0);
    assert(flux_is_immortal_ptr(readme, 1));

    /* Regression: stray UTF-8 continuation bytes (0x80..0xBF) after ASCII prefix must not vanish */
    const char *bad_u80 = "(@a \x80)";
    assert(strcmp(flux_str_slice(bad_u80, 1, 3), "(@a") == 0);
    assert(strcmp(flux_str_slice(bad_u80, 4, 4), " \x80") == 0);
    assert(strcmp(flux_str_slice(bad_u80, 5, 5), ")") == 0);
    assert(strcmp(flux_str_slice("(@a \x81)", 4, 4), " \x81") == 0);
    assert(strcmp(flux_str_slice("(@a \x90)", 4, 4), " \x90") == 0);
    assert(strcmp(flux_str_slice("(@a \xA0)", 4, 4), " \xA0") == 0);
    assert(strcmp(flux_str_slice("(@a \xB0)", 4, 4), " \xB0") == 0);
    /* Lead byte 0xC0 starts a separate codepoint */
    assert(strcmp(flux_str_slice("(@a \xC0)", 4, 4), " ") == 0);
    assert(strcmp(flux_str_slice("(@a \xC0)", 5, 5), "\xC0") == 0);

    printf("[OK] All correctness tests passed.\n");
}

static void run_benchmarks(void) {
    void *lst = flux_list_build(1024, 2);
    for (int64_t i = 1; i <= 1024; i++) {
        flux_list_set_tagged(lst, i, 2, i);
    }

    /* Warmup */
    int64_t sum = 0;
    for (int i = 1; i <= 1000; i++) {
        sum += flux_list_get_val(lst, i);
        sum += flux_list_get_i64_trusted(lst, i);
    }
    volatile int64_t sink = sum;
    double t0 = now_ms();
    sum = 0;
    for (int it = 0; it < 10000; it++) {
        for (int64_t i = 1; i <= 1000; i++) {
            sum += flux_list_get_val(lst, i);
        }
    }
    double t_list = now_ms() - t0;
    sink += sum;

    t0 = now_ms();
    sum = 0;
    for (int it = 0; it < 10000; it++) {
        for (int64_t i = 1; i <= 1000; i++) {
            sum += flux_list_get_val_fast(lst, i);
        }
    }
    double t_list_fast = now_ms() - t0;
    sink += sum;

    t0 = now_ms();
    sum = 0;
    for (int it = 0; it < 10000; it++) {
        for (int64_t i = 1; i <= 1000; i++) {
            sum += flux_list_get_i64_trusted(lst, i);
        }
    }
    double t_list_trusted = now_ms() - t0;
    sink += sum;

    void *m = flux_map_build(64);
    char kbuf[32];
    const char *keys[64];
    for (int i = 0; i < 64; i++) {
        snprintf(kbuf, sizeof(kbuf), "k_%02d", i);
        keys[i] = flux_tls_str_dup(kbuf);
        flux_map_set(m, keys[i], 2, i + 1);
    }
    t0 = now_ms();
    sum = 0;
    for (int it = 0; it < 156250; it++) {
        sum += flux_map_get(m, keys[it & 63]);
    }
    double t_map = now_ms() - t0;
    sink += sum;

    t0 = now_ms();
    sum = 0;
    for (int it = 0; it < 5000000; it++) {
        sum += flux_collection_len(lst);
        sum += flux_collection_len(m);
    }
    double t_len = now_ms() - t0;
    sink += sum;

    t0 = now_ms();
    sum = 0;
    for (int it = 0; it < 10000000; it++) {
        sum += flux_infer_tag(0, it & 1023);
    }
    double t_infer = now_ms() - t0;
    sink += sum;

    const char *ascii = "abcdefghijklmnopqrstuvwxyz0123456789ABCDEF";
    const char *utf8 = "Mod\xC3\xBCl \xCE\xBB \xCE\xB8 \xEF\x98\x9A\xEF\x92\xA9 test";
    t0 = now_ms();
    sum = 0;
    for (int it = 0; it < 500000; it++) {
        char *s1 = flux_str_slice(ascii, 5, 20);
        char *s2 = flux_str_slice(utf8, 4, 10);
        sum += (int64_t)(s1[0] + s2[0]);
    }
    double t_str = now_ms() - t0;
    sink += sum;

    printf("[BENCH] list_get_val (10M):        %7.2f ms (%5.2f ns/op)\n", t_list, t_list * 1e6 / 10e6);
    printf("[BENCH] list_get_val_fast (10M):   %7.2f ms (%5.2f ns/op)\n", t_list_fast, t_list_fast * 1e6 / 10e6);
    printf("[BENCH] list_get_i64_trusted (10M):%7.2f ms (%5.2f ns/op)\n", t_list_trusted, t_list_trusted * 1e6 / 10e6);
    printf("[BENCH] map_get (156.25K):         %7.2f ms (%5.2f ns/op)\n", t_map, t_map * 1e6 / 156250.0);
    printf("[BENCH] collection_len (10M):      %7.2f ms (%5.2f ns/op)\n", t_len, t_len * 1e6 / 10e6);
    printf("[BENCH] infer_tag_small_int (10M): %7.2f ms (%5.2f ns/op)\n", t_infer, t_infer * 1e6 / 10e6);
    printf("[BENCH] str_slice (1M):            %7.2f ms (%5.2f ns/op)\n", t_str, t_str * 1e6 / 1e6);
    printf("[SINK] %lld\n", (long long)sink);
}

int main(void) {
    test_correctness();
    run_benchmarks();
    return 0;
}
