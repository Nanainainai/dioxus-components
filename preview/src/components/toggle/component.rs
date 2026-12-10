use dioxus::prelude::*;
use dioxus_primitives::toggle::{self, ToggleProps};

#[css_module("/src/components/toggle/style.css")]
struct Styles;

#[component]
pub fn Toggle(props: ToggleProps) -> Element {
    rsx! {
        toggle::Toggle {
            class: Styles::dx_toggle,

            pressed: props.pressed,
            default_pressed: props.default_pressed,
            disabled: props.disabled,
            on_pressed_change: props.on_pressed_change,

            ctx: props.ctx,
            state: props.state,
            auto_state: props.auto_state,
            save_state_scope: props.save_state_scope,
            emit_signal: props.emit_signal,
            on_signal_received: props.on_signal_received,
            bind_pressed: props.bind_pressed,
            property_bindings: props.property_bindings,
            on_async: props.on_async,
            optimistic: props.optimistic,
            on_success: props.on_success,
            on_error: props.on_error,

            onmounted: props.onmounted,
            onfocus: props.onfocus,
            onkeydown: props.onkeydown,

            attributes: props.attributes,
            {props.children}
        }
    }
}
