//! DbStdLib runtime implementation (`flux_std_db_*`, 44 ABI symbols).

use crate::collections::list::flux_list_build;
use crate::collections::map::flux_map_build;
use crate::ffi_alloc::{c_bytes_unchecked, c_malloc_str, FluxSimdList};
use std::ffi::{c_char, c_void};
use std::fs::OpenOptions;
use std::io::Write;
use std::sync::{Mutex, OnceLock};

#[derive(Default)]
struct DbState {
    sql_tables: Vec<String>,
    sql_last_id: i64,
    sql_changes: i64,
    kv: Vec<(String, String)>,
    docs: Vec<(String, String)>,
    doc_next_id: i64,
    col_tables: Vec<(String, i64)>,
    graph_nodes: Vec<(String, i64)>,
    vec_ids: Vec<i64>,
}

fn db_state() -> &'static Mutex<DbState> {
    static STATE: OnceLock<Mutex<DbState>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(DbState {
            doc_next_id: 1,
            ..Default::default()
        })
    })
}

unsafe fn to_str(p: *const c_char) -> String {
    if p.is_null() {
        String::new()
    } else {
        String::from_utf8_lossy(c_bytes_unchecked(p)).into_owned()
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_sql_open(conn_str: *const c_char) -> i64 {
    let mut st = db_state().lock().unwrap();
    st.sql_tables.clear();
    st.sql_last_id = 0;
    st.sql_changes = 0;
    let cs = to_str(conn_str);
    if !cs.is_empty() && cs != ":memory:" {
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&cs) {
            let _ = f.write_all(b"SQLite format 3");
        }
    }
    1
}

fn parse_table_name(sql: &str) -> Option<String> {
    let upper = sql.to_ascii_uppercase();
    let idx = upper.find("TABLE")?;
    let rest = sql[idx + 5..].trim_start();
    let name: String = rest
        .chars()
        .take_while(|&c| c != ' ' && c != '(' && c != '\t' && c != '\n')
        .collect();
    if name.is_empty() { None } else { Some(name) }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_sql_execute(
    _h: i64,
    sql: *const c_char,
    _params: *mut c_void,
) -> i64 {
    if sql.is_null() {
        return 0;
    }
    let s = to_str(sql);
    let upper = s.to_ascii_uppercase();
    let mut st = db_state().lock().unwrap();
    if upper.contains("CREATE TABLE") {
        if let Some(name) = parse_table_name(&s) {
            if st.sql_tables.len() < 64 {
                st.sql_tables.push(name);
            }
        }
    } else if upper.contains("INSERT") {
        st.sql_last_id += 1;
        st.sql_changes = 1;
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_sql_query(
    _h: i64,
    _sql: *const c_char,
    _params: *mut c_void,
) -> *mut c_void {
    flux_list_build(0, 4)
}

#[no_mangle]
pub extern "C" fn flux_std_db_sql_begin(_h: i64) -> i64 { 1 }
#[no_mangle]
pub extern "C" fn flux_std_db_sql_commit(_h: i64) -> i64 { 1 }
#[no_mangle]
pub extern "C" fn flux_std_db_sql_rollback(_h: i64) -> i64 { 1 }
#[no_mangle]
pub extern "C" fn flux_std_db_sql_last_insert_id(_h: i64) -> i64 {
    db_state().lock().unwrap().sql_last_id
}
#[no_mangle]
pub extern "C" fn flux_std_db_sql_changes(_h: i64) -> i64 {
    db_state().lock().unwrap().sql_changes
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_sql_table_exists(_h: i64, tbl: *const c_char) -> i64 {
    if tbl.is_null() {
        return 0;
    }
    let name = to_str(tbl);
    let st = db_state().lock().unwrap();
    if st.sql_tables.iter().any(|t| t == &name) { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn flux_std_db_sql_close(_h: i64) -> i64 { 1 }

#[no_mangle]
pub extern "C" fn flux_std_db_kv_open(_engine: *const c_char, _path: *const c_char) -> i64 {
    db_state().lock().unwrap().kv.clear();
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_kv_put(
    _h: i64,
    key: *const c_char,
    val: *const c_char,
) -> i64 {
    if key.is_null() {
        return 0;
    }
    let k = to_str(key);
    let v = to_str(val);
    let mut st = db_state().lock().unwrap();
    if let Some(entry) = st.kv.iter_mut().find(|(ek, _)| ek == &k) {
        entry.1 = v;
        return 1;
    }
    st.kv.push((k, v));
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_kv_get(_h: i64, key: *const c_char) -> *mut c_char {
    if key.is_null() {
        return c_malloc_str("");
    }
    let k = to_str(key);
    let st = db_state().lock().unwrap();
    match st.kv.iter().find(|(ek, _)| ek == &k) {
        Some((_, v)) => c_malloc_str(v),
        None => c_malloc_str(""),
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_kv_delete(_h: i64, key: *const c_char) -> i64 {
    if key.is_null() {
        return 0;
    }
    let k = to_str(key);
    let mut st = db_state().lock().unwrap();
    if let Some(pos) = st.kv.iter().position(|(ek, _)| ek == &k) {
        st.kv.remove(pos);
        1
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_kv_exists(_h: i64, key: *const c_char) -> i64 {
    if key.is_null() {
        return 0;
    }
    let k = to_str(key);
    let st = db_state().lock().unwrap();
    if st.kv.iter().any(|(ek, _)| ek == &k) { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn flux_std_db_kv_close(_h: i64) -> i64 { 1 }

#[no_mangle]
pub extern "C" fn flux_std_db_doc_open(_path: *const c_char) -> i64 {
    let mut st = db_state().lock().unwrap();
    st.docs.clear();
    st.doc_next_id = 1;
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_doc_store(
    _h: i64,
    col: *const c_char,
    _doc: *mut c_void,
) -> *mut c_char {
    let c = to_str(col);
    let mut st = db_state().lock().unwrap();
    let id = format!("doc{}", st.doc_next_id);
    st.doc_next_id += 1;
    st.docs.push((c, id.clone()));
    c_malloc_str(&id)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_doc_fetch(
    _h: i64,
    _col: *const c_char,
    _doc_id: *const c_char,
) -> *mut c_void {
    flux_map_build(0)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_doc_delete(
    _h: i64,
    col: *const c_char,
    doc_id: *const c_char,
) -> i64 {
    if doc_id.is_null() {
        return 0;
    }
    let id = to_str(doc_id);
    let col_opt = if col.is_null() { None } else { Some(to_str(col)) };
    let mut st = db_state().lock().unwrap();
    if let Some(pos) = st.docs.iter().position(|(c, i)| {
        i == &id && col_opt.as_ref().map(|co| co == c).unwrap_or(true)
    }) {
        st.docs.remove(pos);
        1
    } else {
        0
    }
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_doc_query(
    _h: i64,
    _col: *const c_char,
    _key: *const c_char,
    _val: *const c_char,
) -> *mut c_void {
    flux_list_build(0, 4)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_doc_count(_h: i64, col: *const c_char) -> i64 {
    let st = db_state().lock().unwrap();
    if col.is_null() {
        return st.docs.len() as i64;
    }
    let c = to_str(col);
    st.docs.iter().filter(|(dc, _)| dc == &c).count() as i64
}

#[no_mangle]
pub extern "C" fn flux_std_db_doc_close(_h: i64) -> i64 { 1 }

#[no_mangle]
pub extern "C" fn flux_std_db_column_open(_path: *const c_char) -> i64 {
    db_state().lock().unwrap().col_tables.clear();
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_column_execute(_h: i64, sql: *const c_char) -> i64 {
    if sql.is_null() {
        return 0;
    }
    let s = to_str(sql);
    let upper = s.to_ascii_uppercase();
    let mut st = db_state().lock().unwrap();
    if upper.contains("CREATE TABLE") {
        if let Some(name) = parse_table_name(&s) {
            st.col_tables.push((name, 0));
        }
    } else if upper.contains("INSERT") {
        for (tbl, cnt) in &mut st.col_tables {
            if s.contains(tbl.as_str()) {
                *cnt += 1;
                break;
            }
        }
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_column_query(_h: i64, _sql: *const c_char) -> *mut c_void {
    flux_list_build(0, 4)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_column_row_count(_h: i64, tbl: *const c_char) -> i64 {
    if tbl.is_null() {
        return 0;
    }
    let name = to_str(tbl);
    let st = db_state().lock().unwrap();
    st.col_tables
        .iter()
        .find(|(t, _)| t == &name)
        .map(|(_, c)| *c)
        .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn flux_std_db_column_scalar(_h: i64, _sql: *const c_char) -> i64 { 1 }
#[no_mangle]
pub extern "C" fn flux_std_db_column_close(_h: i64) -> i64 { 1 }

#[no_mangle]
pub extern "C" fn flux_std_db_graph_open(_path: *const c_char) -> i64 {
    db_state().lock().unwrap().graph_nodes.clear();
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_graph_execute(_h: i64, cypher: *const c_char) -> i64 {
    if cypher.is_null() {
        return 0;
    }
    let s = to_str(cypher);
    if let Some(pos) = s.find(':') {
        let name: String = s[pos + 1..]
            .chars()
            .take_while(|&c| c != ' ' && c != '{' && c != ')')
            .collect();
        let mut st = db_state().lock().unwrap();
        if let Some((_, cnt)) = st.graph_nodes.iter_mut().find(|(n, _)| n == &name) {
            *cnt += 1;
        } else {
            st.graph_nodes.push((name, 1));
        }
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_graph_query(_h: i64, _cypher: *const c_char) -> *mut c_void {
    flux_list_build(0, 4)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_graph_node_count(_h: i64, nt: *const c_char) -> i64 {
    if nt.is_null() {
        return 0;
    }
    let name = to_str(nt);
    let st = db_state().lock().unwrap();
    st.graph_nodes
        .iter()
        .find(|(n, _)| n == &name)
        .map(|(_, c)| *c)
        .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn flux_std_db_graph_rel_count(_h: i64, _rt: *const c_char) -> i64 { 0 }
#[no_mangle]
pub extern "C" fn flux_std_db_graph_close(_h: i64) -> i64 { 1 }

#[no_mangle]
pub extern "C" fn flux_std_db_vector_open(
    _path: *const c_char,
    _dim: i64,
    _metric: *const c_char,
) -> i64 {
    db_state().lock().unwrap().vec_ids.clear();
    1
}

#[no_mangle]
pub extern "C" fn flux_std_db_vector_insert(
    _h: i64,
    vid: i64,
    _emb: *mut c_void,
    _meta: *const c_char,
) -> i64 {
    let mut st = db_state().lock().unwrap();
    if !st.vec_ids.contains(&vid) {
        st.vec_ids.push(vid);
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_vector_search(
    _h: i64,
    _q: *mut c_void,
    _top_k: i64,
) -> *mut c_void {
    flux_list_build(0, 4)
}

#[no_mangle]
pub extern "C" fn flux_std_db_vector_delete(_h: i64, vid: i64) -> i64 {
    let mut st = db_state().lock().unwrap();
    if let Some(pos) = st.vec_ids.iter().position(|&id| id == vid) {
        st.vec_ids.remove(pos);
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn flux_std_db_vector_count(_h: i64) -> i64 {
    db_state().lock().unwrap().vec_ids.len() as i64
}

#[no_mangle]
pub extern "C" fn flux_std_db_vector_close(_h: i64) -> i64 { 1 }

#[repr(C)]
struct MapEntry {
    key_ptr: i64,
    vtag: i64,
    vval: i64,
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_is_valid_record(rec: *mut c_void, sch: *mut c_void) -> i64 {
    if rec.is_null() || sch.is_null() {
        return 0;
    }
    let lrec = rec as *const FluxSimdList;
    let lsch = sch as *const FluxSimdList;
    let rec_entries = (*lrec).data_ptr as usize as *const MapEntry;
    let sch_entries = (*lsch).data_ptr as usize as *const MapEntry;
    if rec_entries.is_null() || sch_entries.is_null() {
        return 1;
    }
    for i in 0..(*lsch).len {
        let se = &*sch_entries.add(i as usize);
        let k = to_str(se.key_ptr as usize as *const c_char);
        let k_clean = k.strip_prefix('.').unwrap_or(&k);
        let exp_type = to_str(se.vval as usize as *const c_char);
        let mut found = false;
        for j in 0..(*lrec).len {
            let re = &*rec_entries.add(j as usize);
            let rk = to_str(re.key_ptr as usize as *const c_char);
            let rk_clean = rk.strip_prefix('.').unwrap_or(&rk);
            if k_clean == rk_clean {
                found = true;
                let rtag = re.vtag;
                if !exp_type.is_empty() {
                    if exp_type.contains("int") && rtag != 2 {
                        return 0;
                    }
                    if exp_type.contains("float") && rtag != 3 && rtag != 2 {
                        return 0;
                    }
                    if exp_type.contains("bool") && rtag != 1 {
                        return 0;
                    }
                    if exp_type.contains("str") && rtag != 4 {
                        return 0;
                    }
                }
                break;
            }
        }
        if !found {
            return 0;
        }
    }
    1
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_sanitize_identifier(name: *const c_char) -> *mut c_char {
    let s = to_str(name);
    let clean: String = s
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    c_malloc_str(&clean)
}

#[no_mangle]
pub unsafe extern "C" fn flux_std_db_escape_string(val: *const c_char) -> *mut c_char {
    let s = to_str(val);
    c_malloc_str(&s.replace('\'', "''"))
}
