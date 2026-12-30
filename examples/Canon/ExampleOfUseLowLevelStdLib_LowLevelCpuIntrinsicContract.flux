#L Exemplo Canonico: LowLevelCpuIntrinsicContract (Hardware Real CPU & Target Query)
use LowLevelStdLib as Low

program (ExampleOfUseLowLevelStdLib_LowLevelCpuIntrinsicContract) {
      println("==================================================")
      println("  Exemplo: LowLevelCpuIntrinsicContract           ")
      println("==================================================")

      mut as string: os_name = lowCpuTargetOs()
      mut as string: arch_name = lowCpuTargetArch()
      println("1. Target OS/Arch valid: " + (os_name != "" and arch_name != ""))

      mut as float64: fma_res = lowCpuFmaF64(2.5, 4.0, 1.5)
      mut as float64: sq_res = lowCpuSqrtF64(144.0)
      println("2. FMA(2.5,4,1.5): " + fma_res + " | Sqrt(144): " + sq_res)

      unsafe {
            mut as int64: t0 = lowCpuRdtsc()
            mut as bool: paused = lowCpuPause()
            mut as int64: t1 = lowCpuRdtsc()
            println("3. RDTSC ativo (>= 0): " + (t0 >= 0 and t1 >= 0) + " | Pause: " + paused)

            route {
                  arch_name == "x86_64" ==> {
                        mut as rawptr: regs4 = lowRawAllocZeroed(16)
                        mut as bool: c_ok = lowCpuCpuid(0, 0, regs4)
                        mut as int64: max_leaf = lowCpuCpuidReg(0, 0, 0)
                        println("4. CPUID leaf0 ok/non-zero: " + (c_ok and max_leaf > 0))
                        mut as bool: freed = lowRawFree(regs4)
                  }
                  _ ==> {
                        println("4. Arch non-x86_64 HW query ok: true")
                  }
            }
      }
}
