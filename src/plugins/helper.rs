use std::{process::Command, thread};

pub fn execute(cmd: &str, v: &String) -> std::io::Result<()> {
    let cmd = cmd.to_string();
    let mut child = Command::new("sh").env("DISPLAY", v).arg("-c").arg(cmd).spawn()?;
    thread::spawn(move || { let _ = child.wait(); });
    Ok(())
}
