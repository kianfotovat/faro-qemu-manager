use std::path::Path;

use faro_qem::config::{DriveConfig, DriveFormat, DriveInterface, SharedFolder, VmConfig, WinqBoot};
use faro_qem::qemu::{build_qemu_args, bundled_winq, create_disk_image, winq_command};
use faro_qem::ui::wizard::WizardState;

fn values<'a>(args: &'a [String], flag: &str) -> Vec<&'a str> {
    args.windows(2).filter(|pair| pair[0] == flag).map(|pair| pair[1].as_str()).collect()
}

#[test]
fn accelerated_wizard_preserves_launcher_contract_and_boot_order() {
    let temp = tempfile::tempdir().unwrap();
    let iso = temp.path().join("Linux, installer.iso");
    std::fs::write(&iso, []).unwrap();
    let mut wizard = WizardState::opened_winq(temp.path().into());
    wizard.name = "Linux".into();
    wizard.iso = iso.display().to_string();
    assert!(wizard.why_not_create().is_none());
    let mut vm = wizard.take_draft().unwrap();
    vm.drives[0].path = temp.path().join("disk.qcow2");
    vm.drives.push(DriveConfig {
        path: temp.path().join("second.qcow2"),
        format: DriveFormat::Qcow2,
        interface: DriveInterface::VirtIO,
        boot_index: Some(0),
    });
    let args = build_qemu_args(&vm, None).unwrap();
    assert_eq!(values(&args, "-machine"), ["q35,accel=whpx"]);
    assert_eq!(values(&args, "-cpu"), ["host"]);
    assert_eq!(values(&args, "-vga"), ["none"]);
    assert_eq!(values(&args, "-display"), ["sdl,gl=on"]);
    assert_eq!(values(&args, "-L"), ["share"]);
    assert_eq!(values(&args, "-chardev"), ["qemu-vdagent,id=vdagent,name=vdagent,clipboard=on"]);
    let devices = values(&args, "-device");
    assert!(devices.contains(&"virtio-vga-gl,blob=on,hostmem=4G,venus=on"));
    assert!(devices.contains(&"virtserialport,chardev=vdagent,id=vdagent,name=com.redhat.spice.0"));
    assert!(devices.contains(&"virtio-sound-pci"));
    assert!(devices.contains(&"ide-cd,drive=faro-cdrom-0,bus=ide.0,unit=0,bootindex=0"));
    assert!(devices.contains(&"virtio-blk-pci,drive=faro-drive-1,bootindex=1"));
    assert!(values(&args, "-drive").iter().any(|drive| drive.contains("Linux,, installer.iso")));

    vm.cdroms.clear();
    vm.winq.as_mut().unwrap().boot = WinqBoot::DiskFirst;
    let after_eject = build_qemu_args(&vm, None).unwrap();
    let devices = values(&after_eject, "-device");
    assert!(devices.contains(&"virtio-blk-pci,drive=faro-drive-1,bootindex=0"));
    assert!(!devices.iter().any(|arg| arg.starts_with("ide-cd")));
    let persisted: VmConfig = serde_json::from_str(&serde_json::to_string(&vm).unwrap()).unwrap();
    assert_eq!(persisted, vm);

    vm.extra_args = "-qmp tcp:0.0.0.0:4444,server=on,wait=off".into();
    assert!(build_qemu_args(&vm, None).unwrap_err().contains("monitor"));
}

#[test]
fn virgl_only_and_optional_integrations_follow_the_profile() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("My, Share");
    std::fs::create_dir(&path).unwrap();
    let mut vm = VmConfig::new_winq("VirGL");
    let profile = vm.winq.as_mut().unwrap();
    profile.venus = false;
    profile.clipboard = false;
    profile.video_decode = true;
    profile.shared_folders.push(SharedFolder { path, tag: "shared".into(), security_model: "mapped-xattr".into() });
    vm.display.fullscreen = true;
    let cmd = winq_command(Path::new("backend/bin/qemu-system-x86_64w.exe"), profile);
    assert_eq!(cmd.get_current_dir().unwrap(), Path::new("backend/bin"));
    assert!(cmd.get_envs().any(|(key, value)| key == "WINQ_VAAPI" && value.is_some_and(|v| v == "1")));
    let args = build_qemu_args(&vm, None).unwrap();
    assert!(values(&args, "-device").contains(&"virtio-vga-gl"));
    assert!(values(&args, "-device").contains(&"virtio-9p-pci,fsdev=fsdev0,mount_tag=shared"));
    assert!(values(&args, "-fsdev")[0].contains("My,, Share"));
    assert!(values(&args, "-chardev").is_empty());
    assert!(args.iter().any(|arg| arg == "-full-screen"));
}

#[test]
fn runtime_detection_requires_the_bundled_layout_and_disk_creation_never_replaces_files() {
    let temp = tempfile::tempdir().unwrap();
    let runtime = temp.path().join("WINQ-EMU").join("bin");
    std::fs::create_dir_all(runtime.join("share")).unwrap();
    for file in ["qemu-system-x86_64w.exe", "qemu-img.exe", "SDL2.dll", "SDL3.dll", "libvirglrenderer-1.dll", "libspice-server-1.dll"] {
        std::fs::write(runtime.join(file), []).unwrap();
    }
    assert_eq!(bundled_winq(temp.path()), None);
    std::fs::write(runtime.join("share/bios-256k.bin"), []).unwrap();
    assert_eq!(bundled_winq(temp.path()), Some(runtime.clone()));
    let disk = temp.path().join("existing.qcow2");
    std::fs::write(&disk, b"existing VM disk").unwrap();
    assert!(create_disk_image(&runtime.join("qemu-img.exe"), &disk, DriveFormat::Qcow2, 1).is_err());
    assert_eq!(std::fs::read(&disk).unwrap(), b"existing VM disk");
}
