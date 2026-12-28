mod assets;
mod command;
#[cfg(target_os = "linux")]
mod tray;

use assets::CoatRegistry;
use clap::{Parser, ValueEnum};
use command::TrayCommand;
use purru_core::PetEngine;
use purru_platform::{create_overlay, AnchorMode, OverlayConfig, OverlayEvent};
#[cfg(target_os = "linux")]
use purru_platform::WakeupSignal;
use std::path::PathBuf;
use std::process;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliAnchor {
    ScreenBottom,
    Workarea,
}

impl From<CliAnchor> for AnchorMode {
    fn from(value: CliAnchor) -> Self {
        match value {
            CliAnchor::ScreenBottom => AnchorMode::ScreenBottom,
            CliAnchor::Workarea => AnchorMode::Workarea,
        }
    }
}

#[derive(Parser)]
#[command(name = "purru", version, about = "Cozy lightweight 2D pixel-art desktop pet")]
struct Cli {
    /// Bottom anchoring mode
    #[arg(long, value_enum, default_value_t = CliAnchor::ScreenBottom)]
    anchor: CliAnchor,

    /// Display scale factor (1.0 = native 128x112 cell)
    #[arg(long, default_value_t = 1.0)]
    scale: f32,

    /// Cat coat ID (embedded 'orange_tabby' or custom folder under pets dir)
    #[arg(long, default_value = "orange_tabby")]
    pet: String,

    /// Additional developer pet directory to scan for coats
    #[arg(long)]
    pet_dir: Option<PathBuf>,

    /// Optional starting state override (idle, walk, run, sit, sleep, jump, bat, stretch)
    #[arg(long)]
    state: Option<String>,

    /// Disable the system tray icon
    #[arg(long)]
    no_tray: bool,

    /// Quit a running Purru instance cleanly
    #[arg(long)]
    quit: bool,
}

static SHOULD_QUIT: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(_sig: i32) {
    SHOULD_QUIT.store(true, Ordering::SeqCst);
}

#[cfg(target_os = "linux")]
fn install_signal_handlers() {
    extern "C" {
        fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize;
    }
    unsafe {
        signal(2, on_signal); // SIGINT
        signal(15, on_signal); // SIGTERM
    }
}

fn pid_file_path() -> PathBuf {
    if let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR") {
        PathBuf::from(dir).join("purru.pid")
    } else {
        #[cfg(target_os = "linux")]
        let name = format!("purru-{}.pid", rustix::process::getuid().as_raw());
        // macOS already gives each user a private temp directory.
        #[cfg(not(target_os = "linux"))]
        let name = "purru.pid";
        std::env::temp_dir().join(name)
    }
}

#[cfg(target_os = "linux")]
fn send_quit_signal() -> Result<(), String> {
    let path = pid_file_path();
    let pid_str = std::fs::read_to_string(&path)
        .map_err(|_| format!("no running Purru instance found ({})", path.display()))?;
    let pid_num: i32 = pid_str
        .trim()
        .parse()
        .map_err(|_| "corrupt purru.pid file".to_string())?;
    let pid = rustix::process::Pid::from_raw(pid_num)
        .ok_or_else(|| "invalid PID in purru.pid".to_string())?;
    rustix::process::kill_process(pid, rustix::process::Signal::Term)
        .map_err(|e| format!("failed to signal Purru (pid {pid_num}): {e}"))?;
    Ok(())
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    let cli = Cli::parse();

    if cli.quit {
        #[cfg(target_os = "linux")]
        match send_quit_signal() {
            Ok(()) => {
                println!("Sent quit signal to Purru.");
                return;
            }
            Err(e) => {
                eprintln!("{e}");
                process::exit(1);
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            eprintln!("--quit is not yet supported on this OS");
            process::exit(1);
        }
    }

    #[cfg(target_os = "linux")]
    install_signal_handlers();

    let scale = cli.scale.clamp(0.5, 4.0);
    let registry = CoatRegistry::discover(cli.pet_dir.as_deref());
    let (manifest, atlas) = match registry.load(&cli.pet) {
        Ok(res) => res,
        Err(err) => {
            eprintln!("Failed to load pet '{}': {err}", cli.pet);
            process::exit(1);
        }
    };

    let init_w = ((manifest.meta.cell_width as f32) * scale).round().max(16.0) as u32;
    let init_h = ((manifest.meta.cell_height as f32) * scale).round().max(16.0) as u32;

    #[cfg(target_os = "linux")]
    let wakeup = WakeupSignal::new().ok();

    let mut overlay = match create_overlay(OverlayConfig {
        anchor_mode: cli.anchor.into(),
        logical_width: init_w,
        logical_height: init_h,
        namespace: "purru".to_string(),
        #[cfg(target_os = "linux")]
        wakeup: wakeup.clone(),
    }) {
        Ok(o) => o,
        Err(err) => {
            eprintln!("Failed to initialize desktop overlay: {err}");
            process::exit(1);
        }
    };

    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x5075_7272_75);
    let mut engine = match PetEngine::new(manifest, atlas, overlay.screen_width(), scale, seed) {
        Ok(e) => e,
        Err(err) => {
            eprintln!("Failed to start pet engine: {err}");
            process::exit(1);
        }
    };
    if let Some(st) = cli.state.as_deref() {
        engine.request_state(st);
    }

    let pid_path = pid_file_path();
    let _ = std::fs::write(&pid_path, process::id().to_string());

    let (tray_tx, tray_rx) = mpsc::channel();
    #[cfg(target_os = "linux")]
    let tray_handle = if cli.no_tray {
        None
    } else if let Some(wake) = wakeup {
        tray::spawn_tray(registry.list(), cli.pet.clone(), scale, tray_tx, wake)
    } else {
        None
    };

    let mut cur_scale = scale;
    let mut pixel_buf: Vec<u8> = Vec::new();
    let mut last_tick = Instant::now();
    let mut first_present = true;
    let mut last_tray_sleeping = engine.is_sleeping();

    log::info!(
        "Purru started on {} (screen_width={}, scale_factor={})",
        overlay.backend_name(),
        overlay.screen_width(),
        overlay.scale_factor()
    );

    while !SHOULD_QUIT.load(Ordering::Relaxed) {
        while let Ok(cmd) = tray_rx.try_recv() {
            match cmd {
                TrayCommand::ToggleSleep => {
                    let sleeping = engine.toggle_sleep_or_wake();
                    last_tray_sleeping = sleeping;
                    #[cfg(target_os = "linux")]
                    if let Some(ref th) = tray_handle {
                        th.set_sleeping(sleeping);
                    }
                }
                TrayCommand::SetScale(new_scale) => {
                    cur_scale = new_scale.clamp(0.5, 4.0);
                    engine.set_scale(cur_scale);
                    let (lw, lh) = engine.render_size();
                    let _ = overlay.set_sprite_size(lw, lh);
                }
                TrayCommand::SwitchPet(pet_id) => {
                    if let Ok((m, a)) = registry.load(&pet_id) {
                        if engine.swap_pet(m, a, cur_scale).is_ok() {
                            let (lw, lh) = engine.render_size();
                            let _ = overlay.set_sprite_size(lw, lh);
                        }
                    }
                }
                TrayCommand::Quit => {
                    SHOULD_QUIT.store(true, Ordering::Relaxed);
                }
            }
        }
        if SHOULD_QUIT.load(Ordering::Relaxed) {
            break;
        }

        let now = Instant::now();
        let dt = now.duration_since(last_tick).as_secs_f64();
        last_tick = now;

        let out = engine.tick(dt);
        let sleeping_now = engine.is_sleeping();
        if sleeping_now != last_tray_sleeping {
            last_tray_sleeping = sleeping_now;
            #[cfg(target_os = "linux")]
            if let Some(ref th) = tray_handle {
                th.set_sleeping(sleeping_now);
            }
        }
        if out.position_changed || first_present {
            overlay.set_x(out.x_px);
        }

        if out.needs_redraw || first_present {
            first_present = false;
            let (lw, lh) = engine.render_size();
            let sf = overlay.scale_factor().max(1) as u32;
            let buf_w = lw * sf;
            let buf_h = lh * sf;
            let needed = (buf_w * buf_h * 4) as usize;
            if pixel_buf.len() != needed {
                pixel_buf.resize(needed, 0);
            }
            engine.render_current_sized_bgra_premul(buf_w, buf_h, &mut pixel_buf);
            if let Err(err) = overlay.present_bgra_premul(buf_w, buf_h, &pixel_buf) {
                log::warn!("present failed: {err}");
            }
        }

        let sleep_ms = (out.next_wake_after_sec * 1000.0).clamp(4.0, 250.0) as i32;
        match overlay.poll_events(sleep_ms) {
            Ok(events) => {
                for ev in events {
                    match ev {
                        OverlayEvent::OutputChanged { screen_width, .. } => {
                            engine.set_screen_width(screen_width);
                        }
                        OverlayEvent::Closed => {
                            SHOULD_QUIT.store(true, Ordering::Relaxed);
                        }
                    }
                }
            }
            Err(err) => {
                log::warn!("overlay event error: {err}");
                std::thread::sleep(Duration::from_millis(50));
            }
        }
    }

    let _ = std::fs::remove_file(pid_path);
    log::info!("Purru exited cleanly");
}
