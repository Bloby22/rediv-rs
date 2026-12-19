//! Browser console logging entry points.

pub fn log(_message: &str) {
    web_sys::console::log_1(&_message.into());
}

pub fn warn(_message: &str) {
    web_sys::console::warn_1(&_message.into());
}

pub fn error(_message: &str) {
    web_sys::console::error_1(&_message.into());
}
