//! The user's editor on a private file: `$VISUAL`, `$EDITOR`, else `nano`
//! when installed, else `vi`. Used to write a flow or a role, and the
//! request of `hedy do` when none was given.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use hedy_core::tr;

/// A private file for the editor, removed when dropped.
struct Draft(PathBuf);

impl Draft {
    fn new(text: &str, extension: &str) -> Result<Self> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.subsec_nanos());
        let name = format!("hedy-{}-{nanos}.{extension}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options
            .open(&path)
            .with_context(|| path.display().to_string())?;
        file.write_all(text.as_bytes())?;
        Ok(Self(path))
    }
}

impl Drop for Draft {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Whether `program` is on the `PATH`.
fn installed(program: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join(program).is_file()))
}

/// The editor command, read by the shell as git does (`code --wait`, a
/// quoted path).
fn editor() -> String {
    std::env::var("VISUAL")
        .or_else(|_| std::env::var("EDITOR"))
        .ok()
        .filter(|e| !e.trim().is_empty())
        .unwrap_or_else(|| if installed("nano") { "nano" } else { "vi" }.to_owned())
}

/// Opens `text` in the editor (a file ending in `.extension`) and returns
/// what was saved. When the output goes elsewhere (`hedy do --json | jq`),
/// the editor still draws on the terminal (`/dev/tty`).
pub(crate) fn edit(text: &str, extension: &str) -> Result<String> {
    let editor = editor();
    let draft = Draft::new(text, extension)?;
    let mut command = Command::new("sh");
    command
        .arg("-c")
        .arg(format!("{editor} \"$@\""))
        .arg("editor")
        .arg(&draft.0);
    if !std::io::IsTerminal::is_terminal(&std::io::stdout())
        && let Ok(tty) = File::options().read(true).write(true).open("/dev/tty")
    {
        command
            .stdin(Stdio::from(tty.try_clone()?))
            .stdout(Stdio::from(tty.try_clone()?))
            .stderr(Stdio::from(tty));
    }
    let status = command
        .status()
        .with_context(|| tr!("no se pudo abrir {editor}", "could not open {editor}"))?;
    if !status.success() {
        bail!(
            "{}",
            tr!(
                "el editor terminó con un error; no se guardó nada",
                "the editor ended with an error; nothing was saved"
            )
        );
    }
    Ok(std::fs::read_to_string(&draft.0)?)
}
