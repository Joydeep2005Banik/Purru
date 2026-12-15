mod pack;

use clap::{Parser, Subcommand};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{self, Command as ProcCommand};

#[derive(Parser)]
#[command(name = "xtask", about = "Purru build, sprite-pack, and packaging tasks")]
struct Cli {
    #[command(subcommand)]
    cmd: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Chroma-key, baseline-align, and pack a raw sprite sheet into atlas.png + pet.toml
    PackSprite {
        /// Pet directory name under assets/raw/<pet>
        #[arg(long, default_value = "orange_tabby")]
        pet: String,
        /// Overwrite existing pet.toml with the default 8-row manifest
        #[arg(long)]
        regen_toml: bool,
    },
    /// Build release binary and assemble Fedora RPM package under dist/
    BuildRpm,
    /// Build release binary and assemble AppDir under dist/Purru.AppDir (and AppImage if appimagetool exists)
    BuildAppimage,
    /// Build release binary and portable tarball under dist/purru-linux-x86_64.tar.gz
    BuildTarball,
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask sits inside workspace root")
        .to_path_buf()
}

fn build_release_binary(root: &Path) -> Result<PathBuf, String> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let status = ProcCommand::new(cargo)
        .current_dir(root)
        .args(["build", "--release", "-p", "purru-app"])
        .status()
        .map_err(|e| format!("failed to run cargo build --release: {e}"))?;
    if !status.success() {
        return Err("cargo build --release failed".into());
    }
    let bin = root.join("target/release/purru");
    if !bin.is_file() {
        return Err(format!("missing release binary at {}", bin.display()));
    }
    Ok(bin)
}

fn build_rpm(root: &Path) -> Result<(), String> {
    let bin = build_release_binary(root)?;
    let topdir = root.join("target/rpmbuild");
    let arch_dir = topdir.join("RPMS/x86_64");
    if arch_dir.exists() {
        let _ = fs::remove_dir_all(&arch_dir);
    }
    for sub in ["BUILD", "RPMS", "SOURCES", "SPECS", "SRPMS", "TMP"] {
        fs::create_dir_all(topdir.join(sub)).map_err(|e| format!("mkdir {sub}: {e}"))?;
    }
    let rpm_tmp = topdir.join("TMP");

    let sources = topdir.join("SOURCES");
    fs::copy(&bin, sources.join("purru")).map_err(|e| format!("copy bin: {e}"))?;
    fs::copy(
        root.join("packaging/linux/purru.desktop"),
        sources.join("purru.desktop"),
    )
    .map_err(|e| format!("copy desktop: {e}"))?;
    for sz in [64, 128, 256] {
        let name = format!("purru_{sz}.png");
        fs::copy(
            root.join("packaging/linux/icons").join(&name),
            sources.join(&name),
        )
        .map_err(|e| format!("copy {name}: {e}"))?;
    }

    let spec_dst = topdir.join("SPECS/purru.spec");
    fs::copy(root.join("packaging/linux/purru.spec"), &spec_dst)
        .map_err(|e| format!("copy spec: {e}"))?;

    let version = env!("CARGO_PKG_VERSION");
    let status = ProcCommand::new("rpmbuild")
        .env("TMPDIR", &rpm_tmp)
        .args([
            "-bb",
            "--define",
            &format!("_topdir {}", topdir.display()),
            "--define",
            &format!("_tmppath {}", rpm_tmp.display()),
            "--define",
            &format!("pkg_version {version}"),
            &spec_dst.to_string_lossy(),
        ])
        .status()
        .map_err(|e| format!("run rpmbuild: {e}"))?;
    if !status.success() {
        return Err("rpmbuild failed".into());
    }

    let dist = root.join("dist");
    fs::create_dir_all(&dist).map_err(|e| format!("mkdir dist: {e}"))?;

    for entry in fs::read_dir(&arch_dir).map_err(|e| format!("read RPMS: {e}"))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let p = entry.path();
        if p.extension().and_then(|s| s.to_str()) == Some("rpm") {
            let versioned_dst = dist.join(p.file_name().unwrap());
            fs::copy(&p, &versioned_dst).map_err(|e| format!("copy rpm to dist: {e}"))?;
            let stable_dst = dist.join("purru-x86_64.rpm");
            fs::copy(&p, &stable_dst).map_err(|e| format!("copy stable rpm: {e}"))?;
            println!("Built RPM -> {}", versioned_dst.display());
            println!("Built stable RPM -> {}", stable_dst.display());
        }
    }
    Ok(())
}

fn build_appimage(root: &Path) -> Result<(), String> {
    let bin = build_release_binary(root)?;
    let dist = root.join("dist");
    let appdir = dist.join("Purru.AppDir");
    if appdir.exists() {
        fs::remove_dir_all(&appdir).map_err(|e| format!("clean AppDir: {e}"))?;
    }
    fs::create_dir_all(appdir.join("usr/bin")).map_err(|e| e.to_string())?;
    fs::create_dir_all(appdir.join("usr/share/applications")).map_err(|e| e.to_string())?;
    fs::create_dir_all(appdir.join("usr/share/icons/hicolor/256x256/apps"))
        .map_err(|e| e.to_string())?;

    let dst_bin = appdir.join("usr/bin/purru");
    fs::copy(&bin, &dst_bin).map_err(|e| format!("copy bin: {e}"))?;
    fs::set_permissions(&dst_bin, fs::Permissions::from_mode(0o755))
        .map_err(|e| e.to_string())?;

    let apprun = appdir.join("AppRun");
    fs::copy(root.join("packaging/linux/AppRun"), &apprun).map_err(|e| e.to_string())?;
    fs::set_permissions(&apprun, fs::Permissions::from_mode(0o755))
        .map_err(|e| e.to_string())?;

    fs::copy(
        root.join("packaging/linux/purru.desktop"),
        appdir.join("purru.desktop"),
    )
    .map_err(|e| e.to_string())?;
    fs::copy(
        root.join("packaging/linux/purru.desktop"),
        appdir.join("usr/share/applications/purru.desktop"),
    )
    .map_err(|e| e.to_string())?;

    fs::copy(
        root.join("packaging/linux/icons/purru_256.png"),
        appdir.join("purru.png"),
    )
    .map_err(|e| e.to_string())?;
    fs::copy(
        root.join("packaging/linux/icons/purru_256.png"),
        appdir.join("usr/share/icons/hicolor/256x256/apps/purru.png"),
    )
    .map_err(|e| e.to_string())?;

    println!("Staged AppDir -> {}", appdir.display());

    // If appimagetool is installed in PATH or /tmp/appimagetool, build the .AppImage.
    let tool = if Path::new("/tmp/appimagetool").is_file() {
        Some(PathBuf::from("/tmp/appimagetool"))
    } else {
        ProcCommand::new("which")
            .arg("appimagetool")
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()))
    };

    if let Some(appimagetool) = tool {
        let out_img = dist.join("Purru-x86_64.AppImage");
        let mut args = vec![
            "--appimage-extract-and-run".to_string(),
        ];
        if Path::new("/tmp/runtime-x86_64").is_file() {
            args.push("--runtime-file".to_string());
            args.push("/tmp/runtime-x86_64".to_string());
        }
        args.push(appdir.to_string_lossy().to_string());
        args.push(out_img.to_string_lossy().to_string());

        let status = ProcCommand::new(appimagetool)
            .env("ARCH", "x86_64")
            .args(&args)
            .status()
            .map_err(|e| format!("run appimagetool: {e}"))?;
        if !status.success() {
            return Err("appimagetool failed".into());
        }
        println!("Built AppImage -> {}", out_img.display());
    } else {
        println!(
            "Note: appimagetool not found; AppDir is staged at {}.",
            appdir.display()
        );
    }

    Ok(())
}

fn build_tarball(root: &Path) -> Result<(), String> {
    let bin = build_release_binary(root)?;
    let dist = root.join("dist");
    let stage = dist.join("purru-linux-x86_64");
    if stage.exists() {
        fs::remove_dir_all(&stage).map_err(|e| format!("clean tarball stage: {e}"))?;
    }
    fs::create_dir_all(stage.join("icons")).map_err(|e| e.to_string())?;

    let dst_bin = stage.join("purru");
    fs::copy(&bin, &dst_bin).map_err(|e| format!("copy bin: {e}"))?;
    fs::set_permissions(&dst_bin, fs::Permissions::from_mode(0o755))
        .map_err(|e| e.to_string())?;

    fs::copy(
        root.join("packaging/linux/purru.desktop"),
        stage.join("purru.desktop"),
    )
    .map_err(|e| e.to_string())?;
    for sz in [64, 128, 256] {
        let name = format!("purru_{sz}.png");
        fs::copy(
            root.join("packaging/linux/icons").join(&name),
            stage.join("icons").join(&name),
        )
        .map_err(|e| e.to_string())?;
    }

    let tar_path = dist.join("purru-linux-x86_64.tar.gz");
    let status = ProcCommand::new("tar")
        .current_dir(&dist)
        .args(["-czf", "purru-linux-x86_64.tar.gz", "purru-linux-x86_64"])
        .status()
        .map_err(|e| format!("run tar: {e}"))?;
    if !status.success() {
        return Err("tar failed".into());
    }
    let _ = fs::remove_dir_all(&stage);
    println!("Built tarball -> {}", tar_path.display());
    Ok(())
}

fn main() {
    let cli = Cli::parse();
    let root = workspace_root();

    let res = match cli.cmd {
        Command::PackSprite { pet, regen_toml } => pack::pack_pet(&root, &pet, regen_toml).map(|r| {
            println!(
                "Packed pet '{}' ({} rows x {} cols, {}x{} cell) -> {}",
                r.pet,
                r.bands,
                r.cols,
                r.cell_width,
                r.cell_height,
                r.atlas_path.display()
            );
        }),
        Command::BuildRpm => build_rpm(&root),
        Command::BuildAppimage => build_appimage(&root),
        Command::BuildTarball => build_tarball(&root),
    };

    if let Err(err) = res {
        eprintln!("xtask failed: {err}");
        process::exit(1);
    }
}
