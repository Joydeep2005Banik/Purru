use purru_core::{shortest_transition_path, Facing, PetEngine, PetManifest, SpriteAtlas};
use std::path::Path;

fn load_orange_tabby() -> (PetManifest, SpriteAtlas) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let dir = root.join("assets/pets/orange_tabby");
    let toml_str = std::fs::read_to_string(dir.join("pet.toml")).unwrap();
    let manifest = PetManifest::from_toml_str(&toml_str).unwrap();
    let png_bytes = std::fs::read(dir.join("atlas.png")).unwrap();
    let atlas = SpriteAtlas::from_png_bytes(
        &png_bytes,
        manifest.meta.cell_width,
        manifest.meta.cell_height,
    )
    .unwrap();
    (manifest, atlas)
}

#[test]
fn orange_tabby_manifest_and_atlas_validate() {
    let (manifest, atlas) = load_orange_tabby();
    manifest
        .validate_against_atlas(atlas.width, atlas.height)
        .expect("atlas dimensions must fit all 8 rows");
    assert_eq!(manifest.states.len(), 8);
}

#[test]
fn sleep_routes_through_sit_and_idle_to_walk() {
    let (manifest, _) = load_orange_tabby();
    let path = shortest_transition_path(&manifest, "sleep", "walk").unwrap();
    assert_eq!(path, vec!["sit", "idle", "walk"]);
}

#[test]
fn run_routes_smoothly_to_sleep() {
    let (manifest, _) = load_orange_tabby();
    let path = shortest_transition_path(&manifest, "run", "sleep").unwrap();
    assert_eq!(path, vec!["idle", "sit", "sleep"]);
}

#[test]
fn once_clip_stretch_finishes_before_transition() {
    let (manifest, atlas) = load_orange_tabby();
    let mut engine = PetEngine::new(manifest, atlas, 1920, 1.0, 42).unwrap();
    assert!(engine.request_state("stretch"));

    // Step through sit until stretch begins
    for _ in 0..80 {
        let out = engine.tick(0.1);
        if out.state == "stretch" {
            break;
        }
    }
    assert_eq!(engine.current_state(), "stretch");

    // Queue walk right after entering stretch; stretch must complete all 4 frames (4*240ms = 960ms)
    assert!(engine.request_state("walk"));
    let out_mid = engine.tick(0.30);
    assert_eq!(out_mid.state, "stretch", "stretch must not be interrupted mid-clip");

    // Finish remaining stretch frames -> transitions cleanly to idle (first hop toward walk)
    let mut exited_to = String::new();
    for _ in 0..20 {
        let out = engine.tick(0.1);
        if out.state != "stretch" {
            exited_to = out.state;
            break;
        }
    }
    assert_eq!(exited_to, "idle");
}

#[test]
fn movement_clamps_to_screen_bounds_and_flips_facing() {
    let (manifest, atlas) = load_orange_tabby();
    let mut engine = PetEngine::new(manifest, atlas, 400, 1.0, 7).unwrap();
    // Force walk and step long enough to hit right edge and bounce left
    assert!(engine.request_state("walk"));
    let mut hit_right = false;
    let mut saw_flip = false;
    for _ in 0..300 {
        let out = engine.tick(0.05);
        assert!(out.x_px >= 16, "x_px {} below left edge pad", out.x_px);
        assert!(
            out.x_px <= 400 - 128 - 16,
            "x_px {} exceeded right edge pad",
            out.x_px
        );
        if out.x_px >= 400 - 128 - 17 {
            hit_right = true;
        }
        if hit_right && out.flip_x {
            saw_flip = true;
            break;
        }
    }
    assert!(hit_right, "cat should reach right edge while walking");
    assert!(saw_flip, "cat should flip to Facing::Left after hitting right edge");
}

#[test]
fn extensible_row_nine_parses_without_code_changes() {
    let (manifest, atlas) = load_orange_tabby();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let mut toml_str = std::fs::read_to_string(root.join("assets/pets/orange_tabby/pet.toml")).unwrap();
    toml_str = toml_str.replace(
        "transitions = [\"idle\", \"sleep\", \"bat\", \"stretch\"]",
        "transitions = [\"idle\", \"sleep\", \"bat\", \"stretch\", \"groom\"]",
    );
    toml_str.push_str(
        r#"
[states.groom]
row = 8
frames = 4
frame_ms = 210
loop_mode = "loop"
speed_px_s = 0.0
min_duration_sec = 3.0
max_duration_sec = 7.0
weight = 12
transitions = ["sit"]
"#,
    );

    let extended = PetManifest::from_toml_str(&toml_str).unwrap();
    let path = shortest_transition_path(&extended, "sleep", "groom").unwrap();
    assert_eq!(path, vec!["sit", "groom"]);

    // Atlas validation catches row 8 when atlas only has 8 rows (rows 0..7)
    assert!(extended.validate_against_atlas(atlas.width, atlas.height).is_err());

    // With a 9-row atlas, validation succeeds cleanly
    let bigger_h = atlas.height + manifest.meta.cell_height;
    assert!(extended.validate_against_atlas(atlas.width, bigger_h).is_ok());
}

#[test]
fn horizontal_flip_mirrors_pixels_accurately() {
    // 2x1 cell: left pixel red, right pixel blue
    let rgba = vec![
        255, 0, 0, 255, // (0,0) red
        0, 0, 255, 255, // (1,0) blue
    ];
    let atlas = SpriteAtlas::from_raw_rgba(2, 1, 2, 1, rgba).unwrap();

    let mut normal = vec![0u8; 8];
    atlas.render_frame_bgra_premul(0, 0, false, 2, 1, &mut normal);
    // BGRA little-endian: pixel 0 is red [0,0,255,255], pixel 1 is blue [255,0,0,255]
    assert_eq!(&normal[0..4], &[0, 0, 255, 255]);
    assert_eq!(&normal[4..8], &[255, 0, 0, 255]);

    let mut flipped = vec![0u8; 8];
    atlas.render_frame_bgra_premul(0, 0, true, 2, 1, &mut flipped);
    assert_eq!(&flipped[0..4], &[255, 0, 0, 255]);
    assert_eq!(&flipped[4..8], &[0, 0, 255, 255]);
}

#[test]
fn facing_helper_flips_symmetrically() {
    assert_eq!(Facing::Right.flipped(), Facing::Left);
    assert_eq!(Facing::Left.flipped(), Facing::Right);
}

#[test]
fn toggle_sleep_and_wake_transitions_promptly_through_valid_states() {
    let (manifest, atlas) = load_orange_tabby();
    let mut engine = PetEngine::new(manifest, atlas, 1920, 1.0, 99).unwrap();
    assert!(engine.request_state("walk"));
    for _ in 0..80 {
        if engine.tick(0.1).state == "walk" {
            break;
        }
    }
    assert_eq!(engine.current_state(), "walk");

    // User triggers Nap (Sleep): must route walk -> idle -> sit -> sleep within ~1.5s
    assert!(engine.toggle_sleep_or_wake());
    let mut visited = vec![engine.current_state().to_string()];
    for _ in 0..25 {
        let out = engine.tick(0.1);
        if visited.last().map(String::as_str) != Some(out.state.as_str()) {
            visited.push(out.state);
        }
        if engine.current_state() == "sleep" {
            break;
        }
    }
    assert_eq!(visited, vec!["walk", "idle", "sit", "sleep"]);

    // User immediately triggers Wake Up: must not wait 14s sleep min_duration_sec
    assert!(!engine.toggle_sleep_or_wake());
    let mut wake_visited = vec![engine.current_state().to_string()];
    for _ in 0..25 {
        let out = engine.tick(0.1);
        if wake_visited.last().map(String::as_str) != Some(out.state.as_str()) {
            wake_visited.push(out.state);
        }
        if engine.current_state() == "idle" {
            break;
        }
    }
    assert_eq!(wake_visited, vec!["sleep", "sit", "idle"]);
}

#[test]
fn custom_demo_stage_bounds_clamp_within_rightmost_420px_and_flip() {
    let (manifest, atlas) = load_orange_tabby();
    let screen_w = 1920;
    let mut engine = PetEngine::new(manifest, atlas, screen_w, 1.0, 1).unwrap();
    engine.set_autonomous_brain(false);

    let (rw, _) = engine.render_size();
    let min_x = (screen_w - 420) as f64;
    let max_x = (screen_w - rw as i32 - 25) as f64;
    engine.set_custom_x_bounds(min_x, max_x);
    engine.set_x_px(min_x + 40.0);
    engine.set_facing(Facing::Left);
    assert!(engine.request_urgent_state("run"));

    let mut saw_bounce_right = false;
    for _ in 0..80 {
        let out = engine.tick(0.05);
        assert!(out.x_px >= min_x as i32, "x {} left stage", out.x_px);
        assert!(out.x_px <= max_x as i32, "x {} exceeded right pad", out.x_px);
        if out.x_px <= min_x as i32 + 1 && !out.flip_x {
            saw_bounce_right = true;
        }
    }
    assert!(saw_bounce_right, "pet should bounce right at stage left edge");
}

#[test]
fn validate_schema_rejects_atlas_path_traversal() {
    let (mut manifest, _) = load_orange_tabby();
    for bad_path in ["../../etc/passwd", "/etc/passwd", "./atlas.png", ""] {
        manifest.meta.atlas = bad_path.to_string();
        let err = manifest.validate_schema().unwrap_err();
        assert!(
            err.contains("invalid meta.atlas path"),
            "unexpected error for {bad_path:?}: {err}"
        );
    }
    manifest.meta.atlas = "sub/atlas.png".to_string();
    assert!(manifest.validate_schema().is_ok());
}

