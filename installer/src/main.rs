// SPDX-License-Identifier: GPL-3.0-only
// Copyright © 2026 ERIS contributors

mod installation;
mod rootfs;
mod settings_confirmation;
mod smack_override;
mod system_popup;

use std::error::Error;
use std::fs;
use std::io;
use std::path::Path;
use std::process::{self, Command};

const ROOT: &str = "/";
const USB_MEDIA_ROOT: &str = "/media/usb";
const SYNC: &str = "/bin/sync";

type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

fn main() {
    if let Err(error) = run() {
        eprintln!("error={error}");
        process::exit(1);
    }
}

fn run() -> Result<()> {
    report_start();

    if !system_popup::confirm_install()? {
        report("installation-declined");
        return Ok(());
    }

    let _progress_connection = system_popup::show_progress()?;
    report("installation-confirmed");

    let root = Path::new(ROOT);
    let writable_root = rootfs::WritableRoot::acquire()?;
    report("root-writable");

    installation::install(root)?;
    report("runtime-installed");

    smack_override::apply(root)?;
    report("smack-override-applied");

    settings_confirmation::apply(root)?;
    report("settings-confirmation-applied");

    installation::enable_runtime_service(root)?;
    writable_root.restore()?;
    report("installation-complete");

    disable_payload()?;
    report("payload-disabled");

    sync_filesystem()?;
    reboot()?;

    Ok(())
}

fn report_start() {
    eprintln!("version={}", env!("CARGO_PKG_VERSION"));

    match fs::read_to_string("/proc/self/attr/current") {
        Ok(subject) => eprintln!("installer_smack_subject={}", subject.trim()),
        Err(error) => eprintln!("installer_smack_subject=unavailable ({error})"),
    }

    report("installer-started");
}

fn report(stage: &str) {
    eprintln!("stage={stage}");
}

fn disable_payload() -> io::Result<()> {
    for mount in procfs::mounts().map_err(io::Error::other)? {
        let mount_point = Path::new(&mount.fs_file);

        if !mount_point.starts_with(USB_MEDIA_ROOT) {
            continue;
        }

        let source = mount_point.join("VarUpgrade");
        let destination = mount_point.join("VarUpgrade.done");

        match fs::rename(&source, &destination) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }

    Ok(())
}

fn sync_filesystem() -> io::Result<()> {
    let status = Command::new(SYNC).status()?;

    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "sync exited with {status} while flushing filesystem writes"
        )))
    }
}

fn reboot() -> Result<()> {
    zbus::block_on(async {
        let connection = zbus::Connection::system().await?;
        let proxy = zbus::Proxy::new(
            &connection,
            "com.lge.car.micom",
            "/Ihu",
            "com.lge.car.micom.ihu",
        )
        .await?;

        let payload = vec![0_u8, 0_u8];

        proxy
            .call_method("SetHWPeripheralReset", &(payload))
            .await?;

        Ok(())
    })
}
