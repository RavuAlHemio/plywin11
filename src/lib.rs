mod c_interface;
mod ply_c;


use std::ffi::{c_int, c_void};

use crate::ply_c::{
    ply_boot_splash_mode_t, ply_buffer_t, ply_event_loop_t, ply_pixel_buffer_t, ply_pixel_display_t,
    ply_pixel_display_set_draw_handler, ply_trigger_t,
};


struct PlymouthPlugin {
}
impl PlymouthPlugin {
    pub fn new() -> Self {
        Self {
        }
    }

    pub fn add_display(&mut self, display: PixelDisplay) {
        unsafe {
            ply_pixel_display_set_draw_handler(
                display.as_ptr(),
                Some(pixel_display_draw_handler),
                &raw mut *self as *mut c_void,
            )
        };
    }

    pub fn remove_display(&mut self, display: PixelDisplay) {
    }

    pub fn show_splash_screen(&mut self, event_loop: EventLoop, boot_buffer: Buffer, mode: ply_boot_splash_mode_t) -> bool {
        false
    }

    pub fn update_status(&mut self, status: &str) {
    }

    pub fn on_boot_output(&mut self, output: &str) {
    }

    pub fn on_boot_progress(&mut self, duration: f64, fraction_done: f64) {
    }

    pub fn on_root_mounted(&mut self) {
    }

    pub fn hide_splash_screen(&mut self, event_loop: EventLoop) {
    }

    pub fn become_idle(&mut self, idle_trigger: Trigger) {
    }

    pub fn display_normal(&mut self) {
    }

    pub fn display_password(&mut self, prompt: &str, bullets: c_int) {
    }

    pub fn display_question(&mut self, prompt: &str, entry_text: &str) {
    }

    pub fn display_message(&mut self, message: &str) {
    }

    pub fn validate_input(&mut self, entry_text: &str, add_text: &str) -> bool {
        true
    }
}

macro_rules! wrap_ptr {
    ($wrapper_name:ident, $ptr_name:ident) => {
        struct $wrapper_name {
            display: *mut $ptr_name,
        }
        impl $wrapper_name {
            pub fn new(display: *mut $ptr_name) -> Self {
                Self {
                    display,
                }
            }

            pub fn as_ptr(&self) -> *mut $ptr_name {
                self.display
            }
        }
    };
}

wrap_ptr!(Buffer, ply_buffer_t);
wrap_ptr!(EventLoop, ply_event_loop_t);
wrap_ptr!(PixelDisplay, ply_pixel_display_t);
wrap_ptr!(Trigger, ply_trigger_t);

unsafe extern "C" fn pixel_display_draw_handler(
    user_data: *mut c_void,
    pixel_buffer: *mut ply_pixel_buffer_t,
    x: c_int,
    y: c_int,
    width: c_int,
    height: c_int,
    pixel_display: *mut ply_pixel_display_t,
) {
    let plugin = unsafe { &mut *(user_data as *mut PlymouthPlugin) };
}
