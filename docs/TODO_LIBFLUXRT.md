# TODO — Plano de Correção e Otimização da `libfluxrt`

> Status: **Fases 0–4 concluídas em `runtime/` e `lib/libfluxrt.a`** (aguardando `scripts\bootstrap.bat` manual para relink de `fluxc`, `fluxwast`, `fluxwas` e regressão ponta a ponta).
> Espelho do artifact: [plano_correcao_libfluxrt.md](file:///C:/Users/alfca/.gemini/antigravity-cli/brain/5960bab5-85c0-45cd-930b-bfeec07e2a13/plano_correcao_libfluxrt.md)
> Data: 2026-12-22

---

## 1. Objetivo

Auditar, corrigir e otimizar a runtime nativa C `libfluxrt` (`runtime/src/`), eliminando gargalos de validação de ponteiros (`VirtualQuery()`), duplicações internas, inconsistências UTF-8/byte-vs-codepoint/NUL e falhas silenciosas de capacidade/alocação que afetam todo o ecossistema TheFlux (`fluxc`, `stage2`/`stage3`, `fluxwast`, `fluxwas`, `Was1`/`Was2`/`Was3` e executáveis gerados).

---

## 2. Evidências Encontradas na Auditoria

| Prioridade | Achado | Arquivo / Linha | Impacto / Risco |
| :---: | --- | --- | --- |
| P0 | 85 chamadas a `flux_is_readable_ptr` (56 `list.c`, 14 `string.c`, 6 `map.c`, 5 `value.c`, 4 `set.c`) | `runtime/src/collections/list.c:54-94` | No Windows, todo miss no cache TLS cai em `VirtualQuery()` (~0,5–2 µs/syscall). |
| P0 | `g_immortal_cache` é linear com teto fixo de 512 slots e MRU apenas no slot `0` | `runtime/src/collections/list.c:32-73` | Thrashing com >1 região quente; após 512 regiões/chunks não registra mais nada e cai em `VirtualQuery()`. |
| P0 | `flux_list_get_val` e `flux_list_get_val_fast` duplicados e fazendo **2** chamadas a `flux_is_readable_ptr` por leitura | `runtime/src/collections/list.c:382-431, 834-882` | Dobra o custo de validação de ponteiro; `_fast` tem praticamente o mesmo custo da função normal. |
| P0 | `flux_collection_len` faz até **3–5** validações de ponteiro em cascata | `runtime/src/collections/list.c:892-901` | Testa `kind=0`, `kind=1`, `flux_list_len_fast`, `kind=2` e `flux_str_len` em sequência. |
| P0 | Buffers `rows` (`list`), `entries` (`map`) e `FluxSet` usam `malloc`/`realloc` (`MEM_PRIVATE`) fora das arenas | `list.c:285,305`, `map.c:89,111`, `set.c:73-75` | Nunca entram no `g_immortal_cache`; fallback `!trusted_list` aciona `VirtualQuery()`. |
| P0 | `flux_set_last_tag` atualiza dois ring buffers TLS de 16 entradas (com remoção linear) em toda leitura | `runtime/src/collections/list.c:150-237` | Overhead contínuo em loops numéricos/VMs com bit patterns nas faixas `0x380..0x47F` e `0x001..0x7FE`. |
| P0 | `flux_map_get` / `flux_map_contains_key` validam `p`, `key` e `entries[i].key_ptr` a cada lookup/probe | `runtime/src/collections/map.c:120-158, 236-248, 331-335` | Checa repetidamente chaves vindas de `flux_tls_str_dup` (arena imortal). |
| P1 | Divergência bytes vs codepoints UTF-8 e truncamento em `\00` em `string.c` | `runtime/src/strings/string.c:36-57, 157-190` | `flux_str_len` = bytes (`strlen`); `flux_rt_str_slice` = bytes 0-based; `flux_str_slice` = codepoints 1-based; `\00` trunca (evidenciado em `id.wast`, `name_annot.wast`, `annotations.wast`). |
| P1 | `flux_utf8_cursor_match` cacheia ponteiro por `head_sig` (8 bytes) + `'\0'` sem checar imortalidade | `runtime/src/strings/string.c:74-88` | Risco teórico de colisão após `free`/`malloc` reutilizar endereço de string dinâmica. |
| P1 | `FLUX_MAX_COLLECTION_CAP = 1000000LL` trunca/ignora escritas silenciosamente | `list.c:110,453-455`, `map.c:19,193` | Falha silenciosa sem erro/panic em coleções > 1M elementos. |
| P1 | Arena TLS (`tls_str_arena`/`tls_obj_arena`) não possui reset/reciclagem entre diretivas ou escopos | `runtime/src/memory/arena.c:93-155` | Pico medido em `fluxwast`: `memory_fill.wast` (WA-2.0) = **2322,8 MB commit**, `memory_copy.wast` (WA-3.0) = **1770,6 MB**, `memory_grow64.wast` (WA-3.0) = **1776,1 MB** — estourando `MAX_CHILD_MEM_BYTES = 1536 MB` em `examples/compliance_wast.py:63`. |
| P2 | `flux_map_key_at` existe em `collections.h`, mas `stdMapKeys` não é exposto | `runtime/include/flux/collections.h:54` | Dificulta iteração/introspecção de mapas em código `.flux`. |
| P2 | `scripts/build_runtime.bat` usa `-Wno-incompatible-pointer-types` | `scripts/build_runtime.bat:11` | Pode mascarar incompatibilidades reais de assinatura C. |
| P2 | Arquivos `.o` antigos presentes em `runtime/src/**/*.o` (`str_fast.c` sem `.o`) | `runtime/src/` | Diretório oficial de objetos é `build/runtime/*.o`; `.o` soltos geram ruído. |
| Investigar | `stdMapContainsKey(m, k) and stdCollectionLength(m[k]) > 0` falha quando combinado em um único `route` | `runtime/tests/repro_map_and_len.flux` | **Isolado — bug no codegen do `fluxc` (fora de `libfluxrt`)**: `fluxc` emitiu `call i64 @flux_map_len(i8* %t36)` sobre uma `list` em vez de `@flux_collection_len` (e `use of undefined value '%t18'` no reprodutível mínimo). |

---

## 3. Decisões Aplicadas (defaults recomendados)

- [x] **Semântica de string**: mantida `stdCollectionLength(str)` em **bytes** (UTF-8 safe para codecs) e contratos documentados em `runtime/include/flux/string.h`. API binária `FluxSlice`/`flux_bytes_*` fica para follow-up arquitetural (evitando stubs).
- [x] **Teto de coleção (`FLUX_MAX_COLLECTION_CAP` / `FLUX_MAP_MAX_CAP`)**: elevado de `1000000LL` para `16777216LL` (16M) + `flux_panic(...)` explícito com tamanho solicitado em estouro/OOM.
- [x] **Fallback `index == 0` em `list.c`**: mantido temporariamente durante transição até validação de `compliance_all.py` e `compliance_wast.py`.
- [x] **Escopo P2**: `flux_map_keys` exposto na runtime (`collections.h`/`map.c`), `-Wno-incompatible-pointer-types` removido de `scripts/build_runtime.bat` (0 avisos), `str_fast.o` confirmado em `lib/libfluxrt.a` e `.o` órfãos removidos de `runtime/src/**/`.

---

## 4. Restrições de Segurança de Memória

- **NUNCA** inserir regiões `MEM_PRIVATE` vindas de `malloc`/`realloc` no `g_immortal_cache`, pois `free()`/`realloc()` podem invalidá-las e causar Access Violation.
- `g_immortal_cache` deve armazenar apenas:
  1. Regiões `MEM_IMAGE` (`.rdata`/`.data` do executável/DLLs).
  2. Chunks de `tls_str_arena` e `tls_obj_arena` (que só são liberados no fim do processo).
- Otimizações de fast-path unchecked só devem ser usadas pelo `fluxc` quando o tipo estático já for garantido (`list of int64`, `list of float64`, etc.).

---

## 5. Plano por Fases

### Fase 0 — Baseline, Testes C e Reprodutor
- [x] Criar `runtime/tests/test_libfluxrt.c` cobrindo:
  - `list`: criação, leitura/escrita 1-based, `list_grow`, >512 chunks de arena, limites e `flux_list_get_i64_trusted` / `flux_list_set_i64_trusted`.
  - `map`: `set`, `get`, `contains_key`, `key_at`, `flux_map_keys`, `flux_list_to_map`, colisões e rehash.
  - `collection_len`: `list`, `set`, `map`, `string` ASCII e UTF-8 multibyte.
  - `flux_is_readable_ptr`: `NULL`, `< 0x10000`, `MEM_IMAGE`, arena TLS, heap `malloc`/`free`.
  - Microbenchmarks (com warmup e `ns/op`).
- [x] Criar `runtime/tests/repro_map_and_len.flux` para isolar `stdMapContainsKey(m, k) and stdCollectionLength(m[k]) > 0` (provado bug no codegen do `fluxc`, fora de `libfluxrt`).
- [x] Registrar tempos de baseline antes de alterar qualquer `.c`.

### Fase 1 (P0) — `flux_is_readable_ptr`, `flux_collection_len` e Hot Paths (`list.c`, `map.c`, `arena.c`)
- [x] **`list.c` (`g_immortal_cache`)**:
  - Adicionar fast-path escalar MRU (`g_immortal_last_base`/`g_immortal_last_end`) antes do loop.
  - Fazer *coalescing* de regiões adjacentes/sobrepostas em `flux_register_immortal_region`.
  - Permitir crescimento dinâmico (512 até 65536 entradas) com inicialização lazy compatível com C (`NULL` -> `g_immortal_cache_static`).
  - Expor `flux_is_immortal_ptr`.
- [x] **`list.c` (`flux_list_get_val` / `flux_list_get_val_fast`)**:
  - Unificar ambas em `flux_list_get_val_impl` eliminando duplicação.
  - Fazer **1** único `flux_is_readable_ptr(list, sizeof(flux_simd_list_t) + sizeof(uint64_t))` (fallback `sizeof(flux_simd_list_t)` apenas se falhar).
  - Checar `magic == FLUX_LIST_OBJ_MAGIC` uma única vez antes de decidir validar `rows`.
  - Criar `flux_list_get_i64_trusted` / `flux_list_set_i64_trusted` (sem `VirtualQuery`, sem `flux_set_last_tag`) para futuro uso do codegen tipado do `fluxc`.
- [x] **`list.c` (`flux_collection_len`)**:
  - Substituir a cascata por **1** leitura validada de `flux_simd_list_t` + despacho direto em `l->kind`, caindo em `flux_str_len` apenas se não for coleção.
- [x] **`list.c` (`flux_is_collection_ptr`)**:
  - Fazer 1 checagem de `sizeof(flux_simd_list_t) + sizeof(uint64_t)` em vez de 2 quando `kind` válido.
- [x] **`map.c`**:
  - Validar `FluxMapObj` uma única vez via `validate_map_obj` (`magic == FLUX_MAP_MAGIC`) em `get`/`get_float`/`get_tag`/`contains_key`/`len`.
  - Evitar `flux_is_readable_ptr(entries[eidx].key_ptr, 1)` em mapas `FluxMapObj` confiáveis (chaves em arena imortal).
  - Evitar validação dupla da `key` em `flux_map_set` via `map_find_entry_hash_checked`.
  - Comparar hash e primeiro byte (`k[0] == k0`) antes de `strcmp`.
- [x] **`arena.c`**:
  - Tratar overflow de alinhamento/tamanho e falha de `malloc` em `flux_arena_alloc_new_chunk`, `flux_tls_str_alloc` e `flux_tls_obj_alloc` com `flux_panic(...)` informativo.
  - Nota: reset/reciclagem da arena TLS entre diretivas do `fluxwast` permanece como melhoria arquitetural separada.

### Fase 2 (P0) — Tag Rings TLS e `flux_infer_tag` (`list.c`)
- [x] Em `flux_set_last_tag`: retorno rápido quando `(tag, val)` já está no topo (`g_flux_last_tag`/`g_flux_last_val`), quando `tag == 0 || tag >= 4`, ou quando `exp == 0 || exp == 0x7FF`; em `flux_tag_ring_push`, pular remoção/push se `val` já estiver no topo.
- [x] Em `flux_infer_tag`: retorno rápido para inteiros pequenos (`val >= -0x10000 && val < 0x10000`) preservando `g_flux_last_tag > 0 && g_flux_last_val == val` (ex.: `bool` `true`) sem chamar `flux_is_readable_ptr` nem varrer os rings.
- [x] Evitar chamada a `flux_infer_tag` em `flux_list_push`, `flux_list_push_back_copy`, `flux_list_set_tagged`, `flux_set_add_tagged` e `flux_map_set` sempre que `tag != 0`.

### Fase 3 (P1) — UTF-8, Byte vs Codepoint e Segurança de Cache (`string.c`, `flux/string.h`)
- [x] Adicionar fast-path single-pass em `flux_str_slice` para ASCII `<= 64` bytes (qualquer `e`) e UTF-8 com `s, e <= 64`, eliminando `flux_is_readable_ptr` e varreduras duplicadas.
- [x] Documentar e declarar contratos em `runtime/include/flux/string.h` (`flux_str_len`, `flux_std_string_byte_length`, `flux_str_char_len`, `flux_str_utf8_len`, `flux_rt_str_slice`, `flux_str_slice`).
- [x] Validar `flux_utf8_cursor_match` / `flux_utf8_cursor_populate` com fast-path imortal (`flux_is_immortal_ptr`) e fallback seguro com `head_sig + tail_sig + '\0'` para strings `malloc` (mantendo lexing O(N) em vez de O(N²) em arquivos/transforms grandes); `flux_std_io_read_file` e `flux_std_io_read_binary_file` (`file.c`) migrados para `flux_tls_str_alloc`.
- [x] Regressão pós-bootstrap: corrigido bug `e <= i` no fast-path ASCII/misto de `flux_str_slice` (`string.c`) e cobertas strings `> 64` bytes + `malloc` de 20 KB + `flux_std_io_read_file` em `test_libfluxrt.c`.
- [ ] Follow-up futuro (não iniciado): API `FluxSlice { ptr, byte_len }` (`flux_bytes_*`) para dados binários com `\00` sem `__FXBHEX__:`.

### Fase 4 (P2) — Robustez, `set.c`, `flux_map_keys`, Build e Limpeza
- [x] Elevar `FLUX_MAX_COLLECTION_CAP` (`list.c`) e `FLUX_MAP_MAX_CAP` (`map.c`) para `16777216LL` (16M) e trocar truncamentos silenciosos / falhas de `malloc`/`realloc` por `flux_panic(...)` com tamanho solicitado.
- [x] Eliminar `strdup`/`free` temporário para chaves string em `flux_list_to_map` (`map.c`).
- [x] Padronizar documentação de ownership `malloc`/`free` em `set.c` e proteger `flux_set_free` com validação de `FLUX_SET_MAGIC` + zeragem de `magic` após liberar.
- [x] Expor `flux_map_keys(void *p)` em `runtime/src/collections/map.c` e `runtime/include/flux/collections.h` (pronto para futura ligação de `stdMapKeys` no compilador).
- [x] Em `scripts/build_runtime.bat`: remover `-Wno-incompatible-pointer-types` (0 avisos/erros), confirmar `str_fast.o` dentro de `lib/libfluxrt.a` e adicionar subcomando opcional `scripts\build_runtime.bat test`.
- [x] Confirmar `git ls-files -- runtime/src/*.o runtime/src/**/*.o` vazio e remover `.o` órfãos em `runtime/src/**/` (0 restantes) e `build\repro_map_len.ll`.

---

## 6. Resultados de Benchmarks (Baseline vs Final)

| Benchmark | Iterações reais | Baseline | Pós Fases 0–4 | Ganho |
| --- | :---: | :---: | :---: | :---: |
| `flux_list_get_val` | 10M | `92.99 ms` | **`60.57 ms`** (`6.06 ns/op`) | **-34.9% (1.54×)** |
| `flux_list_get_val_fast` | 10M | `82.45 ms` | **`63.01 ms`** (`6.30 ns/op`) | **-23.6% (1.31×)** |
| `flux_list_get_i64_trusted` | 10M | N/A (novo) | **`12.00 ms`** (`1.20 ns/op`) | **7.75× vs baseline `list_get_val`** |
| `flux_map_get` *(rótulo corrigido)* | 156.25K | `3.84 ms` | **`3.31 ms`** (`21.16 ns/op`) | **-13.8% (1.16×)** |
| `flux_collection_len` | 10M | `164.37 ms` | **`43.56 ms`** (`4.36 ns/op`) | **-73.5% (3.77×)** *(30.94 ms na rodada 1)* |
| `flux_infer_tag` (small int) | 10M | N/A (novo) | **`18.51 ms`** (`1.85 ns/op`) | Fast-path sem `VirtualQuery` |
| `flux_str_slice` (ASCII + UTF-8) | 1M | `39.40 ms` | **`20.09 ms`** (`20.09 ns/op`) | **-49.0% (1.96×)** |

> Nota: no benchmark baseline, o rótulo de `flux_map_get` exibia `(10M)`, mas o loop executava `156250` chamadas (`10M / 64`). O loop foi mantido idêntico para comparação justa e o rótulo foi corrigido para `(156.25K)`.

---

## 7. Verificação

- [x] `scripts\build_runtime.bat test` — **OK** (0 avisos, `str_fast.o` em `lib/libfluxrt.a`, todos os testes unitários aprovados).
- [ ] Bootstrap completo (manual, usuário):
  ```bat
  scripts\bootstrap.bat
  ```
- [ ] Certificação oficial W3C (após bootstrap):
  ```bat
  python examples\compliance_wast.py --all --jobs 2 --timeout 150
  ```
- [ ] Regressão dos exemplos canônicos (após bootstrap):
  ```bat
  python examples\compliance_all.py --ca
  ```
