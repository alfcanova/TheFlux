#L ==============================================================================
#L TheFlux Official W3C WebAssembly Script (.wast) Runner CLI (fluxwast)
#L Arquivo: src/tools/fluxwast/fluxwast.flux
#L Padrao 2A: launcher minimo delegando para FluxWastTool.fdsl
#L ==============================================================================

use RuntimeStdLib
use OsStdLib
use FluxWastTool.fdsl

program (FluxWastCli) {
      stdOsExit(FluxWastTool::fluxWastMain(stdRuntimeGetArgs()))
}
