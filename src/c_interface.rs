use std::ffi::{CStr, c_char, c_int};

use crate::{Buffer, EventLoop, PixelDisplay, PlymouthPlugin, Trigger, trace};
use crate::ply_c::{
    ply_boot_splash_mode_t, ply_boot_splash_plugin_interface_t, ply_boot_splash_plugin_t,
    ply_buffer_t, ply_event_loop_t, ply_key_file_t, ply_pixel_display_t, ply_trigger_t,
};


static PLUGIN_INTERFACE: ply_boot_splash_plugin_interface_t = ply_boot_splash_plugin_interface_t {
    create_plugin: Some(create_plugin),
    destroy_plugin: Some(destroy_plugin),
    set_keyboard: None,
    unset_keyboard: None,
    add_pixel_display: Some(add_pixel_display),
    remove_pixel_display: Some(remove_pixel_display),
    add_text_display: None,
    remove_text_display: None,
    show_splash_screen: Some(show_splash_screen),
    system_update: None,
    update_status: Some(update_status),
    on_boot_output: Some(on_boot_output),
    on_boot_progress: Some(on_boot_progress),
    on_root_mounted: Some(on_root_mounted),
    hide_splash_screen: Some(hide_splash_screen),
    display_message: Some(display_message),
    hide_message: None,
    display_normal: Some(display_normal),
    display_password: Some(display_password),
    display_question: Some(display_question),
    become_idle: Some(become_idle),
    display_prompt: None,
    validate_input: Some(validate_input),
};


extern "C" fn create_plugin(_key_file: *mut ply_key_file_t) -> *mut ply_boot_splash_plugin_t {
    trace!("create_plugin");

    let plugin = PlymouthPlugin::new();
    let boxed = Box::new(plugin);
    let box_ptr = Box::into_raw(boxed);
    box_ptr as *mut ply_boot_splash_plugin_t
}

extern "C" fn destroy_plugin(plugin_ptr: *mut ply_boot_splash_plugin_t) {
    trace!("destroy_plugin");

    // re-box our pointer and have Rust clean it up
    let reboxed = unsafe { Box::from_raw(plugin_ptr as *mut PlymouthPlugin) };
    drop(reboxed);
}

extern "C" fn add_pixel_display(plugin_ptr: *mut ply_boot_splash_plugin_t, display_ptr: *mut ply_pixel_display_t) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
    let display = PixelDisplay::new(display_ptr);
    plugin.add_display(display)
}

extern "C" fn remove_pixel_display(plugin_ptr: *mut ply_boot_splash_plugin_t, display_ptr: *mut ply_pixel_display_t) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
    let display = PixelDisplay::new(display_ptr);
    plugin.remove_display(display)
}

extern "C" fn show_splash_screen(plugin_ptr: *mut ply_boot_splash_plugin_t, event_loop_ptr: *mut ply_event_loop_t, boot_buffer_ptr: *mut ply_buffer_t, mode: ply_boot_splash_mode_t) -> bool {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
    let event_loop = EventLoop::new(event_loop_ptr);
    let boot_buffer = Buffer::new(boot_buffer_ptr);
    plugin.show_splash_screen(event_loop, boot_buffer, mode)
}

extern "C" fn update_status(plugin_ptr: *mut ply_boot_splash_plugin_t, status_ptr: *const c_char) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
    let status_cstr = unsafe { CStr::from_ptr(status_ptr) };
    let status = std::str::from_utf8(status_cstr.to_bytes()).unwrap();
    plugin.update_status(status)
}

extern "C" fn on_boot_output(plugin_ptr: *mut ply_boot_splash_plugin_t, output: *const c_char, size: usize) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
    let output_bs = unsafe {
        std::slice::from_raw_parts(
            output as *const u8,
            size,
        )
    };
    let output = std::str::from_utf8(output_bs).unwrap();
    plugin.on_boot_output(output)
}

extern "C" fn on_boot_progress(plugin_ptr: *mut ply_boot_splash_plugin_t, duration: f64, fraction_done: f64) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
    plugin.on_boot_progress(duration, fraction_done)
}

extern "C" fn on_root_mounted(plugin_ptr: *mut ply_boot_splash_plugin_t) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
    plugin.on_root_mounted()
}

extern "C" fn hide_splash_screen(plugin_ptr: *mut ply_boot_splash_plugin_t, event_loop_ptr: *mut ply_event_loop_t) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
    let event_loop = EventLoop::new(event_loop_ptr);
    plugin.hide_splash_screen(event_loop)
}

extern "C" fn become_idle(plugin_ptr: *mut ply_boot_splash_plugin_t, idle_trigger_ptr: *mut ply_trigger_t) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
    let idle_trigger = Trigger::new(idle_trigger_ptr);
    plugin.become_idle(idle_trigger)
}

extern "C" fn display_normal(plugin_ptr: *mut ply_boot_splash_plugin_t) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
    plugin.display_normal()
}

extern "C" fn display_password(plugin_ptr: *mut ply_boot_splash_plugin_t, prompt_ptr: *const c_char, bullets: c_int) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
    let prompt_cstr = unsafe { CStr::from_ptr(prompt_ptr) };
    let prompt = std::str::from_utf8(prompt_cstr.to_bytes()).unwrap();
    plugin.display_password(prompt, bullets)
}

extern "C" fn display_question(plugin_ptr: *mut ply_boot_splash_plugin_t, prompt_ptr: *const c_char, entry_text_ptr: *const c_char) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
    let prompt_cstr = unsafe { CStr::from_ptr(prompt_ptr) };
    let prompt = std::str::from_utf8(prompt_cstr.to_bytes()).unwrap();
    let entry_text_cstr = unsafe { CStr::from_ptr(entry_text_ptr) };
    let entry_text = std::str::from_utf8(entry_text_cstr.to_bytes()).unwrap();
    plugin.display_question(prompt, entry_text)
}

extern "C" fn display_message(plugin_ptr: *mut ply_boot_splash_plugin_t, message_ptr: *const c_char) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
    let message_cstr = unsafe { CStr::from_ptr(message_ptr) };
    let message = std::str::from_utf8(message_cstr.to_bytes()).unwrap();
    plugin.display_message(message)
}

extern "C" fn validate_input(plugin_ptr: *mut ply_boot_splash_plugin_t, entry_text_ptr: *const c_char, add_text_ptr: *const c_char) -> bool {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
    let entry_text_cstr = unsafe { CStr::from_ptr(entry_text_ptr) };
    let entry_text = std::str::from_utf8(entry_text_cstr.to_bytes()).unwrap();
    let add_text_cstr = unsafe { CStr::from_ptr(add_text_ptr) };
    let add_text = std::str::from_utf8(add_text_cstr.to_bytes()).unwrap();
    plugin.validate_input(entry_text, add_text)
}


#[unsafe(no_mangle)]
pub extern "C" fn ply_boot_splash_plugin_get_interface() -> *const ply_boot_splash_plugin_interface_t {
    &raw const PLUGIN_INTERFACE
}
