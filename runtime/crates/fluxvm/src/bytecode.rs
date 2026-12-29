#![allow(dead_code)]

use std::ffi::{c_char, c_void, CStr, CString};
use std::sync::Arc;

pub const FVM_FLXB_MAGIC_U32: u32 = 0x4258_4C46; // 'FLXB' little-endian
pub const FVM_FLXB_VERSION: u32 = 2;
pub const FVM_REG_NONE: u16 = 0xFFFF;

pub const FVM_CONST_NIL: u8 = 0;
pub const FVM_CONST_BOOL: u8 = 1;
pub const FVM_CONST_INT64: u8 = 2;
pub const FVM_CONST_FLOAT64: u8 = 3;
pub const FVM_CONST_STRING: u8 = 4;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FvmOpV2 {
    Nop = 0,
    Halt = 1,
    LoadConst = 2,
    Mov = 3,
    Alloc = 4,

    Add = 5,
    Sub = 6,
    Mul = 7,
    DivF = 8,
    DivI = 9,
    Rem = 10,
    Pow = 11,
    Root = 12,
    Neg = 13,

    Band = 14,
    Bor = 15,
    Bxor = 16,
    Bshl = 17,
    Bshr = 18,
    Bshru = 19,
    Bnot = 20,

    Eq = 21,
    Ne = 22,
    Lt = 23,
    Le = 24,
    Gt = 25,
    Ge = 26,
    And = 27,
    Or = 28,
    Not = 29,
    In = 30,
    Range = 31,

    Jmp = 32,
    Jif = 33,
    Jit = 34,
    ShortCircuit = 35,

    Arg1 = 36,
    Arg2 = 37,
    CallLocal = 38,
    CallSym = 39,
    CallIntrinsic = 40,
    Emit = 41,

    ConstComplex = 42,
    ListInit = 43,
    ListPush = 44,
    MapInit = 45,
    MapSet = 46,
    SetInit = 47,
    SetAdd = 48,
    StructInit = 49,
    StructSetField = 50,
    GetIndex = 51,
    SetIndex = 52,
    GetSlice = 53,
    GetField = 54,
    SetField = 55,
    CollLen = 56,
    CollGet = 57,
    IsList = 58,
    DataflowJoin = 59,
    Cast = 60,
    Print = 61,
    LoadGlobal = 62,
    StoreGlobal = 63,

    AddI64 = 64,
    SubI64 = 65,
    MulI64 = 66,
    IncI64 = 67,
}

impl FvmOpV2 {
    #[inline(always)]
    pub fn from_u8(v: u8) -> Option<Self> {
        if v < 68 {
            // Safety: all values 0..=67 are valid FvmOpV2 variants
            Some(unsafe { std::mem::transmute::<u8, Self>(v) })
        } else {
            None
        }
    }
}

/// Fixed 8-byte instruction matching C `FvmInsnV2`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FvmInsnV2 {
    pub op: u8,
    pub aux: u8,
    pub dst: u16,
    pub imm32: u32,
}

impl FvmInsnV2 {
    #[inline(always)]
    pub fn s1(&self) -> u16 {
        (self.imm32 & 0xFFFF) as u16
    }

    #[inline(always)]
    pub fn s2(&self) -> u16 {
        (self.imm32 >> 16) as u16
    }
}

const _: () = assert!(std::mem::size_of::<FvmInsnV2>() == 8);

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FvmValTag {
    Nil = 0,
    Bool = 1,
    Int = 2,
    Float = 3,
    String = 4,
    List = 5,
    Map = 6,
    Set = 7,
    Struct = 8,
    Complex = 9,
    Outcome = 10,
    Range = 11,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union FvmPayload {
    pub i64_val: i64,
    pub f64_val: f64,
    pub ptr_val: *mut c_void,
}

/// Tagged runtime value (16 bytes on 64-bit, directly compatible with `libfluxrt`).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FvmVal {
    pub tag: FvmValTag,
    pub flags: u8,
    pub aux: u16,
    pub extra: u32,
    pub payload: FvmPayload,
}

const _: () = assert!(std::mem::size_of::<FvmVal>() == 16);

// Safety: FvmVal pointers inside loaded module constants only reference immutable arena strings.
// Runtime execution creates thread-local / per-execution values.
unsafe impl Send for FvmVal {}
unsafe impl Sync for FvmVal {}

impl FvmVal {
    #[inline(always)]
    pub const fn nil() -> Self {
        Self {
            tag: FvmValTag::Nil,
            flags: 0,
            aux: 0,
            extra: 0,
            payload: FvmPayload { i64_val: 0 },
        }
    }

    #[inline(always)]
    pub const fn from_bool(b: bool) -> Self {
        Self {
            tag: FvmValTag::Bool,
            flags: 0,
            aux: 0,
            extra: 0,
            payload: FvmPayload {
                i64_val: if b { 1 } else { 0 },
            },
        }
    }

    #[inline(always)]
    pub const fn from_int(v: i64) -> Self {
        Self {
            tag: FvmValTag::Int,
            flags: 0,
            aux: 0,
            extra: 0,
            payload: FvmPayload { i64_val: v },
        }
    }

    #[inline(always)]
    pub const fn from_float(v: f64) -> Self {
        Self {
            tag: FvmValTag::Float,
            flags: 0,
            aux: 0,
            extra: 0,
            payload: FvmPayload { f64_val: v },
        }
    }

    #[inline(always)]
    pub const fn from_ptr(tag: FvmValTag, ptr: *mut c_void) -> Self {
        Self {
            tag,
            flags: 0,
            aux: 0,
            extra: 0,
            payload: FvmPayload { ptr_val: ptr },
        }
    }

    #[inline(always)]
    pub fn from_cstr_owned(s: *mut c_char) -> Self {
        if s.is_null() {
            return Self::from_str_dup("");
        }
        let len = unsafe { CStr::from_ptr(s).to_bytes().len() } as u32;
        Self {
            tag: FvmValTag::String,
            flags: 0,
            aux: 0,
            extra: len,
            payload: FvmPayload { ptr_val: s as *mut c_void },
        }
    }

    #[inline]
    pub fn from_str_dup(s: &str) -> Self {
        let ptr = unsafe {
            let cs = CString::new(s).unwrap_or_else(|_| CString::new("").unwrap());
            let bytes = cs.as_bytes_with_nul();
            let p = fluxrt::ffi_alloc::malloc(bytes.len()) as *mut u8;
            if !p.is_null() {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len());
            }
            p as *mut c_void
        };
        Self {
            tag: FvmValTag::String,
            flags: 0,
            aux: 0,
            extra: s.len() as u32,
            payload: FvmPayload { ptr_val: ptr },
        }
    }

    #[inline(always)]
    pub fn i64_raw(&self) -> i64 {
        unsafe { self.payload.i64_val }
    }

    #[inline(always)]
    pub fn f64_raw(&self) -> f64 {
        unsafe { self.payload.f64_val }
    }

    #[inline(always)]
    pub fn ptr_raw(&self) -> *mut c_void {
        unsafe { self.payload.ptr_val }
    }
}

#[repr(C)]
pub struct FvmOutcome {
    pub val: FvmVal,
    pub is_fail: u8,
    pub msg: *mut c_char,
}

#[repr(C)]
pub struct FvmRange {
    pub start: i64,
    pub end: i64,
    pub has_start: u8,
    pub has_end: u8,
}

#[derive(Clone)]
pub struct FvmFuncV2 {
    pub key_str_id: u32,
    pub name_str_id: u32,
    pub key: String,
    pub name: String,
    pub num_params: u16,
    pub num_regs: u16,
    pub code_offset: u32,
    pub code_len: u32,
    pub ret_type_tag: u8,
    pub is_stdlib: u8,
    pub param_type_tags: Vec<u8>,
}

pub struct FvmModuleV2 {
    pub version: u32,
    pub flags: u32,
    pub content_hash64: u64,
    pub strings: Vec<CString>,
    pub string_strs: Vec<String>,
    pub consts: Vec<FvmVal>,
    pub funcs: Vec<FvmFuncV2>,
    pub insns: Vec<FvmInsnV2>,
    pub num_globals: u32,
}

// Safety: Once loaded, FvmModuleV2 is immutable and shared via Arc across worker threads.
unsafe impl Send for FvmModuleV2 {}
unsafe impl Sync for FvmModuleV2 {}

pub type SharedFvmModule = Arc<FvmModuleV2>;

pub struct FvmExecResult {
    pub exit_code: i32,
    pub instructions: u64,
    pub elapsed_us: u64,
    pub stdout_buf: Vec<u8>,
    pub stderr_buf: Vec<u8>,
}
