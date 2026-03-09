use fontdue::layout::Layout;
use smithay_client_toolkit::{
    compositor::{CompositorHandler, CompositorState},
    delegate_compositor, delegate_layer, delegate_output, delegate_registry, delegate_shm,
    output::{OutputHandler, OutputState},
    registry::{ProvidesRegistryState, RegistryState},
    registry_handlers,
    shell::{
        WaylandSurface,
        wlr_layer::{LayerShell, LayerShellHandler, LayerSurface, LayerSurfaceConfigure},
    },
    shm::{
        Shm, ShmHandler,
        slot::{Buffer, SlotPool},
    },
};
use std::time::Instant;
use wayland_client::protocol::wl_shm;
use wayland_client::{
    Connection, QueueHandle,
    protocol::{wl_output, wl_surface},
};

use crate::{
    comps::BarComp,
    config::{BAR_HEIGHT, DEFAULT_BACKGROUND},
};

pub struct Bar {
    pub reg: RegistryState,
    pub out: OutputState,
    pub comp: CompositorState,
    pub layer_shell: LayerShell,
    pub shm: Shm,
    pub layer_surface: Option<LayerSurface>,
    pub pool: Option<SlotPool>,
    pub buffer: Buffer,
    pub width: u32,
    pub height: u32,
    pub last_rendering: Instant,
    pub font_layout: Layout,
    pub running: bool,
    pub modules: Vec<Box<dyn BarComp>>,
}

impl Bar {
    pub fn draw(&mut self, _qh: &QueueHandle<Self>) {
        let Some(pool) = self.pool.as_mut() else {
            return;
        };

        let Some(layer_surface) = self.layer_surface.as_ref() else {
            return;
        };

        let canvas = self.buffer.canvas(pool).unwrap();

        canvas
            .chunks_mut(4)
            .for_each(|pixel| DEFAULT_BACKGROUND.write_to(pixel));

        self.modules
            .iter_mut()
            .for_each(|m| m.update(canvas, self.width as usize));

        let surface = layer_surface.wl_surface();
        self.buffer
            .attach_to(surface)
            .expect("failed attaching the buffer");
        surface.damage_buffer(0, 0, self.width as i32, self.height as i32);
        self.last_rendering = Instant::now();

        surface.commit();
    }
}

impl CompositorHandler for Bar {
    fn scale_factor_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: i32,
    ) {
    }
    fn transform_changed(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: wl_output::Transform,
    ) {
    }
    fn frame(&mut self, _: &Connection, qh: &QueueHandle<Self>, _: &wl_surface::WlSurface, _: u32) {
        self.draw(qh);
    }
    fn surface_enter(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }
    fn surface_leave(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: &wl_surface::WlSurface,
        _: &wl_output::WlOutput,
    ) {
    }
}

impl OutputHandler for Bar {
    fn output_state(&mut self) -> &mut OutputState {
        &mut self.out
    }
    fn new_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn update_output(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
    fn output_destroyed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: wl_output::WlOutput) {}
}

impl LayerShellHandler for Bar {
    fn closed(&mut self, _: &Connection, _: &QueueHandle<Self>, _: &LayerSurface) {
        self.running = false;
    }

    fn configure(
        &mut self,
        _: &Connection,
        qh: &QueueHandle<Self>,
        _layer: &LayerSurface,
        configure: LayerSurfaceConfigure,
        _serial: u32,
    ) {
        self.width = if configure.new_size.0 == 0 {
            1920
        } else {
            configure.new_size.0
        };
        self.height = BAR_HEIGHT;

        // Recreate pool and buffer at the correct size
        let stride = self.width as i32 * 4;
        let mut pool = SlotPool::new(self.width as usize * self.height as usize * 4, &self.shm)
            .expect("failed to create pool");
        let (buffer, _) = pool
            .create_buffer(
                self.width as i32,
                self.height as i32,
                stride,
                wl_shm::Format::Argb8888,
            )
            .expect("failed creating buffer");

        self.pool = Some(pool);
        self.buffer = buffer;

        self.draw(qh);
    }
}

impl ShmHandler for Bar {
    fn shm_state(&mut self) -> &mut Shm {
        &mut self.shm
    }
}

impl ProvidesRegistryState for Bar {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.reg
    }
    registry_handlers![OutputState];
}

delegate_compositor!(Bar);
delegate_output!(Bar);
delegate_layer!(Bar);
delegate_shm!(Bar);
delegate_registry!(Bar);
