//! Tauri 应用入口库

mod commands;
mod state;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            use tauri::Manager;
            let assets = state::resolve_assets_dir(app.handle());
            app.manage(state::AppState::new(assets));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::workspace::open_workspace,
            commands::workspace::get_file_tree,
            commands::workspace::create_directory,
            commands::workspace::create_file,
            commands::workspace::rename_item,
            commands::workspace::delete_item,
            commands::workspace::read_file,
            commands::workspace::save_file,
            commands::workspace::read_image,
            commands::workspace::get_file_info,
            commands::card::generate_card,
            commands::card::save_card,
            commands::export::export_card,
            commands::deck::export_deck_image,
            commands::deck::export_deck_pdf,
            commands::pnp::export_pnp,
            commands::package::generate_card_numbering_plan,
            commands::package::apply_card_numbering,
            commands::tts::generate_tts_scripts,
            commands::tts::export_tts_object,
            commands::arkhamdb::import_arkhamdb_card,
            commands::image_host::github_image_login,
            commands::image_host::github_image_check,
            commands::image_host::github_upload_image,
            commands::language::get_language_config,
            commands::language::save_language_config,
            commands::misc::select_directory,
            commands::misc::get_recent_projects,
            commands::misc::remove_recent_project,
            commands::misc::clear_recent_projects,
            commands::misc::list_encounter_groups,
            commands::misc::get_config,
            commands::misc::set_config,
        ])
        .run(tauri::generate_context!())
        .expect("Tauri 应用启动失败");
}
