#L ==============================================================================
#L TheFlux Unified WebAssembly 1.0 / 2.0 / 3.0 Toolchain CLI (fluxwas)
#L Arquivo: src/tools/fluxwas/fluxwas.flux
#L Padrao 2A: launcher minimo delegando para FluxWasTool.fdsl
#L ==============================================================================

use RuntimeStdLib
use OsStdLib
use FluxWasTool.fdsl

program (FluxWasCli) {
      stdOsExit(FluxWasTool::fluxWasMain(stdRuntimeGetArgs()))
}
