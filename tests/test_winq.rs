use std::path::Path;

use faro_qem::config::{
    DriveConfig, DriveFormat, DriveInterface, SharedFolder, VmConfig, WinqBoot, WinqConfig,
};
use faro_qem::i18n::I18n;
use faro_qem::preflight::validate_winq_media;
use faro_qem::qemu::{build_qemu_args, bundled_winq, create_disk_image, winq_command, UefiFirmware};
use faro_qem::ui::wizard::WizardState;

fn values<'a>(args: &'a [String], flag: &str) -> Vec<&'a str> {
    args.windows(2).filter(|pair| pair[0] == flag).map(|pair| pair[1].as_str()).collect()
}

#[test]
fn previous_winq_profiles_get_capture_and_preferred_resolution_defaults() {
    let profile: WinqConfig =
        serde_json::from_str(r#"{"venus":true,"host_memory_gib":8}"#).unwrap();
    assert!(!profile.usb_tablet);
    assert_eq!(profile.preferred_resolution, (1920, 1080));
    assert_eq!(profile.host_memory_gib, 8);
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
    assert_eq!(values(&args, "-display"), ["sdl,gl=on,grab-mod=rctrl"]);
    assert_eq!(values(&args, "-L"), ["share"]);
    assert_eq!(values(&args, "-chardev"), ["qemu-vdagent,id=vdagent,name=vdagent,clipboard=on,mouse=off"]);
    let devices = values(&args, "-device");
    assert!(devices.contains(&"virtio-vga-gl,blob=on,hostmem=4G,venus=on,xres=1920,yres=1080"));
    assert!(devices.contains(&"virtserialport,chardev=vdagent,id=vdagent,name=com.redhat.spice.0"));
    assert!(devices.contains(&"virtio-sound-pci"));
    assert!(!devices.contains(&"usb-tablet"));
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
    profile.usb_tablet = true;
    profile.preferred_resolution = (2560, 1440);
    profile.shared_folders.push(SharedFolder { path, tag: "shared".into(), security_model: "mapped-xattr".into() });
    vm.display.fullscreen = true;
    let cmd = winq_command(Path::new("backend/bin/qemu-system-x86_64w.exe"), profile);
    assert_eq!(cmd.get_current_dir().unwrap(), Path::new("backend/bin"));
    assert!(cmd.get_envs().any(|(key, value)| key == "WINQ_VAAPI" && value.is_some_and(|v| v == "1")));
    let args = build_qemu_args(&vm, None).unwrap();
    assert!(values(&args, "-device").contains(&"virtio-vga-gl,xres=2560,yres=1440"));
    assert!(values(&args, "-device").contains(&"usb-tablet"));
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

#[test]
fn rejects_empty_installer_and_accepts_efi_only_media_with_uefi() {
    let temp = tempfile::tempdir().unwrap();
    let iso = temp.path().join("Linux UEFI.iso");
    std::fs::write(&iso, []).unwrap();
    let mut wizard = WizardState::opened_winq(temp.path().into());
    wizard.name = "Linux".into();
    wizard.iso = iso.to_string_lossy().into_owned();
    let bios = wizard.take_draft().unwrap();
    let i18n = I18n::default();
    assert!(validate_winq_media(&bios, &i18n).unwrap_err().contains("ISO is empty"));

    let mut image = vec![0; 18 * 2048];
    let descriptor = &mut image[16 * 2048..17 * 2048];
    descriptor[1..6].copy_from_slice(b"CD001");
    descriptor[7..30].copy_from_slice(b"EL TORITO SPECIFICATION");
    descriptor[71..75].copy_from_slice(&17u32.to_le_bytes());
    let catalog = &mut image[17 * 2048..];
    catalog[..2].copy_from_slice(&[1, 0xef]);
    catalog[30..33].copy_from_slice(&[0x55, 0xaa, 0x88]);
    std::fs::write(&iso, &image).unwrap();
    assert!(validate_winq_media(&bios, &i18n).unwrap_err().contains("requires UEFI"));

    wizard.set_uefi(true);
    let uefi = wizard.take_draft().unwrap();
    assert!(validate_winq_media(&uefi, &i18n).is_ok());
    assert!(build_qemu_args(&uefi, None).is_err());
    let firmware = UefiFirmware {
        code: temp.path().join("edk2-x86_64-code.fd"),
        vars_template: temp.path().join("edk2-i386-vars.fd"),
    };
    let args = build_qemu_args(&uefi, Some(&firmware)).unwrap();
    assert_eq!(values(&args, "-machine"), ["q35,accel=whpx"]);
    assert_eq!(values(&args, "-display"), ["sdl,gl=on,grab-mod=rctrl"]);
    let drives = values(&args, "-drive");
    assert!(drives.iter().any(|arg| arg.starts_with("if=pflash,format=raw,unit=0,readonly=on,file=")));
    assert!(drives.iter().any(|arg| arg.starts_with("if=pflash,format=raw,unit=1,file=") && arg.ends_with("-nvram.fd")));

    // A hybrid catalog with a BIOS entry still boots with the default firmware.
    image[17 * 2048 + 64..17 * 2048 + 68].copy_from_slice(&[0x91, 0x00, 1, 0]);
    image[17 * 2048 + 96] = 0x88;
    std::fs::write(&iso, image).unwrap();
    assert!(validate_winq_media(&bios, &i18n).is_ok());
}
