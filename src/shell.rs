//! For a shell, and for a crontab, which gives its command to one.

use std::ffi::OsStr;

use crate::{Error, utf8};

/// The words that a shell does not take as the name of a program: the ones of POSIX, and the ones that Bash and others add.
const WORDS: &str = "case coproc do done elif else esac fi for function if in namespace select then time until while";

/// A program or an argument, for a shell or for the shell that a cron starts.
#[derive(Clone, Copy)]
pub(crate) struct Shell {
    pub(crate) is_cron: bool,
}

impl Shell {
    pub(crate) fn program(self, path: &OsStr) -> Result<String, Error> {
        let path = utf8(path)?;
        // Without quotes, a=b is a variable.
        self.item(
            path,
            path.contains('=') || WORDS.split(' ').any(|word| word == path),
        )
    }

    pub(crate) fn argument(self, argument: &OsStr) -> Result<String, Error> {
        self.item(utf8(argument)?, false)
    }

    /// Between single quotes, a shell does not change anything.
    ///
    /// But cron ends the command at the first `%`, also there, unless it is `\%`. Then some remove the backslash and others
    /// leave it for the shell, so it has to be out of the quotes. And not all of them read two backslashes that are together
    /// in the same way, so they are written apart.
    fn item(self, text: &str, has_quotes: bool) -> Result<String, Error> {
        let has_quotes = has_quotes || !is_plain(text);
        let mut item = String::with_capacity(text.len() + 2);
        let mut last = ' ';
        for c in text.chars() {
            match c {
                '\0' => return Err(Error::Character('\0')),
                '\n' if self.is_cron => return Err(Error::Character('\n')),
                '\'' => item.push_str(r"'\''"),
                '%' if self.is_cron && has_quotes => item.push_str(r"'\%'"),
                '%' if self.is_cron => item.push_str(r"\%"),
                '\\' if self.is_cron && last == '\\' => item.push_str(r"''\"),
                c => item.push(c),
            }
            last = c;
        }
        Ok(if has_quotes {
            format!("'{item}'")
        } else {
            item
        })
    }
}

/// If no shell changes it. At the start, `=` is something in Zsh.
fn is_plain(text: &str) -> bool {
    let is_plain = |c: char| c.is_ascii_alphanumeric() || "_-./:,+@%=".contains(c);
    !text.is_empty() && text.chars().all(is_plain) && !text.starts_with('=')
}
