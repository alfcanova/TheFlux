/**
 * TheFlux - Shared WASI Preview 1 Runtime (MEMFS) + FluxHostBridge (flux_host.call)
 * Used by both wasi_worker.js (Web Worker) and index.html (synchronous fallback).
 */

(function (globalScope) {
  "use strict";

  const decoder = new TextDecoder("utf-8");
  const encoder = new TextEncoder();

  // WASI errno constants
  const ESUCCESS = 0;
  const EBADF = 8;
  const EEXIST = 20;
  const EINVAL = 28;
  const EISDIR = 31;
  const ENOENT = 44;
  const ENOSYS = 52;
  const ENOTDIR = 54;
  const ENOTEMPTY = 55;
  const ESPIPE = 70;

  // WASI file types & flags
  const FILETYPE_CHARACTER_DEVICE = 2;
  const FILETYPE_DIRECTORY = 3;
  const FILETYPE_REGULAR_FILE = 4;

  const OFLAG_CREAT = 1;
  const OFLAG_DIRECTORY = 2;
  const OFLAG_EXCL = 4;
  const OFLAG_TRUNC = 8;
  const FDFLAG_APPEND = 1;

  class WasiMemFs {
    constructor(seedFiles = {}) {
      this.nextIno = 1n;
      this.nextFd = 4; // 0=stdin, 1=stdout, 2=stderr, 3=preopen "."
      this.cwd = "/";
      const nowNs = this._nowNs();
      this.root = {
        type: "dir",
        ino: this.nextIno++,
        atim: nowNs,
        mtim: nowNs,
        ctim: nowNs,
        children: new Map(),
      };
      this.fds = new Map();
      this.fds.set(3, {
        node: this.root,
        path: ".",
        offset: 0,
        flags: 0,
        isPreopen: true,
      });

      for (const [relPath, content] of Object.entries(seedFiles || {})) {
        this.writeTextFile(relPath, String(content));
      }
    }

    _nowNs() {
      return BigInt(Date.now()) * 1000000n;
    }

    _splitPath(rawPath, baseNodePath = ".") {
      const clean = (rawPath || "").replace(/\\/g, "/");
      const parts = [];
      if (!clean.startsWith("/") && baseNodePath && baseNodePath !== ".") {
        for (const seg of baseNodePath.split("/")) {
          if (seg && seg !== ".") parts.push(seg);
        }
      }
      for (const seg of clean.split("/")) {
        if (!seg || seg === ".") continue;
        if (seg === "..") {
          if (parts.length > 0) parts.pop();
        } else {
          parts.push(seg);
        }
      }
      return parts;
    }

    _resolve(dirfd, rawPath) {
      const dirEntry = this.fds.get(dirfd);
      if (!dirEntry || dirEntry.node.type !== "dir") {
        return { err: EBADF };
      }
      const parts = this._splitPath(rawPath, dirEntry.path);
      let cur = this.root;
      for (let i = 0; i < parts.length; i++) {
        if (cur.type !== "dir") return { err: ENOTDIR };
        const next = cur.children.get(parts[i]);
        if (!next) {
          return { err: ENOENT, parts, parent: cur, name: parts[i], missingAt: i };
        }
        cur = next;
      }
      let parent = this.root;
      for (let i = 0; i < parts.length - 1; i++) {
        parent = parent.children.get(parts[i]);
      }
      return {
        err: ESUCCESS,
        node: cur,
        parent,
        name: parts[parts.length - 1] || ".",
        parts,
      };
    }

    _resolveFromCwd(rawPath) {
      const base = this.cwd === "/" ? "." : this.cwd.replace(/^\/+/, "");
      const parts = this._splitPath(rawPath, base);
      let cur = this.root;
      for (let i = 0; i < parts.length; i++) {
        if (cur.type !== "dir") return { err: ENOTDIR };
        const next = cur.children.get(parts[i]);
        if (!next) return { err: ENOENT, parts, parent: cur, name: parts[i], missingAt: i };
        cur = next;
      }
      let parent = this.root;
      for (let i = 0; i < parts.length - 1; i++) {
        parent = parent.children.get(parts[i]);
      }
      return { err: ESUCCESS, node: cur, parent, name: parts[parts.length - 1] || ".", parts };
    }

    _ensureParentDirs(parts) {
      let cur = this.root;
      for (let i = 0; i < parts.length - 1; i++) {
        const seg = parts[i];
        let child = cur.children.get(seg);
        if (!child) {
          const now = this._nowNs();
          child = { type: "dir", ino: this.nextIno++, atim: now, mtim: now, ctim: now, children: new Map() };
          cur.children.set(seg, child);
        }
        if (child.type !== "dir") return null;
        cur = child;
      }
      return cur;
    }

    writeBytesFile(relPath, bytes, append = false) {
      const base = this.cwd === "/" ? "." : this.cwd.replace(/^\/+/, "");
      const parts = this._splitPath(relPath, base);
      if (parts.length === 0) return false;
      const parent = this._ensureParentDirs(parts);
      if (!parent) return false;
      const name = parts[parts.length - 1];
      const now = this._nowNs();
      const existing = parent.children.get(name);
      if (append && existing && existing.type === "file") {
        const merged = new Uint8Array(existing.data.length + bytes.length);
        merged.set(existing.data);
        merged.set(bytes, existing.data.length);
        existing.data = merged;
        existing.mtim = now;
      } else {
        parent.children.set(name, {
          type: "file",
          ino: this.nextIno++,
          atim: now,
          mtim: now,
          ctim: now,
          data: new Uint8Array(bytes),
        });
      }
      parent.mtim = now;
      return true;
    }

    writeTextFile(relPath, text, append = false) {
      return this.writeBytesFile(relPath, encoder.encode(text), append);
    }

    readBytesFile(relPath) {
      const r = this._resolveFromCwd(relPath);
      if (r.err !== ESUCCESS || r.node.type !== "file") return null;
      return r.node.data;
    }

    readTextFile(relPath) {
      const b = this.readBytesFile(relPath);
      return b ? decoder.decode(b) : "";
    }

    fileExists(relPath) {
      const r = this._resolveFromCwd(relPath);
      return r.err === ESUCCESS && r.node.type === "file";
    }

    dirExists(relPath) {
      const r = this._resolveFromCwd(relPath);
      return r.err === ESUCCESS && r.node.type === "dir";
    }

    createDir(relPath) {
      const base = this.cwd === "/" ? "." : this.cwd.replace(/^\/+/, "");
      const parts = this._splitPath(relPath, base);
      let cur = this.root;
      for (const seg of parts) {
        let next = cur.children.get(seg);
        if (!next) {
          const now = this._nowNs();
          next = { type: "dir", ino: this.nextIno++, atim: now, mtim: now, ctim: now, children: new Map() };
          cur.children.set(seg, next);
        } else if (next.type !== "dir") {
          return false;
        }
        cur = next;
      }
      return true;
    }

    removeDir(relPath) {
      const r = this._resolveFromCwd(relPath);
      if (r.err !== ESUCCESS || r.node.type !== "dir" || r.node === this.root) return false;
      if (r.node.children.size > 0) return false;
      return r.parent.children.delete(r.name);
    }

    deleteFile(relPath) {
      const r = this._resolveFromCwd(relPath);
      if (r.err !== ESUCCESS || r.node.type !== "file") return false;
      return r.parent.children.delete(r.name);
    }

    copyFile(srcPath, dstPath) {
      const b = this.readBytesFile(srcPath);
      if (!b) return false;
      return this.writeBytesFile(dstPath, b, false);
    }

    moveFile(srcPath, dstPath) {
      if (!this.copyFile(srcPath, dstPath)) return false;
      return this.deleteFile(srcPath);
    }

    listDir(relPath) {
      const r = this._resolveFromCwd(relPath || ".");
      if (r.err !== ESUCCESS || r.node.type !== "dir") return [];
      return Array.from(r.node.children.keys()).sort();
    }

    open(dirfd, rawPath, oflags, fdflags) {
      const res = this._resolve(dirfd, rawPath);
      if (res.err !== ESUCCESS) {
        if (
          res.err === ENOENT &&
          (oflags & OFLAG_CREAT) &&
          res.missingAt === res.parts.length - 1 &&
          res.parent &&
          res.parent.type === "dir"
        ) {
          if (oflags & OFLAG_DIRECTORY) return { err: ENOENT };
          const now = this._nowNs();
          const node = {
            type: "file",
            ino: this.nextIno++,
            atim: now,
            mtim: now,
            ctim: now,
            data: new Uint8Array(0),
          };
          res.parent.children.set(res.name, node);
          res.parent.mtim = now;
          const fd = this.nextFd++;
          this.fds.set(fd, {
            node,
            path: res.parts.join("/") || ".",
            offset: 0,
            flags: fdflags,
            isPreopen: false,
          });
          return { err: ESUCCESS, fd };
        }
        return { err: res.err };
      }

      const node = res.node;
      if ((oflags & OFLAG_CREAT) && (oflags & OFLAG_EXCL)) return { err: EEXIST };
      if ((oflags & OFLAG_DIRECTORY) && node.type !== "dir") return { err: ENOTDIR };
      if ((oflags & OFLAG_TRUNC) && node.type === "file") {
        node.data = new Uint8Array(0);
        node.mtim = this._nowNs();
      }

      const fd = this.nextFd++;
      this.fds.set(fd, {
        node,
        path: res.parts.join("/") || ".",
        offset: (fdflags & FDFLAG_APPEND) && node.type === "file" ? node.data.length : 0,
        flags: fdflags,
        isPreopen: false,
      });
      return { err: ESUCCESS, fd };
    }
  }

  function writeFilestat(view, ptr, node) {
    view.setBigUint64(ptr + 0, 1n, true);
    view.setBigUint64(ptr + 8, node.ino, true);
    view.setUint8(ptr + 16, node.type === "dir" ? FILETYPE_DIRECTORY : FILETYPE_REGULAR_FILE);
    view.setBigUint64(ptr + 24, 1n, true);
    view.setBigUint64(ptr + 32, node.type === "file" ? BigInt(node.data.length) : 0n, true);
    view.setBigUint64(ptr + 40, node.atim, true);
    view.setBigUint64(ptr + 48, node.mtim, true);
    view.setBigUint64(ptr + 56, node.ctim, true);
  }

  function bytesToHex(bytes) {
    let out = "";
    for (let i = 0; i < bytes.length; i++) {
      out += bytes[i].toString(16).padStart(2, "0");
    }
    return out;
  }

  function hexToBytes(hex) {
    const clean = (hex || "").replace(/[^0-9a-fA-F]/g, "");
    const out = new Uint8Array(Math.floor(clean.length / 2));
    for (let i = 0; i < out.length; i++) {
      out[i] = parseInt(clean.slice(i * 2, i * 2 + 2), 16) || 0;
    }
    return out;
  }

  function bytesToBase64(bytes) {
    let bin = "";
    for (let i = 0; i < bytes.length; i++) bin += String.fromCharCode(bytes[i]);
    return btoa(bin);
  }

  function base64ToBytes(b64) {
    try {
      const bin = atob((b64 || "").trim());
      const out = new Uint8Array(bin.length);
      for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
      return out;
    } catch (_e) {
      return new Uint8Array(0);
    }
  }

  /**
   * Implements `flux_host.call(op_id, req_ptr, arena_top) -> i64` matching
   * `src/CompilerLib/backends/was/WasHostBridge.fdsl`.
   */
  class FluxHostBridge {
    constructor(memfs, getMemory, onExit, onGfx) {
      this.memfs = memfs;
      this.getMemory = getMemory;
      this.onExit = onExit;
      this.onGfx = onGfx || (() => {});
      this.envMap = new Map([["FLUX_CI", "1"]]);
      this.windows = new Map();
      this.nextWinId = 1;
      this.startTimeMs = Date.now();
    }

    _mem() {
      const memory = this.getMemory();
      return { memory, u8: new Uint8Array(memory.buffer), view: new DataView(memory.buffer) };
    }

    _ensureCapacity(arenaTop, needEnd) {
      const memory = this.getMemory();
      if (needEnd > memory.buffer.byteLength) {
        const missingPages = Math.ceil((needEnd - memory.buffer.byteLength) / 65536);
        if (missingPages > 0) memory.grow(missingPages);
      }
      return arenaTop;
    }

    _alloc(state, sz) {
      const sz8 = Math.max(8, Math.ceil(sz / 8) * 8);
      const ptr = state.arena;
      state.arena += sz8;
      this._ensureCapacity(state.arena, state.arena);
      return ptr;
    }

    _unwrapPtr(rawPtr) {
      const { view } = this._mem();
      let ptr = rawPtr >>> 0;
      for (let steps = 0; ptr > 0 && steps < 16; steps++) {
        if (ptr + 12 > view.byteLength) break;
        const tag = view.getInt32(ptr, true);
        const sta = view.getInt32(ptr + 4, true);
        if (tag === 6 && sta !== 0) {
          ptr = view.getUint32(ptr + 8, true);
        } else {
          break;
        }
      }
      return ptr;
    }

    _readStr(rawPtr) {
      const ptr = this._unwrapPtr(rawPtr);
      if (ptr <= 0) return "";
      const { u8, view } = this._mem();
      if (ptr + 8 > view.byteLength) return "";
      const tag = view.getInt32(ptr, true);
      if (tag === 3) {
        const slen = view.getInt32(ptr + 4, true);
        if (slen <= 0 || ptr + 8 + slen > u8.length) return "";
        return decoder.decode(u8.subarray(ptr + 8, ptr + 8 + slen));
      }
      if (tag === 1) return String(view.getBigInt64(ptr + 8, true));
      if (tag === 7) return view.getBigInt64(ptr + 8, true) !== 0n ? "true" : "false";
      if (tag === 2) return String(view.getFloat64(ptr + 8, true));
      return "";
    }

    _readI64(rawPtr) {
      const ptr = this._unwrapPtr(rawPtr);
      if (ptr <= 0) return 0;
      const { view } = this._mem();
      if (ptr + 16 > view.byteLength) return 0;
      const tag = view.getInt32(ptr, true);
      if (tag === 1) return Number(view.getBigInt64(ptr + 8, true));
      if (tag === 7) return view.getBigInt64(ptr + 8, true) !== 0n ? 1 : 0;
      if (tag === 2) return Math.trunc(view.getFloat64(ptr + 8, true));
      if (tag === 3) return parseInt(this._readStr(ptr), 10) || 0;
      return 0;
    }

    _readList(rawPtr, depth = 0) {
      if (depth >= 16) return [];
      const ptr = this._unwrapPtr(rawPtr);
      if (ptr <= 0) return [];
      const { view } = this._mem();
      if (ptr + 16 > view.byteLength) return [];
      const tag = view.getInt32(ptr, true);
      if (tag !== 4) return [];
      const len = view.getInt32(ptr + 4, true);
      const dp = view.getUint32(ptr + 12, true);
      const out = [];
      for (let i = 0; i < len; i++) {
        const ep = view.getUint32(dp + i * 4, true);
        out.push(this._readData(ep, depth + 1));
      }
      return out;
    }

    _readData(rawPtr, depth = 0) {
      if (depth >= 16) return "";
      const ptr = this._unwrapPtr(rawPtr);
      if (ptr <= 0) return 0;
      const { view } = this._mem();
      if (ptr + 16 > view.byteLength) return 0;
      const tag = view.getInt32(ptr, true);
      if (tag === 0) return 0;
      if (tag === 1) return Number(view.getBigInt64(ptr + 8, true));
      if (tag === 2) return view.getFloat64(ptr + 8, true);
      if (tag === 3) return this._readStr(ptr);
      if (tag === 7) return view.getBigInt64(ptr + 8, true) !== 0n;
      if (tag === 4) return this._readList(ptr, depth + 1);
      return 0;
    }

    _boxNone(state) {
      const p = this._alloc(state, 16);
      const { view } = this._mem();
      view.setInt32(p, 0, true);
      view.setInt32(p + 4, 0, true);
      view.setBigInt64(p + 8, 0n, true);
      return p;
    }

    _boxI64(state, v) {
      const p = this._alloc(state, 16);
      const { view } = this._mem();
      view.setInt32(p, 1, true);
      view.setInt32(p + 4, 0, true);
      view.setBigInt64(p + 8, BigInt(Math.trunc(v)), true);
      return p;
    }

    _boxBool(state, b) {
      const p = this._alloc(state, 16);
      const bi = b ? 1 : 0;
      const { view } = this._mem();
      view.setInt32(p, 7, true);
      view.setInt32(p + 4, bi, true);
      view.setBigInt64(p + 8, BigInt(bi), true);
      return p;
    }

    _boxStr(state, s) {
      const bytes = encoder.encode(String(s));
      const p = this._alloc(state, 8 + bytes.length + 1);
      const { u8, view } = this._mem();
      view.setInt32(p, 3, true);
      view.setInt32(p + 4, bytes.length, true);
      u8.set(bytes, p + 8);
      u8[p + 8 + bytes.length] = 0;
      return p;
    }

    _boxData(state, v) {
      if (typeof v === "boolean") return this._boxBool(state, v);
      if (typeof v === "number") return this._boxI64(state, v);
      if (Array.isArray(v)) return this._boxList(state, v);
      return this._boxStr(state, v == null ? "" : String(v));
    }

    _boxList(state, xs) {
      const ptrs = xs.map((item) => this._boxData(state, item));
      const cap = Math.max(4, ptrs.length);
      const dp = this._alloc(state, cap * 4);
      {
        const { view } = this._mem();
        for (let i = 0; i < ptrs.length; i++) {
          view.setUint32(dp + i * 4, ptrs[i] >>> 0, true);
        }
      }
      const p = this._alloc(state, 16);
      {
        const { view } = this._mem();
        view.setInt32(p, 4, true);
        view.setInt32(p + 4, ptrs.length, true);
        view.setInt32(p + 8, cap, true);
        view.setUint32(p + 12, dp >>> 0, true);
      }
      return p;
    }

    _execIo(state, opId, ap) {
      const s0 = () => this._readStr(ap[0] || 0);
      const s1 = () => this._readStr(ap[1] || 0);
      switch (opId) {
        case 101: return this._boxBool(state, this.memfs.fileExists(s0()));
        case 102: return this._boxBool(state, this.memfs.dirExists(s0()));
        case 103: return this._boxBool(state, this.memfs.createDir(s0()));
        case 104: return this._boxBool(state, this.memfs.removeDir(s0()));
        case 105: return this._boxBool(state, this.memfs.deleteFile(s0()));
        case 106: return this._boxBool(state, this.memfs.copyFile(s0(), s1()));
        case 107: return this._boxBool(state, this.memfs.moveFile(s0(), s1()));
        case 108: {
          const b = this.memfs.readBytesFile(s0());
          return this._boxI64(state, b ? b.length : -1);
        }
        case 109: return this._boxStr(state, this.memfs.readTextFile(s0()));
        case 110: {
          const ok = this.memfs.writeTextFile(s0(), s1(), false);
          return this._boxStr(state, ok ? "ok" : "");
        }
        case 111: {
          const ok = this.memfs.writeTextFile(s0(), s1(), true);
          return this._boxStr(state, ok ? "ok" : "");
        }
        case 112: {
          const txt = this.memfs.readTextFile(s0());
          const lines = txt ? txt.replace(/\r\n/g, "\n").split("\n") : [];
          if (lines.length > 0 && lines[lines.length - 1] === "") lines.pop();
          return this._boxList(state, lines);
        }
        case 113: {
          const lines = this._readList(ap[1] || 0).map((x) => String(x));
          const ok = this.memfs.writeTextFile(s0(), lines.join("\n") + (lines.length ? "\n" : ""), false);
          return this._boxStr(state, ok ? "ok" : "");
        }
        case 114: {
          const lines = this._readList(ap[1] || 0).map((x) => String(x));
          const ok = this.memfs.writeTextFile(s0(), lines.join("\n") + (lines.length ? "\n" : ""), true);
          return this._boxStr(state, ok ? "ok" : "");
        }
        case 115: return this._boxList(state, this.memfs.listDir(s0()));
        case 116: {
          const b = this.memfs.readBytesFile(s0());
          return this._boxStr(state, b ? "__FXBHEX__:" + bytesToHex(b) : "");
        }
        case 117: {
          const raw = s1();
          const bytes = raw.startsWith("__FXBHEX__:") ? hexToBytes(raw.slice(11)) : encoder.encode(raw);
          const ok = this.memfs.writeBytesFile(s0(), bytes, false);
          return this._boxStr(state, ok ? "ok" : "");
        }
        case 118: {
          const b = this.memfs.readBytesFile(s0());
          return this._boxStr(state, b ? bytesToHex(b) : "");
        }
        case 119: {
          const ok = this.memfs.writeBytesFile(s0(), hexToBytes(s1()), false);
          return this._boxStr(state, ok ? "ok" : "");
        }
        case 120: {
          const b = this.memfs.readBytesFile(s0());
          return this._boxStr(state, b ? bytesToBase64(b) : "");
        }
        case 121: {
          const ok = this.memfs.writeBytesFile(s0(), base64ToBytes(s1()), false);
          return this._boxStr(state, ok ? "ok" : "");
        }
        default: return this._boxNone(state);
      }
    }

    _execOs(state, opId, ap) {
      const s0 = () => this._readStr(ap[0] || 0);
      const s1 = () => this._readStr(ap[1] || 0);
      switch (opId) {
        case 601: return this._boxStr(state, "wasm32");
        case 602: {
          const target = s0();
          if (this.memfs.dirExists(target)) {
            this.memfs.cwd = target.startsWith("/") ? target : "/" + target;
            return this._boxBool(state, true);
          }
          return this._boxBool(state, false);
        }
        case 603: return this._boxI64(state, (typeof navigator !== "undefined" && navigator.hardwareConcurrency) || 1);
        case 604: return this._boxStr(state, this.memfs.cwd);
        case 605: return this._boxStr(state, "/");
        case 608: return this._boxStr(state, "web");
        case 609: return this._boxStr(state, this.envMap.get(s0()) || "");
        case 610: return this._boxStr(state, this.envMap.get(s0()) || s1());
        case 611: return this._boxI64(state, 1);
        case 612: return this._boxI64(state, 1);
        case 613: return this._boxBool(state, this.envMap.has(s0()));
        case 614: return this._boxStr(state, "/");
        case 615: return this._boxStr(state, "localhost");
        case 616: return this._boxStr(state, "\n");
        case 617: return this._boxList(state, Array.from(this.envMap.entries()).map(([k, v]) => `${k}=${v}`));
        case 620: return this._boxStr(state, ":");
        case 621: return this._boxStr(state, "web");
        case 622: {
          this.envMap.set(s0(), s1());
          return this._boxBool(state, true);
        }
        case 624: return this._boxStr(state, "/tmp");
        case 625: {
          this.envMap.delete(s0());
          return this._boxBool(state, true);
        }
        case 626: return this._boxI64(state, Date.now() - this.startTimeMs);
        case 627: return this._boxStr(state, "web");
        case 628: {
          const code = this._readI64(ap[0] || 0);
          if (this.onExit) this.onExit(code);
          return this._boxNone(state);
        }
        default: return this._boxNone(state);
      }
    }

    _execGfx(state, opId, ap) {
      const i = (idx) => this._readI64(ap[idx] || 0);
      const s = (idx) => this._readStr(ap[idx] || 0);
      switch (opId) {
        case 701: {
          const wid = this.nextWinId++;
          const w = i(0) || 800;
          const h = i(1) || 600;
          const title = s(2) || "TheFlux Gfx";
          this.windows.set(wid, { w, h, title, closed: false });
          this.onGfx({ op: "create", wid, w, h, title });
          return this._boxI64(state, wid);
        }
        case 702: {
          const wid = i(0);
          const win = this.windows.get(wid);
          if (win) win.closed = true;
          this.onGfx({ op: "close", wid });
          return this._boxBool(state, true);
        }
        case 703:
          this.onGfx({ op: "flush", wid: i(0) });
          return this._boxBool(state, true);
        case 704: {
          const win = this.windows.get(i(0));
          return this._boxBool(state, !win || win.closed);
        }
        case 705: {
          const win = this.windows.get(i(0));
          return this._boxI64(state, win ? win.w : 800);
        }
        case 706: {
          const win = this.windows.get(i(0));
          return this._boxI64(state, win ? win.h : 600);
        }
        case 707:
          return this._boxBool(state, true);
        case 708:
          this.onGfx({ op: "clear", wid: i(0), r: i(1), g: i(2), b: i(3) });
          return this._boxBool(state, true);
        case 709:
          this.onGfx({ op: "fillRect", wid: i(0), x: i(1), y: i(2), w: i(3), h: i(4), r: i(5), g: i(6), b: i(7) });
          return this._boxBool(state, true);
        case 710:
          this.onGfx({ op: "drawRect", wid: i(0), x: i(1), y: i(2), w: i(3), h: i(4), r: i(5), g: i(6), b: i(7) });
          return this._boxBool(state, true);
        case 711:
          this.onGfx({ op: "drawLine", wid: i(0), x1: i(1), y1: i(2), x2: i(3), y2: i(4), r: i(5), g: i(6), b: i(7) });
          return this._boxBool(state, true);
        case 712:
          this.onGfx({ op: "drawCircle", wid: i(0), cx: i(1), cy: i(2), rad: i(3), r: i(4), g: i(5), b: i(6) });
          return this._boxBool(state, true);
        case 713:
          this.onGfx({ op: "fillCircle", wid: i(0), cx: i(1), cy: i(2), rad: i(3), r: i(4), g: i(5), b: i(6) });
          return this._boxBool(state, true);
        case 714:
          this.onGfx({ op: "drawText", wid: i(0), x: i(1), y: i(2), text: s(3), r: i(4), g: i(5), b: i(6) });
          return this._boxBool(state, true);
        default:
          return this._boxBool(state, false);
      }
    }

    call(opId, reqPtr, arenaTop) {
      const { view } = this._mem();
      const rp = reqPtr >>> 0;
      let nargs = rp + 4 <= view.byteLength ? view.getInt32(rp, true) : 0;
      if (nargs < 0) nargs = 0;
      if (nargs > 16) nargs = 16;
      const ap = [];
      for (let i = 0; i < nargs; i++) {
        ap.push(view.getUint32(rp + 4 + i * 4, true));
      }

      const state = { arena: arenaTop >>> 0 };
      const dom = Math.floor(opId / 100);
      let resPtr = 0;
      if (dom === 1) resPtr = this._execIo(state, opId, ap);
      else if (dom === 6) resPtr = this._execOs(state, opId, ap);
      else if (dom === 7) resPtr = this._execGfx(state, opId, ap);
      else resPtr = this._boxNone(state);

      return (BigInt(state.arena >>> 0) << 32n) | BigInt(resPtr >>> 0);
    }
  }

  function createWasiImports({ getInstance, seedFiles, onWrite, onReadStdin, onExit, onGfx }) {
    const memfs = new WasiMemFs(seedFiles);
    const bridge = new FluxHostBridge(
      memfs,
      () => getInstance().exports.memory,
      onExit,
      onGfx
    );

    function readStr(ptr, len) {
      const mem = new Uint8Array(getInstance().exports.memory.buffer);
      return decoder.decode(mem.subarray(ptr, ptr + len));
    }

    function readFromNode(node, offset, iovsPtr, iovsLen) {
      const mem = new Uint8Array(getInstance().exports.memory.buffer);
      const view = new DataView(mem.buffer);
      let totalRead = 0;
      let pos = offset;
      for (let i = 0; i < iovsLen; i++) {
        const ptr = view.getUint32(iovsPtr + i * 8, true);
        const len = view.getUint32(iovsPtr + i * 8 + 4, true);
        const avail = Math.max(0, node.data.length - pos);
        const toCopy = Math.min(len, avail);
        if (toCopy > 0) {
          mem.set(node.data.subarray(pos, pos + toCopy), ptr);
          pos += toCopy;
          totalRead += toCopy;
        }
      }
      return { totalRead, newPos: pos };
    }

    function writeToNode(node, offset, iovsPtr, iovsLen) {
      const mem = new Uint8Array(getInstance().exports.memory.buffer);
      const view = new DataView(mem.buffer);
      let totalWritten = 0;
      let pos = offset;
      for (let i = 0; i < iovsLen; i++) {
        const ptr = view.getUint32(iovsPtr + i * 8, true);
        const len = view.getUint32(iovsPtr + i * 8 + 4, true);
        if (len > 0) {
          const endPos = pos + len;
          if (endPos > node.data.length) {
            const grown = new Uint8Array(endPos);
            grown.set(node.data);
            node.data = grown;
          }
          node.data.set(mem.subarray(ptr, ptr + len), pos);
          pos = endPos;
          totalWritten += len;
        }
      }
      node.mtim = memfs._nowNs();
      return { totalWritten, newPos: pos };
    }

    return {
      wasi_snapshot_preview1: {
        fd_write: (fd, iovsPtr, iovsLen, nwrittenPtr) => {
          const inst = getInstance();
          if (fd === 1 || fd === 2) {
            const mem = new Uint8Array(inst.exports.memory.buffer);
            const view = new DataView(mem.buffer);
            let out = "";
            let total = 0;
            for (let i = 0; i < iovsLen; i++) {
              const ptr = view.getUint32(iovsPtr + i * 8, true);
              const len = view.getUint32(iovsPtr + i * 8 + 4, true);
              out += decoder.decode(mem.subarray(ptr, ptr + len));
              total += len;
            }
            view.setUint32(nwrittenPtr, total, true);
            onWrite(out);
            return ESUCCESS;
          }
          const entry = memfs.fds.get(fd);
          if (!entry) return EBADF;
          if (entry.node.type !== "file") return EISDIR;
          const startOffset = entry.flags & FDFLAG_APPEND ? entry.node.data.length : entry.offset;
          const { totalWritten, newPos } = writeToNode(entry.node, startOffset, iovsPtr, iovsLen);
          entry.offset = newPos;
          const view = new DataView(inst.exports.memory.buffer);
          view.setUint32(nwrittenPtr, totalWritten, true);
          return ESUCCESS;
        },

        fd_pwrite: (fd, iovsPtr, iovsLen, offset, nwrittenPtr) => {
          const entry = memfs.fds.get(fd);
          if (!entry) return EBADF;
          if (entry.node.type !== "file") return EISDIR;
          const { totalWritten } = writeToNode(entry.node, Number(offset), iovsPtr, iovsLen);
          const view = new DataView(getInstance().exports.memory.buffer);
          view.setUint32(nwrittenPtr, totalWritten, true);
          return ESUCCESS;
        },

        fd_read: (fd, iovsPtr, iovsLen, nreadPtr) => {
          const inst = getInstance();
          if (fd === 0) {
            return onReadStdin(inst, iovsPtr, iovsLen, nreadPtr);
          }
          const entry = memfs.fds.get(fd);
          if (!entry) return EBADF;
          if (entry.node.type !== "file") return EISDIR;
          const { totalRead, newPos } = readFromNode(entry.node, entry.offset, iovsPtr, iovsLen);
          entry.offset = newPos;
          entry.node.atim = memfs._nowNs();
          const view = new DataView(inst.exports.memory.buffer);
          view.setUint32(nreadPtr, totalRead, true);
          return ESUCCESS;
        },

        fd_pread: (fd, iovsPtr, iovsLen, offset, nreadPtr) => {
          const entry = memfs.fds.get(fd);
          if (!entry) return EBADF;
          if (entry.node.type !== "file") return EISDIR;
          const { totalRead } = readFromNode(entry.node, Number(offset), iovsPtr, iovsLen);
          const view = new DataView(getInstance().exports.memory.buffer);
          view.setUint32(nreadPtr, totalRead, true);
          return ESUCCESS;
        },

        proc_exit: (code) => {
          onExit(code);
        },

        environ_sizes_get: (environCountPtr, environBufSizePtr) => {
          const view = new DataView(getInstance().exports.memory.buffer);
          view.setUint32(environCountPtr, 0, true);
          view.setUint32(environBufSizePtr, 0, true);
          return ESUCCESS;
        },
        environ_get: () => ESUCCESS,

        args_sizes_get: (argcPtr, argvBufSizePtr) => {
          const view = new DataView(getInstance().exports.memory.buffer);
          view.setUint32(argcPtr, 0, true);
          view.setUint32(argvBufSizePtr, 0, true);
          return ESUCCESS;
        },
        args_get: () => ESUCCESS,

        clock_time_get: (_id, _precision, timePtr) => {
          const view = new DataView(getInstance().exports.memory.buffer);
          const nowNs = BigInt(Math.round(performance.now() * 1e6));
          view.setBigUint64(timePtr, nowNs, true);
          return ESUCCESS;
        },

        fd_close: (fd) => {
          if (fd <= 3) return ESUCCESS;
          return memfs.fds.delete(fd) ? ESUCCESS : EBADF;
        },

        fd_seek: (fd, offset, whence, newOffsetPtr) => {
          if (fd <= 2) return ESPIPE;
          const entry = memfs.fds.get(fd);
          if (!entry) return EBADF;
          if (entry.node.type !== "file") return EISDIR;
          const off = Number(offset);
          let next = entry.offset;
          if (whence === 0) next = off;
          else if (whence === 1) next = entry.offset + off;
          else if (whence === 2) next = entry.node.data.length + off;
          else return EINVAL;
          if (next < 0) return EINVAL;
          entry.offset = next;
          const view = new DataView(getInstance().exports.memory.buffer);
          view.setBigUint64(newOffsetPtr, BigInt(next), true);
          return ESUCCESS;
        },

        fd_tell: (fd, offsetPtr) => {
          const entry = memfs.fds.get(fd);
          if (!entry) return EBADF;
          const view = new DataView(getInstance().exports.memory.buffer);
          view.setBigUint64(offsetPtr, BigInt(entry.offset), true);
          return ESUCCESS;
        },

        fd_sync: () => ESUCCESS,
        fd_datasync: () => ESUCCESS,

        fd_fdstat_get: (fd, statPtr) => {
          const view = new DataView(getInstance().exports.memory.buffer);
          let filetype = FILETYPE_CHARACTER_DEVICE;
          let flags = 0;
          if (fd >= 3) {
            const entry = memfs.fds.get(fd);
            if (!entry) return EBADF;
            filetype = entry.node.type === "dir" ? FILETYPE_DIRECTORY : FILETYPE_REGULAR_FILE;
            flags = entry.flags;
          }
          view.setUint8(statPtr, filetype);
          view.setUint16(statPtr + 2, flags, true);
          view.setBigUint64(statPtr + 8, 0xffffffffffffffffn, true);
          view.setBigUint64(statPtr + 16, 0xffffffffffffffffn, true);
          return ESUCCESS;
        },

        fd_fdstat_set_flags: (fd, flags) => {
          const entry = memfs.fds.get(fd);
          if (!entry) return fd <= 2 ? ESUCCESS : EBADF;
          entry.flags = flags;
          return ESUCCESS;
        },

        fd_filestat_get: (fd, statPtr) => {
          const entry = memfs.fds.get(fd);
          if (!entry) return EBADF;
          writeFilestat(new DataView(getInstance().exports.memory.buffer), statPtr, entry.node);
          return ESUCCESS;
        },

        fd_filestat_set_size: (fd, size) => {
          const entry = memfs.fds.get(fd);
          if (!entry) return EBADF;
          if (entry.node.type !== "file") return EISDIR;
          const newSize = Number(size);
          const next = new Uint8Array(newSize);
          next.set(entry.node.data.subarray(0, Math.min(entry.node.data.length, newSize)));
          entry.node.data = next;
          entry.node.mtim = memfs._nowNs();
          return ESUCCESS;
        },

        fd_filestat_set_times: () => ESUCCESS,

        fd_prestat_get: (fd, prestatPtr) => {
          if (fd !== 3) return EBADF;
          const view = new DataView(getInstance().exports.memory.buffer);
          view.setUint8(prestatPtr, 0);
          view.setUint32(prestatPtr + 4, 1, true);
          return ESUCCESS;
        },

        fd_prestat_dir_name: (fd, pathPtr, pathLen) => {
          if (fd !== 3) return EBADF;
          if (pathLen < 1) return EINVAL;
          new Uint8Array(getInstance().exports.memory.buffer)[pathPtr] = 0x2e;
          return ESUCCESS;
        },

        path_open: (dirfd, _dirflags, pathPtr, pathLen, oflags, _rBase, _rInh, fdflags, openedFdPtr) => {
          const res = memfs.open(dirfd, readStr(pathPtr, pathLen), oflags, fdflags);
          if (res.err !== ESUCCESS) return res.err;
          new DataView(getInstance().exports.memory.buffer).setUint32(openedFdPtr, res.fd, true);
          return ESUCCESS;
        },

        path_filestat_get: (fd, _flags, pathPtr, pathLen, statPtr) => {
          const res = memfs._resolve(fd, readStr(pathPtr, pathLen));
          if (res.err !== ESUCCESS) return res.err;
          writeFilestat(new DataView(getInstance().exports.memory.buffer), statPtr, res.node);
          return ESUCCESS;
        },

        path_filestat_set_times: () => ESUCCESS,

        path_create_directory: (fd, pathPtr, pathLen) => {
          const res = memfs._resolve(fd, readStr(pathPtr, pathLen));
          if (res.err === ESUCCESS) return EEXIST;
          if (res.err !== ENOENT || res.missingAt !== res.parts.length - 1 || !res.parent || res.parent.type !== "dir") {
            return res.err;
          }
          const now = memfs._nowNs();
          res.parent.children.set(res.name, {
            type: "dir",
            ino: memfs.nextIno++,
            atim: now,
            mtim: now,
            ctim: now,
            children: new Map(),
          });
          res.parent.mtim = now;
          return ESUCCESS;
        },

        path_remove_directory: (fd, pathPtr, pathLen) => {
          const res = memfs._resolve(fd, readStr(pathPtr, pathLen));
          if (res.err !== ESUCCESS) return res.err;
          if (res.node.type !== "dir") return ENOTDIR;
          if (res.node.children.size > 0) return ENOTEMPTY;
          if (!res.parent || res.node === memfs.root) return EINVAL;
          res.parent.children.delete(res.name);
          return ESUCCESS;
        },

        path_unlink_file: (fd, pathPtr, pathLen) => {
          const res = memfs._resolve(fd, readStr(pathPtr, pathLen));
          if (res.err !== ESUCCESS) return res.err;
          if (res.node.type === "dir") return EISDIR;
          if (!res.parent) return EINVAL;
          res.parent.children.delete(res.name);
          return ESUCCESS;
        },

        path_rename: (oldFd, oldPathPtr, oldPathLen, newFd, newPathPtr, newPathLen) => {
          const src = memfs._resolve(oldFd, readStr(oldPathPtr, oldPathLen));
          if (src.err !== ESUCCESS) return src.err;
          if (!src.parent || src.node === memfs.root) return EINVAL;
          const dst = memfs._resolve(newFd, readStr(newPathPtr, newPathLen));
          if (dst.err === ESUCCESS) {
            if (!dst.parent) return EINVAL;
            dst.parent.children.set(dst.name, src.node);
            src.parent.children.delete(src.name);
            return ESUCCESS;
          }
          if (dst.err === ENOENT && dst.missingAt === dst.parts.length - 1 && dst.parent && dst.parent.type === "dir") {
            dst.parent.children.set(dst.name, src.node);
            src.parent.children.delete(src.name);
            return ESUCCESS;
          }
          return dst.err;
        },

        path_readlink: () => ENOSYS,

        fd_readdir: (fd, bufPtr, bufLen, cookie, bufusedPtr) => {
          const entry = memfs.fds.get(fd);
          if (!entry) return EBADF;
          if (entry.node.type !== "dir") return ENOTDIR;

          const mem = new Uint8Array(getInstance().exports.memory.buffer);
          const view = new DataView(mem.buffer);
          const names = Array.from(entry.node.children.keys()).sort();
          let idx = Number(cookie);
          let written = 0;

          while (idx < names.length) {
            const name = names[idx];
            const child = entry.node.children.get(name);
            const nameBytes = encoder.encode(name);
            const recSize = 24 + nameBytes.length;
            if (written + recSize > bufLen) break;

            const base = bufPtr + written;
            view.setBigUint64(base + 0, BigInt(idx + 1), true);
            view.setBigUint64(base + 8, child.ino, true);
            view.setUint32(base + 16, nameBytes.length, true);
            view.setUint8(base + 20, child.type === "dir" ? FILETYPE_DIRECTORY : FILETYPE_REGULAR_FILE);
            mem.set(nameBytes, base + 24);

            written += recSize;
            idx++;
          }

          view.setUint32(bufusedPtr, written, true);
          return ESUCCESS;
        },

        sched_yield: () => ESUCCESS,

        poll_oneoff: (_inPtr, _outPtr, _nsubscriptions, neventsPtr) => {
          new DataView(getInstance().exports.memory.buffer).setUint32(neventsPtr, 0, true);
          return ESUCCESS;
        },

        random_get: (bufPtr, bufLen) => {
          const mem = new Uint8Array(getInstance().exports.memory.buffer);
          for (let i = 0; i < bufLen; i++) {
            mem[bufPtr + i] = Math.floor(Math.random() * 256);
          }
          return ESUCCESS;
        },
      },
      flux_host: {
        make_extern: (id) => ({ fluxExternId: id | 0 }),
        extern_id: (obj) => (obj && typeof obj.fluxExternId === "number" ? obj.fluxExternId | 0 : -1),
        call: (opId, reqPtr, arenaTop) => bridge.call(opId, reqPtr, arenaTop),
      },
    };
  }

  globalScope.TheFluxWasi = {
    WasiMemFs,
    FluxHostBridge,
    createWasiImports,
  };
})(typeof self !== "undefined" ? self : window);
