#![allow(dead_code)]

#[cfg(windows)]
macro_rules! newline {
    () => {
        "\r\n"
    };
}
#[cfg(not(windows))]
macro_rules! newline {
    () => {
        "\n"
    };
}

pub const NEWLINE: &str = newline!();
pub const DOUBLE_NEWLINE: &str = concat!(newline!(), newline!());
pub const TRIPLE_NEWLINE: &str = concat!(newline!(), newline!(), newline!());
