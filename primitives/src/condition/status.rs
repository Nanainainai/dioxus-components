use crate::shorthand::ShorthandHandle;
use dioxus_core::prelude::ReadableExt;

pub fn on_error(handle: ShorthandHandle) -> bool {
    handle.state.read().last_error
}

pub fn on_success(handle: ShorthandHandle) -> bool {
    handle.state.read().last_success
}

pub fn is_loading(handle: ShorthandHandle) -> bool {
    handle.state.read().loading
}

pub fn is_checked(handle: ShorthandHandle) -> bool {
    handle.state.read().checked
}
