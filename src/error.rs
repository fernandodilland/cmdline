use std::fmt;

/// Why a text cannot be written. It is always this, and never a line that says another thing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// This file cannot start this program, because of its name or its path.
    ///
    /// - In all of them, if it is empty or it is a folder (it ends with `/`).
    /// - In systemd and in a `.desktop`, if it has a `/` and it is not from the root.
    /// - In systemd, if it has quotes, a backslash or a control character, or if it is only a name and starts with one of
    ///   `@-:+!|;`.
    /// - In a `.desktop`, if it has a `=`, which the specification does not allow, or a `%`, which `GLib` does not find.
    ///
    /// `/usr/bin/env` can start almost all of them, because an argument can have anything:
    /// `Command::new("/usr/bin/env").arg(program)`. It cannot if there is a `=`.
    Program,
    /// This file has no way to write this character here: a NUL, a new line in a crontab, a control character in a `.desktop`,
    /// or a space at the end of a [`systemd::value`](crate::systemd::value).
    Character(char),
    /// It is not UTF-8. Only [`Command::systemd`](crate::Command::systemd) can write other bytes.
    NotUtf8,
    /// It has more than 998 bytes, which the cron of Debian does not take.
    TooLong,
    /// It is not the name of a variable: letters, digits and `_`, and not a digit at the start.
    Name,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Program => f.write_str("this file cannot start a program with this path"),
            Self::Character(found) => write!(f, "this file cannot have {found:?} there"),
            Self::NotUtf8 => f.write_str("it is not UTF-8"),
            Self::TooLong => {
                f.write_str("it has more than 998 bytes, which is too long for a crontab")
            }
            Self::Name => f.write_str("it is not the name of a variable"),
        }
    }
}

impl std::error::Error for Error {}
