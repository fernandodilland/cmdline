# cmdline

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/cmdline?style=social&logo=rust)](https://crates.io/crates/cmdline)
[![crates.io downloads](https://img.shields.io/crates/d/cmdline?style=social&logo=rust)](https://crates.io/crates/cmdline)
[![docs.rs](https://img.shields.io/docsrs/cmdline?style=social&logo=docsdotrs)](https://docs.rs/cmdline)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/cmdline/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/cmdline/actions/workflows/ci.yml)

Schreibt einen Befehl in eine Datei, die ein anderes Programm liest, um ihn zu starten: eine systemd-Unit, eine
`.desktop`-Datei, eine Crontab oder ein Shell-Skript.

Jede dieser Dateien hat eigene Regeln für Anführungszeichen, und es sind nicht die einer Shell. In systemd ist
`%h` das Home-Verzeichnis und `$` eine Variable. In einer Crontab beendet `%` den Befehl. In einer
`.desktop`-Datei wird ein Backslash viermal geschrieben. Ein Programm, das seine eigene Unit schreibt,
funktioniert monatelang, bis es jemand in `/home/ana/My Apps` installiert.

## Verwendung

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

- Anführungszeichen stehen nur dort, wo sie nötig sind.
- Lässt sich etwas nicht schreiben, gibt es einen Fehler mit dem Grund und nie eine Zeile, die etwas anderes
  startet.
- `raw_arg("%u")` ist für das, was die Datei ersetzen soll, etwa das `%u` einer `.desktop`-Datei oder das
  `$MAINPID` von systemd. Es nimmt nur einen `&'static str` an, ein Text des Benutzers kann also nicht
  versehentlich dort landen.

Die anderen Zeilen einer systemd-Unit haben andere Regeln: in der ersten keine Anführungszeichen, in der zweiten
kein `$$`, und die dritte ist ein Muster, bei dem `/srv/a*b/env` die Datei eines anderen Ordners lesen könnte.

```rust
systemd::value("/home/ana/My Apps")?;           // WorkingDirectory=/home/ana/My Apps
systemd::environment("TITLE", "100% mine")?;    // Environment="TITLE=100%% mine"
systemd::environment_file("/srv/[prod]/env")?;  // EnvironmentFile=/srv/\[prod]/env
```

[install.rs](../examples/install.rs) schreibt sie alle.

## Warum nicht die Anführungszeichen einer Shell

So viele von je 100 Befehlen mit einem Argument der jeweiligen Art kommen falsch an, wenn sie mit den
Anführungszeichen einer Shell geschrieben werden, wie es `shlex` macht:

| | systemd | `.desktop` | Crontab | Crontab von BusyBox |
|---|--:|--:|--:|--:|
| Leerzeichen | 0 % | 0 % | 0 % | 0 % |
| `%` | 60 % | 76 % | 100 % | 0 % |
| `$` | 62 % | 0 % | 0 % | 0 % |
| Anführungszeichen oder `\` | 43 % | 43 % | 19 % | 0 % |

Für jede Zahl haben die echten Programme 250 Befehle gestartet. Mit diesem Crate kommt von mehr als 2.400
zufälligen Befehlen in keinem dieser Programme auch nur einer falsch an.

Einiges, was nicht in den Handbüchern steht oder leicht zu übersehen ist:

- In systemd wird das `$` eines Arguments zu `$$`, das im Pfad des Programms aber nicht. Mit `$$` dort sucht es
  eine andere Datei.
- Das cron von Debian und das von cronie lesen zwei Backslashes hintereinander unterschiedlich. Dieses Crate
  schreibt sie getrennt, damit bei beiden dasselbe herauskommt.
- Das cron von Debian [nimmt keinen Befehl an](https://bugs.debian.org/686223), der länger als 998 Byte ist.
  Deshalb ist das hier ein Fehler.
- `\%` wird außerhalb der Anführungszeichen geschrieben, wo die cron-Programme von Debian, cronie und BusyBox
  dasselbe lesen.

## Was es nicht macht

- Es schreibt nicht die ganze Datei und installiert sie auch nicht.
- Es ist nicht für Windows gedacht: Dort nimm [winquote](https://crates.io/crates/winquote). Für launchd genügt
  ein Crate, das `plist`-Dateien schreibt, denn dort steht jedes Argument für sich.
- systemd startet kein Programm mit Anführungszeichen oder einem Backslash im Pfad, und GLib, das GNOME benutzt,
  findet keines mit `%`. Das sind Fehler, und `Command::new("/usr/bin/env").arg(program)` startet solche
  Programme.
- In der Crontab von BusyBox beginnt ein `#` überall einen Kommentar, auch zwischen Anführungszeichen. Für einen
  Befehl, der eines enthält, nimm ein Skript.
- `xdg-open` [nimmt das Programm einer `.desktop`-Datei nicht
  an](https://gitlab.freedesktop.org/xdg/xdg-utils/-/issues/151), wenn es in Anführungszeichen steht. Die Menüs
  der Desktops schon.
- Gib in einer Crontab und in einem Skript den vollständigen Pfad des Programms an. `test` zum Beispiel ist auch
  ein Befehl der Shell.

## Wie es geprüft wurde

- Mit den echten Programmen: systemd 257, GLib 2.84, den cron-Programmen von Debian, cronie 1.7 und BusyBox 1.37
  sowie `dash`, `bash` und dem `sh` von BusyBox. Jedes startete mehr als 2.400 zufällige Befehle mit allen Arten
  von Zeichen (in BusyBox ohne `#`), und ein Programm schrieb auf, was es bekam. 500 dieser Zeilen sind in den
  Tests.
- In den Tests wird das Geschriebene nach den Regeln jedes Handbuchs und von einem echten `sh` wieder gelesen.
- KDE und andere Desktops wurden nicht ausprobiert: Grundlage war nur die Spezifikation.

Die Regeln stammen aus
[systemd.service(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html#Command%20lines),
[systemd.syntax(7)](https://www.freedesktop.org/software/systemd/man/latest/systemd.syntax.html#Quoting), der
[Desktop-Entry-Spezifikation](https://specifications.freedesktop.org/desktop-entry/latest/exec-variables.html),
[crontab(5)](https://man7.org/linux/man-pages/man5/crontab.5.html) und
[POSIX.1-2024](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html#tag_19_02).

## Minimal unterstützte Rust-Version

Rust 1.88. Es hat keine Abhängigkeiten.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst [CONTRIBUTING.md](../CONTRIBUTING.md) und
nutze die [Discussions](https://github.com/fernandodilland/cmdline/discussions) für Fragen.

## Lizenz

[cmdline](https://github.com/fernandodilland/cmdline) wird unter der [MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
