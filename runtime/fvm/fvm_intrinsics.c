/* ==============================================================================
 * TheFlux Fast Virtual Machine v2 (FVM v2) — Native libfluxrt Intrinsics Bridge
 * Source: runtime/fvm/fvm_intrinsics.c
 * Auto-synchronized with LlvmBackend.fdsl (311 table intrinsics + 100 special)
 * ============================================================================== */

#include "fvm_internal.h"
#include "flux/types.h"
#include "flux/collections.h"
#include "flux/string.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>

/* External runtime helpers from libfluxrt.a */
extern void flux_set_last_tag(int64_t tag, int64_t val);
extern int64_t flux_get_last_tag(int64_t val);
extern void *flux_list_push(void *list, int64_t tag, int64_t ival, const char *sval);
extern void *flux_list_push_tagged(void *list, int64_t tag, int64_t val);
extern bool flux_map_contains_key(void *map, const char *key);
extern void *flux_set_to_list(void *s);
extern void *flux_list_to_set(void *l);
extern char *flux_std_string_llvm_escape(const char *s);
extern char *flux_std_io_read_file(const char *path);
extern char *flux_std_io_write_file(const char *path, const char *content);
extern char *flux_std_io_read_hex_file(const char *path);
extern char *flux_std_io_write_hex_file(const char *path, const char *hex_content);
extern int64_t flux_std_io_file_exists(const char *path);
extern int64_t flux_std_io_dir_exists(const char *path);
extern void *flux_std_io_list_dir(const char *path, void *(*build)(int64_t, int64_t), void *(*push)(void*, int64_t, int64_t, const char*));
extern char *flux_std_io_path_join(const char *dir, const char *file);
extern char *flux_std_io_path_base_name(const char *path);
extern char *flux_std_io_path_dir_name(const char *path);
extern int64_t flux_std_io_delete_file(const char *path);
extern int64_t flux_std_os_exec(const char *cmd);
extern char *flux_std_os_exec_output(const char *cmd);
extern char *flux_std_runtime_compiler_version(void);
extern char *flux_std_runtime_executable_path(void);
extern int64_t flux_std_runtime_allocated_memory(void);
extern int64_t flux_std_runtime_heap_size(void);
extern int64_t flux_std_runtime_pointer_of(void *ptr);
extern void *flux_std_runtime_stack_trace(void *(*build)(int64_t, int64_t), void *(*push)(void*, int64_t, int64_t, const char*));

/* DateTime C runtime intrinsics */
extern int64_t flux_std_datetime_now(void);
extern int64_t flux_std_datetime_today(void);
extern int64_t flux_std_datetime_time(void);
extern int64_t flux_std_datetime_monotonic_now(void);
extern int64_t flux_std_datetime_monotonic_elapsed(int64_t start_ns);
extern int64_t flux_std_datetime_create_date(int64_t y, int64_t m, int64_t d);
extern int64_t flux_std_datetime_create_time(int64_t h, int64_t m, int64_t s);
extern int64_t flux_std_datetime_create_time_full(int64_t h, int64_t m, int64_t s, int64_t ms, int64_t us, int64_t ns);
extern int64_t flux_std_datetime_parse_iso(const char *text);
extern char *flux_std_datetime_to_iso(int64_t nanos);
extern char *flux_std_datetime_format(int64_t nanos, const char *pattern);
extern int64_t flux_std_datetime_year(int64_t nanos);
extern int64_t flux_std_datetime_month(int64_t nanos);
extern int64_t flux_std_datetime_day(int64_t nanos);
extern int64_t flux_std_datetime_hour(int64_t nanos);
extern int64_t flux_std_datetime_minute(int64_t nanos);
extern int64_t flux_std_datetime_second(int64_t nanos);
extern int64_t flux_std_datetime_millisecond(int64_t nanos);
extern int64_t flux_std_datetime_microsecond(int64_t nanos);
extern int64_t flux_std_datetime_nanosecond(int64_t nanos);
extern int64_t flux_std_datetime_weekday(int64_t nanos);
extern int64_t flux_std_datetime_day_of_year(int64_t nanos);
extern int64_t flux_std_datetime_days_in_month(int64_t nanos);
extern int64_t flux_std_datetime_quarter(int64_t nanos);
extern int64_t flux_std_datetime_is_leap_year(int64_t nanos);
extern int64_t flux_std_datetime_is_weekend(int64_t nanos);
extern int64_t flux_std_datetime_add_days(int64_t nanos, int64_t amount);
extern int64_t flux_std_datetime_add_hours(int64_t nanos, int64_t amount);
extern int64_t flux_std_datetime_add_minutes(int64_t nanos, int64_t amount);
extern int64_t flux_std_datetime_add_seconds(int64_t nanos, int64_t amount);
extern int64_t flux_std_datetime_add_milliseconds(int64_t nanos, int64_t amount);
extern int64_t flux_std_datetime_add_microseconds(int64_t nanos, int64_t amount);
extern int64_t flux_std_datetime_add_nanoseconds(int64_t nanos, int64_t amount);
extern int64_t flux_std_datetime_add_months(int64_t nanos, int64_t amount);
extern int64_t flux_std_datetime_add_years(int64_t nanos, int64_t amount);
extern int64_t flux_std_datetime_is_before(int64_t left, int64_t right);
extern int64_t flux_std_datetime_is_after(int64_t left, int64_t right);
extern int64_t flux_std_datetime_compare(int64_t left, int64_t right);
extern int64_t flux_std_datetime_days_between(int64_t left, int64_t right);
extern int64_t flux_std_datetime_months_between(int64_t left, int64_t right);
extern int64_t flux_std_datetime_years_between(int64_t left, int64_t right);
extern int64_t flux_std_datetime_hours_between(int64_t left, int64_t right);
extern int64_t flux_std_datetime_minutes_between(int64_t left, int64_t right);
extern int64_t flux_std_datetime_seconds_between(int64_t left, int64_t right);
extern int64_t flux_std_datetime_milliseconds_between(int64_t left, int64_t right);
extern int64_t flux_std_datetime_microseconds_between(int64_t left, int64_t right);
extern int64_t flux_std_datetime_nanoseconds_between(int64_t left, int64_t right);
extern char *flux_std_datetime_to_timezone(int64_t nanos, const char *tz);
extern char *flux_std_datetime_to_local(int64_t nanos);
extern int64_t flux_std_datetime_to_utc(int64_t nanos);
extern double flux_std_datetime_utc_offset(int64_t nanos, const char *tz);
extern char *flux_std_datetime_local_timezone(void);
extern int64_t flux_std_datetime_is_daylight_saving_time(int64_t nanos, const char *tz);
extern double flux_std_datetime_dst_offset(int64_t nanos, const char *tz);

/* Auto-declared 310 libfluxrt table symbols */

extern void * flux_collection_clear_all(void *);
extern int64_t flux_collection_contains(void *, int64_t);
extern int64_t flux_collection_is_empty(void *);
extern void * flux_list_to_map(void *);
extern void * flux_set_difference(void *, void *);
extern void * flux_set_exclude(void *, int64_t);
extern void * flux_set_include(void *, int64_t);
extern void * flux_set_intersect(void *, void *);
extern int64_t flux_set_is_disjoint(void *, void *);
extern int64_t flux_set_is_subset(void *, void *);
extern int64_t flux_set_is_superset(void *, void *);
extern void * flux_set_symmetric_difference(void *, void *);
extern void * flux_set_union(void *, void *);
extern int64_t flux_std_archive_create_7z(void *, void *);
extern void * flux_std_archive_detect_format(void *);
extern int64_t flux_std_archive_extract_7z(void *, void *);
extern int64_t flux_std_archive_extract_file(void *, void *, void *);
extern int64_t flux_std_archive_extract_rar(void *, void *);
extern int64_t flux_std_archive_extract_tar(void *, void *);
extern int64_t flux_std_archive_extract_tar_bz2(void *, void *);
extern int64_t flux_std_archive_extract_tar_gz(void *, void *);
extern int64_t flux_std_archive_extract_tar_xz(void *, void *);
extern int64_t flux_std_archive_extract_tar_zst(void *, void *);
extern int64_t flux_std_archive_is_archive(void *);
extern void * flux_std_archive_list_files_simple(void *);
extern int64_t flux_std_archive_tar(void *, void *);
extern int64_t flux_std_archive_tar_bz2(void *, void *);
extern int64_t flux_std_archive_tar_gz(void *, void *);
extern int64_t flux_std_archive_tar_xz(void *, void *);
extern int64_t flux_std_archive_tar_zst(void *, void *);
extern int64_t flux_std_archive_unzip(void *, void *);
extern int64_t flux_std_archive_zip(void *, void *);
extern int64_t flux_std_channel_capacity(int64_t);
extern int64_t flux_std_channel_close(int64_t);
extern void * flux_std_channel_create(int64_t);
extern int64_t flux_std_channel_is_closed(int64_t);
extern int64_t flux_std_channel_is_empty(int64_t);
extern int64_t flux_std_channel_length(int64_t);
extern void * flux_std_channel_recv(int64_t);
extern int64_t flux_std_channel_send(int64_t, void *);
extern void * flux_std_channel_try_recv(int64_t);
extern int64_t flux_std_channel_try_send(int64_t, void *);
extern void * flux_std_compress_bzip2(void *);
extern void * flux_std_compress_bzip2_level(void *, int64_t);
extern void * flux_std_compress_deflate(void *);
extern void * flux_std_compress_deflate_level(void *, int64_t);
extern void * flux_std_compress_detect_format(void *);
extern int64_t flux_std_compress_estimate_decompressed_size(void *);
extern void * flux_std_compress_gzip(void *);
extern int64_t flux_std_compress_gzip_crc32(void *);
extern void * flux_std_compress_gzip_level(void *, int64_t);
extern int64_t flux_std_compress_gzip_timestamp(void *);
extern int64_t flux_std_compress_is_bzip2(void *);
extern int64_t flux_std_compress_is_deflate(void *);
extern int64_t flux_std_compress_is_effective(void *, void *);
extern int64_t flux_std_compress_is_format_supported(void *);
extern int64_t flux_std_compress_is_gzip(void *);
extern int64_t flux_std_compress_is_lzma(void *);
extern int64_t flux_std_compress_is_xz(void *);
extern int64_t flux_std_compress_is_zlib(void *);
extern int64_t flux_std_compress_is_zstd(void *);
extern void * flux_std_compress_lzma(void *);
extern void * flux_std_compress_lzma2(void *);
extern void * flux_std_compress_lzma2_level(void *, int64_t);
extern void * flux_std_compress_lzma_level(void *, int64_t);
extern void * flux_std_compress_stats(void *, void *);
extern void * flux_std_compress_xz(void *);
extern void * flux_std_compress_xz_level(void *, int64_t);
extern void * flux_std_compress_zlib(void *);
extern int64_t flux_std_compress_zlib_adler32(void *);
extern void * flux_std_compress_zlib_level(void *, int64_t);
extern void * flux_std_compress_zstd(void *);
extern int64_t flux_std_compress_zstd_frame_size(void *);
extern void * flux_std_compress_zstd_level(void *, int64_t);
extern int64_t flux_std_datetime_now(void);
extern int64_t flux_std_db_column_close(int64_t);
extern int64_t flux_std_db_column_execute(int64_t, void *);
extern int64_t flux_std_db_column_open(void *);
extern void * flux_std_db_column_query(int64_t, void *);
extern int64_t flux_std_db_column_row_count(int64_t, void *);
extern int64_t flux_std_db_column_scalar(int64_t, void *);
extern int64_t flux_std_db_doc_close(int64_t);
extern int64_t flux_std_db_doc_count(int64_t, void *);
extern int64_t flux_std_db_doc_delete(int64_t, void *, void *);
extern void * flux_std_db_doc_fetch(int64_t, void *, void *);
extern int64_t flux_std_db_doc_open(void *);
extern void * flux_std_db_doc_query(int64_t, void *, void *, void *);
extern void * flux_std_db_doc_store(int64_t, void *, void *);
extern void * flux_std_db_escape_string(void *);
extern int64_t flux_std_db_graph_close(int64_t);
extern int64_t flux_std_db_graph_execute(int64_t, void *);
extern int64_t flux_std_db_graph_node_count(int64_t, void *);
extern int64_t flux_std_db_graph_open(void *);
extern void * flux_std_db_graph_query(int64_t, void *);
extern int64_t flux_std_db_graph_rel_count(int64_t, void *);
extern int64_t flux_std_db_is_valid_record(void *, void *);
extern int64_t flux_std_db_kv_close(int64_t);
extern int64_t flux_std_db_kv_delete(int64_t, void *);
extern int64_t flux_std_db_kv_exists(int64_t, void *);
extern void * flux_std_db_kv_get(int64_t, void *);
extern int64_t flux_std_db_kv_open(void *, void *);
extern int64_t flux_std_db_kv_put(int64_t, void *, void *);
extern void * flux_std_db_sanitize_identifier(void *);
extern int64_t flux_std_db_sql_begin(int64_t);
extern int64_t flux_std_db_sql_changes(int64_t);
extern int64_t flux_std_db_sql_close(int64_t);
extern int64_t flux_std_db_sql_commit(int64_t);
extern int64_t flux_std_db_sql_execute(int64_t, void *, void *);
extern int64_t flux_std_db_sql_last_insert_id(int64_t);
extern int64_t flux_std_db_sql_open(void *);
extern void * flux_std_db_sql_query(int64_t, void *, void *);
extern int64_t flux_std_db_sql_rollback(int64_t);
extern int64_t flux_std_db_sql_table_exists(int64_t, void *);
extern int64_t flux_std_db_vector_close(int64_t);
extern int64_t flux_std_db_vector_count(int64_t);
extern int64_t flux_std_db_vector_delete(int64_t, int64_t);
extern int64_t flux_std_db_vector_insert(int64_t, int64_t, void *, void *);
extern int64_t flux_std_db_vector_open(void *, int64_t, void *);
extern void * flux_std_db_vector_search(int64_t, void *, int64_t);
extern void * flux_std_decompress_auto(void *);
extern void * flux_std_decompress_bzip2(void *);
extern void * flux_std_decompress_bzip2_safe(void *, void *);
extern void * flux_std_decompress_deflate(void *);
extern void * flux_std_decompress_deflate_safe(void *, void *);
extern void * flux_std_decompress_gzip(void *);
extern void * flux_std_decompress_gzip_safe(void *, void *);
extern void * flux_std_decompress_lzma(void *);
extern void * flux_std_decompress_lzma2(void *);
extern void * flux_std_decompress_lzma2_safe(void *, void *);
extern void * flux_std_decompress_lzma_safe(void *, void *);
extern void * flux_std_decompress_xz(void *);
extern void * flux_std_decompress_xz_safe(void *, void *);
extern void * flux_std_decompress_zlib(void *);
extern void * flux_std_decompress_zlib_safe(void *, void *);
extern void * flux_std_decompress_zstd(void *);
extern void * flux_std_decompress_zstd_safe(void *, void *);
extern void * flux_std_dsl_asm_assemble(int64_t, void *);
extern void * flux_std_dsl_asm_disassemble(int64_t, void *);
extern void * flux_std_dsl_asm_get_register_map(int64_t);
extern int64_t flux_std_dsl_asm_validate_registers(int64_t, void *);
extern int64_t flux_std_dsl_compile(void *, void *);
extern int64_t flux_std_dsl_create_lexer(void *);
extern int64_t flux_std_dsl_create_parser(int64_t, void *);
extern void * flux_std_dsl_dump_ast(void *);
extern void * flux_std_dsl_execute_inline(int64_t, void *, void *);
extern void * flux_std_dsl_find_ast_nodes(void *, void *);
extern void * flux_std_dsl_format_errors(void *, void *);
extern void * flux_std_dsl_generate_ast(int64_t, void *);
extern int64_t flux_std_dsl_get_asm_engine(void *);
extern void * flux_std_dsl_get_errors(int64_t, void *);
extern void * flux_std_dsl_get_lexer_tokens(int64_t);
extern int64_t flux_std_dsl_is_valid_syntax(int64_t, void *);
extern int64_t flux_std_dsl_set_instruction_limit(int64_t, int64_t);
extern int64_t flux_std_dsl_set_memory_limit(int64_t, int64_t);
extern int64_t flux_std_dsl_set_timeout(int64_t, int64_t);
extern void * flux_std_dsl_tokenize(int64_t, void *);
extern void * flux_std_dsl_transform_ast(void *, void *);
extern int64_t flux_std_file_crc32(void *);
extern void * flux_std_file_detect_type(void *);
extern void * flux_std_file_hmac_md5(void *, void *);
extern void * flux_std_file_hmac_sha256(void *, void *);
extern int64_t flux_std_file_is_binary(void *);
extern void * flux_std_file_magic_bytes(void *, int64_t);
extern void * flux_std_file_md5(void *);
extern void * flux_std_file_sha1(void *);
extern void * flux_std_file_sha256(void *);
extern void * flux_std_format_duration_ns(int64_t);
extern void * flux_std_get_current_time_ns_string(void);
extern int64_t flux_std_gfx_clear(int64_t, int64_t, int64_t, int64_t);
extern int64_t flux_std_gfx_draw_circle(int64_t, int64_t, int64_t, int64_t, int64_t, int64_t, int64_t);
extern int64_t flux_std_gfx_draw_line(int64_t, int64_t, int64_t, int64_t, int64_t, int64_t, int64_t, int64_t);
extern int64_t flux_std_gfx_draw_rect(int64_t, int64_t, int64_t, int64_t, int64_t, int64_t, int64_t, int64_t);
extern int64_t flux_std_gfx_draw_text(int64_t, int64_t, int64_t, void *, int64_t, int64_t, int64_t);
extern int64_t flux_std_gfx_event_key(void);
extern int64_t flux_std_gfx_event_poll(int64_t);
extern int64_t flux_std_gfx_event_x(void);
extern int64_t flux_std_gfx_event_y(void);
extern int64_t flux_std_gfx_export_html(int64_t, void *);
extern int64_t flux_std_gfx_fill_circle(int64_t, int64_t, int64_t, int64_t, int64_t, int64_t, int64_t);
extern int64_t flux_std_gfx_fill_rect(int64_t, int64_t, int64_t, int64_t, int64_t, int64_t, int64_t, int64_t);
extern int64_t flux_std_gfx_window_close(int64_t);
extern int64_t flux_std_gfx_window_closed(int64_t);
extern int64_t flux_std_gfx_window_create(int64_t, int64_t, void *);
extern int64_t flux_std_gfx_window_flush(int64_t);
extern int64_t flux_std_gfx_window_height(int64_t);
extern int64_t flux_std_gfx_window_wait(int64_t, int64_t);
extern int64_t flux_std_gfx_window_width(int64_t);
extern void * flux_std_hw_cpu_info(void);
extern void * flux_std_hw_cpu_isa(void);
extern void * flux_std_hw_disks(void);
extern void * flux_std_hw_gpu_devices(void);
extern void * flux_std_hw_mem_info(void);
extern void * flux_std_hw_net_adapters(void);
extern void * flux_std_hw_opt_flags(void *);
extern void * flux_std_hw_os_info(void);
extern void * flux_std_hw_usb_devices(void);
extern void * flux_std_io_append_file(void *, void *);
extern void * flux_std_io_append_lines(void *, void *);
extern int64_t flux_std_io_copy_file(void *, void *);
extern int64_t flux_std_io_create_dir(void *);
extern int64_t flux_std_io_file_size(void *);
extern int64_t flux_std_io_move_file(void *, void *);
extern void * flux_std_io_path_extension(void *);
extern void * flux_std_io_read_base64_file(void *);
extern void * flux_std_io_read_binary_file(void *);
extern void * flux_std_io_read_lines_simple(void *);
extern int64_t flux_std_io_remove_dir(void *);
extern void * flux_std_io_write_base64_file(void *, void *);
extern void * flux_std_io_write_binary_file(void *, void *);
extern void * flux_std_io_write_lines(void *, void *);
extern int64_t flux_std_net_http_delete(void *);
extern void * flux_std_net_http_get(void *);
extern int64_t flux_std_net_http_get_status(void *);
extern void * flux_std_net_http_post(void *, void *, void *);
extern void * flux_std_net_http_put(void *, void *, void *);
extern void * flux_std_net_http_status_text(int64_t);
extern int64_t flux_std_net_ip_is_loopback(void *);
extern int64_t flux_std_net_ip_is_private(void *);
extern int64_t flux_std_net_ip_is_v4(void *);
extern int64_t flux_std_net_ip_is_v6(void *);
extern int64_t flux_std_net_ip_is_valid(void *);
extern void * flux_std_net_local_ip(void);
extern int64_t flux_std_net_ping(void *);
extern int64_t flux_std_net_port_is_available(int64_t);
extern void * flux_std_net_resolve_host(void *);
extern void * flux_std_net_resolve_ip(void *);
extern int64_t flux_std_net_tcp_ping(void *, int64_t, int64_t);
extern void * flux_std_net_url_decode(void *);
extern void * flux_std_net_url_encode(void *);
extern void * flux_std_net_url_get_fragment(void *);
extern void * flux_std_net_url_get_host(void *);
extern void * flux_std_net_url_get_path(void *);
extern int64_t flux_std_net_url_get_port(void *);
extern void * flux_std_net_url_get_query(void *);
extern void * flux_std_net_url_get_scheme(void *);
extern int64_t flux_std_net_url_is_valid(void *);
extern void * flux_std_net_url_join(void *, void *);
extern void * flux_std_os_arch(void);
extern int64_t flux_std_os_chdir(void *);
extern int64_t flux_std_os_cpu_count(void);
extern void * flux_std_os_cwd(void);
extern void * flux_std_os_dir_separator(void);
extern void * flux_std_os_family(void);
extern void * flux_std_os_get_env(void *);
extern void * flux_std_os_get_env_or_default(void *, void *);
extern int64_t flux_std_os_get_parent_pid(void);
extern int64_t flux_std_os_get_pid(void);
extern int64_t flux_std_os_has_env(void *);
extern void * flux_std_os_home_dir(void);
extern void * flux_std_os_hostname(void);
extern void * flux_std_os_line_separator(void);
extern void * flux_std_os_list_env_simple(void);
extern int64_t flux_std_os_memory_free(void);
extern int64_t flux_std_os_memory_total(void);
extern void * flux_std_os_path_separator(void);
extern void * flux_std_os_platform(void);
extern int64_t flux_std_os_set_env(void *, void *);
extern int64_t flux_std_os_sleep(int64_t);
extern void * flux_std_os_temp_dir(void);
extern int64_t flux_std_os_unset_env(void *);
extern int64_t flux_std_os_uptime(void);
extern void * flux_std_os_user_name(void);
extern double flux_std_simd_dot_product(void *, void *, int64_t);
extern void * flux_std_simd_matrix_mul_2d(void *, void *, int64_t);
extern void * flux_std_simd_select(void *, void *, void *, int64_t);
extern void * flux_std_simd_vector_binop(void *, void *, int64_t, int64_t);
extern void * flux_std_simd_vector_clamp(void *, double, double, int64_t);
extern double flux_std_simd_vector_sum(void *, int64_t);
extern int64_t flux_std_thread_atomic_add(int64_t, int64_t);
extern int64_t flux_std_thread_atomic_cas(int64_t, int64_t, int64_t);
extern int64_t flux_std_thread_atomic_create(int64_t);
extern int64_t flux_std_thread_atomic_destroy(int64_t);
extern int64_t flux_std_thread_atomic_get(int64_t);
extern int64_t flux_std_thread_atomic_set(int64_t, int64_t);
extern int64_t flux_std_thread_current_id(void);
extern int64_t flux_std_thread_detach(int64_t);
extern int64_t flux_std_thread_hardware_concurrency(void);
extern int64_t flux_std_thread_is_alive(int64_t);
extern void * flux_std_thread_join(int64_t);
extern int64_t flux_std_thread_mutex_create(void);
extern int64_t flux_std_thread_mutex_destroy(int64_t);
extern int64_t flux_std_thread_mutex_lock(int64_t);
extern int64_t flux_std_thread_mutex_try_lock(int64_t);
extern int64_t flux_std_thread_mutex_unlock(int64_t);
extern int64_t flux_std_thread_sleep(int64_t);
extern int64_t flux_std_thread_spawn(void *, void *, void *);
extern int64_t flux_std_thread_wait_group_add(int64_t, int64_t);
extern int64_t flux_std_thread_wait_group_create(void);
extern int64_t flux_std_thread_wait_group_destroy(int64_t);
extern int64_t flux_std_thread_wait_group_done(int64_t);
extern int64_t flux_std_thread_wait_group_wait(int64_t);
extern int64_t flux_std_thread_yield(void);

/* ==============================================================================
 * Argument Marshaling Helpers & Typed ABI Trampolines
 * ============================================================================== */

typedef FvmVal (*FvmCustomFn)(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc);

typedef struct {
    const char *name;
    FvmCustomFn custom_fn;
    void       *c_fn;
    const char *asig;
    uint8_t     ret_tag;
    uint8_t     shape_id;
} FvmIntrinsicDesc;

static inline void *arg_as_ptr(const FvmVal *args, uint8_t argc, int idx) {
    if (idx >= argc) return NULL;
    return fvm_val_to_ptr(args[idx]);
}

static inline int64_t arg_as_i64(const FvmVal *args, uint8_t argc, int idx) {
    if (idx >= argc) return 0;
    return fvm_val_to_i64(args[idx]);
}

static inline double arg_as_f64(const FvmVal *args, uint8_t argc, int idx) {
    if (idx >= argc) return 0.0;
    return fvm_val_to_f64(args[idx]);
}

static inline int64_t arg_as_raw_v(const FvmVal *args, uint8_t argc, int idx) {
    if (idx >= argc) return 0;
    int64_t tag = 0;
    int64_t raw = fvm_val_to_rt_raw(args[idx], &tag);
    flux_set_last_tag(tag, raw);
    return raw;
}

static FvmVal wrap_ptr_ret(void *p, uint8_t ret_tag) {
    FvmVal v;
    memset(&v, 0, sizeof(v));
    if (ret_tag == FVM_VT_STRING) {
        v.tag = FVM_VT_STRING;
        v.as.ptr = p ? p : (void *)"";
        v.extra = (uint32_t)strlen((const char *)v.as.ptr);
        return v;
    }
    if (ret_tag == FVM_VT_LIST || ret_tag == FVM_VT_MAP || ret_tag == FVM_VT_SET) {
        v.tag = ret_tag;
        v.as.ptr = p;
        return v;
    }
    int64_t raw = (int64_t)(uintptr_t)p;
    int64_t lt = flux_get_last_tag(raw);
    return fvm_val_from_rt_raw(lt, raw);
}

static FvmVal wrap_i64_ret(int64_t r, uint8_t ret_tag) {
    if (ret_tag == FVM_VT_BOOL) return fvm_val_bool(r != 0);
    return fvm_val_int(r);
}

enum {

    SHAPE_D_PI = 1,
    SHAPE_D_PPI = 2,
    SHAPE_I_VOID = 3,
    SHAPE_I_I = 4,
    SHAPE_I_II = 5,
    SHAPE_I_III = 6,
    SHAPE_I_IIII = 7,
    SHAPE_I_IIIIIII = 8,
    SHAPE_I_IIIIIIII = 9,
    SHAPE_I_IIIPIII = 10,
    SHAPE_I_IIP = 11,
    SHAPE_I_IIPP = 12,
    SHAPE_I_IP = 13,
    SHAPE_I_IPP = 14,
    SHAPE_I_P = 15,
    SHAPE_I_PI = 16,
    SHAPE_I_PII = 17,
    SHAPE_I_PIP = 18,
    SHAPE_I_PP = 19,
    SHAPE_I_PPP = 20,
    SHAPE_P_VOID = 21,
    SHAPE_P_I = 22,
    SHAPE_P_IP = 23,
    SHAPE_P_IPI = 24,
    SHAPE_P_IPP = 25,
    SHAPE_P_IPPP = 26,
    SHAPE_P_P = 27,
    SHAPE_P_PDDI = 28,
    SHAPE_P_PI = 29,
    SHAPE_P_PP = 30,
    SHAPE_P_PPI = 31,
    SHAPE_P_PPII = 32,
    SHAPE_P_PPP = 33,
    SHAPE_P_PPPI = 34,
};

static FvmVal dispatch_table_intrinsic(const FvmIntrinsicDesc *d, const FvmVal *args, uint8_t argc) {
    void   *pa[8] = {0};
    int64_t ia[8] = {0};
    double  da[8] = {0};
    int fidx = 0;
    const char *s = d->asig;
    for (int k = 0; s[k] != '\0' && k < 8; k++) {
        char ch = s[k];
        if (ch >= '0' && ch <= '3') {
            ia[k] = (int64_t)(ch - '0');
        } else if (ch == 'p') {
            pa[k] = arg_as_ptr(args, argc, fidx++);
        } else if (ch == 'd') {
            da[k] = arg_as_f64(args, argc, fidx++);
        } else if (ch == 'v') {
            ia[k] = arg_as_raw_v(args, argc, fidx++);
        } else {
            ia[k] = arg_as_i64(args, argc, fidx++);
        }
    }

    switch (d->shape_id) {
        case SHAPE_D_PI: {
            typedef double (*FnT)(void *, int64_t);
            FnT fn = (FnT)d->c_fn;
            return fvm_val_float(fn(pa[0], ia[1]));
        }
        case SHAPE_D_PPI: {
            typedef double (*FnT)(void *, void *, int64_t);
            FnT fn = (FnT)d->c_fn;
            return fvm_val_float(fn(pa[0], pa[1], ia[2]));
        }
        case SHAPE_I_VOID: {
            typedef int64_t (*FnT)(void);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(), d->ret_tag);
        }
        case SHAPE_I_I: {
            typedef int64_t (*FnT)(int64_t);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(ia[0]), d->ret_tag);
        }
        case SHAPE_I_II: {
            typedef int64_t (*FnT)(int64_t, int64_t);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(ia[0], ia[1]), d->ret_tag);
        }
        case SHAPE_I_III: {
            typedef int64_t (*FnT)(int64_t, int64_t, int64_t);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(ia[0], ia[1], ia[2]), d->ret_tag);
        }
        case SHAPE_I_IIII: {
            typedef int64_t (*FnT)(int64_t, int64_t, int64_t, int64_t);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(ia[0], ia[1], ia[2], ia[3]), d->ret_tag);
        }
        case SHAPE_I_IIIIIII: {
            typedef int64_t (*FnT)(int64_t, int64_t, int64_t, int64_t, int64_t, int64_t, int64_t);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(ia[0], ia[1], ia[2], ia[3], ia[4], ia[5], ia[6]), d->ret_tag);
        }
        case SHAPE_I_IIIIIIII: {
            typedef int64_t (*FnT)(int64_t, int64_t, int64_t, int64_t, int64_t, int64_t, int64_t, int64_t);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(ia[0], ia[1], ia[2], ia[3], ia[4], ia[5], ia[6], ia[7]), d->ret_tag);
        }
        case SHAPE_I_IIIPIII: {
            typedef int64_t (*FnT)(int64_t, int64_t, int64_t, void *, int64_t, int64_t, int64_t);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(ia[0], ia[1], ia[2], pa[3], ia[4], ia[5], ia[6]), d->ret_tag);
        }
        case SHAPE_I_IIP: {
            typedef int64_t (*FnT)(int64_t, int64_t, void *);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(ia[0], ia[1], pa[2]), d->ret_tag);
        }
        case SHAPE_I_IIPP: {
            typedef int64_t (*FnT)(int64_t, int64_t, void *, void *);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(ia[0], ia[1], pa[2], pa[3]), d->ret_tag);
        }
        case SHAPE_I_IP: {
            typedef int64_t (*FnT)(int64_t, void *);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(ia[0], pa[1]), d->ret_tag);
        }
        case SHAPE_I_IPP: {
            typedef int64_t (*FnT)(int64_t, void *, void *);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(ia[0], pa[1], pa[2]), d->ret_tag);
        }
        case SHAPE_I_P: {
            typedef int64_t (*FnT)(void *);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(pa[0]), d->ret_tag);
        }
        case SHAPE_I_PI: {
            typedef int64_t (*FnT)(void *, int64_t);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(pa[0], ia[1]), d->ret_tag);
        }
        case SHAPE_I_PII: {
            typedef int64_t (*FnT)(void *, int64_t, int64_t);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(pa[0], ia[1], ia[2]), d->ret_tag);
        }
        case SHAPE_I_PIP: {
            typedef int64_t (*FnT)(void *, int64_t, void *);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(pa[0], ia[1], pa[2]), d->ret_tag);
        }
        case SHAPE_I_PP: {
            typedef int64_t (*FnT)(void *, void *);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(pa[0], pa[1]), d->ret_tag);
        }
        case SHAPE_I_PPP: {
            typedef int64_t (*FnT)(void *, void *, void *);
            FnT fn = (FnT)d->c_fn;
            return wrap_i64_ret(fn(pa[0], pa[1], pa[2]), d->ret_tag);
        }
        case SHAPE_P_VOID: {
            typedef void * (*FnT)(void);
            FnT fn = (FnT)d->c_fn;
            return wrap_ptr_ret(fn(), d->ret_tag);
        }
        case SHAPE_P_I: {
            typedef void * (*FnT)(int64_t);
            FnT fn = (FnT)d->c_fn;
            return wrap_ptr_ret(fn(ia[0]), d->ret_tag);
        }
        case SHAPE_P_IP: {
            typedef void * (*FnT)(int64_t, void *);
            FnT fn = (FnT)d->c_fn;
            return wrap_ptr_ret(fn(ia[0], pa[1]), d->ret_tag);
        }
        case SHAPE_P_IPI: {
            typedef void * (*FnT)(int64_t, void *, int64_t);
            FnT fn = (FnT)d->c_fn;
            return wrap_ptr_ret(fn(ia[0], pa[1], ia[2]), d->ret_tag);
        }
        case SHAPE_P_IPP: {
            typedef void * (*FnT)(int64_t, void *, void *);
            FnT fn = (FnT)d->c_fn;
            return wrap_ptr_ret(fn(ia[0], pa[1], pa[2]), d->ret_tag);
        }
        case SHAPE_P_IPPP: {
            typedef void * (*FnT)(int64_t, void *, void *, void *);
            FnT fn = (FnT)d->c_fn;
            return wrap_ptr_ret(fn(ia[0], pa[1], pa[2], pa[3]), d->ret_tag);
        }
        case SHAPE_P_P: {
            typedef void * (*FnT)(void *);
            FnT fn = (FnT)d->c_fn;
            return wrap_ptr_ret(fn(pa[0]), d->ret_tag);
        }
        case SHAPE_P_PDDI: {
            typedef void * (*FnT)(void *, double, double, int64_t);
            FnT fn = (FnT)d->c_fn;
            return wrap_ptr_ret(fn(pa[0], da[1], da[2], ia[3]), d->ret_tag);
        }
        case SHAPE_P_PI: {
            typedef void * (*FnT)(void *, int64_t);
            FnT fn = (FnT)d->c_fn;
            return wrap_ptr_ret(fn(pa[0], ia[1]), d->ret_tag);
        }
        case SHAPE_P_PP: {
            typedef void * (*FnT)(void *, void *);
            FnT fn = (FnT)d->c_fn;
            return wrap_ptr_ret(fn(pa[0], pa[1]), d->ret_tag);
        }
        case SHAPE_P_PPI: {
            typedef void * (*FnT)(void *, void *, int64_t);
            FnT fn = (FnT)d->c_fn;
            return wrap_ptr_ret(fn(pa[0], pa[1], ia[2]), d->ret_tag);
        }
        case SHAPE_P_PPII: {
            typedef void * (*FnT)(void *, void *, int64_t, int64_t);
            FnT fn = (FnT)d->c_fn;
            return wrap_ptr_ret(fn(pa[0], pa[1], ia[2], ia[3]), d->ret_tag);
        }
        case SHAPE_P_PPP: {
            typedef void * (*FnT)(void *, void *, void *);
            FnT fn = (FnT)d->c_fn;
            return wrap_ptr_ret(fn(pa[0], pa[1], pa[2]), d->ret_tag);
        }
        case SHAPE_P_PPPI: {
            typedef void * (*FnT)(void *, void *, void *, int64_t);
            FnT fn = (FnT)d->c_fn;
            return wrap_ptr_ret(fn(pa[0], pa[1], pa[2], ia[3]), d->ret_tag);
        }
        default:
            return fvm_val_nil();
    }
}

/* ==============================================================================
 * Custom Handlers for Special & Context-Aware Intrinsics (I/O, Service, DateTime)
 * ============================================================================== */

static FvmVal bi_print(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    for (uint8_t i = 0; i < argc; i++) {
        char *s = fvm_val_format(args[i]);
        fvm_ctx_print(ctx, s, strlen(s), false);
        free(s);
    }
    return fvm_val_nil();
}

static FvmVal bi_println(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    if (argc == 0) {
        fvm_ctx_print(ctx, "", 0, true);
        return fvm_val_nil();
    }
    for (uint8_t i = 0; i < argc; i++) {
        char *s = fvm_val_format(args[i]);
        fvm_ctx_print(ctx, s, strlen(s), (i + 1 == argc));
        free(s);
    }
    return fvm_val_nil();
}

static FvmVal bi_print_err(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    char *s = (argc >= 1) ? fvm_val_format(args[0]) : strdup("");
    fvm_ctx_print_err(ctx, s, strlen(s), true);
    free(s);
    return fvm_val_nil();
}

static FvmVal bi_input(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    if (argc >= 1) {
        char *p = fvm_val_format(args[0]);
        if (p[0] != '\0') fvm_ctx_print(ctx, p, strlen(p), false);
        free(p);
    }
    char *line = fvm_ctx_readline(ctx);
    return fvm_val_str_owned(line ? line : strdup(""));
}

static FvmVal bi_os_exit(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    int64_t code = (argc >= 1) ? fvm_val_to_i64(args[0]) : 0;
    ctx->exit_code = (int32_t)code;
    ctx->exited = true;
    return fvm_val_int(code);
}

static FvmVal bi_runtime_panic(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    char *msg = (argc >= 1) ? fvm_val_format(args[0]) : strdup("panic");
    fvm_ctx_print_err(ctx, "Runtime Panic: ", 15, false);
    fvm_ctx_print_err(ctx, msg, strlen(msg), true);
    free(msg);
    ctx->exit_code = 1;
    ctx->exited = true;
    return fvm_val_int(1);
}

static FvmVal bi_runtime_trap(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)args; (void)argc;
    fvm_ctx_print_err(ctx, "Runtime Trap triggered", 22, true);
    ctx->exit_code = 1;
    ctx->exited = true;
    return fvm_val_int(1);
}

static FvmVal bi_runtime_backend(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx; (void)args; (void)argc;
    return fvm_val_str_dup("vmr");
}

static FvmVal bi_runtime_compiler_version(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx; (void)args; (void)argc;
    char *s = flux_std_runtime_compiler_version();
    return fvm_val_str_dup(s ? s : "1.1.0");
}

static FvmVal bi_runtime_executable_path(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx; (void)args; (void)argc;
    char *s = flux_std_runtime_executable_path();
    return fvm_val_str_dup(s ? s : "fluxvm");
}

static FvmVal bi_runtime_get_args(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)args; (void)argc;
    void *lst = flux_list_build(0, 4);
    for (int i = 0; i < ctx->argc; i++) {
        const char *a = ctx->argv[i] ? ctx->argv[i] : "";
        lst = flux_list_push(lst, 4, (int64_t)(uintptr_t)a, a);
    }
    FvmVal v; memset(&v, 0, sizeof(v));
    v.tag = FVM_VT_LIST; v.as.ptr = lst;
    return v;
}

static FvmVal bi_runtime_alloc_mem(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx; (void)args; (void)argc;
    return fvm_val_int(flux_std_runtime_allocated_memory());
}

static FvmVal bi_runtime_heap_size(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx; (void)args; (void)argc;
    return fvm_val_int(flux_std_runtime_heap_size());
}

static FvmVal bi_runtime_pointer_of(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    void *p = (argc >= 1) ? fvm_val_to_ptr(args[0]) : NULL;
    return fvm_val_int(flux_std_runtime_pointer_of(p));
}

static FvmVal bi_runtime_stack_trace(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx; (void)args; (void)argc;
    void *lst = flux_std_runtime_stack_trace(flux_list_build, flux_list_push);
    FvmVal v; memset(&v, 0, sizeof(v));
    v.tag = FVM_VT_LIST; v.as.ptr = lst;
    return v;
}

static FvmVal bi_runtime_get_type_name(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    if (argc < 1) return fvm_val_str_dup("nil");
    FvmVal v = fvm_val_unwrap(args[0]);
    switch (v.tag) {
        case FVM_VT_BOOL:    return fvm_val_str_dup("bool");
        case FVM_VT_INT:     return fvm_val_str_dup("int64");
        case FVM_VT_FLOAT:   return fvm_val_str_dup("float64");
        case FVM_VT_STRING:  return fvm_val_str_dup("string");
        case FVM_VT_LIST:    return fvm_val_str_dup("list");
        case FVM_VT_MAP:     return fvm_val_str_dup("map");
        case FVM_VT_SET:     return fvm_val_str_dup("set");
        case FVM_VT_STRUCT:  return fvm_val_str_dup("struct");
        case FVM_VT_COMPLEX: return fvm_val_str_dup("complex");
        case FVM_VT_RANGE:   return fvm_val_str_dup("range");
        default:             return fvm_val_str_dup("data");
    }
}

static FvmVal bi_map_contains_key(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    if (argc < 2) return fvm_val_bool(false);
    void *m = fvm_val_to_ptr(args[0]);
    char *ks = fvm_val_format(args[1]);
    bool r = flux_map_contains_key(m, ks);
    free(ks);
    return fvm_val_bool(r);
}

static FvmVal bi_list_push_back(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    if (argc < 2) return (argc == 1) ? args[0] : fvm_val_nil();
    FvmVal lv = fvm_val_unwrap(args[0]);
    void *lp = lv.as.ptr;
    if (!lp) lp = flux_list_build(0, 0);
    int64_t tag = 0;
    int64_t raw = fvm_val_to_rt_raw(args[1], &tag);
    void *out = flux_list_push_tagged(lp, tag, raw);
    FvmVal r; memset(&r, 0, sizeof(r));
    r.tag = FVM_VT_LIST; r.as.ptr = out ? out : lp;
    return r;
}

static FvmVal bi_coll_len(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    if (argc < 1) return fvm_val_int(0);
    FvmVal v = fvm_val_unwrap(args[0]);
    if (v.tag == FVM_VT_STRING) {
        return fvm_val_int(v.as.ptr ? flux_str_utf8_len((const char *)v.as.ptr) : 0);
    }
    if (v.tag == FVM_VT_LIST || v.tag == FVM_VT_MAP || v.tag == FVM_VT_SET || v.tag == FVM_VT_STRUCT) {
        return fvm_val_int(v.as.ptr ? flux_collection_len(v.as.ptr) : 0);
    }
    if (v.tag == FVM_VT_RANGE && v.as.ptr) {
        FvmRange *rg = (FvmRange *)v.as.ptr;
        int64_t diff = rg->end - rg->start;
        return fvm_val_int((diff >= 0 ? diff : -diff) + 1);
    }
    return fvm_val_int(0);
}

static FvmVal bi_str_byte_len(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    if (argc < 1) return fvm_val_int(0);
    const char *s = (const char *)fvm_val_to_ptr(args[0]);
    return fvm_val_int(s ? (int64_t)strlen(s) : 0);
}

static FvmVal bi_str_join(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    if (argc < 2) return fvm_val_str_dup("");
    void *lp = fvm_val_to_ptr(args[0]);
    const char *sep = (const char *)fvm_val_to_ptr(args[1]);
    char *s = flux_str_join(lp, sep ? sep : "");
    return fvm_val_str_owned(s ? s : strdup(""));
}

static FvmVal bi_str_llvm_escape(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    const char *s = (argc >= 1) ? (const char *)fvm_val_to_ptr(args[0]) : "";
    char *r = flux_std_string_llvm_escape(s ? s : "");
    return fvm_val_str_owned(r ? r : strdup(""));
}

static FvmVal bi_set_to_list(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    void *p = (argc >= 1) ? fvm_val_to_ptr(args[0]) : NULL;
    FvmVal v; memset(&v, 0, sizeof(v));
    v.tag = FVM_VT_LIST; v.as.ptr = flux_set_to_list(p);
    return v;
}

static FvmVal bi_list_to_set(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    void *p = (argc >= 1) ? fvm_val_to_ptr(args[0]) : NULL;
    FvmVal v; memset(&v, 0, sizeof(v));
    v.tag = FVM_VT_SET; v.as.ptr = flux_list_to_set(p);
    return v;
}

static FvmVal bi_io_read_file(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    const char *p = (argc >= 1) ? (const char *)fvm_val_to_ptr(args[0]) : "";
    char *r = flux_std_io_read_file(p ? p : "");
    return fvm_val_str_owned(r ? r : strdup(""));
}

static FvmVal bi_io_write_file(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    const char *p = (argc >= 1) ? (const char *)fvm_val_to_ptr(args[0]) : "";
    const char *c = (argc >= 2) ? (const char *)fvm_val_to_ptr(args[1]) : "";
    char *r = flux_std_io_write_file(p ? p : "", c ? c : "");
    return fvm_val_str_owned(r ? r : strdup(""));
}

static FvmVal bi_io_read_hex_file(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    const char *p = (argc >= 1) ? (const char *)fvm_val_to_ptr(args[0]) : "";
    char *r = flux_std_io_read_hex_file(p ? p : "");
    return fvm_val_str_owned(r ? r : strdup(""));
}

static FvmVal bi_io_write_hex_file(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    const char *p = (argc >= 1) ? (const char *)fvm_val_to_ptr(args[0]) : "";
    const char *h = (argc >= 2) ? (const char *)fvm_val_to_ptr(args[1]) : "";
    char *r = flux_std_io_write_hex_file(p ? p : "", h ? h : "");
    return fvm_val_str_owned(r ? r : strdup(""));
}

static FvmVal bi_io_file_exists(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    const char *p = (argc >= 1) ? (const char *)fvm_val_to_ptr(args[0]) : "";
    return fvm_val_bool(flux_std_io_file_exists(p ? p : "") != 0);
}

static FvmVal bi_io_dir_exists(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    const char *p = (argc >= 1) ? (const char *)fvm_val_to_ptr(args[0]) : "";
    return fvm_val_bool(flux_std_io_dir_exists(p ? p : "") != 0);
}

static FvmVal bi_io_list_dir(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    const char *p = (argc >= 1) ? (const char *)fvm_val_to_ptr(args[0]) : ".";
    void *lst = flux_std_io_list_dir(p ? p : ".", flux_list_build, flux_list_push);
    FvmVal v; memset(&v, 0, sizeof(v));
    v.tag = FVM_VT_LIST; v.as.ptr = lst;
    return v;
}

static FvmVal bi_io_path_join(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    const char *a = (argc >= 1) ? (const char *)fvm_val_to_ptr(args[0]) : "";
    const char *b = (argc >= 2) ? (const char *)fvm_val_to_ptr(args[1]) : "";
    char *r = flux_std_io_path_join(a ? a : "", b ? b : "");
    return fvm_val_str_owned(r ? r : strdup(""));
}

static FvmVal bi_io_path_base(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    const char *a = (argc >= 1) ? (const char *)fvm_val_to_ptr(args[0]) : "";
    char *r = flux_std_io_path_base_name(a ? a : "");
    return fvm_val_str_owned(r ? r : strdup(""));
}

static FvmVal bi_io_path_dir(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    const char *a = (argc >= 1) ? (const char *)fvm_val_to_ptr(args[0]) : "";
    char *r = flux_std_io_path_dir_name(a ? a : "");
    return fvm_val_str_owned(r ? r : strdup(""));
}

static FvmVal bi_io_delete_file(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    const char *a = (argc >= 1) ? (const char *)fvm_val_to_ptr(args[0]) : "";
    return fvm_val_bool(flux_std_io_delete_file(a ? a : "") != 0);
}

static FvmVal bi_os_exec(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    const char *cmd = (argc >= 1) ? (const char *)fvm_val_to_ptr(args[0]) : "";
    return fvm_val_int(flux_std_os_exec(cmd ? cmd : ""));
}

static FvmVal bi_os_exec_output(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    const char *cmd = (argc >= 1) ? (const char *)fvm_val_to_ptr(args[0]) : "";
    char *r = flux_std_os_exec_output(cmd ? cmd : "");
    return fvm_val_str_owned(r ? r : strdup(""));
}

static FvmVal bi_identity(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    return (argc >= 1) ? args[0] : fvm_val_nil();
}

static const char *spy_row_elem_type(const flux_simd_row_t *row) {
    if (!row) return "data";
    switch (row->tag) {
        case 1: return "bool";
        case 2: return "int64";
        case 3: return "float64";
        case 4: return "string";
        case 5: return "list";
        case 6: return "map";
        case 7: return "set";
        default: return "int64";
    }
}

static FvmVal bi_spy(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    if (argc < 1) return fvm_val_nil();
    FvmVal u = fvm_val_unwrap(args[0]);
    const char *orig = "AST_EXPR";
    if (argc >= 2 && args[1].tag == FVM_VT_STRING && args[1].as.ptr && ((const char *)args[1].as.ptr)[0] != '\0') {
        orig = (const char *)args[1].as.ptr;
    }
    int64_t liveness = (argc >= 3) ? fvm_val_to_i64(args[2]) : 0;
    int64_t flags    = (argc >= 4) ? fvm_val_to_i64(args[3]) : 0;

    char line[512];
    snprintf(line, sizeof(line), "[SPY TELEMETRY - Origem: %s]", orig);
    fvm_ctx_print(ctx, line, strlen(line), true);

    char *val_s = fvm_val_format(u);
    if ((u.tag == FVM_VT_LIST || u.tag == FVM_VT_SET) && u.as.ptr) {
        const flux_simd_list_t *l1 = (const flux_simd_list_t *)u.as.ptr;
        int64_t d1 = l1->len;
        int64_t rk = 1;
        char shp[96];
        const char *elem_t = "data";
        snprintf(shp, sizeof(shp), "%lld", (long long)d1);
        if (d1 > 0 && l1->data_ptr) {
            const flux_simd_row_t *r1 = (const flux_simd_row_t *)(uintptr_t)l1->data_ptr;
            if (r1[0].tag == 5 && r1[0].val) {
                rk = 2;
                const flux_simd_list_t *l2 = (const flux_simd_list_t *)(uintptr_t)r1[0].val;
                int64_t d2 = l2->len;
                snprintf(shp, sizeof(shp), "%lld,%lld", (long long)d1, (long long)d2);
                if (d2 > 0 && l2->data_ptr) {
                    const flux_simd_row_t *r2 = (const flux_simd_row_t *)(uintptr_t)l2->data_ptr;
                    if (r2[0].tag == 5 && r2[0].val) {
                        rk = 3;
                        const flux_simd_list_t *l3 = (const flux_simd_list_t *)(uintptr_t)r2[0].val;
                        int64_t d3 = l3->len;
                        snprintf(shp, sizeof(shp), "%lld,%lld,%lld", (long long)d1, (long long)d2, (long long)d3);
                        if (d3 > 0 && l3->data_ptr) {
                            const flux_simd_row_t *r3 = (const flux_simd_row_t *)(uintptr_t)l3->data_ptr;
                            elem_t = spy_row_elem_type(&r3[0]);
                        }
                    } else {
                        elem_t = spy_row_elem_type(&r2[0]);
                    }
                }
            } else {
                elem_t = spy_row_elem_type(&r1[0]);
            }
        }
        snprintf(line, sizeof(line), "\xE2\x94\x9C\xE2\x94\x80 \xF0\x9F\x93\xA6 DADOS: %s | Rank %lld (Tensor[%s])", val_s, (long long)rk, shp);
        fvm_ctx_print(ctx, line, strlen(line), true);
        snprintf(line, sizeof(line), "\xE2\x94\x9C\xE2\x94\x80 \xF0\x9F\xA7\xA0 TIPAGEM: Tensor[%s] of %s", shp, elem_t);
        fvm_ctx_print(ctx, line, strlen(line), true);
    } else {
        const char *t_lbl = "None";
        switch (u.tag) {
            case FVM_VT_INT:     t_lbl = "Int64"; break;
            case FVM_VT_FLOAT:   t_lbl = "Float64"; break;
            case FVM_VT_STRING:  t_lbl = "String"; break;
            case FVM_VT_BOOL:    t_lbl = "Bool"; break;
            case FVM_VT_COMPLEX: t_lbl = "Complex"; break;
            case FVM_VT_MAP:
            case FVM_VT_STRUCT:  t_lbl = "Map"; break;
            default: break;
        }
        snprintf(line, sizeof(line), "\xE2\x94\x9C\xE2\x94\x80 \xF0\x9F\x93\xA6 DADOS: %s | Rank 0 (Escalar)", val_s);
        fvm_ctx_print(ctx, line, strlen(line), true);
        snprintf(line, sizeof(line), "\xE2\x94\x9C\xE2\x94\x80 \xF0\x9F\xA7\xA0 TIPAGEM: %s", t_lbl);
        fvm_ctx_print(ctx, line, strlen(line), true);
    }
    free(val_s);

    if (flags & 2) {
        const char *w = "\xE2\x94\x82  \xE2\x94\x94\xE2\x94\x80 Aviso de Opera\xC3\xA7\xC3\xA3o: Promo\xC3\xA7\xC3\xA3o Autom\xC3\xA1tica (Widening) detetada.";
        fvm_ctx_print(ctx, w, strlen(w), true);
    }
    if (flags & 1) {
        const char *hw = "\xE2\x94\x9C\xE2\x94\x80 \xE2\x9A\xA1 HARDWARE DISPATCH: CPU (Pipeline de Dataflow)";
        fvm_ctx_print(ctx, hw, strlen(hw), true);
    } else {
        const char *hw = "\xE2\x94\x9C\xE2\x94\x80 \xE2\x9A\xA1 HARDWARE DISPATCH: CPU (ALU Escalar padr\xC3\xA3o)";
        fvm_ctx_print(ctx, hw, strlen(hw), true);
    }
    snprintf(line, sizeof(line), "\xE2\x94\x94\xE2\x94\x80 \xF0\x9F\x92\xBE MEM\xC3\x93RIA: Liveness Out-Degree = %lld", (long long)liveness);
    fvm_ctx_print(ctx, line, strlen(line), true);
    if (liveness > 0) {
        const char *ac = "   \xE2\x94\x94\xE2\x94\x80 A\xC3\xA7\xC3\xA3o Pendente: Mem\xC3\xB3ria ser\xC3\xA1 preservada ap\xC3\xB3s a leitura (regra de imutabilidade).";
        fvm_ctx_print(ctx, ac, strlen(ac), true);
    } else {
        const char *ac = "   \xE2\x94\x94\xE2\x94\x80 A\xC3\xA7\xC3\xA3o Pendente: Mem\xC3\xB3ria ser\xC3\xA1 reciclada ap\xC3\xB3s o escopo.";
        fvm_ctx_print(ctx, ac, strlen(ac), true);
    }
    return args[0];
}

static FvmVal bi_cast_str(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    if (argc < 1) return fvm_val_str_dup("");
    return fvm_val_str_owned(fvm_val_format(args[0]));
}

static FvmVal bi_cast_int(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    return fvm_val_int(argc >= 1 ? fvm_val_to_i64(args[0]) : 0);
}

static FvmVal bi_cast_float(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    return fvm_val_float(argc >= 1 ? fvm_val_to_f64(args[0]) : 0.0);
}

static FvmVal bi_cast_bool(FvmExecCtx *ctx, const FvmVal *args, uint8_t argc) {
    (void)ctx;
    return fvm_val_bool(argc >= 1 ? fvm_val_to_bool(args[0]) : false);
}

/* DateTime custom wrappers */
#define DT_I0(nm, fn) static FvmVal nm(FvmExecCtx *c, const FvmVal *a, uint8_t n) { (void)c;(void)a;(void)n; return fvm_val_int(fn()); }
#define DT_I1(nm, fn) static FvmVal nm(FvmExecCtx *c, const FvmVal *a, uint8_t n) { (void)c; return fvm_val_int(fn(arg_as_i64(a,n,0))); }
#define DT_B1(nm, fn) static FvmVal nm(FvmExecCtx *c, const FvmVal *a, uint8_t n) { (void)c; return fvm_val_bool(fn(arg_as_i64(a,n,0)) != 0); }
#define DT_I2(nm, fn) static FvmVal nm(FvmExecCtx *c, const FvmVal *a, uint8_t n) { (void)c; return fvm_val_int(fn(arg_as_i64(a,n,0), arg_as_i64(a,n,1))); }
#define DT_B2(nm, fn) static FvmVal nm(FvmExecCtx *c, const FvmVal *a, uint8_t n) { (void)c; return fvm_val_bool(fn(arg_as_i64(a,n,0), arg_as_i64(a,n,1)) != 0); }
#define DT_I3(nm, fn) static FvmVal nm(FvmExecCtx *c, const FvmVal *a, uint8_t n) { (void)c; return fvm_val_int(fn(arg_as_i64(a,n,0), arg_as_i64(a,n,1), arg_as_i64(a,n,2))); }

DT_I0(bi_dt_now, flux_std_datetime_now)
DT_I0(bi_dt_today, flux_std_datetime_today)
DT_I0(bi_dt_time, flux_std_datetime_time)
DT_I0(bi_dt_mono_now, flux_std_datetime_monotonic_now)
DT_I1(bi_dt_mono_elap, flux_std_datetime_monotonic_elapsed)
DT_I3(bi_dt_create_date, flux_std_datetime_create_date)
DT_I3(bi_dt_create_time, flux_std_datetime_create_time)
static FvmVal bi_dt_create_time_full(FvmExecCtx *c, const FvmVal *a, uint8_t n) {
    (void)c;
    return fvm_val_int(flux_std_datetime_create_time_full(
        arg_as_i64(a,n,0), arg_as_i64(a,n,1), arg_as_i64(a,n,2),
        arg_as_i64(a,n,3), arg_as_i64(a,n,4), arg_as_i64(a,n,5)));
}
static FvmVal bi_dt_parse_iso(FvmExecCtx *c, const FvmVal *a, uint8_t n) {
    (void)c;
    const char *s = (const char *)arg_as_ptr(a, n, 0);
    return fvm_val_int(flux_std_datetime_parse_iso(s ? s : ""));
}
static FvmVal bi_dt_to_iso(FvmExecCtx *c, const FvmVal *a, uint8_t n) {
    (void)c;
    char *s = flux_std_datetime_to_iso(arg_as_i64(a, n, 0));
    return fvm_val_str_owned(s ? s : strdup(""));
}
static FvmVal bi_dt_format(FvmExecCtx *c, const FvmVal *a, uint8_t n) {
    (void)c;
    const char *pat = (const char *)arg_as_ptr(a, n, 1);
    char *s = flux_std_datetime_format(arg_as_i64(a, n, 0), pat ? pat : "");
    return fvm_val_str_owned(s ? s : strdup(""));
}
DT_I1(bi_dt_year, flux_std_datetime_year)
DT_I1(bi_dt_month, flux_std_datetime_month)
DT_I1(bi_dt_day, flux_std_datetime_day)
DT_I1(bi_dt_hour, flux_std_datetime_hour)
DT_I1(bi_dt_minute, flux_std_datetime_minute)
DT_I1(bi_dt_second, flux_std_datetime_second)
DT_I1(bi_dt_ms, flux_std_datetime_millisecond)
DT_I1(bi_dt_us, flux_std_datetime_microsecond)
DT_I1(bi_dt_ns, flux_std_datetime_nanosecond)
DT_I1(bi_dt_weekday, flux_std_datetime_weekday)
DT_I1(bi_dt_doy, flux_std_datetime_day_of_year)
DT_I1(bi_dt_dim, flux_std_datetime_days_in_month)
DT_I1(bi_dt_quarter, flux_std_datetime_quarter)
DT_B1(bi_dt_leap, flux_std_datetime_is_leap_year)
DT_B1(bi_dt_weekend, flux_std_datetime_is_weekend)
DT_I2(bi_dt_add_days, flux_std_datetime_add_days)
DT_I2(bi_dt_add_hours, flux_std_datetime_add_hours)
DT_I2(bi_dt_add_mins, flux_std_datetime_add_minutes)
DT_I2(bi_dt_add_secs, flux_std_datetime_add_seconds)
DT_I2(bi_dt_add_ms, flux_std_datetime_add_milliseconds)
DT_I2(bi_dt_add_us, flux_std_datetime_add_microseconds)
DT_I2(bi_dt_add_ns, flux_std_datetime_add_nanoseconds)
DT_I2(bi_dt_add_months, flux_std_datetime_add_months)
DT_I2(bi_dt_add_years, flux_std_datetime_add_years)
DT_B2(bi_dt_is_before, flux_std_datetime_is_before)
DT_B2(bi_dt_is_after, flux_std_datetime_is_after)
DT_I2(bi_dt_compare, flux_std_datetime_compare)
DT_I2(bi_dt_days_between, flux_std_datetime_days_between)
DT_I2(bi_dt_months_between, flux_std_datetime_months_between)
DT_I2(bi_dt_years_between, flux_std_datetime_years_between)
DT_I2(bi_dt_hours_between, flux_std_datetime_hours_between)
DT_I2(bi_dt_mins_between, flux_std_datetime_minutes_between)
DT_I2(bi_dt_secs_between, flux_std_datetime_seconds_between)
DT_I2(bi_dt_ms_between, flux_std_datetime_milliseconds_between)
DT_I2(bi_dt_us_between, flux_std_datetime_microseconds_between)
DT_I2(bi_dt_ns_between, flux_std_datetime_nanoseconds_between)
static FvmVal bi_dt_to_tz(FvmExecCtx *c, const FvmVal *a, uint8_t n) {
    (void)c;
    const char *tz = (const char *)arg_as_ptr(a, n, 1);
    char *s = flux_std_datetime_to_timezone(arg_as_i64(a, n, 0), tz ? tz : "UTC");
    return fvm_val_str_owned(s ? s : strdup(""));
}
static FvmVal bi_dt_to_local(FvmExecCtx *c, const FvmVal *a, uint8_t n) {
    (void)c;
    char *s = flux_std_datetime_to_local(arg_as_i64(a, n, 0));
    return fvm_val_str_owned(s ? s : strdup(""));
}
DT_I1(bi_dt_to_utc, flux_std_datetime_to_utc)
static FvmVal bi_dt_utc_off(FvmExecCtx *c, const FvmVal *a, uint8_t n) {
    (void)c;
    const char *tz = (const char *)arg_as_ptr(a, n, 1);
    return fvm_val_float(flux_std_datetime_utc_offset(arg_as_i64(a, n, 0), tz ? tz : "UTC"));
}
static FvmVal bi_dt_local_tz(FvmExecCtx *c, const FvmVal *a, uint8_t n) {
    (void)c; (void)a; (void)n;
    char *s = flux_std_datetime_local_timezone();
    return fvm_val_str_owned(s ? s : strdup("UTC"));
}
static FvmVal bi_dt_is_dst(FvmExecCtx *c, const FvmVal *a, uint8_t n) {
    (void)c;
    const char *tz = (const char *)arg_as_ptr(a, n, 1);
    return fvm_val_bool(flux_std_datetime_is_daylight_saving_time(arg_as_i64(a, n, 0), tz ? tz : "UTC") != 0);
}
static FvmVal bi_dt_dst_off(FvmExecCtx *c, const FvmVal *a, uint8_t n) {
    (void)c;
    const char *tz = (const char *)arg_as_ptr(a, n, 1);
    return fvm_val_float(flux_std_datetime_dst_offset(arg_as_i64(a, n, 0), tz ? tz : "UTC"));
}

/* ==============================================================================
 * Master Intrinsic Registry Table (Custom + 310 Table Intrinsics)
 * ============================================================================== */

static const FvmIntrinsicDesc g_intrinsics[] = {
    {"print", bi_print, NULL, "", 0, 0},
    {"println", bi_println, NULL, "", 0, 0},
    {"stdIoPrint", bi_print, NULL, "", 0, 0},
    {"stdIoPrintLn", bi_println, NULL, "", 0, 0},
    {"stdIoPrintErr", bi_print_err, NULL, "", 0, 0},
    {"input", bi_input, NULL, "", 0, 0},
    {"stdIoReadLine", bi_input, NULL, "", 0, 0},
    {"readLine", bi_input, NULL, "", 0, 0},
    {"readLn", bi_input, NULL, "", 0, 0},
    {"len", bi_coll_len, NULL, "", 0, 0},
    {"str", bi_cast_str, NULL, "", 0, 0},
    {"int", bi_cast_int, NULL, "", 0, 0},
    {"float", bi_cast_float, NULL, "", 0, 0},
    {"bool", bi_cast_bool, NULL, "", 0, 0},
    {"borrow", bi_identity, NULL, "", 0, 0},
    {"borrow_mut", bi_identity, NULL, "", 0, 0},
    {"move", bi_identity, NULL, "", 0, 0},
    {"copy", bi_identity, NULL, "", 0, 0},
    {"spy", bi_spy, NULL, "", 0, 0},
    {"stdSpy", bi_spy, NULL, "", 0, 0},

    {"stdMapContainsKey", bi_map_contains_key, NULL, "", 0, 0},
    {"stdListPushBack", bi_list_push_back, NULL, "", 0, 0},
    {"listPushBack", bi_list_push_back, NULL, "", 0, 0},
    {"stdCollectionLength", bi_coll_len, NULL, "", 0, 0},
    {"stdStringByteLength", bi_str_byte_len, NULL, "", 0, 0},
    {"stdStringJoin", bi_str_join, NULL, "", 0, 0},
    {"stdStringLlvmEscape", bi_str_llvm_escape, NULL, "", 0, 0},
    {"stdCollectionToList", bi_set_to_list, NULL, "", 0, 0},
    {"stdListToSet", bi_list_to_set, NULL, "", 0, 0},

    {"stdIoReadFile", bi_io_read_file, NULL, "", 0, 0},
    {"stdIoWriteFile", bi_io_write_file, NULL, "", 0, 0},
    {"stdIoReadHexFile", bi_io_read_hex_file, NULL, "", 0, 0},
    {"stdIoWriteHexFile", bi_io_write_hex_file, NULL, "", 0, 0},
    {"stdIoFileExists", bi_io_file_exists, NULL, "", 0, 0},
    {"stdIoDirExists", bi_io_dir_exists, NULL, "", 0, 0},
    {"stdIoListDir", bi_io_list_dir, NULL, "", 0, 0},
    {"stdIoPathJoin", bi_io_path_join, NULL, "", 0, 0},
    {"stdIoPathBaseName", bi_io_path_base, NULL, "", 0, 0},
    {"stdIoPathDirName", bi_io_path_dir, NULL, "", 0, 0},
    {"stdIoDeleteFile", bi_io_delete_file, NULL, "", 0, 0},
    {"stdOsExec", bi_os_exec, NULL, "", 0, 0},
    {"stdOsExecOutput", bi_os_exec_output, NULL, "", 0, 0},
    {"stdOsExit", bi_os_exit, NULL, "", 0, 0},
    {"stdRuntimeGetArgs", bi_runtime_get_args, NULL, "", 0, 0},
    {"stdRuntimeBackend", bi_runtime_backend, NULL, "", 0, 0},
    {"stdRuntimeCompilerVersion", bi_runtime_compiler_version, NULL, "", 0, 0},
    {"stdRuntimeExecutablePath", bi_runtime_executable_path, NULL, "", 0, 0},
    {"stdRuntimeAllocatedMemory", bi_runtime_alloc_mem, NULL, "", 0, 0},
    {"stdRuntimeHeapSize", bi_runtime_heap_size, NULL, "", 0, 0},
    {"stdRuntimePointerOf", bi_runtime_pointer_of, NULL, "", 0, 0},
    {"stdRuntimeStackTrace", bi_runtime_stack_trace, NULL, "", 0, 0},
    {"stdRuntimePanic", bi_runtime_panic, NULL, "", 0, 0},
    {"stdRuntimeTrap", bi_runtime_trap, NULL, "", 0, 0},
    {"stdRuntimeGetTypeName", bi_runtime_get_type_name, NULL, "", 0, 0},

    {"stdDateTimeNow", bi_dt_now, NULL, "", 0, 0},
    {"stdDateTimeToday", bi_dt_today, NULL, "", 0, 0},
    {"stdDateTimeTime", bi_dt_time, NULL, "", 0, 0},
    {"stdDateTimeMonotonicNow", bi_dt_mono_now, NULL, "", 0, 0},
    {"stdDateTimeMonotonicElapsed", bi_dt_mono_elap, NULL, "", 0, 0},
    {"stdDateTimeCreateDate", bi_dt_create_date, NULL, "", 0, 0},
    {"stdDateTimeCreateTime", bi_dt_create_time, NULL, "", 0, 0},
    {"stdDateTimeCreateTimeFull", bi_dt_create_time_full, NULL, "", 0, 0},
    {"stdDateTimeParseIso", bi_dt_parse_iso, NULL, "", 0, 0},
    {"stdDateTimeToIso", bi_dt_to_iso, NULL, "", 0, 0},
    {"stdDateTimeFormat", bi_dt_format, NULL, "", 0, 0},
    {"stdDateTimeYear", bi_dt_year, NULL, "", 0, 0},
    {"stdDateTimeMonth", bi_dt_month, NULL, "", 0, 0},
    {"stdDateTimeDay", bi_dt_day, NULL, "", 0, 0},
    {"stdDateTimeHour", bi_dt_hour, NULL, "", 0, 0},
    {"stdDateTimeMinute", bi_dt_minute, NULL, "", 0, 0},
    {"stdDateTimeSecond", bi_dt_second, NULL, "", 0, 0},
    {"stdDateTimeMillisecond", bi_dt_ms, NULL, "", 0, 0},
    {"stdDateTimeMicrosecond", bi_dt_us, NULL, "", 0, 0},
    {"stdDateTimeNanosecond", bi_dt_ns, NULL, "", 0, 0},
    {"stdDateTimeWeekday", bi_dt_weekday, NULL, "", 0, 0},
    {"stdDateTimeDayOfYear", bi_dt_doy, NULL, "", 0, 0},
    {"stdDateTimeDaysInMonth", bi_dt_dim, NULL, "", 0, 0},
    {"stdDateTimeQuarter", bi_dt_quarter, NULL, "", 0, 0},
    {"stdDateTimeIsLeapYear", bi_dt_leap, NULL, "", 0, 0},
    {"stdDateTimeIsWeekend", bi_dt_weekend, NULL, "", 0, 0},
    {"stdDateTimeAddDays", bi_dt_add_days, NULL, "", 0, 0},
    {"stdDateTimeAddHours", bi_dt_add_hours, NULL, "", 0, 0},
    {"stdDateTimeAddMinutes", bi_dt_add_mins, NULL, "", 0, 0},
    {"stdDateTimeAddSeconds", bi_dt_add_secs, NULL, "", 0, 0},
    {"stdDateTimeAddMilliseconds", bi_dt_add_ms, NULL, "", 0, 0},
    {"stdDateTimeAddMicroseconds", bi_dt_add_us, NULL, "", 0, 0},
    {"stdDateTimeAddNanoseconds", bi_dt_add_ns, NULL, "", 0, 0},
    {"stdDateTimeAddMonths", bi_dt_add_months, NULL, "", 0, 0},
    {"stdDateTimeAddYears", bi_dt_add_years, NULL, "", 0, 0},
    {"stdDateTimeIsBefore", bi_dt_is_before, NULL, "", 0, 0},
    {"stdDateTimeIsAfter", bi_dt_is_after, NULL, "", 0, 0},
    {"stdDateTimeCompare", bi_dt_compare, NULL, "", 0, 0},
    {"stdDateTimeDaysBetween", bi_dt_days_between, NULL, "", 0, 0},
    {"stdDateTimeMonthsBetween", bi_dt_months_between, NULL, "", 0, 0},
    {"stdDateTimeYearsBetween", bi_dt_years_between, NULL, "", 0, 0},
    {"stdDateTimeHoursBetween", bi_dt_hours_between, NULL, "", 0, 0},
    {"stdDateTimeMinutesBetween", bi_dt_mins_between, NULL, "", 0, 0},
    {"stdDateTimeSecondsBetween", bi_dt_secs_between, NULL, "", 0, 0},
    {"stdDateTimeMillisecondsBetween", bi_dt_ms_between, NULL, "", 0, 0},
    {"stdDateTimeMicrosecondsBetween", bi_dt_us_between, NULL, "", 0, 0},
    {"stdDateTimeNanosecondsBetween", bi_dt_ns_between, NULL, "", 0, 0},
    {"stdDateTimeToTimeZone", bi_dt_to_tz, NULL, "", 0, 0},
    {"stdDateTimeToLocal", bi_dt_to_local, NULL, "", 0, 0},
    {"stdDateTimeToUtc", bi_dt_to_utc, NULL, "", 0, 0},
    {"stdDateTimeUtcOffset", bi_dt_utc_off, NULL, "", 0, 0},
    {"stdDateTimeLocalTimeZone", bi_dt_local_tz, NULL, "", 0, 0},
    {"stdDateTimeIsDaylightSavingTime", bi_dt_is_dst, NULL, "", 0, 0},
    {"stdDateTimeDstOffset", bi_dt_dst_off, NULL, "", 0, 0},

    /* 310 Table Intrinsics from LlvmBackend.fdsl */

    {"stdArchiveCreate7z", NULL, (void *)flux_std_archive_create_7z, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdArchiveDetectFormat", NULL, (void *)flux_std_archive_detect_format, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdArchiveExtract7z", NULL, (void *)flux_std_archive_extract_7z, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdArchiveExtractFile", NULL, (void *)flux_std_archive_extract_file, "ppp", FVM_VT_BOOL, SHAPE_I_PPP},
    {"stdArchiveExtractRar", NULL, (void *)flux_std_archive_extract_rar, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdArchiveExtractTar", NULL, (void *)flux_std_archive_extract_tar, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdArchiveExtractTarBz2", NULL, (void *)flux_std_archive_extract_tar_bz2, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdArchiveExtractTarGz", NULL, (void *)flux_std_archive_extract_tar_gz, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdArchiveExtractTarXz", NULL, (void *)flux_std_archive_extract_tar_xz, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdArchiveExtractTarZst", NULL, (void *)flux_std_archive_extract_tar_zst, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdArchiveIsArchive", NULL, (void *)flux_std_archive_is_archive, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdArchiveListFiles", NULL, (void *)flux_std_archive_list_files_simple, "p", FVM_VT_LIST, SHAPE_P_P},
    {"stdArchiveTar", NULL, (void *)flux_std_archive_tar, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdArchiveTarBz2", NULL, (void *)flux_std_archive_tar_bz2, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdArchiveTarGz", NULL, (void *)flux_std_archive_tar_gz, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdArchiveTarXz", NULL, (void *)flux_std_archive_tar_xz, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdArchiveTarZst", NULL, (void *)flux_std_archive_tar_zst, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdArchiveUnzip", NULL, (void *)flux_std_archive_unzip, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdArchiveZip", NULL, (void *)flux_std_archive_zip, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdChannelCapacity", NULL, (void *)flux_std_channel_capacity, "i", FVM_VT_INT, SHAPE_I_I},
    {"stdChannelClose", NULL, (void *)flux_std_channel_close, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdChannelCreate", NULL, (void *)flux_std_channel_create, "0", FVM_VT_MAP, SHAPE_P_I},
    {"stdChannelCreateWithCapacity", NULL, (void *)flux_std_channel_create, "i", FVM_VT_MAP, SHAPE_P_I},
    {"stdChannelIsClosed", NULL, (void *)flux_std_channel_is_closed, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdChannelIsEmpty", NULL, (void *)flux_std_channel_is_empty, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdChannelLength", NULL, (void *)flux_std_channel_length, "i", FVM_VT_INT, SHAPE_I_I},
    {"stdChannelRecv", NULL, (void *)flux_std_channel_recv, "i", FVM_VT_NIL, SHAPE_P_I},
    {"stdChannelSend", NULL, (void *)flux_std_channel_send, "ip", FVM_VT_BOOL, SHAPE_I_IP},
    {"stdChannelTryRecv", NULL, (void *)flux_std_channel_try_recv, "i", FVM_VT_MAP, SHAPE_P_I},
    {"stdChannelTrySend", NULL, (void *)flux_std_channel_try_send, "ip", FVM_VT_BOOL, SHAPE_I_IP},
    {"stdCollectionClearAll", NULL, (void *)flux_collection_clear_all, "p", FVM_VT_SET, SHAPE_P_P},
    {"stdCollectionContains", NULL, (void *)flux_collection_contains, "pv", FVM_VT_BOOL, SHAPE_I_PI},
    {"stdCollectionIsEmpty", NULL, (void *)flux_collection_is_empty, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdCollectionToSet", NULL, (void *)flux_list_to_set, "p", FVM_VT_SET, SHAPE_P_P},
    {"stdCompressBzip2", NULL, (void *)flux_std_compress_bzip2, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdCompressBzip2Level", NULL, (void *)flux_std_compress_bzip2_level, "pi", FVM_VT_STRING, SHAPE_P_PI},
    {"stdCompressDeflate", NULL, (void *)flux_std_compress_deflate, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdCompressDeflateLevel", NULL, (void *)flux_std_compress_deflate_level, "pi", FVM_VT_STRING, SHAPE_P_PI},
    {"stdCompressDetectFormat", NULL, (void *)flux_std_compress_detect_format, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdCompressEstimateDecompressedSize", NULL, (void *)flux_std_compress_estimate_decompressed_size, "p", FVM_VT_INT, SHAPE_I_P},
    {"stdCompressGzip", NULL, (void *)flux_std_compress_gzip, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdCompressGzipCrc32", NULL, (void *)flux_std_compress_gzip_crc32, "p", FVM_VT_INT, SHAPE_I_P},
    {"stdCompressGzipLevel", NULL, (void *)flux_std_compress_gzip_level, "pi", FVM_VT_STRING, SHAPE_P_PI},
    {"stdCompressGzipTimestamp", NULL, (void *)flux_std_compress_gzip_timestamp, "p", FVM_VT_INT, SHAPE_I_P},
    {"stdCompressIsBzip2", NULL, (void *)flux_std_compress_is_bzip2, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdCompressIsDeflate", NULL, (void *)flux_std_compress_is_deflate, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdCompressIsEffective", NULL, (void *)flux_std_compress_is_effective, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdCompressIsFormatSupported", NULL, (void *)flux_std_compress_is_format_supported, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdCompressIsGzip", NULL, (void *)flux_std_compress_is_gzip, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdCompressIsLzma", NULL, (void *)flux_std_compress_is_lzma, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdCompressIsXz", NULL, (void *)flux_std_compress_is_xz, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdCompressIsZlib", NULL, (void *)flux_std_compress_is_zlib, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdCompressIsZstd", NULL, (void *)flux_std_compress_is_zstd, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdCompressLzma", NULL, (void *)flux_std_compress_lzma, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdCompressLzma2", NULL, (void *)flux_std_compress_lzma2, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdCompressLzma2Level", NULL, (void *)flux_std_compress_lzma2_level, "pi", FVM_VT_STRING, SHAPE_P_PI},
    {"stdCompressLzmaLevel", NULL, (void *)flux_std_compress_lzma_level, "pi", FVM_VT_STRING, SHAPE_P_PI},
    {"stdCompressStats", NULL, (void *)flux_std_compress_stats, "pp", FVM_VT_MAP, SHAPE_P_PP},
    {"stdCompressXz", NULL, (void *)flux_std_compress_xz, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdCompressXzLevel", NULL, (void *)flux_std_compress_xz_level, "pi", FVM_VT_STRING, SHAPE_P_PI},
    {"stdCompressZlib", NULL, (void *)flux_std_compress_zlib, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdCompressZlibAdler32", NULL, (void *)flux_std_compress_zlib_adler32, "p", FVM_VT_INT, SHAPE_I_P},
    {"stdCompressZlibLevel", NULL, (void *)flux_std_compress_zlib_level, "pi", FVM_VT_STRING, SHAPE_P_PI},
    {"stdCompressZstd", NULL, (void *)flux_std_compress_zstd, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdCompressZstdFrameSize", NULL, (void *)flux_std_compress_zstd_frame_size, "p", FVM_VT_INT, SHAPE_I_P},
    {"stdCompressZstdLevel", NULL, (void *)flux_std_compress_zstd_level, "pi", FVM_VT_STRING, SHAPE_P_PI},
    {"stdDatetimeNow", NULL, (void *)flux_std_datetime_now, "", FVM_VT_INT, SHAPE_I_VOID},
    {"stdDbColumnClose", NULL, (void *)flux_std_db_column_close, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdDbColumnExecute", NULL, (void *)flux_std_db_column_execute, "ip", FVM_VT_BOOL, SHAPE_I_IP},
    {"stdDbColumnOpen", NULL, (void *)flux_std_db_column_open, "p", FVM_VT_INT, SHAPE_I_P},
    {"stdDbColumnQuery", NULL, (void *)flux_std_db_column_query, "ip", FVM_VT_LIST, SHAPE_P_IP},
    {"stdDbColumnRowCount", NULL, (void *)flux_std_db_column_row_count, "ip", FVM_VT_INT, SHAPE_I_IP},
    {"stdDbColumnScalar", NULL, (void *)flux_std_db_column_scalar, "ip", FVM_VT_INT, SHAPE_I_IP},
    {"stdDbDocClose", NULL, (void *)flux_std_db_doc_close, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdDbDocCount", NULL, (void *)flux_std_db_doc_count, "ip", FVM_VT_INT, SHAPE_I_IP},
    {"stdDbDocDelete", NULL, (void *)flux_std_db_doc_delete, "ipp", FVM_VT_BOOL, SHAPE_I_IPP},
    {"stdDbDocFetch", NULL, (void *)flux_std_db_doc_fetch, "ipp", FVM_VT_MAP, SHAPE_P_IPP},
    {"stdDbDocOpen", NULL, (void *)flux_std_db_doc_open, "p", FVM_VT_INT, SHAPE_I_P},
    {"stdDbDocQuery", NULL, (void *)flux_std_db_doc_query, "ippp", FVM_VT_LIST, SHAPE_P_IPPP},
    {"stdDbDocStore", NULL, (void *)flux_std_db_doc_store, "ipp", FVM_VT_STRING, SHAPE_P_IPP},
    {"stdDbEscapeString", NULL, (void *)flux_std_db_escape_string, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdDbGraphClose", NULL, (void *)flux_std_db_graph_close, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdDbGraphExecute", NULL, (void *)flux_std_db_graph_execute, "ip", FVM_VT_BOOL, SHAPE_I_IP},
    {"stdDbGraphNodeCount", NULL, (void *)flux_std_db_graph_node_count, "ip", FVM_VT_INT, SHAPE_I_IP},
    {"stdDbGraphOpen", NULL, (void *)flux_std_db_graph_open, "p", FVM_VT_INT, SHAPE_I_P},
    {"stdDbGraphQuery", NULL, (void *)flux_std_db_graph_query, "ip", FVM_VT_LIST, SHAPE_P_IP},
    {"stdDbGraphRelCount", NULL, (void *)flux_std_db_graph_rel_count, "ip", FVM_VT_INT, SHAPE_I_IP},
    {"stdDbIsValidRecord", NULL, (void *)flux_std_db_is_valid_record, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdDbKvClose", NULL, (void *)flux_std_db_kv_close, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdDbKvDelete", NULL, (void *)flux_std_db_kv_delete, "ip", FVM_VT_BOOL, SHAPE_I_IP},
    {"stdDbKvExists", NULL, (void *)flux_std_db_kv_exists, "ip", FVM_VT_BOOL, SHAPE_I_IP},
    {"stdDbKvGet", NULL, (void *)flux_std_db_kv_get, "ip", FVM_VT_STRING, SHAPE_P_IP},
    {"stdDbKvOpen", NULL, (void *)flux_std_db_kv_open, "pp", FVM_VT_INT, SHAPE_I_PP},
    {"stdDbKvPut", NULL, (void *)flux_std_db_kv_put, "ipp", FVM_VT_BOOL, SHAPE_I_IPP},
    {"stdDbSanitizeIdentifier", NULL, (void *)flux_std_db_sanitize_identifier, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdDbSqlBegin", NULL, (void *)flux_std_db_sql_begin, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdDbSqlChanges", NULL, (void *)flux_std_db_sql_changes, "i", FVM_VT_INT, SHAPE_I_I},
    {"stdDbSqlClose", NULL, (void *)flux_std_db_sql_close, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdDbSqlCommit", NULL, (void *)flux_std_db_sql_commit, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdDbSqlExecute", NULL, (void *)flux_std_db_sql_execute, "ipp", FVM_VT_BOOL, SHAPE_I_IPP},
    {"stdDbSqlLastInsertId", NULL, (void *)flux_std_db_sql_last_insert_id, "i", FVM_VT_INT, SHAPE_I_I},
    {"stdDbSqlOpen", NULL, (void *)flux_std_db_sql_open, "p", FVM_VT_INT, SHAPE_I_P},
    {"stdDbSqlQuery", NULL, (void *)flux_std_db_sql_query, "ipp", FVM_VT_LIST, SHAPE_P_IPP},
    {"stdDbSqlRollback", NULL, (void *)flux_std_db_sql_rollback, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdDbSqlTableExists", NULL, (void *)flux_std_db_sql_table_exists, "ip", FVM_VT_BOOL, SHAPE_I_IP},
    {"stdDbVectorClose", NULL, (void *)flux_std_db_vector_close, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdDbVectorCount", NULL, (void *)flux_std_db_vector_count, "i", FVM_VT_INT, SHAPE_I_I},
    {"stdDbVectorDelete", NULL, (void *)flux_std_db_vector_delete, "ii", FVM_VT_BOOL, SHAPE_I_II},
    {"stdDbVectorInsert", NULL, (void *)flux_std_db_vector_insert, "iipp", FVM_VT_BOOL, SHAPE_I_IIPP},
    {"stdDbVectorOpen", NULL, (void *)flux_std_db_vector_open, "pip", FVM_VT_INT, SHAPE_I_PIP},
    {"stdDbVectorSearch", NULL, (void *)flux_std_db_vector_search, "ipi", FVM_VT_LIST, SHAPE_P_IPI},
    {"stdDecompressAuto", NULL, (void *)flux_std_decompress_auto, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdDecompressBzip2", NULL, (void *)flux_std_decompress_bzip2, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdDecompressBzip2Safe", NULL, (void *)flux_std_decompress_bzip2_safe, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdDecompressDeflate", NULL, (void *)flux_std_decompress_deflate, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdDecompressDeflateSafe", NULL, (void *)flux_std_decompress_deflate_safe, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdDecompressGzip", NULL, (void *)flux_std_decompress_gzip, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdDecompressGzipSafe", NULL, (void *)flux_std_decompress_gzip_safe, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdDecompressLzma", NULL, (void *)flux_std_decompress_lzma, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdDecompressLzma2", NULL, (void *)flux_std_decompress_lzma2, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdDecompressLzma2Safe", NULL, (void *)flux_std_decompress_lzma2_safe, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdDecompressLzmaSafe", NULL, (void *)flux_std_decompress_lzma_safe, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdDecompressXz", NULL, (void *)flux_std_decompress_xz, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdDecompressXzSafe", NULL, (void *)flux_std_decompress_xz_safe, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdDecompressZlib", NULL, (void *)flux_std_decompress_zlib, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdDecompressZlibSafe", NULL, (void *)flux_std_decompress_zlib_safe, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdDecompressZstd", NULL, (void *)flux_std_decompress_zstd, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdDecompressZstdSafe", NULL, (void *)flux_std_decompress_zstd_safe, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdDslAsmAssemble", NULL, (void *)flux_std_dsl_asm_assemble, "ip", FVM_VT_LIST, SHAPE_P_IP},
    {"stdDslAsmDisassemble", NULL, (void *)flux_std_dsl_asm_disassemble, "ip", FVM_VT_STRING, SHAPE_P_IP},
    {"stdDslAsmGetRegisterMap", NULL, (void *)flux_std_dsl_asm_get_register_map, "i", FVM_VT_MAP, SHAPE_P_I},
    {"stdDslAsmValidateRegisters", NULL, (void *)flux_std_dsl_asm_validate_registers, "ip", FVM_VT_BOOL, SHAPE_I_IP},
    {"stdDslCompile", NULL, (void *)flux_std_dsl_compile, "pp", FVM_VT_INT, SHAPE_I_PP},
    {"stdDslCreateLexer", NULL, (void *)flux_std_dsl_create_lexer, "p", FVM_VT_INT, SHAPE_I_P},
    {"stdDslCreateParser", NULL, (void *)flux_std_dsl_create_parser, "ip", FVM_VT_INT, SHAPE_I_IP},
    {"stdDslDumpAst", NULL, (void *)flux_std_dsl_dump_ast, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdDslExecuteInline", NULL, (void *)flux_std_dsl_execute_inline, "ipp", FVM_VT_MAP, SHAPE_P_IPP},
    {"stdDslFindAstNodes", NULL, (void *)flux_std_dsl_find_ast_nodes, "pp", FVM_VT_LIST, SHAPE_P_PP},
    {"stdDslFormatErrors", NULL, (void *)flux_std_dsl_format_errors, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdDslGenerateAst", NULL, (void *)flux_std_dsl_generate_ast, "ip", FVM_VT_MAP, SHAPE_P_IP},
    {"stdDslGetAsmEngine", NULL, (void *)flux_std_dsl_get_asm_engine, "p", FVM_VT_INT, SHAPE_I_P},
    {"stdDslGetErrors", NULL, (void *)flux_std_dsl_get_errors, "ip", FVM_VT_LIST, SHAPE_P_IP},
    {"stdDslGetLexerTokens", NULL, (void *)flux_std_dsl_get_lexer_tokens, "i", FVM_VT_LIST, SHAPE_P_I},
    {"stdDslIsValidSyntax", NULL, (void *)flux_std_dsl_is_valid_syntax, "ip", FVM_VT_BOOL, SHAPE_I_IP},
    {"stdDslSetInstructionLimit", NULL, (void *)flux_std_dsl_set_instruction_limit, "ii", FVM_VT_BOOL, SHAPE_I_II},
    {"stdDslSetMemoryLimit", NULL, (void *)flux_std_dsl_set_memory_limit, "ii", FVM_VT_BOOL, SHAPE_I_II},
    {"stdDslSetTimeout", NULL, (void *)flux_std_dsl_set_timeout, "ii", FVM_VT_BOOL, SHAPE_I_II},
    {"stdDslTokenize", NULL, (void *)flux_std_dsl_tokenize, "ip", FVM_VT_LIST, SHAPE_P_IP},
    {"stdDslTransformAst", NULL, (void *)flux_std_dsl_transform_ast, "pp", FVM_VT_MAP, SHAPE_P_PP},
    {"stdFileCrc32", NULL, (void *)flux_std_file_crc32, "p", FVM_VT_INT, SHAPE_I_P},
    {"stdFileDetectType", NULL, (void *)flux_std_file_detect_type, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdFileHmacMd5", NULL, (void *)flux_std_file_hmac_md5, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdFileHmacSha256", NULL, (void *)flux_std_file_hmac_sha256, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdFileIsBinary", NULL, (void *)flux_std_file_is_binary, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdFileMagicBytes", NULL, (void *)flux_std_file_magic_bytes, "pi", FVM_VT_STRING, SHAPE_P_PI},
    {"stdFileMd5", NULL, (void *)flux_std_file_md5, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdFileSha1", NULL, (void *)flux_std_file_sha1, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdFileSha256", NULL, (void *)flux_std_file_sha256, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdFormatDurationNs", NULL, (void *)flux_std_format_duration_ns, "i", FVM_VT_STRING, SHAPE_P_I},
    {"stdGetCurrentTimeNsString", NULL, (void *)flux_std_get_current_time_ns_string, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdGfxClear", NULL, (void *)flux_std_gfx_clear, "iiii", FVM_VT_BOOL, SHAPE_I_IIII},
    {"stdGfxDrawCircle", NULL, (void *)flux_std_gfx_draw_circle, "iiiiiii", FVM_VT_BOOL, SHAPE_I_IIIIIII},
    {"stdGfxDrawLine", NULL, (void *)flux_std_gfx_draw_line, "iiiiiiii", FVM_VT_BOOL, SHAPE_I_IIIIIIII},
    {"stdGfxDrawRect", NULL, (void *)flux_std_gfx_draw_rect, "iiiiiiii", FVM_VT_BOOL, SHAPE_I_IIIIIIII},
    {"stdGfxDrawText", NULL, (void *)flux_std_gfx_draw_text, "iiipiii", FVM_VT_BOOL, SHAPE_I_IIIPIII},
    {"stdGfxEventKey", NULL, (void *)flux_std_gfx_event_key, "", FVM_VT_INT, SHAPE_I_VOID},
    {"stdGfxEventPoll", NULL, (void *)flux_std_gfx_event_poll, "i", FVM_VT_INT, SHAPE_I_I},
    {"stdGfxEventX", NULL, (void *)flux_std_gfx_event_x, "", FVM_VT_INT, SHAPE_I_VOID},
    {"stdGfxEventY", NULL, (void *)flux_std_gfx_event_y, "", FVM_VT_INT, SHAPE_I_VOID},
    {"stdGfxExportHtml", NULL, (void *)flux_std_gfx_export_html, "ip", FVM_VT_BOOL, SHAPE_I_IP},
    {"stdGfxFillCircle", NULL, (void *)flux_std_gfx_fill_circle, "iiiiiii", FVM_VT_BOOL, SHAPE_I_IIIIIII},
    {"stdGfxFillRect", NULL, (void *)flux_std_gfx_fill_rect, "iiiiiiii", FVM_VT_BOOL, SHAPE_I_IIIIIIII},
    {"stdGfxWindowClose", NULL, (void *)flux_std_gfx_window_close, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdGfxWindowClosed", NULL, (void *)flux_std_gfx_window_closed, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdGfxWindowCreate", NULL, (void *)flux_std_gfx_window_create, "iip", FVM_VT_INT, SHAPE_I_IIP},
    {"stdGfxWindowFlush", NULL, (void *)flux_std_gfx_window_flush, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdGfxWindowHeight", NULL, (void *)flux_std_gfx_window_height, "i", FVM_VT_INT, SHAPE_I_I},
    {"stdGfxWindowWait", NULL, (void *)flux_std_gfx_window_wait, "ii", FVM_VT_BOOL, SHAPE_I_II},
    {"stdGfxWindowWidth", NULL, (void *)flux_std_gfx_window_width, "i", FVM_VT_INT, SHAPE_I_I},
    {"stdIoAppendFile", NULL, (void *)flux_std_io_append_file, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdIoAppendLines", NULL, (void *)flux_std_io_append_lines, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdIoCopyFile", NULL, (void *)flux_std_io_copy_file, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdIoCreateDir", NULL, (void *)flux_std_io_create_dir, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdIoDeleteFile", NULL, (void *)flux_std_io_delete_file, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdIoFileSize", NULL, (void *)flux_std_io_file_size, "p", FVM_VT_INT, SHAPE_I_P},
    {"stdIoMoveFile", NULL, (void *)flux_std_io_move_file, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdIoPathExtension", NULL, (void *)flux_std_io_path_extension, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdIoReadBase64File", NULL, (void *)flux_std_io_read_base64_file, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdIoReadBinaryFile", NULL, (void *)flux_std_io_read_binary_file, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdIoReadLines", NULL, (void *)flux_std_io_read_lines_simple, "p", FVM_VT_LIST, SHAPE_P_P},
    {"stdIoRemoveDir", NULL, (void *)flux_std_io_remove_dir, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdIoWriteBase64File", NULL, (void *)flux_std_io_write_base64_file, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdIoWriteBinaryFile", NULL, (void *)flux_std_io_write_binary_file, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdIoWriteLines", NULL, (void *)flux_std_io_write_lines, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdListToMap", NULL, (void *)flux_list_to_map, "p", FVM_VT_MAP, SHAPE_P_P},
    {"stdNetHttpDelete", NULL, (void *)flux_std_net_http_delete, "p", FVM_VT_INT, SHAPE_I_P},
    {"stdNetHttpGet", NULL, (void *)flux_std_net_http_get, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdNetHttpGetStatus", NULL, (void *)flux_std_net_http_get_status, "p", FVM_VT_INT, SHAPE_I_P},
    {"stdNetHttpPost", NULL, (void *)flux_std_net_http_post, "ppp", FVM_VT_STRING, SHAPE_P_PPP},
    {"stdNetHttpPut", NULL, (void *)flux_std_net_http_put, "ppp", FVM_VT_STRING, SHAPE_P_PPP},
    {"stdNetHttpStatusText", NULL, (void *)flux_std_net_http_status_text, "i", FVM_VT_STRING, SHAPE_P_I},
    {"stdNetIpIsLoopback", NULL, (void *)flux_std_net_ip_is_loopback, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdNetIpIsPrivate", NULL, (void *)flux_std_net_ip_is_private, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdNetIpIsV4", NULL, (void *)flux_std_net_ip_is_v4, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdNetIpIsV6", NULL, (void *)flux_std_net_ip_is_v6, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdNetIpIsValid", NULL, (void *)flux_std_net_ip_is_valid, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdNetLocalIp", NULL, (void *)flux_std_net_local_ip, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdNetPing", NULL, (void *)flux_std_net_ping, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdNetPortIsAvailable", NULL, (void *)flux_std_net_port_is_available, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdNetResolveHost", NULL, (void *)flux_std_net_resolve_host, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdNetResolveIp", NULL, (void *)flux_std_net_resolve_ip, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdNetTcpPing", NULL, (void *)flux_std_net_tcp_ping, "pii", FVM_VT_BOOL, SHAPE_I_PII},
    {"stdNetUrlDecode", NULL, (void *)flux_std_net_url_decode, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdNetUrlEncode", NULL, (void *)flux_std_net_url_encode, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdNetUrlGetFragment", NULL, (void *)flux_std_net_url_get_fragment, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdNetUrlGetHost", NULL, (void *)flux_std_net_url_get_host, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdNetUrlGetPath", NULL, (void *)flux_std_net_url_get_path, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdNetUrlGetPort", NULL, (void *)flux_std_net_url_get_port, "p", FVM_VT_INT, SHAPE_I_P},
    {"stdNetUrlGetQuery", NULL, (void *)flux_std_net_url_get_query, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdNetUrlGetScheme", NULL, (void *)flux_std_net_url_get_scheme, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdNetUrlIsValid", NULL, (void *)flux_std_net_url_is_valid, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdNetUrlJoin", NULL, (void *)flux_std_net_url_join, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdOsArch", NULL, (void *)flux_std_os_arch, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsChdir", NULL, (void *)flux_std_os_chdir, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdOsCpuCount", NULL, (void *)flux_std_os_cpu_count, "", FVM_VT_INT, SHAPE_I_VOID},
    {"stdOsCwd", NULL, (void *)flux_std_os_cwd, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsDirSeparator", NULL, (void *)flux_std_os_dir_separator, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsFamily", NULL, (void *)flux_std_os_family, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsGetEnv", NULL, (void *)flux_std_os_get_env, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdOsGetEnvOrDefault", NULL, (void *)flux_std_os_get_env_or_default, "pp", FVM_VT_STRING, SHAPE_P_PP},
    {"stdOsGetParentPid", NULL, (void *)flux_std_os_get_parent_pid, "", FVM_VT_INT, SHAPE_I_VOID},
    {"stdOsGetPid", NULL, (void *)flux_std_os_get_pid, "", FVM_VT_INT, SHAPE_I_VOID},
    {"stdOsHasEnv", NULL, (void *)flux_std_os_has_env, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdOsHomeDir", NULL, (void *)flux_std_os_home_dir, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsHostname", NULL, (void *)flux_std_os_hostname, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsLineSeparator", NULL, (void *)flux_std_os_line_separator, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsListEnv", NULL, (void *)flux_std_os_list_env_simple, "", FVM_VT_LIST, SHAPE_P_VOID},
    {"stdOsMemoryFree", NULL, (void *)flux_std_os_memory_free, "", FVM_VT_INT, SHAPE_I_VOID},
    {"stdOsMemoryTotal", NULL, (void *)flux_std_os_memory_total, "", FVM_VT_INT, SHAPE_I_VOID},
    {"stdOsPathSeparator", NULL, (void *)flux_std_os_path_separator, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsPlatform", NULL, (void *)flux_std_os_platform, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsSetEnv", NULL, (void *)flux_std_os_set_env, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdOsSleep", NULL, (void *)flux_std_os_sleep, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdOsTempDir", NULL, (void *)flux_std_os_temp_dir, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsUnsetEnv", NULL, (void *)flux_std_os_unset_env, "p", FVM_VT_BOOL, SHAPE_I_P},
    {"stdOsUptime", NULL, (void *)flux_std_os_uptime, "", FVM_VT_INT, SHAPE_I_VOID},
    {"stdOsUserName", NULL, (void *)flux_std_os_user_name, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsHwOsInfo", NULL, (void *)flux_std_hw_os_info, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsHwCpuInfo", NULL, (void *)flux_std_hw_cpu_info, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsHwCpuIsa", NULL, (void *)flux_std_hw_cpu_isa, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsHwMemInfo", NULL, (void *)flux_std_hw_mem_info, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsHwDisks", NULL, (void *)flux_std_hw_disks, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsHwUsbDevices", NULL, (void *)flux_std_hw_usb_devices, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsHwNetAdapters", NULL, (void *)flux_std_hw_net_adapters, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsHwGpuDevices", NULL, (void *)flux_std_hw_gpu_devices, "", FVM_VT_STRING, SHAPE_P_VOID},
    {"stdOsHwOptFlags", NULL, (void *)flux_std_hw_opt_flags, "p", FVM_VT_STRING, SHAPE_P_P},
    {"stdSetDifference", NULL, (void *)flux_set_difference, "pp", FVM_VT_SET, SHAPE_P_PP},
    {"stdSetExclude", NULL, (void *)flux_set_exclude, "pv", FVM_VT_SET, SHAPE_P_PI},
    {"stdSetInclude", NULL, (void *)flux_set_include, "pv", FVM_VT_SET, SHAPE_P_PI},
    {"stdSetIntersect", NULL, (void *)flux_set_intersect, "pp", FVM_VT_SET, SHAPE_P_PP},
    {"stdSetIsDisjoint", NULL, (void *)flux_set_is_disjoint, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdSetIsSubset", NULL, (void *)flux_set_is_subset, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdSetIsSuperset", NULL, (void *)flux_set_is_superset, "pp", FVM_VT_BOOL, SHAPE_I_PP},
    {"stdSetSymmetricDifference", NULL, (void *)flux_set_symmetric_difference, "pp", FVM_VT_SET, SHAPE_P_PP},
    {"stdSetToList", NULL, (void *)flux_set_to_list, "p", FVM_VT_LIST, SHAPE_P_P},
    {"stdSetToSet", NULL, (void *)flux_list_to_set, "p", FVM_VT_SET, SHAPE_P_P},
    {"stdSetUnion", NULL, (void *)flux_set_union, "pp", FVM_VT_SET, SHAPE_P_PP},
    {"stdSimdDotProductF32", NULL, (void *)flux_std_simd_dot_product, "pp1", FVM_VT_FLOAT, SHAPE_D_PPI},
    {"stdSimdDotProductF64", NULL, (void *)flux_std_simd_dot_product, "pp0", FVM_VT_FLOAT, SHAPE_D_PPI},
    {"stdSimdMatrixMul2DF32", NULL, (void *)flux_std_simd_matrix_mul_2d, "pp1", FVM_VT_MAP, SHAPE_P_PPI},
    {"stdSimdMatrixMul2DF64", NULL, (void *)flux_std_simd_matrix_mul_2d, "pp0", FVM_VT_MAP, SHAPE_P_PPI},
    {"stdSimdSelectF32", NULL, (void *)flux_std_simd_select, "ppp1", FVM_VT_LIST, SHAPE_P_PPPI},
    {"stdSimdSelectF64", NULL, (void *)flux_std_simd_select, "ppp0", FVM_VT_LIST, SHAPE_P_PPPI},
    {"stdSimdVectorAddF32", NULL, (void *)flux_std_simd_vector_binop, "pp01", FVM_VT_LIST, SHAPE_P_PPII},
    {"stdSimdVectorAddF64", NULL, (void *)flux_std_simd_vector_binop, "pp00", FVM_VT_LIST, SHAPE_P_PPII},
    {"stdSimdVectorClampF32", NULL, (void *)flux_std_simd_vector_clamp, "pdd1", FVM_VT_LIST, SHAPE_P_PDDI},
    {"stdSimdVectorClampF64", NULL, (void *)flux_std_simd_vector_clamp, "pdd0", FVM_VT_LIST, SHAPE_P_PDDI},
    {"stdSimdVectorDivF32", NULL, (void *)flux_std_simd_vector_binop, "pp31", FVM_VT_LIST, SHAPE_P_PPII},
    {"stdSimdVectorDivF64", NULL, (void *)flux_std_simd_vector_binop, "pp30", FVM_VT_LIST, SHAPE_P_PPII},
    {"stdSimdVectorMulF32", NULL, (void *)flux_std_simd_vector_binop, "pp21", FVM_VT_LIST, SHAPE_P_PPII},
    {"stdSimdVectorMulF64", NULL, (void *)flux_std_simd_vector_binop, "pp20", FVM_VT_LIST, SHAPE_P_PPII},
    {"stdSimdVectorSubF32", NULL, (void *)flux_std_simd_vector_binop, "pp11", FVM_VT_LIST, SHAPE_P_PPII},
    {"stdSimdVectorSubF64", NULL, (void *)flux_std_simd_vector_binop, "pp10", FVM_VT_LIST, SHAPE_P_PPII},
    {"stdSimdVectorSumF32", NULL, (void *)flux_std_simd_vector_sum, "p1", FVM_VT_FLOAT, SHAPE_D_PI},
    {"stdSimdVectorSumF64", NULL, (void *)flux_std_simd_vector_sum, "p0", FVM_VT_FLOAT, SHAPE_D_PI},
    {"stdThreadAtomicAdd", NULL, (void *)flux_std_thread_atomic_add, "ii", FVM_VT_INT, SHAPE_I_II},
    {"stdThreadAtomicCas", NULL, (void *)flux_std_thread_atomic_cas, "iii", FVM_VT_BOOL, SHAPE_I_III},
    {"stdThreadAtomicCreate", NULL, (void *)flux_std_thread_atomic_create, "i", FVM_VT_INT, SHAPE_I_I},
    {"stdThreadAtomicDestroy", NULL, (void *)flux_std_thread_atomic_destroy, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdThreadAtomicGet", NULL, (void *)flux_std_thread_atomic_get, "i", FVM_VT_INT, SHAPE_I_I},
    {"stdThreadAtomicSet", NULL, (void *)flux_std_thread_atomic_set, "ii", FVM_VT_BOOL, SHAPE_I_II},
    {"stdThreadCurrentId", NULL, (void *)flux_std_thread_current_id, "", FVM_VT_INT, SHAPE_I_VOID},
    {"stdThreadDetach", NULL, (void *)flux_std_thread_detach, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdThreadHardwareConcurrency", NULL, (void *)flux_std_thread_hardware_concurrency, "", FVM_VT_INT, SHAPE_I_VOID},
    {"stdThreadIsAlive", NULL, (void *)flux_std_thread_is_alive, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdThreadJoin", NULL, (void *)flux_std_thread_join, "i", FVM_VT_NIL, SHAPE_P_I},
    {"stdThreadMutexCreate", NULL, (void *)flux_std_thread_mutex_create, "", FVM_VT_INT, SHAPE_I_VOID},
    {"stdThreadMutexDestroy", NULL, (void *)flux_std_thread_mutex_destroy, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdThreadMutexLock", NULL, (void *)flux_std_thread_mutex_lock, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdThreadMutexTryLock", NULL, (void *)flux_std_thread_mutex_try_lock, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdThreadMutexUnlock", NULL, (void *)flux_std_thread_mutex_unlock, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdThreadSleep", NULL, (void *)flux_std_thread_sleep, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdThreadSleepMs", NULL, (void *)flux_std_thread_sleep, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdThreadSpawn", NULL, (void *)flux_std_thread_spawn, "ppp", FVM_VT_INT, SHAPE_I_PPP},
    {"stdThreadWaitGroupAdd", NULL, (void *)flux_std_thread_wait_group_add, "ii", FVM_VT_BOOL, SHAPE_I_II},
    {"stdThreadWaitGroupCreate", NULL, (void *)flux_std_thread_wait_group_create, "", FVM_VT_INT, SHAPE_I_VOID},
    {"stdThreadWaitGroupDestroy", NULL, (void *)flux_std_thread_wait_group_destroy, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdThreadWaitGroupDone", NULL, (void *)flux_std_thread_wait_group_done, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdThreadWaitGroupWait", NULL, (void *)flux_std_thread_wait_group_wait, "i", FVM_VT_BOOL, SHAPE_I_I},
    {"stdThreadYield", NULL, (void *)flux_std_thread_yield, "", FVM_VT_BOOL, SHAPE_I_VOID},
};

#define FVM_NUM_INTRINSICS (sizeof(g_intrinsics) / sizeof(g_intrinsics[0]))

/* ==============================================================================
 * O(1) Open-Addressing Hash Table for Load-Time Intrinsic Resolution
 * ============================================================================== */

#define FVM_INTRIN_HTAB_SIZE 2048u
#define FVM_INTRIN_HTAB_MASK (FVM_INTRIN_HTAB_SIZE - 1u)

static int32_t g_htab[FVM_INTRIN_HTAB_SIZE];
static volatile int g_htab_ready = 0;

static uint32_t intrin_hash(const char *s) {
    uint32_t h = 2166136261u;
    while (*s) {
        h ^= (uint8_t)(*s++);
        h *= 16777619u;
    }
    return h;
}

static void intrin_init_htab(void) {
    if (g_htab_ready == 2) return;
    int32_t tmp[FVM_INTRIN_HTAB_SIZE];
    for (uint32_t i = 0; i < FVM_INTRIN_HTAB_SIZE; i++) tmp[i] = -1;
    for (uint32_t i = 0; i < (uint32_t)FVM_NUM_INTRINSICS; i++) {
        uint32_t pos = intrin_hash(g_intrinsics[i].name) & FVM_INTRIN_HTAB_MASK;
        while (tmp[pos] != -1) {
            if (strcmp(g_intrinsics[tmp[pos]].name, g_intrinsics[i].name) == 0) break;
            pos = (pos + 1u) & FVM_INTRIN_HTAB_MASK;
        }
        if (tmp[pos] == -1) tmp[pos] = (int32_t)i;
    }
    memcpy(g_htab, tmp, sizeof(tmp));
    g_htab_ready = 2;
}

int32_t fvm_intrinsic_resolve(const char *name) {
    if (!name || !*name) return -1;
    if (g_htab_ready != 2) intrin_init_htab();
    uint32_t pos = intrin_hash(name) & FVM_INTRIN_HTAB_MASK;
    for (;;) {
        int32_t idx = g_htab[pos];
        if (idx < 0) return -1;
        if (strcmp(g_intrinsics[idx].name, name) == 0) return idx;
        pos = (pos + 1u) & FVM_INTRIN_HTAB_MASK;
    }
}

FvmVal fvm_intrinsic_call(FvmExecCtx *ctx, uint32_t id, const FvmVal *args, uint8_t argc) {
    if (id >= (uint32_t)FVM_NUM_INTRINSICS) return fvm_val_nil();
    const FvmIntrinsicDesc *d = &g_intrinsics[id];
    if (d->custom_fn) {
        return d->custom_fn(ctx, args, argc);
    }
    return dispatch_table_intrinsic(d, args, argc);
}

FvmVal fvm_intrinsic_call_by_name(FvmExecCtx *ctx, const char *name, const FvmVal *args, uint8_t argc) {
    int32_t id = fvm_intrinsic_resolve(name);
    if (id >= 0) {
        return fvm_intrinsic_call(ctx, (uint32_t)id, args, argc);
    }
    const char *p = name ? strstr(name, "::") : NULL;
    if (p && p[2] != '\0') {
        id = fvm_intrinsic_resolve(p + 2);
        if (id >= 0) return fvm_intrinsic_call(ctx, (uint32_t)id, args, argc);
    }
    return fvm_val_nil();
}

