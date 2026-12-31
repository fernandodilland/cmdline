//! What is written, read again by the rules of each manual, and by a real shell.
#![cfg(unix)]

use std::{ffi::OsStr, os::unix::ffi::OsStrExt, process};

use cmdline::{Command, Error, systemd};
use proptest::prelude::*;

/// "Quoting" of `systemd.syntax(7)`: the items of a line, with its escapes and its specifiers.
fn systemd_items(line: &str) -> Vec<Vec<u8>> {
    let mut items = Vec::new();
    let mut rest = line.as_bytes();
    while let Some(&first) = rest.first() {
        let quote = (first == b'"' || first == b'\'').then_some(first);
        rest = &rest[usize::from(quote.is_some())..];
        let mut item = Vec::new();
        loop {
            match rest {
                [] => {
                    assert_eq!(quote, None, "not closed: {line}");
                    break;
                }
                [c, after @ ..] if Some(*c) == quote => {
                    assert!(matches!(after, [] | [b' ', ..]), "{line}");
                    rest = after;
                    break;
                }
                [b' ', ..] if quote.is_none() => break,
                [b'\\', b'x', high, low, after @ ..] => {
                    let digits = [*high, *low];
                    let digits = std::str::from_utf8(&digits).unwrap();
                    item.push(u8::from_str_radix(digits, 16).unwrap());
                    rest = after;
                }
                [b'\\', c, after @ ..] => {
                    item.push(match c {
                        b'n' => b'\n',
                        b't' => b'\t',
                        b'"' | b'\\' | b'\'' => *c,
                        // Only for the argument that is this.
                        b';' if quote.is_none() && item.is_empty() => *c,
                        _ => panic!("escape {c}: {line}"),
                    });
                    rest = after;
                }
                [b'%', after @ ..] => {
                    assert_eq!(after.first(), Some(&b'%'), "specifier: {line}");
                    item.push(b'%');
                    rest = &after[1..];
                }
                [c, after @ ..] => {
                    assert!(!c.is_ascii_control(), "{line}");
                    item.push(*c);
                    rest = after;
                }
            }
        }
        items.push(item);
        rest = rest.strip_prefix(b" ").unwrap_or(rest);
    }
    items
}

/// "Command lines" of `systemd.service(5)`: a `$$` is a `$`, and any other one is a variable.
fn without_variables(item: &[u8]) -> Vec<u8> {
    let mut found = Vec::new();
    let mut bytes = item.iter();
    while let Some(&byte) = bytes.next() {
        if byte == b'$' {
            assert_eq!(bytes.next(), Some(&b'$'), "{item:?}");
        }
        found.push(byte);
    }
    found
}

fn read_systemd(line: &str) -> Vec<Vec<u8>> {
    let (path, items) = if let Some(line) = line.strip_prefix('@') {
        let mut items = systemd_items(line);
        (items.remove(0), items)
    } else {
        let items = systemd_items(line);
        (items[0].clone(), items)
    };
    assert!(
        !items
            .iter()
            .skip(1)
            .any(|item| item == b";" && line.contains(" ; "))
    );
    let items: Vec<_> = items.iter().map(|item| without_variables(item)).collect();
    assert_eq!(path, items[0], "{line}");
    items
}

/// "Possible value types" and "The Exec key" of the Desktop Entry Specification.
fn read_desktop(line: &str) -> Vec<Vec<u8>> {
    let mut value = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        assert!(!c.is_ascii_control(), "{line}");
        value.push(match c {
            '\\' => match chars.next().unwrap() {
                's' => ' ',
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                '\\' => '\\',
                other => panic!("escape {other}: {line}"),
            },
            c => c,
        });
    }
    let mut items = vec![String::new()];
    let mut is_quoted = false;
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        let item = items.last_mut().unwrap();
        match c {
            '"' => {
                is_quoted = !is_quoted;
                let is_edge = if is_quoted {
                    item.is_empty()
                } else {
                    matches!(chars.peek(), None | Some(' '))
                };
                assert!(is_edge, "not all of it is quoted: {line}");
            }
            '\\' if is_quoted => {
                let next = chars.next().unwrap();
                assert!("\"`$\\".contains(next), "{line}");
                item.push(next);
            }
            '`' | '$' if is_quoted => panic!("not escaped: {line}"),
            ' ' if !is_quoted => items.push(String::new()),
            c if !is_quoted && "\t\n\r'\\><~|&;$*?#()`".contains(c) => panic!("reserved: {line}"),
            '%' => {
                assert_eq!(chars.next(), Some('%'), "field code: {line}");
                item.push('%');
            }
            c => item.push(c),
        }
    }
    assert!(!is_quoted, "{line}");
    items.into_iter().map(String::into_bytes).collect()
}

/// What each cron gives to the shell. It was seen in the real ones.
fn cron(command: &str, removes_before: &str) -> String {
    let mut found = String::new();
    let mut chars = command.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some(next) if removes_before.contains(next) => found.push(next),
                next => {
                    found.push('\\');
                    found.extend(next);
                }
            },
            '%' if !removes_before.is_empty() => break,
            c => found.push(c),
        }
    }
    found
}

/// What a program receives from a real shell, without its name.
fn read_shell(line: &str) -> Vec<Vec<u8>> {
    let output = process::Command::new("sh")
        .args(["-c", line])
        .output()
        .unwrap();
    assert!(output.stderr.is_empty(), "{line} {output:?}");
    let mut items: Vec<_> = output
        .stdout
        .split(|byte| *byte == 0)
        .map(<[u8]>::to_vec)
        .collect();
    assert_eq!(items.pop(), Some(Vec::new()), "{line}");
    items
}

const DEBIAN: &str = "%\\";
const CRONIE: &str = "%";
const BUSYBOX: &str = "";

fn text() -> impl Strategy<Value = Vec<u8>> {
    let part = prop_oneof![
        3 => proptest::sample::select(r#"%$"'\ ;#~`=&|<>()*?![]{}@:+-^,"#.as_bytes()).prop_map(|byte| vec![byte]),
        2 => "[a-z/._-]{1,3}".prop_map(String::into_bytes),
        1 => proptest::sample::select(vec!["${HOME}", "$HOME", "%h", "%%", "$$", "\\\\", "\\n", "\\%", "ñ", "字", "\u{85}", "\u{a0}"])
            .prop_map(|text| text.as_bytes().to_vec()),
        1 => (1..=0x20_u8).prop_map(|byte| vec![byte]),
    ];
    proptest::collection::vec(part, 0..8).prop_map(|parts| parts.concat())
}

fn command(program: &[u8], arguments: &[Vec<u8>]) -> Command {
    Command::new(OsStr::from_bytes(program))
        .args(arguments.iter().map(|one| OsStr::from_bytes(one)))
}

fn has(all: &[Vec<u8>], bad: impl Fn(u8) -> bool) -> bool {
    all.iter().flatten().any(|byte| bad(*byte))
}

proptest! {
    #![proptest_config(ProptestConfig { cases: if cfg!(debug_assertions) { 500 } else { 3_000 }, ..ProptestConfig::default() })]

    #[test]
    fn systemd_and_desktop(name in text(), arguments in proptest::collection::vec(text(), 0..5)) {
        let program = [b"/bin/x", &name[..], b"x"].concat();
        let all: Vec<_> = std::iter::once(program.clone()).chain(arguments.iter().cloned()).collect();
        let command = command(&program, &arguments);

        let is_wrong = has(&all[..1], |byte| byte.is_ascii_control() || b"\"'\\".contains(&byte));
        match command.systemd() {
            Ok(line) => {
                prop_assert!(!is_wrong);
                prop_assert_eq!(read_systemd(&line), all.clone());
            }
            Err(error) => prop_assert!(is_wrong && error == Error::Program),
        }

        let is_wrong = has(&all[..1], |byte| b"=%".contains(&byte));
        let is_control = |byte: u8| byte.is_ascii_control() && !b"\n\t\r".contains(&byte);
        match command.desktop() {
            Ok(line) => prop_assert_eq!(read_desktop(&line), all),
            Err(Error::Program) => prop_assert!(is_wrong),
            Err(error) => prop_assert!(matches!(error, Error::Character(c) if is_control(c as u8)) && has(&all, is_control)),
        }
    }

    #[test]
    fn any_bytes_in_systemd(argument in proptest::collection::vec(1..=255_u8, 0..12)) {
        let all = vec![b"/x".to_vec(), argument.clone()];
        let command = command(b"/x", std::slice::from_ref(&argument));
        prop_assert_eq!(read_systemd(&command.systemd().unwrap()), all);
        if std::str::from_utf8(&argument).is_err() {
            for line in [command.desktop(), command.crontab(), command.shell()] {
                prop_assert_eq!(line, Err(Error::NotUtf8));
            }
            let argument = OsStr::from_bytes(&argument);
            prop_assert_eq!(systemd::value(argument), Err(Error::NotUtf8));
            prop_assert_eq!(systemd::environment("A", argument), Err(Error::NotUtf8));
        }
    }

    #[test]
    fn the_other_lines_of_systemd(value in text()) {
        let value = OsStr::from_bytes(&value);
        let line = systemd::environment("A", value).unwrap();
        prop_assert_eq!(systemd_items(&line), vec![[b"A=", value.as_bytes()].concat()]);
        if let Ok(line) = systemd::value(value) {
            prop_assert_eq!(line.trim_matches([' ', '\t']), &line);
            prop_assert!(!line.ends_with('\\') && !line.contains(['\n', '\r']));
            prop_assert_eq!(line.replace("%%", "%"), value.to_str().unwrap());
            prop_assert_eq!(line.matches('%').count(), 2 * value.to_str().unwrap().matches('%').count());

            let pattern = systemd::environment_file(value).unwrap();
            let mut chars = pattern.chars();
            let mut path = String::new();
            while let Some(c) = chars.next() {
                prop_assert!(!"*?[".contains(c));
                path.push(if c == '\\' { chars.next().unwrap() } else { c });
            }
            prop_assert_eq!(path, line);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: if cfg!(debug_assertions) { 200 } else { 1_000 }, ..ProptestConfig::default() })]

    #[test]
    fn a_real_shell(arguments in proptest::collection::vec(text(), 1..12)) {
        let command = command(b"printf", &[]).arg("%s\\0").args(arguments.iter().map(|one| OsStr::from_bytes(one)));
        prop_assert_eq!(read_shell(&command.shell().unwrap()), arguments.clone());
        match command.crontab() {
            Ok(line) => {
                prop_assert!(!line.contains('\n'));
                for removes_before in [DEBIAN, CRONIE, BUSYBOX] {
                    prop_assert_eq!(read_shell(&cron(&line, removes_before)), arguments.clone());
                }
            }
            Err(error) => prop_assert!(error == Error::Character('\n') && has(&arguments, |byte| byte == b'\n')),
        }
    }
}

#[test]
fn words_that_are_not_programs() {
    for word in
        "! { } case do done elif else esac fi for if in then until while a=b function select time"
            .split(' ')
    {
        let line = Command::new(word).arg("x").shell().unwrap();
        let output = process::Command::new("sh")
            .args(["-c", &line])
            .output()
            .unwrap();
        // "Not found", instead of an error in the line.
        assert_eq!(output.status.code(), Some(127), "{line} {output:?}");
    }
}
