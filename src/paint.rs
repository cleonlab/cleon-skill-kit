//! Tiny color helpers that respect TTY detection and the `NO_COLOR` env var.
//!
//! These wrap the owo-colors `supports-colors` integration in functions that
//! return owned `String` values, so call sites stay readable and avoid the
//! borrow-checker dance of `if_supports_color` returning a borrowed display
//! wrapper.

use std::io::IsTerminal;

/// Which output stream the colored value will be written to.
#[derive(Debug, Clone, Copy)]
pub enum On {
    Stdout,
    Stderr,
}

fn supported(on: On) -> bool {
    if std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    match on {
        On::Stdout => std::io::stdout().is_terminal(),
        On::Stderr => std::io::stderr().is_terminal(),
    }
}

pub fn bold(s: impl std::fmt::Display, on: On) -> String {
    if supported(on) {
        format!("\x1b[1m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn dim(s: impl std::fmt::Display, on: On) -> String {
    if supported(on) {
        format!("\x1b[2m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn green_bold(s: impl std::fmt::Display, on: On) -> String {
    if supported(on) {
        format!("\x1b[1;32m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn red_bold(s: impl std::fmt::Display, on: On) -> String {
    if supported(on) {
        format!("\x1b[1;31m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}

pub fn red(s: impl std::fmt::Display, on: On) -> String {
    if supported(on) {
        format!("\x1b[31m{s}\x1b[0m")
    } else {
        s.to_string()
    }
}
