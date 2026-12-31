//! Writes a command into a file that another program reads to start it: a systemd unit, a `.desktop` file, a crontab or a
//! shell script.
//!
//! Each file has its own quotes, and they are not the ones of a shell. In systemd, `%h` is the home folder and `$` is a
//! variable. In a crontab, `%` ends the command. In a `.desktop`, a backslash is written four times.
//!
//! ```
//! use cmdline::Command;
//!
//! let command = Command::new("/home/ana/My Apps/tick").arg("--fmt=%H:%M").arg("$5");
//!
//! assert_eq!(command.systemd()?, r#""/home/ana/My Apps/tick" --fmt=%%H:%%M $$5"#);
//! assert_eq!(command.desktop()?, r#""/home/ana/My Apps/tick" --fmt=%%H:%%M "\\$5""#);
//! assert_eq!(command.crontab()?, r"'/home/ana/My Apps/tick' --fmt=\%H:\%M '$5'");
//! assert_eq!(command.shell()?, "'/home/ana/My Apps/tick' --fmt=%H:%M '$5'");
//! # Ok::<_, cmdline::Error>(())
//! ```
//!
//! There are quotes only where they are needed. A text that cannot be written is an [`Error`], and never a line that starts
//! another thing.

mod desktop;
mod error;
mod shell;
pub mod systemd;

use std::ffi::{OsStr, OsString};

pub use error::Error;
use shell::Shell;

/// The most that a command of a crontab can have.
const LONGEST: usize = 998;

/// A program and its arguments, as they are, without quotes.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[must_use]
pub struct Command {
    program: OsString,
    arguments: Vec<Argument>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Argument {
    Text(OsString),
    Raw(&'static str),
}

impl Command {
    /// The complete path of a program, or only its name if it is in a folder of the system.
    pub fn new(program: impl AsRef<OsStr>) -> Self {
        Self {
            program: program.as_ref().into(),
            arguments: Vec::new(),
        }
    }

    /// Adds an argument, which the program receives as it is here.
    pub fn arg(mut self, argument: impl AsRef<OsStr>) -> Self {
        self.arguments
            .push(Argument::Text(argument.as_ref().into()));
        self
    }

    /// Adds some arguments.
    pub fn args(self, arguments: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Self {
        arguments.into_iter().fold(self, Self::arg)
    }

    /// Adds a text without quotes nor escapes, for something that the file changes: `%u` in a `.desktop`, `%i` or `$MAINPID`
    /// in systemd.
    ///
    /// It is `'static` because it is for what you write in your program, and not for a text that comes from somewhere else.
    ///
    /// ```
    /// use cmdline::Command;
    ///
    /// let viewer = Command::new("/opt/My Viewer/view").arg("--at=50%").raw_arg("%u");
    /// assert_eq!(viewer.desktop()?, r#""/opt/My Viewer/view" --at=50%% %u"#);
    /// # Ok::<_, cmdline::Error>(())
    /// ```
    pub fn raw_arg(mut self, text: &'static str) -> Self {
        self.arguments.push(Argument::Raw(text));
        self
    }

    /// For `ExecStart=` and the others that start with `Exec` in a systemd unit.
    ///
    /// For the other lines of the unit, use the functions of [`systemd`].
    ///
    /// # Errors
    ///
    /// If an argument has a NUL, or if systemd cannot start [the program](Error::Program).
    pub fn systemd(&self) -> Result<String, Error> {
        self.line(systemd::program, systemd::argument)
    }

    /// For `Exec=` in a `.desktop` file, of a menu or of the programs that start with the desktop.
    ///
    /// # Errors
    ///
    /// If there is a control character that is not a tab or a new line, if it is not UTF-8, or if it cannot start
    /// [the program](Error::Program).
    pub fn desktop(&self) -> Result<String, Error> {
        self.line(desktop::program, desktop::argument)
    }

    /// For a line of a crontab, after the time.
    ///
    /// It is for the shell that cron uses if you do not change it, `sh`. In the cron of `BusyBox`, a `#` starts a comment in any
    /// place, so there use a script.
    ///
    /// # Errors
    ///
    /// If there is a new line or a NUL, if it is not UTF-8, or if it has more than 998 bytes.
    pub fn crontab(&self) -> Result<String, Error> {
        let cron = Shell { is_cron: true };
        let line = self.line(|path| cron.program(path), |text| cron.argument(text))?;
        if line.len() > LONGEST {
            return Err(Error::TooLong);
        }
        Ok(line)
    }

    /// For a script of `sh`, or to show it to a person who will copy it to a terminal.
    ///
    /// # Errors
    ///
    /// If there is a NUL, or if it is not UTF-8.
    pub fn shell(&self) -> Result<String, Error> {
        let shell = Shell { is_cron: false };
        self.line(|path| shell.program(path), |text| shell.argument(text))
    }

    fn line(
        &self,
        program: impl Fn(&OsStr) -> Result<String, Error>,
        argument: impl Fn(&OsStr) -> Result<String, Error>,
    ) -> Result<String, Error> {
        let path = self.program.as_encoded_bytes();
        if path.is_empty() || path.ends_with(b"/") {
            return Err(Error::Program);
        }
        let mut line = program(&self.program)?;
        for next in &self.arguments {
            line.push(' ');
            match next {
                Argument::Text(text) => line += &argument(text)?,
                Argument::Raw(text) => line += text,
            }
        }
        Ok(line)
    }
}

fn utf8(text: &OsStr) -> Result<&str, Error> {
    text.to_str().ok_or(Error::NotUtf8)
}
