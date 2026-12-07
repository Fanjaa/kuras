//! OS providers: per-platform knowledge about where junk lives and how the
//! disk is laid out. Path logic is pure (testable on any host); only the
//! storage probes are platform specific.

pub mod generic;
pub mod macos;
pub mod windows;

use crate::model::{DiskInfo, OsKind, StorageOverview};
use crate::rules::CleanRule;
use crate::safety::SafetyContext;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub use generic::GenericProvider;
pub use macos::MacOsProvider;
pub use windows::WindowsProvider;

pub trait OsProvider: Send + Sync {
    fn os(&self) -> OsKind;
    fn home(&self) -> &Path;

    fn safety_context(&self) -> SafetyContext {
        SafetyContext::new(self.home(), self.os())
    }

    /// Declarative cleanup rules, in priority order (earlier rules win overlaps).
    fn rules(&self) -> Vec<CleanRule>;

    fn downloads_dir(&self) -> PathBuf {
        self.home().join("Downloads")
    }

    /// App-data folder excluded from the home walk (`~/Library`, `~/AppData`).
    fn library_dir(&self) -> PathBuf;

    /// Additional home-level folders skipped by the large-file walk.
    fn walk_excludes(&self) -> Vec<PathBuf> {
        vec![self.library_dir()]
    }

    /// Folders that contain installed application bundles.
    fn app_roots(&self) -> Vec<PathBuf>;

    /// Folders searched for app leftovers: (path, friendly label).
    fn leftover_roots(&self) -> Vec<(PathBuf, &'static str)>;

    /// Docker VM disk images (sparse files).
    fn docker_disk_images(&self) -> Vec<PathBuf>;

    /// pnpm content-addressable store locations.
    fn pnpm_store_dirs(&self) -> Vec<PathBuf>;

    /// Music creation libraries (GarageBand / Logic) — macOS only.
    fn music_creation_dirs(&self) -> Vec<(PathBuf, &'static str)> {
        vec![]
    }

    /// Extra directories to search for CLI binaries (GUI apps get a tiny PATH).
    fn extra_bin_dirs(&self) -> Vec<PathBuf>;

    fn storage_overview(&self) -> StorageOverview;
}

/// The provider for the running OS.
pub fn current_provider() -> Box<dyn OsProvider> {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"));
    match OsKind::current() {
        OsKind::MacOs => Box::new(MacOsProvider::new(home)),
        OsKind::Windows => Box::new(WindowsProvider::new(home)),
        OsKind::Linux => Box::new(GenericProvider::new(home)),
    }
}

/// Run a command with a timeout, returning stdout on success.
pub fn run_command(program: &Path, args: &[&str], timeout: Duration) -> Option<String> {
    run_command_full(program, args, timeout).ok().and_then(|o| o.success.then_some(o.stdout))
}

#[derive(Debug, Clone)]
pub struct CommandOutput {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

pub fn run_command_full(program: &Path, args: &[&str], timeout: Duration) -> std::io::Result<CommandOutput> {
    let mut cmd = Command::new(program);
    cmd.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = cmd.spawn()?;
    let mut stdout = child.stdout.take();
    let mut stderr = child.stderr.take();
    // Drain pipes on threads so a chatty child can't dead-lock on a full pipe.
    let out_t = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(o) = stdout.as_mut() {
            let _ = o.read_to_string(&mut s);
        }
        s
    });
    let err_t = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(e) = stderr.as_mut() {
            let _ = e.read_to_string(&mut s);
        }
        s
    });
    let start = Instant::now();
    let status = loop {
        if let Some(st) = child.try_wait()? {
            break Some(st);
        }
        if start.elapsed() > timeout {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    let stdout = out_t.join().unwrap_or_default();
    let stderr = err_t.join().unwrap_or_default();
    match status {
        Some(st) => Ok(CommandOutput { success: st.success(), stdout, stderr }),
        None => Err(std::io::Error::new(std::io::ErrorKind::TimedOut, "command timed out")),
    }
}

/// Locate a CLI binary on PATH or in well-known install folders.
pub fn find_binary(name: &str, extra_dirs: &[PathBuf]) -> Option<PathBuf> {
    let exe = if cfg!(windows) { format!("{name}.exe") } else { name.to_string() };
    let cmd = if cfg!(windows) { format!("{name}.cmd") } else { name.to_string() };
    let path_dirs = std::env::var_os("PATH").map(|p| std::env::split_paths(&p).collect::<Vec<_>>()).unwrap_or_default();
    path_dirs
        .iter()
        .chain(extra_dirs.iter())
        .flat_map(|d| [d.join(&exe), d.join(&cmd)])
        .find(|p| p.is_file())
}

/// Disk capacity of the volume containing `path`.
pub fn disk_info(path: &Path) -> DiskInfo {
    let (total, avail) = disk_space(path).unwrap_or((0, 0));
    DiskInfo {
        mount_point: path.to_string_lossy().into_owned(),
        total_bytes: total,
        available_bytes: avail,
        used_bytes: total.saturating_sub(avail),
    }
}

/// Free bytes on the volume containing `path`.
pub fn disk_free(path: &Path) -> u64 {
    disk_space(path).map(|(_, a)| a).unwrap_or(0)
}

#[cfg(unix)]
fn disk_space(path: &Path) -> Option<(u64, u64)> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    let c = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `c` is a valid NUL-terminated string and `st` is a valid out-pointer.
    let rc = unsafe { libc::statvfs(c.as_ptr(), &mut st) };
    if rc != 0 {
        return None;
    }
    let frsize = if st.f_frsize > 0 { st.f_frsize as u64 } else { st.f_bsize as u64 };
    Some((st.f_blocks as u64 * frsize, st.f_bavail as u64 * frsize))
}

#[cfg(windows)]
fn disk_space(path: &Path) -> Option<(u64, u64)> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let mut avail: u64 = 0;
    let mut total: u64 = 0;
    let mut free: u64 = 0;
    // SAFETY: valid wide string and out-pointers.
    let ok = unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut avail, &mut total, &mut free) };
    if ok == 0 { None } else { Some((total, avail)) }
}

#[cfg(not(any(unix, windows)))]
fn disk_space(_path: &Path) -> Option<(u64, u64)> {
    None
}
