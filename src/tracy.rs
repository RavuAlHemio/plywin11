#[macro_export]
macro_rules! func {
    () => {{
        fn f() {}
        fn type_name_of<T>(_: T) -> &'static str {
            ::std::any::type_name::<T>()
        }
        let name = type_name_of(f);
        name.strip_suffix("::f").unwrap()
    }};
}

#[macro_export]
macro_rules! trace {
    ($format:expr $(, $format_arg:expr)* $(,)?) => {
        let logger = unsafe { crate::ply_c::ply_logger_get_error_default() };
        let is_tracing_enabled = unsafe { crate::ply_c::ply_logger_is_tracing_enabled(logger) };
        if is_tracing_enabled {
            use ::std::fmt::Write as _;

            let mut ts = ::libc::timespec::default();
            unsafe { ::libc::clock_gettime(::libc::CLOCK_MONOTONIC, &raw mut ts) };
            //unsafe { crate::ply_c::ply_logger_flush(logger) };
            let mut log_message = String::with_capacity(128);
            write!(
                log_message,
                "{:02}:{:02}:{:02}.{:03} {}:{}:{}",
                ts.tv_sec / 3600,
                (ts.tv_sec / 60) % 60,
                ts.tv_sec % 60,
                ts.tv_nsec / 1_000_000,
                file!(), line!(), crate::func!(),
            ).unwrap();
            while log_message.len() < 75 {
                log_message.push(' ');
            }
            log_message.push_str(": ");
            write!(
                log_message,
                $format
                $(, $format_arg)*
            ).unwrap();
            write!(log_message, "\n").unwrap();
            unsafe {
                crate::ply_c::ply_logger_inject_bytes(
                    logger,
                    log_message.as_ptr() as *const ::std::ffi::c_void,
                    log_message.len(),
                )
            };
            unsafe { crate::ply_c::ply_logger_flush(logger) };
        }
    };
}
