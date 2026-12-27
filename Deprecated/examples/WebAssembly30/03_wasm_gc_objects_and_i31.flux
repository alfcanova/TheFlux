#L ==============================================================================
#L Exemplo 03: WebAssembly 3.0 Wasm GC (rec/sub/struct/array + i31ref Unboxed)
#L ==============================================================================

use ListStdLib

struct (Point3D) {
      mut: .x: int64
      mut: .y: int64
      mut: .label: string
}

program (DemoWasmGcObjects) {
      #L Escalares pequenos usam i31ref unboxed; listas, mapas, strings e structs usam Wasm GC!
      mut as list of data: items = [10, 20, 30, 40]
      items = ListStdLib::listPushBack(items, 50)

      mut as map: dict = map{}
      dict["engine"] = "WasmGC-3.0"
      dict["bits"] = 64

      mut as Point3D: pt = Point3D(
            .x: 7
            .y: 9
            .label: "origin_gc"
      )

      mut as int64: sum = (items[1] as int64) + (items[5] as int64) + pt.x + pt.y
      print("gc_list_len=" + ListStdLib::listLength(items))
      print("gc_sum=" + sum)
      print("gc_map=" + dict["engine"])
      print("gc_struct=" + pt.label)
}
