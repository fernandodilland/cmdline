# cmdline

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/cmdline?style=social&logo=rust)](https://crates.io/crates/cmdline)
[![crates.io downloads](https://img.shields.io/crates/d/cmdline?style=social&logo=rust)](https://crates.io/crates/cmdline)
[![docs.rs](https://img.shields.io/docsrs/cmdline?style=social&logo=docsdotrs)](https://docs.rs/cmdline)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/cmdline/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/cmdline/actions/workflows/ci.yml)

Writes a command into a file that another program reads to start it: a systemd unit, a `.desktop` file, a crontab or a shell
script.

Each of those files has its own quotes, and they are not the ones of a shell. In systemd, `%h` is the home folder and `$` is a
variable. In a crontab, `%` ends the command. In a `.desktop`, a backslash is written four times. A program that writes its own
unit works for months, until someone installs it in `/home/ana/My Apps`.

## Usage

```sh
cargo add cmdline
```

```rust
use cmdline::Command;

let command = Command::new("/home/ana/My Apps/tick").arg("--fmt=%H:%M").arg("$5");

command.systemd()?;  // "/home/ana/My Apps/tick" --fmt=%%H:%%M $$5
command.desktop()?;  // "/home/ana/My Apps/tick" --fmt=%%H:%%M "\\$5"
command.crontab()?;  // '/home/ana/My Apps/tick' --fmt=\%H:\%M '$5'
command.shell()?;    // '/home/ana/My Apps/tick' --fmt=%H:%M '$5'
```

- There are quotes only where they are needed.
- If something cannot be written, it is an error with its reason, and never a line that starts another thing.
- `raw_arg("%u")` is for what the file has to change, such as the `%u` of a `.desktop` or the `$MAINPID` of systemd. It only
  receives a `&'static str`, so a text of the user cannot go there by mistake.

The other lines of a systemd unit have other rules: no quotes in the first one, no `$$` in the second one, and the third one is a
pattern, where `/srv/a*b/env` could read the file of another folder.

```rust
systemd::value("/home/ana/My Apps")?;           // WorkingDirectory=/home/ana/My Apps
systemd::environment("TITLE", "100% mine")?;    // Environment="TITLE=100%% mine"
systemd::environment_file("/srv/[prod]/env")?;  // EnvironmentFile=/srv/\[prod]/env
```

[install.rs](examples/install.rs) writes all of them.

## Why not the quotes of a shell

Of each 100 commands with an argument of each kind, how many arrive wrong if they are written with the quotes of a shell, as
`shlex` does:

| | systemd | `.desktop` | crontab | crontab of BusyBox |
|---|--:|--:|--:|--:|
| Spaces | 0 % | 0 % | 0 % | 0 % |
| `%` | 60 % | 76 % | 100 % | 0 % |
| `$` | 62 % | 0 % | 0 % | 0 % |
| Quotes or `\` | 43 % | 43 % | 19 % | 0 % |

The real programs started 250 commands for each number. With this crate, none of more than 2,400 commands at random arrives
wrong in any of them.

Some things that are not in the manuals, or are easy to miss:

- In systemd, the `$` of an argument is `$$`, but the one of the path of the program is not. With `$$` there, it looks for another
  file.
- The cron of Debian and the one of cronie read two backslashes together in different ways. This writes them apart, so the two
  give the same.
- The cron of Debian [does not take](https://bugs.debian.org/686223) a command of more than 998 bytes. So here it is an error.
- `\%` is written out of the quotes, where the crons of Debian, cronie and BusyBox read the same.

## What it does not do

- It does not write the complete file, nor install it.
- It is not for Windows: there use [winquote](https://crates.io/crates/winquote). For launchd, a crate that writes `plist` files is
  enough, because there each argument is apart.
- systemd does not start a program with quotes or a backslash in its path, and GLib, which GNOME uses, does not find one with `%`.
  They are errors, and `Command::new("/usr/bin/env").arg(program)` starts them.
- In the crontab of BusyBox, a `#` starts a comment in any place, also between quotes. For a command with one, use a script.
- `xdg-open` [does not take](https://gitlab.freedesktop.org/xdg/xdg-utils/-/issues/151) the program of a `.desktop` between quotes.
  The menus of the desktops do.
- In a crontab and in a script, give the complete path of the program. `test`, for example, is also a command of the shell.

## How it was checked

- With the real programs: systemd 257, GLib 2.84, the crons of Debian, cronie 1.7 and BusyBox 1.37, and `dash`, `bash` and
  BusyBox's `sh`. They started more than 2,400 commands at random each, with all kinds of characters (in BusyBox,
  without `#`), and a program wrote what it received. 500 of those lines are in the tests.
- In the tests, what is written is read again by the rules of each manual, and by a real `sh`.
- KDE and other desktops were not tried, only the specification.

The rules are from [systemd.service(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html#Command%20lines),
[systemd.syntax(7)](https://www.freedesktop.org/software/systemd/man/latest/systemd.syntax.html#Quoting), the
[Desktop Entry Specification](https://specifications.freedesktop.org/desktop-entry/latest/exec-variables.html),
[crontab(5)](https://man7.org/linux/man-pages/man5/crontab.5.html) and
[POSIX.1-2024](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html#tag_19_02).

## Minimum supported Rust version

Rust 1.88. It has no dependencies.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/cmdline/discussions) for questions.

## License

[cmdline](https://github.com/fernandodilland/cmdline) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
