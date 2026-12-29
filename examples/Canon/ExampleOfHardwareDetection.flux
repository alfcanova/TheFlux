#L ==============================================================================
#L ExampleOfHardwareDetection.flux
#L Deteccao nativa de SO, CPU, Extended ISA, RAM, Discos, GPU, Rede/Wi-Fi, USB
#L e recomendacao de perfis de otimizacao (portable vs native) via intrinsics.
#L ==============================================================================

use OsStdLib

function (trimStr) (as string: s) as string {
   imut as int64: n = stdCollectionLength(s)
   mut as int64: a = 1
   infinite {
      route {
         a > n ==> { break }
         s[a] == "" ==> { break }
         s[a] == " " or s[a] == "\t" ==> { a = a + 1 }
         _ ==> { break }
      }
   }
   mut as int64: last = a - 1
   mut as int64: k = a
   infinite {
      route {
         k > n ==> { break }
         _ ==> {
            imut as string: ch = s[k]
            route {
               ch == "" ==> { break }
               ch != " " and ch != "\t" ==> { last = k }
               _ ==> {}
            }
            k = k + 1
         }
      }
   }
   route {
      last < a ==> { emit(nice, "", "ok") }
      _ ==> { emit(nice, s[a..last], "ok") }
   }
}

function (startsWithStr) (as string: s, as string: prefix) as bool {
   imut as int64: sn = stdCollectionLength(s)
   imut as int64: pn = stdCollectionLength(prefix)
   route {
      pn == 0 ==> { emit(nice, true, "ok") }
      pn > sn ==> { emit(nice, false, "ok") }
      _ ==> { emit(nice, s[1..pn] == prefix, "ok") }
   }
}

function (containsStr) (as string: hay, as string: needle) as bool {
   imut as int64: hn = stdCollectionLength(hay)
   imut as int64: nn = stdCollectionLength(needle)
   route {
      nn == 0 ==> { emit(nice, true, "ok") }
      nn > hn ==> { emit(nice, false, "ok") }
      _ ==> {}
   }
   mut as int64: i = 1
   imut as int64: limit = hn - nn + 1
   infinite {
      route {
         i > limit ==> { break }
         hay[i..(i + nn - 1)] == needle ==> { emit(nice, true, "ok") }
         _ ==> { i = i + 1 }
      }
   }
   emit(nice, false, "ok")
}

function (stripFreeDisk) (as string: entry) as string {
   imut as int64: n = stdCollectionLength(entry)
   imut as string: tag = ", Free="
   imut as int64: tn = stdCollectionLength(tag)
   route {
      n < tn ==> { emit(nice, entry, "ok") }
      _ ==> {}
   }
   mut as int64: last = 0
   mut as int64: k = 1
   infinite {
      route {
         k > n or entry[k] == "" ==> { break }
         _ ==> {
            last = k
            k = k + 1
         }
      }
   }
   mut as int64: i = 1
   imut as int64: limit = last - tn + 1
   infinite {
      route {
         i > limit ==> { break }
         entry[i..(i + tn - 1)] == tag ==> {
            mut as string: base = ""
            route {
               i > 1 ==> { base = entry[1..(i - 1)] }
               _ ==> {}
            }
            route {
               last > 0 and entry[last] == ")" ==> { emit(nice, base + ")", "ok") }
               _ ==> { emit(nice, base, "ok") }
            }
         }
         _ ==> { i = i + 1 }
      }
   }
   emit(nice, entry, "ok")
}

function (normalizeMemItems) (as list of string: raw_items) as list of string {
   mut as list of string: out = []
   imut as int64: n = stdCollectionLength(raw_items)
   mut as int64: i = 1
   infinite {
      route {
         i > n ==> { break }
         _ ==> {
            imut as string: item = "" + raw_items[i]
            route {
               startsWithStr(item, "Available=") ==> { out = stdListPushBack(out, "Available=detectado") }
               startsWithStr(item, "Load=") ==> { out = stdListPushBack(out, "Load=detectado") }
               startsWithStr(item, "Free=") ==> { out = stdListPushBack(out, "Free=detectado") }
               _ ==> { out = stdListPushBack(out, item) }
            }
            i = i + 1
         }
      }
   }
   emit(nice, out, "ok")
}

function (normalizeDiskItems) (as list of string: raw_items) as list of string {
   mut as list of string: out = []
   imut as int64: n = stdCollectionLength(raw_items)
   mut as int64: i = 1
   infinite {
      route {
         i > n ==> { break }
         _ ==> {
            imut as string: item = "" + raw_items[i]
            out = stdListPushBack(out, stripFreeDisk(item))
            i = i + 1
         }
      }
   }
   emit(nice, out, "ok")
}

function (splitPipe) (as string: s) as list of string {
   mut as list of string: res = []
   imut as int64: n = stdCollectionLength(s)
   mut as int64: start = 1
   mut as int64: i = 1
   infinite {
      route {
         i > n or s[i] == "" ==> { break }
         _ ==> {
            route {
               s[i] == "|" ==> {
                  mut as string: part = ""
                  route {
                     i - 1 >= start ==> { part = trimStr(s[start..(i - 1)]) }
                     _ ==> {}
                  }
                  route { part != "" ==> { res = stdListPushBack(res, part) } _ ==> {} }
                  start = i + 1
               }
               _ ==> {}
            }
            i = i + 1
         }
      }
   }
   route {
      start <= n ==> {
         imut as string: tail = trimStr(s[start..n])
         route { tail != "" ==> { res = stdListPushBack(res, tail) } _ ==> {} }
      }
      _ ==> {}
   }
   emit(nice, res, "ok")
}

function (printTreeBranch) (as string: title, as list of string: items, as bool: is_last_branch) as none {
   mut as string: hdr_prefix = "├── "
   mut as string: child_pad = "│   "
   route {
      is_last_branch ==> {
         hdr_prefix = "└── "
         child_pad = "    "
      }
      _ ==> {}
   }
   println(hdr_prefix + title)
   imut as int64: n = stdCollectionLength(items)
   mut as int64: i = 1
   infinite {
      route {
         i > n ==> { break }
         _ ==> {
            mut as string: conn = "├── "
            route { i == n ==> { conn = "└── " } _ ==> {} }
            println(child_pad + conn + ("" + items[i]))
            i = i + 1
         }
      }
   }
}

program (ExampleOfHardwareDetection) {
   println("TheFlux — Hardware, ISA & Otimizacao")

   imut as string: os_raw = hwOsInfo()
   imut as string: cpu_raw = hwCpuInfo()
   imut as string: isa_raw = hwCpuIsa()
   imut as string: mem_raw = hwMemInfo()
   imut as string: disk_raw = hwDisks()
   imut as string: gpu_raw = hwGpuDevices()
   imut as string: net_raw = hwNetAdapters()
   imut as string: usb_raw = hwUsbDevices()
   imut as string: opt_portable = hwRecommendOptFlags("portable")
   imut as string: opt_native = hwRecommendOptFlags("native")

   imut as list of string: so_items = splitPipe(os_raw)
   printTreeBranch("Sistema Operacional", so_items, false)

   imut as list of string: cpu_items = splitPipe(cpu_raw)
   printTreeBranch("Processador & Extended ISA", cpu_items, false)

   imut as list of string: mem_items = normalizeMemItems(splitPipe(mem_raw))
   printTreeBranch("Memoria RAM", mem_items, false)

   imut as list of string: disk_items = normalizeDiskItems(splitPipe(disk_raw))
   printTreeBranch("Discos / Volumes", disk_items, false)

   imut as list of string: gpu_items = splitPipe(gpu_raw)
   printTreeBranch("Placas de Video (GPU)", gpu_items, false)

   imut as list of string: net_items = splitPipe(net_raw)
   printTreeBranch("Rede / Wi-Fi", net_items, false)

   imut as list of string: usb_items = splitPipe(usb_raw)
   printTreeBranch("Dispositivos USB", usb_items, false)

   imut as list of string: opt_items = [
      "[portable] Distribuicao : " + opt_portable,
      "[native]   Maximo Local : " + opt_native,
      "[validacao] ISA/Mem/Disco detectados : " + (isa_raw != "" and containsStr(os_raw, "Arquitetura=") and containsStr(mem_raw, "Total=") and containsStr(disk_raw, "Total="))
   ]
   printTreeBranch("Flags de Otimizacao Recomendadas", opt_items, true)
}


