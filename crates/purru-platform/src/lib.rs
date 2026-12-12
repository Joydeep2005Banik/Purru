#[cfg(target_os = "linux")]
mod linux_wayland;
#[cfg(target_os = "linux")]
mod linux_x11;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorMode {
    /// Absolute bottom edge of the primary monitor, overlapping panels/taskbars.
    ScreenBottom,
    /// Top edge of the bottom panel/taskbar (workarea bottom).
    Workarea,
}

#[derive(Debug, Clone)]
pub struct OverlayConfig {
    pub anchor_mode: AnchorMode,
    pub logical_width: u32,
    pub logical_height: u32,
    pub namespace: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverlayEvent {
    OutputChanged { screen_width: i32, scale_factor: i32 },
    Closed,
}

/// Platform-agnostic overlay window abstraction implemented per OS backend.
pub trait OverlayBackend {
    fn backend_name(&self) -> &'static str;
    fn screen_width(&self) -> i32;
    fn scale_factor(&self) -> i32;
    fn set_sprite_size(&mut self, logical_w: u32, logical_h: u32) -> Result<(), String>;
    fn set_x(&mut self, logical_x: i32);
    fn present_bgra_premul(
        &mut self,
        buf_w: u32,
        buf_h: u32,
        pixels: &[u8],
    ) -> Result<(), String>;
    fn poll_events(&mut self, timeout_ms: i32) -> Result<Vec<OverlayEvent>, String>;
}

pub fn create_overlay(cfg: OverlayConfig) -> Result<Box<dyn OverlayBackend>, String> {
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            match linux_wayland::WaylandLayerOverlay::new(&cfg) {
                Ok(wl) => {
                    log::info!("Using Wayland wlr-layer-shell overlay backend");
                    return Ok(Box::new(wl));
                }
                Err(err) => {
                    log::warn!("Wayland layer-shell unavailable ({err}); trying X11 fallback");
                }
            }
        }
        let x11 = linux_x11::X11Overlay::new(&cfg)?;
        log::info!("Using X11 overlay fallback backend");
        Ok(Box::new(x11))
    }

    #[cfg(target_os = "windows")]
    {
        let _ = cfg;
        Err("Windows backend planned for Phase 2".into())
    }

    #[cfg(target_os = "macos")]
    {
        let _ = cfg;
        Err("macOS backend planned for Phase 2".into())
    }
}
