# cmdline

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/cmdline?style=social&logo=rust)](https://crates.io/crates/cmdline)
[![crates.io downloads](https://img.shields.io/crates/d/cmdline?style=social&logo=rust)](https://crates.io/crates/cmdline)
[![docs.rs](https://img.shields.io/docsrs/cmdline?style=social&logo=docsdotrs)](https://docs.rs/cmdline)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/cmdline/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/cmdline/actions/workflows/ci.yml)

Écrit une commande dans un fichier qu'un autre programme lit pour la lancer : une unité systemd, un fichier
`.desktop`, une crontab ou un script shell.

Chacun de ces fichiers a ses propres guillemets, et ce ne sont pas ceux d'un shell. Dans systemd, `%h` est le
dossier personnel et `$` est une variable. Dans une crontab, `%` termine la commande. Dans un `.desktop`, une
barre oblique inversée s'écrit quatre fois. Un programme qui écrit sa propre unité fonctionne pendant des mois,
jusqu'à ce que quelqu'un l'installe dans `/home/ana/My Apps`.

## Utilisation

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

- Il n'y a des guillemets que là où il en faut.
- Si quelque chose ne peut pas être écrit, il donne une erreur avec la raison, et jamais une ligne qui lance
  autre chose.
- `raw_arg("%u")` est destiné à ce que le fichier doit remplacer, comme le `%u` d'un `.desktop` ou le `$MAINPID`
  de systemd. Il ne reçoit qu'un `&'static str` : un texte de l'utilisateur ne peut donc pas s'y retrouver par
  erreur.

Les autres lignes d'une unité systemd ont d'autres règles : pas de guillemets dans la première, pas de `$$` dans
la deuxième, et la troisième est un motif, où `/srv/a*b/env` pourrait lire le fichier d'un autre dossier.

```rust
systemd::value("/home/ana/My Apps")?;           // WorkingDirectory=/home/ana/My Apps
systemd::environment("TITLE", "100% mine")?;    // Environment="TITLE=100%% mine"
systemd::environment_file("/srv/[prod]/env")?;  // EnvironmentFile=/srv/\[prod]/env
```

[install.rs](../examples/install.rs) les écrit toutes.

## Pourquoi pas les guillemets d'un shell

Sur 100 commandes avec un argument de chaque type, combien arrivent mal si on les écrit avec les guillemets d'un
shell, comme le fait `shlex` :

| | systemd | `.desktop` | crontab | crontab de BusyBox |
|---|--:|--:|--:|--:|
| Espaces | 0 % | 0 % | 0 % | 0 % |
| `%` | 60 % | 76 % | 100 % | 0 % |
| `$` | 62 % | 0 % | 0 % | 0 % |
| Guillemets ou `\` | 43 % | 43 % | 19 % | 0 % |

Les vrais programmes ont lancé 250 commandes pour chaque nombre. Avec ce crate, sur plus de 2 400 commandes
aléatoires, aucune n'arrive mal dans aucun de ces programmes.

Quelques points qui ne sont pas dans les manuels, ou qui passent facilement inaperçus :

- Dans systemd, le `$` d'un argument s'écrit `$$`, mais pas celui du chemin du programme. Avec `$$` à cet
  endroit, il cherche un autre fichier.
- Le cron de Debian et celui de cronie ne lisent pas de la même façon deux barres obliques inversées qui se
  suivent. Ce crate les écrit séparément, et les deux donnent ainsi le même résultat.
- Le cron de Debian [n'accepte pas](https://bugs.debian.org/686223) une commande de plus de 998 octets. Ici,
  c'est donc une erreur.
- `\%` est écrit en dehors des guillemets, là où les cron de Debian, de cronie et de BusyBox lisent la même
  chose.

## Ce qu'il ne fait pas

- Il n'écrit pas le fichier entier, et ne l'installe pas.
- Il n'est pas fait pour Windows : dans ce cas, utilisez [winquote](https://crates.io/crates/winquote). Pour
  launchd, un crate qui écrit des fichiers `plist` suffit, car chaque argument y est séparé.
- systemd ne lance pas un programme dont le chemin contient des guillemets ou une barre oblique inversée, et
  GLib, que GNOME utilise, ne trouve pas un programme dont le chemin contient `%`. Ce sont des erreurs, et
  `Command::new("/usr/bin/env").arg(program)` permet de lancer ces programmes.
- Dans la crontab de BusyBox, un `#` commence un commentaire n'importe où, même entre guillemets. Pour une
  commande qui en contient un, utilisez un script.
- `xdg-open` [n'accepte pas](https://gitlab.freedesktop.org/xdg/xdg-utils/-/issues/151) le programme d'un
  `.desktop` entre guillemets. Les menus des bureaux l'acceptent.
- Dans une crontab et dans un script, donnez le chemin complet du programme. `test`, par exemple, est aussi une
  commande du shell.

## Comment il a été vérifié

- Avec les vrais programmes : systemd 257, GLib 2.84, les cron de Debian, de cronie 1.7 et de BusyBox 1.37,
  ainsi que `dash`, `bash` et le `sh` de BusyBox. Chacun a lancé plus de 2 400 commandes aléatoires, avec toutes
  sortes de caractères (dans BusyBox, sans `#`), et un programme a écrit ce qu'il a reçu. 500 de ces lignes sont
  dans les tests.
- Dans les tests, ce qui est écrit est relu selon les règles de chaque manuel, et par un vrai `sh`.
- KDE et les autres bureaux n'ont pas été essayés : seule la spécification a été suivie.

Les règles viennent de
[systemd.service(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html#Command%20lines),
de [systemd.syntax(7)](https://www.freedesktop.org/software/systemd/man/latest/systemd.syntax.html#Quoting), de
la [spécification Desktop
Entry](https://specifications.freedesktop.org/desktop-entry/latest/exec-variables.html), de
[crontab(5)](https://man7.org/linux/man-pages/man5/crontab.5.html) et de
[POSIX.1-2024](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html#tag_19_02).

## Version minimale de Rust prise en charge

Rust 1.88. Il n'a aucune dépendance.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus. Lisez d'abord
[CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/cmdline/discussions) pour vos questions.

## Licence

[cmdline](https://github.com/fernandodilland/cmdline) est distribué sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
