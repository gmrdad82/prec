#[derive(Clone, Copy)]
pub enum Sig {
    Term,
    Hup,
    Kill,
}

#[cfg(unix)]
mod imp {
    use super::Sig;
    use nix::sys::signal::{Signal, kill, killpg};
    use nix::unistd::Pid;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    use std::os::unix::process::CommandExt;
    use std::process::{Child, Command};

    fn sig(s: Sig) -> Signal {
        match s {
            Sig::Term => Signal::SIGTERM,
            Sig::Hup => Signal::SIGHUP,
            Sig::Kill => Signal::SIGKILL,
        }
    }

    pub fn signal_group(group: i32, s: Sig) {
        let _ = killpg(Pid::from_raw(group), sig(s));
    }

    pub fn signal_pid(pid: i32, s: Sig) {
        let _ = kill(Pid::from_raw(pid), sig(s));
    }

    #[cfg(test)]
    pub fn exists(pid: u32) -> bool {
        kill(Pid::from_raw(pid as i32), None).is_ok()
    }

    pub fn spawn_group(cmd: &mut Command) -> std::io::Result<Child> {
        cmd.process_group(0).spawn()
    }

    pub fn same_file(a: &std::fs::Metadata, b: &std::fs::Metadata) -> bool {
        a.dev() == b.dev() && a.ino() == b.ino()
    }

    pub fn owner(m: &std::fs::Metadata) -> (u32, u32) {
        (m.uid(), m.gid())
    }

    pub fn is_executable(m: &std::fs::Metadata) -> bool {
        m.is_file() && m.permissions().mode() & 0o111 != 0
    }

    pub fn private_dir(path: &std::path::Path) -> std::io::Result<()> {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700))
    }

    pub fn open_dir(path: &std::path::Path) {
        let Ok(meta) = std::fs::symlink_metadata(path) else {
            return;
        };
        if !meta.is_dir() {
            return;
        }
        let mode = meta.permissions().mode();
        if mode & 0o700 != 0o700 {
            let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode | 0o700));
        }
    }
}

#[cfg(windows)]
mod imp {
    use super::Sig;
    use std::process::{Child, Command};
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_TERMINATE, TerminateProcess};

    pub fn signal_group(group: i32, s: Sig) {
        signal_pid(group, s);
    }

    pub fn signal_pid(pid: i32, _: Sig) {
        if pid <= 0 {
            return;
        }
        unsafe {
            if let Ok(h) = OpenProcess(PROCESS_TERMINATE, false, pid as u32) {
                let _ = TerminateProcess(h, 1);
                let _ = CloseHandle(h);
            }
        }
    }

    #[cfg(test)]
    pub fn exists(pid: u32) -> bool {
        use windows::Win32::Foundation::STILL_ACTIVE;
        use windows::Win32::System::Threading::{
            GetExitCodeProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        };
        unsafe {
            let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
                return false;
            };
            let mut code = 0u32;
            let live = GetExitCodeProcess(h, &mut code).is_ok() && code == STILL_ACTIVE.0 as u32;
            let _ = CloseHandle(h);
            live
        }
    }

    pub fn spawn_group(cmd: &mut Command) -> std::io::Result<Child> {
        cmd.spawn()
    }

    pub fn same_file(a: &std::fs::Metadata, b: &std::fs::Metadata) -> bool {
        a.len() == b.len() && a.modified().ok() == b.modified().ok()
    }

    pub fn owner(_: &std::fs::Metadata) -> (u32, u32) {
        (0, 0)
    }

    pub fn is_executable(m: &std::fs::Metadata) -> bool {
        m.is_file()
    }

    pub fn private_dir(_: &std::path::Path) -> std::io::Result<()> {
        Ok(())
    }

    pub fn open_dir(_: &std::path::Path) {}
}

pub use imp::*;
