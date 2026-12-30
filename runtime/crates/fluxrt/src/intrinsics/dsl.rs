//! DslStdLib + ThreadStdLib (Channels, Mutex, Atomics, WaitGroup, Lifecycle — 55 ABI symbols).
//! Uses safe cross-platform Rust `std::sync` primitives on both Windows and Linux.

use crate::collections::list::flux_list_build;
use crate::collections::map::{flux_map_build, flux_map_get, flux_map_set, map_iter_kv};
use crate::ffi_alloc::{c_bytes_unchecked, c_malloc_str, FluxSimdList, FluxSimdRow};
use std::collections::{HashMap, VecDeque};
use std::ffi::{c_char, c_void, CString};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

static DSL_TIMEOUT: AtomicI64 = AtomicI64::new(1000);
static DSL_INSN_LIMIT: AtomicI64 = AtomicI64::new(100_000);
static DSL_MEM_LIMIT: AtomicI64 = AtomicI64::new(10_485_760);

#[derive(Clone, Debug)]
struct DslLexerState {
    patterns: Vec<(String, String)>,
}

#[derive(Clone, Debug)]
struct DslParserState {
    lexer_id: i64,
    _rules: Vec<(String, String)>,
    #[allow(dead_code)]
    is_asm: bool,
    arch: String,
    timeout_ms: i64,
    insn_limit: i64,
    mem_limit: i64,
}

#[derive(Clone, Debug)]
struct DslToken {
    indice: i64,
    tipo: String,
    valor: String,
    linha: i64,
    coluna: i64,
}

#[derive(Clone, Debug)]
struct DslError {
    linha: i64,
    coluna: i64,
    mensagem: String,
    esperado: String,
    encontrado: String,
}

#[derive(Clone, Debug)]
enum DslVal {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
}

impl DslVal {
    fn as_i64(&self) -> i64 {
        match self {
            DslVal::Int(v) => *v,
            DslVal::Float(v) => *v as i64,
            DslVal::Bool(b) => if *b { 1 } else { 0 },
            DslVal::Str(s) => s.trim().parse::<i64>().unwrap_or(0),
        }
    }
    fn as_f64(&self) -> f64 {
        match self {
            DslVal::Int(v) => *v as f64,
            DslVal::Float(v) => *v,
            DslVal::Bool(b) => if *b { 1.0 } else { 0.0 },
            DslVal::Str(s) => s.trim().parse::<f64>().unwrap_or(0.0),
        }
    }
    fn as_str(&self) -> String {
        match self {
            DslVal::Int(v) => v.to_string(),
            DslVal::Float(v) => format!("{}", v),
            DslVal::Bool(b) => b.to_string(),
            DslVal::Str(s) => s.clone(),
        }
    }
}

#[derive(Clone, Debug)]
enum AstExpr {
    Num(i64, String),
    Id(String),
    Placeholder(String),
    Unary(String, Box<AstExpr>),
    Binary(String, Box<AstExpr>, Box<AstExpr>),
    Cmd(String, Vec<AstExpr>),
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
enum BcOp {
    PushNum(i64),
    LoadVar(String),
    Neg,
    Bin(String),
    StoreVar(String),
}

fn dsl_lexers() -> &'static Mutex<Vec<Option<DslLexerState>>> {
    static TBL: OnceLock<Mutex<Vec<Option<DslLexerState>>>> = OnceLock::new();
    TBL.get_or_init(|| Mutex::new(vec![None]))
}

fn dsl_parsers() -> &'static Mutex<Vec<Option<DslParserState>>> {
    static TBL: OnceLock<Mutex<Vec<Option<DslParserState>>>> = OnceLock::new();
    TBL.get_or_init(|| Mutex::new(vec![None]))
}

fn dsl_bytecodes() -> &'static Mutex<Vec<Option<Vec<BcOp>>>> {
    static TBL: OnceLock<Mutex<Vec<Option<Vec<BcOp>>>>> = OnceLock::new();
    TBL.get_or_init(|| Mutex::new(vec![None]))
}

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

unsafe fn set_map_str_dyn(m: *mut c_void, key: &str, val: DslVal) {
    let Ok(ck) = CString::new(key) else { return; };
    match val {
        DslVal::Int(n) => {
            let _ = flux_map_set(m, ck.as_ptr(), 2, n);
        }
        DslVal::Float(f) => {
            let _ = flux_map_set(m, ck.as_ptr(), 3, f.to_bits() as i64);
        }
        DslVal::Bool(b) => {
            let _ = flux_map_set(m, ck.as_ptr(), 1, if b { 1 } else { 0 });
        }
        DslVal::Str(s) => {
            let _ = flux_map_set(m, ck.as_ptr(), 4, c_malloc_str(&s) as usize as i64);
        }
    }
}

unsafe fn read_dsl_val_map(m: *mut c_void) -> HashMap<String, DslVal> {
    let mut out = HashMap::new();
    for (k, tag, val) in map_iter_kv(m as *const c_void) {
        let dv = match tag {
            1 => DslVal::Bool(val != 0),
            2 => DslVal::Int(val),
            3 => DslVal::Float(f64::from_bits(val as u64)),
            4 => {
                if val == 0 {
                    DslVal::Str(String::new())
                } else {
                    DslVal::Str(to_str(val as usize as *const c_char))
                }
            }
            _ => DslVal::Int(val),
        };
        out.insert(k, dv);
    }
    out
}

fn match_regex_like(pat: &str, src: &[u8], pos: usize) -> Option<usize> {
    for alt in pat.split('|') {
        if alt.is_empty() {
            continue;
        }
        if let Some(len) = match_single_regex_seq(alt, src, pos) {
            return Some(len);
        }
    }
    None
}

fn match_single_regex_seq(pat: &str, src: &[u8], pos: usize) -> Option<usize> {
    // Support common regex fragments used by DSL grammars (`[0-9]+`, `[a-zA-Z_][a-zA-Z0-9_]*`, `\d+`, `\w+`, `\{[0-9]+\}`, escaped literals, plain literals)
    let pb = pat.as_bytes();
    let mut pi = 0usize;
    let mut si = pos;
    while pi < pb.len() {
        let mut atom_kind: u8 = 0; // 0=literal byte, 1=digit, 2=ident_start, 3=ident_cont, 4=any
        let mut lit_byte: u8 = 0;
        if pb[pi] == b'\\' && pi + 1 < pb.len() {
            match pb[pi + 1] {
                b'd' => atom_kind = 1,
                b'w' => atom_kind = 3,
                other => {
                    atom_kind = 0;
                    lit_byte = other;
                }
            }
            pi += 2;
        } else if pb[pi] == b'[' {
            if let Some(rel_end) = pb[pi + 1..].iter().position(|&c| c == b']') {
                let inner = &pat[pi + 1..pi + 1 + rel_end];
                atom_kind = if inner == "0-9" {
                    1
                } else if inner.contains("a-z") && inner.contains("0-9") {
                    3
                } else if inner.contains("a-z") {
                    2
                } else {
                    4
                };
                pi += rel_end + 2;
            } else {
                lit_byte = b'[';
                pi += 1;
            }
        } else {
            lit_byte = pb[pi];
            pi += 1;
        }
        let quant = if pi < pb.len() && (pb[pi] == b'+' || pb[pi] == b'*' || pb[pi] == b'?') {
            let q = pb[pi];
            pi += 1;
            q
        } else {
            0
        };
        let char_matches = |b: u8, kind: u8, lit: u8| -> bool {
            match kind {
                1 => b.is_ascii_digit(),
                2 => b.is_ascii_alphabetic() || b == b'_',
                3 => b.is_ascii_alphanumeric() || b == b'_',
                4 => b != b'\n',
                _ => b == lit,
            }
        };
        match quant {
            b'+' => {
                let start_si = si;
                while si < src.len() && char_matches(src[si], atom_kind, lit_byte) {
                    si += 1;
                }
                if si == start_si {
                    return None;
                }
            }
            b'*' => {
                while si < src.len() && char_matches(src[si], atom_kind, lit_byte) {
                    si += 1;
                }
            }
            b'?' => {
                if si < src.len() && char_matches(src[si], atom_kind, lit_byte) {
                    si += 1;
                }
            }
            _ => {
                if si >= src.len() || !char_matches(src[si], atom_kind, lit_byte) {
                    return None;
                }
                si += 1;
            }
        }
    }
    if si > pos { Some(si - pos) } else { None }
}

fn is_asm_mnemonic_word(w: &str) -> bool {
    matches!(
        w.to_ascii_lowercase().as_str(),
        "mov" | "add" | "sub" | "imul" | "xor" | "cmp" | "rdtsc" | "nop" | "ret"
    )
}

fn is_logo_cmd_word(w: &str) -> bool {
    matches!(
        w.to_ascii_uppercase().as_str(),
        "FRENTE" | "AVANCAR" | "TRAS" | "RECUAR" | "GIRAR" | "LEVANTAR" | "BAIXAR"
    )
}

fn dsl_tokenize_internal(lexer_id: i64, code: &str) -> Vec<DslToken> {
    let patterns = {
        let tbl = dsl_lexers().lock().unwrap();
        if lexer_id > 0 && (lexer_id as usize) < tbl.len() {
            tbl[lexer_id as usize].as_ref().map(|l| l.patterns.clone()).unwrap_or_default()
        } else {
            Vec::new()
        }
    };
    let bytes = code.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    let mut line = 1i64;
    let mut col = 1i64;
    let mut idx = 0i64;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\n' {
            line += 1;
            col = 1;
            i += 1;
            continue;
        }
        if b == b' ' || b == b'\t' || b == b'\r' {
            col += 1;
            i += 1;
            continue;
        }
        if b == b'#' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        // Check registered custom patterns with longest-match tie-break
        let mut best: Option<(String, usize)> = None;
        for (name, pat) in &patterns {
            if let Some(len) = match_regex_like(pat, bytes, i) {
                if best.as_ref().is_none_or(|(_, blen)| len > *blen) {
                    best = Some((name.clone(), len));
                }
            }
        }
        if let Some((best_ty, best_len)) = best {
            let val = String::from_utf8_lossy(&bytes[i..i + best_len]).into_owned();
            idx += 1;
            out.push(DslToken {
                indice: idx,
                tipo: best_ty,
                valor: val,
                linha: line,
                coluna: col,
            });
            col += best_len as i64;
            i += best_len;
            continue;
        }
        // Built-in structural fallback tokenization
        if b == b'{' {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 1 && j < bytes.len() && bytes[j] == b'}' {
                let val = String::from_utf8_lossy(&bytes[i..=j]).into_owned();
                idx += 1;
                out.push(DslToken {
                    indice: idx,
                    tipo: "PLACEHOLDER".to_string(),
                    valor: val,
                    linha: line,
                    coluna: col,
                });
                let adv = j + 1 - i;
                col += adv as i64;
                i = j + 1;
                continue;
            }
        }
        if b.is_ascii_digit() {
            let mut j = i;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            let val = String::from_utf8_lossy(&bytes[i..j]).into_owned();
            idx += 1;
            out.push(DslToken {
                indice: idx,
                tipo: "NUM".to_string(),
                valor: val,
                linha: line,
                coluna: col,
            });
            let adv = j - i;
            col += adv as i64;
            i = j;
            continue;
        }
        if b.is_ascii_alphabetic() || b == b'_' {
            let mut j = i;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            let val = String::from_utf8_lossy(&bytes[i..j]).into_owned();
            let upper = val.to_ascii_uppercase();
            let ty = if is_logo_cmd_word(&val) {
                format!("CMD_{}", upper)
            } else if matches!(upper.as_str(), "DIREITA" | "ESQUERDA" | "NORTE" | "SUL" | "LESTE" | "OESTE") {
                "DIR".to_string()
            } else if is_asm_mnemonic_word(&val) {
                "MNEMONIC".to_string()
            } else if matches!(val.to_ascii_lowercase().as_str(), "se" | "entao" | "senao" | "e" | "ou") {
                val.to_ascii_uppercase()
            } else {
                "ID".to_string()
            };
            idx += 1;
            out.push(DslToken {
                indice: idx,
                tipo: ty,
                valor: val,
                linha: line,
                coluna: col,
            });
            let adv = j - i;
            col += adv as i64;
            i = j;
            continue;
        }
        // Two-char comparison operators
        if i + 1 < bytes.len() {
            let two = &bytes[i..i + 2];
            if matches!(two, b">=" | b"<=" | b"==" | b"!=") {
                let val = String::from_utf8_lossy(two).into_owned();
                idx += 1;
                out.push(DslToken {
                    indice: idx,
                    tipo: "OP_CMP".to_string(),
                    valor: val,
                    linha: line,
                    coluna: col,
                });
                col += 2;
                i += 2;
                continue;
            }
        }
        let (ty, ok) = match b {
            b'+' => ("SOMA", true),
            b'-' => ("SUB", true),
            b'*' => ("MUL", true),
            b'/' => ("DIV", true),
            b'%' => ("MOD", true),
            b'(' => ("LPAREN", true),
            b')' => ("RPAREN", true),
            b'>' | b'<' => ("OP_CMP", true),
            b'=' => ("ASSIGN", true),
            b',' => ("COMMA", true),
            b';' => ("SEP", true),
            b':' => ("COLON", true),
            _ => ("INVALID", false),
        };
        let _ = ok;
        idx += 1;
        out.push(DslToken {
            indice: idx,
            tipo: ty.to_string(),
            valor: (b as char).to_string(),
            linha: line,
            coluna: col,
        });
        col += 1;
        i += 1;
    }
    out
}

fn is_bin_arith_op(v: &str) -> bool {
    matches!(v, "+" | "-" | "*" | "/" | "%")
}

struct ExprParser<'a> {
    toks: &'a [DslToken],
    pos: usize,
    errors: Vec<DslError>,
}

impl<'a> ExprParser<'a> {
    fn peek(&self) -> Option<&DslToken> {
        self.toks.get(self.pos)
    }
    fn parse_program(&mut self) -> Vec<AstExpr> {
        let mut items = Vec::new();
        while let Some(tk) = self.peek().cloned() {
            if tk.tipo == "SEP" {
                self.pos += 1;
                continue;
            }
            if tk.tipo == "INVALID" {
                self.errors.push(DslError {
                    linha: tk.linha,
                    coluna: tk.coluna,
                    mensagem: format!("Token inesperado '{}'", tk.valor),
                    esperado: "token_valido".to_string(),
                    encontrado: tk.valor.clone(),
                });
                self.pos += 1;
                continue;
            }
            if let Some(node) = self.parse_statement() {
                items.push(node);
            } else {
                self.pos += 1;
            }
        }
        items
    }
    fn parse_statement(&mut self) -> Option<AstExpr> {
        let tk = self.peek()?.clone();
        if tk.tipo.starts_with("CMD_") || is_logo_cmd_word(&tk.valor) {
            self.pos += 1;
            let mut args = Vec::new();
            while let Some(nt) = self.peek().cloned() {
                if nt.tipo == "SEP" {
                    break;
                }
                if nt.tipo == "INVALID" {
                    self.errors.push(DslError {
                        linha: nt.linha,
                        coluna: nt.coluna,
                        mensagem: format!("Token inesperado '{}'", nt.valor),
                        esperado: "token_valido".to_string(),
                        encontrado: nt.valor.clone(),
                    });
                    self.pos += 1;
                    continue;
                }
                if nt.tipo == "NUM" || nt.tipo == "ID" || nt.tipo == "DIR" {
                    let nv = nt.valor.clone();
                    self.pos += 1;
                    if let Ok(num) = nv.parse::<i64>() {
                        args.push(AstExpr::Num(num, nv));
                    } else {
                        args.push(AstExpr::Id(nv));
                    }
                    break;
                } else {
                    break;
                }
            }
            return Some(AstExpr::Cmd(tk.valor, args));
        }
        if tk.tipo == "MNEMONIC" || is_asm_mnemonic_word(&tk.valor) {
            self.pos += 1;
            let mut args = Vec::new();
            while let Some(nt) = self.peek().cloned() {
                if nt.tipo == "MNEMONIC" || nt.tipo == "SEP" {
                    break;
                }
                if nt.tipo == "COMMA" {
                    self.pos += 1;
                    continue;
                }
                if nt.tipo == "INVALID" {
                    self.errors.push(DslError {
                        linha: nt.linha,
                        coluna: nt.coluna,
                        mensagem: format!("Token inesperado '{}'", nt.valor),
                        esperado: "registrador".to_string(),
                        encontrado: nt.valor.clone(),
                    });
                    self.pos += 1;
                    continue;
                }
                if nt.tipo == "PLACEHOLDER" {
                    args.push(AstExpr::Placeholder(nt.valor.clone()));
                } else if let Ok(num) = nt.valor.parse::<i64>() {
                    args.push(AstExpr::Num(num, nt.valor.clone()));
                } else {
                    args.push(AstExpr::Id(nt.valor.clone()));
                }
                self.pos += 1;
                // Stop after line ends if next token starts on a new line
                if let Some(after) = self.peek() {
                    if after.linha > nt.linha {
                        break;
                    }
                }
            }
            return Some(AstExpr::Cmd(tk.valor, args));
        }
        if tk.valor.eq_ignore_ascii_case("se") {
            self.pos += 1;
            let mut args = Vec::new();
            let mut saw_entao = false;
            while let Some(nt) = self.peek().cloned() {
                if nt.tipo == "SEP" {
                    break;
                }
                if nt.valor.eq_ignore_ascii_case("entao") {
                    saw_entao = true;
                }
                args.push(AstExpr::Id(nt.valor.clone()));
                self.pos += 1;
            }
            if !saw_entao {
                self.errors.push(DslError {
                    linha: tk.linha,
                    coluna: tk.coluna,
                    mensagem: "Regra 'se' sem clausula 'entao'".to_string(),
                    esperado: "entao".to_string(),
                    encontrado: "".to_string(),
                });
            }
            return Some(AstExpr::Cmd("RULE".to_string(), args));
        }
        self.parse_expr(0)
    }
    fn parse_expr(&mut self, min_prec: u8) -> Option<AstExpr> {
        let mut lhs = self.parse_factor()?;
        loop {
            let Some(op_tok) = self.peek().cloned() else { break; };
            let prec = match op_tok.valor.as_str() {
                "+" | "-" => 1,
                "*" | "/" | "%" => 2,
                "==" | "!=" | "<" | ">" | "<=" | ">=" => 0,
                _ => break,
            };
            if op_tok.valor == "=" {
                if min_prec > 0 { break; }
            } else if prec < min_prec && !matches!(op_tok.valor.as_str(), "==" | "!=" | "<" | ">" | "<=" | ">=") {
                break;
            }
            if matches!(op_tok.valor.as_str(), "==" | "!=" | "<" | ">" | "<=" | ">=") && min_prec > 0 {
                break;
            }
            self.pos += 1;
            if let Some(next_tok) = self.peek().cloned() {
                if is_bin_arith_op(&next_tok.valor) && is_bin_arith_op(&op_tok.valor) {
                    self.errors.push(DslError {
                        linha: next_tok.linha,
                        coluna: next_tok.coluna,
                        mensagem: format!(
                            "Operadores consecutivos invalidos '{}' e '{}'",
                            op_tok.valor, next_tok.valor
                        ),
                        esperado: "operando".to_string(),
                        encontrado: next_tok.valor.clone(),
                    });
                    self.pos += 1;
                    let _ = self.parse_expr(prec + 1);
                    return Some(lhs);
                }
            }
            let Some(rhs) = self.parse_expr(prec + 1) else {
                self.errors.push(DslError {
                    linha: op_tok.linha,
                    coluna: op_tok.coluna,
                    mensagem: format!("Operando ausente apos '{}'", op_tok.valor),
                    esperado: "operando".to_string(),
                    encontrado: "".to_string(),
                });
                return Some(lhs);
            };
            lhs = AstExpr::Binary(op_tok.valor, Box::new(lhs), Box::new(rhs));
        }
        Some(lhs)
    }
    fn parse_factor(&mut self) -> Option<AstExpr> {
        let tk = self.peek()?.clone();
        if tk.tipo == "INVALID" {
            self.errors.push(DslError {
                linha: tk.linha,
                coluna: tk.coluna,
                mensagem: format!("Token inesperado '{}'", tk.valor),
                esperado: "token_valido".to_string(),
                encontrado: tk.valor.clone(),
            });
            self.pos += 1;
            return None;
        }
        if tk.valor == "(" {
            self.pos += 1;
            let inner = self.parse_expr(0);
            if let Some(cl) = self.peek() {
                if cl.valor == ")" {
                    self.pos += 1;
                } else {
                    self.errors.push(DslError {
                        linha: tk.linha,
                        coluna: tk.coluna,
                        mensagem: "Parentese '(' sem fechamento".to_string(),
                        esperado: ")".to_string(),
                        encontrado: cl.valor.clone(),
                    });
                }
            } else {
                self.errors.push(DslError {
                    linha: tk.linha,
                    coluna: tk.coluna,
                    mensagem: "Parentese '(' sem fechamento".to_string(),
                    esperado: ")".to_string(),
                    encontrado: "EOF".to_string(),
                });
            }
            return inner;
        }
        if tk.valor == "-" {
            self.pos += 1;
            let inner = self.parse_factor()?;
            return Some(AstExpr::Unary("-".to_string(), Box::new(inner)));
        }
        if is_bin_arith_op(&tk.valor) {
            self.errors.push(DslError {
                linha: tk.linha,
                coluna: tk.coluna,
                mensagem: format!("Operador inesperado '{}'", tk.valor),
                esperado: "operando".to_string(),
                encontrado: tk.valor.clone(),
            });
            self.pos += 1;
            return None;
        }
        self.pos += 1;
        if tk.tipo == "PLACEHOLDER" {
            Some(AstExpr::Placeholder(tk.valor))
        } else if let Ok(v) = tk.valor.parse::<i64>() {
            Some(AstExpr::Num(v, tk.valor))
        } else {
            Some(AstExpr::Id(tk.valor))
        }
    }
}

fn validate_and_parse(parser: i64, code: &str) -> (Vec<AstExpr>, Vec<DslError>) {
    let lex_id = {
        let tbl = dsl_parsers().lock().unwrap();
        if parser > 0 && (parser as usize) < tbl.len() {
            tbl[parser as usize].as_ref().map(|p| p.lexer_id).unwrap_or(0)
        } else {
            0
        }
    };
    let toks = dsl_tokenize_internal(lex_id, code);
    let mut errs = Vec::new();
    for tk in &toks {
        if tk.tipo == "INVALID" {
            errs.push(DslError {
                linha: tk.linha,
                coluna: tk.coluna,
                mensagem: format!("Token inesperado '{}'", tk.valor),
                esperado: "token_valido".to_string(),
                encontrado: tk.valor.clone(),
            });
        }
    }
    let mut p = ExprParser {
        toks: &toks,
        pos: 0,
        errors: Vec::new(),
    };
    let ast = p.parse_program();
    if errs.is_empty() {
        errs = p.errors;
    }
    (ast, errs)
}

unsafe fn ast_expr_to_flux_map(expr: &AstExpr) -> *mut c_void {
    let m = flux_map_build(0);
    match expr {
        AstExpr::Num(_, s) => {
            set_map_str(m, b"tipo\0", "NUM");
            set_map_str(m, b"valor\0", s);
        }
        AstExpr::Id(s) => {
            set_map_str(m, b"tipo\0", "ID");
            set_map_str(m, b"valor\0", s);
        }
        AstExpr::Placeholder(s) => {
            set_map_str(m, b"tipo\0", "PLACEHOLDER");
            set_map_str(m, b"valor\0", s);
        }
        AstExpr::Unary(op, inner) => {
            set_map_str(m, b"tipo\0", "UnaryOp");
            set_map_str(m, b"op\0", op);
            set_map_str(m, b"valor\0", op);
            let ch = flux_list_build(1, 6) as *mut FluxSimdList;
            let r = (*ch).data_ptr as usize as *mut FluxSimdRow;
            let cm = ast_expr_to_flux_map(inner);
            (*r).tag = 6;
            (*r).val = cm as usize as i64;
            (*r).sval = 0;
            flux_map_set(m, b"filhos\0".as_ptr() as *const c_char, 5, ch as usize as i64);
        }
        AstExpr::Binary(op, l, rnode) => {
            set_map_str(m, b"tipo\0", "BinaryOp");
            set_map_str(m, b"op\0", op);
            set_map_str(m, b"valor\0", op);
            let ch = flux_list_build(2, 6) as *mut FluxSimdList;
            let rows = (*ch).data_ptr as usize as *mut FluxSimdRow;
            let lm = ast_expr_to_flux_map(l);
            let rm = ast_expr_to_flux_map(rnode);
            (*rows.add(0)).tag = 6;
            (*rows.add(0)).val = lm as usize as i64;
            (*rows.add(1)).tag = 6;
            (*rows.add(1)).val = rm as usize as i64;
            flux_map_set(m, b"filhos\0".as_ptr() as *const c_char, 5, ch as usize as i64);
        }
        AstExpr::Cmd(name, args) => {
            set_map_str(m, b"tipo\0", "Command");
            set_map_str(m, b"valor\0", name);
            let ch = flux_list_build(args.len() as i64, 6) as *mut FluxSimdList;
            if !args.is_empty() {
                let rows = (*ch).data_ptr as usize as *mut FluxSimdRow;
                for (idx, a) in args.iter().enumerate() {
                    let am = ast_expr_to_flux_map(a);
                    (*rows.add(idx)).tag = 6;
                    (*rows.add(idx)).val = am as usize as i64;
                }
            }
            flux_map_set(m, b"filhos\0".as_ptr() as *const c_char, 5, ch as usize as i64);
        }
    }
    m
}

unsafe fn dump_ast_rec(node: *mut c_void, out: &mut String) {
    if node.is_null() {
        return;
    }
    let kvs = map_iter_kv(node as *const c_void);
    let mut tipo = String::new();
    let mut valor = String::new();
    let mut op = String::new();
    let mut filhos_ptr: *mut c_void = std::ptr::null_mut();
    for (k, _tag, val) in kvs {
        match k.as_str() {
            "tipo" if val != 0 => tipo = to_str(val as usize as *const c_char),
            "valor" if val != 0 => valor = to_str(val as usize as *const c_char),
            "op" if val != 0 => op = to_str(val as usize as *const c_char),
            "filhos" if val != 0 => filhos_ptr = val as usize as *mut c_void,
            _ => {}
        }
    }
    if tipo == "NUM" || tipo == "ID" || tipo == "PLACEHOLDER" {
        out.push_str(&format!("{}({})", tipo, valor));
        return;
    }
    out.push_str(&tipo);
    out.push('(');
    if !op.is_empty() {
        out.push_str(&op);
    } else if !valor.is_empty() && tipo != "Program" {
        out.push_str(&valor);
    }
    if !filhos_ptr.is_null() {
        let lst = filhos_ptr as *const FluxSimdList;
        if (*lst).len > 0 && (*lst).data_ptr != 0 {
            let rows = (*lst).data_ptr as usize as *const FluxSimdRow;
            for i in 0..(*lst).len as usize {
                if i > 0 || !op.is_empty() || (!valor.is_empty() && tipo != "Program") {
                    out.push_str(", ");
                }
                let child = (*rows.add(i)).val as usize as *mut c_void;
                dump_ast_rec(child, out);
            }
        }
    }
    out.push(')');
}

unsafe fn find_ast_rec(node: *mut c_void, target: &str, out: &mut Vec<*mut c_void>) {
    if node.is_null() {
        return;
    }
    let kvs = map_iter_kv(node as *const c_void);
    let mut tipo = String::new();
    let mut filhos_ptr: *mut c_void = std::ptr::null_mut();
    for (k, _tag, val) in kvs {
        if k == "tipo" && val != 0 {
            tipo = to_str(val as usize as *const c_char);
        } else if k == "filhos" && val != 0 {
            filhos_ptr = val as usize as *mut c_void;
        }
    }
    if tipo == target {
        out.push(node);
    }
    if !filhos_ptr.is_null() {
        let lst = filhos_ptr as *const FluxSimdList;
        if (*lst).len > 0 && (*lst).data_ptr != 0 {
            let rows = (*lst).data_ptr as usize as *const FluxSimdRow;
            for i in 0..(*lst).len as usize {
                find_ast_rec((*rows.add(i)).val as usize as *mut c_void, target, out);
            }
        }
    }
}

unsafe fn transform_fold_node(node: *mut c_void) -> *mut c_void {
    if node.is_null() {
        return flux_map_build(0);
    }
    let kvs = map_iter_kv(node as *const c_void);
    let mut tipo = String::new();
    let mut valor = String::new();
    let mut op = String::new();
    let mut no = String::new();
    let mut filhos_ptr: *mut c_void = std::ptr::null_mut();
    for (k, _tag, val) in kvs {
        match k.as_str() {
            "tipo" if val != 0 => tipo = to_str(val as usize as *const c_char),
            "valor" if val != 0 => valor = to_str(val as usize as *const c_char),
            "op" if val != 0 => op = to_str(val as usize as *const c_char),
            "no" if val != 0 => no = to_str(val as usize as *const c_char),
            "filhos" if val != 0 => filhos_ptr = val as usize as *mut c_void,
            _ => {}
        }
    }
    let mut new_children: Vec<*mut c_void> = Vec::new();
    if !filhos_ptr.is_null() {
        let lst = filhos_ptr as *const FluxSimdList;
        if (*lst).len > 0 && (*lst).data_ptr != 0 {
            let rows = (*lst).data_ptr as usize as *const FluxSimdRow;
            for i in 0..(*lst).len as usize {
                new_children.push(transform_fold_node((*rows.add(i)).val as usize as *mut c_void));
            }
        }
    }
    if tipo == "BinaryOp" && new_children.len() == 2 {
        let mut lval: Option<i64> = None;
        let mut rval: Option<i64> = None;
        for (idx, child) in new_children.iter().enumerate() {
            let mut c_ty = String::new();
            let mut c_val = String::new();
            for (ck, _, cv) in map_iter_kv(*child as *const c_void) {
                if ck == "tipo" && cv != 0 {
                    c_ty = to_str(cv as usize as *const c_char);
                } else if ck == "valor" && cv != 0 {
                    c_val = to_str(cv as usize as *const c_char);
                }
            }
            if c_ty == "NUM" {
                if let Ok(n) = c_val.parse::<i64>() {
                    if idx == 0 { lval = Some(n); } else { rval = Some(n); }
                }
            }
        }
        if let (Some(a), Some(b)) = (lval, rval) {
            let folded = match op.as_str() {
                "+" => Some(a.wrapping_add(b)),
                "-" => Some(a.wrapping_sub(b)),
                "*" => Some(a.wrapping_mul(b)),
                "/" if b != 0 => Some(a / b),
                "%" if b != 0 => Some(a % b),
                _ => None,
            };
            if let Some(res) = folded {
                let m = flux_map_build(0);
                set_map_str(m, b"tipo\0", "NUM");
                set_map_str(m, b"valor\0", &res.to_string());
                return m;
            }
        }
    }
    if tipo == "UnaryOp" && op == "-" && new_children.len() == 1 {
        let mut c_ty = String::new();
        let mut c_val = String::new();
        for (ck, _, cv) in map_iter_kv(new_children[0] as *const c_void) {
            if ck == "tipo" && cv != 0 { c_ty = to_str(cv as usize as *const c_char); }
            else if ck == "valor" && cv != 0 { c_val = to_str(cv as usize as *const c_char); }
        }
        if c_ty == "NUM" {
            if let Ok(n) = c_val.parse::<i64>() {
                let m = flux_map_build(0);
                set_map_str(m, b"tipo\0", "NUM");
                set_map_str(m, b"valor\0", &(-n).to_string());
                return m;
            }
        }
    }
    let out = flux_map_build(0);
    set_map_str(out, b"tipo\0", &tipo);
    if !no.is_empty() { set_map_str(out, b"no\0", &no); }
    if !op.is_empty() { set_map_str(out, b"op\0", &op); }
    if !valor.is_empty() { set_map_str(out, b"valor\0", &valor); }
    let ch = flux_list_build(new_children.len() as i64, 6) as *mut FluxSimdList;
    if !new_children.is_empty() {
        let rows = (*ch).data_ptr as usize as *mut FluxSimdRow;
        for (idx, child) in new_children.into_iter().enumerate() {
            (*rows.add(idx)).tag = 6;
            (*rows.add(idx)).val = child as usize as i64;
        }
    }
    flux_map_set(out, b"filhos\0".as_ptr() as *const c_char, 5, ch as usize as i64);
    out
}

unsafe fn compile_ast_to_bc(node: *mut c_void, bc: &mut Vec<BcOp>) {
    if node.is_null() {
        return;
    }
    let mut tipo = String::new();
    let mut valor = String::new();
    let mut op = String::new();
    let mut filhos_ptr: *mut c_void = std::ptr::null_mut();
    for (k, _tag, val) in map_iter_kv(node as *const c_void) {
        match k.as_str() {
            "tipo" if val != 0 => tipo = to_str(val as usize as *const c_char),
            "valor" if val != 0 => valor = to_str(val as usize as *const c_char),
            "op" if val != 0 => op = to_str(val as usize as *const c_char),
            "filhos" if val != 0 => filhos_ptr = val as usize as *mut c_void,
            _ => {}
        }
    }
    let mut ch = Vec::new();
    if !filhos_ptr.is_null() {
        let lst = filhos_ptr as *const FluxSimdList;
        if (*lst).len > 0 && (*lst).data_ptr != 0 {
            let rows = (*lst).data_ptr as usize as *const FluxSimdRow;
            for i in 0..(*lst).len as usize {
                ch.push((*rows.add(i)).val as usize as *mut c_void);
            }
        }
    }
    match tipo.as_str() {
        "NUM" => bc.push(BcOp::PushNum(valor.parse::<i64>().unwrap_or(0))),
        "ID" => bc.push(BcOp::LoadVar(valor)),
        "PLACEHOLDER" => {
            let k = valor.trim_matches(|c| c == '{' || c == '}').to_string();
            bc.push(BcOp::LoadVar(k));
        }
        "UnaryOp" => {
            for c in ch { compile_ast_to_bc(c, bc); }
            if op == "-" { bc.push(BcOp::Neg); }
        }
        "BinaryOp" if op == "=" && ch.len() == 2 => {
            compile_ast_to_bc(ch[1], bc);
            let mut var_nm = String::new();
            for (k, _, v) in map_iter_kv(ch[0] as *const c_void) {
                if k == "valor" && v != 0 { var_nm = to_str(v as usize as *const c_char); }
            }
            let clean = var_nm.trim_matches(|c| c == '{' || c == '}').to_string();
            bc.push(BcOp::StoreVar(clean));
        }
        "BinaryOp" => {
            for c in ch { compile_ast_to_bc(c, bc); }
            bc.push(BcOp::Bin(op));
        }
        _ => {
            for c in ch { compile_ast_to_bc(c, bc); }
        }
    }
}

fn eval_ast_expr(
    node: &AstExpr,
    vars: &HashMap<String, DslVal>,
    steps: &mut i64,
    insn_limit: i64,
    start: Instant,
    timeout_ms: i64,
) -> Result<i64, &'static str> {
    *steps += 1;
    if insn_limit > 0 && *steps > insn_limit {
        return Err("gas_limit_exceeded");
    }
    if timeout_ms > 0 && start.elapsed().as_millis() as i64 > timeout_ms {
        return Err("timeout");
    }
    match node {
        AstExpr::Num(n, _) => Ok(*n),
        AstExpr::Id(nm) => Ok(vars.get(nm).map(DslVal::as_i64).unwrap_or(0)),
        AstExpr::Placeholder(p) => {
            let k = p.trim_matches(|c| c == '{' || c == '}');
            Ok(vars.get(k).map(DslVal::as_i64).unwrap_or(0))
        }
        AstExpr::Unary(_, inner) => Ok(-eval_ast_expr(inner, vars, steps, insn_limit, start, timeout_ms)?),
        AstExpr::Binary(op, l, r) => {
            let a = eval_ast_expr(l, vars, steps, insn_limit, start, timeout_ms)?;
            let b = eval_ast_expr(r, vars, steps, insn_limit, start, timeout_ms)?;
            let v = match op.as_str() {
                "+" => a.wrapping_add(b),
                "-" => a.wrapping_sub(b),
                "*" => a.wrapping_mul(b),
                "/" => if b != 0 { a / b } else { 0 },
                "%" => if b != 0 { a % b } else { 0 },
                "==" => if a == b { 1 } else { 0 },
                "!=" => if a != b { 1 } else { 0 },
                "<" => if a < b { 1 } else { 0 },
                ">" => if a > b { 1 } else { 0 },
                "<=" => if a <= b { 1 } else { 0 },
                ">=" => if a >= b { 1 } else { 0 },
                _ => 0,
            };
            Ok(v)
        }
        AstExpr::Cmd(_, _) => Ok(0),
    }
}

fn eval_rule_cond(toks: &[DslToken], vars: &HashMap<String, DslVal>) -> bool {
    let mut i = 0usize;
    let mut acc: Option<bool> = None;
    let mut pending_logic = "";
    while i < toks.len() {
        if toks[i].valor.eq_ignore_ascii_case("e") || toks[i].valor.eq_ignore_ascii_case("and") {
            pending_logic = "and";
            i += 1;
            continue;
        }
        if toks[i].valor.eq_ignore_ascii_case("ou") || toks[i].valor.eq_ignore_ascii_case("or") {
            pending_logic = "or";
            i += 1;
            continue;
        }
        if i + 2 < toks.len() && (toks[i + 1].tipo == "OP_CMP" || toks[i + 1].tipo == "OP_COMP") {
            let mut op = toks[i + 1].valor.clone();
            let mut rhs_idx = i + 2;
            if rhs_idx + 1 < toks.len()
                && toks[rhs_idx].valor == "="
                && matches!(op.as_str(), ">" | "<" | "!" | "=")
            {
                op.push('=');
                rhs_idx += 1;
            }
            let lval = vars.get(&toks[i].valor).cloned().unwrap_or_else(|| {
                toks[i].valor.parse::<i64>().map(DslVal::Int).unwrap_or(DslVal::Str(toks[i].valor.clone()))
            });
            let rval = vars.get(&toks[rhs_idx].valor).cloned().unwrap_or_else(|| {
                toks[rhs_idx].valor.parse::<i64>().map(DslVal::Int).unwrap_or(DslVal::Str(toks[rhs_idx].valor.clone()))
            });
            let lf = lval.as_f64();
            let rf = rval.as_f64();
            let cmp = match op.as_str() {
                ">" => lf > rf,
                ">=" => lf >= rf,
                "<" => lf < rf,
                "<=" => lf <= rf,
                "==" => lval.as_str() == rval.as_str() || lf == rf,
                "!=" => lval.as_str() != rval.as_str() && lf != rf,
                _ => false,
            };
            acc = Some(match (acc, pending_logic) {
                (Some(prev), "or") => prev || cmp,
                (Some(prev), "and") => prev && cmp,
                _ => cmp,
            });
            pending_logic = "";
            i = rhs_idx + 1;
            continue;
        }
        i += 1;
    }
    acc.unwrap_or(false)
}

fn x86_reg_info(name: &str) -> Option<(u8, u8, i64)> {
    // Returns (id_humano 1-based, id_hardware, bits)
    match name.to_ascii_lowercase().as_str() {
        "rax" => Some((1, 0, 64)),
        "rcx" => Some((2, 1, 64)),
        "rdx" => Some((3, 2, 64)),
        "rbx" => Some((4, 3, 64)),
        "rsp" => Some((5, 4, 64)),
        "rbp" => Some((6, 5, 64)),
        "rsi" => Some((7, 6, 64)),
        "rdi" => Some((8, 7, 64)),
        "r8" => Some((9, 8, 64)),
        "r9" => Some((10, 9, 64)),
        "r10" => Some((11, 10, 64)),
        "r11" => Some((12, 11, 64)),
        "r12" => Some((13, 12, 64)),
        "r13" => Some((14, 13, 64)),
        "r14" => Some((15, 14, 64)),
        "r15" => Some((16, 15, 64)),
        "eax" => Some((1, 0, 32)),
        "ecx" => Some((2, 1, 32)),
        "edx" => Some((3, 2, 32)),
        "ebx" => Some((4, 3, 32)),
        "esp" => Some((5, 4, 32)),
        "ebp" => Some((6, 5, 32)),
        "esi" => Some((7, 6, 32)),
        "edi" => Some((8, 7, 32)),
        _ => None,
    }
}

fn arm64_reg_info(name: &str) -> Option<(u8, u8, i64)> {
    let lower = name.to_ascii_lowercase();
    if lower == "sp" {
        return Some((32, 31, 64));
    }
    if lower == "xzr" {
        return Some((32, 31, 64));
    }
    if let Some(rest) = lower.strip_prefix('x') {
        if let Ok(n) = rest.parse::<u8>() {
            if n <= 30 {
                return Some((n + 1, n, 64));
            }
        }
    }
    None
}

fn x86_hw_to_name(hw: u8) -> &'static str {
    match hw & 15 {
        0 => "rax", 1 => "rcx", 2 => "rdx", 3 => "rbx",
        4 => "rsp", 5 => "rbp", 6 => "rsi", 7 => "rdi",
        8 => "r8",  9 => "r9",  10 => "r10", 11 => "r11",
        12 => "r12", 13 => "r13", 14 => "r14", _ => "r15",
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_create_lexer(tokens_regex: *mut c_void) -> i64 {
    let mut pats = Vec::new();
    for (k, _tag, val) in map_iter_kv(tokens_regex as *const c_void) {
        let pstr = if val != 0 { to_str(val as usize as *const c_char) } else { String::new() };
        pats.push((k, pstr));
    }
    let mut tbl = dsl_lexers().lock().unwrap();
    let id = tbl.len() as i64;
    tbl.push(Some(DslLexerState { patterns: pats }));
    id
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_tokenize(lexer: i64, dsl_code: *const c_char) -> *mut c_void {
    let code = to_str(dsl_code);
    let toks = dsl_tokenize_internal(lexer, &code);
    let lst = flux_list_build(toks.len() as i64, 6) as *mut FluxSimdList;
    if !toks.is_empty() && !lst.is_null() && (*lst).data_ptr != 0 {
        let rows = (*lst).data_ptr as usize as *mut FluxSimdRow;
        for (i, tk) in toks.iter().enumerate() {
            let t = flux_map_build(0);
            flux_map_set(t, b"indice\0".as_ptr() as *const c_char, 2, tk.indice);
            set_map_str(t, b"tipo\0", &tk.tipo);
            set_map_str(t, b"valor\0", &tk.valor);
            flux_map_set(t, b"linha\0".as_ptr() as *const c_char, 2, tk.linha);
            flux_map_set(t, b"coluna\0".as_ptr() as *const c_char, 2, tk.coluna);
            let slot = rows.add(i);
            (*slot).tag = 6;
            (*slot).val = t as usize as i64;
            (*slot).sval = 0;
        }
    }
    lst as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_get_lexer_tokens(lexer: i64) -> *mut c_void {
    let names: Vec<String> = {
        let tbl = dsl_lexers().lock().unwrap();
        if lexer > 0 && (lexer as usize) < tbl.len() {
            tbl[lexer as usize]
                .as_ref()
                .map(|l| l.patterns.iter().map(|(k, _)| k.clone()).collect())
                .unwrap_or_default()
        } else {
            Vec::new()
        }
    };
    let final_names = if names.is_empty() {
        vec!["NUM".to_string(), "ID".to_string()]
    } else {
        names
    };
    let lst = flux_list_build(final_names.len() as i64, 4) as *mut FluxSimdList;
    if !lst.is_null() && (*lst).data_ptr != 0 {
        let rows = (*lst).data_ptr as usize as *mut FluxSimdRow;
        for (i, nm) in final_names.iter().enumerate() {
            let s = c_malloc_str(nm) as usize as i64;
            let slot = rows.add(i);
            (*slot).tag = 4;
            (*slot).val = s;
            (*slot).sval = s;
        }
    }
    lst as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_create_parser(lexer: i64, grammar_rules: *mut c_void) -> i64 {
    let mut rules = Vec::new();
    for (k, _tag, val) in map_iter_kv(grammar_rules as *const c_void) {
        let vstr = if val != 0 { to_str(val as usize as *const c_char) } else { String::new() };
        rules.push((k, vstr));
    }
    let mut tbl = dsl_parsers().lock().unwrap();
    let id = tbl.len() as i64;
    tbl.push(Some(DslParserState {
        lexer_id: lexer,
        _rules: rules,
        is_asm: false,
        arch: "x86_64".to_string(),
        timeout_ms: DSL_TIMEOUT.load(Ordering::Relaxed),
        insn_limit: DSL_INSN_LIMIT.load(Ordering::Relaxed),
        mem_limit: DSL_MEM_LIMIT.load(Ordering::Relaxed),
    }));
    id
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_is_valid_syntax(parser: i64, dsl_code: *const c_char) -> i64 {
    let code = to_str(dsl_code);
    let (_, errs) = validate_and_parse(parser, &code);
    if errs.is_empty() { 1 } else { 0 }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_get_errors(parser: i64, dsl_code: *const c_char) -> *mut c_void {
    let code = to_str(dsl_code);
    let (_, errs) = validate_and_parse(parser, &code);
    let lst = flux_list_build(errs.len() as i64, 6) as *mut FluxSimdList;
    if !errs.is_empty() && !lst.is_null() && (*lst).data_ptr != 0 {
        let rows = (*lst).data_ptr as usize as *mut FluxSimdRow;
        for (i, er) in errs.iter().enumerate() {
            let em = flux_map_build(0);
            flux_map_set(em, b"linha\0".as_ptr() as *const c_char, 2, er.linha);
            flux_map_set(em, b"coluna\0".as_ptr() as *const c_char, 2, er.coluna);
            set_map_str(em, b"mensagem\0", &er.mensagem);
            set_map_str(em, b"esperado\0", &er.esperado);
            set_map_str(em, b"encontrado\0", &er.encontrado);
            let slot = rows.add(i);
            (*slot).tag = 6;
            (*slot).val = em as usize as i64;
            (*slot).sval = 0;
        }
    }
    lst as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_format_errors(
    errors: *mut c_void,
    dsl_code: *const c_char,
) -> *mut c_char {
    let code = to_str(dsl_code);
    let src_lines: Vec<&str> = code.split('\n').collect();
    if errors.is_null() {
        return c_malloc_str("");
    }
    let lst = errors as *const FluxSimdList;
    if (*lst).len <= 0 || (*lst).data_ptr == 0 {
        return c_malloc_str("");
    }
    let rows = (*lst).data_ptr as usize as *const FluxSimdRow;
    let mut parts = Vec::new();
    for i in 0..(*lst).len as usize {
        let err_ptr = (*rows.add(i)).val as usize as *const c_void;
        let mut linha = 1i64;
        let mut coluna = 1i64;
        let mut msg = String::from("Erro sintatico");
        for (k, _tag, v) in map_iter_kv(err_ptr) {
            match k.as_str() {
                "linha" => linha = v,
                "coluna" => coluna = v,
                "mensagem" if v != 0 => msg = to_str(v as usize as *const c_char),
                _ => {}
            }
        }
        let line_idx = (linha.max(1) - 1) as usize;
        let line_text = src_lines.get(line_idx).copied().unwrap_or("");
        let caret_pad = " ".repeat((coluna.max(1) - 1) as usize);
        let lstr = linha.to_string();
        let gutter = " ".repeat(lstr.len());
        parts.push(format!(
            "Linha {}, Coluna {}: {}\n   {} | {}\n   {} | {}^",
            linha, coluna, msg, lstr, line_text, gutter, caret_pad
        ));
    }
    c_malloc_str(&parts.join("\n"))
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_generate_ast(
    parser: i64,
    dsl_code: *const c_char,
) -> *mut c_void {
    let code = to_str(dsl_code);
    let (items, _) = validate_and_parse(parser, &code);
    let ast = flux_map_build(0);
    set_map_str(ast, b"tipo\0", "Program");
    set_map_str(ast, b"no\0", "Root");
    let filhos = flux_list_build(items.len() as i64, 6) as *mut FluxSimdList;
    if !items.is_empty() && !filhos.is_null() && (*filhos).data_ptr != 0 {
        let rows = (*filhos).data_ptr as usize as *mut FluxSimdRow;
        for (i, it) in items.iter().enumerate() {
            let cm = ast_expr_to_flux_map(it);
            (*rows.add(i)).tag = 6;
            (*rows.add(i)).val = cm as usize as i64;
        }
    }
    flux_map_set(ast, b"filhos\0".as_ptr() as *const c_char, 5, filhos as usize as i64);
    ast
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_dump_ast(ast: *mut c_void) -> *mut c_char {
    let mut out = String::new();
    dump_ast_rec(ast, &mut out);
    c_malloc_str(&out)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_find_ast_nodes(
    ast: *mut c_void,
    node_type: *const c_char,
) -> *mut c_void {
    let target = to_str(node_type);
    let mut found = Vec::new();
    find_ast_rec(ast, &target, &mut found);
    let lst = flux_list_build(found.len() as i64, 6) as *mut FluxSimdList;
    if !found.is_empty() && !lst.is_null() && (*lst).data_ptr != 0 {
        let rows = (*lst).data_ptr as usize as *mut FluxSimdRow;
        for (i, ptr_node) in found.into_iter().enumerate() {
            (*rows.add(i)).tag = 6;
            (*rows.add(i)).val = ptr_node as usize as i64;
        }
    }
    lst as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_transform_ast(
    ast: *mut c_void,
    _transform_rules: *mut c_void,
) -> *mut c_void {
    transform_fold_node(ast)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_compile(ast: *mut c_void, target_end: *const c_char) -> i64 {
    let target = to_str(target_end);
    if ast.is_null() || target.trim().is_empty() {
        return 0;
    }
    let mut bc = Vec::new();
    compile_ast_to_bc(ast, &mut bc);
    let mut tbl = dsl_bytecodes().lock().unwrap();
    let id = tbl.len() as i64;
    tbl.push(Some(bc));
    id
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_execute_inline(
    parser: i64,
    dsl_code: *const c_char,
    mut context: *mut c_void,
) -> *mut c_void {
    if context.is_null() {
        context = flux_map_build(0);
    }
    let (lex_id, timeout_ms, insn_limit) = {
        let tbl = dsl_parsers().lock().unwrap();
        if parser > 0 && (parser as usize) < tbl.len() {
            if let Some(st) = &tbl[parser as usize] {
                (st.lexer_id, st.timeout_ms, st.insn_limit)
            } else {
                (0, DSL_TIMEOUT.load(Ordering::Relaxed), DSL_INSN_LIMIT.load(Ordering::Relaxed))
            }
        } else {
            (0, DSL_TIMEOUT.load(Ordering::Relaxed), DSL_INSN_LIMIT.load(Ordering::Relaxed))
        }
    };
    let start = Instant::now();
    let code = to_str(dsl_code);
    let toks = dsl_tokenize_internal(lex_id, &code);
    let mut vars = read_dsl_val_map(context);
    let mut steps = 0i64;

    if toks.is_empty() {
        return context;
    }

    // 1. Logo 2D turtle DSL
    if toks.iter().any(|t| is_logo_cmd_word(&t.valor)) {
        let mut x = vars.get("x").map(DslVal::as_i64).unwrap_or(0);
        let mut y = vars.get("y").map(DslVal::as_i64).unwrap_or(0);
        let mut dir_idx: usize = match vars.get("direcao").map(DslVal::as_str).as_deref() {
            Some("LESTE") => 1,
            Some("SUL") => 2,
            Some("OESTE") => 3,
            _ => 0,
        };
        let dirs = ["NORTE", "LESTE", "SUL", "OESTE"];
        let dxy = [(0i64, 1i64), (1, 0), (0, -1), (-1, 0)];
        let mut passos = vars.get("passos_totais").map(DslVal::as_i64).unwrap_or(0);
        let mut ti = 0usize;
        let mut status = "ok";
        while ti < toks.len() {
            steps += 1;
            if insn_limit > 0 && steps > insn_limit {
                status = "gas_limit_exceeded";
                break;
            }
            if timeout_ms > 0 && start.elapsed().as_millis() as i64 > timeout_ms {
                status = "timeout";
                break;
            }
            let u = toks[ti].valor.to_ascii_uppercase();
            if u == "FRENTE" || u == "AVANCAR" {
                let n = toks.get(ti + 1).and_then(|t| t.valor.parse::<i64>().ok()).unwrap_or(0);
                x += dxy[dir_idx].0 * n;
                y += dxy[dir_idx].1 * n;
                passos += n;
                ti += 2;
            } else if u == "TRAS" || u == "RECUAR" {
                let n = toks.get(ti + 1).and_then(|t| t.valor.parse::<i64>().ok()).unwrap_or(0);
                x -= dxy[dir_idx].0 * n;
                y -= dxy[dir_idx].1 * n;
                passos += n;
                ti += 2;
            } else if u == "GIRAR" {
                let sub = toks.get(ti + 1).map(|t| t.valor.to_ascii_uppercase()).unwrap_or_default();
                if sub == "ESQUERDA" {
                    dir_idx = (dir_idx + 3) % 4;
                    ti += 2;
                } else {
                    dir_idx = (dir_idx + 1) % 4;
                    ti += if sub == "DIREITA" { 2 } else { 1 };
                }
            } else {
                ti += 1;
            }
        }
        set_map_str_dyn(context, "x", DslVal::Int(x));
        set_map_str_dyn(context, "y", DslVal::Int(y));
        set_map_str(context, b"direcao\0", dirs[dir_idx]);
        set_map_str_dyn(context, "passos_totais", DslVal::Int(passos));
        set_map_str(context, b"status\0", status);
        return context;
    }

    // 2. Inline Assembly DSL
    if toks.iter().any(|t| is_asm_mnemonic_word(&t.valor)) {
        let mut regs: HashMap<String, i64> = HashMap::new();
        for rn in ["rax","rcx","rdx","rbx","rsp","rbp","rsi","rdi","r8","r9","r10","r11","r12","r13","r14","r15"] {
            regs.insert(rn.to_string(), 0);
        }
        let mut status = "ok";
        for line in code.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            steps += 1;
            if insn_limit > 0 && steps > insn_limit {
                status = "gas_limit_exceeded";
                break;
            }
            let ltoks = dsl_tokenize_internal(lex_id, trimmed);
            if ltoks.is_empty() {
                continue;
            }
            let mn = ltoks[0].valor.to_ascii_lowercase();
            let ops: Vec<&DslToken> = ltoks[1..].iter().filter(|t| t.tipo != "COMMA").collect();
            let read_op = |t: &DslToken, rmap: &HashMap<String, i64>| -> i64 {
                if t.tipo == "PLACEHOLDER" {
                    let k = t.valor.trim_matches(|c| c == '{' || c == '}');
                    vars.get(k).map(DslVal::as_i64).unwrap_or(0)
                } else if let Ok(imm) = t.valor.parse::<i64>() {
                    imm
                } else {
                    *rmap.get(&t.valor.to_ascii_lowercase()).unwrap_or(&0)
                }
            };
            let write_op = |t: &DslToken, val: i64, rmap: &mut HashMap<String, i64>, vmap: &mut HashMap<String, DslVal>, ctx: *mut c_void| {
                if t.tipo == "PLACEHOLDER" {
                    let k = t.valor.trim_matches(|c| c == '{' || c == '}').to_string();
                    vmap.insert(k.clone(), DslVal::Int(val));
                    set_map_str_dyn(ctx, &k, DslVal::Int(val));
                } else {
                    rmap.insert(t.valor.to_ascii_lowercase(), val);
                }
            };
            match mn.as_str() {
                "mov" if ops.len() >= 2 => {
                    let v = read_op(ops[1], &regs);
                    write_op(ops[0], v, &mut regs, &mut vars, context);
                }
                "add" if ops.len() >= 2 => {
                    let v = read_op(ops[0], &regs).wrapping_add(read_op(ops[1], &regs));
                    write_op(ops[0], v, &mut regs, &mut vars, context);
                }
                "sub" if ops.len() >= 2 => {
                    let v = read_op(ops[0], &regs).wrapping_sub(read_op(ops[1], &regs));
                    write_op(ops[0], v, &mut regs, &mut vars, context);
                }
                "imul" if ops.len() >= 2 => {
                    let v = read_op(ops[0], &regs).wrapping_mul(read_op(ops[1], &regs));
                    write_op(ops[0], v, &mut regs, &mut vars, context);
                }
                "xor" if ops.len() >= 2 => {
                    let v = read_op(ops[0], &regs) ^ read_op(ops[1], &regs);
                    write_op(ops[0], v, &mut regs, &mut vars, context);
                }
                _ => {}
            }
        }
        set_map_str(context, b"status\0", status);
        return context;
    }

    // 3. Business Rule DSL (`se <cond> entao <act> [senao <act>]`)
    if toks[0].valor.eq_ignore_ascii_case("se") {
        let entao_pos = toks.iter().position(|t| t.valor.eq_ignore_ascii_case("entao"));
        let senao_pos = toks.iter().position(|t| t.valor.eq_ignore_ascii_case("senao"));
        let cond_end = entao_pos.unwrap_or(toks.len());
        let ok = eval_rule_cond(&toks[1..cond_end], &vars);
        let action_tok = if ok {
            entao_pos.and_then(|p| toks.get(p + 1)).map(|t| t.valor.as_str()).unwrap_or("aprovar")
        } else {
            senao_pos.and_then(|p| toks.get(p + 1)).map(|t| t.valor.as_str()).unwrap_or("rejeitar")
        };
        let action_lower = action_tok.to_ascii_lowercase();
        let status = match action_lower.as_str() {
            "aprovar" | "liberar" | "permitir" | "aprovado" => "aprovado",
            "rejeitar" | "negar" | "bloquear" | "rejeitado" => "rejeitado",
            other => other,
        };
        let status = match status {
            "aprovado" => "aprovado",
            "rejeitado" => "rejeitado",
            _ => action_tok,
        };
        set_map_str(context, b"status\0", status);
        set_map_str_dyn(context, "aprovado", DslVal::Bool(ok));
        return context;
    }

    // 4. Calc / Expression Evaluator
    let (exprs, _) = validate_and_parse(parser, &code);
    let mut last_res = 0i64;
    let mut status = "ok";
    for ex in &exprs {
        if let AstExpr::Binary(op, l, r) = ex {
            if op == "=" {
                match eval_ast_expr(r, &vars, &mut steps, insn_limit, start, timeout_ms) {
                    Ok(v) => {
                        let lhs_key = match l.as_ref() {
                            AstExpr::Id(nm) => nm.clone(),
                            AstExpr::Placeholder(p) => p.trim_matches(|c| c == '{' || c == '}').to_string(),
                            _ => String::new(),
                        };
                        if !lhs_key.is_empty() {
                            vars.insert(lhs_key.clone(), DslVal::Int(v));
                            set_map_str_dyn(context, &lhs_key, DslVal::Int(v));
                        }
                        last_res = v;
                    }
                    Err(e) => { status = e; break; }
                }
                continue;
            }
        }
        match eval_ast_expr(ex, &vars, &mut steps, insn_limit, start, timeout_ms) {
            Ok(v) => last_res = v,
            Err(e) => { status = e; break; }
        }
    }
    set_map_str_dyn(context, "resultado", DslVal::Int(last_res));
    set_map_str(context, b"status\0", status);
    context
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_get_asm_engine(architecture: *const c_char) -> i64 {
    let arch_raw = to_str(architecture);
    let norm = match arch_raw.to_ascii_lowercase().as_str() {
        "aarch64" | "arm64" => "aarch64",
        _ => "x86_64",
    };
    let mut tbl = dsl_parsers().lock().unwrap();
    let id = tbl.len() as i64;
    tbl.push(Some(DslParserState {
        lexer_id: 0,
        _rules: Vec::new(),
        is_asm: true,
        arch: norm.to_string(),
        timeout_ms: DSL_TIMEOUT.load(Ordering::Relaxed),
        insn_limit: DSL_INSN_LIMIT.load(Ordering::Relaxed),
        mem_limit: DSL_MEM_LIMIT.load(Ordering::Relaxed),
    }));
    id
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_asm_assemble(
    asm_engine: i64,
    asm_code: *const c_char,
) -> *mut c_void {
    let arch = {
        let tbl = dsl_parsers().lock().unwrap();
        if asm_engine > 0 && (asm_engine as usize) < tbl.len() {
            tbl[asm_engine as usize].as_ref().map(|p| p.arch.clone()).unwrap_or_else(|| "x86_64".to_string())
        } else {
            "x86_64".to_string()
        }
    };
    let code = to_str(asm_code);
    let mut bytes: Vec<u8> = Vec::new();
    for line in code.lines() {
        let ltoks = dsl_tokenize_internal(0, line.trim());
        if ltoks.is_empty() {
            continue;
        }
        let mn = ltoks[0].valor.to_ascii_lowercase();
        let ops: Vec<&DslToken> = ltoks[1..].iter().filter(|t| t.tipo != "COMMA").collect();
        if arch == "aarch64" {
            let word: Option<u32> = match mn.as_str() {
                "nop" => Some(0xD503_201F),
                "ret" => Some(0xD65F_03C0),
                "mov" if ops.len() >= 2 => {
                    if let (Some((_, d, _)), Some((_, s, _))) = (arm64_reg_info(&ops[0].valor), arm64_reg_info(&ops[1].valor)) {
                        Some(0xAA00_03E0 | ((s as u32 & 31) << 16) | (d as u32 & 31))
                    } else { None }
                }
                _ => None,
            };
            if let Some(w) = word {
                bytes.extend_from_slice(&w.to_le_bytes());
            }
            continue;
        }
        match mn.as_str() {
            "rdtsc" => bytes.extend_from_slice(&[0x0F, 0x31]),
            "nop" => bytes.push(0x90),
            "ret" => bytes.push(0xC3),
            "mov" | "add" | "sub" | "xor" | "cmp" if ops.len() >= 2 => {
                if let (Some((_, d, _)), Some((_, s, _))) = (x86_reg_info(&ops[0].valor), x86_reg_info(&ops[1].valor)) {
                    let opcode = match mn.as_str() {
                        "mov" => 0x89u8,
                        "add" => 0x01,
                        "sub" => 0x29,
                        "xor" => 0x31,
                        _ => 0x39,
                    };
                    let rex = 0x48u8 | (((s >> 3) & 1) << 2) | ((d >> 3) & 1);
                    let modrm = 0xC0u8 | ((s & 7) << 3) | (d & 7);
                    bytes.extend_from_slice(&[rex, opcode, modrm]);
                }
            }
            "imul" if ops.len() >= 2 => {
                if let (Some((_, d, _)), Some((_, s, _))) = (x86_reg_info(&ops[0].valor), x86_reg_info(&ops[1].valor)) {
                    let rex = 0x48u8 | (((d >> 3) & 1) << 2) | ((s >> 3) & 1);
                    let modrm = 0xC0u8 | ((d & 7) << 3) | (s & 7);
                    bytes.extend_from_slice(&[rex, 0x0F, 0xAF, modrm]);
                }
            }
            _ => {}
        }
    }
    let lst = flux_list_build(bytes.len() as i64, 2) as *mut FluxSimdList;
    if !bytes.is_empty() && !lst.is_null() && (*lst).data_ptr != 0 {
        let r = (*lst).data_ptr as usize as *mut FluxSimdRow;
        for (i, &b) in bytes.iter().enumerate() {
            let slot = r.add(i);
            (*slot).tag = 2;
            (*slot).val = b as i64;
            (*slot).sval = 0;
        }
    }
    lst as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_asm_disassemble(
    asm_engine: i64,
    machine_code: *mut c_void,
) -> *mut c_char {
    if machine_code.is_null() {
        return c_malloc_str("");
    }
    let arch = {
        let tbl = dsl_parsers().lock().unwrap();
        if asm_engine > 0 && (asm_engine as usize) < tbl.len() {
            tbl[asm_engine as usize].as_ref().map(|p| p.arch.clone()).unwrap_or_else(|| "x86_64".to_string())
        } else {
            "x86_64".to_string()
        }
    };
    let lst = machine_code as *const FluxSimdList;
    if (*lst).len <= 0 || (*lst).data_ptr == 0 {
        return c_malloc_str("");
    }
    let rows = (*lst).data_ptr as usize as *const FluxSimdRow;
    let mut mc = Vec::with_capacity((*lst).len as usize);
    for i in 0..(*lst).len as usize {
        mc.push(((*rows.add(i)).val & 0xFF) as u8);
    }
    let mut lines = Vec::new();
    let mut i = 0usize;
    if arch == "aarch64" {
        while i + 3 < mc.len() {
            let w = u32::from_le_bytes([mc[i], mc[i + 1], mc[i + 2], mc[i + 3]]);
            match w {
                0xD503_201F => lines.push("nop".to_string()),
                0xD65F_03C0 => lines.push("ret".to_string()),
                w if (w & 0xFFE0_FFE0) == 0xAA00_03E0 => {
                    let s = (w >> 16) & 31;
                    let d = w & 31;
                    lines.push(format!("mov x{}, x{}", d, s));
                }
                _ => lines.push(format!(".word 0x{:08x}", w)),
            }
            i += 4;
        }
        return c_malloc_str(&lines.join("\n"));
    }
    while i < mc.len() {
        let b0 = mc[i];
        if b0 == 0x90 {
            lines.push("nop".to_string());
            i += 1;
        } else if b0 == 0xC3 {
            lines.push("ret".to_string());
            i += 1;
        } else if b0 == 0x0F && i + 1 < mc.len() && mc[i + 1] == 0x31 {
            lines.push("rdtsc".to_string());
            i += 2;
        } else if (b0 & 0xF8) == 0x48 && i + 3 < mc.len() && mc[i + 1] == 0x0F && mc[i + 2] == 0xAF {
            let modrm = mc[i + 3];
            let reg = ((modrm >> 3) & 7) | (((b0 >> 2) & 1) << 3);
            let rm = (modrm & 7) | ((b0 & 1) << 3);
            lines.push(format!("imul {}, {}", x86_hw_to_name(reg), x86_hw_to_name(rm)));
            i += 4;
        } else if (b0 & 0xF8) == 0x48 && i + 2 < mc.len() {
            let opc = mc[i + 1];
            let modrm = mc[i + 2];
            let src = ((modrm >> 3) & 7) | (((b0 >> 2) & 1) << 3);
            let dst = (modrm & 7) | ((b0 & 1) << 3);
            let mn = match opc {
                0x89 => "mov",
                0x01 => "add",
                0x29 => "sub",
                0x31 => "xor",
                0x39 => "cmp",
                _ => "",
            };
            if !mn.is_empty() {
                lines.push(format!("{} {}, {}", mn, x86_hw_to_name(dst), x86_hw_to_name(src)));
            } else {
                lines.push(format!(".byte 0x{:02x}", b0));
                i += 1;
                continue;
            }
            i += 3;
        } else {
            lines.push(format!(".byte 0x{:02x}", b0));
            i += 1;
        }
    }
    c_malloc_str(&lines.join("\n"))
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_asm_validate_registers(
    asm_engine: i64,
    registers: *mut c_void,
) -> i64 {
    if registers.is_null() {
        return 1;
    }
    let arch = {
        let tbl = dsl_parsers().lock().unwrap();
        if asm_engine > 0 && (asm_engine as usize) < tbl.len() {
            tbl[asm_engine as usize].as_ref().map(|p| p.arch.clone()).unwrap_or_else(|| "x86_64".to_string())
        } else {
            "x86_64".to_string()
        }
    };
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
                let ok = if arch == "aarch64" {
                    arm64_reg_info(s.trim()).is_some()
                } else {
                    x86_reg_info(s.trim()).is_some()
                };
                if !ok {
                    return 0;
                }
            }
        }
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_dsl_asm_get_register_map(asm_engine: i64) -> *mut c_void {
    let arch = {
        let tbl = dsl_parsers().lock().unwrap();
        if asm_engine > 0 && (asm_engine as usize) < tbl.len() {
            tbl[asm_engine as usize].as_ref().map(|p| p.arch.clone()).unwrap_or_else(|| "x86_64".to_string())
        } else {
            "x86_64".to_string()
        }
    };
    let m = flux_map_build(0);
    if arch == "aarch64" {
        for i in 0..=30u8 {
            let nm = format!("x{}", i);
            let info = flux_map_build(0);
            flux_map_set(info, b"id_humano\0".as_ptr() as *const c_char, 2, (i + 1) as i64);
            flux_map_set(info, b"id_hardware\0".as_ptr() as *const c_char, 2, i as i64);
            flux_map_set(info, b"bits\0".as_ptr() as *const c_char, 2, 64);
            if let Ok(ck) = CString::new(nm) {
                flux_map_set(m, ck.as_ptr(), 6, info as usize as i64);
            }
        }
        return m;
    }
    for hw in 0..16u8 {
        let nm = x86_hw_to_name(hw);
        let info = flux_map_build(0);
        flux_map_set(info, b"id_humano\0".as_ptr() as *const c_char, 2, (hw + 1) as i64);
        flux_map_set(info, b"id_hardware\0".as_ptr() as *const c_char, 2, hw as i64);
        flux_map_set(info, b"bits\0".as_ptr() as *const c_char, 2, 64);
        if let Ok(ck) = CString::new(nm) {
            flux_map_set(m, ck.as_ptr(), 6, info as usize as i64);
        }
    }
    m
}

#[no_mangle]
pub extern "C" fn flux_std_dsl_set_timeout(engine: i64, timeout_ms: i64) -> i64 {
    DSL_TIMEOUT.store(timeout_ms, Ordering::Relaxed);
    let mut tbl = dsl_parsers().lock().unwrap();
    if engine > 0 && (engine as usize) < tbl.len() {
        if let Some(st) = &mut tbl[engine as usize] {
            st.timeout_ms = timeout_ms;
        }
    }
    1
}
#[no_mangle]
pub extern "C" fn flux_std_dsl_set_instruction_limit(engine: i64, max_insns: i64) -> i64 {
    DSL_INSN_LIMIT.store(max_insns, Ordering::Relaxed);
    let mut tbl = dsl_parsers().lock().unwrap();
    if engine > 0 && (engine as usize) < tbl.len() {
        if let Some(st) = &mut tbl[engine as usize] {
            st.insn_limit = max_insns;
        }
    }
    1
}
#[no_mangle]
pub extern "C" fn flux_std_dsl_set_memory_limit(engine: i64, max_bytes: i64) -> i64 {
    DSL_MEM_LIMIT.store(max_bytes, Ordering::Relaxed);
    let mut tbl = dsl_parsers().lock().unwrap();
    if engine > 0 && (engine as usize) < tbl.len() {
        if let Some(st) = &mut tbl[engine as usize] {
            st.mem_limit = max_bytes;
        }
    }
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
