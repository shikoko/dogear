//! Which window is in front, and what it belongs to. It talks to Windows directly.
//! Only here and in gpu.rs is unsafe code allowed.
#![allow(unsafe_code)]

use std::collections::HashSet;

use serde::Serialize;
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::Graphics::Gdi::{CreateRectRgn, DeleteObject, SetWindowRgn};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_MOUSE, SendInput};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, DestroyIcon, GetForegroundWindow, GetWindowPlacement, GetWindowRect,
    GetWindowThreadProcessId, HICON, ICON_BIG, IsHungAppWindow, IsIconic, IsWindow, IsZoomed, LR_DEFAULTCOLOR,
    SC_KEYMENU, SW_RESTORE, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOZORDER, SendMessageW, SetForegroundWindow,
    SetWindowPos, ShowWindow, ShowWindowAsync, WINDOWPLACEMENT, WM_SETICON, WM_SYSCOMMAND, WPF_RESTORETOMAXIMIZED,
};
use windows::core::PWSTR;
use windows_capture::window::Window;

/// Left, top, right, bottom, in the screen's own pixels.
pub type Edges = (i32, i32, i32, i32);

/// A window of some app. `exe` is the program's file name, in lower case: "tributary.exe".
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Target {
    #[serde(skip)]
    pub hwnd: isize,
    #[serde(skip)]
    pub pid: u32,
    pub exe: String,
    pub title: String,
}

impl Target {
    /// No window at all.
    pub fn none() -> Self {
        Self { hwnd: 0, pid: 0, exe: String::new(), title: String::new() }
    }
}

fn handle(hwnd: isize) -> HWND {
    HWND(hwnd as *mut _)
}

fn process(hwnd: isize) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(handle(hwnd), Some(&mut pid)) };
    pid
}

/// The program's file name, in lower case. Works for programs run as administrator too, which only give out this much.
pub fn program(pid: u32) -> Option<String> {
    let mut path = [0u16; 1024];
    let mut length = path.len() as u32;
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let read = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut length);
        let _ = CloseHandle(process);
        read.ok()?;
    }
    let path = String::from_utf16_lossy(&path[..length as usize]);
    path.rsplit('\\').next().map(str::to_lowercase)
}

/// The file names of every program that's running, in lower case, also of the ones without a window.
pub fn programs() -> windows::core::Result<HashSet<String>> {
    let mut found = HashSet::new();
    let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    unsafe {
        let all = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)?;
        let mut next = Process32FirstW(all, &mut entry);
        while next.is_ok() {
            let end = entry.szExeFile.iter().position(|letter| *letter == 0).unwrap_or(entry.szExeFile.len());
            found.insert(String::from_utf16_lossy(&entry.szExeFile[..end]).to_lowercase());
            next = Process32NextW(all, &mut entry);
        }
        let _ = CloseHandle(all);
    }
    Ok(found)
}

fn describe(hwnd: isize) -> Option<Target> {
    let pid = process(hwnd);
    let title = Window::from_raw_hwnd(hwnd as *mut _).title().unwrap_or_default();
    Some(Target { hwnd, pid, exe: program(pid)?, title })
}

pub fn front() -> Option<Target> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_invalid() { None } else { describe(hwnd.0 as isize) }
}

/// Store apps leave invisible ("cloaked") windows around.
fn cloaked(hwnd: isize) -> bool {
    let mut cloaked = 0u32;
    let asked = unsafe { DwmGetWindowAttribute(handle(hwnd), DWMWA_CLOAKED, (&raw mut cloaked).cast(), 4) };
    asked.is_ok() && cloaked != 0
}

/// Every window that's open, without Dogear's own.
fn open_windows() -> Vec<Target> {
    let windows = Window::enumerate().unwrap_or_default();
    windows
        .iter()
        .filter(|window| window.is_valid())
        .map(|window| window.as_raw_hwnd() as isize)
        .filter(|hwnd| !cloaked(*hwnd))
        .filter_map(describe)
        .filter(|target| target.pid != std::process::id() && !target.title.is_empty())
        .collect()
}

/// A running program's window: the one with this title, or else its largest. A game can have one for its log too.
pub fn window_of(pid: u32, title: &str) -> Option<isize> {
    let area =
        |target: &Target| place(target.hwnd).map_or(0, |(left, top, right, bottom)| (right - left) * (bottom - top));
    let windows = open_windows().into_iter().filter(|target| target.pid == pid);
    windows.max_by_key(|target| (target.title == title, area(target))).map(|target| target.hwnd)
}

/// The window that's there now in the place of this one: an app can close its window and open the same one again.
pub fn same_again(gone: &Target) -> Option<Target> {
    open_windows().into_iter().find(|target| (target.pid, &target.title) == (gone.pid, &gone.title))
}

/// Windows says that the app doesn't answer: it hasn't looked at its window for 5 seconds.
pub fn hangs(hwnd: isize) -> bool {
    unsafe { IsHungAppWindow(handle(hwnd)).as_bool() }
}

/// The windows that are open, by app, for choosing which app to record. One program can have
/// several: a game started from Unreal's editor has the editor's program name.
pub fn open_apps() -> Vec<Target> {
    let mut apps = open_windows();
    apps.retain(|target| target.exe != "explorer.exe");
    apps.sort_by(|a, b| (&a.exe, &a.title).cmp(&(&b.exe, &b.title)));
    apps.dedup_by(|a, b| (&a.exe, &a.title) == (&b.exe, &b.title));
    apps
}

/// Where the window is on the screen, without its shadow.
pub fn place(hwnd: isize) -> Option<Edges> {
    let mut rect = RECT::default();
    let size = size_of::<RECT>() as u32;
    let asked =
        unsafe { DwmGetWindowAttribute(handle(hwnd), DWMWA_EXTENDED_FRAME_BOUNDS, (&raw mut rect).cast(), size) };
    asked.ok().map(|()| (rect.left, rect.top, rect.right, rect.bottom))
}

/// Where a maximized or minimized window goes back to, and whether it's maximized, or will be once it's no longer
/// minimized. Windows counts these pixels from where the taskbar leaves room, not from the screen's corner.
pub fn goes_back_to(hwnd: isize) -> Option<(Edges, bool)> {
    let mut placement = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
    let hwnd = handle(hwnd);
    unsafe { GetWindowPlacement(hwnd, &mut placement) }.ok()?;
    let minimized = unsafe { IsIconic(hwnd).as_bool() };
    let maximized =
        unsafe { IsZoomed(hwnd).as_bool() } || minimized && placement.flags.contains(WPF_RESTORETOMAXIMIZED);
    let rect = placement.rcNormalPosition;
    Some(((rect.left, rect.top, rect.right, rect.bottom), maximized))
}

/// Moves one of Dogear's own windows. A window changes size when it arrives on a screen with another scale, so
/// it's put there twice.
pub fn put(hwnd: isize, (left, top, right, bottom): Edges) {
    for _ in 0..2 {
        let how = SWP_NOZORDER | SWP_NOACTIVATE;
        let _ = unsafe { SetWindowPos(handle(hwnd), None, left, top, right - left, bottom - top, how) };
    }
}

/// Whether the window is still there, showing or not. Windows can give its number to another app's window later.
pub fn there(target: &Target) -> bool {
    unsafe { IsWindow(Some(handle(target.hwnd))).as_bool() && process(target.hwnd) == target.pid }
}

pub fn showing(hwnd: isize) -> bool {
    unsafe { IsWindow(Some(handle(hwnd))).as_bool() && !IsIconic(handle(hwnd)).as_bool() }
}

/// Puts the app you were using back in front, so you can carry on.
pub fn bring_back(hwnd: isize) {
    if showing(hwnd) {
        let _ = unsafe { SetForegroundWindow(handle(hwnd)) };
    }
}

/// Puts an app's window in front, also if it was minimized, when you've pressed a button in Dogear. Or one of Dogear's
/// own, when you've pressed a shortcut.
pub fn bring_up(hwnd: isize) {
    if unsafe { IsIconic(handle(hwnd)).as_bool() } {
        // This one doesn't wait for the app, which may be busy.
        let _ = unsafe { ShowWindowAsync(handle(hwnd), SW_RESTORE) };
    }
    let in_front = || unsafe {
        let _ = SetForegroundWindow(handle(hwnd));
        GetForegroundWindow() == handle(hwnd)
    };
    if !in_front() {
        // Windows leaves this to the program that you're using, and Dogear's pages are in a program of their own. It also
        // lets the one do it that sent the last input. This is a mouse that doesn't move, and presses nothing.
        let still = INPUT { r#type: INPUT_MOUSE, ..Default::default() };
        unsafe { SendInput(&[still], size_of::<INPUT>() as i32) };
        in_front();
    }
}

/// Shows one of Dogear's own windows, and leaves the keyboard to the app in front.
pub fn show_quietly(hwnd: isize) {
    let _ = unsafe { ShowWindow(handle(hwnd), SW_SHOWNOACTIVATE) };
}

/// Only this much of one of Dogear's own windows is there, from its bottom up: a click above that is for what's behind it. None
/// for all of the window.
pub fn only_bottom(hwnd: isize, height: Option<i32>) {
    let mut rect = RECT::default();
    unsafe {
        let _ = GetWindowRect(handle(hwnd), &mut rect);
        let (width, whole) = (rect.right - rect.left, rect.bottom - rect.top);
        let part = height.filter(|height| *height < whole);
        let part = part.map(|height| CreateRectRgn(0, whole - height, width, whole));
        // Windows keeps it, unless that didn't work.
        if SetWindowRgn(handle(hwnd), part, true) == 0
            && let Some(part) = part
        {
            let _ = DeleteObject(part.into());
        }
    }
}

/// Lets nothing happen when you let go of Alt in one of Dogear's own windows. Windows would wait for a letter of the window's
/// menu then, until the next key or click. There's no menu to see, and the pages stand still for as long, as they're in a
/// program of their own that waits for the window. That happens after a shortcut with Alt too, if the window comes to the
/// front before you let go.
pub fn without_menu(hwnd: isize) {
    let _ = unsafe { SetWindowSubclass(handle(hwnd), Some(no_menu), 1, 0) };
}

extern "system" fn no_menu(hwnd: HWND, message: u32, what: WPARAM, key: LPARAM, _: usize, _: usize) -> LRESULT {
    // Windows uses the last four bits for itself. Alt with another key says which one, like the space for the menu to move a
    // window with.
    if message == WM_SYSCOMMAND && what.0 & 0xFFF0 == SC_KEYMENU as usize && key.0 == 0 {
        return LRESULT(0);
    }
    unsafe { DefSubclassProc(hwnd, message, what, key) }
}

/// Gives one of Dogear's own windows the icon that the taskbar shows for it, which Tauri leaves
/// alone. `png` is a square of `size` pixels.
pub fn set_taskbar_icon(hwnd: isize, png: &[u8], size: u32) {
    // Windows' number for the only version of icons there is.
    const VERSION: u32 = 0x0003_0000;
    let size = size as i32;
    let Ok(icon) = (unsafe { CreateIconFromResourceEx(png, true, VERSION, size, size, LR_DEFAULTCOLOR) }) else {
        return;
    };
    let (kind, icon) = (WPARAM(ICON_BIG as usize), LPARAM(icon.0 as isize));
    let before = unsafe { SendMessageW(handle(hwnd), WM_SETICON, Some(kind), Some(icon)) };
    // The one it replaces was made here too, and nothing shows it any more.
    if before.0 != 0 {
        let _ = unsafe { DestroyIcon(HICON(before.0 as *mut _)) };
    }
}
