//! For the other lines of a systemd unit, which do not have the same rules as `ExecStart=`.

use std::{ffi::OsStr, fmt::Write};

use crate::{Error, utf8};

/// A path or a text for a setting that has only one, such as `WorkingDirectory=` or `Description=`.
///
/// They have no quotes: with them, `WorkingDirectory="/home/ana/My Apps"` is not a path. Only `%` is special.
///
/// It is not for the settings that have a list, such as `ReadWritePaths=`. For `EnvironmentFile=`, there is
/// [`environment_file`].
///
/// ```
/// let folder = cmdline::systemd::value("/home/ana/My 100% Apps")?;
/// assert_eq!(folder, "/home/ana/My 100%% Apps");
/// # Ok::<_, cmdline::Error>(())
/// ```
///
/// # Errors
///
/// If it is not UTF-8, or if it has a character that cannot be there: a new line, a carriage return, a NUL, a space at the
/// start or the end, or a backslash at the end.
pub fn value(text: impl AsRef<OsStr>) -> Result<String, Error> {
    let text = utf8(text.as_ref())?;
    // For systemd, a carriage return also ends the line.
    if let Some(end) = text.chars().find(|c| matches!(c, '\n' | '\r' | '\0')) {
        return Err(Error::Character(end));
    }
    let edges = [text.chars().next(), text.chars().next_back()];
    if let Some(space) = edges
        .into_iter()
        .flatten()
        .find(|c| matches!(c, ' ' | '\t'))
    {
        return Err(Error::Character(space));
    }
    // It would join this line and the next one.
    if text.ends_with('\\') {
        return Err(Error::Character('\\'));
    }
    Ok(text.replace('%', "%%"))
}

/// A path for `EnvironmentFile=`, where `*`, `?` and `[` are a pattern.
///
/// With [`value`], systemd would not find `/srv/[prod]/env`, and for `/srv/a*b/env` it could read the file of another folder.
///
/// ```
/// let file = cmdline::systemd::environment_file("/srv/[prod]/env")?;
/// assert_eq!(file, r"/srv/\[prod]/env");
/// # Ok::<_, cmdline::Error>(())
/// ```
///
/// # Errors
///
/// The same ones as [`value`].
pub fn environment_file(path: impl AsRef<OsStr>) -> Result<String, Error> {
    let path = value(path)?;
    let mut pattern = String::with_capacity(path.len() + 2);
    for c in path.chars() {
        if matches!(c, '*' | '?' | '[' | '\\') {
            pattern.push('\\');
        }
        pattern.push(c);
    }
    Ok(pattern)
}

/// A variable for `Environment=`. For more than one, put a space between them, or use more lines.
///
/// Here `$` is not special, and in `ExecStart=` it is.
///
/// ```
/// let color = cmdline::systemd::environment("PROMPT", "$ 100%")?;
/// assert_eq!(color, r#""PROMPT=$ 100%%""#);
/// # Ok::<_, cmdline::Error>(())
/// ```
///
/// # Errors
///
/// If the name is not one, or if the value has a NUL or is not UTF-8.
pub fn environment(name: &str, value: impl AsRef<OsStr>) -> Result<String, Error> {
    let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
    if name.is_empty()
        || name.starts_with(|c: char| c.is_ascii_digit())
        || !name.chars().all(is_name)
    {
        return Err(Error::Name);
    }
    let value = utf8(value.as_ref())?;
    item(format!("{name}={value}").as_bytes(), "$")
}

pub(crate) fn program(path: &OsStr) -> Result<String, Error> {
    let bytes = path.as_encoded_bytes();
    let is_name = !bytes.contains(&b'/');
    let has = |bad: &[u8]| bytes.iter().any(|byte| bad.contains(byte));
    if !is_name && bytes[0] != b'/'
        || is_name && b"@-:+!|;".contains(&bytes[0])
        || has(b"\"'\\")
        || bytes.iter().any(u8::is_ascii_control)
    {
        return Err(Error::Program);
    }
    let path = item(bytes, "$")?;
    // The path is not changed, but the name that the program receives is, as all the arguments.
    if has(b"$") {
        return Ok(format!("@{path} {}", item(bytes, "$$")?));
    }
    Ok(path)
}

pub(crate) fn argument(argument: &OsStr) -> Result<String, Error> {
    let bytes = argument.as_encoded_bytes();
    if bytes == b";" {
        return Ok(r"\;".into());
    }
    item(bytes, "$$")
}

/// One item, by the rules of "Quoting" in `systemd.syntax(7)`, with the text for `$`.
fn item(bytes: &[u8], dollar: &str) -> Result<String, Error> {
    let mut item = String::with_capacity(bytes.len() + 2);
    for chunk in bytes.utf8_chunks() {
        for c in chunk.valid().chars() {
            match c {
                '\0' => return Err(Error::Character('\0')),
                '%' => item.push_str("%%"),
                '$' => item.push_str(dollar),
                '"' => item.push_str("\\\""),
                '\\' => item.push_str("\\\\"),
                '\n' => item.push_str("\\n"),
                '\t' => item.push_str("\\t"),
                c if c.is_ascii_control() => hexadecimal(&mut item, c as u8),
                c => item.push(c),
            }
        }
        for &byte in chunk.invalid() {
            hexadecimal(&mut item, byte);
        }
    }
    let is_plain =
        |byte: &u8| byte.is_ascii_graphic() && !b"\"'\\".contains(byte) || !byte.is_ascii();
    if bytes.is_empty() || !bytes.iter().all(is_plain) || std::str::from_utf8(bytes).is_err() {
        return Ok(format!("\"{item}\""));
    }
    Ok(item)
}

fn hexadecimal(item: &mut String, byte: u8) {
    write!(item, "\\x{byte:02x}").expect("a String is always written");
}
