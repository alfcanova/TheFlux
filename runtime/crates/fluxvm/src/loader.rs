use std::collections::HashMap;
use std::ffi::{c_void, CString};
use std::fs;
use std::path::Path;
use std::sync::Arc;

use crate::bytecode::{
    FvmFuncV2, FvmInsnV2, FvmModuleV2, FvmOpV2, FvmPayload, FvmVal, FvmValTag, SharedFvmModule,
    FVM_CONST_BOOL, FVM_CONST_FLOAT64, FVM_CONST_INT64, FVM_CONST_NIL, FVM_CONST_STRING,
    FVM_FLXB_MAGIC_U32, FVM_FLXB_VERSION,
};
use crate::intrinsics::fvm_intrinsic_resolve;

#[inline(always)]
fn rd_u16(data: &[u8], off: usize) -> u16 {
    u16::from_le_bytes([data[off], data[off + 1]])
}

#[inline(always)]
fn rd_u32(data: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]])
}

#[inline(always)]
fn rd_u64(data: &[u8], off: usize) -> u64 {
    u64::from_le_bytes([
        data[off],
        data[off + 1],
        data[off + 2],
        data[off + 3],
        data[off + 4],
        data[off + 5],
        data[off + 6],
        data[off + 7],
    ])
}

pub fn fnv1a_64(data: &[u8]) -> u64 {
    let mut h: u64 = 14695981039346656037;
    for &b in data {
        h ^= b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h
}

fn strip_agent_prefix(s: &str) -> &str {
    match s.find("::") {
        Some(idx) if idx + 2 < s.len() => &s[idx + 2..],
        _ => s,
    }
}

pub fn load_module_from_bytes(data: &[u8]) -> Result<SharedFvmModule, String> {
    if data.len() < 40 {
        return Err("Invalid FLXB v2 bytecode: file too small (< 40 bytes)".to_string());
    }

    let magic = rd_u32(data, 0);
    if magic != FVM_FLXB_MAGIC_U32 {
        if matches!(data[0], b'{' | b' ' | b'\n' | b'\r') {
            return Err("Legacy JSON .fvmbc detected; FVM v2 requires binary FLXB v2 (recompile with fluxc --target vm)".to_string());
        }
        return Err("Invalid magic header: expected 'FLXB' v2 bytecode".to_string());
    }

    let version = rd_u32(data, 4);
    let flags = rd_u32(data, 8);
    let num_strings = rd_u32(data, 12);
    let num_consts = rd_u32(data, 16);
    let num_funcs = rd_u32(data, 20);
    let num_globals = rd_u32(data, 24);
    let total_insns = rd_u32(data, 28);
    let hdr_hash64 = rd_u64(data, 32);

    if version != FVM_FLXB_VERSION {
        return Err(format!(
            "Unsupported FLXB bytecode version {} (expected {})",
            version, FVM_FLXB_VERSION
        ));
    }

    if num_strings > 10_000_000
        || num_consts > 10_000_000
        || num_funcs == 0
        || num_funcs > 1_000_000
        || total_insns > 100_000_000
    {
        return Err("FLXB v2 header counts out of valid bounds".to_string());
    }

    let mut pos: usize = 40;

    // Section 1: String Pool
    let mut strings = Vec::with_capacity(num_strings as usize);
    let mut string_strs = Vec::with_capacity(num_strings as usize);
    for _ in 0..num_strings {
        if pos + 4 > data.len() {
            return Err("Truncated FLXB v2 string pool length".to_string());
        }
        let slen = rd_u32(data, pos) as usize;
        pos += 4;
        if slen > data.len() - pos {
            return Err("Truncated FLXB v2 string data".to_string());
        }
        let slice = &data[pos..pos + slen];
        pos += slen;
        let s = String::from_utf8_lossy(slice).into_owned();
        let cs = CString::new(slice).unwrap_or_else(|_| {
            // Strip interior NULs if any, matching C nul-terminated view
            let clean: Vec<u8> = slice.iter().copied().take_while(|&b| b != 0).collect();
            CString::new(clean).unwrap()
        });
        strings.push(cs);
        string_strs.push(s);
    }

    // Section 2: Constant Pool (12 bytes each)
    let const_bytes = (num_consts as usize)
        .checked_mul(12)
        .ok_or_else(|| "Constant pool size overflow".to_string())?;
    if const_bytes > data.len() - pos {
        return Err("Truncated FLXB v2 constant pool".to_string());
    }
    let mut consts = Vec::with_capacity(num_consts as usize);
    for _ in 0..num_consts {
        let kind = data[pos];
        let raw64 = rd_u64(data, pos + 4);
        pos += 12;

        let cv = match kind {
            FVM_CONST_NIL => FvmVal::nil(),
            FVM_CONST_BOOL => FvmVal::from_bool(raw64 != 0),
            FVM_CONST_INT64 => FvmVal::from_int(raw64 as i64),
            FVM_CONST_FLOAT64 => {
                let sid = raw64 as usize;
                if sid >= strings.len() {
                    return Err("Invalid float constant string_id".to_string());
                }
                    let f = string_strs[sid].trim().parse::<f64>().unwrap_or_else(|_| {
                        unsafe { libc_strtod(strings[sid].as_ptr(), std::ptr::null_mut()) }
                    });
                FvmVal::from_float(f)
            }
            FVM_CONST_STRING => {
                let sid = raw64 as usize;
                if sid >= strings.len() {
                    return Err("Invalid string constant string_id".to_string());
                }
                FvmVal {
                    tag: FvmValTag::String,
                    flags: 0,
                    aux: 0,
                    extra: strings[sid].as_bytes().len() as u32,
                    payload: FvmPayload {
                        ptr_val: strings[sid].as_ptr() as *mut c_void,
                    },
                }
            }
            _ => return Err("Unknown constant kind in FLXB v2".to_string()),
        };
        consts.push(cv);
    }

    // Section 3: Function Table
    let mut funcs = Vec::with_capacity(num_funcs as usize);
    for _ in 0..num_funcs {
        if pos + 24 > data.len() {
            return Err("Truncated FLXB v2 function header".to_string());
        }
        let key_str_id = rd_u32(data, pos);
        let name_str_id = rd_u32(data, pos + 4);
        let num_params = rd_u16(data, pos + 8);
        let num_regs = rd_u16(data, pos + 10);
        let code_offset = rd_u32(data, pos + 12);
        let code_len = rd_u32(data, pos + 16);
        let ret_type_tag = data[pos + 20];
        let is_stdlib = data[pos + 21];
        pos += 24;

        let np = num_params as usize;
        if np > data.len() - pos {
            return Err("Truncated FLXB v2 function param tags".to_string());
        }
        let param_type_tags = data[pos..pos + np].to_vec();
        pos += np;

        if (key_str_id as usize) >= string_strs.len() || (name_str_id as usize) >= string_strs.len() {
            return Err("Invalid function name string_id".to_string());
        }
        if (code_offset as u64) + (code_len as u64) > (total_insns as u64) {
            return Err("Function code range exceeds total_insns".to_string());
        }

        funcs.push(FvmFuncV2 {
            key_str_id,
            name_str_id,
            key: string_strs[key_str_id as usize].clone(),
            name: string_strs[name_str_id as usize].clone(),
            num_params,
            num_regs,
            code_offset,
            code_len,
            ret_type_tag,
            is_stdlib,
            param_type_tags,
        });
    }

    // Section 4: Instruction Stream (8 bytes each)
    let insn_bytes = (total_insns as usize)
        .checked_mul(8)
        .ok_or_else(|| "Instruction stream size overflow".to_string())?;
    if insn_bytes > data.len() - pos {
        return Err("Truncated FLXB v2 instruction stream".to_string());
    }
    let mut insns = Vec::with_capacity(total_insns as usize);
    for _ in 0..total_insns {
        insns.push(FvmInsnV2 {
            op: data[pos],
            aux: data[pos + 1],
            dst: rd_u16(data, pos + 2),
            imm32: rd_u32(data, pos + 4),
        });
        pos += 8;
    }

    // Load-time symbol resolution: CALL_SYM -> CALL_LOCAL or CALL_INTRINSIC
    let mut fn_table: HashMap<String, u32> = HashMap::with_capacity(funcs.len() * 3);
    for (fid, f) in funcs.iter().enumerate().skip(1) {
        let fid_u32 = fid as u32;
        fn_table.entry(f.key.clone()).or_insert(fid_u32);
        fn_table.entry(f.name.clone()).or_insert(fid_u32);
        let bare = strip_agent_prefix(&f.key);
        if bare != f.key {
            fn_table.entry(bare.to_string()).or_insert(fid_u32);
        }
    }

    for ins in &mut insns {
        if ins.op == FvmOpV2::CallSym as u8 {
            let sid = ins.imm32 as usize;
            if sid < string_strs.len() {
                let sym = &string_strs[sid];
                let bare = strip_agent_prefix(sym);
                if let Some(&fid) = fn_table.get(sym).or_else(|| fn_table.get(bare)) {
                    ins.op = FvmOpV2::CallLocal as u8;
                    ins.imm32 = fid;
                } else if let Some(iid) = fvm_intrinsic_resolve(sym).or_else(|| fvm_intrinsic_resolve(bare)) {
                    ins.op = FvmOpV2::CallIntrinsic as u8;
                    ins.imm32 = iid;
                }
            }
        }
    }

    let content_hash64 = if hdr_hash64 != 0 {
        hdr_hash64
    } else {
        fnv1a_64(data)
    };

    Ok(Arc::new(FvmModuleV2 {
        version,
        flags,
        content_hash64,
        strings,
        string_strs,
        consts,
        funcs,
        insns,
        num_globals,
    }))
}

pub fn load_module_from_file(path: &Path) -> Result<SharedFvmModule, String> {
    let bytes = fs::read(path)
        .map_err(|e| format!("Cannot open bytecode file '{}': {}", path.display(), e))?;
    load_module_from_bytes(&bytes)
}

extern "C" {
    #[link_name = "strtod"]
    fn libc_strtod(nptr: *const std::ffi::c_char, endptr: *mut *mut std::ffi::c_char) -> f64;
}
