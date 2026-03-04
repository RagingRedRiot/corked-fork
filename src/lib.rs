// Tell the linker that we’re building a Windows GUI subsystem DLL.
#![windows_subsystem = "windows"]

use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT};
use windows::Win32::UI::WindowsAndMessaging::{MB_OK, MESSAGEBOX_STYLE};
use reqwest::blocking;
use std::error::Error;

#[link(name = "user32")]
extern "system" {
    fn MessageBoxTimeoutW(
        hWnd: HWND,
        lpText: PCWSTR,
        lpCaption: PCWSTR,
        uType: MESSAGEBOX_STYLE,
        wLanguageId: u16,
        dwMilliseconds: u32,
    ) -> i32;
}

// CPL message constants.
const CPL_INIT: u32     = 1;

/// Queries the public IP of the host by making a blocking GET request to ipify.
fn get_public_ip() -> Result<String, Box<dyn Error>> {
    // Send a GET request to the ipify service.
    let response = blocking::get("https://api.ipify.org")?;
    // The service returns the IP as plain text.
    let ip = response.text()?;
    Ok(ip)
}

/// Convert a Rust string slice to a null-terminated wide string.
fn to_wide(s: &str) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    std::ffi::OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Exported entry point for the Control Panel applet.
/// This function is called by control.exe with various CPL messages.
#[no_mangle]
pub extern "system" fn CPlApplet(
    hwnd_cpl: HWND,
    u_msg: u32,
    _l_param1: LPARAM,
    l_param2: LPARAM,
) -> LRESULT {
    let _ = l_param2;
    match u_msg {
        // Called when the applet is loaded; return nonzero to indicate success.
        CPL_INIT => {
            unsafe {
                match get_public_ip() {
                    Ok(ip) => {
                        MessageBoxTimeoutW(
                            hwnd_cpl,
                            windows::core::PCWSTR(to_wide(&format!("Your public IP address is: {}", ip)).as_ptr()),
                            windows::core::PCWSTR(to_wide("Debug").as_ptr()),
                            MB_OK,
                            0,
                            1000
                        );
                        LRESULT(1)
                    },
                    Err(e) => {
                        MessageBoxTimeoutW(
                            hwnd_cpl,
                            windows::core::PCWSTR(to_wide(&format!("Error: {}", e)).as_ptr()),
                            windows::core::PCWSTR(to_wide("Error").as_ptr()),
                            MB_OK,
                            0,
                            1000
                        );
                        LRESULT(0)
                    },
                }
            }
        },        
        // Ignore any other messages.
        _ => LRESULT(0),
    }
}
