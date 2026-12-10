use dioxus::prelude::*;
use dioxus_primitives::switch::{self, SwitchProps};

#[css_module("/src/components/switch/style.css")]
struct Styles;

#[component]
pub fn Switch(props: SwitchProps) -> Element {
    rsx! {
      switch::Switch {
                  class: Styles::dx_switch,
                  checked: props.checked,
                  default_checked: props.default_checked,
                  disabled: props.disabled,
                  required: props.required,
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
                  switch::SwitchThumb { class: Styles::dx_switch_thumb }
              }
    }
}
