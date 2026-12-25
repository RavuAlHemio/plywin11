use std::ffi::{c_char, c_int};

use crate::PlymouthPlugin;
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
    let plugin = PlymouthPlugin::new();
    let boxed = Box::new(plugin);
    let box_ptr = Box::into_raw(boxed);
    box_ptr as *mut ply_boot_splash_plugin_t
}

extern "C" fn destroy_plugin(plugin_ptr: *mut ply_boot_splash_plugin_t) {
    // re-box our pointer and have Rust clean it up
    let reboxed = unsafe { Box::from_raw(plugin_ptr as *mut PlymouthPlugin) };
    drop(reboxed);
}

extern "C" fn add_pixel_display(plugin_ptr: *mut ply_boot_splash_plugin_t, display: *mut ply_pixel_display_t) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
}

extern "C" fn remove_pixel_display(plugin_ptr: *mut ply_boot_splash_plugin_t, display: *mut ply_pixel_display_t) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
}

extern "C" fn show_splash_screen(plugin_ptr: *mut ply_boot_splash_plugin_t, event_loop: *mut ply_event_loop_t, boot_buffer: *mut ply_buffer_t, mode: ply_boot_splash_mode_t) -> bool {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
    todo!();
}

extern "C" fn update_status(plugin_ptr: *mut ply_boot_splash_plugin_t, status: *const c_char) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
}

extern "C" fn on_boot_output(plugin_ptr: *mut ply_boot_splash_plugin_t, output: *const c_char, size: usize) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
}

extern "C" fn on_boot_progress(plugin_ptr: *mut ply_boot_splash_plugin_t, duration: f64, fraction_done: f64) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
}

extern "C" fn on_root_mounted(plugin_ptr: *mut ply_boot_splash_plugin_t) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
}

extern "C" fn hide_splash_screen(plugin_ptr: *mut ply_boot_splash_plugin_t, event_loop: *mut ply_event_loop_t) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
}

extern "C" fn become_idle(plugin_ptr: *mut ply_boot_splash_plugin_t, idle_trigger: *mut ply_trigger_t) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
}

extern "C" fn display_normal(plugin_ptr: *mut ply_boot_splash_plugin_t) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
}

extern "C" fn display_password(plugin_ptr: *mut ply_boot_splash_plugin_t, prompt: *const c_char, bullets: c_int) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
}

extern "C" fn display_question(plugin_ptr: *mut ply_boot_splash_plugin_t, prompt: *const c_char, entry_text: *const c_char) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
}

extern "C" fn display_message(plugin_ptr: *mut ply_boot_splash_plugin_t, message: *const c_char) {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
}

extern "C" fn validate_input(plugin_ptr: *mut ply_boot_splash_plugin_t, entry_text: *const c_char, add_text: *const c_char) -> bool {
    let plugin = unsafe { &mut *(plugin_ptr as *mut PlymouthPlugin) };
    todo!();
}


#[unsafe(no_mangle)]
pub extern "C" fn ply_boot_splash_plugin_get_interface() -> *const ply_boot_splash_plugin_interface_t {
    &raw const PLUGIN_INTERFACE
}
