use crate::{AnchorMode, OverlayBackend, OverlayConfig, OverlayEvent, WakeupSignal};
use rustix::event::{poll, PollFd, PollFlags};
use std::thread;
use std::time::Duration;
use x11rb::connection::Connection;
use x11rb::protocol::shape;
use x11rb::protocol::xfixes::ConnectionExt as XFixesExt;
use x11rb::protocol::xproto::{
    AtomEnum, ColormapAlloc, ConnectionExt as XProtoExt, CreateWindowAux, EventMask,
    ImageFormat, PropMode, VisualClass, Window, WindowClass,
};
use x11rb::wrapper::ConnectionExt as _;

pub struct X11Overlay {
    conn: x11rb::rust_connection::RustConnection,
    window: Window,
    gc: u32,
    screen_width: i32,
    screen_height: i32,
    workarea_bottom: i32,
    anchor_mode: AnchorMode,
    width: u32,
    height: u32,
    last_x: i32,
    last_y: i32,
    wakeup: Option<WakeupSignal>,
}

impl X11Overlay {
    pub fn new(cfg: &OverlayConfig) -> Result<Self, String> {
        let (conn, screen_num) =
            x11rb::connect(None).map_err(|e| format!("x11 connect: {e}"))?;
        let setup = conn.setup();
        let screen = &setup.roots[screen_num];
        let screen_width = screen.width_in_pixels as i32;
        let screen_height = screen.height_in_pixels as i32;

        // Find 32-bit ARGB TrueColor visual for clean per-pixel transparency.
        let visual_id = screen
            .allowed_depths
            .iter()
            .filter(|d| d.depth == 32)
            .flat_map(|d| d.visuals.iter())
            .find(|v| v.class == VisualClass::TRUE_COLOR)
            .map(|v| v.visual_id)
            .ok_or_else(|| "no 32-bit ARGB TrueColor X11 visual found".to_string())?;

        let colormap = conn
            .generate_id()
            .map_err(|e| format!("x11 colormap id: {e}"))?;
        conn.create_colormap(ColormapAlloc::NONE, colormap, screen.root, visual_id)
            .map_err(|e| format!("x11 create_colormap: {e}"))?;

        let window = conn
            .generate_id()
            .map_err(|e| format!("x11 window id: {e}"))?;

        let workarea_bottom = query_workarea_bottom(&conn, screen.root, screen_height);
        let y = match cfg.anchor_mode {
            AnchorMode::ScreenBottom => screen_height - cfg.logical_height as i32,
            AnchorMode::Workarea => workarea_bottom - cfg.logical_height as i32,
        };

        let aux = CreateWindowAux::new()
            .background_pixel(0)
            .border_pixel(0)
            .override_redirect(1)
            .colormap(colormap)
            .event_mask(EventMask::STRUCTURE_NOTIFY);

        conn.create_window(
            32,
            window,
            screen.root,
            0,
            y as i16,
            cfg.logical_width as u16,
            cfg.logical_height as u16,
            0,
            WindowClass::INPUT_OUTPUT,
            visual_id,
            &aux,
        )
        .map_err(|e| format!("x11 create_window: {e}"))?;

        // Set EWMH dock + always-on-top hints.
        set_dock_hints(&conn, window);

        // Empty input shape region via XFixes for true click-through.
        if conn.xfixes_query_version(5, 0).is_ok() {
            if let Ok(region) = conn.generate_id() {
                let _ = conn.xfixes_create_region(region, &[]);
                let _ = conn.xfixes_set_window_shape_region(window, shape::SK::INPUT, 0, 0, region);
                let _ = conn.xfixes_destroy_region(region);
            }
        }

        let gc = conn.generate_id().map_err(|e| format!("x11 gc id: {e}"))?;
        conn.create_gc(gc, window, &Default::default())
            .map_err(|e| format!("x11 create_gc: {e}"))?;

        conn.map_window(window)
            .map_err(|e| format!("x11 map_window: {e}"))?;
        let _ = conn.flush();

        Ok(Self {
            conn,
            window,
            gc,
            screen_width,
            screen_height,
            workarea_bottom,
            anchor_mode: cfg.anchor_mode,
            width: cfg.logical_width,
            height: cfg.logical_height,
            last_x: 0,
            last_y: y,
            wakeup: cfg.wakeup.clone(),
        })
    }

    fn target_y(&self) -> i32 {
        match self.anchor_mode {
            AnchorMode::ScreenBottom => self.screen_height - self.height as i32,
            AnchorMode::Workarea => self.workarea_bottom - self.height as i32,
        }
    }
}

impl OverlayBackend for X11Overlay {
    fn backend_name(&self) -> &'static str {
        "x11-overlay"
    }

    fn screen_width(&self) -> i32 {
        self.screen_width
    }

    fn scale_factor(&self) -> i32 {
        1
    }

    fn set_sprite_size(&mut self, logical_w: u32, logical_h: u32) -> Result<(), String> {
        self.width = logical_w;
        self.height = logical_h;
        let y = self.target_y();
        self.last_y = y;
        let _ = self.conn.configure_window(
            self.window,
            &x11rb::protocol::xproto::ConfigureWindowAux::new()
                .y(y)
                .width(logical_w)
                .height(logical_h),
        );
        Ok(())
    }

    fn set_x(&mut self, logical_x: i32) {
        if logical_x != self.last_x {
            self.last_x = logical_x;
            let _ = self.conn.configure_window(
                self.window,
                &x11rb::protocol::xproto::ConfigureWindowAux::new().x(logical_x),
            );
        }
    }

    fn present_bgra_premul(
        &mut self,
        buf_w: u32,
        buf_h: u32,
        pixels: &[u8],
    ) -> Result<(), String> {
        self.conn
            .put_image(
                ImageFormat::Z_PIXMAP,
                self.window,
                self.gc,
                buf_w as u16,
                buf_h as u16,
                0,
                0,
                0,
                32,
                pixels,
            )
            .map_err(|e| format!("x11 put_image: {e}"))?;
        let _ = self.conn.flush();
        Ok(())
    }

    fn poll_events(&mut self, timeout_ms: i32) -> Result<Vec<OverlayEvent>, String> {
        while let Ok(Some(_ev)) = self.conn.poll_for_event() {}
        if timeout_ms > 0 {
            if let Some(ref w) = self.wakeup {
                let fd = w.as_fd();
                let mut fds = [PollFd::new(&fd, PollFlags::IN)];
                if let Ok(n) = poll(&mut fds, timeout_ms.min(50)) {
                    if n > 0 {
                        w.drain();
                    }
                }
            } else {
                thread::sleep(Duration::from_millis(timeout_ms.min(50) as u64));
            }
        }
        Ok(Vec::new())
    }
}

fn query_workarea_bottom(
    conn: &x11rb::rust_connection::RustConnection,
    root: Window,
    fallback_h: i32,
) -> i32 {
    let Ok(atom_cookie) = conn.intern_atom(false, b"_NET_WORKAREA") else {
        return fallback_h;
    };
    let Ok(atom_reply) = atom_cookie.reply() else {
        return fallback_h;
    };
    let Ok(prop_cookie) = conn.get_property(false, root, atom_reply.atom, AtomEnum::CARDINAL, 0, 4)
    else {
        return fallback_h;
    };
    if let Ok(prop) = prop_cookie.reply() {
        if let Some(mut vals) = prop.value32() {
            let _x = vals.next();
            let y = vals.next().unwrap_or(0) as i32;
            let _w = vals.next();
            if let Some(h) = vals.next() {
                return y + h as i32;
            }
        }
    }
    fallback_h
}

fn set_dock_hints(conn: &x11rb::rust_connection::RustConnection, window: Window) {
    if let (Ok(ty), Ok(dock)) = (
        conn.intern_atom(false, b"_NET_WM_WINDOW_TYPE"),
        conn.intern_atom(false, b"_NET_WM_WINDOW_TYPE_DOCK"),
    ) {
        if let (Ok(ty_r), Ok(dock_r)) = (ty.reply(), dock.reply()) {
            let _ = conn.change_property32(
                PropMode::REPLACE,
                window,
                ty_r.atom,
                AtomEnum::ATOM,
                &[dock_r.atom],
            );
        }
    }
}
