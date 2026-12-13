use crate::{AnchorMode, OverlayBackend, OverlayConfig, OverlayEvent, WakeupSignal};
use rustix::event::{poll, PollFd, PollFlags};
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState, Region},
    delegate_compositor, delegate_layer, delegate_output, delegate_registry, delegate_shm,
    output::{OutputHandler, OutputState},
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    shell::{
        wlr_layer::{
            Anchor, KeyboardInteractivity, Layer, LayerShell, LayerShellHandler, LayerSurface,
            LayerSurfaceConfigure,
        },
        WaylandSurface,
    },
    shm::{
        slot::{Buffer, SlotPool},
        Shm, ShmHandler,
    },
};
use wayland_client::{
    globals::registry_queue_init,
    protocol::{wl_output, wl_shm, wl_surface},
    Connection, EventQueue, QueueHandle,
};

struct WaylandState {
    registry_state: RegistryState,
    output_state: OutputState,
    shm: Shm,
    layer: LayerSurface,
    configured: bool,
    closed: bool,
    screen_width: i32,
    scale_factor: i32,
    pending_output_event: bool,
}

impl WaylandState {
    fn refresh_primary_output(&mut self) {
        let mut chosen_w = None;
        let mut chosen_scale = 1;

        for output in self.output_state.outputs() {
            if let Some(info) = self.output_state.info(&output) {
                let w = info
                    .logical_size
                    .map(|(w, _)| w)
                    .or_else(|| info.modes.first().map(|m| m.dimensions.0));
                if let Some(w) = w {
                    chosen_w = Some(w.max(320));
                    chosen_scale = info.scale_factor.max(1);
                    break;
                }
            }
        }

        if let Some(w) = chosen_w {
            if w != self.screen_width || chosen_scale != self.scale_factor {
                self.screen_width = w;
                self.scale_factor = chosen_scale;
                self.pending_output_event = true;
            }
        }
    }
}

impl CompositorHandler for WaylandState {
    fn scale_factor_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        new_factor: i32,
    ) {
        let nf = new_factor.max(1);
        if nf != self.scale_factor {
            self.scale_factor = nf;
            self.pending_output_event = true;
        }
    }

    fn transform_changed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _new_transform: wl_output::Transform,
    ) {
    }

    fn frame(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _time: u32,
    ) {
    }

    fn surface_enter(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        output: &wl_output::WlOutput,
    ) {
        if let Some(info) = self.output_state.info(output) {
            if let Some((w, _)) = info.logical_size {
                self.screen_width = w.max(320);
                self.scale_factor = info.scale_factor.max(1);
                self.pending_output_event = true;
            }
        }
    }

    fn surface_leave(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _surface: &wl_surface::WlSurface,
        _output: &wl_output::WlOutput,
    ) {
    }
}

impl OutputHandler for WaylandState {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.output_state
    }

    fn new_output(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
        self.refresh_primary_output();
    }

    fn update_output(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
        self.refresh_primary_output();
    }

    fn output_destroyed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _output: wl_output::WlOutput,
    ) {
        self.refresh_primary_output();
    }
}

impl LayerShellHandler for WaylandState {
    fn closed(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _layer: &LayerSurface) {
        self.closed = true;
    }

    fn configure(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _layer: &LayerSurface,
        _configure: LayerSurfaceConfigure,
        _serial: u32,
    ) {
        self.configured = true;
    }
}

impl ShmHandler for WaylandState {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl ProvidesRegistryState for WaylandState {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }
    registry_handlers![OutputState];
}

delegate_compositor!(WaylandState);
delegate_output!(WaylandState);
delegate_layer!(WaylandState);
delegate_shm!(WaylandState);
delegate_registry!(WaylandState);

pub struct WaylandLayerOverlay {
    conn: Connection,
    event_queue: EventQueue<WaylandState>,
    state: WaylandState,
    pool: SlotPool,
    active_buffer: Option<Buffer>,
    logical_w: u32,
    logical_h: u32,
    last_x: i32,
    wakeup: Option<WakeupSignal>,
}

impl WaylandLayerOverlay {
    pub fn new(cfg: &OverlayConfig) -> Result<Self, String> {
        let conn = Connection::connect_to_env().map_err(|e| format!("wayland connect: {e}"))?;
        let (globals, mut event_queue) =
            registry_queue_init(&conn).map_err(|e| format!("wayland registry: {e}"))?;
        let qh = event_queue.handle();

        let compositor =
            CompositorState::bind(&globals, &qh).map_err(|e| format!("wl_compositor: {e}"))?;
        let layer_shell =
            LayerShell::bind(&globals, &qh).map_err(|e| format!("zwlr_layer_shell_v1: {e}"))?;
        let shm = Shm::bind(&globals, &qh).map_err(|e| format!("wl_shm: {e}"))?;

        let surface = compositor.create_surface(&qh);
        // Empty wl_region guarantees 100% OS-level click/scroll passthrough.
        let empty_region =
            Region::new(&compositor).map_err(|e| format!("create wl_region: {e}"))?;
        surface.set_input_region(Some(empty_region.wl_region()));

        let (shell_layer, excl_zone) = match cfg.anchor_mode {
            AnchorMode::ScreenBottom => (Layer::Overlay, -1),
            AnchorMode::Workarea => (Layer::Top, 0),
        };

        let layer = layer_shell.create_layer_surface(
            &qh,
            surface,
            shell_layer,
            Some(cfg.namespace.clone()),
            None,
        );
        layer.set_anchor(Anchor::BOTTOM | Anchor::LEFT);
        layer.set_exclusive_zone(excl_zone);
        layer.set_keyboard_interactivity(KeyboardInteractivity::None);
        layer.set_size(cfg.logical_width, cfg.logical_height);
        layer.set_margin(0, 0, 0, 0);
        layer.commit();

        let pool_bytes = (cfg.logical_width * cfg.logical_height * 4 * 4).max(256 * 256) as usize;
        let pool = SlotPool::new(pool_bytes, &shm).map_err(|e| format!("wl_shm pool: {e}"))?;

        let mut state = WaylandState {
            registry_state: RegistryState::new(&globals),
            output_state: OutputState::new(&globals, &qh),
            shm,
            layer,
            configured: false,
            closed: false,
            screen_width: 1920,
            scale_factor: 1,
            pending_output_event: false,
        };

        // Roundtrip until outputs & initial layer configure arrive.
        for _ in 0..4 {
            event_queue
                .roundtrip(&mut state)
                .map_err(|e| format!("wayland roundtrip: {e}"))?;
            state.refresh_primary_output();
            if state.configured {
                break;
            }
        }
        state.pending_output_event = false;

        Ok(Self {
            conn,
            event_queue,
            state,
            pool,
            active_buffer: None,
            logical_w: cfg.logical_width,
            logical_h: cfg.logical_height,
            last_x: 0,
            wakeup: cfg.wakeup.clone(),
        })
    }
}

impl OverlayBackend for WaylandLayerOverlay {
    fn backend_name(&self) -> &'static str {
        "wayland-wlr-layer-shell"
    }

    fn screen_width(&self) -> i32 {
        self.state.screen_width
    }

    fn scale_factor(&self) -> i32 {
        self.state.scale_factor
    }

    fn set_sprite_size(&mut self, logical_w: u32, logical_h: u32) -> Result<(), String> {
        if self.logical_w == logical_w && self.logical_h == logical_h {
            return Ok(());
        }
        self.logical_w = logical_w;
        self.logical_h = logical_h;
        self.state.layer.set_size(logical_w, logical_h);
        self.state.layer.commit();
        let _ = self.event_queue.roundtrip(&mut self.state);
        Ok(())
    }

    fn set_x(&mut self, logical_x: i32) {
        if logical_x != self.last_x {
            self.last_x = logical_x;
            self.state.layer.set_margin(0, 0, 0, logical_x);
        }
    }

    fn present_bgra_premul(
        &mut self,
        buf_w: u32,
        buf_h: u32,
        pixels: &[u8],
    ) -> Result<(), String> {
        if !self.state.configured {
            return Ok(());
        }
        let stride = (buf_w * 4) as i32;
        let (buffer, canvas) = self
            .pool
            .create_buffer(buf_w as i32, buf_h as i32, stride, wl_shm::Format::Argb8888)
            .map_err(|e| format!("wl_shm create_buffer: {e}"))?;

        let needed = (buf_w * buf_h * 4) as usize;
        if canvas.len() < needed || pixels.len() < needed {
            return Err("buffer size mismatch".into());
        }
        canvas[..needed].copy_from_slice(&pixels[..needed]);

        let wl_surface = self.state.layer.wl_surface();
        let sf = self.state.scale_factor.max(1);
        wl_surface.set_buffer_scale(sf);
        buffer
            .attach_to(wl_surface)
            .map_err(|e| format!("attach buffer: {e}"))?;
        wl_surface.damage_buffer(0, 0, buf_w as i32, buf_h as i32);
        wl_surface.commit();
        self.active_buffer = Some(buffer);
        let _ = self.conn.flush();
        Ok(())
    }

    fn poll_events(&mut self, timeout_ms: i32) -> Result<Vec<OverlayEvent>, String> {
        let mut events = Vec::new();
        self.event_queue
            .dispatch_pending(&mut self.state)
            .map_err(|e| format!("wayland dispatch: {e}"))?;

        let _ = self.conn.flush();
        if let Some(guard) = self.event_queue.prepare_read() {
            let (wayland_ready, wake_ready) = {
                let conn_fd = guard.connection_fd();
                if let Some(ref wakeup) = self.wakeup {
                    let wake_fd = wakeup.as_fd();
                    let mut fds = [
                        PollFd::new(&conn_fd, PollFlags::IN),
                        PollFd::new(&wake_fd, PollFlags::IN),
                    ];
                    match poll(&mut fds, timeout_ms.max(0)) {
                        Ok(n) if n > 0 => (
                            fds[0].revents().contains(PollFlags::IN),
                            fds[1].revents().contains(PollFlags::IN),
                        ),
                        _ => (false, false),
                    }
                } else {
                    let mut fds = [PollFd::new(&conn_fd, PollFlags::IN)];
                    match poll(&mut fds, timeout_ms.max(0)) {
                        Ok(n) if n > 0 => (fds[0].revents().contains(PollFlags::IN), false),
                        _ => (false, false),
                    }
                }
            };
            if wayland_ready {
                let _ = guard.read();
            } else {
                drop(guard);
            }
            if wake_ready {
                if let Some(ref wakeup) = self.wakeup {
                    wakeup.drain();
                }
            }
            self.event_queue
                .dispatch_pending(&mut self.state)
                .map_err(|e| format!("wayland dispatch after read: {e}"))?;
        }

        if self.state.pending_output_event {
            self.state.pending_output_event = false;
            events.push(OverlayEvent::OutputChanged {
                screen_width: self.state.screen_width,
                scale_factor: self.state.scale_factor,
            });
        }
        if self.state.closed {
            events.push(OverlayEvent::Closed);
        }
        Ok(events)
    }
}
