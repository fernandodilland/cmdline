//! The files that a program could write to start on its own, for a folder with a space.

use cmdline::{Command, systemd};

fn main() -> Result<(), cmdline::Error> {
    let command = Command::new("/home/ana/My Apps/tick")
        .arg("--fmt=%H:%M")
        .args(["--price", "$5"]);

    println!("[Service]");
    println!("WorkingDirectory={}", systemd::value("/home/ana/My Apps")?);
    println!(
        "Environment={}",
        systemd::environment("TITLE", "100% mine")?
    );
    println!(
        "EnvironmentFile={}",
        systemd::environment_file("/home/ana/My Apps/[prod].env")?
    );
    println!("ExecStart={}", command.systemd()?);
    println!(
        "ExecReload={}",
        Command::new("/bin/kill")
            .arg("-HUP")
            .raw_arg("$MAINPID")
            .systemd()?
    );

    println!("\n[Desktop Entry]");
    println!("Exec={}", command.desktop()?);

    println!("\n# crontab");
    println!("0 7 * * * {}", command.crontab()?);

    println!("\n# sh");
    println!("{}", command.shell()?);

    println!();
    for program in ["/home/ana/a%b", "bin/tick"] {
        let command = Command::new(program);
        match command.desktop() {
            Ok(line) => println!("Exec={line}"),
            Err(error) => println!("{program}: {error}"),
        }
    }
    Ok(())
}
