//! Dogear: mark what's wrong in any app, with a picture and the last few seconds of video.

// The notes themselves, and what an AI can do with them (notes/).
pub use dogear_notes::{
    case_labels, cases, edit, error, films, fix_files, fixed, git, marks, mcp, note, on_pc, performance, plan,
    plan_answers, plan_before, plan_check, plan_compare, plan_order, plan_pictures, plan_results, plan_said, plans,
    printed, run_line, run_speed, run_words, runs, says_error, settings, store, test_run, test_run_steps, turns, who,
    wiki,
};

pub mod app;
mod ask;
pub mod capture;
mod case_page;
pub mod clip;
mod cloud;
mod cloud_key;
mod cloud_page;
mod code_folder;
mod commands;
mod connect;
mod film_page;
mod find_claude;
mod follow;
mod gpu;
mod icon;
mod in_app;
mod invitation;
mod keep;
mod needs;
mod note_box;
mod notes;
mod pace;
mod pc_watch;
mod pending;
mod people_page;
mod person_key;
mod phones_page;
mod place;
mod plan_lock;
mod plan_page;
mod preview;
pub mod ring;
mod run_alone;
mod run_film;
mod run_in_app;
mod run_live;
mod run_now;
mod run_page;
mod run_shows;
mod run_step;
mod runner;
mod running;
mod save;
mod saving;
mod shortcut;
mod speech;
mod speech_model;
mod speech_page;
mod state;
mod step_box;
mod step_pictures;
mod story;
mod story_kept;
mod strip;
pub mod target;
mod there;
mod together;
mod told;
mod tray;
mod updates;
mod wiki_box;
mod wiki_page;
mod windows;
