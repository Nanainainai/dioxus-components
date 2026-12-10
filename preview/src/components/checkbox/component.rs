use dioxus::prelude::*;
use dioxus_icons::lucide::Check;
use dioxus_primitives::checkbox::{self, CheckboxProps};

#[css_module("/src/components/checkbox/style.css")]
struct Styles;

#[component]
pub fn Checkbox(props: CheckboxProps) -> Element {
    rsx! {
        checkbox::Checkbox {
            class: Styles::dx_checkbox,
            checked: props.checked,
            default_checked: props.default_checked,
            required: props.required,
            disabled: props.disabled,
            name: props.name,
            value: props.value,
            on_checked_change: props.on_checked_change,

            ctx: props.ctx,
            state: props.state,
            auto_state: props.auto_state,
            save_state_scope: props.save_state_scope,
            emit_signal: props.emit_signal,
            on_signal_received: props.on_signal_received,
            bind_checked: props.bind_checked,
            property_bindings: props.property_bindings,
            on_async: props.on_async,
            optimistic: props.optimistic,
            on_success: props.on_success,
            on_error: props.on_error,

            attributes: props.attributes,

            checkbox::CheckboxIndicator {
                class: Styles::dx_checkbox_indicator,
                Check {
                    size: "1rem"
                }
            }
        }
    }
}
