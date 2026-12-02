use std::{
    ffi::c_void,
    ptr::null_mut,
    sync::{
        OnceLock,
        atomic::{AtomicU32, Ordering},
    },
    thread,
    time::Duration,
};

use crate::{
    feat::{bob, deposit, forward},
    input::core::registry,
    wardogs::{focus, status},
};

type HInstance = *mut c_void;
type Hwnd = *mut c_void;
type HWinEventHook = *mut c_void;
type LParam = isize;

const EVENT_SYSTEM_FOREGROUND: u32 = 0x0003;
const WINEVENT_OUTOFCONTEXT: u32 = 0x0000;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
const SW_RESTORE: i32 = 9;
const TH32CS_SNAPPROCESS: u32 = 0x00000002;
const MAX_PATH: usize = 260;

static FOCUS_GENERATION: AtomicU32 = AtomicU32::new(0);
static FOCUS_HOOK: OnceLock<usize> = OnceLock::new();

#[repr(C)]
struct ProcessEntry32W {
    dw_size: u32,
    cnt_usage: u32,
    th32_process_id: u32,
    th32_default_heap_id: usize,
    th32_module_id: u32,
    cnt_threads: u32,
    th32_parent_process_id: u32,
    pc_pri_class_base: i32,
    dw_flags: u32,
    sz_exe_file: [u16; MAX_PATH],
}

struct WindowSearch {
    process_id: u32,
    hwnd: Hwnd,
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetForegroundWindow() -> Hwnd;

    fn GetWindowThreadProcessId(hwnd: Hwnd, process_id: *mut u32) -> u32;

    fn SetWinEventHook(
        event_min: u32,
        event_max: u32,
        hmod_win_event_proc: HInstance,
        pfn_win_event_proc: Option<
            unsafe extern "system" fn(HWinEventHook, u32, Hwnd, i32, i32, u32, u32),
        >,
        id_process: u32,
        id_thread: u32,
        dw_flags: u32,
    ) -> HWinEventHook;

    fn UnhookWinEvent(hook: HWinEventHook) -> i32;

    fn EnumWindows(
        callback: Option<unsafe extern "system" fn(Hwnd, LParam) -> i32>,
        l_param: LParam,
    ) -> i32;

    fn IsWindowVisible(hwnd: Hwnd) -> i32;
    fn SetForegroundWindow(hwnd: Hwnd) -> i32;
    fn ShowWindow(hwnd: Hwnd, command: i32) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn OpenProcess(dw_desired_access: u32, b_inherit_handle: i32, dw_process_id: u32) -> HInstance;

    fn QueryFullProcessImageNameW(
        h_process: HInstance,
        dw_flags: u32,
        lp_exe_name: *mut u16,
        lpdw_size: *mut u32,
    ) -> i32;

    fn CloseHandle(handle: HInstance) -> i32;

    fn CreateToolhelp32Snapshot(dw_flags: u32, th32_process_id: u32) -> HInstance;
    fn Process32FirstW(snapshot: HInstance, entry: *mut ProcessEntry32W) -> i32;
    fn Process32NextW(snapshot: HInstance, entry: *mut ProcessEntry32W) -> i32;
}

/// Returns true if the specified window belongs to the Wardogs process.
fn is_wardogs_window(hwnd: Hwnd) -> bool {
    if hwnd.is_null() {
        return false;
    }

    let mut process_id = 0u32;

    unsafe {
        GetWindowThreadProcessId(hwnd, &mut process_id);
    }

    if process_id == 0 {
        return false;
    }

    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, process_id) };

    if process.is_null() {
        return false;
    }

    let mut buffer = [0u16; 1024];
    let mut size = buffer.len() as u32;

    let success = unsafe { QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut size) };

    unsafe {
        CloseHandle(process);
    }

    if success == 0 {
        return false;
    }

    let path = String::from_utf16_lossy(&buffer[..size as usize]);

    let own_window = status::is_own_window(hwnd);

    path.rsplit('\\')
        .next()
        .is_some_and(|name| name.eq_ignore_ascii_case("WardogsClient-Win64-Shipping.exe"))
        || own_window
}

/// Updates the game focus state based on the current foreground window.
fn update_game_focus() {
    let generation = FOCUS_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;

    thread::spawn(move || {
        thread::sleep(Duration::from_millis(100));

        // Ignore outdated focus checks.
        if FOCUS_GENERATION.load(Ordering::SeqCst) != generation {
            return;
        }

        let foreground = unsafe { GetForegroundWindow() };
        let focused = is_wardogs_window(foreground);

        let was_focused = focus::is_game_focused();

        if focused == was_focused {
            return;
        }

        focus::set_game_focused(focused);

        if !focused {
            FOCUS_GENERATION.fetch_add(1, Ordering::SeqCst);

            registry::clear_pressed_keys();

            if let Err(error) = forward::deactivate() {
                eprintln!("Failed to deactivate Forward: {}", error);
            }

            if let Err(error) = bob::deactivate() {
                eprintln!("Failed to deactivate Bob: {}", error);
            }

            if let Err(error) = deposit::deactivate() {
                eprintln!("Failed to deactivate Deposit: {}", error);
            }
        }

        if let Err(error) = status::set_game_focus(focused) {
            eprintln!("Failed to update game focus status: {}", error);
        }

        println!("Wardogs focus changed: {}", focused);
    });
}

unsafe extern "system" fn foreground_changed(
    _hook: HWinEventHook,
    _event: u32,
    _hwnd: Hwnd,
    id_object: i32,
    id_child: i32,
    _event_thread: u32,
    _event_time: u32,
) {
    if id_object != 0 || id_child != 0 {
        return;
    }

    update_game_focus();
}

/// Installs a Windows event hook to monitor foreground window changes and update the game focus state.
pub fn install_focus_hook() -> Result<(), String> {
    let hook = unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            null_mut(),
            Some(foreground_changed),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        )
    };

    if hook.is_null() {
        return Err("Failed to install Wardogs foreground hook".into());
    }

    if FOCUS_HOOK.set(hook as usize).is_err() {
        unsafe {
            UnhookWinEvent(hook);
        }

        return Err("Wardogs foreground hook already installed".into());
    }

    // Evaluate the initial foreground window.
    update_game_focus();

    Ok(())
}

/// Uninstalls the Windows event hook for monitoring foreground window changes.
pub fn uninstall_focus_hook() {
    FOCUS_GENERATION.fetch_add(1, Ordering::SeqCst);

    if let Some(hook) = FOCUS_HOOK.get() {
        unsafe {
            UnhookWinEvent(*hook as HWinEventHook);
        }
    }
}

/// Callback function for EnumWindows to find the Wardogs window.
unsafe extern "system" fn find_wardogs_window(hwnd: Hwnd, l_param: LParam) -> i32 {
    let search = unsafe { &mut *(l_param as *mut WindowSearch) };

    let mut process_id = 0u32;

    unsafe {
        GetWindowThreadProcessId(hwnd, &mut process_id);
    }

    if process_id == search.process_id && unsafe { IsWindowVisible(hwnd) } != 0 {
        search.hwnd = hwnd;
        return 0;
    }

    1
}

/// Finds the process ID of Wardogs by enumerating all processes and checking their executable names.
fn find_wardogs_process_id() -> Option<u32> {
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };

    if snapshot as isize == -1 {
        return None;
    }

    let mut entry = ProcessEntry32W {
        dw_size: std::mem::size_of::<ProcessEntry32W>() as u32,
        cnt_usage: 0,
        th32_process_id: 0,
        th32_default_heap_id: 0,
        th32_module_id: 0,
        cnt_threads: 0,
        th32_parent_process_id: 0,
        pc_pri_class_base: 0,
        dw_flags: 0,
        sz_exe_file: [0; MAX_PATH],
    };

    let mut result = None;

    unsafe {
        if Process32FirstW(snapshot, &mut entry) != 0 {
            loop {
                let name = String::from_utf16_lossy(
                    &entry.sz_exe_file[..entry
                        .sz_exe_file
                        .iter()
                        .position(|&c| c == 0)
                        .unwrap_or(MAX_PATH)],
                );

                if name.eq_ignore_ascii_case("WardogsClient-Win64-Shipping.exe") {
                    result = Some(entry.th32_process_id);
                    break;
                }

                if Process32NextW(snapshot, &mut entry) == 0 {
                    break;
                }
            }
        }

        CloseHandle(snapshot);
    }

    result
}

/// Returns true if the Wardogs process is currently running.
pub fn is_wardogs_running() -> bool {
    find_wardogs_process_id().is_some()
}

/// Brings the Wardogs window to the foreground, restoring it if minimized.
pub fn focus_wardogs() -> Result<(), String> {
    let process_id =
        find_wardogs_process_id().ok_or("Wardogs process not found. Is the game running?")?;

    let mut search = WindowSearch {
        process_id,
        hwnd: null_mut(),
    };

    unsafe {
        EnumWindows(
            Some(find_wardogs_window),
            &mut search as *mut WindowSearch as LParam,
        );
    }

    if search.hwnd.is_null() {
        return Err("Wardogs window not found.".into());
    }

    unsafe {
        ShowWindow(search.hwnd, SW_RESTORE);

        if GetForegroundWindow() == search.hwnd {
            return Ok(());
        }

        if SetForegroundWindow(search.hwnd) == 0 {
            return Err("Windows refused to focus Wardogs.".into());
        }
    }

    Ok(())
}
