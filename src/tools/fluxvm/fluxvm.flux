#L ==============================================================================
#L TheFlux Virtual Machine CLI Self-Hosted (fluxvm)
#L Arquivo: src/tools/fluxvm/fluxvm.flux
#L Versao: 1.1.0
#L ==============================================================================

use RuntimeStdLib
use OsStdLib
use FluxVmTool.fdsl

program (FluxVmMain) {
      stdOsExit(FluxVmTool::fluxVmMain(stdRuntimeGetArgs()))
}
