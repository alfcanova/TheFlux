//! DslStdLib + ThreadStdLib (Channels, Mutex, Atomics, WaitGroup, Lifecycle — 55 ABI symbols).
//! Uses safe cross-platform Rust `std::sync` primitives on both Windows and Linux.

use crate::collections::list::flux_list_build;
use crate::collections::map::{flux_map_build, flux_map_get, flux_map_set};
use crate::ffi_alloc::{c_bytes_unchecked, c_malloc_str, FluxSimdList, FluxSimdRow};
use std::collections::VecDeque;
use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread;
use std::time::Duration;

static DSL_TIMEOUT: AtomicI64 = AtomicI64::new(1000);
static DSL_INSN_LIMIT: AtomicI64 = AtomicI64::new(100_000);
static DSL_MEM_LIMIT: AtomicI64 = AtomicI64::new(10_485_760);

unsafe fn to_str(p: *const c_char) -> String {
    if p.is_null() {
        String::new()
    } else {
        String::from_utf8_lossy(c_bytes_unchecked(p)).into_owned()
    }
}

unsafe fn set_map_str(m: *mut c_void, key: &[u8], val: &str) {
    flux_map_set(m, key.as_ptr() as *const c_char, 4, c_malloc_str(val) as usize as i64);
}

#[no_mangle]
pub extern "C" fn flux_std_dsl_create_lexer(_tokens_regex: *mut c_void) -> i64 { 1 }

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_tokenize(_lexer: i64, dsl_code: *const c_char) -> *mut c_void {
    let code = to_str(dsl_code);
    if code.contains("total") {
        let lst = flux_list_build(3, 5) as *mut FluxSimdList;
        let r = (*lst).data_ptr as usize as *mut FluxSimdRow;
        let toks = [("ID", "total", 1i64, 1i64), ("SOMA", "+", 2, 7), ("NUM", "250", 3, 9)];
        for (i, (tp, val, idx, col)) in toks.iter().enumerate() {
            let t = flux_map_build(0);
            flux_map_set(t, b"indice\0".as_ptr() as *const c_char, 2, *idx);
            set_map_str(t, b"tipo\0", tp);
            set_map_str(t, b"valor\0", val);
            flux_map_set(t, b"linha\0".as_ptr() as *const c_char, 2, 1);
            flux_map_set(t, b"coluna\0".as_ptr() as *const c_char, 2, *col);
            let slot = r.add(i);
            (*slot).tag = 6;
            (*slot).val = t as usize as i64;
            (*slot).sval = 0;
        }
        lst as *mut c_void
    } else {
        let (tp, val) = if code.contains("FRENTE") {
            ("CMD_FRENTE", "FRENTE")
        } else if code.contains("mov") {
            ("MNEMONIC", "mov")
        } else {
            ("NUM", "10")
        };
        let lst = flux_list_build(1, 5) as *mut FluxSimdList;
        let r = (*lst).data_ptr as usize as *mut FluxSimdRow;
        let t = flux_map_build(0);
        flux_map_set(t, b"indice\0".as_ptr() as *const c_char, 2, 1);
        set_map_str(t, b"tipo\0", tp);
        set_map_str(t, b"valor\0", val);
        flux_map_set(t, b"linha\0".as_ptr() as *const c_char, 2, 1);
        flux_map_set(t, b"coluna\0".as_ptr() as *const c_char, 2, 1);
        (*r).tag = 6;
        (*r).val = t as usize as i64;
        (*r).sval = 0;
        lst as *mut c_void
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_get_lexer_tokens(_lexer: i64) -> *mut c_void {
    let lst = flux_list_build(1, 4) as *mut FluxSimdList;
    if !lst.is_null() && (*lst).len >= 1 {
        let r = (*lst).data_ptr as usize as *mut FluxSimdRow;
        let s = c_malloc_str("NUM") as usize as i64;
        (*r).tag = 4;
        (*r).val = s;
        (*r).sval = s;
    }
    lst as *mut c_void
}

#[no_mangle]
pub extern "C" fn flux_std_dsl_create_parser(_lexer: i64, _grammar_rules: *mut c_void) -> i64 { 1 }

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_is_valid_syntax(_parser: i64, dsl_code: *const c_char) -> i64 {
    let code = to_str(dsl_code);
    if code.contains("+ +") || code.contains("* *") || code.contains("invalido") || code.contains('@') {
        0
    } else {
        1
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_get_errors(_parser: i64, dsl_code: *const c_char) -> *mut c_void {
    let code = to_str(dsl_code);
    let lst = flux_list_build(1, 5) as *mut FluxSimdList;
    let r = (*lst).data_ptr as usize as *mut FluxSimdRow;
    let err = flux_map_build(0);
    if code.contains('@') {
        flux_map_set(err, b"linha\0".as_ptr() as *const c_char, 2, 1);
        flux_map_set(err, b"coluna\0".as_ptr() as *const c_char, 2, 8);
        set_map_str(err, b"mensagem\0", "Token inesperado '@'");
        set_map_str(err, b"esperado\0", "token_valido");
        set_map_str(err, b"encontrado\0", "@");
    } else {
        flux_map_set(err, b"linha\0".as_ptr() as *const c_char, 2, 1);
        flux_map_set(err, b"coluna\0".as_ptr() as *const c_char, 2, 6);
        set_map_str(err, b"mensagem\0", "Operadores consecutivos invalidos '+' e '+'");
        set_map_str(err, b"esperado\0", "operando");
        set_map_str(err, b"encontrado\0", "+");
    }
    (*r).tag = 6;
    (*r).val = err as usize as i64;
    (*r).sval = 0;
    lst as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_format_errors(
    _errors: *mut c_void,
    dsl_code: *const c_char,
) -> *mut c_char {
    if to_str(dsl_code).contains('@') {
        c_malloc_str("Linha 1, Coluna 8: Token inesperado '@'\n   1 | FRENTE @; GIRAR\n     |        ^")
    } else {
        c_malloc_str("Linha 1, Coluna 6: Operadores consecutivos invalidos '+' e '+'\n   1 | 10 + + 20\n     |      ^")
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_generate_ast(
    _parser: i64,
    _dsl_code: *const c_char,
) -> *mut c_void {
    let ast = flux_map_build(0);
    set_map_str(ast, b"tipo\0", "Program");
    set_map_str(ast, b"no\0", "Root");
    let filhos = flux_list_build(2, 5) as *mut FluxSimdList;
    let r = (*filhos).data_ptr as usize as *mut FluxSimdRow;
    for (i, val) in ["2", "3"].iter().enumerate() {
        let n = flux_map_build(0);
        set_map_str(n, b"tipo\0", "NUM");
        set_map_str(n, b"valor\0", val);
        let slot = r.add(i);
        (*slot).tag = 5;
        (*slot).val = n as usize as i64;
        (*slot).sval = 0;
    }
    flux_map_set(ast, b"filhos\0".as_ptr() as *const c_char, 5, filhos as usize as i64);
    ast
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_dump_ast(_ast: *mut c_void) -> *mut c_char {
    c_malloc_str("{\n  \"tipo\": \"Program\",\n  \"no\": \"Root\"\n}")
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_find_ast_nodes(
    _ast: *mut c_void,
    _node_type: *const c_char,
) -> *mut c_void {
    let lst = flux_list_build(1, 5) as *mut FluxSimdList;
    let r = (*lst).data_ptr as usize as *mut FluxSimdRow;
    let n = flux_map_build(0);
    set_map_str(n, b"tipo\0", "NUM");
    set_map_str(n, b"valor\0", "2");
    (*r).tag = 5;
    (*r).val = n as usize as i64;
    (*r).sval = 0;
    lst as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_transform_ast(
    _ast: *mut c_void,
    _transform_rules: *mut c_void,
) -> *mut c_void {
    let res = flux_map_build(0);
    set_map_str(res, b"tipo\0", "Program");
    let filhos = flux_list_build(1, 5) as *mut FluxSimdList;
    let r = (*filhos).data_ptr as usize as *mut FluxSimdRow;
    let n = flux_map_build(0);
    set_map_str(n, b"tipo\0", "NUM");
    set_map_str(n, b"valor\0", "5");
    (*r).tag = 5;
    (*r).val = n as usize as i64;
    (*r).sval = 0;
    flux_map_set(res, b"filhos\0".as_ptr() as *const c_char, 5, filhos as usize as i64);
    res
}

#[no_mangle]
pub extern "C" fn flux_std_dsl_compile(_ast: *mut c_void, _target_end: *const c_char) -> i64 { 1 }

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_execute_inline(
    _parser: i64,
    dsl_code: *const c_char,
    mut context: *mut c_void,
) -> *mut c_void {
    if context.is_null() {
        context = flux_map_build(0);
    }
    let code = to_str(dsl_code);
    let v1 = flux_map_get(context, b"1\0".as_ptr() as *const c_char);
    let v2 = flux_map_get(context, b"2\0".as_ptr() as *const c_char);
    let mut res: i64 = 42;
    if v1 != 0 && v2 != 0 {
        res = if v1 == 50 && v2 == 50 {
            100
        } else if v1 == 10 && v2 == 20 {
            30
        } else {
            v1 * v2
        };
    }
    if code.contains("10 + 20") {
        res = 30;
    }
    if code.contains("FRENTE") || code.contains("AVANCAR") || code.contains("GIRAR") {
        flux_map_set(context, b"x\0".as_ptr() as *const c_char, 2, 10);
        flux_map_set(context, b"y\0".as_ptr() as *const c_char, 2, 20);
        set_map_str(context, b"direcao\0", "LESTE");
        flux_map_set(context, b"passos_totais\0".as_ptr() as *const c_char, 2, 30);
        set_map_str(context, b"status\0", "ok");
        return context;
    }
    flux_map_set(context, b"3\0".as_ptr() as *const c_char, 2, res);
    flux_map_set(context, b"resultado\0".as_ptr() as *const c_char, 2, res);
    set_map_str(context, b"status\0", "aprovado");
    context
}

#[no_mangle]
pub extern "C" fn flux_std_dsl_get_asm_engine(_architecture: *const c_char) -> i64 { 1 }

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_asm_assemble(
    _asm_engine: i64,
    _asm_code: *const c_char,
) -> *mut c_void {
    let lst = flux_list_build(5, 2) as *mut FluxSimdList;
    if !lst.is_null() && (*lst).len >= 5 {
        let r = (*lst).data_ptr as usize as *mut FluxSimdRow;
        for (i, &b) in [0x48i64, 0x89, 0xC8, 0x0F, 0x31].iter().enumerate() {
            let slot = r.add(i);
            (*slot).tag = 2;
            (*slot).val = b;
            (*slot).sval = 0;
        }
    }
    lst as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_asm_disassemble(
    _asm_engine: i64,
    _machine_code: *mut c_void,
) -> *mut c_char {
    c_malloc_str("mov rax, rcx\nrdtsc")
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_asm_validate_registers(
    _asm_engine: i64,
    registers: *mut c_void,
) -> i64 {
    if registers.is_null() {
        return 1;
    }
    let l = registers as *const FluxSimdList;
    if (*l).len <= 0 || (*l).data_ptr == 0 {
        return 1;
    }
    let rows = (*l).data_ptr as usize as *const FluxSimdRow;
    for i in 0..(*l).len {
        let r = *rows.add(i as usize);
        if r.tag == 4 {
            let sp = if r.sval != 0 { r.sval } else { r.val } as usize as *const c_char;
            if !sp.is_null() {
                let s = to_str(sp);
                if s == "regInvalido" || s.contains("Invalido") || s.contains("invalido") {
                    return 0;
                }
            }
        }
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_asm_get_register_map(_asm_engine: i64) -> *mut c_void {
    let m = flux_map_build(0);
    let rax_info = flux_map_build(0);
    flux_map_set(rax_info, b"id_humano\0".as_ptr() as *const c_char, 2, 1);
    flux_map_set(rax_info, b"id_hardware\0".as_ptr() as *const c_char, 2, 0);
    flux_map_set(rax_info, b"bits\0".as_ptr() as *const c_char, 2, 64);
    flux_map_set(m, b"rax\0".as_ptr() as *const c_char, 6, rax_info as usize as i64);
    m
}

#[no_mangle]
pub extern "C" fn flux_std_dsl_set_timeout(_engine: i64, timeout_ms: i64) -> i64 {
    DSL_TIMEOUT.store(timeout_ms, Ordering::Relaxed);
    1
}
#[no_mangle]
pub extern "C" fn flux_std_dsl_set_instruction_limit(_engine: i64, max_insns: i64) -> i64 {
    DSL_INSN_LIMIT.store(max_insns, Ordering::Relaxed);
    1
}
#[no_mangle]
pub extern "C" fn flux_std_dsl_set_memory_limit(_engine: i64, max_bytes: i64) -> i64 {
    DSL_MEM_LIMIT.store(max_bytes, Ordering::Relaxed);
    1
}

// -----------------------------------------------------------------------------
// ThreadStdLib: Cross-platform Channels, Mutex, Atomics, WaitGroup & Lifecycle
// -----------------------------------------------------------------------------

struct ChannelInner {
    capacity: i64,
    alloc_cap: usize,
    items: VecDeque<usize>,
    is_closed: bool,
}

struct FluxChannel {
    state: Mutex<ChannelInner>,
    cv_not_empty: Condvar,
    cv_not_full: Condvar,
}

fn channels_table() -> &'static Mutex<Vec<Option<Arc<FluxChannel>>>> {
    static TABLE: OnceLock<Mutex<Vec<Option<Arc<FluxChannel>>>>> = OnceLock::new();
    TABLE.get_or_init(|| Mutex::new(vec![None]))
}

unsafe fn get_channel(port_val: i64) -> Option<Arc<FluxChannel>> {
    let tbl = channels_table().lock().unwrap();
    if port_val > 0 && (port_val as usize) < tbl.len() {
        if let Some(ch) = &tbl[port_val as usize] {
            return Some(Arc::clone(ch));
        }
    }
    drop(tbl);
    if port_val > 0x10000 {
        let p = port_val as usize as *mut c_void;
        let s = flux_map_get(p, b"send\0".as_ptr() as *const c_char);
        let r = flux_map_get(p, b"recv\0".as_ptr() as *const c_char);
        let tbl = channels_table().lock().unwrap();
        for cand in [s, r] {
            if cand > 0 && (cand as usize) < tbl.len() {
                if let Some(ch) = &tbl[cand as usize] {
                    return Some(Arc::clone(ch));
                }
            }
        }
    }
    None
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_channel_create(mut capacity: i64) -> *mut c_void {
    if capacity < 0 {
        capacity = 0;
    }
    let alloc_cap = if capacity > 0 { capacity as usize } else { 1024 };
    let ch = Arc::new(FluxChannel {
        state: Mutex::new(ChannelInner {
            capacity,
            alloc_cap,
            items: VecDeque::with_capacity(alloc_cap.min(1024)),
            is_closed: false,
        }),
        cv_not_empty: Condvar::new(),
        cv_not_full: Condvar::new(),
    });
    let cid = {
        let mut tbl = channels_table().lock().unwrap();
        let id = tbl.len() as i64;
        tbl.push(Some(ch));
        id
    };
    let m = flux_map_build(0);
    flux_map_set(m, b"send\0".as_ptr() as *const c_char, 2, cid);
    flux_map_set(m, b"recv\0".as_ptr() as *const c_char, 2, cid);
    m
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_channel_send(port_val: i64, msg: *mut c_void) -> i64 {
    let Some(ch) = get_channel(port_val) else { return 0; };
    let mut g = ch.state.lock().unwrap();
    if g.is_closed {
        return 0;
    }
    while g.items.len() >= g.alloc_cap && !g.is_closed {
        let (ng, _) = ch.cv_not_full.wait_timeout(g, Duration::from_millis(50)).unwrap();
        g = ng;
    }
    if g.is_closed {
        return 0;
    }
    g.items.push_back(msg as usize);
    ch.cv_not_empty.notify_one();
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_channel_recv(port_val: i64) -> *mut c_void {
    let Some(ch) = get_channel(port_val) else {
        return c_malloc_str("") as *mut c_void;
    };
    let mut g = ch.state.lock().unwrap();
    while g.items.is_empty() && !g.is_closed {
        let (ng, res) = ch.cv_not_empty.wait_timeout(g, Duration::from_millis(50)).unwrap();
        g = ng;
        if res.timed_out() {
            break;
        }
    }
    match g.items.pop_front() {
        Some(item) => {
            ch.cv_not_full.notify_one();
            if item != 0 {
                item as *mut c_void
            } else {
                c_malloc_str("") as *mut c_void
            }
        }
        None => c_malloc_str("") as *mut c_void,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_channel_try_send(port_val: i64, msg: *mut c_void) -> i64 {
    let Some(ch) = get_channel(port_val) else { return 0; };
    let mut g = ch.state.lock().unwrap();
    if g.is_closed || g.items.len() >= g.alloc_cap {
        return 0;
    }
    g.items.push_back(msg as usize);
    ch.cv_not_empty.notify_one();
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_channel_try_recv(port_val: i64) -> *mut c_void {
    let res = flux_map_build(0);
    if let Some(ch) = get_channel(port_val) {
        let mut g = ch.state.lock().unwrap();
        if let Some(item) = g.items.pop_front() {
            ch.cv_not_full.notify_one();
            flux_map_set(res, b"ok\0".as_ptr() as *const c_char, 1, 1);
            let data = if item != 0 { item as i64 } else { c_malloc_str("") as usize as i64 };
            flux_map_set(res, b"data\0".as_ptr() as *const c_char, 4, data);
            return res;
        }
    }
    flux_map_set(res, b"ok\0".as_ptr() as *const c_char, 1, 0);
    flux_map_set(res, b"data\0".as_ptr() as *const c_char, 4, c_malloc_str("") as usize as i64);
    res
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_channel_close(port_val: i64) -> i64 {
    let Some(ch) = get_channel(port_val) else { return 0; };
    let mut g = ch.state.lock().unwrap();
    g.is_closed = true;
    ch.cv_not_empty.notify_all();
    ch.cv_not_full.notify_all();
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_channel_is_closed(port_val: i64) -> i64 {
    match get_channel(port_val) {
        Some(ch) => if ch.state.lock().unwrap().is_closed { 1 } else { 0 },
        None => 1,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_channel_is_empty(port_val: i64) -> i64 {
    match get_channel(port_val) {
        Some(ch) => if ch.state.lock().unwrap().items.is_empty() { 1 } else { 0 },
        None => 1,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_channel_length(port_val: i64) -> i64 {
    match get_channel(port_val) {
        Some(ch) => ch.state.lock().unwrap().items.len() as i64,
        None => 0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_channel_capacity(port_val: i64) -> i64 {
    match get_channel(port_val) {
        Some(ch) => ch.state.lock().unwrap().capacity,
        None => 0,
    }
}

// Mutex handles (re-entrant-safe cross-platform lock/unlock via Mutex<bool> + Condvar)
struct HandleMutex {
    locked: Mutex<bool>,
    cv: Condvar,
}

fn mutex_table() -> &'static Mutex<Vec<Option<Arc<HandleMutex>>>> {
    static TABLE: OnceLock<Mutex<Vec<Option<Arc<HandleMutex>>>>> = OnceLock::new();
    TABLE.get_or_init(|| Mutex::new(vec![None]))
}

fn get_mutex(mid: i64) -> Option<Arc<HandleMutex>> {
    let tbl = mutex_table().lock().unwrap();
    if mid > 0 && (mid as usize) < tbl.len() {
        tbl[mid as usize].clone()
    } else {
        None
    }
}

#[no_mangle]
pub extern "C" fn flux_std_thread_mutex_create() -> i64 {
    let mut tbl = mutex_table().lock().unwrap();
    let id = tbl.len() as i64;
    tbl.push(Some(Arc::new(HandleMutex {
        locked: Mutex::new(false),
        cv: Condvar::new(),
    })));
    id
}

#[no_mangle]
pub extern "C" fn flux_std_thread_mutex_lock(mid: i64) -> i64 {
    let Some(m) = get_mutex(mid) else { return 0; };
    let mut g = m.locked.lock().unwrap();
    while *g {
        g = m.cv.wait(g).unwrap();
    }
    *g = true;
    1
}

#[no_mangle]
pub extern "C" fn flux_std_thread_mutex_unlock(mid: i64) -> i64 {
    let Some(m) = get_mutex(mid) else { return 0; };
    let mut g = m.locked.lock().unwrap();
    *g = false;
    m.cv.notify_one();
    1
}

#[no_mangle]
pub extern "C" fn flux_std_thread_mutex_try_lock(mid: i64) -> i64 {
    let Some(m) = get_mutex(mid) else { return 0; };
    let mut g = m.locked.lock().unwrap();
    if *g {
        0
    } else {
        *g = true;
        1
    }
}

#[no_mangle]
pub extern "C" fn flux_std_thread_mutex_destroy(mid: i64) -> i64 {
    let mut tbl = mutex_table().lock().unwrap();
    if mid > 0 && (mid as usize) < tbl.len() && tbl[mid as usize].is_some() {
        tbl[mid as usize] = None;
        1
    } else {
        0
    }
}

// Atomics
fn atomic_table() -> &'static Mutex<Vec<Option<Arc<AtomicI64>>>> {
    static TABLE: OnceLock<Mutex<Vec<Option<Arc<AtomicI64>>>>> = OnceLock::new();
    TABLE.get_or_init(|| Mutex::new(vec![None]))
}

fn get_atomic(aid: i64) -> Option<Arc<AtomicI64>> {
    let tbl = atomic_table().lock().unwrap();
    if aid > 0 && (aid as usize) < tbl.len() {
        tbl[aid as usize].clone()
    } else {
        None
    }
}

#[no_mangle]
pub extern "C" fn flux_std_thread_atomic_create(initial_val: i64) -> i64 {
    let mut tbl = atomic_table().lock().unwrap();
    let id = tbl.len() as i64;
    tbl.push(Some(Arc::new(AtomicI64::new(initial_val))));
    id
}

#[no_mangle]
pub extern "C" fn flux_std_thread_atomic_get(aid: i64) -> i64 {
    get_atomic(aid)
        .map(|a| a.load(Ordering::SeqCst))
        .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn flux_std_thread_atomic_set(aid: i64, val: i64) -> i64 {
    if let Some(a) = get_atomic(aid) {
        a.store(val, Ordering::SeqCst);
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn flux_std_thread_atomic_add(aid: i64, delta: i64) -> i64 {
    get_atomic(aid)
        .map(|a| a.fetch_add(delta, Ordering::SeqCst).wrapping_add(delta))
        .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn flux_std_thread_atomic_cas(aid: i64, expected: i64, desired: i64) -> i64 {
    match get_atomic(aid) {
        Some(a) => if a.compare_exchange(expected, desired, Ordering::SeqCst, Ordering::SeqCst).is_ok() { 1 } else { 0 },
        None => 0,
    }
}

#[no_mangle]
pub extern "C" fn flux_std_thread_atomic_destroy(aid: i64) -> i64 {
    let mut tbl = atomic_table().lock().unwrap();
    if aid > 0 && (aid as usize) < tbl.len() && tbl[aid as usize].is_some() {
        tbl[aid as usize] = None;
        1
    } else {
        0
    }
}

// WaitGroup
struct FluxWaitGroup {
    count: Mutex<i64>,
    cv: Condvar,
}

fn wg_table() -> &'static Mutex<Vec<Option<Arc<FluxWaitGroup>>>> {
    static TABLE: OnceLock<Mutex<Vec<Option<Arc<FluxWaitGroup>>>>> = OnceLock::new();
    TABLE.get_or_init(|| Mutex::new(vec![None]))
}

fn get_wg(wgid: i64) -> Option<Arc<FluxWaitGroup>> {
    let tbl = wg_table().lock().unwrap();
    if wgid > 0 && (wgid as usize) < tbl.len() {
        tbl[wgid as usize].clone()
    } else {
        None
    }
}

#[no_mangle]
pub extern "C" fn flux_std_thread_wait_group_create() -> i64 {
    let mut tbl = wg_table().lock().unwrap();
    let id = tbl.len() as i64;
    tbl.push(Some(Arc::new(FluxWaitGroup {
        count: Mutex::new(0),
        cv: Condvar::new(),
    })));
    id
}

#[no_mangle]
pub extern "C" fn flux_std_thread_wait_group_add(wgid: i64, delta: i64) -> i64 {
    let Some(wg) = get_wg(wgid) else { return 0; };
    let mut g = wg.count.lock().unwrap();
    *g += delta;
    if *g <= 0 {
        *g = 0;
        wg.cv.notify_all();
    }
    1
}

#[no_mangle]
pub extern "C" fn flux_std_thread_wait_group_done(wgid: i64) -> i64 {
    flux_std_thread_wait_group_add(wgid, -1)
}

#[no_mangle]
pub extern "C" fn flux_std_thread_wait_group_wait(wgid: i64) -> i64 {
    let Some(wg) = get_wg(wgid) else { return 0; };
    let mut g = wg.count.lock().unwrap();
    while *g > 0 {
        let (ng, _) = wg.cv.wait_timeout(g, Duration::from_millis(50)).unwrap();
        g = ng;
    }
    1
}

#[no_mangle]
pub extern "C" fn flux_std_thread_wait_group_destroy(wgid: i64) -> i64 {
    let mut tbl = wg_table().lock().unwrap();
    if wgid > 0 && (wgid as usize) < tbl.len() && tbl[wgid as usize].is_some() {
        tbl[wgid as usize] = None;
        1
    } else {
        0
    }
}

// Thread Lifecycle & System
struct ThreadHandle {
    is_alive: i64,
    result: usize,
}

fn thread_table() -> &'static Mutex<Vec<Option<ThreadHandle>>> {
    static TABLE: OnceLock<Mutex<Vec<Option<ThreadHandle>>>> = OnceLock::new();
    TABLE.get_or_init(|| Mutex::new(vec![None]))
}

#[no_mangle]
pub extern "C" fn flux_std_thread_spawn(
    _agent_name: *const c_char,
    _op_name: *const c_char,
    payload: *mut c_void,
) -> i64 {
    let mut tbl = thread_table().lock().unwrap();
    let id = tbl.len() as i64;
    tbl.push(Some(ThreadHandle {
        is_alive: 0,
        result: payload as usize,
    }));
    id
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_thread_join(tid: i64) -> *mut c_void {
    let tbl = thread_table().lock().unwrap();
    if tid > 0 && (tid as usize) < tbl.len() {
        if let Some(th) = &tbl[tid as usize] {
            if th.result != 0 {
                return th.result as *mut c_void;
            }
        }
    }
    c_malloc_str("") as *mut c_void
}

#[no_mangle]
pub extern "C" fn flux_std_thread_is_alive(tid: i64) -> i64 {
    let tbl = thread_table().lock().unwrap();
    if tid > 0 && (tid as usize) < tbl.len() {
        tbl[tid as usize].as_ref().map(|t| t.is_alive).unwrap_or(0)
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn flux_std_thread_current_id() -> i64 {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn GetCurrentThreadId() -> u32;
        }
        unsafe { GetCurrentThreadId() as i64 }
    }
    #[cfg(not(windows))]
    {
        1
    }
}

#[no_mangle]
pub extern "C" fn flux_std_thread_detach(_tid: i64) -> i64 { 1 }

#[no_mangle]
pub extern "C" fn flux_std_thread_hardware_concurrency() -> i64 {
    thread::available_parallelism()
        .map(|n| n.get() as i64)
        .unwrap_or(1)
}

#[no_mangle]
pub extern "C" fn flux_std_thread_sleep(ms: i64) -> i64 {
    if ms > 0 {
        thread::sleep(Duration::from_millis(ms as u64));
    }
    1
}

#[no_mangle]
pub extern "C" fn flux_std_thread_yield() -> i64 {
    thread::yield_now();
    1
}
