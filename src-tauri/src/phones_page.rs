//! What the settings show about Dogear on an iPhone: the code that lets one in, and the ones that are in. An empty `at` is
//! your own cloud copy, and another one is where somebody shares a project with you.

use dogear_copy::phones::{PhoneCode, Phones};
use dogear_copy::server::Server;
use qrcodegen::{QrCode, QrCodeEcc};
use serde::Serialize;
use tauri::State;

use crate::error::Result;
use crate::people_page::{said, waiting};
use crate::person_key;
use crate::state::Dogear;

/// What the iPhone scans.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct ToScan {
    /// The rows of the picture, with a "#" for each dark square. The link itself isn't shown anywhere.
    rows: Vec<String>,
    /// For an iPhone that asks for them instead.
    letters: String,
    until: i64,
}

fn to_scan(PhoneCode { link, letters, until }: PhoneCode) -> Result<ToScan> {
    let code = QrCode::encode_text(&link, QrCodeEcc::Medium).map_err(said)?;
    let all = 0..code.size();
    let row = |y| all.clone().map(|x| if code.get_module(x, y) { '#' } else { '.' }).collect();
    Ok(ToScan { rows: all.clone().map(row).collect(), letters, until })
}

/// Asks the cloud copy that the iPhone is in, or will be.
fn ask<T>(dogear: &Dogear, at: &str, what: impl FnOnce(&Server) -> dogear_copy::Result<T>) -> Result<T> {
    let kept = dogear.cloud.known().kept.clone();
    waiting(|| what(&person_key::server(&kept, at)?)).map_err(said)
}

#[tauri::command(async)]
pub fn phones(dogear: State<'_, Dogear>, at: String) -> Result<Phones> {
    ask(&dogear, &at, Server::phones)
}

/// The one before it doesn't work any more.
#[tauri::command(async)]
pub fn phone_code(dogear: State<'_, Dogear>, at: String) -> Result<ToScan> {
    to_scan(ask(&dogear, &at, Server::phone_code)?)
}

#[tauri::command(async)]
pub fn hide_phone_code(dogear: State<'_, Dogear>, at: String) -> Result<()> {
    ask(&dogear, &at, Server::hide_phone_code)
}

#[tauri::command(async)]
pub fn remove_phone(dogear: State<'_, Dogear>, at: String, phone: u32) -> Result<()> {
    ask(&dogear, &at, |server| server.remove_phone(phone))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_picture_has_the_link_and_nothing_else_has() {
        let link = "https://dogear.example.workers.dev/phone#0123456789abcdef0123456789abcdef";
        let code = PhoneCode { link: link.into(), letters: "K7QF-2MXD".into(), until: 5 };
        let ToScan { rows, letters, until } = to_scan(code).unwrap();
        assert_eq!((letters.as_str(), until), ("K7QF-2MXD", 5));
        // It's square, with the three big corners that a camera looks for.
        assert!(rows.iter().all(|row| row.len() == rows.len()));
        for (at, corner) in ["#######.", "#.....#.", "#.###.#."].iter().enumerate() {
            let row = &rows[at];
            assert!(row.starts_with(corner) && row.ends_with(&corner.chars().rev().collect::<String>()));
            assert!(rows[rows.len() - 1 - at].starts_with(corner));
        }
        let none = PhoneCode { link: "x".repeat(5000), letters: String::new(), until: 0 };
        assert!(to_scan(none).is_err());
    }
}
