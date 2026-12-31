//! Lines that the real programs read: systemd 257, `GLib` 2.84, and the crons of Debian, cronie and `BusyBox`.
#![cfg(unix)]

use std::{ffi::OsString, fmt::Write, fs, os::unix::ffi::OsStringExt};

use cmdline::{Command, systemd};

/// `\xx` is a byte that cannot be in the file as it is.
fn bytes(field: &str) -> OsString {
    let mut bytes = Vec::new();
    let mut rest = field.as_bytes();
    while let [first, after @ ..] = rest {
        rest = after;
        bytes.push(if *first == b'\\' {
            rest = &after[2..];
            u8::from_str_radix(std::str::from_utf8(&after[..2]).unwrap(), 16).unwrap()
        } else {
            *first
        });
    }
    OsString::from_vec(bytes)
}

fn write(kind: &str, fields: &[OsString]) -> Result<String, cmdline::Error> {
    let command = || Command::new(&fields[0]).args(&fields[1..]);
    match kind {
        "systemd" => command().systemd(),
        "desktop" => command().desktop(),
        "crontab" => command().crontab(),
        "shell" => command().shell(),
        "environment" => systemd::environment(fields[0].to_str().unwrap(), &fields[1]),
        "value" => systemd::value(&fields[0]),
        other => panic!("{other}"),
    }
}

/// The file has in each line: for what it is, what was written, and the program and its arguments.
#[test]
fn read_by_the_real_programs() {
    let mut count = 0;
    for line in include_str!("data/known.txt").lines() {
        let mut fields = line.split('\t');
        let (kind, written) = (fields.next().unwrap(), bytes(fields.next().unwrap()));
        let fields: Vec<_> = fields.map(bytes).collect();
        assert_eq!(
            OsString::from(write(kind, &fields).unwrap()),
            written,
            "{line}"
        );
        count += 1;
    }
    assert_eq!(count, 500);
}

/// To write many more for the real programs. The first file has a line for each case, without what was written.
#[test]
fn write_for_the_real_programs() {
    let Some(path) = std::env::var_os("CMDLINE_CASES") else {
        return;
    };
    let mut output = String::new();
    for line in fs::read_to_string(&path).unwrap().lines() {
        let mut fields = line.split('\t');
        let kind = fields.next().unwrap();
        let fields: Vec<_> = fields.map(bytes).collect();
        match write(kind, &fields) {
            Ok(line) => writeln!(
                output,
                "={}",
                line.replace('\\', "\\5c").replace('\n', "\\0a")
            ),
            Err(error) => writeln!(output, "!{error:?}"),
        }
        .unwrap();
    }
    fs::write(std::env::var_os("CMDLINE_WRITTEN").unwrap(), output).unwrap();
}
