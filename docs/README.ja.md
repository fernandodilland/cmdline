# cmdline

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/cmdline?style=social&logo=rust)](https://crates.io/crates/cmdline)
[![crates.io downloads](https://img.shields.io/crates/d/cmdline?style=social&logo=rust)](https://crates.io/crates/cmdline)
[![docs.rs](https://img.shields.io/docsrs/cmdline?style=social&logo=docsdotrs)](https://docs.rs/cmdline)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/cmdline/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/cmdline/actions/workflows/ci.yml)

別のプログラムが読んで起動するファイルに、コマンドを書きます。systemd のユニット、`.desktop` ファイル、crontab、シェルスクリプトに対応します。

引用符の規則はファイルごとに違い、シェルの規則とも違います。systemd では、`%h` はホームフォルダーで、`$` は変数です。crontab では、`%` でコマンドが終わります。`.desktop` では、バックスラッシュを四回書きます。自分のユニットを書くプログラムは、何か月も問題なく動きます。ところが、誰かが `/home/ana/My Apps` にインストールすると、動かなくなります。

## 使い方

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

- 引用符が付くのは、必要なところだけです。
- 書けないものがあれば、理由の付いたエラーになります。別のものを起動する行になることは決してありません。
- `raw_arg("%u")` は、`.desktop` の `%u` や systemd の `$MAINPID` のように、ファイルの側で置き換えるもののためにあります。`&'static str` しか受け取らないので、ユーザーのテキストが誤ってそこに入ることはありません。

systemd のユニットのほかの行には、別の規則があります。一つ目には引用符を付けず、二つ目には `$$` を書きません。三つ目はパターンなので、`/srv/a*b/env` は別のフォルダーのファイルを読んでしまうかもしれません。

```rust
systemd::value("/home/ana/My Apps")?;           // WorkingDirectory=/home/ana/My Apps
systemd::environment("TITLE", "100% mine")?;    // Environment="TITLE=100%% mine"
systemd::environment_file("/srv/[prod]/env")?;  // EnvironmentFile=/srv/\[prod]/env
```

[install.rs](../examples/install.rs) は、これらをすべて書きます。

## シェルの引用符では足りない理由

それぞれの種類の引数を持つコマンドを、`shlex` のようにシェルの引用符で書いたとき、100 個のうちいくつが間違って届くかを示します。

| | systemd | `.desktop` | crontab | BusyBox の crontab |
|---|--:|--:|--:|--:|
| 空白 | 0% | 0% | 0% | 0% |
| `%` | 60% | 76% | 100% | 0% |
| `$` | 62% | 0% | 0% | 0% |
| 引用符または `\` | 43% | 43% | 19% | 0% |

どの数値も、本物のプログラムで 250 個のコマンドを起動して求めました。このクレートを使うと、2,400 個を超えるランダムなコマンドのうち、間違って届くものは、どのプログラムでも一つもありません。

マニュアルに載っていないことや、見落としやすいことがいくつかあります。

- systemd では、引数の `$` は `$$` と書きますが、プログラムのパスの中では違います。そこに `$$` と書くと、別のファイルを探します。
- Debian の cron と cronie の cron では、二つ続いたバックスラッシュの読み方が違います。このクレートは離して書くので、どちらでも同じ結果になります。
- Debian の cron は、998 バイトを超えるコマンドを[受け付けません](https://bugs.debian.org/686223)。そのため、ここではエラーになります。
- `\%` は引用符の外に書きます。そこなら、Debian、cronie、BusyBox の cron が同じように読みます。

## このクレートがしないこと

- ファイル全体は書かず、インストールもしません。
- Windows 向けではありません。Windows では [winquote](https://crates.io/crates/winquote) を使ってください。launchd なら、`plist` ファイルを書くクレートで十分です。引数が一つずつ分かれているからです。
- systemd は、パスに引用符やバックスラッシュを含むプログラムを起動しません。GNOME が使う GLib は、パスに `%` を含むプログラムを見つけられません。どちらもエラーになりますが、`Command::new("/usr/bin/env").arg(program)` なら起動できます。
- BusyBox の crontab では、`#` はどこにあっても、引用符の中でも、コメントの始まりになります。それを含むコマンドには、スクリプトを使ってください。
- `xdg-open` は、`.desktop` のプログラムが引用符で囲まれていると[受け付けません](https://gitlab.freedesktop.org/xdg/xdg-utils/-/issues/151)。デスクトップのメニューは受け付けます。
- crontab とスクリプトでは、プログラムの完全なパスを書いてください。たとえば `test` は、シェルのコマンドでもあります。

## テスト方法

- 本物のプログラムで確認しました。systemd 257、GLib 2.84、Debian の cron、cronie 1.7 と BusyBox 1.37 の cron、そして `dash`、`bash`、BusyBox の `sh` です。それぞれが、あらゆる種類の文字を含む（BusyBox では `#` を除く）2,400 個を超えるランダムなコマンドを起動し、起動されたプログラムが、受け取ったものを書き出しました。そのうち 500 行がテストに入っています。
- テストでは、書いたものを、それぞれのマニュアルの規則と本物の `sh` で読み直します。
- KDE やほかのデスクトップでは試していません。確認したのは仕様だけです。

規則は、[systemd.service(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html#Command%20lines)、[systemd.syntax(7)](https://www.freedesktop.org/software/systemd/man/latest/systemd.syntax.html#Quoting)、[Desktop Entry の仕様](https://specifications.freedesktop.org/desktop-entry/latest/exec-variables.html)、[crontab(5)](https://man7.org/linux/man-pages/man5/crontab.5.html)、[POSIX.1-2024](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html#tag_19_02) によります。

## サポートする最小の Rust バージョン

Rust 1.88 です。依存クレートはありません。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/cmdline/discussions) をご利用ください。

## ライセンス

[cmdline](https://github.com/fernandodilland/cmdline) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
