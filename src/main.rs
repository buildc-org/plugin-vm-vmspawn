use plugin_vm_common::{
    announce_ssh, credentials, DiskKind, Error, Runner, SecureBoot, Settings, State, Ui,
};
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    plugin_vm_common::main(boot)
}

fn boot(settings: &Settings, state: &State, runner: &Runner, ui: &mut Ui) -> Result<(), Error> {
    let mut vmspawn = command(settings)?;
    for (at, (name, value)) in credentials(settings, runner, ui)?.into_iter().enumerate() {
        let file = runner.step(|| Ok(state.write(&format!("credential-{at}"), &value)?))?;
        vmspawn.arg(format!("--load-credential={name}:{}", file.display()));
    }
    announce_ssh(settings, ui)?;
    vmspawn.arg("-i").arg(&settings.image);
    runner.run(&mut vmspawn)
}

fn command(settings: &Settings) -> Result<Command, Error> {
    let mut vmspawn = Command::new("systemd-vmspawn");
    vmspawn
        .args([
            "--register=no",
            "--vsock=no",
            "--pass-ssh-key=no",
            "--ephemeral",
            "--console=gui",
            "--cpus=4",
        ])
        .arg(format!("--ram={}", settings.ram))
        .arg("--machine=buildc-vm");
    vmspawn.arg(match settings.secureboot {
        SecureBoot::Off => "--secure-boot=no",
        SecureBoot::Microsoft => {
            "--firmware=/usr/share/qemu/firmware/31-edk2-ovmf-2m-raw-x64-sb-enrolled.json"
        }
        SecureBoot::Setup => "--firmware=/usr/share/qemu/firmware/41-edk2-ovmf-2m-raw-x64-sb.json",
    });
    match settings.tpm {
        true => vmspawn.args(["--tpm=yes", "--tpm-state=off"]),
        false => vmspawn.arg("--tpm=no"),
    };
    match settings.disk_kind() {
        Some(DiskKind::Qcow2) => vmspawn.arg("--image-format=qcow2"),
        Some(DiskKind::Raw) => vmspawn.arg("--image-format=raw"),
        Some(DiskKind::Iso) => {
            return Err(Error::Failed(
                "the vmspawn backend boots no installer ISO. Pass --boot=qemu".into(),
            ))
        }
        None => {
            return Err(Error::Failed(format!(
                "{} is no .qcow2 or .raw file",
                settings.image
            )))
        }
    };
    // systemd-vmspawn has no option that forwards a host port.
    vmspawn.env(
        "SYSTEMD_VMSPAWN_QEMU_EXTRA",
        "-nic user,model=virtio-net-pci,hostfwd=tcp::2222-:22",
    );
    Ok(vmspawn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use plugin_vm_common::Value;

    fn settings(pairs: &[(&str, Value)]) -> Settings {
        let options = pairs
            .iter()
            .map(|(name, value)| (name.to_string(), value.clone()))
            .collect();
        Settings::read(&options, None).expect("the test sends valid options")
    }

    fn said(command: &Command) -> Vec<String> {
        command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn setup_mode_boots_the_firmware_with_empty_keys_and_a_tpm_keeps_no_state() {
        let settings = settings(&[
            ("image", Value::from("out/web/disk.raw")),
            ("ram", Value::from("8G")),
            ("secureboot", Value::from("setup")),
            ("tpm", Value::Bool(true)),
        ]);
        let args = said(&command(&settings).expect("a raw disk boots"));
        for wanted in [
            "--firmware=/usr/share/qemu/firmware/41-edk2-ovmf-2m-raw-x64-sb.json",
            "--tpm=yes",
            "--tpm-state=off",
            "--image-format=raw",
        ] {
            assert!(
                args.iter().any(|arg| arg == wanted),
                "{wanted} missing from {args:?}"
            );
        }
    }

    #[test]
    fn an_installer_iso_is_refused() {
        let settings = settings(&[
            ("image", Value::from("out/web/install.iso")),
            ("ram", Value::from("8G")),
        ]);
        assert!(command(&settings).is_err());
    }
}
