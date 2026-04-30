use clap::{Parser, Subcommand};
use security_framework::passwords::{get_generic_password, set_generic_password};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Parser)]
#[command(name = "pinentry-keychain", about = "macOS Keychain-backed pinentry for gpg-agent")]
struct Cli {
    #[command(subcommand)]
    command: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Save the YubiKey PIN to the Keychain and wire up ~/.gnupg/gpg-agent.conf
    Install,
}

fn fetch_pin() -> Result<String, Box<dyn std::error::Error>> {
    let bytes = get_generic_password("gpg-pin", "gpg")?;
    Ok(String::from_utf8(bytes)?)
}

fn handle<W: Write>(out: &mut W, line: &str) -> io::Result<bool> {
    let cmd = line.split_whitespace().next().unwrap_or("");
    match cmd {
        "GETPIN" => match fetch_pin() {
            Ok(pin) => {
                writeln!(out, "D {}", pin)?;
                writeln!(out, "OK")?;
            }
            Err(e) => writeln!(out, "ERR 83886179 keychain: {}", e)?,
        },
        "BYE" => {
            writeln!(out, "OK closing connection")?;
            return Ok(true);
        }
        "" => {}
        _ => writeln!(out, "OK")?,
    }
    out.flush()?;
    Ok(false)
}

fn run_pinentry() -> io::Result<()> {
    let stdin = io::stdin();
    let mut out = io::stdout().lock();
    writeln!(out, "OK Greetings from pinentry-keychain")?;
    out.flush()?;
    for line in stdin.lock().lines() {
        if handle(&mut out, &line?)? {
            break;
        }
    }
    Ok(())
}

fn install() -> Result<(), Box<dyn std::error::Error>> {
    let exe = std::env::current_exe()?;
    println!("Pinentry binary: {}", exe.display());
    let pin = rpassword::prompt_password("YubiKey PIN: ")?;
    set_generic_password("gpg-pin", "gpg", pin.as_bytes())?;
    println!("PIN saved.");
    write_gpg_agent_conf(&exe)?;

    let status = Command::new("gpgconf").args(["--kill", "gpg-agent"]).status()?;
    if !status.success() {
        return Err(format!("`gpgconf --kill gpg-agent` exited with {status}").into());
    }
    println!("Reloaded gpg-agent.");
    Ok(())
}

fn write_gpg_agent_conf(exe: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let home = std::env::var("HOME")?;
    let path = PathBuf::from(home).join(".gnupg/gpg-agent.conf");
    std::fs::create_dir_all(path.parent().unwrap())?;

    let existing = std::fs::read_to_string(&path).unwrap_or_default();
    let kept: Vec<&str> = existing
        .lines()
        .filter(|l| l.split_whitespace().next() != Some("pinentry-program"))
        .collect();

    let mut out = kept.join("\n").trim_end().to_string();
    if !out.is_empty() {
        out.push('\n');
    }
    out.push_str(&format!("pinentry-program {}\n", exe.display()));
    std::fs::write(&path, out)?;
    println!("Updated {}", path.display());
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().nth(1).as_deref() == Some("install") {
        let _ = Cli::parse();
        install()?;
    } else {
        run_pinentry()?;
    }
    Ok(())
}
