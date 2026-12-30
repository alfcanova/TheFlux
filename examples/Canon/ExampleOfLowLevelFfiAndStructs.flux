#L Exemplo Canonico: Structs repr(C), sizeof/alignof/offsetof e FFI C/SO Real
use LowLevelStdLib as Low

repr(C) struct (Vec2C) {
      mut: .x: int32
      mut: .y: int64
}

repr(packed) struct (PackedTagC) {
      imut: .kind: int8
      imut: .payload: int64
}

export "C" op fluxMulAdd (as int64: a, as int64: b, as int64: c) as int64 ==> {
      emit(nice, a * b + c, "ok")
}

program (ExampleOfLowLevelFfiAndStructs) {
      println("==================================================")
      println("  Exemplo: FFI Real (libc / Win32 / POSIX) & C-ABI")
      println("==================================================")

      println("1. sizeof(Vec2C): " + lowSizeOfStruct("Vec2C") + " | align: " + lowAlignOfStruct("Vec2C"))
      println("   offsetof(Vec2C, x/y): " + lowOffsetOf("Vec2C", "x") + "/" + lowOffsetOf("Vec2C", "y"))
      println("2. sizeof(PackedTagC): " + lowSizeOfStruct("PackedTagC") + " | offset payload: " + lowOffsetOf("PackedTagC", "payload"))
      println("3. export fluxMulAdd(3,4,5): " + fluxMulAdd(3, 4, 5))

      unsafe {
            mut as int64: slen = libcStrlen("TheFlux-FFI")
            println("4. libc strlen('TheFlux-FFI'): " + slen)

            mut as rawptr: m = libcMalloc(16)
            mut as bool: wrote = lowRawStoreI64(m, 2026)
            println("5. libc malloc + store/load: " + lowRawLoadI64(m))
            libcFree(m)

            mut as int64: pid = 0
            route {
                  lowCpuTargetOs() == "windows" ==> {
                        pid = win32GetCurrentProcessId() as int64
                  }
                  _ ==> {
                        pid = posixGetpid() as int64
                  }
            }
            println("6. Host OS PID ativo (> 0): " + (pid > 0))
      }
}
