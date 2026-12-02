// Copyright © 2026 DevAM. All rights reserved. Licensed under MIT license. See license in the repository root for license information.

//! Shared console initialization for the example programs of `network-inspector-values`.

/// Switches the Windows console to UTF-8 for output and input once at process start; a console that cannot switch, or a
/// redirected stdin or stdout, keeps running unchanged.
#[cfg(windows)]
#[expect(unsafe_code, reason = "Windows console UTF-8 code-page FFI call. Scope: this fn.")]
pub(crate) fn set_console_utf8() {
    #[link(name = "kernel32")]
    // Edition 2024 requires `unsafe extern`.
    unsafe extern "system" {
        /// Sets the output code page of the console of this process; returns 0 on failure.
        fn SetConsoleOutputCP(code_page: u32) -> i32;
        /// Sets the input code page of the console of this process; returns 0 on failure.
        fn SetConsoleCP(code_page: u32) -> i32;
    }

    /// The Windows code page identifier of UTF-8.
    const CP_UTF8: u32 = 65001;
    // SAFETY: kernel32 APIs taking a u32 code page; no pointers or lifetimes.
    // The return value is ignored so a console that cannot switch does not abort.
    unsafe {
        let _ = SetConsoleOutputCP(CP_UTF8);
        let _ = SetConsoleCP(CP_UTF8);
    }
}

/// Does nothing: outside Windows the console takes UTF-8 bytes as they are.
#[cfg(not(windows))]
pub(crate) fn set_console_utf8() {}
