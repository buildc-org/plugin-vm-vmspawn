# plugin-vm-vmspawn

plugin-vm-vmspawn is the program of the `vmspawn` backend of buildc's `vm` plugin. It boots a disk image with systemd-vmspawn in a viewer window.

The backend's manifest and image live in the [buildc library](https://github.com/buildc-org/library/tree/main/plugins/vm/vmspawn). This repository releases the program that the image installs. The program reads the `vm` plugin's interface through [plugin-vm-common](https://github.com/buildc-org/plugin-vm-common).

## How buildc runs it

buildc runs it in the `vm-vmspawn` plugin image. The program reads its options from buildc's first line on its standard input and speaks buildc's plugin protocol from then on. Its tools are systemd-vmspawn and openssl. They write their output to the program's standard error. If the user cancels, then the program stops the running tool. It undoes the changes of the run before it exits.

## Working on it

    ./lint.sh          formatting, the dependency policy, clippy and the tests
    ./lint.sh --fix    format

A release is a `v<version>` tag that matches the version in `Cargo.toml`. It publishes a static musl build for `x86_64` and `aarch64` with its checksum, its SBOM and its provenance.
