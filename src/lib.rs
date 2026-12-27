mod c_interface;
mod graphics_math;
mod ply_c;
mod text_render;
mod tracy;


use std::ffi::{c_int, c_long, c_ulong, c_void};
use std::ptr::null_mut;

use ordered_float::{NotNan, OrderedFloat};

use crate::graphics_math::{LinearGradient, Pixmap, RgbaF64, f64_01_to_u8};
use crate::ply_c::{
    ply_boot_splash_mode_t, ply_buffer_t, ply_event_loop_t, ply_event_loop_watch_for_exit,
    ply_pixel_buffer_fill_with_color, ply_pixel_buffer_get_argb32_data, ply_pixel_buffer_get_height,
    ply_pixel_buffer_get_width, ply_pixel_buffer_t, ply_pixel_display_draw_area,
    ply_pixel_display_get_height, ply_pixel_display_get_width, ply_pixel_display_set_draw_handler,
    ply_pixel_display_t, ply_rectangle_t, ply_trigger_pull, ply_trigger_t,
};


const LOGO_WIDTH: u32 = 113;
const LOGO_HEIGHT: u32 = 113;
const LOGO_CROSS_THICKNESS_HORZ: u32 = 3;
const LOGO_CROSS_THICKNESS_VERT: u32 = 3;
const THROBBER_SIZE_POINTS: f32 = 22.0;


#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
enum PluginState {
    #[default] Idle,
    Booting,
    Password,
}


struct PlymouthPlugin {
    event_loop: Option<EventLoop>,
    displays: Vec<PixelDisplay>,
    full_redraw: bool,
    throbber_pixmaps: Option<Vec<Pixmap>>,
    throbber_pixmap_index: usize,
    state: PluginState,
    password_dots: usize,
}
impl PlymouthPlugin {
    pub fn new() -> Self {
        Self {
            event_loop: None,
            displays: Vec::with_capacity(2),
            full_redraw: false,
            throbber_pixmaps: None,
            throbber_pixmap_index: 0,
            state: PluginState::Idle,
            password_dots: 0,
        }
    }

    pub fn add_display(&mut self, display: PixelDisplay) {
        trace!("adding display");
        self.displays.push(display.clone());
        unsafe {
            ply_pixel_display_set_draw_handler(
                display.as_ptr(),
                Some(pixel_display_draw_handler),
                self.as_user_data(),
            )
        };
        self.full_redraw = true;
        self.process_pending_redraws();
    }

    pub fn remove_display(&mut self, display: PixelDisplay) {
        trace!("removing display");
        self.displays.retain(|d| d.as_ptr() != display.as_ptr());
        self.full_redraw = true;
        self.process_pending_redraws();
    }

    pub fn show_splash_screen(&mut self, event_loop: EventLoop, boot_buffer: Buffer, mode: ply_boot_splash_mode_t) -> bool {
        // remember the event loop as long as feasible
        trace!("showing splash screen");
        self.event_loop = Some(event_loop.clone());
        unsafe {
            ply_event_loop_watch_for_exit(
                event_loop.as_ptr(),
                Some(Self::event_loop_exited),
                self.as_user_data(),
            );
        };
        true
    }

    extern "C" fn event_loop_exited(user_data: *mut c_void, exit_code: c_int, event_loop: *mut ply_event_loop_t) {
        // drop our pointer to the event loop
        trace!("dropping event loop");
        let plugin = Self::from_user_data(user_data);
        plugin.event_loop = None;
    }

    pub fn update_status(&mut self, status: &str) {
        trace!("updating status");
    }

    pub fn on_boot_output(&mut self, output: &str) {
        //trace!("boot output");
    }

    pub fn on_boot_progress(&mut self, duration: f64, fraction_done: f64) {
        self.full_redraw = true;
        self.process_pending_redraws();
    }

    pub fn on_root_mounted(&mut self) {
        trace!("root mounted");
    }

    pub fn hide_splash_screen(&mut self, event_loop: EventLoop) {
        trace!("hiding splash screen");
    }

    pub fn become_idle(&mut self, idle_trigger: Trigger) {
        trace!("we are idle");
        idle_trigger.pull();
    }

    pub fn display_normal(&mut self) {
        self.state = PluginState::Booting;
        self.password_dots = 0;

        self.full_redraw = true;
        self.process_pending_redraws();
    }

    pub fn display_password(&mut self, prompt: &str, bullets: c_int) {
        self.state = PluginState::Password;
        self.password_dots = bullets.max(0).try_into().unwrap();

        self.full_redraw = true;
        self.process_pending_redraws();
    }

    pub fn display_question(&mut self, prompt: &str, entry_text: &str) {
        trace!("question display");
    }

    pub fn display_message(&mut self, message: &str) {
        trace!("message display");
    }

    pub fn validate_input(&mut self, entry_text: &str, add_text: &str) -> bool {
        trace!("validating input");
        true
    }

    fn as_user_data(&mut self) -> *mut c_void {
        let plugin_ptr: *mut Self = &raw mut *self;
        plugin_ptr as *mut c_void
    }

    fn from_user_data(user_data: *mut c_void) -> &'static mut Self {
        let plugin_ptr = user_data as *mut PlymouthPlugin;
        unsafe { &mut *plugin_ptr }
    }

    fn process_pending_redraws(&mut self) {
        for display in &mut self.displays {
            let width_ul: c_ulong = display.get_width();
            let height_ul: c_ulong = display.get_height();
            let width: c_int = width_ul.try_into().unwrap();
            let height: c_int = height_ul.try_into().unwrap();
            display.draw_area(0, 0, width, height);
        }
    }

    pub fn draw(&mut self, mut pixel_buffer: PixelBuffer, display: PixelDisplay) {
        // start with a black background
        let whole_area = display.get_area();
        let zero = NotNan::new(0.0).unwrap();
        let one = NotNan::new(1.0).unwrap();
        pixel_buffer.fill_with_rgba_f64(
            whole_area,
            RgbaF64 {
                red: zero,
                green: zero,
                blue: zero,
                alpha: one,
            }
        );

        // continue depending on state
        match self.state {
            PluginState::Idle => {
                // nothing else to draw here
            },
            PluginState::Booting => self.draw_booting(pixel_buffer, display, whole_area),
            PluginState::Password => self.draw_password(pixel_buffer, display, whole_area),
        }
    }

    fn draw_booting(&mut self, mut pixel_buffer: PixelBuffer, display: PixelDisplay, whole_area: Rectangle) {
        // 2. construct logo with gradient
        let gradient = LinearGradient::new(
            LOGO_WIDTH,
            LOGO_HEIGHT,
            OrderedFloat(80.0),
            RgbaF64::from_u8(0x13, 0x92, 0xDE, 0xFF),
            RgbaF64::from_u8(0x00, 0x77, 0xD3, 0xFF),
        );
        // place it
        let logo_left = (u32::try_from(whole_area.width).unwrap() - LOGO_WIDTH) / 2;
        let quarter_height = u32::try_from(whole_area.height / 4).unwrap();
        let offset_from_quarter_top = (quarter_height - LOGO_HEIGHT) / 2;
        let logo_top = 1 * quarter_height + offset_from_quarter_top;
        for x in 0..LOGO_WIDTH {
            for y in 0..LOGO_HEIGHT {
                let value = gradient.pixel_value(x, y);
                pixel_buffer.set_pixel_to_rgba_f64(
                    usize::try_from(x + logo_left).unwrap(),
                    usize::try_from(y + logo_top).unwrap(),
                    value,
                );
            }
        }

        // 3. logo: add cross in the center
        let vertical_bar_left = logo_left + (LOGO_WIDTH - LOGO_CROSS_THICKNESS_HORZ) / 2;
        pixel_buffer.fill_with_rgba_f64(
            Rectangle {
                x: vertical_bar_left.into(),
                y: logo_top.into(),
                width: LOGO_CROSS_THICKNESS_HORZ.into(),
                height: LOGO_HEIGHT.into(),
            },
            RgbaF64::from_u8(0, 0, 0, 255),
        );
        let horizontal_bar_top = logo_top + (LOGO_HEIGHT - LOGO_CROSS_THICKNESS_VERT) / 2;
        pixel_buffer.fill_with_rgba_f64(
            Rectangle {
                x: logo_left.into(),
                y: horizontal_bar_top.into(),
                width: LOGO_WIDTH.into(),
                height: LOGO_CROSS_THICKNESS_VERT.into(),
            },
            RgbaF64::from_u8(0, 0, 0, 255),
        );

        // 4. throbber
        if self.throbber_pixmaps.is_none() {
            self.throbber_pixmaps = Some(crate::text_render::render_win11_throbber_frames(THROBBER_SIZE_POINTS));
        }
        let throbber_pixmaps = self.throbber_pixmaps.as_ref().unwrap();
        if throbber_pixmaps.len() > 0 {
            if self.throbber_pixmap_index >= throbber_pixmaps.len() {
                self.throbber_pixmap_index = 0;
            }
            let throbber_pixmap = &throbber_pixmaps[self.throbber_pixmap_index];
            let x = (usize::try_from(whole_area.width).unwrap() - throbber_pixmap.width()) / 2;
            let y = usize::try_from(3 * quarter_height).unwrap();
            pixel_buffer.draw_pixmap_at(x, y, throbber_pixmap);
            self.throbber_pixmap_index += 1;
        }
    }

    fn draw_password(&mut self, mut pixel_buffer: PixelBuffer, display: PixelDisplay, whole_area: Rectangle) {
        // fake a bluescreen (on Win11, it's black)

        // TODO

        // 2. construct logo with gradient
        let gradient = LinearGradient::new(
            LOGO_WIDTH,
            LOGO_HEIGHT,
            OrderedFloat(80.0),
            RgbaF64::from_u8(0x13, 0x92, 0xDE, 0xFF),
            RgbaF64::from_u8(0x00, 0x77, 0xD3, 0xFF),
        );
        // place it
        let logo_left = (u32::try_from(whole_area.width).unwrap() - LOGO_WIDTH) / 2;
        let quarter_height = u32::try_from(whole_area.height / 4).unwrap();
        let offset_from_quarter_top = (quarter_height - LOGO_HEIGHT) / 2;
        let logo_top = 1 * quarter_height + offset_from_quarter_top;
        for x in 0..LOGO_WIDTH {
            for y in 0..LOGO_HEIGHT {
                let value = gradient.pixel_value(x, y);
                pixel_buffer.set_pixel_to_rgba_f64(
                    usize::try_from(x + logo_left).unwrap(),
                    usize::try_from(y + logo_top).unwrap(),
                    value,
                );
            }
        }

        // 3. logo: add cross in the center
        let vertical_bar_left = logo_left + (LOGO_WIDTH - LOGO_CROSS_THICKNESS_HORZ) / 2;
        pixel_buffer.fill_with_rgba_f64(
            Rectangle {
                x: vertical_bar_left.into(),
                y: logo_top.into(),
                width: LOGO_CROSS_THICKNESS_HORZ.into(),
                height: LOGO_HEIGHT.into(),
            },
            RgbaF64::from_u8(0, 0, 0, 255),
        );
        let horizontal_bar_top = logo_top + (LOGO_HEIGHT - LOGO_CROSS_THICKNESS_VERT) / 2;
        pixel_buffer.fill_with_rgba_f64(
            Rectangle {
                x: logo_left.into(),
                y: horizontal_bar_top.into(),
                width: LOGO_WIDTH.into(),
                height: LOGO_CROSS_THICKNESS_VERT.into(),
            },
            RgbaF64::from_u8(0, 0, 0, 255),
        );

        // 4. throbber
        if self.throbber_pixmaps.is_none() {
            self.throbber_pixmaps = Some(crate::text_render::render_win11_throbber_frames(THROBBER_SIZE_POINTS));
        }
        let throbber_pixmaps = self.throbber_pixmaps.as_ref().unwrap();
        if throbber_pixmaps.len() > 0 {
            if self.throbber_pixmap_index >= throbber_pixmaps.len() {
                self.throbber_pixmap_index = 0;
            }
            let throbber_pixmap = &throbber_pixmaps[self.throbber_pixmap_index];
            let x = (usize::try_from(whole_area.width).unwrap() - throbber_pixmap.width()) / 2;
            let y = usize::try_from(3 * quarter_height).unwrap();
            pixel_buffer.draw_pixmap_at(x, y, throbber_pixmap);
            self.throbber_pixmap_index += 1;
        }
    }
}

macro_rules! wrap_ptr {
    ($wrapper_name:ident, $ptr_name:ident) => {
        #[derive(Clone, Default)]
        struct $wrapper_name {
            pointer: *mut $ptr_name,
        }
        impl $wrapper_name {
            pub fn new(pointer: *mut $ptr_name) -> Self {
                Self {
                    pointer,
                }
            }

            pub fn as_ptr(&self) -> *mut $ptr_name {
                self.pointer
            }
        }
    };
}

wrap_ptr!(Buffer, ply_buffer_t);
wrap_ptr!(EventLoop, ply_event_loop_t);
wrap_ptr!(PixelBuffer, ply_pixel_buffer_t);
wrap_ptr!(PixelDisplay, ply_pixel_display_t);
wrap_ptr!(Trigger, ply_trigger_t);

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Rectangle {
    pub x: c_long,
    pub y: c_long,
    pub width: c_ulong,
    pub height: c_ulong,
}
impl From<Rectangle> for ply_rectangle_t {
    fn from(value: Rectangle) -> Self {
        Self {
            x: value.x,
            y: value.y,
            width: value.width,
            height: value.height,
        }
    }
}

impl PixelBuffer {
    pub fn set_pixel_to_rgba_f64(
        &mut self,
        x: usize,
        y: usize,
        color: RgbaF64,
    ) {
        let width: usize = unsafe {
            ply_pixel_buffer_get_width(self.as_ptr())
        }
            .try_into().unwrap();
        let height: usize = unsafe {
            ply_pixel_buffer_get_height(self.as_ptr())
        }
            .try_into().unwrap();

        if x >= width {
            return;
        }
        if y >= height {
            return;
        }

        let red = f64_01_to_u8(*color.red);
        let green = f64_01_to_u8(*color.green);
        let blue = f64_01_to_u8(*color.blue);
        let alpha = f64_01_to_u8(*color.alpha);
        let argb: u32 =
            (u32::from(alpha) << 24)
            | (u32::from(red) << 16)
            | (u32::from(green) <<  8)
            | (u32::from(blue) <<  0)
        ;

        let pixel_ptr = unsafe {
            ply_pixel_buffer_get_argb32_data(self.as_ptr())
        };
        let pixel_slice = unsafe {
            std::slice::from_raw_parts_mut(
                pixel_ptr,
                width * height,
            )
        };
        pixel_slice[y * width + x] = argb;
    }

    pub fn fill_with_rgba_f64(
        &mut self,
        area: Rectangle,
        color: RgbaF64,
    ) {
        let mut area_ply = area.into();
        unsafe {
            ply_pixel_buffer_fill_with_color(
                self.as_ptr(),
                &raw mut area_ply,
                color.red.into_inner(),
                color.green.into_inner(),
                color.blue.into_inner(),
                color.alpha.into_inner(),
            )
        }
    }

    pub fn draw_pixmap_at(
        &mut self,
        x: usize,
        y: usize,
        pixmap: &Pixmap,
    ) {
        let my_width: usize = unsafe {
            ply_pixel_buffer_get_width(self.as_ptr())
        }
            .try_into().unwrap();
        let my_height: usize = unsafe {
            ply_pixel_buffer_get_height(self.as_ptr())
        }
            .try_into().unwrap();

        let pixel_ptr = unsafe {
            ply_pixel_buffer_get_argb32_data(self.as_ptr())
        };
        let pixel_slice = unsafe {
            std::slice::from_raw_parts_mut(
                pixel_ptr,
                my_width * my_height,
            )
        };

        for (pixel_index, pixel) in pixmap.pixels().into_iter().enumerate() {
            let src_y = pixel_index / pixmap.width();
            let src_x = pixel_index % pixmap.width();
            let dst_y = y + src_y;
            let dst_x = x + src_x;
            if dst_x >= my_width {
                continue;
            }
            if dst_y >= my_height {
                continue;
            }
            pixel_slice[dst_y * my_width + dst_x] = pixel.as_argb_u32();
        }
    }
}

impl PixelDisplay {
    pub fn get_width(&self) -> c_ulong {
        unsafe {
            ply_pixel_display_get_width(self.as_ptr())
        }
    }

    pub fn get_height(&self) -> c_ulong {
        unsafe {
            ply_pixel_display_get_height(self.as_ptr())
        }
    }

    pub fn get_area(&self) -> Rectangle {
        Rectangle {
            x: 0,
            y: 0,
            width: self.get_width(),
            height: self.get_height(),
        }
    }

    pub fn draw_area(&mut self, x: c_int, y: c_int, width: c_int, height: c_int) {
        unsafe {
            ply_pixel_display_draw_area(self.as_ptr(), 0, 0, width, height)
        }
    }
}

impl Trigger {
    pub fn pull(&self) {
        unsafe {
            ply_trigger_pull(self.as_ptr(), null_mut())
        };
    }
}

unsafe extern "C" fn pixel_display_draw_handler(
    user_data: *mut c_void,
    pixel_buffer_ptr: *mut ply_pixel_buffer_t,
    x: c_int,
    y: c_int,
    width: c_int,
    height: c_int,
    pixel_display_ptr: *mut ply_pixel_display_t,
) {
    trace!("draw handler called");
    let plugin = PlymouthPlugin::from_user_data(user_data);
    let pixel_buffer = PixelBuffer::new(pixel_buffer_ptr);
    let pixel_display = PixelDisplay::new(pixel_display_ptr);
    plugin.draw(pixel_buffer, pixel_display);
}
