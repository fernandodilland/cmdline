//! The rules of each file, one by one.

use cmdline::{Command, Error, systemd};

fn with(argument: &str) -> Command {
    Command::new("x").arg(argument)
}

#[test]
fn only_the_quotes_that_are_needed() {
    let same = "--a=b:c,d/e-f_g.h+i@j";
    let command = with(same);
    for line in [
        command.systemd(),
        command.desktop(),
        command.crontab(),
        command.shell(),
    ] {
        assert_eq!(line.unwrap(), format!("x {same}"));
    }
    assert_eq!(with("é[1]^!").systemd().unwrap(), "x é[1]^!");
    assert_eq!(with("é[1]^!").desktop().unwrap(), "x é[1]^!");
    assert_eq!(with("é").shell().unwrap(), "x 'é'");
}

#[test]
fn in_systemd() {
    for (argument, written) in [
        ("", r#""""#),
        ("a b", r#""a b""#),
        ("a\tb\nc", r#""a\tb\nc""#),
        ("\u{1}\u{7f}\r", r#""\x01\x7f\x0d""#),
        (r#"a"b"#, r#""a\"b""#),
        ("a'b", r#""a'b""#),
        (r"a\b", r#""a\\b""#),
        ("%h", "%%h"),
        ("$HOME", "$$HOME"),
        ("${HOME}", "$${HOME}"),
        // It is between two commands if it is alone.
        (";", r"\;"),
        (";;", ";;"),
        ("; ", r#""; ""#),
        ("@-:+!|#", "@-:+!|#"),
    ] {
        assert_eq!(with(argument).systemd().unwrap(), format!("x {written}"));
    }
    // The path of the program does not have variables, but its name as the first argument does.
    for (program, written) in [
        ("/a%b", "/a%%b"),
        ("/a b", r#""/a b""#),
        ("/@a", "/@a"),
        ("/a$b", "@/a$b /a$$b"),
        ("/a ${b}", r#"@"/a ${b}" "/a $${b}""#),
        ("a", "a"),
    ] {
        assert_eq!(Command::new(program).systemd().unwrap(), written);
    }
}

#[test]
fn in_the_other_lines_of_systemd() {
    let folder = r#"/a b/"c" 'd' \ $HOME %h é"#;
    assert_eq!(
        systemd::value(folder).unwrap(),
        r#"/a b/"c" 'd' \ $HOME %%h é"#
    );
    assert_eq!(systemd::value("").unwrap(), "");
    // A pattern, but these are the names of the folders.
    assert_eq!(
        systemd::environment_file(r"/a*b/c?/[d]/{e}/f\g/100%").unwrap(),
        r"/a\*b/c\?/\[d]/{e}/f\\g/100%%"
    );
    assert_eq!(
        systemd::environment_file("/a\n"),
        Err(Error::Character('\n'))
    );
    for (text, character) in [
        (" a", ' '),
        ("a ", ' '),
        ("\ta", '\t'),
        ("a\rb", '\r'),
        ("a\nb", '\n'),
        ("a\0b", '\0'),
        ("a\\", '\\'),
    ] {
        assert_eq!(systemd::value(text), Err(Error::Character(character)));
    }

    let variable = |value: &str| systemd::environment("A_1", value).unwrap();
    assert_eq!(variable("b"), "A_1=b");
    assert_eq!(variable(""), "A_1=");
    assert_eq!(variable("$b %h"), r#""A_1=$b %%h""#);
    assert_eq!(variable("a\n\"\\"), r#""A_1=a\n\"\\""#);
    for name in ["", "1A", "A-B", "A=B", "A B", "Ñ"] {
        assert_eq!(systemd::environment(name, "b"), Err(Error::Name), "{name}");
    }
    assert_eq!(systemd::environment("A", "\0"), Err(Error::Character('\0')));
}

#[test]
fn in_a_desktop_file() {
    for (argument, written) in [
        ("", r#""""#),
        ("a b", r#""a b""#),
        ("a\tb\nc\rd", r#""a\tb\nc\rd""#),
        // The four ones of the specification, with its two rules.
        (r"\", r#""\\\\""#),
        ("$", r#""\\$""#),
        ("`", r#""\\`""#),
        (r#"""#, r#""\\"""#),
        ("%u", "%%u"),
        ("% u", r#""%% u""#),
    ] {
        assert_eq!(with(argument).desktop().unwrap(), format!("x {written}"));
    }
    for reserved in "'><~|&;*?#()".chars() {
        assert_eq!(
            with(&reserved.to_string()).desktop().unwrap(),
            format!("x \"{reserved}\"")
        );
    }
    for control in ['\0', '\u{1}', '\u{1b}', '\u{7f}'] {
        assert_eq!(
            with(&control.to_string()).desktop(),
            Err(Error::Character(control))
        );
    }
}

#[test]
fn in_a_shell_and_in_a_crontab() {
    for (argument, shell, crontab) in [
        ("", "''", "''"),
        ("a b", "'a b'", "'a b'"),
        ("it's", r"'it'\''s'", r"'it'\''s'"),
        ("%h", "%h", r"\%h"),
        ("a %h", "'a %h'", r"'a '\%'h'"),
        // Two that are together are not read in the same way by all the crons.
        (r"\\a", r"'\\a'", r"'\''\a'"),
        (r"\%", r"'\%'", r"'\'\%''"),
        ("=a", "'=a'", "'=a'"),
        ("~", "'~'", "'~'"),
        ("a#b", "'a#b'", "'a#b'"),
        ("if", "if", "if"),
    ] {
        assert_eq!(with(argument).shell().unwrap(), format!("x {shell}"));
        assert_eq!(with(argument).crontab().unwrap(), format!("x {crontab}"));
    }
    for (program, written) in [
        ("a=b", "'a=b'"),
        ("if", "'if'"),
        ("time", "'time'"),
        // Only in Bash and others.
        ("select", "'select'"),
        ("namespace", "'namespace'"),
        ("iff", "iff"),
    ] {
        assert_eq!(Command::new(program).shell().unwrap(), written);
        assert_eq!(Command::new(program).crontab().unwrap(), written);
    }
    assert_eq!(with("a\nb").shell().unwrap(), "x 'a\nb'");
    assert_eq!(with("a\nb").crontab(), Err(Error::Character('\n')));
    assert_eq!(with("\0").shell(), Err(Error::Character('\0')));

    assert_eq!(with(&"y".repeat(996)).crontab().unwrap().len(), 998);
    assert_eq!(with(&"y".repeat(997)).crontab(), Err(Error::TooLong));
    // They are bytes and not letters, after the escapes.
    assert_eq!(with(&"ñ".repeat(499)).crontab(), Err(Error::TooLong));
    assert_eq!(with(&"%".repeat(499)).crontab(), Err(Error::TooLong));
}

#[test]
fn programs_that_are_not_started() {
    let check = |program: &str| {
        let command = Command::new(program);
        [
            command.systemd(),
            command.desktop(),
            command.crontab(),
            command.shell(),
        ]
        .map(|line| {
            if line == Err(Error::Program) {
                'x'
            } else {
                '.'
            }
        })
    };
    for (program, wrong) in [
        ("", "xxxx"),
        ("/", "xxxx"),
        ("/usr/bin/", "xxxx"),
        ("./a", "xx.."),
        ("a/b", "xx.."),
        ("/a\"b", "x..."),
        ("/a'b", "x..."),
        ("/a\\b", "x..."),
        ("/a\tb", "x..."),
        ("/a=b", ".x.."),
        ("/a%b", ".x.."),
        ("-a", "x..."),
        ("@a", "x..."),
        (":a", "x..."),
        ("+a", "x..."),
        ("!a", "x..."),
        ("|a", "x..."),
        (";", "x..."),
        ("/@a", "...."),
        ("/é ;$`#", "...."),
    ] {
        assert_eq!(String::from_iter(check(program)), wrong, "{program}");
    }
}

#[test]
fn many_arguments_and_raw_ones() {
    let command = Command::new("/bin/kill")
        .args(["-s", "HUP now"])
        .raw_arg("$MAINPID")
        .arg("$MAINPID");
    assert_eq!(
        command.systemd().unwrap(),
        r#"/bin/kill -s "HUP now" $MAINPID $$MAINPID"#
    );
    assert_eq!(
        command.shell().unwrap(),
        "/bin/kill -s 'HUP now' $MAINPID '$MAINPID'"
    );
    // The error of one is the error of all.
    assert_eq!(
        command.arg("\0").arg("b").systemd(),
        Err(Error::Character('\0'))
    );
}

#[test]
fn what_an_error_says() {
    for (error, says) in [
        (Error::Program, "program"),
        (Error::Character('\n'), r"'\n'"),
        (Error::NotUtf8, "UTF-8"),
        (Error::TooLong, "998"),
        (Error::Name, "variable"),
    ] {
        assert!(error.to_string().contains(says), "{error}");
    }
}
