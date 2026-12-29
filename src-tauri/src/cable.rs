//! Downloads VB-Cable from its maker's site and installs it.
//!
//! PowerShell does the download, as in `firewall`. The installer must carry a valid signature
//! from VB-Audio's author before it is started, because it runs as administrator.

use std::process::Stdio;
use std::time::Duration;

use tauri::{AppHandle, Manager};

use crate::firewall::powershell;
use crate::state::{emit_state, emit_toast, lock, Ctx};

const INSTALL_SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$dir = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid())
$code = 2
try {
    New-Item -ItemType Directory $dir | Out-Null
    [Net.ServicePointManager]::SecurityProtocol = 'Tls12'
    Invoke-WebRequest -UseBasicParsing -TimeoutSec 120 -OutFile "$dir\cable.zip" `
        'https://download.vb-audio.com/Download_CABLE/VBCABLE_Driver_Pack46.zip'
    $code = 3
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [IO.Compression.ZipFile]::ExtractToDirectory("$dir\cable.zip", "$dir\cable")
    $setup = "$dir\cable\VBCABLE_Setup_x64.exe"
    $sig = Get-AuthenticodeSignature -LiteralPath $setup
    if ($sig.Status -ne 'Valid' -or $sig.SignerCertificate.Subject -notmatch '^CN=BUREL VINCENT\b') { throw 'signature' }
    $code = 4
    if (-not $env:SB_CABLE_DRY_RUN) {
        Start-Process $setup -ArgumentList '-i','-h' -WorkingDirectory "$dir\cable" -Verb RunAs -Wait
    }
    $code = 0
} catch {
} finally {
    Remove-Item -Recurse -Force -LiteralPath $dir -ErrorAction SilentlyContinue
}
exit $code
"#;

/// Blocks until the installer has finished or the user has refused the administrator prompt.
fn install(dry_run: bool) -> Result<(), &'static str> {
    let mut cmd = powershell();
    if dry_run {
        cmd.env("SB_CABLE_DRY_RUN", "1");
    }
    let status = cmd
        .args(["-Command", INSTALL_SCRIPT])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    match status.ok().and_then(|s| s.code()) {
        Some(0) => Ok(()),
        Some(2) => Err("Could not download VB-Cable. Check your internet connection and try again in Settings"),
        Some(3) => Err("The VB-Cable download was damaged or not signed by its maker, so it was not installed"),
        Some(4) => Err("VB-Cable was not installed. You can try again in Settings"),
        _ => Err("Could not start the VB-Cable installer"),
    }
}

/// Installs VB-Cable on its own thread, then selects it as the virtual mic. Does nothing if
/// an install is already running.
pub fn spawn_setup(app: &AppHandle) {
    {
        let ctx = app.state::<Ctx>();
        let mut a = lock(&ctx.shared);
        if a.installing_cable {
            return;
        }
        a.installing_cable = true;
        a.config.devices.cable_offered = true;
        a.mark_dirty();
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let ctx = app.state::<Ctx>();
        emit_state(&app, &ctx);
        let result = install(false).map(|()| wait_for_cable(&ctx));
        lock(&ctx.shared).installing_cable = false;
        emit_state(&app, &ctx);
        match result {
            Ok(true) => emit_toast(&app, "info", "Virtual mic is ready. Pick CABLE Output as the microphone in Discord or your game"),
            Ok(false) => emit_toast(&app, "warn", "VB-Cable is installed but Windows does not list it yet. Restart your PC to finish"),
            Err(e) => emit_toast(&app, "error", e),
        }
    });
}

/// Windows can take a few seconds to list the new device.
fn wait_for_cable(ctx: &Ctx) -> bool {
    for _ in 0..10 {
        if lock(&ctx.shared).use_cable() {
            return true;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "downloads VB-Cable; checks it but does not install it"]
    fn download_is_signed() {
        assert_eq!(install(true), Ok(()));
    }
}
