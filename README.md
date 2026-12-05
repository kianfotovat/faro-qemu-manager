# FARO QEMU Manager with WINQ-EMU

Run GPU-accelerated Linux VMs on a Windows PC. [FARO QEMU Manager](https://github.com/RayTrunk/faro-qemu-manager) provides the Rust and egui interface for the VM library, storage, hardware and power controls. The customized [WINQ-EMU Alpha 10](https://github.com/kianfotovat/winq-emu) backend runs the guest in a separate native SDL window.

## Download and requirements

Download `FARO-QEMU-MANAGER-<version>-WINQ-EMU-portable.zip` from the [FARO releases](https://github.com/kianfotovat/faro-qemu-manager/releases) or a successful [Windows build](https://github.com/kianfotovat/faro-qemu-manager/actions/workflows/windows.yml). Extract the entire ZIP to a writable folder and launch `faro-qem.exe`. Keep `WINQ-EMU/bin` beside the frontend as supplied. `SHA256SUMS.txt` contains the portable ZIP checksum.

- Windows 10 22H2 or Windows 11 on an x64 PC. Windows Hypervisor Platform (WHPX) and CPU virtualization support are required. Enable the Windows Hypervisor Platform feature and restart if it is disabled.
- Use a GPU and Windows driver supported by WINQ-EMU, with hardware OpenGL and Vulkan support for Venus. The **Display** tab offers VirGL-only operation.
- Use a bootable x86-64 Linux ISO. A current Linux kernel with VirtIO GPU support and a recent Mesa release are recommended for graphics.

FARO discovers the backend beside the executable. The portable marker keeps the VM library and settings in `FARO-Data`. VM folders default to that tree, and you can choose a separate folder for each VM. Back up the library and the VM folders together. If you move the package, update any VM paths whose locations changed.

## Install Linux

1. Click **New VM**, browse to the local installation ISO, and enter a name.
2. Choose a storage location, CPU cores, memory and virtual disk capacity. The default firmware is BIOS. Choose **UEFI** for UEFI-only installers such as the PikaOS Nest KDE `26.08.20-4` ISO. Click **Create**. FARO saves the VM and creates its QCOW2 disk.
3. Select **Launch VM** and install Linux in the SDL window. The VM starts with the installation media first in its boot order.
4. Shut down the VM. In **Storage**, select **Eject** next to the ISO and click **Save**. Launch the VM again to boot its installed disk.

## Manage VMs

- **System** changes CPU cores, RAM and firmware. The WINQ-EMU profile uses x86-64 Q35, the host CPU model and WHPX. Use the same firmware after installation. The default SeaBIOS mode avoids the Vulkan timing issue WINQ-EMU documents for EFI. Choose UEFI when your installer requires it.
- **Storage** creates and attaches additional disks, changes their controller or boot priority, and mounts or ejects ISOs while the VM is stopped. **Grow disk** shows the current QCOW2 capacity and asks you to confirm a larger size. Extend the guest partition and filesystem afterward.
- **Display** starts with Venus and VirGL enabled, 4 GiB of GPU host memory and native SDL output. Clear **Venus Vulkan acceleration** to use VirGL OpenGL. WINQ-EMU advertises the host refresh rate at the **Preferred guest resolution**, which defaults to 1920 × 1080. Set your desired high-refresh resolution in FARO and restart the VM. Fallback modes in the guest can offer only 60 Hz.
- **Input** starts in click-to-capture mode. Click in the SDL window for mouse and keyboard input and press **Right Ctrl+G** to release. In fullscreen, press **Right Ctrl+F** first. **Seamless USB tablet pointer** enables automatic edge release in windowed mode.
- **Audio, clipboard, 9p shares and experimental GPU video decoding** are per-VM settings.
- **Clipboard** requires `spice-vdagent` running in the Linux desktop session. The backend bridge supports X11 and XWayland. Native Wayland behavior depends on the compositor and its clipboard bridge.
- **Shared folders** export the selected host directory to the guest. Use `mapped-xattr` for NTFS directories. After creating `/mnt/shared` inside Linux, mount the folder by tag with `sudo mount -t 9p -o trans=virtio,version=9p2000.L shared1 /mnt/shared`.
- **Network** defaults to VirtIO user-mode NAT. FARO also supports port forwarding and custom network configuration.
- **Power controls** provide graceful shutdown, pause, resume and reset when QMP is available. For a graceful restart, reboot from Linux or shut down and launch again. FARO can reconnect to live VMs through each VM's loopback QMP listener and UUID. Use **Console** or the VM's `console.log` for startup diagnostics.
- **Library** supports renaming, duplication, and removing entries with optional deletion of the VM folder. Shut down guests before copying or changing their disks. If a duplicate references an image outside the configured VM storage, FARO reports the shared reference. Attach a separate copy before using both guests.

## Troubleshooting

- If the runtime is reported missing, extract the full ZIP. The frontend-only artifact is intended for development. Existing generic VMs can use a QEMU directory chosen in **Settings**.
- If WHPX initialization fails, check that CPU virtualization and Windows Hypervisor Platform are enabled. Reboot after enabling the Windows feature.
- On a Windows 10 host, the WINQ-EMU BIOS profile uses QEMU's interrupt controller to prevent the installer boot menu from freezing. WHPX CPU virtualization and accelerated SDL graphics stay enabled.
- If the guest boots but Vulkan applications fail, check the host GPU driver and guest Mesa version, then try VirGL-only mode.
- If Linux returns to the installer after reboot, stop the VM and eject the ISO, or select **Virtual disks first** in **Storage**.
- If an installation ISO fails the media check, select the complete download. For UEFI-only media, choose **System → Firmware → UEFI** while the VM is stopped.
- Use one FARO window per library. Generic QEMU templates and the upstream MSI script remain available for separate QEMU installations. The integrated distribution is the portable ZIP.

## Build and backend provenance

In GitHub, open **Actions**, select **Build FARO for Windows**, and use **Run workflow**. The Windows runner compiles and tests FARO and saves the frontend artifact. A separate job downloads and verifies the pinned runtime, tests available devices, QCOW2 creation and growth, and loopback QMP, then uploads the full ZIP. Select **Compile and test the frontend only** to skip the backend download and packaging. Normal builds require no private backend credentials or local toolchain. [Build workflow](https://github.com/kianfotovat/faro-qemu-manager/actions/workflows/windows.yml)

The runtime comes from WINQ-EMU Alpha 10, QEMU 11.0.0 and the matching virglrenderer from workflow run `47547670301`. FARO reuses the compiled binaries and includes the SDL3 dependency installed during that run. The pin records the source revisions, artifact IDs and checksums. The backend release provides the reusable archive and corresponding source. [Backend pin](https://github.com/kianfotovat/faro-qemu-manager/blob/master/packaging/winq-backend.json) · [Build and license information](https://github.com/kianfotovat/faro-qemu-manager/blob/master/packaging/WINQ-EMU-SOURCE.md) · [Backend release](https://github.com/kianfotovat/faro-qemu-manager/releases/tag/winq-emu-alpha10-47547670301)

Physical validation is still needed for Windows 10 22H2 and Windows 11 guest installation, WHPX on the target hardware, Venus and VirGL rendering, 165 Hz presentation, bidirectional clipboard, shared folder transfers and experimental video decoding.

## Licence

Copyright (C) R.Trunk 2026.

FARO may be redistributed and modified under version 3 of the GNU General Public License. It is provided without any warranty, including the implied warranties of merchantability and fitness for a particular purpose. WINQ-EMU and its bundled components carry their own licenses in the runtime distribution. [FARO license](LICENSE) · [WINQ-EMU corresponding source and notices](packaging/WINQ-EMU-SOURCE.md)
