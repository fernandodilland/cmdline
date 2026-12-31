//! For `Exec=` in a `.desktop` file.

use std::ffi::OsStr;

use crate::{Error, utf8};

/// It is not a path from the root nor a name, or it has something that is not started.
pub(crate) fn program(path: &OsStr) -> Result<String, Error> {
    let path = utf8(path)?;
    if path.contains('/') && !path.starts_with('/') || path.contains(['=', '%']) {
        return Err(Error::Program);
    }
    item(path)
}

pub(crate) fn argument(argument: &OsStr) -> Result<String, Error> {
    item(utf8(argument)?)
}

/// Two rules, one over the other: the one of the quotes, and then the one of any text of the file.
fn item(text: &str) -> Result<String, Error> {
    const RESERVED: &[char] = &[
        ' ', '\t', '\n', '\r', '"', '\'', '\\', '>', '<', '~', '|', '&', ';', '$', '*', '?', '#',
        '(', ')', '`',
    ];
    let mut item = String::with_capacity(text.len() + 2);
    for c in text.chars() {
        match c {
            // Each backslash of the first rule is two for the second one.
            '\\' => item.push_str(r"\\\\"),
            '"' | '`' | '$' => item.extend(['\\', '\\', c]),
            '\n' => item.push_str(r"\n"),
            '\t' => item.push_str(r"\t"),
            '\r' => item.push_str(r"\r"),
            '%' => item.push_str("%%"),
            c if c.is_ascii_control() => return Err(Error::Character(c)),
            c => item.push(c),
        }
    }
    if text.is_empty() || text.contains(RESERVED) {
        return Ok(format!("\"{item}\""));
    }
    Ok(item)
}
