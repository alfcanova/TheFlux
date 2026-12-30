// Auto-generated table declarations & entries matching fvm_intrinsics.c
extern "C" {
    fn flux_collection_clear_all(a0: *mut c_void) -> *mut c_void;
    fn flux_collection_contains(a0: *mut c_void, a1: i64) -> i64;
    fn flux_collection_is_empty(a0: *mut c_void) -> i64;
    fn flux_low_buf_cap(a0: i64) -> i64;
    fn flux_low_buf_free(a0: i64) -> i64;
    fn flux_low_buf_from_hex(a0: *mut c_void) -> i64;
    fn flux_low_buf_len(a0: i64) -> i64;
    fn flux_low_buf_new(a0: i64) -> i64;
    fn flux_low_buf_read(a0: i64, a1: i64, a2: i64) -> i64;
    fn flux_low_buf_to_hex(a0: i64) -> *mut c_void;
    fn flux_low_buf_write(a0: i64, a1: i64, a2: i64) -> i64;
    fn flux_low_dylib_close(a0: i64) -> i64;
    fn flux_low_dylib_last_error() -> *mut c_void;
    fn flux_low_dylib_open(a0: *mut c_void) -> i64;
    fn flux_low_dylib_symbol(a0: i64, a1: *mut c_void) -> i64;
    fn flux_low_is_little_endian() -> i64;
    fn flux_low_mem_alloc(a0: i64) -> i64;
    fn flux_low_mem_cmp(a0: i64, a1: i64, a2: i64, a3: i64, a4: i64) -> i64;
    fn flux_low_mem_copy(a0: i64, a1: i64, a2: i64, a3: i64, a4: i64) -> i64;
    fn flux_low_mem_dump(a0: i64, a1: i64, a2: i64) -> *mut c_void;
    fn flux_low_mem_free(a0: i64) -> i64;
    fn flux_low_mem_peek(a0: i64, a1: i64, a2: i64) -> i64;
    fn flux_low_mem_poke(a0: i64, a1: i64, a2: i64, a3: i64) -> i64;
    fn flux_low_mem_ptr(a0: i64) -> i64;
    fn flux_low_mem_set(a0: i64, a1: i64, a2: i64, a3: i64) -> i64;
    fn flux_low_raw_alloc(a0: i64) -> i64;
    fn flux_low_raw_alloc_zeroed(a0: i64) -> i64;
    fn flux_low_raw_alloc_aligned(a0: i64, a1: i64) -> i64;
    fn flux_low_raw_realloc(a0: i64, a1: i64) -> i64;
    fn flux_low_raw_free(a0: i64) -> i64;
    fn flux_low_raw_load_u8(a0: i64) -> i64;
    fn flux_low_raw_load_i8(a0: i64) -> i64;
    fn flux_low_raw_load_u16(a0: i64) -> i64;
    fn flux_low_raw_load_i16(a0: i64) -> i64;
    fn flux_low_raw_load_u32(a0: i64) -> i64;
    fn flux_low_raw_load_i32(a0: i64) -> i64;
    fn flux_low_raw_load_u64(a0: i64) -> i64;
    fn flux_low_raw_load_i64(a0: i64) -> i64;
    fn flux_low_raw_load_f32(a0: i64) -> f64;
    fn flux_low_raw_load_f64(a0: i64) -> f64;
    fn flux_low_raw_store_u8(a0: i64, a1: i64) -> i64;
    fn flux_low_raw_store_i8(a0: i64, a1: i64) -> i64;
    fn flux_low_raw_store_u16(a0: i64, a1: i64) -> i64;
    fn flux_low_raw_store_i16(a0: i64, a1: i64) -> i64;
    fn flux_low_raw_store_u32(a0: i64, a1: i64) -> i64;
    fn flux_low_raw_store_i32(a0: i64, a1: i64) -> i64;
    fn flux_low_raw_store_u64(a0: i64, a1: i64) -> i64;
    fn flux_low_raw_store_i64(a0: i64, a1: i64) -> i64;
    fn flux_low_raw_store_f32(a0: i64, a1: f64) -> i64;
    fn flux_low_raw_store_f64(a0: i64, a1: f64) -> i64;
    fn flux_low_raw_memcpy(a0: i64, a1: i64, a2: i64) -> i64;
    fn flux_low_raw_memmove(a0: i64, a1: i64, a2: i64) -> i64;
    fn flux_low_raw_memset(a0: i64, a1: i64, a2: i64) -> i64;
    fn flux_low_raw_memcmp(a0: i64, a1: i64, a2: i64) -> i64;
    fn flux_low_raw_read_cstr(a0: i64) -> *mut c_void;
    fn flux_low_raw_alloc_cstr(a0: *mut c_void) -> i64;
    fn flux_low_raw_str_ptr(a0: *mut c_void) -> i64;
    fn flux_low_raw_call0(a0: i64) -> i64;
    fn flux_low_raw_call1(a0: i64, a1: i64) -> i64;
    fn flux_low_raw_call2(a0: i64, a1: i64, a2: i64) -> i64;
    fn flux_low_raw_call3(a0: i64, a1: i64, a2: i64, a3: i64) -> i64;
    fn flux_low_raw_call4(a0: i64, a1: i64, a2: i64, a3: i64, a4: i64) -> i64;
    fn flux_low_raw_call5(a0: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64) -> i64;
    fn flux_low_raw_call6(a0: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64;
    fn flux_low_atomic_load_i32(a0: i64) -> i64;
    fn flux_low_atomic_load_i64(a0: i64) -> i64;
    fn flux_low_atomic_store_i32(a0: i64, a1: i64) -> i64;
    fn flux_low_atomic_store_i64(a0: i64, a1: i64) -> i64;
    fn flux_low_atomic_fetch_add_i32(a0: i64, a1: i64) -> i64;
    fn flux_low_atomic_fetch_add_i64(a0: i64, a1: i64) -> i64;
    fn flux_low_atomic_fetch_sub_i32(a0: i64, a1: i64) -> i64;
    fn flux_low_atomic_fetch_sub_i64(a0: i64, a1: i64) -> i64;
    fn flux_low_atomic_cas_i32(a0: i64, a1: i64, a2: i64) -> i64;
    fn flux_low_atomic_cas_i64(a0: i64, a1: i64, a2: i64) -> i64;
    fn flux_low_atomic_xchg_i32(a0: i64, a1: i64) -> i64;
    fn flux_low_atomic_xchg_i64(a0: i64, a1: i64) -> i64;
    fn flux_low_atomic_fence_seq_cst() -> i64;
    fn flux_low_atomic_fence_acq_rel() -> i64;
    fn flux_low_tls_buffer_ptr(a0: i64, a1: i64) -> i64;
    fn flux_low_tls_get_i64(a0: i64) -> i64;
    fn flux_low_tls_set_i64(a0: i64, a1: i64) -> i64;
    fn flux_low_cpu_cpuid(a0: i64, a1: i64, a2: i64) -> i64;
    fn flux_low_cpu_cpuid_reg(a0: i64, a1: i64, a2: i64) -> i64;
    fn flux_low_cpu_xgetbv(a0: i64) -> i64;
    fn flux_low_cpu_rdtsc() -> i64;
    fn flux_low_cpu_pause() -> i64;
    fn flux_low_cpu_arm64_midr() -> i64;
    fn flux_low_cpu_arm64_cntfrq() -> i64;
    fn flux_low_cpu_riscv_rdtime() -> i64;
    fn flux_low_cpu_auxval(a0: i64) -> i64;
    fn flux_low_cpu_fma_f64(a0: f64, a1: f64, a2: f64) -> f64;
    fn flux_low_cpu_sqrt_f64(a0: f64) -> f64;
    fn flux_low_cpu_target_os() -> *mut c_void;
    fn flux_low_cpu_target_arch() -> *mut c_void;
    fn flux_low_extern_resolve(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_low_extern_invoke_tagged(a0: *mut c_void, a1: *mut c_void, a2: *mut c_void, a3: *mut c_void) -> *mut c_void;
    fn flux_set_difference(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_set_exclude(a0: *mut c_void, a1: i64) -> *mut c_void;
    fn flux_set_include(a0: *mut c_void, a1: i64) -> *mut c_void;
    fn flux_set_intersect(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_set_is_disjoint(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_set_is_subset(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_set_is_superset(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_set_symmetric_difference(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_set_union(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_archive_create_7z(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_archive_detect_format(a0: *mut c_void) -> *mut c_void;
    fn flux_std_archive_extract_7z(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_archive_extract_file(a0: *mut c_void, a1: *mut c_void, a2: *mut c_void) -> i64;
    fn flux_std_archive_extract_rar(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_archive_extract_tar(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_archive_extract_tar_bz2(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_archive_extract_tar_gz(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_archive_extract_tar_xz(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_archive_extract_tar_zst(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_archive_is_archive(a0: *mut c_void) -> i64;
    fn flux_std_archive_list_files_simple(a0: *mut c_void) -> *mut c_void;
    fn flux_std_archive_tar(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_archive_tar_bz2(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_archive_tar_gz(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_archive_tar_xz(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_archive_tar_zst(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_archive_unzip(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_archive_zip(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_channel_capacity(a0: i64) -> i64;
    fn flux_std_channel_close(a0: i64) -> i64;
    fn flux_std_channel_create(a0: i64) -> *mut c_void;
    fn flux_std_channel_is_closed(a0: i64) -> i64;
    fn flux_std_channel_is_empty(a0: i64) -> i64;
    fn flux_std_channel_length(a0: i64) -> i64;
    fn flux_std_channel_recv(a0: i64) -> *mut c_void;
    fn flux_std_channel_send(a0: i64, a1: *mut c_void) -> i64;
    fn flux_std_channel_try_recv(a0: i64) -> *mut c_void;
    fn flux_std_channel_try_send(a0: i64, a1: *mut c_void) -> i64;
    fn flux_std_compress_bzip2(a0: *mut c_void) -> *mut c_void;
    fn flux_std_compress_bzip2_level(a0: *mut c_void, a1: i64) -> *mut c_void;
    fn flux_std_compress_deflate(a0: *mut c_void) -> *mut c_void;
    fn flux_std_compress_deflate_level(a0: *mut c_void, a1: i64) -> *mut c_void;
    fn flux_std_compress_detect_format(a0: *mut c_void) -> *mut c_void;
    fn flux_std_compress_estimate_decompressed_size(a0: *mut c_void) -> i64;
    fn flux_std_compress_gzip(a0: *mut c_void) -> *mut c_void;
    fn flux_std_compress_gzip_crc32(a0: *mut c_void) -> i64;
    fn flux_std_compress_gzip_level(a0: *mut c_void, a1: i64) -> *mut c_void;
    fn flux_std_compress_gzip_timestamp(a0: *mut c_void) -> i64;
    fn flux_std_compress_is_bzip2(a0: *mut c_void) -> i64;
    fn flux_std_compress_is_deflate(a0: *mut c_void) -> i64;
    fn flux_std_compress_is_effective(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_compress_is_format_supported(a0: *mut c_void) -> i64;
    fn flux_std_compress_is_gzip(a0: *mut c_void) -> i64;
    fn flux_std_compress_is_lzma(a0: *mut c_void) -> i64;
    fn flux_std_compress_is_xz(a0: *mut c_void) -> i64;
    fn flux_std_compress_is_zlib(a0: *mut c_void) -> i64;
    fn flux_std_compress_is_zstd(a0: *mut c_void) -> i64;
    fn flux_std_compress_lzma(a0: *mut c_void) -> *mut c_void;
    fn flux_std_compress_lzma2(a0: *mut c_void) -> *mut c_void;
    fn flux_std_compress_lzma2_level(a0: *mut c_void, a1: i64) -> *mut c_void;
    fn flux_std_compress_lzma_level(a0: *mut c_void, a1: i64) -> *mut c_void;
    fn flux_std_compress_stats(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_compress_xz(a0: *mut c_void) -> *mut c_void;
    fn flux_std_compress_xz_level(a0: *mut c_void, a1: i64) -> *mut c_void;
    fn flux_std_compress_zlib(a0: *mut c_void) -> *mut c_void;
    fn flux_std_compress_zlib_adler32(a0: *mut c_void) -> i64;
    fn flux_std_compress_zlib_level(a0: *mut c_void, a1: i64) -> *mut c_void;
    fn flux_std_compress_zstd(a0: *mut c_void) -> *mut c_void;
    fn flux_std_compress_zstd_frame_size(a0: *mut c_void) -> i64;
    fn flux_std_compress_zstd_level(a0: *mut c_void, a1: i64) -> *mut c_void;
    fn flux_std_db_column_close(a0: i64) -> i64;
    fn flux_std_db_column_execute(a0: i64, a1: *mut c_void) -> i64;
    fn flux_std_db_column_open(a0: *mut c_void) -> i64;
    fn flux_std_db_column_query(a0: i64, a1: *mut c_void) -> *mut c_void;
    fn flux_std_db_column_row_count(a0: i64, a1: *mut c_void) -> i64;
    fn flux_std_db_column_scalar(a0: i64, a1: *mut c_void) -> i64;
    fn flux_std_db_doc_close(a0: i64) -> i64;
    fn flux_std_db_doc_count(a0: i64, a1: *mut c_void) -> i64;
    fn flux_std_db_doc_delete(a0: i64, a1: *mut c_void, a2: *mut c_void) -> i64;
    fn flux_std_db_doc_fetch(a0: i64, a1: *mut c_void, a2: *mut c_void) -> *mut c_void;
    fn flux_std_db_doc_open(a0: *mut c_void) -> i64;
    fn flux_std_db_doc_query(a0: i64, a1: *mut c_void, a2: *mut c_void, a3: *mut c_void) -> *mut c_void;
    fn flux_std_db_doc_store(a0: i64, a1: *mut c_void, a2: *mut c_void) -> *mut c_void;
    fn flux_std_db_escape_string(a0: *mut c_void) -> *mut c_void;
    fn flux_std_db_graph_close(a0: i64) -> i64;
    fn flux_std_db_graph_execute(a0: i64, a1: *mut c_void) -> i64;
    fn flux_std_db_graph_node_count(a0: i64, a1: *mut c_void) -> i64;
    fn flux_std_db_graph_open(a0: *mut c_void) -> i64;
    fn flux_std_db_graph_query(a0: i64, a1: *mut c_void) -> *mut c_void;
    fn flux_std_db_graph_rel_count(a0: i64, a1: *mut c_void) -> i64;
    fn flux_std_db_is_valid_record(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_db_kv_close(a0: i64) -> i64;
    fn flux_std_db_kv_delete(a0: i64, a1: *mut c_void) -> i64;
    fn flux_std_db_kv_exists(a0: i64, a1: *mut c_void) -> i64;
    fn flux_std_db_kv_get(a0: i64, a1: *mut c_void) -> *mut c_void;
    fn flux_std_db_kv_open(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_db_kv_put(a0: i64, a1: *mut c_void, a2: *mut c_void) -> i64;
    fn flux_std_db_sanitize_identifier(a0: *mut c_void) -> *mut c_void;
    fn flux_std_db_sql_begin(a0: i64) -> i64;
    fn flux_std_db_sql_changes(a0: i64) -> i64;
    fn flux_std_db_sql_close(a0: i64) -> i64;
    fn flux_std_db_sql_commit(a0: i64) -> i64;
    fn flux_std_db_sql_execute(a0: i64, a1: *mut c_void, a2: *mut c_void) -> i64;
    fn flux_std_db_sql_last_insert_id(a0: i64) -> i64;
    fn flux_std_db_sql_open(a0: *mut c_void) -> i64;
    fn flux_std_db_sql_query(a0: i64, a1: *mut c_void, a2: *mut c_void) -> *mut c_void;
    fn flux_std_db_sql_rollback(a0: i64) -> i64;
    fn flux_std_db_sql_table_exists(a0: i64, a1: *mut c_void) -> i64;
    fn flux_std_db_vector_close(a0: i64) -> i64;
    fn flux_std_db_vector_count(a0: i64) -> i64;
    fn flux_std_db_vector_delete(a0: i64, a1: i64) -> i64;
    fn flux_std_db_vector_insert(a0: i64, a1: i64, a2: *mut c_void, a3: *mut c_void) -> i64;
    fn flux_std_db_vector_open(a0: *mut c_void, a1: i64, a2: *mut c_void) -> i64;
    fn flux_std_db_vector_search(a0: i64, a1: *mut c_void, a2: i64) -> *mut c_void;
    fn flux_std_decompress_auto(a0: *mut c_void) -> *mut c_void;
    fn flux_std_decompress_bzip2(a0: *mut c_void) -> *mut c_void;
    fn flux_std_decompress_bzip2_safe(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_decompress_deflate(a0: *mut c_void) -> *mut c_void;
    fn flux_std_decompress_deflate_safe(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_decompress_gzip(a0: *mut c_void) -> *mut c_void;
    fn flux_std_decompress_gzip_safe(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_decompress_lzma(a0: *mut c_void) -> *mut c_void;
    fn flux_std_decompress_lzma2(a0: *mut c_void) -> *mut c_void;
    fn flux_std_decompress_lzma2_safe(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_decompress_lzma_safe(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_decompress_xz(a0: *mut c_void) -> *mut c_void;
    fn flux_std_decompress_xz_safe(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_decompress_zlib(a0: *mut c_void) -> *mut c_void;
    fn flux_std_decompress_zlib_safe(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_decompress_zstd(a0: *mut c_void) -> *mut c_void;
    fn flux_std_decompress_zstd_safe(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_dsl_asm_assemble(a0: i64, a1: *mut c_void) -> *mut c_void;
    fn flux_std_dsl_asm_disassemble(a0: i64, a1: *mut c_void) -> *mut c_void;
    fn flux_std_dsl_asm_get_register_map(a0: i64) -> *mut c_void;
    fn flux_std_dsl_asm_validate_registers(a0: i64, a1: *mut c_void) -> i64;
    fn flux_std_dsl_compile(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_dsl_create_lexer(a0: *mut c_void) -> i64;
    fn flux_std_dsl_create_parser(a0: i64, a1: *mut c_void) -> i64;
    fn flux_std_dsl_dump_ast(a0: *mut c_void) -> *mut c_void;
    fn flux_std_dsl_execute_inline(a0: i64, a1: *mut c_void, a2: *mut c_void) -> *mut c_void;
    fn flux_std_dsl_find_ast_nodes(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_dsl_format_errors(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_dsl_generate_ast(a0: i64, a1: *mut c_void) -> *mut c_void;
    fn flux_std_dsl_get_asm_engine(a0: *mut c_void) -> i64;
    fn flux_std_dsl_get_errors(a0: i64, a1: *mut c_void) -> *mut c_void;
    fn flux_std_dsl_get_lexer_tokens(a0: i64) -> *mut c_void;
    fn flux_std_dsl_is_valid_syntax(a0: i64, a1: *mut c_void) -> i64;
    fn flux_std_dsl_set_instruction_limit(a0: i64, a1: i64) -> i64;
    fn flux_std_dsl_set_memory_limit(a0: i64, a1: i64) -> i64;
    fn flux_std_dsl_set_timeout(a0: i64, a1: i64) -> i64;
    fn flux_std_dsl_tokenize(a0: i64, a1: *mut c_void) -> *mut c_void;
    fn flux_std_dsl_transform_ast(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_file_crc32(a0: *mut c_void) -> i64;
    fn flux_std_file_detect_type(a0: *mut c_void) -> *mut c_void;
    fn flux_std_file_hmac_md5(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_file_hmac_sha256(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_file_is_binary(a0: *mut c_void) -> i64;
    fn flux_std_file_magic_bytes(a0: *mut c_void, a1: i64) -> *mut c_void;
    fn flux_std_file_md5(a0: *mut c_void) -> *mut c_void;
    fn flux_std_file_sha1(a0: *mut c_void) -> *mut c_void;
    fn flux_std_file_sha256(a0: *mut c_void) -> *mut c_void;
    fn flux_std_format_duration_ns(a0: i64) -> *mut c_void;
    fn flux_std_get_current_time_ns_string() -> *mut c_void;
    fn flux_std_gfx_clear(a0: i64, a1: i64, a2: i64, a3: i64) -> i64;
    fn flux_std_gfx_draw_circle(a0: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64;
    fn flux_std_gfx_draw_line(a0: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64) -> i64;
    fn flux_std_gfx_draw_rect(a0: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64) -> i64;
    fn flux_std_gfx_draw_text(a0: i64, a1: i64, a2: i64, a3: *mut c_void, a4: i64, a5: i64, a6: i64) -> i64;
    fn flux_std_gfx_event_key() -> i64;
    fn flux_std_gfx_event_poll(a0: i64) -> i64;
    fn flux_std_gfx_event_x() -> i64;
    fn flux_std_gfx_event_y() -> i64;
    fn flux_std_gfx_export_html(a0: i64, a1: *mut c_void) -> i64;
    fn flux_std_gfx_fill_circle(a0: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64) -> i64;
    fn flux_std_gfx_fill_rect(a0: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64) -> i64;
    fn flux_std_gfx_window_close(a0: i64) -> i64;
    fn flux_std_gfx_window_closed(a0: i64) -> i64;
    fn flux_std_gfx_window_create(a0: i64, a1: i64, a2: *mut c_void) -> i64;
    fn flux_std_gfx_window_flush(a0: i64) -> i64;
    fn flux_std_gfx_window_height(a0: i64) -> i64;
    fn flux_std_gfx_window_wait(a0: i64, a1: i64) -> i64;
    fn flux_std_gfx_window_width(a0: i64) -> i64;
    fn flux_std_hw_cpu_info() -> *mut c_void;
    fn flux_std_hw_cpu_isa() -> *mut c_void;
    fn flux_std_hw_disks() -> *mut c_void;
    fn flux_std_hw_gpu_devices() -> *mut c_void;
    fn flux_std_hw_mem_info() -> *mut c_void;
    fn flux_std_hw_net_adapters() -> *mut c_void;
    fn flux_std_hw_opt_flags(a0: *mut c_void) -> *mut c_void;
    fn flux_std_hw_os_info() -> *mut c_void;
    fn flux_std_hw_usb_devices() -> *mut c_void;
    fn flux_std_io_append_file(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_io_append_lines(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_io_copy_file(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_io_create_dir(a0: *mut c_void) -> i64;
    fn flux_std_io_file_size(a0: *mut c_void) -> i64;
    fn flux_std_io_move_file(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_io_path_extension(a0: *mut c_void) -> *mut c_void;
    fn flux_std_io_read_base64_file(a0: *mut c_void) -> *mut c_void;
    fn flux_std_io_read_binary_file(a0: *mut c_void) -> *mut c_void;
    fn flux_std_io_read_lines_simple(a0: *mut c_void) -> *mut c_void;
    fn flux_std_io_remove_dir(a0: *mut c_void) -> i64;
    fn flux_std_io_write_base64_file(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_io_write_binary_file(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_io_write_lines(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_net_http_delete(a0: *mut c_void) -> i64;
    fn flux_std_net_http_get(a0: *mut c_void) -> *mut c_void;
    fn flux_std_net_http_get_status(a0: *mut c_void) -> i64;
    fn flux_std_net_http_post(a0: *mut c_void, a1: *mut c_void, a2: *mut c_void) -> *mut c_void;
    fn flux_std_net_http_put(a0: *mut c_void, a1: *mut c_void, a2: *mut c_void) -> *mut c_void;
    fn flux_std_net_http_status_text(a0: i64) -> *mut c_void;
    fn flux_std_net_ip_is_loopback(a0: *mut c_void) -> i64;
    fn flux_std_net_ip_is_private(a0: *mut c_void) -> i64;
    fn flux_std_net_ip_is_v4(a0: *mut c_void) -> i64;
    fn flux_std_net_ip_is_v6(a0: *mut c_void) -> i64;
    fn flux_std_net_ip_is_valid(a0: *mut c_void) -> i64;
    fn flux_std_net_local_ip() -> *mut c_void;
    fn flux_std_net_ping(a0: *mut c_void) -> i64;
    fn flux_std_net_port_is_available(a0: i64) -> i64;
    fn flux_std_net_resolve_host(a0: *mut c_void) -> *mut c_void;
    fn flux_std_net_resolve_ip(a0: *mut c_void) -> *mut c_void;
    fn flux_std_net_tcp_ping(a0: *mut c_void, a1: i64, a2: i64) -> i64;
    fn flux_std_net_url_decode(a0: *mut c_void) -> *mut c_void;
    fn flux_std_net_url_encode(a0: *mut c_void) -> *mut c_void;
    fn flux_std_net_url_get_fragment(a0: *mut c_void) -> *mut c_void;
    fn flux_std_net_url_get_host(a0: *mut c_void) -> *mut c_void;
    fn flux_std_net_url_get_path(a0: *mut c_void) -> *mut c_void;
    fn flux_std_net_url_get_port(a0: *mut c_void) -> i64;
    fn flux_std_net_url_get_query(a0: *mut c_void) -> *mut c_void;
    fn flux_std_net_url_get_scheme(a0: *mut c_void) -> *mut c_void;
    fn flux_std_net_url_is_valid(a0: *mut c_void) -> i64;
    fn flux_std_net_url_join(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_os_arch() -> *mut c_void;
    fn flux_std_os_chdir(a0: *mut c_void) -> i64;
    fn flux_std_os_cpu_count() -> i64;
    fn flux_std_os_cwd() -> *mut c_void;
    fn flux_std_os_dir_separator() -> *mut c_void;
    fn flux_std_os_family() -> *mut c_void;
    fn flux_std_os_get_env(a0: *mut c_void) -> *mut c_void;
    fn flux_std_os_get_env_or_default(a0: *mut c_void, a1: *mut c_void) -> *mut c_void;
    fn flux_std_os_get_parent_pid() -> i64;
    fn flux_std_os_get_pid() -> i64;
    fn flux_std_os_has_env(a0: *mut c_void) -> i64;
    fn flux_std_os_home_dir() -> *mut c_void;
    fn flux_std_os_hostname() -> *mut c_void;
    fn flux_std_os_line_separator() -> *mut c_void;
    fn flux_std_os_list_env_simple() -> *mut c_void;
    fn flux_std_os_memory_free() -> i64;
    fn flux_std_os_memory_total() -> i64;
    fn flux_std_os_path_separator() -> *mut c_void;
    fn flux_std_os_platform() -> *mut c_void;
    fn flux_std_os_set_env(a0: *mut c_void, a1: *mut c_void) -> i64;
    fn flux_std_os_sleep(a0: i64) -> i64;
    fn flux_std_os_temp_dir() -> *mut c_void;
    fn flux_std_os_unset_env(a0: *mut c_void) -> i64;
    fn flux_std_os_uptime() -> i64;
    fn flux_std_os_user_name() -> *mut c_void;
    fn flux_std_simd_dot_product(a0: *mut c_void, a1: *mut c_void, a2: i64) -> f64;
    fn flux_std_simd_matrix_mul_2d(a0: *mut c_void, a1: *mut c_void, a2: i64) -> *mut c_void;
    fn flux_std_simd_select(a0: *mut c_void, a1: *mut c_void, a2: *mut c_void, a3: i64) -> *mut c_void;
    fn flux_std_simd_vector_binop(a0: *mut c_void, a1: *mut c_void, a2: i64, a3: i64) -> *mut c_void;
    fn flux_std_simd_vector_clamp(a0: *mut c_void, a1: f64, a2: f64, a3: i64) -> *mut c_void;
    fn flux_std_simd_vector_sum(a0: *mut c_void, a1: i64) -> f64;
    fn flux_std_thread_atomic_add(a0: i64, a1: i64) -> i64;
    fn flux_std_thread_atomic_cas(a0: i64, a1: i64, a2: i64) -> i64;
    fn flux_std_thread_atomic_create(a0: i64) -> i64;
    fn flux_std_thread_atomic_destroy(a0: i64) -> i64;
    fn flux_std_thread_atomic_get(a0: i64) -> i64;
    fn flux_std_thread_atomic_set(a0: i64, a1: i64) -> i64;
    fn flux_std_thread_current_id() -> i64;
    fn flux_std_thread_detach(a0: i64) -> i64;
    fn flux_std_thread_hardware_concurrency() -> i64;
    fn flux_std_thread_is_alive(a0: i64) -> i64;
    fn flux_std_thread_join(a0: i64) -> *mut c_void;
    fn flux_std_thread_mutex_create() -> i64;
    fn flux_std_thread_mutex_destroy(a0: i64) -> i64;
    fn flux_std_thread_mutex_lock(a0: i64) -> i64;
    fn flux_std_thread_mutex_try_lock(a0: i64) -> i64;
    fn flux_std_thread_mutex_unlock(a0: i64) -> i64;
    fn flux_std_thread_sleep(a0: i64) -> i64;
    fn flux_std_thread_spawn(a0: *mut c_void, a1: *mut c_void, a2: *mut c_void) -> i64;
    fn flux_std_thread_wait_group_add(a0: i64, a1: i64) -> i64;
    fn flux_std_thread_wait_group_create() -> i64;
    fn flux_std_thread_wait_group_destroy(a0: i64) -> i64;
    fn flux_std_thread_wait_group_done(a0: i64) -> i64;
    fn flux_std_thread_wait_group_wait(a0: i64) -> i64;
    fn flux_std_thread_yield() -> i64;
}

static TABLE_INTRINSICS: &[TableDesc] = &[
    TableDesc { name: "stdArchiveCreate7z", ptr: flux_std_archive_create_7z as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdArchiveDetectFormat", ptr: flux_std_archive_detect_format as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdArchiveExtract7z", ptr: flux_std_archive_extract_7z as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdArchiveExtractFile", ptr: flux_std_archive_extract_file as *const c_void, asig: "ppp", ret_tag: FvmValTag::Bool, shape: Shape::IPpp },
    TableDesc { name: "stdArchiveExtractRar", ptr: flux_std_archive_extract_rar as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdArchiveExtractTar", ptr: flux_std_archive_extract_tar as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdArchiveExtractTarBz2", ptr: flux_std_archive_extract_tar_bz2 as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdArchiveExtractTarGz", ptr: flux_std_archive_extract_tar_gz as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdArchiveExtractTarXz", ptr: flux_std_archive_extract_tar_xz as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdArchiveExtractTarZst", ptr: flux_std_archive_extract_tar_zst as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdArchiveIsArchive", ptr: flux_std_archive_is_archive as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdArchiveListFiles", ptr: flux_std_archive_list_files_simple as *const c_void, asig: "p", ret_tag: FvmValTag::List, shape: Shape::PP },
    TableDesc { name: "stdArchiveTar", ptr: flux_std_archive_tar as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdArchiveTarBz2", ptr: flux_std_archive_tar_bz2 as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdArchiveTarGz", ptr: flux_std_archive_tar_gz as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdArchiveTarXz", ptr: flux_std_archive_tar_xz as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdArchiveTarZst", ptr: flux_std_archive_tar_zst as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdArchiveUnzip", ptr: flux_std_archive_unzip as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdArchiveZip", ptr: flux_std_archive_zip as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdChannelCapacity", ptr: flux_std_channel_capacity as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdChannelClose", ptr: flux_std_channel_close as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdChannelCreate", ptr: flux_std_channel_create as *const c_void, asig: "0", ret_tag: FvmValTag::Map, shape: Shape::PI },
    TableDesc { name: "stdChannelCreateWithCapacity", ptr: flux_std_channel_create as *const c_void, asig: "i", ret_tag: FvmValTag::Map, shape: Shape::PI },
    TableDesc { name: "stdChannelIsClosed", ptr: flux_std_channel_is_closed as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdChannelIsEmpty", ptr: flux_std_channel_is_empty as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdChannelLength", ptr: flux_std_channel_length as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdChannelRecv", ptr: flux_std_channel_recv as *const c_void, asig: "i", ret_tag: FvmValTag::Nil, shape: Shape::PI },
    TableDesc { name: "stdChannelSend", ptr: flux_std_channel_send as *const c_void, asig: "ip", ret_tag: FvmValTag::Bool, shape: Shape::IIp },
    TableDesc { name: "stdChannelTryRecv", ptr: flux_std_channel_try_recv as *const c_void, asig: "i", ret_tag: FvmValTag::Map, shape: Shape::PI },
    TableDesc { name: "stdChannelTrySend", ptr: flux_std_channel_try_send as *const c_void, asig: "ip", ret_tag: FvmValTag::Bool, shape: Shape::IIp },
    TableDesc { name: "stdCollectionClearAll", ptr: flux_collection_clear_all as *const c_void, asig: "p", ret_tag: FvmValTag::Set, shape: Shape::PP },
    TableDesc { name: "stdCollectionContains", ptr: flux_collection_contains as *const c_void, asig: "pv", ret_tag: FvmValTag::Bool, shape: Shape::IPi },
    TableDesc { name: "stdCollectionIsEmpty", ptr: flux_collection_is_empty as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdCollectionToSet", ptr: flux_list_to_set as *const c_void, asig: "p", ret_tag: FvmValTag::Set, shape: Shape::PP },
    TableDesc { name: "stdCompressBzip2", ptr: flux_std_compress_bzip2 as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdCompressBzip2Level", ptr: flux_std_compress_bzip2_level as *const c_void, asig: "pi", ret_tag: FvmValTag::String, shape: Shape::PPi },
    TableDesc { name: "stdCompressDeflate", ptr: flux_std_compress_deflate as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdCompressDeflateLevel", ptr: flux_std_compress_deflate_level as *const c_void, asig: "pi", ret_tag: FvmValTag::String, shape: Shape::PPi },
    TableDesc { name: "stdCompressDetectFormat", ptr: flux_std_compress_detect_format as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdCompressEstimateDecompressedSize", ptr: flux_std_compress_estimate_decompressed_size as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdCompressGzip", ptr: flux_std_compress_gzip as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdCompressGzipCrc32", ptr: flux_std_compress_gzip_crc32 as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdCompressGzipLevel", ptr: flux_std_compress_gzip_level as *const c_void, asig: "pi", ret_tag: FvmValTag::String, shape: Shape::PPi },
    TableDesc { name: "stdCompressGzipTimestamp", ptr: flux_std_compress_gzip_timestamp as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdCompressIsBzip2", ptr: flux_std_compress_is_bzip2 as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdCompressIsDeflate", ptr: flux_std_compress_is_deflate as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdCompressIsEffective", ptr: flux_std_compress_is_effective as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdCompressIsFormatSupported", ptr: flux_std_compress_is_format_supported as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdCompressIsGzip", ptr: flux_std_compress_is_gzip as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdCompressIsLzma", ptr: flux_std_compress_is_lzma as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdCompressIsXz", ptr: flux_std_compress_is_xz as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdCompressIsZlib", ptr: flux_std_compress_is_zlib as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdCompressIsZstd", ptr: flux_std_compress_is_zstd as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdCompressLzma", ptr: flux_std_compress_lzma as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdCompressLzma2", ptr: flux_std_compress_lzma2 as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdCompressLzma2Level", ptr: flux_std_compress_lzma2_level as *const c_void, asig: "pi", ret_tag: FvmValTag::String, shape: Shape::PPi },
    TableDesc { name: "stdCompressLzmaLevel", ptr: flux_std_compress_lzma_level as *const c_void, asig: "pi", ret_tag: FvmValTag::String, shape: Shape::PPi },
    TableDesc { name: "stdCompressStats", ptr: flux_std_compress_stats as *const c_void, asig: "pp", ret_tag: FvmValTag::Map, shape: Shape::PPp },
    TableDesc { name: "stdCompressXz", ptr: flux_std_compress_xz as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdCompressXzLevel", ptr: flux_std_compress_xz_level as *const c_void, asig: "pi", ret_tag: FvmValTag::String, shape: Shape::PPi },
    TableDesc { name: "stdCompressZlib", ptr: flux_std_compress_zlib as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdCompressZlibAdler32", ptr: flux_std_compress_zlib_adler32 as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdCompressZlibLevel", ptr: flux_std_compress_zlib_level as *const c_void, asig: "pi", ret_tag: FvmValTag::String, shape: Shape::PPi },
    TableDesc { name: "stdCompressZstd", ptr: flux_std_compress_zstd as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdCompressZstdFrameSize", ptr: flux_std_compress_zstd_frame_size as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdCompressZstdLevel", ptr: flux_std_compress_zstd_level as *const c_void, asig: "pi", ret_tag: FvmValTag::String, shape: Shape::PPi },
    TableDesc { name: "stdDatetimeNow", ptr: flux_std_datetime_now as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdDbColumnClose", ptr: flux_std_db_column_close as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdDbColumnExecute", ptr: flux_std_db_column_execute as *const c_void, asig: "ip", ret_tag: FvmValTag::Bool, shape: Shape::IIp },
    TableDesc { name: "stdDbColumnOpen", ptr: flux_std_db_column_open as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdDbColumnQuery", ptr: flux_std_db_column_query as *const c_void, asig: "ip", ret_tag: FvmValTag::List, shape: Shape::PIp },
    TableDesc { name: "stdDbColumnRowCount", ptr: flux_std_db_column_row_count as *const c_void, asig: "ip", ret_tag: FvmValTag::Int, shape: Shape::IIp },
    TableDesc { name: "stdDbColumnScalar", ptr: flux_std_db_column_scalar as *const c_void, asig: "ip", ret_tag: FvmValTag::Int, shape: Shape::IIp },
    TableDesc { name: "stdDbDocClose", ptr: flux_std_db_doc_close as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdDbDocCount", ptr: flux_std_db_doc_count as *const c_void, asig: "ip", ret_tag: FvmValTag::Int, shape: Shape::IIp },
    TableDesc { name: "stdDbDocDelete", ptr: flux_std_db_doc_delete as *const c_void, asig: "ipp", ret_tag: FvmValTag::Bool, shape: Shape::IIpp },
    TableDesc { name: "stdDbDocFetch", ptr: flux_std_db_doc_fetch as *const c_void, asig: "ipp", ret_tag: FvmValTag::Map, shape: Shape::PIpp },
    TableDesc { name: "stdDbDocOpen", ptr: flux_std_db_doc_open as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdDbDocQuery", ptr: flux_std_db_doc_query as *const c_void, asig: "ippp", ret_tag: FvmValTag::List, shape: Shape::PIppp },
    TableDesc { name: "stdDbDocStore", ptr: flux_std_db_doc_store as *const c_void, asig: "ipp", ret_tag: FvmValTag::String, shape: Shape::PIpp },
    TableDesc { name: "stdDbEscapeString", ptr: flux_std_db_escape_string as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdDbGraphClose", ptr: flux_std_db_graph_close as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdDbGraphExecute", ptr: flux_std_db_graph_execute as *const c_void, asig: "ip", ret_tag: FvmValTag::Bool, shape: Shape::IIp },
    TableDesc { name: "stdDbGraphNodeCount", ptr: flux_std_db_graph_node_count as *const c_void, asig: "ip", ret_tag: FvmValTag::Int, shape: Shape::IIp },
    TableDesc { name: "stdDbGraphOpen", ptr: flux_std_db_graph_open as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdDbGraphQuery", ptr: flux_std_db_graph_query as *const c_void, asig: "ip", ret_tag: FvmValTag::List, shape: Shape::PIp },
    TableDesc { name: "stdDbGraphRelCount", ptr: flux_std_db_graph_rel_count as *const c_void, asig: "ip", ret_tag: FvmValTag::Int, shape: Shape::IIp },
    TableDesc { name: "stdDbIsValidRecord", ptr: flux_std_db_is_valid_record as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdDbKvClose", ptr: flux_std_db_kv_close as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdDbKvDelete", ptr: flux_std_db_kv_delete as *const c_void, asig: "ip", ret_tag: FvmValTag::Bool, shape: Shape::IIp },
    TableDesc { name: "stdDbKvExists", ptr: flux_std_db_kv_exists as *const c_void, asig: "ip", ret_tag: FvmValTag::Bool, shape: Shape::IIp },
    TableDesc { name: "stdDbKvGet", ptr: flux_std_db_kv_get as *const c_void, asig: "ip", ret_tag: FvmValTag::String, shape: Shape::PIp },
    TableDesc { name: "stdDbKvOpen", ptr: flux_std_db_kv_open as *const c_void, asig: "pp", ret_tag: FvmValTag::Int, shape: Shape::IPp },
    TableDesc { name: "stdDbKvPut", ptr: flux_std_db_kv_put as *const c_void, asig: "ipp", ret_tag: FvmValTag::Bool, shape: Shape::IIpp },
    TableDesc { name: "stdDbSanitizeIdentifier", ptr: flux_std_db_sanitize_identifier as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdDbSqlBegin", ptr: flux_std_db_sql_begin as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdDbSqlChanges", ptr: flux_std_db_sql_changes as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdDbSqlClose", ptr: flux_std_db_sql_close as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdDbSqlCommit", ptr: flux_std_db_sql_commit as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdDbSqlExecute", ptr: flux_std_db_sql_execute as *const c_void, asig: "ipp", ret_tag: FvmValTag::Bool, shape: Shape::IIpp },
    TableDesc { name: "stdDbSqlLastInsertId", ptr: flux_std_db_sql_last_insert_id as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdDbSqlOpen", ptr: flux_std_db_sql_open as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdDbSqlQuery", ptr: flux_std_db_sql_query as *const c_void, asig: "ipp", ret_tag: FvmValTag::List, shape: Shape::PIpp },
    TableDesc { name: "stdDbSqlRollback", ptr: flux_std_db_sql_rollback as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdDbSqlTableExists", ptr: flux_std_db_sql_table_exists as *const c_void, asig: "ip", ret_tag: FvmValTag::Bool, shape: Shape::IIp },
    TableDesc { name: "stdDbVectorClose", ptr: flux_std_db_vector_close as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdDbVectorCount", ptr: flux_std_db_vector_count as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdDbVectorDelete", ptr: flux_std_db_vector_delete as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdDbVectorInsert", ptr: flux_std_db_vector_insert as *const c_void, asig: "iipp", ret_tag: FvmValTag::Bool, shape: Shape::IIipp },
    TableDesc { name: "stdDbVectorOpen", ptr: flux_std_db_vector_open as *const c_void, asig: "pip", ret_tag: FvmValTag::Int, shape: Shape::IPip },
    TableDesc { name: "stdDbVectorSearch", ptr: flux_std_db_vector_search as *const c_void, asig: "ipi", ret_tag: FvmValTag::List, shape: Shape::PIpi },
    TableDesc { name: "stdDecompressAuto", ptr: flux_std_decompress_auto as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdDecompressBzip2", ptr: flux_std_decompress_bzip2 as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdDecompressBzip2Safe", ptr: flux_std_decompress_bzip2_safe as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdDecompressDeflate", ptr: flux_std_decompress_deflate as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdDecompressDeflateSafe", ptr: flux_std_decompress_deflate_safe as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdDecompressGzip", ptr: flux_std_decompress_gzip as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdDecompressGzipSafe", ptr: flux_std_decompress_gzip_safe as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdDecompressLzma", ptr: flux_std_decompress_lzma as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdDecompressLzma2", ptr: flux_std_decompress_lzma2 as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdDecompressLzma2Safe", ptr: flux_std_decompress_lzma2_safe as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdDecompressLzmaSafe", ptr: flux_std_decompress_lzma_safe as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdDecompressXz", ptr: flux_std_decompress_xz as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdDecompressXzSafe", ptr: flux_std_decompress_xz_safe as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdDecompressZlib", ptr: flux_std_decompress_zlib as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdDecompressZlibSafe", ptr: flux_std_decompress_zlib_safe as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdDecompressZstd", ptr: flux_std_decompress_zstd as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdDecompressZstdSafe", ptr: flux_std_decompress_zstd_safe as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdDslAsmAssemble", ptr: flux_std_dsl_asm_assemble as *const c_void, asig: "ip", ret_tag: FvmValTag::List, shape: Shape::PIp },
    TableDesc { name: "stdDslAsmDisassemble", ptr: flux_std_dsl_asm_disassemble as *const c_void, asig: "ip", ret_tag: FvmValTag::String, shape: Shape::PIp },
    TableDesc { name: "stdDslAsmGetRegisterMap", ptr: flux_std_dsl_asm_get_register_map as *const c_void, asig: "i", ret_tag: FvmValTag::Map, shape: Shape::PI },
    TableDesc { name: "stdDslAsmValidateRegisters", ptr: flux_std_dsl_asm_validate_registers as *const c_void, asig: "ip", ret_tag: FvmValTag::Bool, shape: Shape::IIp },
    TableDesc { name: "stdDslCompile", ptr: flux_std_dsl_compile as *const c_void, asig: "pp", ret_tag: FvmValTag::Int, shape: Shape::IPp },
    TableDesc { name: "stdDslCreateLexer", ptr: flux_std_dsl_create_lexer as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdDslCreateParser", ptr: flux_std_dsl_create_parser as *const c_void, asig: "ip", ret_tag: FvmValTag::Int, shape: Shape::IIp },
    TableDesc { name: "stdDslDumpAst", ptr: flux_std_dsl_dump_ast as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdDslExecuteInline", ptr: flux_std_dsl_execute_inline as *const c_void, asig: "ipp", ret_tag: FvmValTag::Map, shape: Shape::PIpp },
    TableDesc { name: "stdDslFindAstNodes", ptr: flux_std_dsl_find_ast_nodes as *const c_void, asig: "pp", ret_tag: FvmValTag::List, shape: Shape::PPp },
    TableDesc { name: "stdDslFormatErrors", ptr: flux_std_dsl_format_errors as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdDslGenerateAst", ptr: flux_std_dsl_generate_ast as *const c_void, asig: "ip", ret_tag: FvmValTag::Map, shape: Shape::PIp },
    TableDesc { name: "stdDslGetAsmEngine", ptr: flux_std_dsl_get_asm_engine as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdDslGetErrors", ptr: flux_std_dsl_get_errors as *const c_void, asig: "ip", ret_tag: FvmValTag::List, shape: Shape::PIp },
    TableDesc { name: "stdDslGetLexerTokens", ptr: flux_std_dsl_get_lexer_tokens as *const c_void, asig: "i", ret_tag: FvmValTag::List, shape: Shape::PI },
    TableDesc { name: "stdDslIsValidSyntax", ptr: flux_std_dsl_is_valid_syntax as *const c_void, asig: "ip", ret_tag: FvmValTag::Bool, shape: Shape::IIp },
    TableDesc { name: "stdDslSetInstructionLimit", ptr: flux_std_dsl_set_instruction_limit as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdDslSetMemoryLimit", ptr: flux_std_dsl_set_memory_limit as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdDslSetTimeout", ptr: flux_std_dsl_set_timeout as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdDslTokenize", ptr: flux_std_dsl_tokenize as *const c_void, asig: "ip", ret_tag: FvmValTag::List, shape: Shape::PIp },
    TableDesc { name: "stdDslTransformAst", ptr: flux_std_dsl_transform_ast as *const c_void, asig: "pp", ret_tag: FvmValTag::Map, shape: Shape::PPp },
    TableDesc { name: "stdFileCrc32", ptr: flux_std_file_crc32 as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdFileDetectType", ptr: flux_std_file_detect_type as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdFileHmacMd5", ptr: flux_std_file_hmac_md5 as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdFileHmacSha256", ptr: flux_std_file_hmac_sha256 as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdFileIsBinary", ptr: flux_std_file_is_binary as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdFileMagicBytes", ptr: flux_std_file_magic_bytes as *const c_void, asig: "pi", ret_tag: FvmValTag::String, shape: Shape::PPi },
    TableDesc { name: "stdFileMd5", ptr: flux_std_file_md5 as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdFileSha1", ptr: flux_std_file_sha1 as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdFileSha256", ptr: flux_std_file_sha256 as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdFormatDurationNs", ptr: flux_std_format_duration_ns as *const c_void, asig: "i", ret_tag: FvmValTag::String, shape: Shape::PI },
    TableDesc { name: "stdGetCurrentTimeNsString", ptr: flux_std_get_current_time_ns_string as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdGfxClear", ptr: flux_std_gfx_clear as *const c_void, asig: "iiii", ret_tag: FvmValTag::Bool, shape: Shape::IIiii },
    TableDesc { name: "stdGfxDrawCircle", ptr: flux_std_gfx_draw_circle as *const c_void, asig: "iiiiiii", ret_tag: FvmValTag::Bool, shape: Shape::IIiiiiii },
    TableDesc { name: "stdGfxDrawLine", ptr: flux_std_gfx_draw_line as *const c_void, asig: "iiiiiiii", ret_tag: FvmValTag::Bool, shape: Shape::IIiiiiiii },
    TableDesc { name: "stdGfxDrawRect", ptr: flux_std_gfx_draw_rect as *const c_void, asig: "iiiiiiii", ret_tag: FvmValTag::Bool, shape: Shape::IIiiiiiii },
    TableDesc { name: "stdGfxDrawText", ptr: flux_std_gfx_draw_text as *const c_void, asig: "iiipiii", ret_tag: FvmValTag::Bool, shape: Shape::IIiipiii },
    TableDesc { name: "stdGfxEventKey", ptr: flux_std_gfx_event_key as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdGfxEventPoll", ptr: flux_std_gfx_event_poll as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdGfxEventX", ptr: flux_std_gfx_event_x as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdGfxEventY", ptr: flux_std_gfx_event_y as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdGfxExportHtml", ptr: flux_std_gfx_export_html as *const c_void, asig: "ip", ret_tag: FvmValTag::Bool, shape: Shape::IIp },
    TableDesc { name: "stdGfxFillCircle", ptr: flux_std_gfx_fill_circle as *const c_void, asig: "iiiiiii", ret_tag: FvmValTag::Bool, shape: Shape::IIiiiiii },
    TableDesc { name: "stdGfxFillRect", ptr: flux_std_gfx_fill_rect as *const c_void, asig: "iiiiiiii", ret_tag: FvmValTag::Bool, shape: Shape::IIiiiiiii },
    TableDesc { name: "stdGfxWindowClose", ptr: flux_std_gfx_window_close as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdGfxWindowClosed", ptr: flux_std_gfx_window_closed as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdGfxWindowCreate", ptr: flux_std_gfx_window_create as *const c_void, asig: "iip", ret_tag: FvmValTag::Int, shape: Shape::IIip },
    TableDesc { name: "stdGfxWindowFlush", ptr: flux_std_gfx_window_flush as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdGfxWindowHeight", ptr: flux_std_gfx_window_height as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdGfxWindowWait", ptr: flux_std_gfx_window_wait as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdGfxWindowWidth", ptr: flux_std_gfx_window_width as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdIoAppendFile", ptr: flux_std_io_append_file as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdIoAppendLines", ptr: flux_std_io_append_lines as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdIoCopyFile", ptr: flux_std_io_copy_file as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdIoCreateDir", ptr: flux_std_io_create_dir as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdIoDeleteFile", ptr: flux_std_io_delete_file as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdIoFileSize", ptr: flux_std_io_file_size as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdIoMoveFile", ptr: flux_std_io_move_file as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdIoPathExtension", ptr: flux_std_io_path_extension as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdIoReadBase64File", ptr: flux_std_io_read_base64_file as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdIoReadBinaryFile", ptr: flux_std_io_read_binary_file as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdIoReadLines", ptr: flux_std_io_read_lines_simple as *const c_void, asig: "p", ret_tag: FvmValTag::List, shape: Shape::PP },
    TableDesc { name: "stdIoRemoveDir", ptr: flux_std_io_remove_dir as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdIoWriteBase64File", ptr: flux_std_io_write_base64_file as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdIoWriteBinaryFile", ptr: flux_std_io_write_binary_file as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdIoWriteLines", ptr: flux_std_io_write_lines as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdListToMap", ptr: flux_list_to_map as *const c_void, asig: "p", ret_tag: FvmValTag::Map, shape: Shape::PP },
    TableDesc { name: "stdLowBufCap", ptr: flux_low_buf_cap as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowBufFree", ptr: flux_low_buf_free as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdLowBufFromHex", ptr: flux_low_buf_from_hex as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdLowBufLen", ptr: flux_low_buf_len as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowBufNew", ptr: flux_low_buf_new as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowBufRead", ptr: flux_low_buf_read as *const c_void, asig: "iii", ret_tag: FvmValTag::Int, shape: Shape::IIii },
    TableDesc { name: "stdLowBufToHex", ptr: flux_low_buf_to_hex as *const c_void, asig: "i", ret_tag: FvmValTag::String, shape: Shape::PI },
    TableDesc { name: "stdLowBufWrite", ptr: flux_low_buf_write as *const c_void, asig: "iii", ret_tag: FvmValTag::Int, shape: Shape::IIii },
    TableDesc { name: "stdLowDylibClose", ptr: flux_low_dylib_close as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdLowDylibLastError", ptr: flux_low_dylib_last_error as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdLowDylibOpen", ptr: flux_low_dylib_open as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdLowDylibSymbol", ptr: flux_low_dylib_symbol as *const c_void, asig: "ip", ret_tag: FvmValTag::Int, shape: Shape::IIp },
    TableDesc { name: "stdLowIsLittleEndian", ptr: flux_low_is_little_endian as *const c_void, asig: "", ret_tag: FvmValTag::Bool, shape: Shape::IVoid },
    TableDesc { name: "stdLowMemAlloc", ptr: flux_low_mem_alloc as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowMemCmp", ptr: flux_low_mem_cmp as *const c_void, asig: "iiiii", ret_tag: FvmValTag::Int, shape: Shape::IIiiii },
    TableDesc { name: "stdLowMemCopy", ptr: flux_low_mem_copy as *const c_void, asig: "iiiii", ret_tag: FvmValTag::Int, shape: Shape::IIiiii },
    TableDesc { name: "stdLowMemDump", ptr: flux_low_mem_dump as *const c_void, asig: "iii", ret_tag: FvmValTag::String, shape: Shape::PIii },
    TableDesc { name: "stdLowMemFree", ptr: flux_low_mem_free as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdLowMemPeek", ptr: flux_low_mem_peek as *const c_void, asig: "iii", ret_tag: FvmValTag::Int, shape: Shape::IIii },
    TableDesc { name: "stdLowMemPoke", ptr: flux_low_mem_poke as *const c_void, asig: "iiii", ret_tag: FvmValTag::Int, shape: Shape::IIiii },
    TableDesc { name: "stdLowMemPtr", ptr: flux_low_mem_ptr as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowMemSet", ptr: flux_low_mem_set as *const c_void, asig: "iiii", ret_tag: FvmValTag::Int, shape: Shape::IIiii },
    TableDesc { name: "stdLowRawAlloc", ptr: flux_low_raw_alloc as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowRawAllocZeroed", ptr: flux_low_raw_alloc_zeroed as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowRawAllocAligned", ptr: flux_low_raw_alloc_aligned as *const c_void, asig: "ii", ret_tag: FvmValTag::Int, shape: Shape::IIi },
    TableDesc { name: "stdLowRawRealloc", ptr: flux_low_raw_realloc as *const c_void, asig: "ii", ret_tag: FvmValTag::Int, shape: Shape::IIi },
    TableDesc { name: "stdLowRawFree", ptr: flux_low_raw_free as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdLowRawLoadU8", ptr: flux_low_raw_load_u8 as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowRawLoadI8", ptr: flux_low_raw_load_i8 as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowRawLoadU16", ptr: flux_low_raw_load_u16 as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowRawLoadI16", ptr: flux_low_raw_load_i16 as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowRawLoadU32", ptr: flux_low_raw_load_u32 as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowRawLoadI32", ptr: flux_low_raw_load_i32 as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowRawLoadU64", ptr: flux_low_raw_load_u64 as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowRawLoadI64", ptr: flux_low_raw_load_i64 as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowRawLoadF32", ptr: flux_low_raw_load_f32 as *const c_void, asig: "i", ret_tag: FvmValTag::Float, shape: Shape::DI },
    TableDesc { name: "stdLowRawLoadF64", ptr: flux_low_raw_load_f64 as *const c_void, asig: "i", ret_tag: FvmValTag::Float, shape: Shape::DI },
    TableDesc { name: "stdLowRawStoreU8", ptr: flux_low_raw_store_u8 as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdLowRawStoreI8", ptr: flux_low_raw_store_i8 as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdLowRawStoreU16", ptr: flux_low_raw_store_u16 as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdLowRawStoreI16", ptr: flux_low_raw_store_i16 as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdLowRawStoreU32", ptr: flux_low_raw_store_u32 as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdLowRawStoreI32", ptr: flux_low_raw_store_i32 as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdLowRawStoreU64", ptr: flux_low_raw_store_u64 as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdLowRawStoreI64", ptr: flux_low_raw_store_i64 as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdLowRawStoreF32", ptr: flux_low_raw_store_f32 as *const c_void, asig: "id", ret_tag: FvmValTag::Bool, shape: Shape::IId },
    TableDesc { name: "stdLowRawStoreF64", ptr: flux_low_raw_store_f64 as *const c_void, asig: "id", ret_tag: FvmValTag::Bool, shape: Shape::IId },
    TableDesc { name: "stdLowRawMemcpy", ptr: flux_low_raw_memcpy as *const c_void, asig: "iii", ret_tag: FvmValTag::Int, shape: Shape::IIii },
    TableDesc { name: "stdLowRawMemmove", ptr: flux_low_raw_memmove as *const c_void, asig: "iii", ret_tag: FvmValTag::Int, shape: Shape::IIii },
    TableDesc { name: "stdLowRawMemset", ptr: flux_low_raw_memset as *const c_void, asig: "iii", ret_tag: FvmValTag::Int, shape: Shape::IIii },
    TableDesc { name: "stdLowRawMemcmp", ptr: flux_low_raw_memcmp as *const c_void, asig: "iii", ret_tag: FvmValTag::Int, shape: Shape::IIii },
    TableDesc { name: "stdLowRawReadCstr", ptr: flux_low_raw_read_cstr as *const c_void, asig: "i", ret_tag: FvmValTag::String, shape: Shape::PI },
    TableDesc { name: "stdLowRawAllocCstr", ptr: flux_low_raw_alloc_cstr as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdLowRawStrPtr", ptr: flux_low_raw_str_ptr as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdLowRawCall0", ptr: flux_low_raw_call0 as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowRawCall1", ptr: flux_low_raw_call1 as *const c_void, asig: "ii", ret_tag: FvmValTag::Int, shape: Shape::IIi },
    TableDesc { name: "stdLowRawCall2", ptr: flux_low_raw_call2 as *const c_void, asig: "iii", ret_tag: FvmValTag::Int, shape: Shape::IIii },
    TableDesc { name: "stdLowRawCall3", ptr: flux_low_raw_call3 as *const c_void, asig: "iiii", ret_tag: FvmValTag::Int, shape: Shape::IIiii },
    TableDesc { name: "stdLowRawCall4", ptr: flux_low_raw_call4 as *const c_void, asig: "iiiii", ret_tag: FvmValTag::Int, shape: Shape::IIiiii },
    TableDesc { name: "stdLowRawCall5", ptr: flux_low_raw_call5 as *const c_void, asig: "iiiiii", ret_tag: FvmValTag::Int, shape: Shape::IIiiiii },
    TableDesc { name: "stdLowRawCall6", ptr: flux_low_raw_call6 as *const c_void, asig: "iiiiiii", ret_tag: FvmValTag::Int, shape: Shape::IIiiiiii },
    TableDesc { name: "stdLowAtomicLoadI32", ptr: flux_low_atomic_load_i32 as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowAtomicLoadI64", ptr: flux_low_atomic_load_i64 as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowAtomicStoreI32", ptr: flux_low_atomic_store_i32 as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdLowAtomicStoreI64", ptr: flux_low_atomic_store_i64 as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdLowAtomicFetchAddI32", ptr: flux_low_atomic_fetch_add_i32 as *const c_void, asig: "ii", ret_tag: FvmValTag::Int, shape: Shape::IIi },
    TableDesc { name: "stdLowAtomicFetchAddI64", ptr: flux_low_atomic_fetch_add_i64 as *const c_void, asig: "ii", ret_tag: FvmValTag::Int, shape: Shape::IIi },
    TableDesc { name: "stdLowAtomicFetchSubI32", ptr: flux_low_atomic_fetch_sub_i32 as *const c_void, asig: "ii", ret_tag: FvmValTag::Int, shape: Shape::IIi },
    TableDesc { name: "stdLowAtomicFetchSubI64", ptr: flux_low_atomic_fetch_sub_i64 as *const c_void, asig: "ii", ret_tag: FvmValTag::Int, shape: Shape::IIi },
    TableDesc { name: "stdLowAtomicCasI32", ptr: flux_low_atomic_cas_i32 as *const c_void, asig: "iii", ret_tag: FvmValTag::Bool, shape: Shape::IIii },
    TableDesc { name: "stdLowAtomicCasI64", ptr: flux_low_atomic_cas_i64 as *const c_void, asig: "iii", ret_tag: FvmValTag::Bool, shape: Shape::IIii },
    TableDesc { name: "stdLowAtomicXchgI32", ptr: flux_low_atomic_xchg_i32 as *const c_void, asig: "ii", ret_tag: FvmValTag::Int, shape: Shape::IIi },
    TableDesc { name: "stdLowAtomicXchgI64", ptr: flux_low_atomic_xchg_i64 as *const c_void, asig: "ii", ret_tag: FvmValTag::Int, shape: Shape::IIi },
    TableDesc { name: "stdLowAtomicFenceSeqCst", ptr: flux_low_atomic_fence_seq_cst as *const c_void, asig: "", ret_tag: FvmValTag::Bool, shape: Shape::IVoid },
    TableDesc { name: "stdLowAtomicFenceAcqRel", ptr: flux_low_atomic_fence_acq_rel as *const c_void, asig: "", ret_tag: FvmValTag::Bool, shape: Shape::IVoid },
    TableDesc { name: "stdLowTlsBufferPtr", ptr: flux_low_tls_buffer_ptr as *const c_void, asig: "ii", ret_tag: FvmValTag::Int, shape: Shape::IIi },
    TableDesc { name: "stdLowTlsGetI64", ptr: flux_low_tls_get_i64 as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowTlsSetI64", ptr: flux_low_tls_set_i64 as *const c_void, asig: "ii", ret_tag: FvmValTag::Int, shape: Shape::IIi },
    TableDesc { name: "stdLowCpuCpuid", ptr: flux_low_cpu_cpuid as *const c_void, asig: "iii", ret_tag: FvmValTag::Bool, shape: Shape::IIii },
    TableDesc { name: "stdLowCpuCpuidReg", ptr: flux_low_cpu_cpuid_reg as *const c_void, asig: "iii", ret_tag: FvmValTag::Int, shape: Shape::IIii },
    TableDesc { name: "stdLowCpuXgetbv", ptr: flux_low_cpu_xgetbv as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowCpuRdtsc", ptr: flux_low_cpu_rdtsc as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdLowCpuPause", ptr: flux_low_cpu_pause as *const c_void, asig: "", ret_tag: FvmValTag::Bool, shape: Shape::IVoid },
    TableDesc { name: "stdLowCpuArm64Midr", ptr: flux_low_cpu_arm64_midr as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdLowCpuArm64Cntfrq", ptr: flux_low_cpu_arm64_cntfrq as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdLowCpuRiscvRdtime", ptr: flux_low_cpu_riscv_rdtime as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdLowCpuAuxval", ptr: flux_low_cpu_auxval as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdLowCpuFmaF64", ptr: flux_low_cpu_fma_f64 as *const c_void, asig: "ddd", ret_tag: FvmValTag::Float, shape: Shape::DDdd },
    TableDesc { name: "stdLowCpuSqrtF64", ptr: flux_low_cpu_sqrt_f64 as *const c_void, asig: "d", ret_tag: FvmValTag::Float, shape: Shape::DD },
    TableDesc { name: "stdLowCpuTargetOs", ptr: flux_low_cpu_target_os as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdLowCpuTargetArch", ptr: flux_low_cpu_target_arch as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdLowExternResolve", ptr: flux_low_extern_resolve as *const c_void, asig: "pp", ret_tag: FvmValTag::Int, shape: Shape::IPp },
    TableDesc { name: "stdLowExternInvokeTagged", ptr: flux_low_extern_invoke_tagged as *const c_void, asig: "pppp", ret_tag: FvmValTag::String, shape: Shape::PPppp },
    TableDesc { name: "stdNetHttpDelete", ptr: flux_std_net_http_delete as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdNetHttpGet", ptr: flux_std_net_http_get as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdNetHttpGetStatus", ptr: flux_std_net_http_get_status as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdNetHttpPost", ptr: flux_std_net_http_post as *const c_void, asig: "ppp", ret_tag: FvmValTag::String, shape: Shape::PPpp },
    TableDesc { name: "stdNetHttpPut", ptr: flux_std_net_http_put as *const c_void, asig: "ppp", ret_tag: FvmValTag::String, shape: Shape::PPpp },
    TableDesc { name: "stdNetHttpStatusText", ptr: flux_std_net_http_status_text as *const c_void, asig: "i", ret_tag: FvmValTag::String, shape: Shape::PI },
    TableDesc { name: "stdNetIpIsLoopback", ptr: flux_std_net_ip_is_loopback as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdNetIpIsPrivate", ptr: flux_std_net_ip_is_private as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdNetIpIsV4", ptr: flux_std_net_ip_is_v4 as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdNetIpIsV6", ptr: flux_std_net_ip_is_v6 as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdNetIpIsValid", ptr: flux_std_net_ip_is_valid as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdNetLocalIp", ptr: flux_std_net_local_ip as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdNetPing", ptr: flux_std_net_ping as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdNetPortIsAvailable", ptr: flux_std_net_port_is_available as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdNetResolveHost", ptr: flux_std_net_resolve_host as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdNetResolveIp", ptr: flux_std_net_resolve_ip as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdNetTcpPing", ptr: flux_std_net_tcp_ping as *const c_void, asig: "pii", ret_tag: FvmValTag::Bool, shape: Shape::IPii },
    TableDesc { name: "stdNetUrlDecode", ptr: flux_std_net_url_decode as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdNetUrlEncode", ptr: flux_std_net_url_encode as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdNetUrlGetFragment", ptr: flux_std_net_url_get_fragment as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdNetUrlGetHost", ptr: flux_std_net_url_get_host as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdNetUrlGetPath", ptr: flux_std_net_url_get_path as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdNetUrlGetPort", ptr: flux_std_net_url_get_port as *const c_void, asig: "p", ret_tag: FvmValTag::Int, shape: Shape::IP },
    TableDesc { name: "stdNetUrlGetQuery", ptr: flux_std_net_url_get_query as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdNetUrlGetScheme", ptr: flux_std_net_url_get_scheme as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdNetUrlIsValid", ptr: flux_std_net_url_is_valid as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdNetUrlJoin", ptr: flux_std_net_url_join as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdOsArch", ptr: flux_std_os_arch as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsChdir", ptr: flux_std_os_chdir as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdOsCpuCount", ptr: flux_std_os_cpu_count as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdOsCwd", ptr: flux_std_os_cwd as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsDirSeparator", ptr: flux_std_os_dir_separator as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsFamily", ptr: flux_std_os_family as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsGetEnv", ptr: flux_std_os_get_env as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdOsGetEnvOrDefault", ptr: flux_std_os_get_env_or_default as *const c_void, asig: "pp", ret_tag: FvmValTag::String, shape: Shape::PPp },
    TableDesc { name: "stdOsGetParentPid", ptr: flux_std_os_get_parent_pid as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdOsGetPid", ptr: flux_std_os_get_pid as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdOsHasEnv", ptr: flux_std_os_has_env as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdOsHomeDir", ptr: flux_std_os_home_dir as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsHostname", ptr: flux_std_os_hostname as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsLineSeparator", ptr: flux_std_os_line_separator as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsListEnv", ptr: flux_std_os_list_env_simple as *const c_void, asig: "", ret_tag: FvmValTag::List, shape: Shape::PVoid },
    TableDesc { name: "stdOsMemoryFree", ptr: flux_std_os_memory_free as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdOsMemoryTotal", ptr: flux_std_os_memory_total as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdOsPathSeparator", ptr: flux_std_os_path_separator as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsPlatform", ptr: flux_std_os_platform as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsSetEnv", ptr: flux_std_os_set_env as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdOsSleep", ptr: flux_std_os_sleep as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdOsTempDir", ptr: flux_std_os_temp_dir as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsUnsetEnv", ptr: flux_std_os_unset_env as *const c_void, asig: "p", ret_tag: FvmValTag::Bool, shape: Shape::IP },
    TableDesc { name: "stdOsUptime", ptr: flux_std_os_uptime as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdOsUserName", ptr: flux_std_os_user_name as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsHwOsInfo", ptr: flux_std_hw_os_info as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsHwCpuInfo", ptr: flux_std_hw_cpu_info as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsHwCpuIsa", ptr: flux_std_hw_cpu_isa as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsHwMemInfo", ptr: flux_std_hw_mem_info as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsHwDisks", ptr: flux_std_hw_disks as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsHwUsbDevices", ptr: flux_std_hw_usb_devices as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsHwNetAdapters", ptr: flux_std_hw_net_adapters as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsHwGpuDevices", ptr: flux_std_hw_gpu_devices as *const c_void, asig: "", ret_tag: FvmValTag::String, shape: Shape::PVoid },
    TableDesc { name: "stdOsHwOptFlags", ptr: flux_std_hw_opt_flags as *const c_void, asig: "p", ret_tag: FvmValTag::String, shape: Shape::PP },
    TableDesc { name: "stdSetDifference", ptr: flux_set_difference as *const c_void, asig: "pp", ret_tag: FvmValTag::Set, shape: Shape::PPp },
    TableDesc { name: "stdSetExclude", ptr: flux_set_exclude as *const c_void, asig: "pv", ret_tag: FvmValTag::Set, shape: Shape::PPi },
    TableDesc { name: "stdSetInclude", ptr: flux_set_include as *const c_void, asig: "pv", ret_tag: FvmValTag::Set, shape: Shape::PPi },
    TableDesc { name: "stdSetIntersect", ptr: flux_set_intersect as *const c_void, asig: "pp", ret_tag: FvmValTag::Set, shape: Shape::PPp },
    TableDesc { name: "stdSetIsDisjoint", ptr: flux_set_is_disjoint as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdSetIsSubset", ptr: flux_set_is_subset as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdSetIsSuperset", ptr: flux_set_is_superset as *const c_void, asig: "pp", ret_tag: FvmValTag::Bool, shape: Shape::IPp },
    TableDesc { name: "stdSetSymmetricDifference", ptr: flux_set_symmetric_difference as *const c_void, asig: "pp", ret_tag: FvmValTag::Set, shape: Shape::PPp },
    TableDesc { name: "stdSetToList", ptr: flux_set_to_list as *const c_void, asig: "p", ret_tag: FvmValTag::List, shape: Shape::PP },
    TableDesc { name: "stdSetToSet", ptr: flux_list_to_set as *const c_void, asig: "p", ret_tag: FvmValTag::Set, shape: Shape::PP },
    TableDesc { name: "stdSetUnion", ptr: flux_set_union as *const c_void, asig: "pp", ret_tag: FvmValTag::Set, shape: Shape::PPp },
    TableDesc { name: "stdSimdDotProductF32", ptr: flux_std_simd_dot_product as *const c_void, asig: "pp1", ret_tag: FvmValTag::Float, shape: Shape::DPpi },
    TableDesc { name: "stdSimdDotProductF64", ptr: flux_std_simd_dot_product as *const c_void, asig: "pp0", ret_tag: FvmValTag::Float, shape: Shape::DPpi },
    TableDesc { name: "stdSimdMatrixMul2DF32", ptr: flux_std_simd_matrix_mul_2d as *const c_void, asig: "pp1", ret_tag: FvmValTag::Map, shape: Shape::PPpi },
    TableDesc { name: "stdSimdMatrixMul2DF64", ptr: flux_std_simd_matrix_mul_2d as *const c_void, asig: "pp0", ret_tag: FvmValTag::Map, shape: Shape::PPpi },
    TableDesc { name: "stdSimdSelectF32", ptr: flux_std_simd_select as *const c_void, asig: "ppp1", ret_tag: FvmValTag::List, shape: Shape::PPppi },
    TableDesc { name: "stdSimdSelectF64", ptr: flux_std_simd_select as *const c_void, asig: "ppp0", ret_tag: FvmValTag::List, shape: Shape::PPppi },
    TableDesc { name: "stdSimdVectorAddF32", ptr: flux_std_simd_vector_binop as *const c_void, asig: "pp01", ret_tag: FvmValTag::List, shape: Shape::PPpii },
    TableDesc { name: "stdSimdVectorAddF64", ptr: flux_std_simd_vector_binop as *const c_void, asig: "pp00", ret_tag: FvmValTag::List, shape: Shape::PPpii },
    TableDesc { name: "stdSimdVectorClampF32", ptr: flux_std_simd_vector_clamp as *const c_void, asig: "pdd1", ret_tag: FvmValTag::List, shape: Shape::PPddi },
    TableDesc { name: "stdSimdVectorClampF64", ptr: flux_std_simd_vector_clamp as *const c_void, asig: "pdd0", ret_tag: FvmValTag::List, shape: Shape::PPddi },
    TableDesc { name: "stdSimdVectorDivF32", ptr: flux_std_simd_vector_binop as *const c_void, asig: "pp31", ret_tag: FvmValTag::List, shape: Shape::PPpii },
    TableDesc { name: "stdSimdVectorDivF64", ptr: flux_std_simd_vector_binop as *const c_void, asig: "pp30", ret_tag: FvmValTag::List, shape: Shape::PPpii },
    TableDesc { name: "stdSimdVectorMulF32", ptr: flux_std_simd_vector_binop as *const c_void, asig: "pp21", ret_tag: FvmValTag::List, shape: Shape::PPpii },
    TableDesc { name: "stdSimdVectorMulF64", ptr: flux_std_simd_vector_binop as *const c_void, asig: "pp20", ret_tag: FvmValTag::List, shape: Shape::PPpii },
    TableDesc { name: "stdSimdVectorSubF32", ptr: flux_std_simd_vector_binop as *const c_void, asig: "pp11", ret_tag: FvmValTag::List, shape: Shape::PPpii },
    TableDesc { name: "stdSimdVectorSubF64", ptr: flux_std_simd_vector_binop as *const c_void, asig: "pp10", ret_tag: FvmValTag::List, shape: Shape::PPpii },
    TableDesc { name: "stdSimdVectorSumF32", ptr: flux_std_simd_vector_sum as *const c_void, asig: "p1", ret_tag: FvmValTag::Float, shape: Shape::DPi },
    TableDesc { name: "stdSimdVectorSumF64", ptr: flux_std_simd_vector_sum as *const c_void, asig: "p0", ret_tag: FvmValTag::Float, shape: Shape::DPi },
    TableDesc { name: "stdThreadAtomicAdd", ptr: flux_std_thread_atomic_add as *const c_void, asig: "ii", ret_tag: FvmValTag::Int, shape: Shape::IIi },
    TableDesc { name: "stdThreadAtomicCas", ptr: flux_std_thread_atomic_cas as *const c_void, asig: "iii", ret_tag: FvmValTag::Bool, shape: Shape::IIii },
    TableDesc { name: "stdThreadAtomicCreate", ptr: flux_std_thread_atomic_create as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdThreadAtomicDestroy", ptr: flux_std_thread_atomic_destroy as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdThreadAtomicGet", ptr: flux_std_thread_atomic_get as *const c_void, asig: "i", ret_tag: FvmValTag::Int, shape: Shape::II },
    TableDesc { name: "stdThreadAtomicSet", ptr: flux_std_thread_atomic_set as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdThreadCurrentId", ptr: flux_std_thread_current_id as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdThreadDetach", ptr: flux_std_thread_detach as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdThreadHardwareConcurrency", ptr: flux_std_thread_hardware_concurrency as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdThreadIsAlive", ptr: flux_std_thread_is_alive as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdThreadJoin", ptr: flux_std_thread_join as *const c_void, asig: "i", ret_tag: FvmValTag::Nil, shape: Shape::PI },
    TableDesc { name: "stdThreadMutexCreate", ptr: flux_std_thread_mutex_create as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdThreadMutexDestroy", ptr: flux_std_thread_mutex_destroy as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdThreadMutexLock", ptr: flux_std_thread_mutex_lock as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdThreadMutexTryLock", ptr: flux_std_thread_mutex_try_lock as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdThreadMutexUnlock", ptr: flux_std_thread_mutex_unlock as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdThreadSleep", ptr: flux_std_thread_sleep as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdThreadSleepMs", ptr: flux_std_thread_sleep as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdThreadSpawn", ptr: flux_std_thread_spawn as *const c_void, asig: "ppp", ret_tag: FvmValTag::Int, shape: Shape::IPpp },
    TableDesc { name: "stdThreadWaitGroupAdd", ptr: flux_std_thread_wait_group_add as *const c_void, asig: "ii", ret_tag: FvmValTag::Bool, shape: Shape::IIi },
    TableDesc { name: "stdThreadWaitGroupCreate", ptr: flux_std_thread_wait_group_create as *const c_void, asig: "", ret_tag: FvmValTag::Int, shape: Shape::IVoid },
    TableDesc { name: "stdThreadWaitGroupDestroy", ptr: flux_std_thread_wait_group_destroy as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdThreadWaitGroupDone", ptr: flux_std_thread_wait_group_done as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdThreadWaitGroupWait", ptr: flux_std_thread_wait_group_wait as *const c_void, asig: "i", ret_tag: FvmValTag::Bool, shape: Shape::II },
    TableDesc { name: "stdThreadYield", ptr: flux_std_thread_yield as *const c_void, asig: "", ret_tag: FvmValTag::Bool, shape: Shape::IVoid },
];