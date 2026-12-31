# cmdline

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/cmdline?style=social&logo=rust)](https://crates.io/crates/cmdline)
[![crates.io downloads](https://img.shields.io/crates/d/cmdline?style=social&logo=rust)](https://crates.io/crates/cmdline)
[![docs.rs](https://img.shields.io/docsrs/cmdline?style=social&logo=docsdotrs)](https://docs.rs/cmdline)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/cmdline/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/cmdline/actions/workflows/ci.yml)

Escreve um comando em um arquivo que outro programa lê para iniciá-lo: uma unidade do systemd, um arquivo
`.desktop`, um crontab ou um script de shell.

Cada um desses arquivos tem as suas próprias aspas, e elas não são as de um shell. No systemd, `%h` é a pasta
pessoal e `$` é uma variável. Em um crontab, `%` termina o comando. Em um `.desktop`, uma barra invertida é
escrita quatro vezes. Um programa que escreve a sua própria unidade funciona por meses, até alguém instalá-lo em
`/home/ana/My Apps`.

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

- Só há aspas onde são necessárias.
- Se algo não pode ser escrito, ele dá um erro com o motivo, e nunca uma linha que inicia outra coisa.
- `raw_arg("%u")` é para o que o arquivo precisa trocar, como o `%u` de um `.desktop` ou o `$MAINPID` do
  systemd. Ele só recebe um `&'static str`, então um texto do usuário não pode ir parar ali por engano.

As outras linhas de uma unidade do systemd têm outras regras: a primeira não leva aspas, a segunda não leva
`$$`, e a terceira é um padrão, em que `/srv/a*b/env` poderia ler o arquivo de outra pasta.

```rust
systemd::value("/home/ana/My Apps")?;           // WorkingDirectory=/home/ana/My Apps
systemd::environment("TITLE", "100% mine")?;    // Environment="TITLE=100%% mine"
systemd::environment_file("/srv/[prod]/env")?;  // EnvironmentFile=/srv/\[prod]/env
```

O [install.rs](../examples/install.rs) escreve todas elas.

## Por que não as aspas de um shell

De cada 100 comandos com um argumento de cada tipo, quantos chegam errados se são escritos com as aspas de um
shell, como faz o `shlex`:

| | systemd | `.desktop` | crontab | crontab do BusyBox |
|---|--:|--:|--:|--:|
| Espaços | 0% | 0% | 0% | 0% |
| `%` | 60% | 76% | 100% | 0% |
| `$` | 62% | 0% | 0% | 0% |
| Aspas ou `\` | 43% | 43% | 19% | 0% |

Os programas reais iniciaram 250 comandos para cada número. Com este crate, de mais de 2.400 comandos
aleatórios, nenhum chega errado em nenhum desses programas.

Algumas coisas que não estão nos manuais, ou que é fácil deixar passar:

- No systemd, o `$` de um argumento é `$$`, mas o do caminho do programa não. Com `$$` ali, ele procura outro
  arquivo.
- O cron do Debian e o do cronie leem de formas diferentes duas barras invertidas juntas. Este crate as escreve
  separadas, e assim os dois dão o mesmo resultado.
- O cron do Debian [não aceita](https://bugs.debian.org/686223) um comando de mais de 998 bytes. Por isso, aqui
  é um erro.
- `\%` é escrito fora das aspas, onde os crons do Debian, do cronie e do BusyBox leem o mesmo.

## O que ele não faz

- Ele não escreve o arquivo completo, nem o instala.
- Ele não serve para o Windows: nesse caso, use o [winquote](https://crates.io/crates/winquote). Para o launchd,
  basta um crate que escreva arquivos `plist`, porque ali cada argumento vai separado.
- O systemd não inicia um programa com aspas ou uma barra invertida no caminho, e a GLib, que o GNOME usa, não
  encontra um que tenha `%`. São erros, e `Command::new("/usr/bin/env").arg(program)` inicia esses programas.
- No crontab do BusyBox, um `#` começa um comentário em qualquer lugar, também entre aspas. Para um comando que
  tenha um, use um script.
- O `xdg-open` [não aceita](https://gitlab.freedesktop.org/xdg/xdg-utils/-/issues/151) o programa de um
  `.desktop` entre aspas. Os menus dos desktops aceitam.
- Em um crontab e em um script, dê o caminho completo do programa. `test`, por exemplo, também é um comando do
  shell.

## Como foi verificado

- Com os programas reais: systemd 257, GLib 2.84, os crons do Debian, do cronie 1.7 e do BusyBox 1.37, e `dash`,
  `bash` e o `sh` do BusyBox. Cada um iniciou mais de 2.400 comandos aleatórios, com todos os tipos de
  caracteres (no BusyBox, sem `#`), e um programa escreveu o que recebeu. 500 dessas linhas estão nos testes.
- Nos testes, o que é escrito é lido de novo com as regras de cada manual, e por um `sh` de verdade.
- O KDE e outros desktops não foram testados: só se seguiu a especificação.

As regras vêm de
[systemd.service(5)](https://www.freedesktop.org/software/systemd/man/latest/systemd.service.html#Command%20lines),
de [systemd.syntax(7)](https://www.freedesktop.org/software/systemd/man/latest/systemd.syntax.html#Quoting), da
[especificação Desktop Entry](https://specifications.freedesktop.org/desktop-entry/latest/exec-variables.html),
de [crontab(5)](https://man7.org/linux/man-pages/man5/crontab.5.html) e do
[POSIX.1-2024](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html#tag_19_02).

## Versão mínima de Rust suportada

Rust 1.88. Ele não tem dependências.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/cmdline/discussions) para perguntas.

## Licença

O [cmdline](https://github.com/fernandodilland/cmdline) é distribuído sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
