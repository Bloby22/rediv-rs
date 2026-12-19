//! Value and checked-state binding entry points.

pub fn bind_value(value: impl ToString, mut setter: impl FnMut(String) + 'static) {
    setter(value.to_string());
}

pub fn bind_checked(checked: bool, mut setter: impl FnMut(bool) + 'static) {
    setter(checked);
}
