# cmdline

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/cmdline?style=social&logo=rust)](https://crates.io/crates/cmdline)
[![crates.io downloads](https://img.shields.io/crates/d/cmdline?style=social&logo=rust)](https://crates.io/crates/cmdline)
[![docs.rs](https://img.shields.io/docsrs/cmdline?style=social&logo=docsdotrs)](https://docs.rs/cmdline)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/cmdline/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/cmdline/actions/workflows/ci.yml)

把命令写进文件，让另一个程序读取并启动它：systemd 单元、`.desktop` 文件、crontab 或 shell 脚本。

这些文件各有各的引号规则，而且都与 shell 的不同。在 systemd 中，`%h` 是主文件夹，`$` 表示变量。在 crontab 中，`%` 会结束命令。在 `.desktop` 中，一个反斜杠要写四次。自己写单元文件的程序可以正常运行好几个月，直到有人把它安装到 `/home/ana/My Apps`。

## 用法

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

- 只在需要的地方加引号。
- 如果有内容无法写出，就会返回带有原因的错误，绝不会给出一行会启动别的东西的命令。
- `raw_arg("%u")` 用于要由文件一方替换的内容，例如 `.desktop` 的 `%u` 或 systemd 的 `$MAINPID`。它只接受 `&'static str`，所以用户的文本不会误入其中。

systemd 单元的其他行有别的规则：第一行不加引号，第二行不写 `$$`，第三行是一个模式，其中 `/srv/a*b/env` 可能会读到另一个文件夹里的文件。

```rust
systemd::value("/home/ana/My Apps")?;           // WorkingDirectory=/home/ana/My Apps
systemd::environment("TITLE", "100% mine")?;    // Environment="TITLE=100%% mine"
systemd::environment_file("/srv/[prod]/env")?;  // EnvironmentFile=/srv/\[prod]/env
```

[install.rs](../examples/install.rs) 会把它们全部写出来。

## 为什么不用 shell 的引号

如果像 `shlex` 那样用 shell 的引号来写，每 100 条带有该类参数的命令中，有多少条送达时是错的：

| | systemd | `.desktop` | crontab | BusyBox 的 crontab |
|---|--:|--:|--:|--:|
| 空格 | 0% | 0% | 0% | 0% |
| `%` | 60% | 76% | 100% | 0% |
| `$` | 62% | 0% | 0% | 0% |
| 引号或 `\` | 43% | 43% | 19% | 0% |

每个数字都来自真实的程序启动的 250 条命令。使用本 crate 时，在超过 2,400 条随机命令中，没有一条在其中任何一个程序里出错。

有些事情手册里没有写，或者很容易忽略：

- 在 systemd 中，参数里的 `$` 要写成 `$$`，但程序路径里的不用。如果在那里写 `$$`，它会去找另一个文件。
- 对于连在一起的两个反斜杠，Debian 的 cron 和 cronie 的 cron 读法不同。本 crate 把它们分开写，这样两者的结果就相同。
- Debian 的 cron [不接受](https://bugs.debian.org/686223)超过 998 字节的命令。所以在这里会报错。
- `\%` 写在引号外面，在那里 Debian、cronie 和 BusyBox 的 cron 读法相同。

## 它不做什么

- 它不写整个文件，也不安装文件。
- 它不适用于 Windows：在 Windows 上请用 [winquote](https://crates.io/crates/winquote)。对于 launchd，用一个能写 `plist` 文件的 crate 就够了，因为那里的每个参数都是分开的。
- 如果程序的路径中有引号或反斜杠，systemd 就不会启动它；如果路径中有 `%`，GNOME 所用的 GLib 就找不到它。这些情况都会报错，而用 `Command::new("/usr/bin/env").arg(program)` 可以启动这样的程序。
- 在 BusyBox 的 crontab 中，`#` 在任何位置都会开始一段注释，在引号中也一样。如果命令中有它，请使用脚本。
- `.desktop` 中的程序如果加了引号，`xdg-open` 就[不接受](https://gitlab.freedesktop.org/xdg/xdg-utils/-/issues/151)。桌面环境的菜单则接受。
- 在 crontab 和脚本中，请写出程序的完整路径。例如，`test` 也是 shell 的一个命令。

## 它是如何检验的

- 使用真实的程序：systemd 257、GLib 2.84，Debian、cronie 1.7 和 BusyBox 1.37 的 cron，以及 `dash`、`bash` 和 BusyBox 的 `sh`。它们各自启动了超过 2,400 条随机命令，包含各种字符（在 BusyBox 中不含 `#`），并由一个程序写下它收到的内容。其中 500 行在测试中。
- 在测试中，写出的内容会按照每份手册的规则重新读取，也会由真正的 `sh` 读取。
- 没有试过 KDE 和其他桌面环境，只依据了规范。

这些规则来自 [systemd.service(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html#Command%20lines)、[systemd.syntax(7)](https://www.freedesktop.org/software/systemd/man/latest/systemd.syntax.html#Quoting)、[Desktop Entry 规范](https://specifications.freedesktop.org/desktop-entry/latest/exec-variables.html)、[crontab(5)](https://man7.org/linux/man-pages/man5/crontab.5.html) 和 [POSIX.1-2024](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html#tag_19_02)。

## 最低支持的 Rust 版本

Rust 1.88。它没有依赖项。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/cmdline/discussions) 提问。

## 许可证

[cmdline](https://github.com/fernandodilland/cmdline) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
