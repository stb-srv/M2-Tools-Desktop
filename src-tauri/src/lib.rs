// MSVC's linker prints informational "creating library/object file" notes
// when building the cdylib's import lib - harmless, just noisy.
#![allow(linker_messages)]

mod activity_log;
mod backups;
mod bans;
mod broadcast;
mod build_deploy;
mod client_unpack;
mod clientfs;
mod commands;
mod common_drop;
mod connection_profiles;
mod credentials;
mod cube;
mod db;
mod db_backup;
mod deploy_history;
mod drop_check;
mod drop_item_group;
mod entity_cache;
mod etc_drop;
mod gr2;
mod icons;
mod imageconv;
mod import_history;
mod item_presets;
mod itemdesc;
mod known_hosts;
mod locale;
mod m2pkg;
mod mapdata;
mod mobdrop;
mod modulescan;
mod msm;
mod packtools;
mod quest;
mod quest_item_refs;
mod refine;
mod refine_undo;
mod regen;
mod resource_history;
mod resources;
mod settings;
mod special_item_group;
mod ssh;
mod state;
#[cfg(test)]
mod test_support;
mod textures;
mod weather;
mod webhook;

use state::AppState;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use tauri::{Emitter, Manager};

/// Close-Guard: Beim Schließen des Hauptfensters fragt das Frontend erst nach,
/// wenn ungespeicherte Änderungen existieren. Antwortet es nicht (abgestürzt,
/// noch nicht geladen), schließt das Fenster nach `CLOSE_ACK_TIMEOUT`
/// trotzdem; ein zweiter Klick auf "Schließen" vor der Antwort schließt sofort.
const CLOSE_ACK_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(3);
static CLOSE_PENDING: AtomicBool = AtomicBool::new(false);
static CLOSE_SEQ: AtomicU64 = AtomicU64::new(0);

/// Das Frontend hat die Schließen-Anfrage erhalten und übernimmt (Timeout entfällt).
#[tauri::command]
fn ack_close_request() {
    CLOSE_PENDING.store(false, Ordering::SeqCst);
}

/// Schließt das aufrufende Fenster endgültig, ohne erneut nachzufragen.
#[tauri::command]
fn close_window_now(window: tauri::Window) {
    let _ = window.destroy();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // reqwest nutzt rustls ohne eingebauten Provider (wie der Updater); ohne
    // Default-Provider würde z. B. der Discord-Webhook beim ersten Aufruf abbrechen.
    let _ = rustls::crypto::ring::default_provider().install_default();
    // Abstürze landen im Log (tauri-plugin-log), nicht nur auf der Konsole,
    // die in der installierten App niemand sieht.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::error!(target: "panic", "{info}");
        default_hook(info);
    }));
    tauri::Builder::default()
        // Log-Datei im Log-Ordner der App (Windows: %LOCALAPPDATA%\<id>\logs),
        // höchstens 2 MB je Datei, die letzten 5 Dateien bleiben.
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(log::LevelFilter::Info)
                .max_file_size(2_000_000)
                .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepSome(5))
                .timezone_strategy(tauri_plugin_log::TimezoneStrategy::UseLocal)
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir().expect("app data dir should be resolvable");
            let settings_db = settings::init_db(&app_data_dir).expect("failed to initialize settings database");
            known_hosts::init(&app_data_dir, app.handle().clone());
            app.manage(AppState { mysql_pool: Default::default(), settings_db: std::sync::Mutex::new(settings_db) });
            log::info!("M2Manager {} gestartet", app.package_info().version);
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                // Zweiter Klick, solange das Frontend noch nicht geantwortet hat: schließen lassen.
                if CLOSE_PENDING.swap(true, Ordering::SeqCst) {
                    return;
                }
                api.prevent_close();
                let seq = CLOSE_SEQ.fetch_add(1, Ordering::SeqCst) + 1;
                if window.emit("close-requested", ()).is_err() {
                    let _ = window.destroy();
                    return;
                }
                let window = window.clone();
                std::thread::spawn(move || {
                    std::thread::sleep(CLOSE_ACK_TIMEOUT);
                    if CLOSE_PENDING.load(Ordering::SeqCst) && CLOSE_SEQ.load(Ordering::SeqCst) == seq {
                        let _ = window.destroy();
                    }
                });
            }
        })
        .invoke_handler(tauri::generate_handler![
            ack_close_request,
            close_window_now,
            commands::log_ui_error,
            commands::open_log_dir,
            commands::test_ssh_connection,
            commands::test_stored_ssh,
            commands::read_mob_drop_file,
            commands::write_mob_drop_file,
            commands::sanitize_mob_drop_group_name,
            commands::read_special_item_group_file,
            commands::write_special_item_group_file,
            commands::sanitize_special_item_group_name,
            commands::undo_special_item_group_write,
            commands::read_cube_file,
            commands::write_cube_file,
            commands::undo_cube_write,
            commands::read_local_text_file,
            commands::parse_mob_drop_text,
            commands::write_local_mob_drop_file,
            commands::export_text_file,
            commands::convert_image_to_tga,
            commands::preview_image_file,
            commands::run_server_command,
            commands::list_build_targets,
            commands::sync_build_source,
            commands::run_source_build,
            commands::run_deploy,
            commands::run_rollback,
            commands::list_deploy_history,
            commands::test_mysql_connection,
            commands::store_credential,
            commands::has_credential,
            commands::delete_credential,
            commands::save_connection_profile,
            commands::list_connection_profiles,
            commands::list_known_hosts,
            commands::forget_known_host,
            commands::get_active_connection_profile_id,
            commands::activate_connection_profile,
            commands::delete_connection_profile,
            commands::load_gr2_model,
            commands::connect_mysql,
            commands::is_mysql_connected,
            commands::get_database_stats,
            commands::list_event_flags,
            commands::set_event_flag,
            commands::delete_event_flag,
            commands::list_accounts,
            commands::count_accounts,
            commands::create_account,
            commands::read_common_drop_file,
            commands::write_common_drop_file,
            commands::validate_common_drop,
            commands::parse_common_drop_line,
            commands::check_common_drop_items,
            commands::run_drop_check,
            commands::preview_drop_file,
            commands::get_mob_brief,
            commands::find_mob_drops,
            commands::read_etc_drop_file,
            commands::write_etc_drop_file,
            commands::read_drop_item_group_file,
            commands::write_drop_item_group_file,
            commands::get_item_internal_name,
            commands::find_item_by_internal_name,
            commands::reset_account_password,
            commands::ban_account,
            commands::unban_account,
            commands::list_account_bans,
            commands::process_due_bans,
            commands::adjust_player_gold,
            commands::adjust_account_numeric_column,
            commands::disband_guild,
            commands::get_economy_stats,
            commands::get_top_gold_holders,
            commands::list_databases,
            commands::list_tables,
            commands::get_table_columns,
            commands::get_table_rows,
            commands::search_table_rows,
            commands::list_shops,
            commands::get_shop_items,
            commands::search_items,
            commands::browse_items,
            commands::browse_item_proto,
            commands::update_shop_item_count,
            commands::add_shop_item,
            commands::remove_shop_item,
            commands::sync_shop_stack_sizes,
            commands::delete_shop,
            commands::rename_shop,
            commands::create_shop,
            commands::get_setting,
            commands::set_setting,
            commands::check_client_path,
            commands::get_client_unpack_status,
            commands::unpack_client_archives,
            commands::locate_npc_model,
            commands::get_shop_default_max,
            commands::set_shop_default_max,
            commands::get_item_icon,
            commands::validate_item_editor_setup,
            commands::item_vnum_exists,
            commands::next_free_item_vnum,
            commands::get_item_proto,
            commands::create_item_proto,
            commands::update_item_proto,
            commands::delete_item_proto,
            commands::write_item_icon,
            commands::pack_item_icons,
            commands::write_item_model,
            commands::pack_item_models,
            commands::write_item_list_entry,
            commands::get_item_desc,
            commands::write_item_desc,
            commands::regenerate_item_proto,
            commands::deploy_item_proto,
            commands::save_item_preset,
            commands::list_item_presets,
            commands::delete_item_preset,
            commands::scan_module,
            commands::m2pkg_inspect,
            commands::m2pkg_icons,
            commands::m2pkg_preflight,
            commands::m2pkg_import,
            commands::m2pkg_list_imports,
            commands::m2pkg_undo,
            commands::scan_icon_folder,
            commands::import_weapon_model,
            commands::next_free_shape_index,
            commands::import_armor_model,
            commands::pack_folder,
            commands::import_effect_bundle,
            commands::pack_item_effects,
            commands::record_import_batch,
            commands::list_import_batches,
            commands::remove_single_item,
            commands::rollback_created_item,
            commands::undo_import_batch,
            commands::get_refine_chain,
            commands::get_refine_recipe,
            commands::save_refine_recipe,
            commands::delete_refine_recipe,
            commands::undo_last_refine_change,
            commands::set_item_refine_link,
            commands::find_refine_shop_sources,
            commands::search_mobs,
            commands::browse_mobs,
            commands::list_quest_files,
            commands::read_quest_file,
            commands::write_quest_file,
            commands::create_quest_file,
            commands::delete_quest_file,
            commands::sanitize_quest_identifier,
            commands::list_remote_dir,
            commands::list_backup_dir,
            commands::restore_remote_backup,
            commands::diff_remote_backup,
            commands::search_quest_files,
            commands::get_server_resource_usage,
            commands::get_server_overview,
            commands::log_resource_snapshot,
            commands::get_resource_history,
            commands::search_server_logs,
            commands::notify_webhook_message,
            commands::send_test_webhook,
            commands::create_database_backup,
            commands::restore_database_backup,
            commands::delete_database_backup,
            commands::list_item_icon_files,
            commands::load_icon_file,
            commands::get_table_row,
            commands::update_table_row,
            commands::insert_table_row,
            commands::delete_table_row,
            commands::read_regen_file,
            commands::write_regen_file,
            commands::list_client_map_folders,
            commands::get_regen_map_image,
            commands::list_locale_namespaces,
            commands::read_locale_namespace,
            commands::write_locale_namespace,
            commands::create_locale_namespace,
            commands::sanitize_locale_namespace,
            commands::check_locale_completeness,
            commands::list_broadcast_messages,
            commands::create_broadcast_message,
            commands::update_broadcast_message,
            commands::set_broadcast_message_enabled,
            commands::delete_broadcast_message,
            commands::get_weather_state,
            commands::set_weather_state,
            commands::log_activity,
            commands::list_activity_feed,
            commands::sync_entity_cache,
            commands::get_entity_cache_meta,
            commands::browse_entities_cached,
            commands::run_health_check,
            commands::find_item_usages,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
