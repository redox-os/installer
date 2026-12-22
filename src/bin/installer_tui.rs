use anyhow::anyhow;
use redox_installer::{
    cli, sys, try_fast_install, with_redoxfs_mount, with_whole_disk, Config, DiskOption,
};
use std::{
    fs, io,
    path::{Path, PathBuf},
    process,
};

// TODO: This is not the TUI a regular user would expect it does
// 1. Linux: Implement disk listing, use "dd" to write into whole disk
// 2. Allow partitioning to allow dual boot, possibly an integration with systemd-boot/grub
// 3. Prompt everything (disk password, users, preconfigured packages, import from existing img)

fn choose_disk() -> (String, u64) {
    let mut paths = sys::disk_paths().unwrap();
    paths.retain(|i| !i.1); // disk only
    loop {
        for (i, (path, _is_part, size)) in paths.iter().enumerate() {
            eprintln!(
                "\x1B[1m{}\x1B[0m: {}: {}",
                i + 1,
                path,
                redox_installer::format_bytes(*size)
            );
        }

        if paths.is_empty() {
            eprintln!("redox_installer_tui: no RedoxFS partition found");
            eprintln!("redox_installer_tui: this tool is used to overwrite unmounted RedoxFS disk in Redox OS");
            process::exit(1);
        } else {
            eprint!("Select a drive from 1 to {}: ", paths.len());

            let mut line = String::new();
            match io::stdin().read_line(&mut line) {
                Ok(0) => {
                    eprintln!("redox_installer_tui: failed to read line: end of input");
                    process::exit(1);
                }
                Ok(_) => (),
                Err(err) => {
                    eprintln!("redox_installer_tui: failed to read line: {}", err);
                    process::exit(1);
                }
            }

            match line.trim().parse::<usize>() {
                Ok(i) => {
                    if i >= 1 && i <= paths.len() {
                        break (paths[i - 1].0.clone(), paths[i - 1].2);
                    } else {
                        eprintln!("{} not from 1 to {}", i, paths.len());
                    }
                }
                Err(err) => {
                    eprintln!("invalid input: {}", err);
                }
            }
        }
    }
}

fn main() {
    if !sys::is_root() {
        eprintln!("Welcome to Redox Installer TUI! You need sudo to continue");
        return;
    }
    eprintln!("This will wipe and clone install to disk");
    eprintln!("Please choose the disk CAREFULLY");
    let root_path = Path::new("/");

    let disk = choose_disk();

    let Ok(password_opt) = redox_installer::prompt_password(
        "redox_installer_tui: redoxfs password (empty for none)",
        "redox_installer_tui: confirm password",
    ) else {
        process::exit(1);
    };

    cli::install_clone_disk(
        cli::TargetConfig::Disk(disk),
        false,
        password_opt,
        |status, message| match status {
            Some(success) => {
                eprintln!("{}", message);
                process::exit(if success { 0 } else { 1 });
            }
            None => {
                // already printing progress here
            }
        },
    );
}
