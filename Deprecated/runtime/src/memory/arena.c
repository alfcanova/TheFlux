/* ==============================================================================
 * TheFlux Native Runtime: High-Performance Linear Arena Allocator
 * Source: runtime/src/memory/arena.c
 * ============================================================================== */

#include "flux/memory.h"
#include "flux/collections.h"
#include "flux/errors.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define DEFAULT_CHUNK_SIZE (64 * 1024) /* 64 KB */

FluxArena *flux_arena_create(size_t default_chunk_size) {
    if (default_chunk_size == 0) {
        default_chunk_size = DEFAULT_CHUNK_SIZE;
    }
    FluxArena *arena = (FluxArena *)malloc(sizeof(FluxArena));
    if (!arena) return NULL;

    size_t alloc_sz = sizeof(FluxArenaChunk) + default_chunk_size;
    FluxArenaChunk *chunk = (FluxArenaChunk *)malloc(alloc_sz);
    if (!chunk) {
        free(arena);
        return NULL;
    }
    chunk->capacity = default_chunk_size;
    chunk->used = 0;
    chunk->next = NULL;

    arena->head = chunk;
    arena->current = chunk;
    arena->chunk_size = default_chunk_size;
    arena->total_allocated = default_chunk_size;
    return arena;
}

static void *flux_arena_alloc_new_chunk(FluxArena *arena, FluxArenaChunk *cur, size_t size) {
    size_t next_cap = arena->chunk_size;
    if (next_cap < (16u * 1024u * 1024u)) {
        size_t doubled = next_cap * 2;
        if (doubled > next_cap) {
            next_cap = (doubled > (16u * 1024u * 1024u)) ? (16u * 1024u * 1024u) : doubled;
            arena->chunk_size = next_cap;
        }
    }
    if (size > next_cap) {
        next_cap = size;
    }
    if (next_cap > SIZE_MAX - sizeof(FluxArenaChunk)) {
        char msg[128];
        snprintf(msg, sizeof(msg), "Arena chunk size overflow (requested=%zu bytes)", size);
        flux_panic(msg);
    }
    size_t alloc_sz = sizeof(FluxArenaChunk) + next_cap;
    FluxArenaChunk *new_chunk = (FluxArenaChunk *)malloc(alloc_sz);
    if (!new_chunk) {
        char msg[160];
        snprintf(msg, sizeof(msg), "Out of memory in flux_arena_alloc_new_chunk (requested=%zu bytes, total=%zu bytes)", alloc_sz, arena->total_allocated);
        flux_panic(msg);
    }

    new_chunk->capacity = next_cap;
    new_chunk->used = size;
    new_chunk->next = NULL;

    cur->next = new_chunk;
    arena->current = new_chunk;
    arena->total_allocated += next_cap;

    return new_chunk->data;
}

void *flux_arena_alloc(FluxArena *arena, size_t size) {
    if (!arena || size == 0) return NULL;

    /* Align to 8 bytes */
    size_t aligned = (size + 7) & ~((size_t)7);
    if (aligned < size) {
        char msg[128];
        snprintf(msg, sizeof(msg), "Arena allocation alignment overflow (requested=%zu bytes)", size);
        flux_panic(msg);
    }
    size = aligned;

    FluxArenaChunk *cur = arena->current;
    if (size <= cur->capacity - cur->used) {
        void *ptr = cur->data + cur->used;
        cur->used += size;
        return ptr;
    }

    return flux_arena_alloc_new_chunk(arena, cur, size);
}

void *flux_arena_alloc_raw(FluxArena *arena, size_t size) {
    if (!arena || size == 0) return NULL;

    FluxArenaChunk *cur = arena->current;
    if (size <= cur->capacity - cur->used) {
        void *ptr = cur->data + cur->used;
        cur->used += size;
        return ptr;
    }

    return flux_arena_alloc_new_chunk(arena, cur, size);
}

static _Thread_local FluxArena *tls_str_arena = NULL;
static _Thread_local FluxArena *tls_obj_arena = NULL;

void *flux_tls_str_alloc(size_t size) {
    if (size == 0) size = 1;
    if (!tls_str_arena) {
        tls_str_arena = flux_arena_create(512 * 1024);
        if (!tls_str_arena) {
            flux_panic("Out of memory creating TLS string arena (524288 bytes)");
        }
        flux_register_immortal_region(tls_str_arena->current->data, tls_str_arena->current->capacity);
    }
    FluxArenaChunk *prev = tls_str_arena->current;
    void *p = flux_arena_alloc_raw(tls_str_arena, size);
    if (!p) {
        char msg[128];
        snprintf(msg, sizeof(msg), "Out of memory in flux_tls_str_alloc (requested=%zu bytes)", size);
        flux_panic(msg);
    }
    if (tls_str_arena->current != prev) {
        flux_register_immortal_region(tls_str_arena->current->data, tls_str_arena->current->capacity);
    }
    return p;
}

char *flux_tls_str_dup(const char *s) {
    if (!s) s = "";
    size_t len = strlen(s);
    char *out = (char *)flux_tls_str_alloc(len + 1);
    memcpy(out, s, len + 1);
    return out;
}

void *flux_tls_obj_alloc(size_t size) {
    if (size == 0) size = 8;
    if (!tls_obj_arena) {
        tls_obj_arena = flux_arena_create(256 * 1024);
        if (!tls_obj_arena) {
            flux_panic("Out of memory creating TLS object arena (262144 bytes)");
        }
        flux_register_immortal_region(tls_obj_arena->current->data, tls_obj_arena->current->capacity);
    }
    FluxArenaChunk *prev = tls_obj_arena->current;
    void *p = flux_arena_alloc(tls_obj_arena, size);
    if (!p) {
        char msg[128];
        snprintf(msg, sizeof(msg), "Out of memory in flux_tls_obj_alloc (requested=%zu bytes)", size);
        flux_panic(msg);
    }
    if (tls_obj_arena->current != prev) {
        flux_register_immortal_region(tls_obj_arena->current->data, tls_obj_arena->current->capacity);
    }
    return p;
}

void *flux_arena_alloc_zeroed(FluxArena *arena, size_t size) {
    void *ptr = flux_arena_alloc(arena, size);
    if (ptr) {
        memset(ptr, 0, size);
    }
    return ptr;
}

void flux_arena_reset(FluxArena *arena) {
    if (!arena) return;
    FluxArenaChunk *cur = arena->head;
    while (cur) {
        cur->used = 0;
        cur = cur->next;
    }
    arena->current = arena->head;
}

void flux_arena_destroy(FluxArena *arena) {
    if (!arena) return;
    FluxArenaChunk *cur = arena->head;
    while (cur) {
        FluxArenaChunk *next = cur->next;
        free(cur);
        cur = next;
    }
    free(arena);
}
