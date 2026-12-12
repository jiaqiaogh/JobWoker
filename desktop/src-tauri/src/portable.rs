//! JOBWOKER portable EXE updater.
//! Mirrors Rayburst portable::prepare from its Windows main.rs:
//! stage → wait for parent → backup → replace → ShellExecuteW → cleanup.

use std::{ffi::OsStr, fs, io, path::Path, thread, time::Duration};

fn retry(mut action: impl FnMut() -> io::Result<()>) -> io::Result<()> {
    for _ in 0..120 {
        match action() {
            Ok(()) => return Ok(()),
            Err(_) => thread::sleep(Duration::from_millis(500)),
        }
    }
    action()
}

fn valid_staging(exe: &Path, target: &Path) -> bool {
    exe.file_name() == Some(OsStr::new("JobWoker.exe")) &&
    exe.parent().and_then(|p| p.file_name()).and_then(|s| s.to_str())
        .is_some_and(|s| s.starts_with("jobwoker-update-")) &&
    exe.parent().and_then(Path::parent) == target.parent()
}

fn wait_for_parent(pid: u32) -> io::Result<()> {
    use windows_sys::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
    use windows_sys::Win32::System::Threading::{OpenProcess, WaitForSingleObject};
    unsafe {
        let handle = OpenProcess(0x00100000, 0, pid);
        if !handle.is_null() {
            let result = WaitForSingleObject(handle, 120_000);
            CloseHandle(handle);
            if result != WAIT_OBJECT_0 {
                return Err(io::Error::other("Old JobWoker process did not exit"));
            }
        } else {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(87) {
                return Err(error);
            }
        }
    }
    Ok(())
}

fn relaunch(target: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    let file: Vec<u16> = target.as_os_str().encode_wide().chain(Some(0)).collect();
    let dir = target.parent().ok_or_else(|| io::Error::other("Missing install directory"))?;
    let directory: Vec<u16> = dir.as_os_str().encode_wide().chain(Some(0)).collect();
    let verb: Vec<u16> = "open".encode_utf16().chain(Some(0)).collect();
    let result = unsafe {
        ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), file.as_ptr(),
            std::ptr::null(), directory.as_ptr(), 1)
    } as isize;
    if result <= 32 { return Err(io::Error::other(format!("ShellExecuteW failed: {result}"))); }
    Ok(())
}

pub fn prepare() -> io::Result<()> {
    let exe = std::env::current_exe()?;
    let mut args = std::env::args_os().skip(1);
    match args.next().as_deref().and_then(OsStr::to_str) {
        Some("--replace-portable") => {
            let target = args.next().ok_or_else(|| io::Error::other("Missing update target"))?;
            let target = Path::new(&target);
            let parent = args.next().ok_or_else(|| io::Error::other("Missing parent PID"))?;
            if args.next().is_some() { return Err(io::Error::other("Unexpected update arguments")); }
            let pid = parent.to_str().and_then(|s| s.parse().ok())
                .ok_or_else(|| io::Error::other("Invalid update parent PID"))?;
            if !valid_staging(&exe, target) { return Err(io::Error::other("Invalid portable update staging path")); }
            wait_for_parent(pid)?;

            let backup = target.with_extension("exe.previous");
            retry(|| fs::rename(target, &backup))?;
            if let Err(error) = fs::copy(&exe, target) {
                let _ = fs::remove_file(target);
                let _ = fs::rename(&backup, target);
                return Err(error);
            }
            let marker = target.with_extension("exe.update-cleanup");
            if let Err(error) = (|| -> io::Result<()> {
                fs::write(&marker, exe.to_str().ok_or_else(|| io::Error::other("Invalid staging path"))?)?;
                relaunch(target)
            })() {
                let _ = fs::write(target.with_extension("exe.update-error.log"), error.to_string());
                let _ = fs::remove_file(marker);
                let _ = fs::remove_file(target);
                let _ = fs::rename(&backup, target);
                return Err(error);
            }
            std::process::exit(0);
        }
        Some("--cleanup-portable") => {
            return Err(io::Error::other("Unsupported command"));
        }
        _ => {}
    }

    // Like Rayburst: cleanup runs in the newly launched target process.
    let marker = exe.with_extension("exe.update-cleanup");
    if let Ok(value) = fs::read_to_string(&marker) {
        let staged = std::path::PathBuf::from(value);
        if valid_staging(&staged, &exe) {
            let backup = exe.with_extension("exe.previous");
            let error_log = exe.with_extension("exe.update-error.log");
            thread::spawn(move || {
                let result = retry(|| {
                    if staged.exists() { fs::remove_file(&staged)?; }
                    if let Some(dir) = staged.parent() {
                        if dir.exists() { fs::remove_dir(dir)?; }
                    }
                    if backup.exists() { fs::remove_file(&backup)?; }
                    Ok(())
                });
                match result {
                    Ok(()) => { let _ = fs::remove_file(marker); }
                    Err(error) => { let _ = fs::write(error_log, error.to_string()); }
                }
            });
        }
    }
    Ok(())
}
