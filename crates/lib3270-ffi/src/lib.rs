use libloading::Library;
use serde::{Deserialize, Serialize};
use std::env;
use std::ffi::CString;
use std::fs::File;
use std::io::Write;
use std::os::raw::{c_char, c_int, c_void};
use std::sync::{Arc, Mutex};
use tauri::State;
use thiserror::Error;

// Include the compiled lib3270.dll bytes directly into our binary at compile-time.
// This ensures single-binary zero-dependency deployment on Windows.
const LIB3270_DLL_BYTES: &[u8] = include_bytes!("../lib3270.dll");

#[derive(Error, Debug)]
pub enum FFIError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Library loading error: {0}")]
    LibLoading(#[from] libloading::Error),
    #[error("Mainframe Session creation failed")]
    SessionCreationCanceled,
    #[error("Symbol resolution failed: {0}")]
    SymbolNotFound(String),
}

/// Dynamic function signatures for lib3270 mapping.
type Lib3270SessionNew = unsafe extern "C" fn(brand: *const c_char) -> *mut c_void;
type Lib3270SessionFree = unsafe extern "C" fn(session: *mut c_void);
type Lib3270ConnectUrl =
    unsafe extern "C" fn(session: *mut c_void, url: *const c_char, seconds: c_int) -> c_int;
type Lib3270Disconnect = unsafe extern "C" fn(session: *mut c_void) -> c_int;
type Lib3270Enter = unsafe extern "C" fn(session: *mut c_void) -> c_int;
type Lib3270PfKey = unsafe extern "C" fn(session: *mut c_void, key: c_int) -> c_int;
type Lib3270PaKey = unsafe extern "C" fn(session: *mut c_void, key: c_int) -> c_int;
type Lib3270InputString =
    unsafe extern "C" fn(session: *mut c_void, text: *const c_char, length: c_int) -> c_int;
type Lib3270IsConnected = unsafe extern "C" fn(session: *mut c_void) -> c_int;
type Lib3270GetScreenSize =
    unsafe extern "C" fn(session: *mut c_void, rows: *mut c_int, cols: *mut c_int);
type Lib3270GetStringAtAddress = unsafe extern "C" fn(
    session: *mut c_void,
    offset: c_int,
    len: c_int,
    lf: c_char,
) -> *mut c_char;
type Lib3270Free = unsafe extern "C" fn(ptr: *mut c_void);
type Lib3270CursorLeft = unsafe extern "C" fn(session: *mut c_void) -> c_int;
type Lib3270CursorRight = unsafe extern "C" fn(session: *mut c_void) -> c_int;
type Lib3270CursorUp = unsafe extern "C" fn(session: *mut c_void) -> c_int;
type Lib3270CursorDown = unsafe extern "C" fn(session: *mut c_void) -> c_int;
type Lib3270NextField = unsafe extern "C" fn(session: *mut c_void) -> c_int;
type Lib3270PreviousField = unsafe extern "C" fn(session: *mut c_void) -> c_int;
type Lib3270EraseEof = unsafe extern "C" fn(session: *mut c_void) -> c_int;
type Lib3270KybdReset = unsafe extern "C" fn(session: *mut c_void) -> c_int;
type Lib3270IsUnlocked = unsafe extern "C" fn(session: *mut c_void) -> c_int;
type Lib3270GetCursorAddress = unsafe extern "C" fn(session: *mut c_void) -> c_int;
type Lib3270SetCursorPosition =
    unsafe extern "C" fn(session: *mut c_void, row: c_int, col: c_int) -> c_int;
type Lib3270MainIterate = unsafe extern "C" fn(session: *mut c_void, wait: c_int);
type Lib3270Wait = unsafe extern "C" fn(session: *mut c_void, seconds: c_int) -> c_int;
type Lib3270WaitForReady = unsafe extern "C" fn(session: *mut c_void, seconds: c_int) -> c_int;
type Lib3270Clear = unsafe extern "C" fn(session: *mut c_void) -> c_int;
type Lib3270WaitForConnected = unsafe extern "C" fn(session: *mut c_void, seconds: c_int) -> c_int;
type Lib3270GetConnectionState = unsafe extern "C" fn(session: *const c_void) -> c_int;
type Lib3270Pconnected = unsafe extern "C" fn(session: *const c_void) -> c_int;
type Lib3270SetUrl = unsafe extern "C" fn(session: *mut c_void, url: *const c_char) -> c_int;
type Lib3270Reconnect = unsafe extern "C" fn(session: *mut c_void, seconds: c_int) -> c_int;
type Lib3270GetFieldAttribute = unsafe extern "C" fn(session: *const c_void, baddr: c_int) -> u8;
type Lib3270GetIsProtected = unsafe extern "C" fn(session: *const c_void, baddr: c_int) -> c_int;
type Lib3270GetAttributeAtAddress = unsafe extern "C" fn(session: *mut c_void, baddr: c_int) -> u16;

/// Struct containing dynamically resolved FFI pointers from lib3270.dll
pub struct Lib3270Api {
    _lib: Library,
    session_new: Lib3270SessionNew,
    session_free: Lib3270SessionFree,
    connect_url: Lib3270ConnectUrl,
    disconnect: Lib3270Disconnect,
    enter: Lib3270Enter,
    pf_key: Lib3270PfKey,
    pa_key: Lib3270PaKey,
    input_string: Lib3270InputString,
    is_connected: Lib3270IsConnected,
    get_screen_size: Lib3270GetScreenSize,
    get_string_at_address: Lib3270GetStringAtAddress,
    free: Lib3270Free,
    cursor_left: Lib3270CursorLeft,
    cursor_right: Lib3270CursorRight,
    cursor_up: Lib3270CursorUp,
    cursor_down: Lib3270CursorDown,
    next_field: Lib3270NextField,
    previous_field: Lib3270PreviousField,
    erase_eof: Lib3270EraseEof,
    kybd_reset: Lib3270KybdReset,
    is_unlocked: Lib3270IsUnlocked,
    get_cursor_address: Lib3270GetCursorAddress,
    set_cursor_position: Lib3270SetCursorPosition,
    main_iterate: Lib3270MainIterate,
    wait: Lib3270Wait,
    wait_for_ready: Lib3270WaitForReady,
    clear: Lib3270Clear,
    wait_for_connected: Lib3270WaitForConnected,
    get_connection_state: Lib3270GetConnectionState,
    pconnected: Lib3270Pconnected,
    set_url: Lib3270SetUrl,
    reconnect: Lib3270Reconnect,
    get_field_attribute: Lib3270GetFieldAttribute,
    get_is_protected: Lib3270GetIsProtected,
    get_attribute_at_address: Lib3270GetAttributeAtAddress,
}

impl Lib3270Api {
    /// Extract embedded DLL and load its symbols at runtime.
    pub fn load() -> Result<Self, FFIError> {
        // Find or create a temporary path for the DLL
        let mut temp_dir = env::temp_dir();
        temp_dir.push("reliq_lib3270.dll");

        // Write the embedded bytes out to disk.
        // On Windows, if the DLL is already loaded in this or another process,
        // File::create will fail with Error 32 (sharing violation).
        // In that case, we can safely ignore the write error and proceed to load the existing DLL.
        match File::create(&temp_dir) {
            Ok(mut file) => {
                let _ = file.write_all(LIB3270_DLL_BYTES);
                let _ = file.flush();
            }
            Err(e) => {
                if e.raw_os_error() != Some(32) {
                    return Err(FFIError::Io(e));
                }
            }
        }

        // Prepend MSYS2 MinGW64 bin directory to PATH to resolve dynamic link dependencies on Windows.
        if let Ok(path) = env::var("PATH") {
            let new_path = format!(r"C:\msys64\mingw64\bin;{}", path);
            unsafe {
                env::set_var("PATH", new_path);
            }
        }

        unsafe {
            let lib = Library::new(&temp_dir)?;

            let session_new = *lib.get::<Lib3270SessionNew>(b"lib3270_session_new\0")?;
            let session_free = *lib.get::<Lib3270SessionFree>(b"lib3270_session_free\0")?;
            let connect_url = *lib.get::<Lib3270ConnectUrl>(b"lib3270_connect_url\0")?;
            let disconnect = *lib.get::<Lib3270Disconnect>(b"lib3270_disconnect\0")?;
            let enter = *lib.get::<Lib3270Enter>(b"lib3270_enter\0")?;
            let pf_key = *lib.get::<Lib3270PfKey>(b"lib3270_pfkey\0")?;
            let pa_key = *lib.get::<Lib3270PaKey>(b"lib3270_pakey\0")?;
            let input_string = *lib.get::<Lib3270InputString>(b"lib3270_input_string\0")?;
            let is_connected = *lib.get::<Lib3270IsConnected>(b"lib3270_is_connected\0")?;
            let get_screen_size = *lib.get::<Lib3270GetScreenSize>(b"lib3270_get_screen_size\0")?;
            let get_string_at_address =
                *lib.get::<Lib3270GetStringAtAddress>(b"lib3270_get_string_at_address\0")?;
            let free = *lib.get::<Lib3270Free>(b"lib3270_free\0")?;
            let cursor_left = *lib.get::<Lib3270CursorLeft>(b"lib3270_cursor_left\0")?;
            let cursor_right = *lib.get::<Lib3270CursorRight>(b"lib3270_cursor_right\0")?;
            let cursor_up = *lib.get::<Lib3270CursorUp>(b"lib3270_cursor_up\0")?;
            let cursor_down = *lib.get::<Lib3270CursorDown>(b"lib3270_cursor_down\0")?;
            let next_field = *lib.get::<Lib3270NextField>(b"lib3270_nextfield\0")?;
            let previous_field = *lib.get::<Lib3270PreviousField>(b"lib3270_previousfield\0")?;
            let erase_eof = *lib.get::<Lib3270EraseEof>(b"lib3270_eraseeof\0")?;
            let kybd_reset = *lib.get::<Lib3270KybdReset>(b"lib3270_kybdreset\0")?;
            let is_unlocked = *lib.get::<Lib3270IsUnlocked>(b"lib3270_is_unlocked\0")?;
            let get_cursor_address =
                *lib.get::<Lib3270GetCursorAddress>(b"lib3270_get_cursor_address\0")?;
            let set_cursor_position =
                *lib.get::<Lib3270SetCursorPosition>(b"lib3270_set_cursor_position\0")?;
            let main_iterate = *lib.get::<Lib3270MainIterate>(b"lib3270_main_iterate\0")?;
            let wait = *lib.get::<Lib3270Wait>(b"lib3270_wait\0")?;
            let wait_for_ready = *lib.get::<Lib3270WaitForReady>(b"lib3270_wait_for_ready\0")?;
            let clear = *lib.get::<Lib3270Clear>(b"lib3270_clear\0")?;
            let wait_for_connected =
                *lib.get::<Lib3270WaitForConnected>(b"lib3270_wait_for_connected\0")?;
            let get_connection_state =
                *lib.get::<Lib3270GetConnectionState>(b"lib3270_get_connection_state\0")?;
            let pconnected = *lib.get::<Lib3270Pconnected>(b"lib3270_pconnected\0")?;
            let set_url = *lib.get::<Lib3270SetUrl>(b"lib3270_set_url\0")?;
            let reconnect = *lib.get::<Lib3270Reconnect>(b"lib3270_reconnect\0")?;
            // Attribute reading — may not exist in older lib3270 builds; fall back gracefully
            let get_field_attribute = lib
                .get::<Lib3270GetFieldAttribute>(b"lib3270_get_field_attribute\0")
                .map(|f| *f)
                .unwrap_or_else(|_| {
                    // Stub: always return 0x20 (unprotected normal) if symbol missing
                    unsafe extern "C" fn stub(_s: *const c_void, _b: c_int) -> u8 {
                        0x20
                    }
                    stub
                });
            let get_is_protected = lib
                .get::<Lib3270GetIsProtected>(b"lib3270_get_is_protected\0")
                .map(|f| *f)
                .unwrap_or_else(|_| {
                    unsafe extern "C" fn stub(_s: *const c_void, _b: c_int) -> c_int {
                        0
                    }
                    stub
                });
            let get_attribute_at_address = lib
                .get::<Lib3270GetAttributeAtAddress>(b"lib3270_get_attribute_at_address\0")
                .map(|f| *f)
                .unwrap_or_else(|_| {
                    unsafe extern "C" fn stub(_s: *mut c_void, _b: c_int) -> u16 {
                        0
                    }
                    stub
                });

            Ok(Self {
                _lib: lib,
                session_new,
                session_free,
                connect_url,
                disconnect,
                enter,
                pf_key,
                pa_key,
                input_string,
                is_connected,
                get_screen_size,
                get_string_at_address,
                free,
                cursor_left,
                cursor_right,
                cursor_up,
                cursor_down,
                next_field,
                previous_field,
                erase_eof,
                kybd_reset,
                is_unlocked,
                get_cursor_address,
                set_cursor_position,
                main_iterate,
                wait,
                wait_for_ready,
                clear,
                wait_for_connected,
                get_connection_state,
                pconnected,
                set_url,
                reconnect,
                get_field_attribute,
                get_is_protected,
                get_attribute_at_address,
            })
        }
    }
}

/// Thread-safe active mainframe emulator session wrapper.
pub struct MainframeSession {
    api: Arc<Lib3270Api>,
    session_ptr: *mut c_void,
}

// Make MainframeSession Send and Sync so we can share it across Tauri command threads.
unsafe impl Send for MainframeSession {}
unsafe impl Sync for MainframeSession {}

impl MainframeSession {
    pub fn new(api: Arc<Lib3270Api>) -> Result<Self, FFIError> {
        let model = CString::new("3279-2").unwrap();
        let session_ptr = unsafe { (api.session_new)(model.as_ptr()) };

        if session_ptr.is_null() {
            return Err(FFIError::SessionCreationCanceled);
        }

        Ok(Self { api, session_ptr })
    }

    pub fn connect(&self, host: &str) -> Result<(), String> {
        let url = if host.contains("://") {
            host.to_string()
        } else {
            format!("tn3270://{}", host)
        };
        let url_c = CString::new(url).map_err(|e| e.to_string())?;
        let res = unsafe { (self.api.connect_url)(self.session_ptr, url_c.as_ptr(), 10) };
        if res < 0 {
            return Err(format!("Connection failed with error code: {}", res));
        }
        Ok(())
    }

    pub fn disconnect(&self) {
        unsafe { (self.api.disconnect)(self.session_ptr) };
    }

    pub fn is_connected(&self) -> bool {
        unsafe { (self.api.is_connected)(self.session_ptr) != 0 }
    }

    pub fn send_enter(&self) {
        unsafe { (self.api.enter)(self.session_ptr) };
    }

    pub fn send_pf_key(&self, key: i32) {
        unsafe { (self.api.pf_key)(self.session_ptr, key as c_int) };
    }

    pub fn send_pa_key(&self, key: i32) {
        unsafe { (self.api.pa_key)(self.session_ptr, key as c_int) };
    }

    pub fn send_string(&self, text: &str) {
        let text_c = CString::new(text).unwrap();
        unsafe { (self.api.input_string)(self.session_ptr, text_c.as_ptr(), -1) };
    }

    pub fn get_screen_size(&self) -> (i32, i32) {
        let mut rows: c_int = 0;
        let mut cols: c_int = 0;
        unsafe { (self.api.get_screen_size)(self.session_ptr, &mut rows, &mut cols) };
        (rows as i32, cols as i32)
    }

    pub fn cursor_left(&self) {
        unsafe {
            (self.api.cursor_left)(self.session_ptr);
        }
    }

    pub fn cursor_right(&self) {
        unsafe {
            (self.api.cursor_right)(self.session_ptr);
        }
    }

    pub fn cursor_up(&self) {
        unsafe {
            (self.api.cursor_up)(self.session_ptr);
        }
    }

    pub fn cursor_down(&self) {
        unsafe {
            (self.api.cursor_down)(self.session_ptr);
        }
    }

    pub fn next_field(&self) {
        unsafe {
            (self.api.next_field)(self.session_ptr);
        }
    }

    pub fn previous_field(&self) {
        unsafe {
            (self.api.previous_field)(self.session_ptr);
        }
    }

    pub fn erase_eof(&self) {
        unsafe {
            (self.api.erase_eof)(self.session_ptr);
        }
    }

    pub fn kybd_reset(&self) {
        unsafe {
            (self.api.kybd_reset)(self.session_ptr);
        }
    }

    pub fn is_unlocked(&self) -> bool {
        unsafe { (self.api.is_unlocked)(self.session_ptr) != 0 }
    }

    pub fn get_cursor_address(&self) -> i32 {
        unsafe { (self.api.get_cursor_address)(self.session_ptr) }
    }

    pub fn set_cursor_position(&self, row: i32, col: i32) {
        unsafe {
            (self.api.set_cursor_position)(self.session_ptr, row, col);
        }
    }

    pub fn main_iterate(&self, wait: bool) {
        unsafe {
            (self.api.main_iterate)(self.session_ptr, if wait { 1 } else { 0 });
        }
    }

    pub fn wait(&self, seconds: i32) {
        unsafe {
            (self.api.wait)(self.session_ptr, seconds);
        }
    }

    pub fn wait_for_ready(&self, seconds: i32) {
        unsafe {
            (self.api.wait_for_ready)(self.session_ptr, seconds);
        }
    }

    pub fn wait_for_connected(&self, seconds: i32) -> Result<(), String> {
        let res = unsafe { (self.api.wait_for_connected)(self.session_ptr, seconds) };
        if res != 0 {
            return Err(format!(
                "Wait for connected failed or timed out with code: {}",
                res
            ));
        }
        Ok(())
    }

    pub fn get_connection_state(&self) -> i32 {
        unsafe { (self.api.get_connection_state)(self.session_ptr) }
    }

    pub fn pconnected(&self) -> bool {
        unsafe { (self.api.pconnected)(self.session_ptr) != 0 }
    }

    pub fn set_url(&self, url: &str) -> Result<(), String> {
        let url_c = CString::new(url).map_err(|e| e.to_string())?;
        let res = unsafe { (self.api.set_url)(self.session_ptr, url_c.as_ptr()) };
        if res < 0 {
            return Err(format!("set_url failed with error: {}", res));
        }
        Ok(())
    }

    pub fn reconnect(&self, seconds: i32) -> Result<(), String> {
        let res = unsafe { (self.api.reconnect)(self.session_ptr, seconds) };
        if res < 0 {
            return Err(format!("reconnect failed with error: {}", res));
        }
        Ok(())
    }

    pub fn clear(&self) {
        unsafe {
            (self.api.clear)(self.session_ptr);
        }
    }

    pub fn read_screen_matrix(&self) -> String {
        let (rows, cols) = self.get_screen_size();
        if rows <= 0 || cols <= 0 {
            return String::new();
        }

        let total_chars = (rows * cols) as usize;
        let ptr = unsafe {
            (self.api.get_string_at_address)(self.session_ptr, 0, total_chars as c_int, 0)
        };

        if ptr.is_null() {
            return String::new();
        }

        let slice = unsafe { std::slice::from_raw_parts(ptr as *const u8, total_chars) };
        let mut bytes = slice.to_vec();
        for b in &mut bytes {
            if *b == 0 {
                *b = b' ';
            }
        }
        let s = String::from_utf8_lossy(&bytes).into_owned();

        unsafe {
            (self.api.free)(ptr as *mut c_void);
        }
        s
    }

    pub fn get_field_attribute(&self, baddr: i32) -> u8 {
        unsafe { (self.api.get_field_attribute)(self.session_ptr, baddr as c_int) }
    }

    pub fn get_is_protected(&self, baddr: i32) -> bool {
        unsafe { (self.api.get_is_protected)(self.session_ptr, baddr as c_int) == 1 }
    }

    pub fn get_attribute_at_address(&self, baddr: i32) -> u16 {
        unsafe { (self.api.get_attribute_at_address)(self.session_ptr, baddr as c_int) }
    }

    /// Read the screen buffer and produce plain-text lines plus ANSI-colored lines.
    pub fn read_screen_with_ansi(&self) -> (Vec<String>, Vec<String>) {
        let screen_text = self.read_screen_matrix();
        let (rows, cols) = self.get_screen_size();
        let rows = rows.max(1) as usize;
        let cols = cols.max(1) as usize;
        let total = rows * cols;

        let mut chars: Vec<char> = screen_text.chars().collect();
        if chars.len() < total {
            chars.resize(total, ' ');
        } else {
            chars.truncate(total);
        }

        let mut text_lines = Vec::with_capacity(rows);
        let mut ansi_lines = Vec::with_capacity(rows);

        for row in 0..rows {
            let mut text_line = String::with_capacity(cols);
            let mut ansi_line = String::with_capacity(cols * 12);
            let mut prev_style = String::new();

            for col in 0..cols {
                let idx = row * cols + col;
                let ch = chars[idx];
                text_line.push(ch);

                let baddr = idx as i32;
                let attr = self.get_attribute_at_address(baddr);
                let field_attr = self.get_field_attribute(baddr);
                let protected = self.get_is_protected(baddr);
                let style = cell_style_to_ansi(attr, field_attr, protected);

                if style != prev_style {
                    if !prev_style.is_empty() {
                        ansi_line.push_str("\x1b[0m");
                    }
                    ansi_line.push_str(&style);
                    prev_style = style;
                }
                ansi_line.push(ch);
            }

            if !prev_style.is_empty() {
                ansi_line.push_str("\x1b[0m");
            }

            text_lines.push(text_line);
            ansi_lines.push(ansi_line);
        }

        (text_lines, ansi_lines)
    }

    pub fn type_at_cursor(&self, value: &str) {
        self.erase_eof();
        if !value.is_empty() {
            self.send_string(value);
        }
    }

    pub fn type_in_command_field(&self, value: &str) {
        let (_, cols) = self.get_screen_size();
        let text = self.read_screen_matrix();
        let (row, col) = find_command_field_start(&text, cols.max(1) as usize);
        self.set_cursor_position(row, col);
        self.type_at_cursor(value);
    }
}

fn find_command_field_start(text: &str, cols: usize) -> (i32, i32) {
    let cols = cols.max(1);
    let lines: Vec<String> = text
        .chars()
        .collect::<Vec<_>>()
        .chunks(cols)
        .map(|chunk| chunk.iter().collect())
        .collect();

    for (i, line) in lines.iter().enumerate() {
        let upper = line.to_uppercase();
        if let Some(pos) = upper.find("LOGON ===>") {
            return (i as i32, (pos + "LOGON ===>".len()) as i32);
        }
        if let Some(pos) = upper.find("OPTION ===>") {
            return (i as i32, (pos + "OPTION ===>".len()) as i32);
        }
        if let Some(pos) = line.find("===>") {
            return (i as i32, (pos + 3) as i32);
        }
    }
    (22, 38)
}

fn screen_has_command_field(text: &str) -> bool {
    text.contains("===>")
}

fn logon_needs_password(text: &str) -> bool {
    let upper = text.to_uppercase();
    upper.contains("PASSWORD") || upper.contains("REENTER") || upper.contains("CURRENT PASSWORD")
}

fn logon_user_in_use(text: &str) -> bool {
    let upper = text.to_uppercase();
    upper.contains("IN USE") || upper.contains("LOGON REJECTED")
}

fn logon_is_ready(text: &str) -> bool {
    let upper = text.to_uppercase();
    (upper.contains("READY") && !upper.contains("NOT READY"))
        || upper.contains("SESSION ESTABLISHED")
        || upper.contains("LOGON RECONNECT SUCCESSFUL")
        || text.contains("***")
}

fn logon_is_logon_panel(text: &str) -> bool {
    text.to_uppercase().contains("LOGON") && text.contains("===>")
}

fn logon_is_boot_banner(text: &str) -> bool {
    let upper = text.to_uppercase();
    (upper.contains("TUR(N)KEY")
        || upper.contains("MVS 3.8")
        || upper.contains("HERCULES VERSION")
        || (upper.contains("TK5") && upper.contains("CREDITS")))
        && !logon_is_logon_panel(text)
        && !upper.contains("ENTER LOGON OR LOGOFF")
}

fn logon_is_logon_command_screen(text: &str) -> bool {
    let upper = text.to_uppercase();
    upper.contains("ENTER LOGON OR LOGOFF") || logon_is_logon_panel(text)
}

fn logon_password_rejected(text: &str) -> bool {
    let upper = text.to_uppercase();
    upper.contains("PASSWORD NOT AUTHORIZED")
        || upper.contains("INVALID CURRENT PASSWORD")
        || upper.contains("IKJ56421I")
}

/// Map IBM 3279 cell + field attributes to an ANSI SGR prefix.
fn cell_style_to_ansi(attr: u16, field_attr: u8, protected: bool) -> String {
    const ATTR_COLOR: u16 = 0x000F;
    const ATTR_INVERT: u16 = 0x0080;
    const ATTR_INTENSIFY: u16 = 0x0800;
    const ATTR_UNDERLINE: u16 = 0x0400;
    const ATTR_BLINK: u16 = 0x0200;

    const FA_INTENSITY: u8 = 0x0c;
    const FA_INT_HIGH: u8 = 0x08;
    const FA_INT_ZERO: u8 = 0x0c;

    let mut codes: Vec<&str> = Vec::new();

    // Nondisplay fields render as hidden.
    if (field_attr & FA_INTENSITY) == FA_INT_ZERO {
        codes.push("8");
    }

    match attr & ATTR_COLOR {
        0x0000 => {
            if protected {
                codes.push("34"); // classic protected = blue
            } else {
                codes.push("32"); // classic input = green
            }
        }
        0x0001 => codes.push("34"),       // Blue
        0x0002 => codes.push("31"),       // Red
        0x0003 => codes.push("35"),       // Pink
        0x0004 => codes.push("32"),       // Green
        0x0005 => codes.push("36"),       // Turquoise
        0x0006 => codes.push("33"),       // Yellow
        0x0007 => codes.push("37"),       // White
        0x0008 => codes.push("30"),       // Black
        0x0009 => codes.push("94"),       // Dark blue
        0x000A => codes.push("38;5;208"), // Orange
        0x000B => codes.push("95"),       // Purple
        0x000C => codes.push("92"),       // Dark green
        0x000D => codes.push("96"),       // Dark turquoise
        0x000E => codes.push("93"),       // Mustard
        0x000F => codes.push("90"),       // Gray
        _ => {}
    }

    if attr & ATTR_INTENSIFY != 0 || (field_attr & FA_INTENSITY) == FA_INT_HIGH {
        codes.push("1");
    }
    if attr & ATTR_UNDERLINE != 0 {
        codes.push("4");
    }
    if attr & ATTR_BLINK != 0 {
        codes.push("5");
    }
    if attr & ATTR_INVERT != 0 {
        codes.push("7");
    }

    if codes.is_empty() {
        String::new()
    } else {
        format!("\x1b[{}m", codes.join(";"))
    }
}

impl Drop for MainframeSession {
    fn drop(&mut self) {
        unsafe {
            (self.api.session_free)(self.session_ptr);
        }
    }
}

/// Tauri Application state containing our active session and the API table.
#[derive(Clone)]
pub struct AppSession {
    /// Serializes every lib3270 FFI call — the native library is not thread-safe.
    pub ffi_lock: Arc<Mutex<()>>,
    pub session: Arc<Mutex<Option<MainframeSession>>>,
    pub api: Arc<Lib3270Api>,
    pub host: Arc<Mutex<String>>,
    pub user: Arc<Mutex<String>>,
    pub password: Arc<Mutex<String>>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ScreenFrame {
    pub text: Vec<String>,
    pub ansi: Vec<String>,
    pub rows: i32,
    pub cols: i32,
}

fn require_connected_session<'a>(
    lock: &'a std::sync::MutexGuard<'_, Option<MainframeSession>>,
) -> Result<&'a MainframeSession, String> {
    let session = lock
        .as_ref()
        .ok_or_else(|| "Not connected to mainframe terminal".to_string())?;
    if !session.is_connected() {
        return Err("Mainframe terminal is not connected".to_string());
    }
    Ok(session)
}

/// Build a JSON screen payload from a connected FFI session.
fn ffi_screen_payload(session: &MainframeSession) -> Result<serde_json::Value, String> {
    if !session.is_connected() {
        return Err("Mainframe terminal is not connected".to_string());
    }
    let (text_lines, ansi_lines) = session.read_screen_with_ansi();
    let (rows, cols) = session.get_screen_size();
    let rows = rows.max(24) as usize;
    let cols = cols.max(80) as usize;

    // Cursor: lib3270 returns a flat address; convert to 1-based row/col
    let cursor_addr = session.get_cursor_address().max(0) as usize;
    let cursor_row = (cursor_addr / cols + 1) as u32;
    let cursor_col = (cursor_addr % cols + 1) as u32;

    let keyboard_locked = !session.is_unlocked();

    Ok(serde_json::json!({
        "text": text_lines,
        "ansi": ansi_lines,
        "cursor_row": cursor_row,
        "cursor_col": cursor_col,
        "keyboard_locked": keyboard_locked,
        "can_accept_input": !keyboard_locked,
        "size": [rows, cols],
    }))
}

/// Dispatch a `/terminal/<action>` API call against the FFI AppSession.
/// This replaces the old s3270-backed `handle_terminal_route` for the Tauri desktop.
pub fn dispatch_terminal(
    app_session: &AppSession,
    action: &str,
    body: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    use serde_json::json;

    // lib3270 must never be called concurrently from different OS threads.
    let _ffi_guard = app_session.ffi_lock.lock().unwrap();

    match action {
        "status" => {
            let lock = app_session.session.lock().unwrap();
            let host = app_session.host.lock().unwrap().clone();
            let user = app_session.user.lock().unwrap().clone();
            if let Some(session) = lock.as_ref() {
                Ok(json!({
                    "connected": session.is_connected(),
                    "session_name": "A",
                    "host": host,
                    "port": 3270,
                    "user": user,
                    "backend": "lib3270-ffi",
                }))
            } else {
                Ok(json!({
                    "connected": false,
                    "session_name": "A",
                    "host": host,
                    "port": 3270,
                    "user": user,
                    "backend": "lib3270-ffi",
                }))
            }
        }

        "connect" => {
            #[derive(serde::Deserialize)]
            #[allow(dead_code)]
            struct ConnectReq {
                host: String,
                port: u16,
                user: String,
                password: Option<String>,
                ftp_port: Option<u16>,
            }
            let req: ConnectReq = serde_json::from_value(body.ok_or("Invalid connection payload")?)
                .map_err(|_| "Invalid connection payload".to_string())?;

            // Store host/user/password for later status queries and logon
            *app_session.host.lock().unwrap() = req.host.clone();
            *app_session.user.lock().unwrap() = req.user.clone();
            if let Some(ref pw) = req.password {
                *app_session.password.lock().unwrap() = pw.clone();
            }

            let url = format!("tn3270://{}:{}", req.host, req.port);

            // Disconnect any existing session
            {
                let mut lock = app_session.session.lock().unwrap();
                if let Some(existing) = lock.as_ref() {
                    existing.disconnect();
                }
                *lock = None;
            }

            // Create session, set URL and trigger non-blocking reconnect
            let session =
                MainframeSession::new(app_session.api.clone()).map_err(|e| e.to_string())?;
            session
                .set_url(&url)
                .map_err(|e| format!("set_url failed: {e}"))?;
            session
                .reconnect(0)
                .map_err(|e| format!("reconnect failed: {e}"))?;

            // Pump events briefly so the TCP handshake can start
            for _ in 0..20 {
                session.main_iterate(false);
                std::thread::sleep(std::time::Duration::from_millis(50));
                if session.is_connected() {
                    break;
                }
            }

            // Store session — frontend polls screen via /terminal/screen
            {
                let mut lock = app_session.session.lock().unwrap();
                *lock = Some(session);
            }

            let connected = app_session
                .session
                .lock()
                .unwrap()
                .as_ref()
                .map(|s| s.is_connected())
                .unwrap_or(false);

            Ok(json!({
                "status": if connected { "connected" } else { "disconnected" },
                "connected": connected,
                "backend": "lib3270-ffi"
            }))
        }

        "disconnect" => {
            let mut lock = app_session.session.lock().unwrap();
            if let Some(session) = lock.as_ref() {
                session.disconnect();
            }
            *lock = None;
            Ok(json!({ "status": "disconnected" }))
        }

        "logon" => {
            #[derive(serde::Deserialize)]
            struct LogonReq {
                user: Option<String>,
                password: Option<String>,
            }
            let req: LogonReq =
                serde_json::from_value(body.unwrap_or(json!({}))).unwrap_or(LogonReq {
                    user: None,
                    password: None,
                });

            let user = req
                .user
                .unwrap_or_else(|| app_session.user.lock().unwrap().clone());
            let password = req
                .password
                .filter(|p| !p.is_empty())
                .unwrap_or_else(|| app_session.password.lock().unwrap().clone());

            if password.is_empty() {
                return Err("TSO logon requires a password".to_string());
            }

            // Verify connected before starting
            {
                let lock = app_session.session.lock().unwrap();
                require_connected_session(&lock)?;
            }

            let mut reconnect_attempted = false;
            let mut password_attempts = 0u8;

            // Run automated TSO logon — acquire/release lock on each iteration
            for _ in 0..40usize {
                std::thread::sleep(std::time::Duration::from_millis(300));

                let lock = app_session.session.lock().unwrap();
                let session = match lock.as_ref() {
                    Some(s) if s.is_connected() => s,
                    Some(_) => return Err("Mainframe terminal is not connected".to_string()),
                    None => return Err("Session lost during logon".to_string()),
                };

                session.main_iterate(false);

                if !session.is_unlocked() {
                    drop(lock);
                    continue;
                }

                let screen = session.read_screen_matrix();
                let upper = screen.to_uppercase();

                if logon_is_ready(&screen) {
                    if upper.contains("SESSION ESTABLISHED")
                        && !screen.contains("***")
                        && !upper.contains("READY")
                    {
                        session.send_enter();
                        drop(lock);
                        continue;
                    }
                    eprintln!("[logon] TSO ready");
                    return ffi_screen_payload(session);
                }

                if upper.contains("IKTXLOG") || upper.contains("IF LOOPING") {
                    session.send_pf_key(3);
                    drop(lock);
                    continue;
                }

                if upper.contains("INVALID KEYWORD") || upper.contains("IKJ56703A") {
                    drop(lock);
                    return Err(format!(
                        "TSO rejected LOGON command for {user}. Close other sessions and retry.\n{screen}"
                    ));
                }

                if logon_password_rejected(&screen) {
                    password_attempts += 1;
                    if password_attempts >= 3 {
                        drop(lock);
                        return Err(format!(
                            "TSO rejected password for {user} after {password_attempts} attempts.\n{screen}"
                        ));
                    }
                    if logon_needs_password(&screen) {
                        if upper.contains("CURRENT PASSWORD")
                            || upper.contains("REENTER")
                            || !screen_has_command_field(&screen)
                        {
                            session.type_at_cursor(&password);
                        } else {
                            session.type_in_command_field(&password);
                        }
                        session.send_enter();
                    }
                    drop(lock);
                    continue;
                }

                if logon_needs_password(&screen) {
                    password_attempts += 1;
                    if password_attempts > 3 {
                        drop(lock);
                        return Err(format!(
                            "TSO password prompt did not complete for {user}.\n{screen}"
                        ));
                    }
                    if upper.contains("CURRENT PASSWORD")
                        || upper.contains("REENTER")
                        || !screen_has_command_field(&screen)
                    {
                        session.type_at_cursor(&password);
                    } else {
                        session.type_in_command_field(&password);
                    }
                    session.send_enter();
                    drop(lock);
                    continue;
                }

                if logon_user_in_use(&screen) && !reconnect_attempted {
                    reconnect_attempted = true;
                    password_attempts = 0;
                    session.type_in_command_field(&format!("LOGON {user} RECONNECT"));
                    session.send_enter();
                    drop(lock);
                    continue;
                }

                if logon_is_logon_panel(&screen) && !logon_user_in_use(&screen) {
                    session.type_in_command_field(&user);
                    session.send_enter();
                    drop(lock);
                    continue;
                }

                if logon_is_boot_banner(&screen) {
                    session.send_enter();
                    drop(lock);
                    continue;
                }

                if logon_is_logon_command_screen(&screen) && !logon_user_in_use(&screen) {
                    session.type_in_command_field(&user);
                    session.send_enter();
                    drop(lock);
                    continue;
                }

                if upper.contains("IKT00405I") {
                    session.send_enter();
                    drop(lock);
                    continue;
                }

                drop(lock);
            }

            // Return whatever screen we have
            let lock = app_session.session.lock().unwrap();
            let session = require_connected_session(&lock)?;
            let screen = session.read_screen_matrix();
            if logon_is_ready(&screen) {
                return ffi_screen_payload(session);
            }
            Err(format!(
                "TSO logon did not reach READY (user={user}). Screen:\n{screen}"
            ))
        }

        "screen" => {
            let mut lock = app_session.session.lock().unwrap();
            let session = lock.as_mut().ok_or("Not connected to mainframe terminal")?;
            if !session.is_connected() {
                return Err("Mainframe terminal is not connected".to_string());
            }
            session.main_iterate(false);
            ffi_screen_payload(session)
        }

        "input" => {
            #[derive(serde::Deserialize)]
            struct InputReq {
                text: String,
            }
            let req: InputReq = serde_json::from_value(body.ok_or("Invalid input payload")?)
                .map_err(|_| "Invalid input payload".to_string())?;

            let lock = app_session.session.lock().unwrap();
            let session = require_connected_session(&lock)?;

            let text = req.text.as_str();

            // Handle special tokens
            if let Some(content) = text.strip_prefix("[eraseeof]") {
                session.erase_eof();
                if !content.is_empty() {
                    session.send_string(content);
                }
            } else {
                match text {
                    "\x08" => {
                        session.cursor_left();
                    } // backspace — move cursor
                    "\t" => {
                        session.next_field();
                    }
                    "[BACKTAB]" => {
                        session.previous_field();
                    }
                    "[LEFT]" => {
                        session.cursor_left();
                    }
                    "[RIGHT]" => {
                        session.cursor_right();
                    }
                    "[UP]" => {
                        session.cursor_up();
                    }
                    "[DOWN]" => {
                        session.cursor_down();
                    }
                    _ => {
                        session.send_string(text);
                    }
                }
            }

            session.main_iterate(false);
            ffi_screen_payload(session)
        }

        "cursor" => {
            #[derive(serde::Deserialize)]
            struct CursorReq {
                row: i32,
                col: i32,
            }
            let req: CursorReq = serde_json::from_value(body.ok_or("Invalid cursor payload")?)
                .map_err(|_| "Invalid cursor payload".to_string())?;

            let lock = app_session.session.lock().unwrap();
            let session = require_connected_session(&lock)?;
            // lib3270 uses 0-based coordinates internally; frontend sends 1-based
            session.set_cursor_position(req.row - 1, req.col - 1);
            session.main_iterate(false);
            ffi_screen_payload(session)
        }

        "aid" | "send" => {
            #[derive(serde::Deserialize)]
            struct AidReq {
                text: String,
            }
            let req: AidReq = serde_json::from_value(body.ok_or("Invalid AID payload")?)
                .map_err(|_| "Invalid AID payload".to_string())?;

            let lock = app_session.session.lock().unwrap();
            let session = require_connected_session(&lock)?;

            let text = req.text.trim();
            // Parse the aid token
            let upper = text.to_uppercase();
            if upper == "[ENTER]" || upper == "ENTER" {
                session.send_enter();
            } else if let Some(n) = parse_pf_token(&upper) {
                session.send_pf_key(n);
            } else if upper.starts_with("[PA") {
                // PA1, PA2, PA3
                let n: i32 = upper
                    .trim_start_matches("[PA")
                    .trim_end_matches(']')
                    .parse()
                    .unwrap_or(1);
                session.send_pa_key(n);
            } else if upper == "[CLEAR]" {
                session.clear();
            } else {
                session.send_string(text);
            }

            // Poll until host responds (boot banner / logon transitions can take a moment)
            for _ in 0..80 {
                session.main_iterate(false);
                if session.is_unlocked() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            session.wait_for_ready(5);
            for _ in 0..10 {
                session.main_iterate(false);
                std::thread::sleep(std::time::Duration::from_millis(50));
            }

            ffi_screen_payload(session)
        }

        "send-fields" => {
            #[derive(serde::Deserialize)]
            struct FieldReq {
                row: usize,
                col: usize,
                value: String,
            }
            #[derive(serde::Deserialize)]
            struct SendFieldsReq {
                fields: Vec<FieldReq>,
                aid: Option<String>,
                cursor_row: Option<i32>,
                cursor_col: Option<i32>,
            }
            let req: SendFieldsReq =
                serde_json::from_value(body.ok_or("Invalid send-fields payload")?)
                    .map_err(|_| "Invalid send-fields payload".to_string())?;

            let lock = app_session.session.lock().unwrap();
            let session = require_connected_session(&lock)?;

            // Place cursor at first field and type value
            for field in &req.fields {
                session.set_cursor_position((field.row as i32) - 1, (field.col as i32) - 1);
                session.erase_eof();
                session.send_string(&field.value);
            }

            // Move cursor if specified
            if let (Some(r), Some(c)) = (req.cursor_row, req.cursor_col) {
                session.set_cursor_position(r - 1, c - 1);
            }

            // Send AID
            let aid = req.aid.unwrap_or_else(|| "[enter]".to_string());
            let aid_upper = aid.to_uppercase();
            if aid_upper.contains("ENTER") || aid_upper == "[ENTER]" {
                session.send_enter();
            } else if let Some(n) = parse_pf_token(&aid_upper) {
                session.send_pf_key(n);
            } else {
                session.send_enter();
            }

            for _ in 0..5 {
                session.main_iterate(false);
                std::thread::sleep(std::time::Duration::from_millis(50));
            }

            ffi_screen_payload(session)
        }

        action if action.starts_with("debug") => Ok(json!({
            "status": "ok",
            "backend": "lib3270-ffi",
            "message": "Debug overlay uses lib3270 FFI — use the Ctrl+Shift+D overlay in the terminal."
        })),

        _ => Err(format!("Unknown terminal action: {action}")),
    }
}

fn parse_pf_token(upper: &str) -> Option<i32> {
    // Matches [PF1], [PF12], PF3, etc.
    let s = upper.trim_start_matches('[').trim_end_matches(']');
    if let Some(rest) = s.strip_prefix("PF") {
        rest.parse().ok()
    } else {
        None
    }
}

pub mod commands {
    use super::*;

    /// Connects to a mainframe host.
    #[tauri::command]
    pub fn connect_mainframe(state: State<'_, AppSession>, host: String) -> Result<String, String> {
        let _ffi_guard = state.ffi_lock.lock().unwrap();
        let mut lock = state.session.lock().unwrap();
        if lock.is_some() {
            lock.as_ref().unwrap().disconnect();
        }

        let session = MainframeSession::new(state.api.clone()).map_err(|e| e.to_string())?;
        session.connect(&host)?;
        *lock = Some(session);

        Ok("Connected successfully".to_string())
    }

    /// Command to process incoming keyboard actions from the xterm.js frontend.
    #[tauri::command]
    pub fn handle_xterm_key(state: State<'_, AppSession>, data: String) -> Result<(), String> {
        let _ffi_guard = state.ffi_lock.lock().unwrap();
        let lock = state.session.lock().unwrap();
        let session = require_connected_session(&lock)?;

        match data.as_str() {
            "\r" | "\n" => {
                session.send_enter();
            }
            "\u{001b}OP" => session.send_pf_key(1),    // PF1
            "\u{001b}OQ" => session.send_pf_key(2),    // PF2
            "\u{001b}OR" => session.send_pf_key(3),    // PF3
            "\u{001b}OS" => session.send_pf_key(4),    // PF4
            "\u{001b}[15~" => session.send_pf_key(5),  // PF5
            "\u{001b}[17~" => session.send_pf_key(6),  // PF6
            "\u{001b}[18~" => session.send_pf_key(7),  // PF7
            "\u{001b}[19~" => session.send_pf_key(8),  // PF8
            "\u{001b}[20~" => session.send_pf_key(9),  // PF9
            "\u{001b}[21~" => session.send_pf_key(10), // PF10
            "\u{001b}[23~" => session.send_pf_key(11), // PF11
            "\u{001b}[24~" => session.send_pf_key(12), // PF12
            // Match standard text characters or words
            text => {
                if text.len() == 1 && !text.chars().next().unwrap().is_control() {
                    session.send_string(text);
                }
            }
        }

        Ok(())
    }
}

/// Screen polling is handled by the frontend via `/terminal/screen`.
/// lib3270 is not thread-safe, so we must not call FFI from a background thread.
pub fn start_screen_polling_loop(_app_handle: tauri::AppHandle) {
    // Intentionally no-op — see comment above.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(target_os = "windows")]
    fn test_load_and_init() {
        // Load the API dynamically from extracted bytes
        let api = Lib3270Api::load().expect("Failed to load DLL");
        let api_arc = Arc::new(api);

        // Try creating a new session
        let session = MainframeSession::new(api_arc).expect("Failed to create session");

        // Get screen size (unconnected session might return 24x80 default, check what it is)
        let (rows, cols) = session.get_screen_size();
        println!("Screen size: {}x{}", rows, cols);

        // Check if initially connected (should be false)
        assert!(!session.is_connected());
    }

    fn require_live() -> bool {
        std::env::var("RELIQ_LIVE_3270").ok().as_deref() == Some("1")
    }

    #[test]
    fn test_connect_live() {
        if !require_live() {
            return;
        }
        // Force Winsock initialization in this test process.
        let _ = std::net::TcpStream::connect("127.0.0.1:3270");

        let api = Lib3270Api::load().expect("Failed to load DLL");
        let api_arc = Arc::new(api);
        let session = MainframeSession::new(api_arc).expect("Failed to create session");

        println!("Setting URL to tn3270://127.0.0.1:3270...");
        session
            .set_url("tn3270://127.0.0.1:3270")
            .expect("set_url failed");

        println!("Starting reconnection (non-blocking)...");
        session.reconnect(0).expect("reconnect failed");

        // Pump events and observe state transitions
        let mut connected = false;
        for i in 0..60 {
            session.main_iterate(false);
            let iconn = session.is_connected();
            if iconn {
                println!("Connected on iteration {}!", i);
                connected = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        assert!(connected, "Failed to connect to mainframe!");

        // Wait for screen to be ready
        session.wait_for_ready(5);
        for _ in 0..10 {
            session.main_iterate(false);
            std::thread::sleep(std::time::Duration::from_millis(50));
        }

        let matrix = session.read_screen_matrix();
        println!("Initial screen:\n{}", matrix);
        assert!(
            matrix.to_uppercase().contains("TUR(N)KEY") || matrix.to_uppercase().contains("LOGON"),
            "Boot screen not loaded"
        );

        println!("Typing HERC01...");
        session.send_string("HERC01");
        session.send_enter();

        // Pump events
        for _ in 0..20 {
            session.main_iterate(false);
            std::thread::sleep(std::time::Duration::from_millis(50));
        }

        let matrix2 = session.read_screen_matrix();
        println!("Screen after user ID:\n{}", matrix2);

        // If it asks for password, type it
        if matrix2.to_uppercase().contains("PASSWORD") {
            println!("Typing password...");
            session.send_string("CUL8TR");
            session.send_enter();

            for _ in 0..30 {
                session.main_iterate(false);
                std::thread::sleep(std::time::Duration::from_millis(50));
            }

            let matrix3 = session.read_screen_matrix();
            println!("Screen after password:\n{}", matrix3);

            // Sometimes TK4/TK5 prints a screen with "***" at the bottom where you need to hit Enter to clear.
            if matrix3.contains("***") {
                println!("Clearing screen with Enter...");
                session.send_enter();
                for _ in 0..20 {
                    session.main_iterate(false);
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                let matrix4 = session.read_screen_matrix();
                println!("Final screen after clear:\n{}", matrix4);
            }
        }
    }
}
