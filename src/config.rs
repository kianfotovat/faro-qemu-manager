use serde::{Deserialize, Serialize};
use std::fmt;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use uuid::Uuid;

/// Supported CPU architectures for QEMU emulation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Arch {
    #[serde(rename = "x86_64", alias = "X86_64")]
    #[default]
    X86_64,
    #[serde(rename = "i386", alias = "I386")]
    I386,
    #[serde(rename = "aarch64", alias = "Aarch64")]
    Aarch64,
    #[serde(rename = "riscv64", alias = "Riscv64")]
    Riscv64,
    #[serde(rename = "arm", alias = "Arm")]
    Arm,
}

impl Arch {
    pub fn as_str(&self) -> &'static str {
        match self {
            Arch::X86_64 => "x86_64",
            Arch::I386 => "i386",
            Arch::Aarch64 => "aarch64",
            Arch::Riscv64 => "riscv64",
            Arch::Arm => "arm",
        }
    }

    pub fn qemu_binary_suffix(&self) -> &'static str {
        self.as_str()
    }

    pub fn default_machine(&self) -> &'static str {
        match self {
            Arch::X86_64 | Arch::I386 => "q35",
            Arch::Aarch64 | Arch::Arm | Arch::Riscv64 => "virt",
        }
    }

    pub fn default_cpu(&self) -> &'static str {
        match self {
            Arch::X86_64 | Arch::I386 => "max",
            Arch::Aarch64 => "max",
            Arch::Riscv64 => "rv64",
            Arch::Arm => "cortex-a15",
        }
    }

    pub fn all() -> &'static [Arch] {
        &[
            Arch::X86_64,
            Arch::I386,
            Arch::Aarch64,
            Arch::Riscv64,
            Arch::Arm,
        ]
    }
}

impl fmt::Display for Arch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Hardware accelerators supported across operating systems
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Accelerator {
    #[serde(rename = "auto", alias = "Auto")]
    #[default]
    Auto,
    #[serde(rename = "whpx", alias = "WHPX")]
    WHPX,
    #[serde(rename = "haxm", alias = "HAXM")]
    HAXM,
    #[serde(rename = "kvm", alias = "KVM")]
    KVM,
    #[serde(rename = "tcg", alias = "TCG")]
    TCG,
}

impl Accelerator {
    pub fn as_str(&self) -> &'static str {
        match self {
            Accelerator::Auto => "auto",
            Accelerator::WHPX => "whpx",
            Accelerator::HAXM => "haxm",
            Accelerator::KVM => "kvm",
            Accelerator::TCG => "tcg",
        }
    }

    pub fn all() -> &'static [Accelerator] {
        &[
            Accelerator::Auto,
            Accelerator::WHPX,
            Accelerator::HAXM,
            Accelerator::KVM,
            Accelerator::TCG,
        ]
    }
}

impl fmt::Display for Accelerator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Disk image formats supported by QEMU
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DriveFormat {
    #[serde(rename = "qcow2", alias = "Qcow2")]
    #[default]
    Qcow2,
    #[serde(rename = "raw", alias = "Raw")]
    Raw,
    #[serde(rename = "vmdk", alias = "Vmdk")]
    Vmdk,
}

impl DriveFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            DriveFormat::Qcow2 => "qcow2",
            DriveFormat::Raw => "raw",
            DriveFormat::Vmdk => "vmdk",
        }
    }

    pub fn all() -> &'static [DriveFormat] {
        &[DriveFormat::Qcow2, DriveFormat::Raw, DriveFormat::Vmdk]
    }
}

impl fmt::Display for DriveFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Interface bus types for virtual drives
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DriveInterface {
    #[serde(rename = "virtio", alias = "VirtIO")]
    #[default]
    VirtIO,
    #[serde(rename = "ide", alias = "Ide")]
    Ide,
    #[serde(rename = "sata", alias = "Sata")]
    Sata,
    #[serde(rename = "nvme", alias = "Nvme")]
    Nvme,
    #[serde(rename = "scsi", alias = "Scsi")]
    Scsi,
}

impl DriveInterface {
    pub fn as_str(&self) -> &'static str {
        match self {
            DriveInterface::VirtIO => "virtio",
            DriveInterface::Ide => "ide",
            DriveInterface::Sata => "sata",
            DriveInterface::Nvme => "nvme",
            DriveInterface::Scsi => "scsi",
        }
    }

    pub fn all() -> &'static [DriveInterface] {
        &[
            DriveInterface::VirtIO,
            DriveInterface::Ide,
            DriveInterface::Sata,
            DriveInterface::Nvme,
            DriveInterface::Scsi,
        ]
    }
}

impl fmt::Display for DriveInterface {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Drive configuration attached to a virtual machine
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DriveConfig {
    pub path: PathBuf,
    pub format: DriveFormat,
    pub interface: DriveInterface,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boot_index: Option<u32>,
}

/// User-mode networking port forwarding rule
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PortForwardRule {
    pub host_port: u16,
    pub guest_port: u16,
    #[serde(default = "default_proto")]
    pub proto: String,
}

fn default_proto() -> String {
    "tcp".to_string()
}

/// Network interface configuration
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkConfig {
    #[serde(default = "default_net_backend")]
    pub backend: String,
    #[serde(default = "default_nic_model")]
    pub nic_model: String,
    #[serde(default)]
    pub port_forwards: Vec<PortForwardRule>,
}

fn default_net_backend() -> String {
    "user".to_string()
}

fn default_nic_model() -> String {
    "virtio-net-pci".to_string()
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            backend: default_net_backend(),
            nic_model: default_nic_model(),
            port_forwards: Vec::new(),
        }
    }
}

/// Display and graphics adapter configuration
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisplayConfig {
    #[serde(default = "default_vga_type")]
    pub vga_type: String,
    #[serde(default = "default_display_backend")]
    pub display_backend: String,
    #[serde(default)]
    pub fullscreen: bool,
}

fn default_vga_type() -> String {
    "virtio-vga".to_string()
}

fn default_display_backend() -> String {
    "default".to_string()
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self {
            vga_type: default_vga_type(),
            display_backend: default_display_backend(),
            fullscreen: false,
        }
    }
}

/// How a virtual machine finds its firmware.
///
/// UEFI is not a file but a pair: a read-only code image plus a writable
/// variable store. The variable store is where the guest records its boot
/// entries, so it belongs to the VM and nowhere else — two VMs sharing one
/// would overwrite each other's boot configuration.
///
/// There is deliberately no Secure Boot case. The variable template QEMU ships
/// carries no enrolled keys, and enforcing the signature checks would also need
/// `smm=on` plus the matching pflash property; offering "Secure Boot" on top of
/// stock variables would name something the firmware does not actually do.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum Firmware {
    /// Legacy BIOS. `rom` overrides the built-in one when set.
    Bios {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rom: Option<PathBuf>,
    },
    /// UEFI, with this VM's own variable store.
    Uefi { nvram: PathBuf },
}

impl Default for Firmware {
    fn default() -> Self {
        Firmware::Bios { rom: None }
    }
}

/// Carry a pre-firmware configuration forward.
///
/// The old `bios_uefi` field was a single path with no indication of what kind
/// of firmware it was. It was passed to `-bios`, which is the legacy BIOS
/// option, so that is what it meant — whatever the field name suggested.
pub fn migrate_firmware(vm: &mut VmConfig) {
    if let Some(rom) = vm.bios_uefi.take() {
        if vm.firmware == Firmware::default() {
            vm.firmware = Firmware::Bios { rom: Some(rom) };
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WinqAudio {
    #[default]
    Virtio,
    Hda,
    Ac97,
    Off,
}

impl WinqAudio {
    pub fn label(self) -> &'static str {
        match self {
            Self::Virtio => "VirtIO",
            Self::Hda => "Intel HDA",
            Self::Ac97 => "AC97",
            Self::Off => "Off",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WinqBoot {
    #[default]
    InstallerFirst,
    DiskFirst,
    NetworkFirst,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharedFolder {
    pub path: PathBuf,
    pub tag: String,
    pub security_model: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WinqConfig {
    pub venus: bool,
    pub host_memory_gib: u32,
    pub audio: WinqAudio,
    pub clipboard: bool,
    pub video_decode: bool,
    pub usb_tablet: bool,
    pub preferred_resolution: (u32, u32),
    pub shared_folders: Vec<SharedFolder>,
    pub boot: WinqBoot,
}

impl Default for WinqConfig {
    fn default() -> Self {
        Self {
            venus: true,
            host_memory_gib: 4,
            audio: WinqAudio::default(),
            clipboard: true,
            video_decode: false,
            usb_tablet: false,
            preferred_resolution: (1920, 1080),
            shared_folders: Vec::new(),
            boot: WinqBoot::default(),
        }
    }
}

/// Complete configuration profile for a Virtual Machine
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VmConfig {
    pub id: Uuid,
    pub name: String,
    pub arch: Arch,
    #[serde(default)]
    pub machine_type: String,
    #[serde(default)]
    pub cpu_model: String,
    pub cpu_cores: u32,
    pub memory_mb: u32,
    #[serde(default)]
    pub accel: Accelerator,
    /// Firmware for this VM.
    #[serde(default)]
    pub firmware: Firmware,
    /// Pre-firmware field, read on load and then folded into `firmware` by
    /// [`migrate_firmware`]. Never written back out.
    #[serde(default, skip_serializing)]
    pub bios_uefi: Option<PathBuf>,
    #[serde(default)]
    pub drives: Vec<DriveConfig>,
    #[serde(default)]
    pub cdroms: Vec<PathBuf>,
    #[serde(default)]
    pub display: DisplayConfig,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub winq: Option<WinqConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage_root: Option<PathBuf>,
    #[serde(default)]
    pub network: NetworkConfig,
    #[serde(default)]
    pub extra_args: String,
    /// Key of the template this machine started from, if any.
    ///
    /// Descriptive only. Nothing reads it to decide behaviour — a template is
    /// a starting assignment, and after creation this is an ordinary machine.
    /// It is kept so a later hint can mention where the machine came from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
}

impl VmConfig {
    /// Create a new VM configuration with sensible defaults for the selected architecture
    pub fn new_default(name: impl Into<String>, arch: Arch) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            arch,
            machine_type: arch.default_machine().to_string(),
            cpu_model: arch.default_cpu().to_string(),
            cpu_cores: 2,
            memory_mb: 2048,
            accel: Accelerator::Auto,
            firmware: Firmware::default(),
            bios_uefi: None,
            drives: Vec::new(),
            cdroms: Vec::new(),
            display: DisplayConfig::default(),
            winq: None,
            storage_root: None,
            network: NetworkConfig::default(),
            extra_args: String::new(),
            template: None,
        }
    }

    pub fn new_winq(name: impl Into<String>) -> Self {
        let mut vm = Self::new_default(name, Arch::X86_64);
        vm.machine_type = "q35".into();
        vm.cpu_model = "host".into();
        vm.cpu_cores = 4;
        vm.memory_mb = 4096;
        vm.accel = Accelerator::WHPX;
        vm.network.nic_model = "virtio-net-pci".into();
        vm.winq = Some(WinqConfig::default());
        vm
    }
}

impl Default for VmConfig {
    fn default() -> Self {
        Self::new_default("Debian 12", Arch::X86_64)
    }
}

/// Global application settings
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qemu_dir: Option<PathBuf>,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub default_arch: Arch,
    /// Where this installation keeps its VM folders.
    ///
    /// Unset means "use [`default_vm_dir`]", not a frozen copy of it: a user
    /// who never chose a directory follows the default when it changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vm_dir: Option<PathBuf>,
    /// Which way the New button takes.
    #[serde(default)]
    pub creation_mode: CreationMode,
    /// Version of the settings layout this file was written by.
    ///
    /// Absent means the file predates the setting above, which is how an
    /// existing installation is told apart from a fresh one. A plain serde
    /// default could not make that distinction and would push the wizard onto
    /// people who already have machines.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<u32>,
}

/// Layout version [`save_settings`] stamps into every file it writes.
pub const SETTINGS_SCHEMA: u32 = 1;

/// The two ways to create a machine, as chosen in the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CreationMode {
    /// Template gallery with two fields and two collapsed blocks.
    #[serde(rename = "wizard")]
    #[default]
    Wizard,
    /// An empty configuration appears and every field is set by hand. This is
    /// what the application did before the wizard existed.
    #[serde(rename = "direct")]
    Direct,
}

impl CreationMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            CreationMode::Wizard => "wizard",
            CreationMode::Direct => "direct",
        }
    }
}

impl AppSettings {
    /// The VM directory in use, chosen or default.
    pub fn vm_dir_or_default(&self) -> PathBuf {
        self.vm_dir.clone().unwrap_or_else(default_vm_dir)
    }
}

fn default_language() -> String {
    "en".to_string()
}

fn default_theme() -> String {
    "dark".to_string()
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            qemu_dir: None,
            language: default_language(),
            theme: default_theme(),
            default_arch: Arch::X86_64,
            vm_dir: None,
            creation_mode: CreationMode::default(),
            schema: None,
        }
    }
}

/// The folder a portable copy keeps everything in, or `None` for a normal
/// installed copy.
///
/// A copy meant to travel carries an empty marker file called
/// `portable.txt` next to the executable; the data then lives in
/// `FARO-Data` beside it and the host machine keeps no trace. An installed
/// copy has no marker and must keep writing to the user's profile --
/// otherwise an update would strand every machine the user already has.
///
/// The marker must be a *file*. A directory of that name is somebody's
/// folder, not an instruction.
pub fn portable_root(exe_dir: &Path) -> Option<PathBuf> {
    let marker = exe_dir.join("portable.txt");
    if marker.is_file() {
        return Some(exe_dir.join("FARO-Data"));
    }
    None
}

/// `portable_root` asked of the running executable's own directory.
fn portable_root_of_this_program() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    portable_root(dir)
}

/// Resolve the default directory for application configurations
pub fn default_config_dir() -> PathBuf {
    if let Some(portable) = portable_root_of_this_program() {
        return portable;
    }
    #[cfg(target_os = "windows")]
    {
        if let Some(appdata) = std::env::var_os("APPDATA") {
            return PathBuf::from(appdata).join("faro-qem");
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
            return PathBuf::from(xdg).join("faro-qem");
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home).join(".config").join("faro-qem");
        }
    }
    PathBuf::from(".")
}

/// Resolve the default path for `vms.json`
pub fn default_vms_path() -> PathBuf {
    default_config_dir().join("vms.json")
}

/// Resolve the default path for `settings.json`
pub fn default_settings_path() -> PathBuf {
    default_config_dir().join("settings.json")
}

/// Where VM folders go when the user has not chosen a directory.
///
/// This has to be an absolute path. A relative one would put 64 GB disk
/// images wherever the app happened to be launched from — there is a stray
/// `debian_12.qcow2` in the project directory from exactly that.
pub fn default_vm_dir() -> PathBuf {
    const FOLDER: &str = "FARO-VMs";

    // A portable copy takes its machines along. Leaving them in the user's
    // profile would make a "portable" copy that is portable in name only:
    // unplug the stick and the machines stay behind on the host.
    if let Some(portable) = portable_root_of_this_program() {
        return portable.join(FOLDER);
    }

    #[cfg(target_os = "windows")]
    if let Some(profile) = std::env::var_os("USERPROFILE") {
        return PathBuf::from(profile).join(FOLDER);
    }
    #[cfg(not(target_os = "windows"))]
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(FOLDER);
    }

    let config = default_config_dir();
    if config.is_absolute() {
        return config.join(FOLDER);
    }
    std::env::current_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join(FOLDER)
}

/// Names Windows refuses as a file or folder, whatever the extension.
const RESERVED_NAMES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// A folder name for a VM called `name`.
///
/// A VM name is free text: it can hold path separators, drive colons,
/// wildcards, nothing but dots, or one of the device names Windows reserves.
/// None of those can be a folder, and a name is no reason to refuse to create
/// a machine — so whatever cannot be used is replaced, and a name that leaves
/// nothing behind falls back to the VM's own id.
pub fn vm_folder_name(name: &str, id: Uuid) -> String {
    let mut out = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() || matches!(ch, ' ' | '.' | '_' | '-') {
            out.push(ch);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    // Collapse the runs the replacement above can create, then drop anything
    // at the edges that a folder name cannot end on.
    while out.contains("--") {
        out = out.replace("--", "-");
    }
    let trimmed = out.trim_matches(|c: char| c == '.' || c == '-' || c == ' ');

    let reserved = RESERVED_NAMES
        .iter()
        .any(|r| trimmed.eq_ignore_ascii_case(r));
    if trimmed.is_empty() || reserved {
        return format!("vm-{}", &id.simple().to_string()[..8]);
    }
    trimmed.to_string()
}

/// Name of the marker file that says which VM owns a folder.
const OWNER_MARKER: &str = "vm-id";

/// Create and return the folder that belongs to this VM.
///
/// Calling it twice for the same VM gives the same folder; calling it for a
/// second VM of the same name gives a different one. That second part is not
/// cosmetic: two QEMU processes writing one qcow2 destroy it, so two machines
/// must never share a folder. Ownership is read from a marker file, because a
/// folder name on its own does not say whose it is.
pub fn claim_vm_folder(root: &Path, name: &str, id: Uuid) -> Result<PathBuf, String> {
    let preferred = root.join(vm_folder_name(name, id));
    let chosen = if folder_is_free_or_ours(&preferred, id) {
        preferred
    } else {
        let fallback = root.join(format!(
            "{}-{}",
            vm_folder_name(name, id),
            &id.simple().to_string()[..8]
        ));
        // The fallback is checked too. An id collision in the first eight hex
        // digits is unlikely, but adopting a folder that belongs to another
        // machine would put two QEMU processes on one disk, and the check is
        // one file read.
        if folder_is_free_or_ours(&fallback, id) {
            fallback
        } else {
            return Err(format!(
                "Both candidate folders under {} belong to other machines",
                root.display()
            ));
        }
    };

    std::fs::create_dir_all(&chosen)
        .map_err(|e| format!("Failed to create {}: {}", chosen.display(), e))?;
    let marker = chosen.join(OWNER_MARKER);
    if !marker.exists() {
        std::fs::write(&marker, id.to_string())
            .map_err(|e| format!("Failed to write {}: {}", marker.display(), e))?;
    }
    Ok(chosen)
}

/// Whether `folder` can be used by the VM with this `id`.
fn folder_is_free_or_ours(folder: &Path, id: Uuid) -> bool {
    !folder.exists() || folder_belongs_to(folder, id)
}

/// Whether `folder` exists and its marker names this VM.
///
/// Deletion asks this, not `folder_is_free_or_ours`: a folder that is simply
/// not there answers "free" to that one, and nothing may be removed on the
/// strength of an absent marker.
fn folder_belongs_to(folder: &Path, id: Uuid) -> bool {
    std::fs::read_to_string(folder.join(OWNER_MARKER))
        .is_ok_and(|owner| owner.trim() == id.to_string())
}

/// Every folder under `root` whose marker names this VM.
///
/// Reading the marker rather than rebuilding the name from the VM's is what
/// makes this survive a rename: the folder keeps whatever name it was created
/// with, and the marker is the only thing that says whose it is. Only direct
/// children of `root` are considered, so nothing outside the VM directory can
/// ever be named here.
///
/// The answer is a list, not one folder, because a marker is a file and files
/// get copied. Someone who duplicates a VM folder in Explorer before a risky
/// change has two folders claiming the same machine, and picking whichever
/// the directory lists first is a coin toss over their backup. Callers that
/// delete must decide deliberately what to do with more than one.
pub fn find_vm_folders(root: &Path, id: Uuid) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && folder_belongs_to(path, id))
        .collect()
}

/// Where a path lies relative to `root`.
///
/// `Unresolvable` is its own answer and not a kind of `Outside`: a file the
/// user deleted in Explorer, or one on a drive that is not mounted, is not a
/// file somewhere else. Reporting it as "outside the VM directory" would be
/// false in both halves, and the messages built on this say what they will
/// not do about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Containment {
    Inside,
    Outside,
    Unresolvable,
}

/// Whether `path` sits inside `root`.
///
/// Both sides are resolved first, so a path woven out of `..` cannot present
/// itself as a child.
pub fn containment(root: &Path, path: &Path) -> Containment {
    let Ok(root) = root.canonicalize() else {
        return Containment::Unresolvable;
    };
    match path.canonicalize() {
        Ok(path) if path != root && path.starts_with(&root) => Containment::Inside,
        Ok(_) => Containment::Outside,
        // A path that does not resolve may still be named inside the
        // directory; what it is not is a file somewhere else.
        Err(_) => Containment::Unresolvable,
    }
}

/// Whether `path` sits inside `root` — the test deletion has to pass.
pub fn is_inside(root: &Path, path: &Path) -> bool {
    containment(root, path) == Containment::Inside
}

/// Why a configuration file could not be loaded.
///
/// The distinction matters: `Missing` is a normal first start and may be
/// answered with defaults, while `Unreadable` and `Corrupt` mean a file exists
/// that the user cares about. Replacing one of those destroys their work.
#[derive(Debug)]
pub enum ConfigLoadError {
    /// Nothing to load: no such file, or a file with no content at all. A
    /// zero-byte file is an aborted write, not a configuration.
    Missing,
    /// The file exists but could not be read.
    Unreadable(std::io::Error),
    /// The file was read but does not parse as this configuration.
    Corrupt { detail: String },
}

impl fmt::Display for ConfigLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigLoadError::Missing => write!(f, "no configuration file present"),
            ConfigLoadError::Unreadable(e) => write!(f, "{}", e),
            ConfigLoadError::Corrupt { detail } => write!(f, "{}", detail),
        }
    }
}

/// Read a configuration file into a string, separating absence from read errors.
fn read_config_text(path: &Path) -> Result<String, ConfigLoadError> {
    // One read decides it, rather than exists() followed by a read. `exists()`
    // reports false for a permission or I/O error on the stat as well as for a
    // genuine absence, and "absent" is the one answer that permits writing.
    let content = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(ConfigLoadError::Missing),
        Err(e) => return Err(ConfigLoadError::Unreadable(e)),
    };

    if content.trim().is_empty() {
        return Err(ConfigLoadError::Missing);
    }
    Ok(content)
}

/// What startup should do with a configuration it could not load.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigRecovery {
    /// Nothing was there. Defaults are right, and writing is safe.
    StartFresh,
    /// The bytes were read and are not valid. Set the file aside, then write.
    Preserve,
    /// The bytes were never seen. The file may be perfectly fine and merely
    /// locked, so leave it entirely alone — do not rename it, do not write over
    /// it — and try again next time.
    LeaveAlone,
}

/// Decide how to recover from a load failure.
pub fn recovery_for(why: &ConfigLoadError) -> ConfigRecovery {
    match why {
        ConfigLoadError::Missing => ConfigRecovery::StartFresh,
        ConfigLoadError::Corrupt { .. } => ConfigRecovery::Preserve,
        ConfigLoadError::Unreadable(_) => ConfigRecovery::LeaveAlone,
    }
}

/// Load the list of VMs, reporting why it could not be loaded.
pub fn try_load_vms(path: &Path) -> Result<Vec<VmConfig>, ConfigLoadError> {
    let content = read_config_text(path)?;
    let mut vms: Vec<VmConfig> =
        serde_json::from_str(&content).map_err(|e| ConfigLoadError::Corrupt {
            detail: e.to_string(),
        })?;
    for vm in &mut vms {
        migrate_firmware(vm);
    }
    Ok(vms)
}

/// Load application settings, reporting why they could not be loaded.
pub fn try_load_settings(path: &Path) -> Result<AppSettings, ConfigLoadError> {
    let content = read_config_text(path)?;
    serde_json::from_str(&content).map_err(|e| ConfigLoadError::Corrupt {
        detail: e.to_string(),
    })
}

/// Load the list of VMs from a JSON file. Returns an empty list if missing or corrupted.
///
/// Lenient: it cannot tell a first start from a damaged file, so a caller that
/// writes on "empty" will overwrite a damaged one. New code should use
/// [`try_load_vms`] and preserve what it cannot read.
pub fn load_vms(path: &Path) -> Vec<VmConfig> {
    try_load_vms(path).unwrap_or_default()
}

/// Save the list of VMs to a JSON file.
pub fn save_vms(path: &Path, vms: &[VmConfig]) -> Result<(), String> {
    let json = serde_json::to_string_pretty(vms)
        .map_err(|e| format!("Failed to serialize VM configurations: {}", e))?;
    write_config_file(path, json.as_bytes())
}

/// Load application settings from a JSON file. Returns defaults if missing or corrupted.
///
/// Lenient in the same way as [`load_vms`]; prefer [`try_load_settings`].
pub fn load_settings(path: &Path) -> AppSettings {
    try_load_settings(path).unwrap_or_default()
}

/// Save application settings to a JSON file.
pub fn save_settings(path: &Path, settings: &AppSettings) -> Result<(), String> {
    // The marker goes in on every save, whatever the caller holds. Without it
    // the next start would read this installation as a fresh one and change
    // which way the New button takes.
    let stamped = AppSettings {
        schema: Some(SETTINGS_SCHEMA),
        ..settings.clone()
    };
    let json = serde_json::to_string_pretty(&stamped)
        .map_err(|e| format!("Failed to serialize app settings: {}", e))?;
    write_config_file(path, json.as_bytes())
}

/// Move a configuration file aside under a timestamped sibling name.
///
/// Used when a file cannot be read: the user's bytes are preserved so they can
/// recover them, and the original path is freed so the application can start.
/// An existing quarantine is never replaced — a second failure gets its own
/// name, because the first copy may be the one worth recovering.
///
/// Returns the path the file now lives at.
pub fn quarantine_file(path: &Path) -> Result<PathBuf, String> {
    if !path.exists() {
        return Err(format!("Nothing to set aside at {}", path.display()));
    }

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let base_name = path.file_name().unwrap_or_default().to_os_string();
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty());

    for attempt in 0..1000u32 {
        let mut name = base_name.clone();
        if attempt == 0 {
            name.push(format!(".corrupt-{}", stamp));
        } else {
            name.push(format!(".corrupt-{}-{}", stamp, attempt));
        }
        let target = match parent {
            Some(dir) => dir.join(&name),
            None => PathBuf::from(&name),
        };
        // Claim the name before renaming onto it. `fs::rename` replaces an
        // existing target, so a plain `exists()` check loses the race against
        // another instance starting on the same file in the same second — and
        // the copy it clobbered might be the one worth recovering.
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&target)
        {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => {
                return Err(format!(
                    "Failed to claim {} for {}: {}",
                    target.display(),
                    path.display(),
                    e
                ))
            }
        }

        return std::fs::rename(path, &target)
            .map(|()| target.clone())
            .map_err(|e| {
                // Release the claim so the name is not left as an empty decoy.
                let _ = std::fs::remove_file(&target);
                format!(
                    "Failed to set {} aside as {}: {}",
                    path.display(),
                    target.display(),
                    e
                )
            });
    }

    Err(format!(
        "Could not find a free name to set {} aside",
        path.display()
    ))
}

/// Build a unique staging path next to `path`, used for an atomic write.
///
/// The staging file must live in the same directory as the target so that the
/// final rename stays on one volume.
fn temp_sibling_path(path: &Path) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);

    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".tmp-{}-{}", std::process::id(), seq));

    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(name),
        _ => PathBuf::from(name),
    }
}

/// Write data to a target path, creating parent directories if needed.
///
/// The payload goes to a staging file first and is then renamed over the
/// target, so a concurrent reader always sees either the previous file or the
/// complete new one — never a truncated one. Writing straight to the target
/// would empty it before refilling it, and a crash or a reader in that window
/// would find a torn configuration.
pub(crate) fn write_config_file(path: &Path, data: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory {}: {}", parent.display(), e))?;
        }
    }

    let staging = temp_sibling_path(path);

    // Flush to the device before the rename. Without this, a crash or power
    // loss can leave the target present but zero-length — and a zero-length
    // file reads as "no configuration", which gets answered with defaults and
    // no word to the user. The rename alone only protects concurrent readers.
    let staged = (|| -> std::io::Result<()> {
        let mut file = std::fs::File::create(&staging)?;
        file.write_all(data)?;
        file.sync_all()
    })();

    if let Err(e) = staged {
        let _ = std::fs::remove_file(&staging);
        return Err(format!("Failed to write {}: {}", staging.display(), e));
    }

    std::fs::rename(&staging, path).map_err(|e| {
        let _ = std::fs::remove_file(&staging);
        format!(
            "Failed to move {} onto {}: {}",
            staging.display(),
            path.display(),
            e
        )
    })
}
