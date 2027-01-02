//! Puts the app together and runs it.

use tauri::Manager;

use crate::state::Dogear;
use crate::{
    case_page, cloud, cloud_page, commands, connect, film_page, follow, icon, in_app, invitation, needs, note_box,
    notes, pc_watch, people_page, phones_page, place, plan_lock, plan_page, run_alone, run_live, run_page, settings,
    shortcut, speech_page, step_box, step_pictures, story, there, told, tray, updates, wiki_box, wiki_page, windows,
};

pub fn run() {
    let app = tauri::Builder::default()
        // First, so a second copy does nothing but bring up the one that's running, and give it a link that was opened.
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            windows::show_notebook(app);
            invitation::from(app, &args);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(Dogear::open(settings::home()))
        .on_window_event(windows::on_event)
        .invoke_handler(tauri::generate_handler![
            commands::overview,
            commands::open_apps,
            commands::app_picture,
            commands::add_app,
            commands::name_project,
            commands::remove_app,
            commands::set_seconds,
            commands::set_paused,
            commands::set_shortcut,
            commands::set_video_shortcut,
            commands::set_plan_shortcut,
            commands::set_wiki_shortcut,
            connect::connection,
            connect::connect_claude,
            connect::disconnect_claude,
            cloud_page::cloud_copy,
            cloud_page::open_cloudflare,
            cloud_page::set_up_cloud_copy,
            cloud_page::turn_off_cloud_copy,
            cloud_page::copy_project,
            cloud_page::cloud_copy_address,
            cloud_page::cloud_copy_code,
            cloud_page::open_connectors,
            people_page::people,
            people_page::seen_out,
            people_page::call_me,
            people_page::invite,
            people_page::take_back,
            people_page::remove_person,
            people_page::does_git,
            people_page::stop_sharing,
            people_page::leave_project,
            phones_page::phones,
            phones_page::phone_code,
            phones_page::hide_phone_code,
            phones_page::remove_phone,
            invitation::invitation,
            invitation::join_project,
            invitation::not_now,
            notes::notes,
            notes::fixed_notes,
            notes::given_to_claude,
            notes::close_note,
            notes::send_back,
            notes::edit_note,
            notes::add_to_note,
            notes::edit_added,
            notes::same_here,
            notes::label_note,
            notes::rename_part,
            notes::check_again,
            notes::delete_note,
            notes::open_note_folder,
            film_page::films,
            film_page::answer_film,
            film_page::keep_film_frame,
            film_page::note_on_film,
            film_page::delete_film,
            film_page::open_film_folder,
            there::take_me_there,
            there::take_me_to,
            in_app::run_in_app,
            in_app::check_in_app,
            wiki_page::pages,
            wiki_page::open_page,
            wiki_page::put_page_back,
            wiki_page::delete_page,
            wiki_page::note_on_page,
            wiki_page::put_on_page,
            wiki_page::test_page,
            case_page::cases,
            case_page::start_cases,
            case_page::label_case,
            case_page::test_case_again,
            case_page::put_case_back,
            case_page::delete_case,
            wiki_box::turn_page,
            wiki_box::page_in_notebook,
            wiki_box::choose_page,
            wiki_box::note_is_about,
            note_box::note_box,
            note_box::add_and_note,
            note_box::switch_note,
            note_box::switch_about,
            note_box::draw_on_note,
            note_box::fit_note,
            note_box::save_note,
            note_box::discard_note,
            step_box::write_on_step,
            step_box::wrong_as_noted,
            step_box::back_to_step,
            step_box::back_to_app,
            step_box::plan_after,
            step_box::go_on_in_box,
            plan_lock::start_plan,
            plan_lock::hand_back,
            plan_lock::next_in_box,
            plan_lock::try_again_in_box,
            plan_page::plans,
            plan_page::add_plan,
            plan_page::answer_step,
            plan_page::set_testers,
            plan_page::choose_answer,
            plan_page::wrong_at_step,
            plan_page::go_to_step,
            plan_page::end_plan,
            plan_page::put_plan_back,
            plan_page::plan_results,
            plan_page::told_results,
            plan_page::delete_plan,
            plan_page::plan_guide,
            step_pictures::take_picture,
            step_pictures::delete_picture,
            run_page::runs,
            needs::look_at_needs,
            run_page::run_command,
            run_page::stop_command,
            run_page::printed,
            run_page::open_printed,
            run_page::run_in_words,
            run_page::use_folder,
            run_page::choose_folder,
            run_page::told_run,
            run_alone::start_test_run,
            run_alone::stop_test_run,
            run_alone::printed_in_run,
            run_live::run_live,
            story::bring_story_back,
            story::leave_story,
            speech_page::speaking,
            speech_page::turn_on_speaking,
            speech_page::turn_off_speaking,
            speech_page::set_spoken_names,
            speech_page::listen_to_me,
            speech_page::write_it_down,
            speech_page::forget_it,
            updates::check_for_update,
            updates::restart_to_update,
            updates::set_auto_update,
            updates::set_betas,
        ])
        .setup(|app| {
            tray::add(app.handle())?;
            icon::fit(app.handle());
            windows::without_menus(app.handle());
            shortcut::settle(app.handle());
            show_pictures(app)?;
            app.state::<Dogear>().store.nothing_runs();
            app.state::<Dogear>().store.no_test_run_goes_on(chrono::Local::now());
            // Apps only say where you are if this is there. Dogear works without it.
            if let Some(live) = told::live_folder() {
                let _ = std::fs::create_dir_all(live);
            }
            follow::start(app.handle().clone());
            notes::watch(app.handle().clone());
            updates::start(app.handle().clone());
            pc_watch::start(app.handle().clone());
            story::watch(app.handle().clone());
            cloud::start(app.handle().clone());
            place::open(app.handle());
            invitation::from(app.handle(), &std::env::args().collect::<Vec<_>>());
            Ok(())
        })
        .build(tauri::generate_context!());
    match app {
        Ok(app) => app.run(|_, _| {}),
        // There's no window to say it in.
        Err(problem) => eprintln!("Dogear couldn't start: {problem}"),
    }
}

/// Lets the notebook show the pictures and clips in the notes' folder, and nothing outside it.
/// The folder has to be there first, or Windows' two ways of writing its path don't match.
fn show_pictures(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let root = app.state::<Dogear>().store.root().to_path_buf();
    std::fs::create_dir_all(&root)?;
    app.asset_protocol_scope().allow_directory(&root, true)?;
    Ok(())
}
