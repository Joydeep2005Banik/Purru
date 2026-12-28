use purru_core::{Facing, PetEngine, PetManifest, SpriteAtlas};
use purru_platform::{create_overlay, AnchorMode, OverlayConfig, OverlayEvent};
#[cfg(target_os = "linux")]
use purru_platform::WakeupSignal;
use std::io::{self, BufRead};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

enum DemoCmd {
    State(String),
    Facing(Facing),
    Quit,
}

static SHOULD_QUIT: AtomicBool = AtomicBool::new(false);

extern "C" fn on_signal(_sig: i32) {
    SHOULD_QUIT.store(true, Ordering::SeqCst);
}

fn install_signal_handlers() {
    extern "C" {
        fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize;
    }
    unsafe {
        signal(2, on_signal);
        signal(15, on_signal);
    }
}

fn compute_stage_bounds(
    screen_width: i32,
    render_width: u32,
    stage_width: i32,
    right_pad: i32,
) -> (f64, f64) {
    let min_x = (screen_width - stage_width).max(0) as f64;
    let max_x = (screen_width - render_width as i32 - right_pad)
        .max(min_x as i32) as f64;
    (min_x, max_x)
}

fn main() {
    install_signal_handlers();

    let pet = std::env::var("PURRU_DEMO_PET").unwrap_or_else(|_| "orange_tabby".to_string());
    let scale: f32 = std::env::var("PURRU_DEMO_SCALE")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1.0_f32)
        .clamp(0.5, 4.0);
    let stage_width: i32 = std::env::var("PURRU_DEMO_STAGE_WIDTH")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(420);
    let right_pad: i32 = std::env::var("PURRU_DEMO_RIGHT_PAD")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(25);
    let center_from_right: Option<i32> = std::env::var("PURRU_DEMO_CENTER_FROM_RIGHT")
        .ok()
        .and_then(|s| s.parse().ok());
    let anchor_mode = match std::env::var("PURRU_DEMO_ANCHOR").as_deref() {
        Ok("workarea") => AnchorMode::Workarea,
        _ => AnchorMode::ScreenBottom,
    };

    let pet_dir = Path::new("assets/pets").join(&pet);
    let toml_str = std::fs::read_to_string(pet_dir.join("pet.toml"))
        .expect("run scripts/demo.py from repository root (missing assets/pets/<pet>/pet.toml)");
    let manifest = PetManifest::from_toml_str(&toml_str).expect("valid pet.toml");
    let png_bytes = std::fs::read(pet_dir.join(&manifest.meta.atlas)).expect("atlas.png");
    let atlas = SpriteAtlas::from_png_bytes(
        &png_bytes,
        manifest.meta.cell_width,
        manifest.meta.cell_height,
    )
    .expect("decode atlas.png");

    let init_w = ((manifest.meta.cell_width as f32) * scale).round().max(16.0) as u32;
    let init_h = ((manifest.meta.cell_height as f32) * scale).round().max(16.0) as u32;
    #[cfg(target_os = "linux")]
    let wakeup = WakeupSignal::new().expect("eventfd");

    let mut overlay = create_overlay(OverlayConfig {
        anchor_mode,
        logical_width: init_w,
        logical_height: init_h,
        namespace: "purru-demo".to_string(),
        #[cfg(target_os = "linux")]
        wakeup: Some(wakeup.clone()),
    })
    .expect("initialize overlay");

    let mut engine =
        PetEngine::new(manifest, atlas, overlay.screen_width(), scale, 1).expect("init engine");
    engine.set_autonomous_brain(false);

    let (rw, _rh) = engine.render_size();
    let (min_x, max_x) =
        compute_stage_bounds(overlay.screen_width(), rw, stage_width, right_pad);
    engine.set_custom_x_bounds(min_x, max_x);
    let start_x = match center_from_right {
        Some(offset) => (overlay.screen_width() as f64 - offset as f64 - (rw as f64 / 2.0))
            .clamp(min_x, max_x),
        None => min_x + (max_x - min_x) * 0.65,
    };
    engine.set_x_px(start_x);
    engine.set_facing(Facing::Left);

    println!(
        "READY backend={} screen_width={} min_x={:.0} max_x={:.0} start_x={:.0} sprite_w={} sprite_h={}",
        overlay.backend_name(),
        overlay.screen_width(),
        min_x,
        max_x,
        start_x,
        init_w,
        init_h
    );

    let (tx, rx) = mpsc::channel::<DemoCmd>();
    #[cfg(target_os = "linux")]
    let wake_stdin = wakeup.clone();
    std::thread::spawn(move || {
        let stdin = io::stdin();
        for line in stdin.lock().lines().map_while(Result::ok) {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if trimmed.eq_ignore_ascii_case("QUIT") {
                let _ = tx.send(DemoCmd::Quit);
                #[cfg(target_os = "linux")]
                wake_stdin.notify();
                break;
            } else if let Some(rest) = trimmed.strip_prefix("STATE ") {
                let _ = tx.send(DemoCmd::State(rest.trim().to_string()));
                #[cfg(target_os = "linux")]
                wake_stdin.notify();
            } else if let Some(rest) = trimmed.strip_prefix("FACING ") {
                let f = match rest.trim().to_ascii_lowercase().as_str() {
                    "left" => Facing::Left,
                    _ => Facing::Right,
                };
                let _ = tx.send(DemoCmd::Facing(f));
                #[cfg(target_os = "linux")]
                wake_stdin.notify();
            }
        }
        let _ = tx.send(DemoCmd::Quit);
        #[cfg(target_os = "linux")]
        wake_stdin.notify();
    });

    let mut pixel_buf = Vec::new();
    let mut last_tick = Instant::now();
    let mut first_present = true;

    while !SHOULD_QUIT.load(Ordering::Relaxed) {
        while let Ok(cmd) = rx.try_recv() {
            match cmd {
                DemoCmd::State(st) => {
                    engine.request_urgent_state(&st);
                }
                DemoCmd::Facing(f) => {
                    engine.set_facing(f);
                }
                DemoCmd::Quit => {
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
            if overlay.present_bgra_premul(buf_w, buf_h, &pixel_buf).is_err() {
                break;
            }
        }

        let sleep_ms = (out.next_wake_after_sec * 1000.0).clamp(4.0, 120.0) as i32;
        match overlay.poll_events(sleep_ms) {
            Ok(events) => {
                for ev in events {
                    match ev {
                        OverlayEvent::OutputChanged { screen_width, .. } => {
                            let (lw, _) = engine.render_size();
                            let (new_min, new_max) =
                                compute_stage_bounds(screen_width, lw, stage_width, right_pad);
                            engine.set_screen_width(screen_width);
                            engine.set_custom_x_bounds(new_min, new_max);
                        }
                        OverlayEvent::Closed => {
                            SHOULD_QUIT.store(true, Ordering::Relaxed);
                        }
                    }
                }
            }
            Err(_) => std::thread::sleep(Duration::from_millis(16)),
        }
    }
}

