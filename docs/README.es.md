# cmdline

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/cmdline?style=social&logo=rust)](https://crates.io/crates/cmdline)
[![crates.io downloads](https://img.shields.io/crates/d/cmdline?style=social&logo=rust)](https://crates.io/crates/cmdline)
[![docs.rs](https://img.shields.io/docsrs/cmdline?style=social&logo=docsdotrs)](https://docs.rs/cmdline)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/cmdline/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/cmdline/actions/workflows/ci.yml)

Escribe un comando en un archivo que otro programa lee para arrancarlo: una unidad de systemd, un `.desktop`, un crontab o un
script de shell.

Cada uno de esos archivos tiene sus propias comillas, y no son las de la terminal. En systemd, `%h` es la carpeta personal y `$` es
una variable. En un crontab, `%` termina el comando. En un `.desktop`, una diagonal invertida se escribe cuatro veces. Un programa
que escribe su propia unidad funciona por meses, hasta que alguien lo instala en `/home/ana/My Apps`.

## Uso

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

- Solo hay comillas donde hacen falta.
- Si algo no se puede escribir, es un error con su razón, y nunca una línea que arranca otra cosa.
- `raw_arg("%u")` es para lo que el archivo debe cambiar, como el `%u` de un `.desktop` o el `$MAINPID` de systemd. Solo recibe un
  `&'static str`, así que un texto del usuario no puede llegar ahí por error.

Las otras líneas de una unidad de systemd tienen otras reglas: la primera no lleva comillas, la segunda no lleva `$$`, y la tercera
es un patrón, donde `/srv/a*b/env` podría leer el archivo de otra carpeta.

```rust
systemd::value("/home/ana/My Apps")?;           // WorkingDirectory=/home/ana/My Apps
systemd::environment("TITLE", "100% mine")?;    // Environment="TITLE=100%% mine"
systemd::environment_file("/srv/[prod]/env")?;  // EnvironmentFile=/srv/\[prod]/env
```

[install.rs](../examples/install.rs) las escribe todas.

## Por qué no las comillas de la terminal

De cada 100 comandos con un argumento de cada tipo, cuántos llegan mal si se escriben con las comillas de una terminal, como hace
`shlex`:

| | systemd | `.desktop` | crontab | crontab de BusyBox |
|---|--:|--:|--:|--:|
| Espacios | 0 % | 0 % | 0 % | 0 % |
| `%` | 60 % | 76 % | 100 % | 0 % |
| `$` | 62 % | 0 % | 0 % | 0 % |
| Comillas o `\` | 43 % | 43 % | 19 % | 0 % |

Los programas de verdad arrancaron 250 comandos por cada número. Con esta librería, ninguno de más de 2,400 comandos al azar llega
mal en ninguno de ellos.

Algunas cosas que no están en los manuales, o que es fácil pasar por alto:

- En systemd, el `$` de un argumento es `$$`, pero el de la ruta del programa no. Con `$$` ahí, busca otro archivo.
- El cron de Debian y el de cronie leen de distinta forma dos diagonales invertidas juntas. Aquí se escriben separadas, y los dos
  dan lo mismo.
- El cron de Debian [no acepta](https://bugs.debian.org/686223) un comando de más de 998 bytes. Por eso aquí es un error.
- `\%` se escribe fuera de las comillas, donde los cron de Debian, cronie y BusyBox leen lo mismo.

## Qué no hace

- No escribe el archivo completo ni lo instala.
- No es para Windows: ahí usa [winquote](https://crates.io/crates/winquote). Para launchd basta una librería que escriba archivos
  `plist`, porque ahí cada argumento va aparte.
- systemd no arranca un programa con comillas o diagonal invertida en su ruta, y GLib, que usa GNOME, no encuentra uno con `%`. Son
  errores, y `Command::new("/usr/bin/env").arg(program)` sí los arranca.
- En el crontab de BusyBox, un `#` empieza un comentario en cualquier lugar, aun entre comillas. Para un comando que lo lleve, usa un
  script.
- `xdg-open` [no acepta](https://gitlab.freedesktop.org/xdg/xdg-utils/-/issues/151) entre comillas el programa de un `.desktop`. Los
  menús de los escritorios sí.
- En un crontab y en un script, da la ruta completa del programa. `test`, por ejemplo, también es una orden de la terminal.

## Cómo se comprobó

- Con los programas de verdad: systemd 257, GLib 2.84, los cron de Debian, cronie 1.7 y BusyBox 1.37, y `dash`, `bash` y el `sh` de
  BusyBox. Cada uno arrancó más de 2,400 comandos al azar, con toda clase de caracteres (en BusyBox, sin `#`), y un programa
  escribió lo que recibió. 500 de esas líneas van en las pruebas.
- En las pruebas, lo escrito se vuelve a leer con las reglas de cada manual y con un `sh` de verdad.
- KDE y otros escritorios no se probaron, solo la especificación.

Las reglas son de [systemd.service(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html#Command%20lines),
[systemd.syntax(7)](https://www.freedesktop.org/software/systemd/man/latest/systemd.syntax.html#Quoting), la
[especificación de Desktop Entry](https://specifications.freedesktop.org/desktop-entry/latest/exec-variables.html),
[crontab(5)](https://man7.org/linux/man-pages/man5/crontab.5.html) y
[POSIX.1-2024](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html#tag_19_02).

## Versión mínima de Rust

Rust 1.88. No tiene dependencias.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/cmdline/discussions) para las preguntas.

## Licencia

[cmdline](https://github.com/fernandodilland/cmdline) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
