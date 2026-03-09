use crab::{comps, config::BAR_HEIGHT};
use fontdue::layout::{CoordinateSystem, Layout};
use rustix::event::{PollFd, PollFlags};
use smithay_client_toolkit::{
    compositor::CompositorState,
    output::OutputState,
    registry::RegistryState,
    shell::{
        WaylandSurface,
        wlr_layer::{Anchor, KeyboardInteractivity, Layer, LayerShell},
    },
    shm::{Shm, slot::SlotPool},
};
use std::{
    os::fd::AsFd,
    time::{Duration, Instant},
};
use wayland_client::{Connection, globals::registry_queue_init, protocol::wl_shm};

fn main() {
    let conn = Connection::connect_to_env().expect("failed to connect to Wayland display");
    let (globals, mut event_queue) = registry_queue_init(&conn).expect("failed to init registry");
    let qh = event_queue.handle();

    let comp = CompositorState::bind(&globals, &qh).expect("compositor not available");
    let layer_shell = LayerShell::bind(&globals, &qh).expect("layer shell not available");
    let shm = Shm::bind(&globals, &qh).expect("shm not available");

    // Create the wl_surface and layer surface
    let surface = comp.create_surface(&qh);
    let layer_surface = layer_shell.create_layer_surface(
        &qh,
        surface,
        Layer::Top,   // render above normal windows
        Some("crab"), // namespace (identifies your bar)
        None,         // no specific output — compositor picks one
    );

    // Anchor to top, span full width, fixed height
    layer_surface.set_anchor(Anchor::TOP | Anchor::LEFT | Anchor::RIGHT);
    layer_surface.set_size(0, BAR_HEIGHT); // 0 width = stretch to fill
    layer_surface.set_exclusive_zone(BAR_HEIGHT as i32); // reserve space so windows don't overlap
    layer_surface.set_keyboard_interactivity(KeyboardInteractivity::None);
    layer_surface.wl_surface().set_opaque_region(None);
    {
        let this = &layer_surface;
        this.wl_surface().commit();
    };

    let mut pool =
        SlotPool::new(1920 * BAR_HEIGHT as usize * 4, &shm).expect("failed to create pool");
    let stride = 1920 as i32 * 4;
    let (buffer, _canvas) = pool
        .create_buffer(
            1920 as i32,
            BAR_HEIGHT as i32,
            stride,
            wl_shm::Format::Argb8888,
        )
        .expect("failed creating the buffer");

    let font_layout = Layout::new(CoordinateSystem::PositiveYDown);

    let mut bar = crab::bar::Bar {
        reg: RegistryState::new(&globals),
        out: OutputState::new(&globals, &qh),
        comp,
        layer_shell,
        buffer,
        shm,
        last_rendering: Instant::now(),
        layer_surface: Some(layer_surface),
        pool: Some(pool),
        width: 1920,
        height: BAR_HEIGHT,
        running: true,
        font_layout,
        modules: vec![Box::new(comps::benchmark::Benchmark::new())],
    };

    // Event loop
    while bar.running {
        event_queue.flush().unwrap();
        let fd = conn.as_fd();
        let mut fds = [PollFd::new(&fd, PollFlags::IN)];
        rustix::event::poll(&mut fds, Some(&Duration::from_secs(1).try_into().unwrap())).unwrap();

        event_queue.dispatch_pending(&mut bar).unwrap();
        if bar.last_rendering.elapsed() >= Duration::from_secs(1) {
            bar.draw(&qh);
        }
    }
}
