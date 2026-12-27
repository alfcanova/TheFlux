/**
 * TheFlux - WASI Worker for Non-blocking Terminal Execution, Inline Input & MEMFS
 * Uses SharedArrayBuffer + Atomics.wait to pause WASM execution on stdin reads
 * without blocking the main browser UI thread.
 */

"use strict";

importScripts("wasi_runtime.js");

let sharedBuffer = null;
let int32View = null;
let uint8DataView = null;
let inputQueue = [];

self.onmessage = async (e) => {
  const msg = e.data;
  if (msg.type === "start") {
    sharedBuffer = msg.sharedBuffer;
    if (sharedBuffer) {
      int32View = new Int32Array(sharedBuffer);
      uint8DataView = new Uint8Array(sharedBuffer, 16);
    }
    inputQueue = [];

    try {
      await runWasm(msg.wasmBytes, msg.seedFiles || {});
    } catch (err) {
      self.postMessage({ type: "error", message: err.message });
    }
  }
};

async function runWasm(wasmBytes, seedFiles) {
  let instance = null;

  const wasiImportObject = self.TheFluxWasi.createWasiImports({
    getInstance: () => instance,
    seedFiles,
    onWrite: (text) => self.postMessage({ type: "write", text }),
    onGfx: (cmd) => self.postMessage({ type: "gfx", cmd }),
    onExit: (code) => {
      self.postMessage({ type: "exit", code });
      throw new Error(`WASI proc_exit called with code ${code}`);
    },
    onReadStdin: (inst, iovsPtr, iovsLen, nreadPtr) => {
      while (inputQueue.length === 0) {
        if (int32View && sharedBuffer) {
          self.postMessage({ type: "wait_input" });
          Atomics.store(int32View, 0, 0);
          Atomics.wait(int32View, 0, 0);
          const state = Atomics.load(int32View, 0);
          if (state === 1) {
            const byteLen = Atomics.load(int32View, 1);
            for (let i = 0; i < byteLen; i++) {
              inputQueue.push(uint8DataView[i]);
            }
            Atomics.store(int32View, 0, 0);
            break;
          } else if (state === 2) {
            new DataView(inst.exports.memory.buffer).setUint32(nreadPtr, 0, true);
            return 0;
          }
        } else {
          self.postMessage({ type: "wait_input_fallback" });
          break;
        }
      }

      const mem = new Uint8Array(inst.exports.memory.buffer);
      const view = new DataView(mem.buffer);
      let totalRead = 0;

      for (let i = 0; i < iovsLen && inputQueue.length > 0; i++) {
        const ptr = view.getUint32(iovsPtr + i * 8, true);
        const len = view.getUint32(iovsPtr + i * 8 + 4, true);
        const toCopy = Math.min(len, inputQueue.length);
        for (let j = 0; j < toCopy; j++) {
          mem[ptr + j] = inputQueue.shift();
        }
        totalRead += toCopy;
      }

      view.setUint32(nreadPtr, totalRead, true);
      return 0;
    },
  });

  const result = await WebAssembly.instantiate(wasmBytes, wasiImportObject);
  instance = result.instance;

  const exportedTables = Object.entries(instance.exports)
    .filter(([, val]) => typeof WebAssembly.Table !== "undefined" && val instanceof WebAssembly.Table)
    .map(([name, tbl]) => ({ name, length: tbl.length }));
  if (exportedTables.length > 0) {
    self.postMessage({ type: "wasm2_info", tables: exportedTables });
  }

  const exportedMemories = Object.entries(instance.exports)
    .filter(([, val]) => val instanceof WebAssembly.Memory)
    .map(([name]) => name);
  if (exportedMemories.length > 1) {
    self.postMessage({ type: "wasm3_info", memories: exportedMemories });
  }

  if (typeof instance.exports._start === "function") {
    try {
      instance.exports._start();
    } catch (e) {
      if (typeof WebAssembly.Exception !== "undefined" && e instanceof WebAssembly.Exception) {
        throw new Error("Uncaught WebAssembly 3.0 Exception (try_table/tag)");
      }
      if (!e.message || !e.message.includes("WASI proc_exit")) {
        throw e;
      }
    }
  }

  self.postMessage({ type: "done" });
}
