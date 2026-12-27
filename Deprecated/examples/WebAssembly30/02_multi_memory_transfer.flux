#L ==============================================================================
#L Exemplo 02: WebAssembly 3.0 Multi-Memory (Isolamento + memory.copy 2 1)
#L ==============================================================================

use Was3Intrinsics

program (DemoMultiMemoryTransfer) {
      #L Copia 8 bytes da assinatura estatica de 64 bits em memory 1 ($mem_rodata64 @ 64)
      #L diretamente para memory 2 ($mem_arena64 @ 4096) via instrucao Wasm 3.0 `memory.copy 2 1`!
      mut as int64: cp = was3MultiMemCopy1To2(4096, 64, 8)
      mut as int64: sig64 = was3Mem64LoadI64(4096)
      print("multi_mem_copy_ok=" + cp)
      print("rodata_to_arena_sig=" + sig64)
}
